//! Zero-dependency Windows `winmm` triple-buffered background audio streamer for Codock.
//!
//! - Uses native `winmm.dll` (`waveOut*` PCM streaming) — zero extra Cargo crates.
//! - Runs on a single ultra-light background thread; automatically closes the audio
//!   device and parks at **0.00% CPU** whenever Audio is OFF or muted by Meeting Stealth.
//! - Smooth click-free fade-in/out (~0.35s) and graceful fallback on headless/no-audio systems.

pub mod music;
pub mod synth;

pub use music::{AudioPreset, MusicStation};
pub use synth::{AudioSnapshot, CozySynth, SfxEvent, SAMPLE_RATE};

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Mutex;
use std::thread::{self, JoinHandle};

enum AudioCmd {
    Update(AudioSnapshot),
    Sfx(SfxEvent),
    Shutdown,
}

pub struct AudioHandle {
    tx: Sender<AudioCmd>,
    last_snap: Mutex<AudioSnapshot>,
    worker: Option<JoinHandle<()>>,
}

impl AudioHandle {
    pub fn spawn(initial: AudioSnapshot) -> Self {
        let (tx, rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("codock-audio".to_string())
            .spawn(move || run_audio_worker(initial, rx))
            .ok();
        Self {
            tx,
            last_snap: Mutex::new(initial),
            worker,
        }
    }

    /// Push updated biome/weather/time/volume/stealth state (deduplicated).
    pub fn update(&self, snap: AudioSnapshot) {
        if let Ok(mut prev) = self.last_snap.lock() {
            if *prev == snap {
                return;
            }
            *prev = snap;
        }
        let _ = self.tx.send(AudioCmd::Update(snap));
    }

    /// Trigger a cozy one-shot SFX on the audio thread.
    pub fn play_sfx(&self, event: SfxEvent) {
        let _ = self.tx.send(AudioCmd::Sfx(event));
    }
}

impl Drop for AudioHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(AudioCmd::Shutdown);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(windows)]
mod winmm {
    use super::SAMPLE_RATE;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr;

    pub type HWAVEOUT = *mut c_void;

    const WAVE_MAPPER: u32 = u32::MAX;
    const WAVE_FORMAT_PCM: u16 = 1;
    const CALLBACK_NULL: u32 = 0;
    const MMSYSERR_NOERROR: u32 = 0;
    const WHDR_DONE: u32 = 0x0000_0001;
    const WHDR_PREPARED: u32 = 0x0000_0002;

    const NUM_BUFFERS: usize = 3;
    const FRAMES_PER_BUF: usize = 2048; // ~46.4 ms per buffer @ 44.1 kHz
    const SAMPLES_PER_BUF: usize = FRAMES_PER_BUF * 2; // Stereo interleaved

    #[repr(C, packed)]
    struct WaveFormatEx {
        w_format_tag: u16,
        n_channels: u16,
        n_samples_per_sec: u32,
        n_avg_bytes_per_sec: u32,
        n_block_align: u16,
        w_bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        lp_data: *mut u8,
        dw_buffer_length: u32,
        dw_bytes_recorded: u32,
        dw_user: usize,
        dw_flags: u32,
        dw_loops: u32,
        lp_next: *mut WaveHdr,
        reserved: usize,
    }

