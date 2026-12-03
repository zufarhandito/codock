//! In-memory Cozy Room Hub for `codock-server`.
//!
//! Responsibilities:
//! - Room creation (friendly 6-char room codes, e.g., `PINUS7`) & public lobby discovery
//! - Free Biome Visiting (guests render Host's biome without modifying guest unlocks)
//! - Deterministic `visible_guest_ids` (up to 3 guests displayed alongside Host = 4 Anglers!)
//! - Ephemeral Room Chat (`VecDeque` capped at 12 messages, **100% destroyed when room closes**)
//! - Cozy Emotes, Quick Phrases, Live Pose Sync, Catch Broadcasts (with future Bait metadata)
//! - Per-player rate limits, Host Kick, Host Lock, and automatic Host failover on disconnect.

use crate::protocol::{
    is_valid_biome, is_valid_emote, quick_phrase_text, sanitize_line, BaitNetworkSummary,
    EphemeralChatDto, GuestAppearanceDto, PublicRoomSummary, RoomMemberDto, ServerMsg,
    MAX_CHAT_CHARS, MAX_EPHEMERAL_CHAT_HISTORY, MAX_ROOM_ROSTER, MAX_VISIBLE_GUESTS,
};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::UnboundedSender;

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Clone)]
pub struct ConnectedSession {
    #[allow(dead_code)]
    pub session_id: String,
    pub player_id: String,
    pub nickname: String,
    pub tier: String,
    pub appearance: GuestAppearanceDto,
    pub fishing_phase: String,
    pub is_focusing: bool,
    pub public_goal: Option<String>,
    pub room_code: Option<String>,
    pub tx: UnboundedSender<ServerMsg>,
    pub last_chat_at: Option<Instant>,
    pub last_emote_at: Option<Instant>,
}

impl ConnectedSession {
    fn to_member_dto(&self) -> RoomMemberDto {
        RoomMemberDto {
            player_id: self.player_id.clone(),
            nickname: self.nickname.clone(),
            tier: self.tier.clone(),
            appearance: self.appearance.clone(),
            fishing_phase: self.fishing_phase.clone(),
            is_focusing: self.is_focusing,
            public_goal: self.public_goal.clone(),
        }
    }
}

struct CozyRoom {
    room_code: String,
    host_session_id: String,
    biome_id: String,
    is_public: bool,
    locked: bool,
    max_members: usize,
    /// Ordered session IDs (preserves stable join order for Guest Slot #1..#3!)
    member_sessions: Vec<String>,
    /// 100% In-Memory Ephemeral Chat Ring Buffer — destroyed immediately when `CozyRoom` drops!
    ephemeral_chat: VecDeque<EphemeralChatDto>,
}

impl CozyRoom {
    /// Compute up to `MAX_VISIBLE_GUESTS` (3) non-host player_ids in stable join order.
    fn visible_guest_ids(&self, sessions: &HashMap<String, ConnectedSession>) -> Vec<String> {
        self.member_sessions
            .iter()
            .filter(|sid| *sid != &self.host_session_id)
            .filter_map(|sid| sessions.get(sid).map(|s| s.player_id.clone()))
            .take(MAX_VISIBLE_GUESTS)
            .collect()
    }

    fn host_player_id(&self, sessions: &HashMap<String, ConnectedSession>) -> String {
        sessions
            .get(&self.host_session_id)
            .map(|s| s.player_id.clone())
            .unwrap_or_default()
    }

    fn host_name(&self, sessions: &HashMap<String, ConnectedSession>) -> String {
        sessions
            .get(&self.host_session_id)
            .map(|s| s.nickname.clone())
            .unwrap_or_else(|| "Angler".to_string())
    }
}

struct HubInner {
    sessions: HashMap<String, ConnectedSession>,
    rooms: HashMap<String, CozyRoom>,
}

pub struct RoomHub {
    inner: Mutex<HubInner>,
}

