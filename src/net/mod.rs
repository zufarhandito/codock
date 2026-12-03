//! Ultra-lightweight Synchronous WebSocket Client Thread (NO `tokio`!).
//!
//! Runs a single `std::thread` with `tungstenite` (`rustls-tls-webpki-roots`), communicating
//! with the Win32 60 FPS game loop via non-blocking `std::sync::mpsc` channels.
//! Keeps Codock desktop RAM strictly `< 40 MB` and binary compact.

pub mod protocol;
pub mod room;

use std::io::ErrorKind;
use std::net::TcpStream;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use tungstenite::stream::MaybeTlsStream;
use tungstenite::{connect, Message, WebSocket};

use protocol::{ClientMsg, ServerMsg};

#[derive(Debug, Clone)]
pub enum NetCmd {
    Connect { url: String, hello: ClientMsg },
    Send(ClientMsg),
    Disconnect,
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum NetEvent {
    Connecting,
    Connected,
    Reconnecting { attempt: u32, reason: String },
    Disconnected { reason: String },
    Message(ServerMsg),
}

pub struct NetHandle {
    tx: Sender<NetCmd>,
    rx: Receiver<NetEvent>,
    _worker: Option<JoinHandle<()>>,
}

impl NetHandle {
    pub fn spawn() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<NetCmd>();
        let (evt_tx, evt_rx) = mpsc::channel::<NetEvent>();

        let worker = thread::Builder::new()
            .name("codock-net".to_string())
            .spawn(move || net_worker_loop(cmd_rx, evt_tx))
            .ok();

        Self {
            tx: cmd_tx,
            rx: evt_rx,
            _worker: worker,
        }
    }

    pub fn send(&self, cmd: NetCmd) {
        let _ = self.tx.send(cmd);
    }

    pub fn try_recv(&self) -> Option<NetEvent> {
        self.rx.try_recv().ok()
    }
}

impl Drop for NetHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(NetCmd::Shutdown);
    }
}

fn set_socket_timeout(ws: &mut WebSocket<MaybeTlsStream<TcpStream>>, ms: u64) {
    let dur = Some(Duration::from_millis(ms));
    match ws.get_mut() {
        MaybeTlsStream::Plain(tcp) => {
            let _ = tcp.set_read_timeout(dur);
        }
        MaybeTlsStream::Rustls(tls) => {
            let _ = tls.get_mut().set_read_timeout(dur);
        }
        _ => {}
    }
}