    #[link(name = "winmm")]
    extern "system" {
        fn waveOutOpen(
            phwo: *mut HWAVEOUT,
            u_device_id: u32,
            pwfx: *const WaveFormatEx,
            dw_callback: usize,
            dw_instance: usize,
            fdw_open: u32,
        ) -> u32;
        fn waveOutPrepareHeader(hwo: HWAVEOUT, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutUnprepareHeader(hwo: HWAVEOUT, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutWrite(hwo: HWAVEOUT, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutReset(hwo: HWAVEOUT) -> u32;
        fn waveOutClose(hwo: HWAVEOUT) -> u32;
    }

    struct RingSlot {
        pcm: Box<[i16]>,
        hdr: Box<WaveHdr>,
        queued: bool,
    }

    pub struct WaveOutStream {
        handle: HWAVEOUT,
        slots: Vec<RingSlot>,
    }

    impl WaveOutStream {
        pub fn open() -> Option<Self> {
            let channels = 2u16;
            let bits = 16u16;
            let block_align = channels * (bits / 8);
            let avg_bytes = SAMPLE_RATE * (block_align as u32);
            let fmt = WaveFormatEx {
                w_format_tag: WAVE_FORMAT_PCM,
                n_channels: channels,
                n_samples_per_sec: SAMPLE_RATE,
                n_avg_bytes_per_sec: avg_bytes,
                n_block_align: block_align,
                w_bits_per_sample: bits,
                cb_size: 0,
            };

            let mut handle: HWAVEOUT = ptr::null_mut();
            let res = unsafe {
                waveOutOpen(
                    &mut handle,
                    WAVE_MAPPER,
                    &fmt,
                    0,
                    0,
                    CALLBACK_NULL,
                )
            };
            if res != MMSYSERR_NOERROR || handle.is_null() {
                return None;
            }

            let mut slots: Vec<RingSlot> = Vec::with_capacity(NUM_BUFFERS);
            for _ in 0..NUM_BUFFERS {
                let mut pcm = vec![0i16; SAMPLES_PER_BUF].into_boxed_slice();
                let byte_len = (pcm.len() * size_of::<i16>()) as u32;
                let mut hdr = Box::new(WaveHdr {
                    lp_data: pcm.as_mut_ptr() as *mut u8,
                    dw_buffer_length: byte_len,
                    dw_bytes_recorded: 0,
                    dw_user: 0,
                    dw_flags: 0,
                    dw_loops: 0,
                    lp_next: ptr::null_mut(),
                    reserved: 0,
                });
                let prep = unsafe {
                    waveOutPrepareHeader(handle, &mut *hdr, size_of::<WaveHdr>() as u32)
                };
                if prep != MMSYSERR_NOERROR {
                    // Clean up any already-prepared buffers before failing
                    for mut s in slots {
                        unsafe {
                            waveOutUnprepareHeader(
                                handle,
                                &mut *s.hdr,
                                size_of::<WaveHdr>() as u32,
                            );
                        }
                    }
                    unsafe {
                        waveOutClose(handle);
                    }
                    return None;
                }
                slots.push(RingSlot {
                    pcm,
                    hdr,
                    queued: false,
                });
            }

            Some(Self { handle, slots })
        }

        /// Refill any completed or unqueued buffers and submit them to WinMM.
        /// Returns `false` if the device returned a fatal write error.
        pub fn pump(&mut self, synth: &mut super::CozySynth) -> bool {
            for slot in self.slots.iter_mut() {
                let ready = !slot.queued || (slot.hdr.dw_flags & WHDR_DONE) != 0;
                if !ready {
                    continue;
                }
                synth.render_i16(&mut slot.pcm);
                let res = unsafe {
                    waveOutWrite(
                        self.handle,
                        &mut *slot.hdr,
                        size_of::<WaveHdr>() as u32,
                    )
                };
                if res != MMSYSERR_NOERROR {
                    return false;
                }
                slot.queued = true;
            }
            true
        }
    }

    impl Drop for WaveOutStream {
        fn drop(&mut self) {
            unsafe {
                waveOutReset(self.handle);
                for slot in self.slots.iter_mut() {
                    if (slot.hdr.dw_flags & WHDR_PREPARED) != 0 {
                        waveOutUnprepareHeader(
                            self.handle,
                            &mut *slot.hdr,
                            size_of::<WaveHdr>() as u32,
                        );
                    }
                }
                waveOutClose(self.handle);
            }
        }
    }
}

#[cfg(windows)]
fn run_audio_worker(initial: AudioSnapshot, rx: Receiver<AudioCmd>) {
    use std::time::{Duration, Instant};

    let mut snap = initial;
    let mut synth = CozySynth::new(initial);
    let mut stream: Option<winmm::WaveOutStream> = None;
    let mut last_open_attempt = Instant::now() - Duration::from_secs(10);

    loop {
        // When silent and disabled, release audio device and park at 0% CPU!
        if stream.is_none() && !snap.should_output() {
            match rx.recv() {
                Ok(AudioCmd::Update(new_snap)) => {
                    snap = new_snap;
                    synth.update_snapshot(snap);
                }
                Ok(AudioCmd::Sfx(ev)) => {
                    synth.trigger_sfx(ev);
                }
                Ok(AudioCmd::Shutdown) | Err(_) => break,
            }
            continue;
        }

        // Drain all pending UI state updates & SFX triggers
        let mut should_exit = false;
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                AudioCmd::Update(new_snap) => {
                    snap = new_snap;
                    synth.update_snapshot(snap);
                }
                AudioCmd::Sfx(ev) => {
                    synth.trigger_sfx(ev);
                }
                AudioCmd::Shutdown => {
                    should_exit = true;
                    break;
                }
            }
        }
        if should_exit {
            break;
        }

        // Open WinMM device lazily (with backoff on headless / disconnected audio systems)
        if stream.is_none() && snap.should_output() {
            if last_open_attempt.elapsed() >= Duration::from_secs(2) {
                last_open_attempt = Instant::now();
                stream = winmm::WaveOutStream::open();
            }
            if stream.is_none() {
                thread::sleep(Duration::from_millis(80));
                continue;
            }
        }

        // Pump PCM buffers; if muted & smoothly faded out, release audio handle
        if let Some(ref mut out) = stream {
            if !out.pump(&mut synth) {
                stream = None;
                last_open_attempt = Instant::now();
                continue;
            }
            if synth.is_effectively_silent() {
                stream = None;
                continue;
            }
        }

        thread::sleep(Duration::from_millis(12));
    }
}

#[cfg(not(windows))]
fn run_audio_worker(initial: AudioSnapshot, rx: Receiver<AudioCmd>) {
    let mut synth = CozySynth::new(initial);
    while let Ok(cmd) = rx.recv() {
        match cmd {
            AudioCmd::Update(s) => synth.update_snapshot(s),
            AudioCmd::Sfx(ev) => synth.trigger_sfx(ev),
            AudioCmd::Shutdown => break,
        }
    }
}