impl RoomHub {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HubInner {
                sessions: HashMap::new(),
                rooms: HashMap::new(),
            }),
        }
    }

    pub fn metrics(&self) -> (usize, usize) {
        let Ok(g) = self.inner.lock() else {
            return (0, 0);
        };
        (g.sessions.len(), g.rooms.len())
    }

    pub fn register_session(
        &self,
        session_id: String,
        player_id: String,
        nickname: String,
        tier: String,
        appearance: GuestAppearanceDto,
        tx: UnboundedSender<ServerMsg>,
    ) -> Vec<PublicRoomSummary> {
        let mut g = self.inner.lock().unwrap();
        let clean_nick = {
            let s = sanitize_line(&nickname, 16);
            if s.is_empty() {
                "Angler".to_string()
            } else {
                s
            }
        };
        g.sessions.insert(
            session_id.clone(),
            ConnectedSession {
                session_id,
                player_id,
                nickname: clean_nick,
                tier,
                appearance,
                fishing_phase: "Waiting".to_string(),
                is_focusing: false,
                public_goal: None,
                room_code: None,
                tx,
                last_chat_at: None,
                last_emote_at: None,
            },
        );
        Self::collect_public_rooms(&g)
    }

    pub fn list_public_rooms(&self) -> Vec<PublicRoomSummary> {
        let g = self.inner.lock().unwrap();
        Self::collect_public_rooms(&g)
    }

    fn collect_public_rooms(g: &HubInner) -> Vec<PublicRoomSummary> {
        let mut out: Vec<PublicRoomSummary> = g
            .rooms
            .values()
            .filter(|r| r.is_public && !r.locked)
            .map(|r| PublicRoomSummary {
                room_code: r.room_code.clone(),
                host_name: r.host_name(&g.sessions),
                biome_id: r.biome_id.clone(),
                member_count: r.member_sessions.len(),
                max_members: r.max_members,
                locked: r.locked,
            })
            .collect();
        out.sort_by(|a, b| b.member_count.cmp(&a.member_count).then(a.room_code.cmp(&b.room_code)));
        out.truncate(12);
        out
    }

    fn generate_room_code(rooms: &HashMap<String, CozyRoom>) -> String {
        const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        for _ in 0..64 {
            let mut code = String::with_capacity(6);
            for _ in 0..6 {
                let idx = fastrand::usize(..CHARS.len());
                code.push(CHARS[idx] as char);
            }
            if !rooms.contains_key(&code) {
                return code;
            }
        }
        format!("CD{:04}", fastrand::u16(1000..9999))
    }

    fn send_to(sessions: &HashMap<String, ConnectedSession>, sid: &str, msg: ServerMsg) {
        if let Some(s) = sessions.get(sid) {
            let _ = s.tx.send(msg);
        }
    }

    fn broadcast_room(
        sessions: &HashMap<String, ConnectedSession>,
        room: &CozyRoom,
        exclude_sid: Option<&str>,
        msg: ServerMsg,
    ) {
        for sid in &room.member_sessions {
            if exclude_sid == Some(sid.as_str()) {
                continue;
            }
            if let Some(s) = sessions.get(sid) {
                let _ = s.tx.send(msg.clone());
            }
        }
    }

    fn build_snapshot(room: &CozyRoom, sessions: &HashMap<String, ConnectedSession>) -> ServerMsg {
        let members = room
            .member_sessions
            .iter()
            .filter_map(|sid| sessions.get(sid).map(|s| s.to_member_dto()))
            .collect();
        ServerMsg::RoomSnapshot {
            room_code: room.room_code.clone(),
            host_id: room.host_player_id(sessions),
            biome_id: room.biome_id.clone(),
            is_public: room.is_public,
            locked: room.locked,
            members,
            visible_guest_ids: room.visible_guest_ids(sessions),
            recent_chat: room.ephemeral_chat.iter().cloned().collect(),
        }
    }

    pub fn create_room(
        &self,
        session_id: &str,
        biome_id: String,
        is_public: bool,
        max_members: usize,
    ) {
        let mut g = self.inner.lock().unwrap();
        if !g.sessions.contains_key(session_id) {
            return;
        }
        // Leave any previous room cleanly first
        Self::leave_room_locked(&mut g, session_id);

        let clean_biome = if is_valid_biome(&biome_id) {
            biome_id
        } else {
            "cozy_riverbank".to_string()
        };
        let cap = max_members.clamp(2, MAX_ROOM_ROSTER);
        let code = Self::generate_room_code(&g.rooms);
        let room = CozyRoom {
            room_code: code.clone(),
            host_session_id: session_id.to_string(),
            biome_id: clean_biome,
            is_public,
            locked: false,
            max_members: cap,
            member_sessions: vec![session_id.to_string()],
            ephemeral_chat: VecDeque::with_capacity(MAX_EPHEMERAL_CHAT_HISTORY),
        };
        if let Some(sess) = g.sessions.get_mut(session_id) {
            sess.room_code = Some(code.clone());
        }
        let snap = Self::build_snapshot(&room, &g.sessions);
        g.rooms.insert(code, room);
        Self::send_to(&g.sessions, session_id, snap);
    }

    pub fn join_room(&self, session_id: &str, raw_code: &str) {
        let mut g = self.inner.lock().unwrap();
        if !g.sessions.contains_key(session_id) {
            return;
        }
        let code = raw_code.trim().to_ascii_uppercase();
        // Validate target room before leaving current room
        match g.rooms.get(&code) {
            None => {
                Self::send_to(
                    &g.sessions,
                    session_id,
                    ServerMsg::Error {
                        code: "room_not_found".to_string(),
                        message: format!("Room '{}' not found.", code),
                    },
                );
                return;
            }
            Some(r) if r.locked => {
                Self::send_to(
                    &g.sessions,
                    session_id,
                    ServerMsg::Error {
                        code: "room_locked".to_string(),
                        message: "This room is locked by the host.".to_string(),
                    },
                );
                return;
            }
            Some(r) if r.member_sessions.len() >= r.max_members => {
                Self::send_to(
                    &g.sessions,
                    session_id,
                    ServerMsg::Error {
                        code: "room_full".to_string(),
                        message: "This room is full.".to_string(),
                    },
                );
                return;
            }
            Some(r) if r.member_sessions.iter().any(|s| s == session_id) => {
                let snap = Self::build_snapshot(r, &g.sessions);
                Self::send_to(&g.sessions, session_id, snap);
                return;
            }
            _ => {}
        }

        Self::leave_room_locked(&mut g, session_id);
        let member_dto = match g.sessions.get_mut(session_id) {
            Some(sess) => {
                sess.room_code = Some(code.clone());
                sess.to_member_dto()
            }
            None => return,
        };

        let (snap, visible, existing_sids) = {
            let inner = &mut *g;
            let room = inner.rooms.get_mut(&code).unwrap();
            room.member_sessions.push(session_id.to_string());
            let visible = room.visible_guest_ids(&inner.sessions);
            let snap = Self::build_snapshot(room, &inner.sessions);
            let others: Vec<String> = room
                .member_sessions
                .iter()
                .filter(|s| s.as_str() != session_id)
                .cloned()
                .collect();
            (snap, visible, others)
        };

        Self::send_to(&g.sessions, session_id, snap);
        for other_sid in existing_sids {
            Self::send_to(
                &g.sessions,
                &other_sid,
                ServerMsg::MemberJoined {
                    member: member_dto.clone(),
                    visible_guest_ids: visible.clone(),
                },
            );
        }
    }

    pub fn leave_room(&self, session_id: &str) {
        let mut g = self.inner.lock().unwrap();
        Self::leave_room_locked(&mut g, session_id);
        Self::send_to(
            &g.sessions,
            session_id,
            ServerMsg::RoomClosed {
                reason: "left".to_string(),
            },
        );
    }

    pub fn disconnect_session(&self, session_id: &str) {
        let mut g = self.inner.lock().unwrap();
        Self::leave_room_locked(&mut g, session_id);
        g.sessions.remove(session_id);
    }

    fn leave_room_locked(g: &mut HubInner, session_id: &str) {
        let (old_code, leaving_player_id) = match g.sessions.get_mut(session_id) {
            Some(s) => (s.room_code.take(), s.player_id.clone()),
            None => return,
        };
        let Some(code) = old_code else {
            return;
        };
        let remove_room = if let Some(room) = g.rooms.get_mut(&code) {
            room.member_sessions.retain(|s| s != session_id);
            if room.member_sessions.is_empty() {
                // Explicitly clear ephemeral chat before dropping room!
                room.ephemeral_chat.clear();
                true
            } else {
                if room.host_session_id == session_id {
                    room.host_session_id = room.member_sessions[0].clone();
                }
                let new_host_id = room.host_player_id(&g.sessions);
                let visible = room.visible_guest_ids(&g.sessions);
                let msg = ServerMsg::MemberLeft {
                    player_id: leaving_player_id,
                    new_host_id,
                    visible_guest_ids: visible,
                };
                Self::broadcast_room(&g.sessions, room, None, msg);
                false
            }
        } else {
            false
        };
        if remove_room {
            // Room & its entire ephemeral_chat buffer are destroyed right here!
            g.rooms.remove(&code);
        }
    }

    pub fn host_switch_biome(&self, session_id: &str, biome_id: String) {
        if !is_valid_biome(&biome_id) {
            return;
        }
        let mut g = self.inner.lock().unwrap();
        let inner = &mut *g;
        let Some(code) = inner
            .sessions
            .get(session_id)
            .and_then(|s| s.room_code.clone())
        else {
            return;
        };
        if let Some(room) = inner.rooms.get_mut(&code) {
            if room.host_session_id != session_id {
                return;
            }
            room.biome_id = biome_id.clone();
            Self::broadcast_room(
                &inner.sessions,
                room,
                None,
                ServerMsg::RoomBiomeChanged { biome_id },
            );
        }
    }

    pub fn host_toggle_lock(&self, session_id: &str) {
        let mut g = self.inner.lock().unwrap();
        let inner = &mut *g;
        let Some(code) = inner
            .sessions
            .get(session_id)
            .and_then(|s| s.room_code.clone())
        else {
            return;
        };
        if let Some(room) = inner.rooms.get_mut(&code) {
            if room.host_session_id != session_id {
                return;
            }
            room.locked = !room.locked;
            let locked = room.locked;
            Self::broadcast_room(
                &inner.sessions,
                room,
                None,
                ServerMsg::RoomLockChanged { locked },
            );
        }
    }

    pub fn host_kick(&self, session_id: &str, target_player_id: &str) {
        let mut g = self.inner.lock().unwrap();
        let Some(code) = g.sessions.get(session_id).and_then(|s| s.room_code.clone()) else {
            return;
        };
        let target_sid = match g.rooms.get(&code) {
            Some(room) if room.host_session_id == session_id => room
                .member_sessions
                .iter()
                .find(|sid| {
                    sid.as_str() != session_id
                        && g.sessions
                            .get(sid.as_str())
                            .map(|s| s.player_id == target_player_id)
                            .unwrap_or(false)
                })
                .cloned(),
            _ => None,
        };
        if let Some(tsid) = target_sid {
            Self::leave_room_locked(&mut g, &tsid);
            Self::send_to(
                &g.sessions,
                &tsid,
                ServerMsg::RoomClosed {
                    reason: "kicked".to_string(),
                },
            );
        }
    }

    pub fn update_pose(
        &self,
        session_id: &str,
        fishing_phase: String,
        is_focusing: bool,
        public_goal: Option<String>,
        appearance: Option<GuestAppearanceDto>,
    ) {
        let mut g = self.inner.lock().unwrap();
        let clean_goal = public_goal
            .map(|s| sanitize_line(&s, 40))
            .filter(|s| !s.is_empty());
        let (code, player_id) = match g.sessions.get_mut(session_id) {
            Some(s) => {
                s.fishing_phase = sanitize_line(&fishing_phase, 16);
                s.is_focusing = is_focusing;
                s.public_goal = clean_goal.clone();
                if let Some(ref app) = appearance {
                    s.appearance = app.clone();
                }
                (s.room_code.clone(), s.player_id.clone())
            }
            None => return,
        };
        let Some(code) = code else {
            return;
        };
        if let Some(room) = g.rooms.get(&code) {
            Self::broadcast_room(
                &g.sessions,
                room,
                Some(session_id),
                ServerMsg::MemberPose {
                    player_id,
                    fishing_phase,
                    is_focusing,
                    public_goal: clean_goal,
                    appearance,
                },
            );
        }
    }

    pub fn report_catch(
        &self,
        session_id: &str,
        fish_id: String,
        weight_g: u32,
        grade: u8,
        bait: Option<BaitNetworkSummary>,
    ) {
        let g = self.inner.lock().unwrap();
        let Some(sess) = g.sessions.get(session_id) else {
            return;
        };
        let Some(code) = sess.room_code.as_ref() else {
            return;
        };
        if let Some(room) = g.rooms.get(code) {
            Self::broadcast_room(
                &g.sessions,
                room,
                Some(session_id),
                ServerMsg::MemberCatch {
                    player_id: sess.player_id.clone(),
                    nickname: sess.nickname.clone(),
                    fish_id: sanitize_line(&fish_id, 40),
                    weight_g: weight_g.min(50_000),
                    grade: grade.clamp(1, 3),
                    bait,
                },
            );
        }
    }

    pub fn send_emote(&self, session_id: &str, emote_id: String) {
        if !is_valid_emote(&emote_id) {
            return;
        }
        let mut g = self.inner.lock().unwrap();
        let now = Instant::now();
        let (code, player_id) = match g.sessions.get_mut(session_id) {
            Some(s) => {
                if let Some(prev) = s.last_emote_at {
                    if now.duration_since(prev).as_secs_f32() < 2.0 {
                        return;
                    }
                }
                s.last_emote_at = Some(now);
                (s.room_code.clone(), s.player_id.clone())
            }
            None => return,
        };
        let Some(code) = code else {
            return;
        };
        if let Some(room) = g.rooms.get(&code) {
            Self::broadcast_room(
                &g.sessions,
                room,
                None,
                ServerMsg::MemberEmote {
                    player_id,
                    emote_id,
                },
            );
        }
    }

    pub fn send_chat(&self, session_id: &str, raw_text: &str, phrase_id: Option<String>) {
        let text = if let Some(ref pid) = phrase_id {
            match quick_phrase_text(pid) {
                Some(t) => t.to_string(),
                None => return,
            }
        } else {
            sanitize_line(raw_text, MAX_CHAT_CHARS)
        };
        if text.is_empty() {
            return;
        }

        let mut g = self.inner.lock().unwrap();
        let now = Instant::now();
        let (code, player_id, nickname) = match g.sessions.get_mut(session_id) {
            Some(s) => {
                if let Some(prev) = s.last_chat_at {
                    if now.duration_since(prev).as_secs_f32() < 1.5 {
                        let _ = s.tx.send(ServerMsg::Error {
                            code: "rate_limited".to_string(),
                            message: "Slow down a bit before sending another message.".to_string(),
                        });
                        return;
                    }
                }
                s.last_chat_at = Some(now);
                (s.room_code.clone(), s.player_id.clone(), s.nickname.clone())
            }
            None => return,
        };
        let Some(code) = code else {
            return;
        };

        let entry = EphemeralChatDto {
            player_id,
            nickname,
            text,
            phrase_id,
            ts_unix: now_unix(),
        };

        if let Some(room) = g.rooms.get_mut(&code) {
            if room.ephemeral_chat.len() >= MAX_EPHEMERAL_CHAT_HISTORY {
                room.ephemeral_chat.pop_front();
            }
            room.ephemeral_chat.push_back(entry.clone());
        }
        if let Some(room) = g.rooms.get(&code) {
            Self::broadcast_room(&g.sessions, room, None, ServerMsg::MemberChat { entry });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

    #[test]
    fn test_room_host_plus_3_guests_and_ephemeral_chat_auto_destroy() {
        let hub = RoomHub::new();
        let (tx_h, mut rx_h) = mpsc::unbounded_channel();
        let (tx_1, mut rx_1) = mpsc::unbounded_channel();
        let (tx_2, _rx_2) = mpsc::unbounded_channel();
        let (tx_3, _rx_3) = mpsc::unbounded_channel();
        let (tx_4, _rx_4) = mpsc::unbounded_channel();

        hub.register_session("s0".into(), "host".into(), "Zufar".into(), "free".into(), Default::default(), tx_h);
        hub.register_session("s1".into(), "g1".into(), "Budi".into(), "free".into(), Default::default(), tx_1);
        hub.register_session("s2".into(), "g2".into(), "Siti".into(), "free".into(), Default::default(), tx_2);
        hub.register_session("s3".into(), "g3".into(), "Raka".into(), "free".into(), Default::default(), tx_3);
        hub.register_session("s4".into(), "g4".into(), "Dina".into(), "free".into(), Default::default(), tx_4);

        hub.create_room("s0", "frostpine_valley".into(), true, 8);
        let code = match rx_h.try_recv().unwrap() {
            ServerMsg::RoomSnapshot { room_code, biome_id, .. } => {
                assert_eq!(biome_id, "frostpine_valley");
                room_code
            }
            other => panic!("unexpected {other:?}"),
        };

        // 4 guests join -> visible_guest_ids capped strictly at 3 (Host + 3 visual!)
        for s in ["s1", "s2", "s3", "s4"] {
            hub.join_room(s, &code);
        }
        // Drain s1's snapshot & verify 1 host + 3 visible guest cap
        let mut saw_cap = false;
        while let Ok(msg) = rx_h.try_recv() {
            if let ServerMsg::MemberJoined { visible_guest_ids, .. } = msg {
                assert!(visible_guest_ids.len() <= 3);
                if visible_guest_ids.len() == 3 {
                    saw_cap = true;
                }
            }
        }
        assert!(saw_cap);

        // Ephemeral chat broadcast
        hub.send_chat("s0", "Halo Frostpine!", None);
        let mut got_chat = false;
        while let Ok(msg) = rx_1.try_recv() {
            if let ServerMsg::MemberChat { entry } = msg {
                assert_eq!(entry.text, "Halo Frostpine!");
                got_chat = true;
            }
        }
        assert!(got_chat);

        // Disconnect everyone -> room AND its ephemeral chat are completely destroyed!
        for s in ["s0", "s1", "s2", "s3", "s4"] {
            hub.disconnect_session(s);
        }
        assert_eq!(hub.metrics(), (0, 0));
    }

    #[test]
    fn test_host_controls_bait_catch_and_quick_phrase() {
        let hub = RoomHub::new();
        let (tx_h, mut rx_h) = mpsc::unbounded_channel();
        let (tx_g, mut rx_g) = mpsc::unbounded_channel();

        hub.register_session("sh".into(), "host".into(), "Zufar".into(), "free".into(), Default::default(), tx_h);
        hub.register_session("sg".into(), "guest".into(), "Ayu".into(), "free".into(), Default::default(), tx_g);

        hub.create_room("sh", "cozy_riverbank".into(), false, 8);
        let code = match rx_h.try_recv().unwrap() {
            ServerMsg::RoomSnapshot { room_code, .. } => room_code,
            other => panic!("unexpected {other:?}"),
        };
        hub.join_room("sg", &code);
        while rx_h.try_recv().is_ok() {}
        while rx_g.try_recv().is_ok() {}

        // Host switches biome to Frostpine Valley (guest visits freely!)
        hub.host_switch_biome("sh", "frostpine_valley".into());
        assert!(matches!(
            rx_g.try_recv().unwrap(),
            ServerMsg::RoomBiomeChanged { ref biome_id } if biome_id == "frostpine_valley"
        ));
        assert!(matches!(
            rx_h.try_recv().unwrap(),
            ServerMsg::RoomBiomeChanged { ref biome_id } if biome_id == "frostpine_valley"
        ));

        // Catch with future-proof BaitNetworkSummary
        hub.report_catch(
            "sg",
            "fish_snow_char".into(),
            640,
            4,
            Some(BaitNetworkSummary {
                bait_id: "craft_yuzu_krill".into(),
                bait_name: "Yuzu Krill".into(),
                base_id: Some("base_krill".into()),
                scent_id: Some("scent_yuzu".into()),
                additive_id: Some("add_glow".into()),
            }),
        );
        match rx_h.try_recv().unwrap() {
            ServerMsg::MemberCatch { fish_id, bait, .. } => {
                assert_eq!(fish_id, "fish_snow_char");
                assert_eq!(bait.unwrap().bait_name, "Yuzu Krill");
            }
            other => panic!("expected MemberCatch, got {other:?}"),
        }

        // Quick phrase & host kick
        hub.send_chat("sh", "Let's focus together!", Some("focus_go".into()));
        assert!(matches!(
            rx_g.try_recv().unwrap(),
            ServerMsg::MemberChat { ref entry } if entry.phrase_id.as_deref() == Some("focus_go")
        ));

        hub.host_kick("sh", "guest");
        assert!(matches!(
            rx_g.try_recv().unwrap(),
            ServerMsg::RoomClosed { ref reason } if reason == "kicked"
        ));
    }
}
