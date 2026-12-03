//! Client-side Cozy Room Multiplayer state (Phase M1: Modul A).
//!
//! DESIGN INVARIANTS:
//! - Strictly 100% ephemeral chat: `ephemeral_chat` lives ONLY in RAM and is wiped
//!   immediately upon leaving/closing a room or disconnecting. Never written to `save.json` or SQLite!
//! - Host + 3 Guests visual cap (`MAX_VISIBLE_GUESTS = 3`), with full roster up to 12.
//! - Free Biome Visiting: `room_biome` temporarily overrides rendering/fishing/audio
//!   via `GameState::effective_biome()` WITHOUT unlocking or mutating `save.unlocked_biomes`!

use std::collections::VecDeque;

use crate::core::biome::BiomeId;
use crate::core::i18n::Locale;
use crate::net::protocol::{
    localized_quick_phrase, BaitNetworkSummary, ClientMsg, EphemeralChatDto, GuestAppearanceDto,
    PublicRoomSummary, RoomMemberDto, ServerMsg, MAX_EPHEMERAL_CHAT_HISTORY, MAX_VISIBLE_GUESTS,
};

pub const SPEECH_BUBBLE_SECS: f64 = 5.0;
pub const EMOTE_BUBBLE_SECS: f64 = 3.2;
pub const GUEST_CATCH_POPUP_SECS: f64 = 3.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStatus {
    Offline,
    Connecting,
    Connected,
    Reconnecting,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GuestCatchPopup {
    pub fish_id: String,
    pub weight_g: u32,
    pub grade: u8,
    pub bait: Option<BaitNetworkSummary>,
    pub timer: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GuestAnglerSlot {
    pub player_id: String,
    pub nickname: String,
    pub tier: String,
    pub appearance: GuestAppearanceDto,
    pub fishing_phase: String,
    pub is_focusing: bool,
    pub public_goal: Option<String>,
    pub active_emote: Option<(String, f64)>,
    pub active_bubble: Option<(String, f64)>,
    pub active_catch: Option<GuestCatchPopup>,
}

impl GuestAnglerSlot {
    pub fn from_member(m: RoomMemberDto) -> Self {
        Self {
            player_id: m.player_id,
            nickname: m.nickname,
            tier: m.tier,
            appearance: m.appearance,
            fishing_phase: if m.fishing_phase.is_empty() {
                "Waiting".to_string()
            } else {
                m.fishing_phase
            },
            is_focusing: m.is_focusing,
            public_goal: m.public_goal,
            active_emote: None,
            active_bubble: None,
            active_catch: None,
        }
    }

    pub fn tick(&mut self, dt: f64) {
        if let Some((_, t)) = &mut self.active_emote {
            *t -= dt;
            if *t <= 0.0 {
                self.active_emote = None;
            }
        }
        if let Some((_, t)) = &mut self.active_bubble {
            *t -= dt;
            if *t <= 0.0 {
                self.active_bubble = None;
            }
        }
        if let Some(c) = &mut self.active_catch {
            c.timer -= dt;
            if c.timer <= 0.0 {
                self.active_catch = None;
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum OutgoingNetAction {
    Connect {
        url: String,
        hello: ClientMsg,
    },
    Disconnect,
    Send(ClientMsg),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingRoomIntent {
    CreateRoom(bool),
    JoinRoom(String),
}

#[derive(Debug, Clone)]
pub struct MultiplayerState {
    pub status: ConnectionStatus,
    pub session_id: Option<String>,
    pub player_tier: String,
    pub local_player_id: String,
    pub room_code: Option<String>,
    pub host_id: Option<String>,
    /// Active room biome when inside a room (enables Free Biome Visiting without mutating save!).
    pub room_biome: Option<BiomeId>,
    pub room_is_public: bool,
    pub room_locked: bool,
    /// Full room roster (including self + host + all guests).
    pub members: Vec<GuestAnglerSlot>,
    /// Up to 3 guest `player_id`s rendered on the diorama alongside the local angler.
    pub visible_guest_ids: Vec<String>,
    /// 100% in-memory ephemeral room chat log — wiped on leave/close/disconnect!
    pub ephemeral_chat: VecDeque<EphemeralChatDto>,
    /// Public Cozy Rooms directory fetched from server.
    pub public_rooms: Vec<PublicRoomSummary>,
    /// Last transient error or status banner for WORLD -> PARTY UI.
    pub last_status_note: Option<String>,
    /// Ephemeral local speech bubble shown above the local player's own angler (5s).
    pub local_bubble: Option<(String, f64)>,
    /// Ephemeral local emote shown above the local player's own angler (3.2s).
    pub local_emote: Option<(String, f64)>,
    /// Editable input buffers for WORLD -> PARTY UI.
    pub join_code_input: String,
    pub chat_input: String,
    pub nick_input: String,
    pub server_url_input: String,
    /// Which Party text box is focused (`None`, `"nick"`, `"server"`, `"code"`, `"chat"`).
    pub focused_input: Option<&'static str>,
    /// Pending outgoing commands drained by `platform/windows.rs` into `NetHandle`.
    pub pending_actions: Vec<OutgoingNetAction>,
    /// Last synced pose hash so we only send `UpdatePose` when something actually changed.
    pub last_sent_pose_key: String,
    /// Keepalive ping timer.
    pub ping_accum: f64,
    /// Visual hover highlight for guest nameplate on the diorama (`player_id`).
    pub hovered_guest_id: Option<String>,
    /// Queued Create/Join room action executed automatically right after `ServerMsg::Welcome`.
    pub pending_room_intent: Option<PendingRoomIntent>,
    /// Optional toggle to reveal custom Server URL input for LAN / self-hosted servers.
    pub show_custom_host: bool,
}

impl Default for MultiplayerState {
    fn default() -> Self {
        Self {
            status: ConnectionStatus::Offline,
            session_id: None,
            player_tier: "free".to_string(),
            local_player_id: String::new(),
            room_code: None,
            host_id: None,
            room_biome: None,
            room_is_public: false,
            room_locked: false,
            members: Vec::new(),
            visible_guest_ids: Vec::new(),
            ephemeral_chat: VecDeque::new(),
            public_rooms: Vec::new(),
            last_status_note: None,
            local_bubble: None,
            local_emote: None,
            join_code_input: String::new(),
            chat_input: String::new(),
            nick_input: String::new(),
            server_url_input: String::new(),
            focused_input: None,
            pending_actions: Vec::new(),
            last_sent_pose_key: String::new(),
            ping_accum: 0.0,
            hovered_guest_id: None,
            pending_room_intent: None,
            show_custom_host: false,
        }
    }
}

impl MultiplayerState {
    pub fn in_room(&self) -> bool {
        self.room_code.is_some()
    }

    pub fn is_host(&self) -> bool {
        self.host_id
            .as_deref()
            .map(|h| !h.is_empty() && h == self.local_player_id)
            .unwrap_or(false)
    }

    /// Returns up to 3 OTHER anglers (excluding self) to render on the diorama!
    /// Prioritizes server-assigned `visible_guest_ids` (plus the Host if local player is a guest).
    pub fn visible_other_anglers(&self) -> Vec<&GuestAnglerSlot> {
        let mut out: Vec<&GuestAnglerSlot> = Vec::with_capacity(MAX_VISIBLE_GUESTS);
        // 1. If we are NOT the host, always show the Host first so we visit their spot!
        if let Some(host_id) = self.host_id.as_deref() {
            if host_id != self.local_player_id {
                if let Some(m) = self.members.iter().find(|m| m.player_id == host_id) {
                    out.push(m);
                }
            }
        }
        // 2. Next follow server's `visible_guest_ids` ordering
        for vid in &self.visible_guest_ids {
            if out.len() >= MAX_VISIBLE_GUESTS {
                break;
            }
            if vid == &self.local_player_id || out.iter().any(|x| &x.player_id == vid) {
                continue;
            }
            if let Some(m) = self.members.iter().find(|m| &m.player_id == vid) {
                out.push(m);
            }
        }
        // 3. Fallback fill from roster order if slots remain
        for m in &self.members {
            if out.len() >= MAX_VISIBLE_GUESTS {
                break;
            }
            if m.player_id == self.local_player_id
                || out.iter().any(|x| x.player_id == m.player_id)
            {
                continue;
            }
            out.push(m);
        }
        out
    }

    /// Wipes room state AND completely destroys the ephemeral in-memory chat buffer!
    pub fn clear_room(&mut self) {
        self.room_code = None;
        self.host_id = None;
        self.room_biome = None;
        self.room_is_public = false;
        self.room_locked = false;
        self.members.clear();
        self.visible_guest_ids.clear();
        self.ephemeral_chat.clear();
        self.local_bubble = None;
        self.local_emote = None;
        self.hovered_guest_id = None;
        self.last_sent_pose_key.clear();
    }

    pub fn tick(&mut self, dt: f64) {
        for m in &mut self.members {
            m.tick(dt);
        }
        if let Some((_, t)) = &mut self.local_bubble {
            *t -= dt;
            if *t <= 0.0 {
                self.local_bubble = None;
            }
        }
        if let Some((_, t)) = &mut self.local_emote {
            *t -= dt;
            if *t <= 0.0 {
                self.local_emote = None;
            }
        }
        if self.status == ConnectionStatus::Connected {
            self.ping_accum += dt;
            if self.ping_accum >= 25.0 {
                self.ping_accum = 0.0;
                let now = chrono::Utc::now().timestamp();
                self.pending_actions
                    .push(OutgoingNetAction::Send(ClientMsg::Ping { ts_unix: now }));
            }
        } else {
            self.ping_accum = 0.0;
        }
    }

    /// Apply an incoming `ServerMsg` and return `true` if a soft guest SFX should play.
    pub fn apply_server_msg(
        &mut self,
        msg: ServerMsg,
        locale: Locale,
        mute_chat: bool,
    ) -> Option<&'static str> {
        match msg {
            ServerMsg::Welcome {
                session_id,
                player_tier,
                public_rooms,
                ..
            } => {
                self.status = ConnectionStatus::Connected;
                self.session_id = Some(session_id);
                self.player_tier = player_tier;
                self.public_rooms = public_rooms;
                self.last_status_note = Some(match locale {
                    Locale::En => "Connected to Cozy Room Server!".to_string(),
                    Locale::Id => "Terhubung ke server Cozy Room!".to_string(),
                });
                None
            }
            ServerMsg::PublicRoomsList { rooms } => {
                self.public_rooms = rooms;
                None
            }
            ServerMsg::RoomSnapshot {
                room_code,
                host_id,
                biome_id,
                is_public,
                locked,
                members,
                visible_guest_ids,
                recent_chat,
            } => {
                self.room_code = Some(room_code);
                self.host_id = Some(host_id);
                self.room_biome = Some(BiomeId::from_id(&biome_id));
                self.room_is_public = is_public;
                self.room_locked = locked;
                self.members = members
                    .into_iter()
                    .map(GuestAnglerSlot::from_member)
                    .collect();
                self.visible_guest_ids = visible_guest_ids;
                self.ephemeral_chat.clear();
                for entry in recent_chat {
                    self.push_ephemeral_chat(entry, locale);
                }
                self.last_sent_pose_key.clear();
                Some("join")
            }
            ServerMsg::MemberJoined {
                member,
                visible_guest_ids,
            } => {
                if !self.members.iter().any(|m| m.player_id == member.player_id) {
                    self.members.push(GuestAnglerSlot::from_member(member));
                }
                self.visible_guest_ids = visible_guest_ids;
                Some("join")
            }
            ServerMsg::MemberLeft {
                player_id,
                new_host_id,
                visible_guest_ids,
            } => {
                self.members.retain(|m| m.player_id != player_id);
                if !new_host_id.is_empty() {
                    self.host_id = Some(new_host_id);
                }
                self.visible_guest_ids = visible_guest_ids;
                None
            }
            ServerMsg::RoomBiomeChanged { biome_id } => {
                self.room_biome = Some(BiomeId::from_id(&biome_id));
                Some("biome")
            }
            ServerMsg::RoomLockChanged { locked } => {
                self.room_locked = locked;
                None
            }
            ServerMsg::MemberPose {
                player_id,
                fishing_phase,
                is_focusing,
                public_goal,
                appearance,
            } => {
                if let Some(m) = self.members.iter_mut().find(|m| m.player_id == player_id) {
                    m.fishing_phase = fishing_phase;
                    m.is_focusing = is_focusing;
                    m.public_goal = public_goal;
                    if let Some(app) = appearance {
                        m.appearance = app;
                    }
                }
                None
            }
            ServerMsg::MemberCatch {
                player_id,
                fish_id,
                weight_g,
                grade,
                bait,
                ..
            } => {
                if let Some(m) = self.members.iter_mut().find(|m| m.player_id == player_id) {
                    m.active_catch = Some(GuestCatchPopup {
                        fish_id,
                        weight_g,
                        grade,
                        bait,
                        timer: GUEST_CATCH_POPUP_SECS,
                    });
                }
                if player_id != self.local_player_id {
                    Some("guest_catch")
                } else {
                    None
                }
            }
            ServerMsg::MemberEmote {
                player_id,
                emote_id,
            } => {
                if player_id == self.local_player_id {
                    self.local_emote = Some((emote_id, EMOTE_BUBBLE_SECS));
                } else if let Some(m) = self.members.iter_mut().find(|m| m.player_id == player_id) {
                    m.active_emote = Some((emote_id, EMOTE_BUBBLE_SECS));
                }
                if player_id != self.local_player_id {
                    Some("emote")
                } else {
                    None
                }
            }
            ServerMsg::MemberChat { entry } => {
                let display_text = entry
                    .phrase_id
                    .as_deref()
                    .and_then(|pid| localized_quick_phrase(pid, locale))
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| entry.text.clone());
                let sender = entry.player_id.clone();
                if !mute_chat {
                    if sender == self.local_player_id {
                        self.local_bubble = Some((display_text.clone(), SPEECH_BUBBLE_SECS));
                    } else if let Some(m) = self.members.iter_mut().find(|m| m.player_id == sender)
                    {
                        m.active_bubble = Some((display_text.clone(), SPEECH_BUBBLE_SECS));
                    }
                }
                self.push_ephemeral_chat(entry, locale);
                if sender != self.local_player_id && !mute_chat {
                    Some("chat")
                } else {
                    None
                }
            }
            ServerMsg::RoomClosed { reason } => {
                self.clear_room();
                self.last_status_note = Some(match (reason.as_str(), locale) {
                    ("kicked", Locale::Id) => "Kamu dikeluarkan dari room oleh Host.".to_string(),
                    ("kicked", Locale::En) => "Removed from room by Host.".to_string(),
                    (_, Locale::Id) => "Keluar dari room (chat sementara dihapus).".to_string(),
                    (_, Locale::En) => "Left room (ephemeral chat cleared).".to_string(),
                });
                None
            }
            ServerMsg::Pong { .. } => None,
            ServerMsg::Error { message, .. } => {
                self.last_status_note = Some(message);
                None
            }
        }
    }

    fn push_ephemeral_chat(&mut self, mut entry: EphemeralChatDto, locale: Locale) {
        if let Some(pid) = entry.phrase_id.as_deref() {
            if let Some(loc) = localized_quick_phrase(pid, locale) {
                entry.text = loc.to_string();
            }
        }
        self.ephemeral_chat.push_back(entry);
        while self.ephemeral_chat.len() > MAX_EPHEMERAL_CHAT_HISTORY {
            self.ephemeral_chat.pop_front();
        }
    }
}