fn net_worker_loop(cmd_rx: Receiver<NetCmd>, evt_tx: Sender<NetEvent>) {
    let mut active_ws: Option<WebSocket<MaybeTlsStream<TcpStream>>> = None;
    let mut target_url: Option<String> = None;
    let mut cached_hello: Option<ClientMsg> = None;
    let mut reconnect_attempt: u32 = 0;
    let mut next_reconnect_at: Option<Instant> = None;

    loop {
        // 1. Drain commands from the UI / GameState thread
        loop {
            match cmd_rx.try_recv() {
                Ok(NetCmd::Shutdown) => {
                    if let Some(mut ws) = active_ws.take() {
                        let _ = ws.close(None);
                    }
                    return;
                }
                Ok(NetCmd::Disconnect) => {
                    if let Some(mut ws) = active_ws.take() {
                        let _ = ws.close(None);
                    }
                    target_url = None;
                    cached_hello = None;
                    reconnect_attempt = 0;
                    next_reconnect_at = None;
                    let _ = evt_tx.send(NetEvent::Disconnected {
                        reason: "Disconnected".to_string(),
                    });
                }
                Ok(NetCmd::Connect { url, hello }) => {
                    if let Some(mut ws) = active_ws.take() {
                        let _ = ws.close(None);
                    }
                    target_url = Some(url);
                    cached_hello = Some(hello);
                    reconnect_attempt = 0;
                    next_reconnect_at = Some(Instant::now());
                    let _ = evt_tx.send(NetEvent::Connecting);
                }
                Ok(NetCmd::Send(msg)) => {
                    if let Some(ws) = active_ws.as_mut() {
                        if let Ok(json) = serde_json::to_string(&msg) {
                            if let Err(err) = ws.send(Message::Text(json)) {
                                active_ws = None;
                                schedule_reconnect(
                                    &mut reconnect_attempt,
                                    &mut next_reconnect_at,
                                    &evt_tx,
                                    format!("Send error: {err}"),
                                );
                            }
                        }
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }

        // 2. Establish / retry WebSocket connection if requested
        if active_ws.is_none() {
            if let (Some(url), Some(when)) = (target_url.as_ref(), next_reconnect_at) {
                if Instant::now() >= when {
                    match connect(url.as_str()) {
                        Ok((mut ws, _resp)) => {
                            set_socket_timeout(&mut ws, 25);
                            let mut hello_ok = true;
                            if let Some(hello) = cached_hello.as_ref() {
                                if let Ok(json) = serde_json::to_string(hello) {
                                    if ws.send(Message::Text(json)).is_err() {
                                        hello_ok = false;
                                    }
                                }
                            }
                            if hello_ok {
                                reconnect_attempt = 0;
                                next_reconnect_at = None;
                                active_ws = Some(ws);
                                let _ = evt_tx.send(NetEvent::Connected);
                            } else {
                                schedule_reconnect(
                                    &mut reconnect_attempt,
                                    &mut next_reconnect_at,
                                    &evt_tx,
                                    "Handshake failed".to_string(),
                                );
                            }
                        }
                        Err(err) => {
                            schedule_reconnect(
                                &mut reconnect_attempt,
                                &mut next_reconnect_at,
                                &evt_tx,
                                err.to_string(),
                            );
                        }
                    }
                }
            }
            thread::sleep(Duration::from_millis(30));
            continue;
        }

        // 3. Poll incoming WebSocket frames with short read timeout (25ms)
        let mut dropped_reason: Option<String> = None;
        if let Some(ws) = active_ws.as_mut() {
            match ws.read() {
                Ok(Message::Text(txt)) => {
                    if let Ok(srv) = serde_json::from_str::<ServerMsg>(&txt) {
                        let _ = evt_tx.send(NetEvent::Message(srv));
                    }
                }
                Ok(Message::Ping(payload)) => {
                    let _ = ws.send(Message::Pong(payload));
                }
                Ok(Message::Close(_)) => {
                    dropped_reason = Some("Server closed connection".to_string());
                }
                Ok(_) => {}
                Err(tungstenite::Error::Io(ref io_err))
                    if matches!(
                        io_err.kind(),
                        ErrorKind::WouldBlock | ErrorKind::TimedOut
                    ) =>
                {
                    // Normal non-blocking read timeout; loop to process commands cleanly.
                }
                Err(err) => {
                    dropped_reason = Some(err.to_string());
                }
            }
        }

        if let Some(reason) = dropped_reason {
            active_ws = None;
            if target_url.is_some() {
                schedule_reconnect(
                    &mut reconnect_attempt,
                    &mut next_reconnect_at,
                    &evt_tx,
                    reason,
                );
            } else {
                let _ = evt_tx.send(NetEvent::Disconnected { reason });
            }
        }
    }
}

fn schedule_reconnect(
    attempt: &mut u32,
    next_at: &mut Option<Instant>,
    evt_tx: &Sender<NetEvent>,
    reason: String,
) {
    *attempt = attempt.saturating_add(1);
    let backoff_secs = match *attempt {
        1 => 2,
        2 => 4,
        3 => 8,
        _ => 15,
    };
    *next_at = Some(Instant::now() + Duration::from_secs(backoff_secs));
    let _ = evt_tx.send(NetEvent::Reconnecting {
        attempt: *attempt,
        reason,
    });
}
