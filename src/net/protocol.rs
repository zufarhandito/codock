//! Shared Codock Multiplayer WebSocket JSON Protocol v1 (Desktop Client Mirror).
//!
//! IMPORTANT MAINTENANCE CONTRACT:
//! Keep this file in exact wire-format sync with `server/src/protocol.rs`!
//! Every new optional field MUST carry `#[serde(default)]` so older clients/servers stay compatible.

use serde::{Deserialize, Serialize};

use crate::core::i18n::Locale;
use crate::core::wardrobe::AnglerAppearance;

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_CHAT_CHARS: usize = 80;
pub const MAX_VISIBLE_GUESTS: usize = 3;
pub const MAX_EPHEMERAL_CHAT_HISTORY: usize = 12;

/// Compact Paper-Doll wardrobe + tackle snapshot synced so every guest renders
/// with their exact 8-slot Paper-Doll outfit + rod Lv.1-5, boat Lv.1-3 & bobber!
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GuestAppearanceDto {
    #[serde(default = "default_skin")]
    pub skin: String,
    #[serde(default = "default_hair")]
    pub hair: String,
    #[serde(default = "default_hat")]
    pub hat: String,
    #[serde(default = "default_shirt")]
    pub shirt: String,
    #[serde(default = "default_outer")]
    pub outer: String,
    #[serde(default = "default_scarf")]
    pub scarf: String,
    #[serde(default = "default_pants")]
    pub pants: String,
    #[serde(default = "default_boots")]
    pub boots: String,
    #[serde(default = "default_one")]
    pub rod_level: u8,
    #[serde(default = "default_one")]
    pub boat_level: u8,
    #[serde(default = "default_bobber")]
    pub bobber: String,
}

fn default_one() -> u8 {
    1
}
fn default_skin() -> String {
    "skin_peach".to_string()
}
fn default_hair() -> String {
    "hair_bark".to_string()
}
fn default_hat() -> String {
    "hat_straw".to_string()
}
fn default_shirt() -> String {
    "shirt_terracotta".to_string()
}
fn default_outer() -> String {
    "outer_overalls".to_string()
}
fn default_scarf() -> String {
    "scarf_terracotta".to_string()
}
fn default_pants() -> String {
    "pants_denim".to_string()
}
fn default_boots() -> String {
    "boots_cedar".to_string()
}
fn default_bobber() -> String {
    "bobber_classic".to_string()
}

impl Default for GuestAppearanceDto {
    fn default() -> Self {
        Self {
            skin: default_skin(),
            hair: default_hair(),
            hat: default_hat(),
            shirt: default_shirt(),
            outer: default_outer(),
            scarf: default_scarf(),
            pants: default_pants(),
            boots: default_boots(),
            rod_level: 1,
            boat_level: 1,
            bobber: default_bobber(),
        }
    }
}

impl GuestAppearanceDto {
    pub fn from_angler(
        app: &AnglerAppearance,
        rod_level: u8,
        boat_level: u8,
        bobber: &str,
    ) -> Self {
        Self {
            skin: app.skin.clone(),
            hair: app.hair.clone(),
            hat: app.hat.clone(),
            shirt: app.shirt.clone(),
            outer: app.outer.clone(),
            scarf: app.scarf.clone(),
            pants: app.pants.clone(),
            boots: app.boots.clone(),
            rod_level: rod_level.clamp(1, 5),
            boat_level: boat_level.clamp(1, 3),
            bobber: if bobber.is_empty() {
                default_bobber()
            } else {
                bobber.to_string()
            },
        }
    }

    pub fn to_angler(&self) -> AnglerAppearance {
        AnglerAppearance {
            skin: self.skin.clone(),
            hair: self.hair.clone(),
            hat: self.hat.clone(),
            shirt: self.shirt.clone(),
            outer: self.outer.clone(),
            scarf: self.scarf.clone(),
            pants: self.pants.clone(),
            boots: self.boots.clone(),
        }
    }
}

/// Future-proof Custom Bait Alchemy metadata carried on catches & future Open Craft Derbies.
/// Zero breaking changes when Phase M2 (Custom Bait Crafting / Racik Umpan) launches!
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct BaitNetworkSummary {
    #[serde(default)]
    pub bait_id: String,
    #[serde(default)]
    pub bait_name: String,
    #[serde(default)]
    pub base_id: Option<String>,
    #[serde(default)]
    pub scent_id: Option<String>,
    #[serde(default)]
    pub additive_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RoomMemberDto {
    pub player_id: String,
    pub nickname: String,
    #[serde(default)]
    pub tier: String,
    #[serde(default)]
    pub appearance: GuestAppearanceDto,
    #[serde(default)]
    pub fishing_phase: String,
    #[serde(default)]
    pub is_focusing: bool,
    #[serde(default)]
    pub public_goal: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EphemeralChatDto {
    pub player_id: String,
    pub nickname: String,
    pub text: String,
    #[serde(default)]
    pub phrase_id: Option<String>,
    pub ts_unix: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PublicRoomSummary {
    pub room_code: String,
    pub host_name: String,
    pub biome_id: String,
    pub member_count: usize,
    pub max_members: usize,
    pub locked: bool,
}

/// Messages sent from Codock desktop client -> `codock-server`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    Hello {
        #[serde(default = "default_proto")]
        protocol: u32,
        player_id: String,
        nickname: String,
        #[serde(default)]
        auth_provider: String,
        #[serde(default)]
        appearance: GuestAppearanceDto,
        #[serde(default)]
        client_version: String,
    },
    ListPublicRooms,
    CreateRoom {
        biome_id: String,
        #[serde(default)]
        is_public: bool,
        #[serde(default = "default_max_members")]
        max_members: usize,
    },
    JoinRoom {
        room_code: String,
    },
    LeaveRoom,
    HostSwitchBiome {
        biome_id: String,
    },
    HostToggleLock,
    HostKick {
        target_player_id: String,
    },
    UpdatePose {
        fishing_phase: String,
        #[serde(default)]
        is_focusing: bool,
        #[serde(default)]
        public_goal: Option<String>,
        #[serde(default)]
        appearance: Option<GuestAppearanceDto>,
    },
    ReportCatch {
        fish_id: String,
        weight_g: u32,
        grade: u8,
        #[serde(default)]
        bait: Option<BaitNetworkSummary>,
    },
    SendEmote {
        emote_id: String,
    },
    SendQuickPhrase {
        phrase_id: String,
    },
    SendChat {
        text: String,
    },
    Ping {
        ts_unix: i64,
    },
}

fn default_proto() -> u32 {
    PROTOCOL_VERSION
}

fn default_max_members() -> usize {
    8
}

/// Messages sent from `codock-server` -> Codock desktop client.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    Welcome {
        session_id: String,
        server_time_unix: i64,
        player_tier: String,
        #[serde(default)]
        public_rooms: Vec<PublicRoomSummary>,
    },
    PublicRoomsList {
        rooms: Vec<PublicRoomSummary>,
    },
    RoomSnapshot {
        room_code: String,
        host_id: String,
        biome_id: String,
        is_public: bool,
        locked: bool,
        members: Vec<RoomMemberDto>,
        visible_guest_ids: Vec<String>,
        recent_chat: Vec<EphemeralChatDto>,
    },
    MemberJoined {
        member: RoomMemberDto,
        visible_guest_ids: Vec<String>,
    },
    MemberLeft {
        player_id: String,
        new_host_id: String,
        visible_guest_ids: Vec<String>,
    },
    RoomBiomeChanged {
        biome_id: String,
    },
    RoomLockChanged {
        locked: bool,
    },
    MemberPose {
        player_id: String,
        fishing_phase: String,
        is_focusing: bool,
        #[serde(default)]
        public_goal: Option<String>,
        #[serde(default)]
        appearance: Option<GuestAppearanceDto>,
    },
    MemberCatch {
        player_id: String,
        nickname: String,
        fish_id: String,
        weight_g: u32,
        grade: u8,
        #[serde(default)]
        bait: Option<BaitNetworkSummary>,
    },
    MemberEmote {
        player_id: String,
        emote_id: String,
    },
    MemberChat {
        entry: EphemeralChatDto,
    },
    RoomClosed {
        reason: String,
    },
    Pong {
        ts_unix: i64,
    },
    Error {
        code: String,
        message: String,
    },
}

pub const EMOTE_IDS: &[(&str, &str)] = &[
    ("wave", "HI"),
    ("coffee", "COF"),
    ("fish", "FSH"),
    ("heart", "LUV"),
    ("focus", "FOC"),
    ("sparkle", "GG!"),
];

pub const QUICK_PHRASES: &[(&str, &str, &str)] = &[
    ("focus_go", "Let's focus!", "Ayo fokus!"),
    ("coffee_break", "Coffee break!", "Ngopi dulu!"),
    ("nice_catch", "Nice catch!", "Mantap ikannya!"),
    ("keep_going", "You got this!", "Semangat terus!"),
    ("hello_all", "Hello all!", "Halo semua!"),
    ("gg_session", "GG session!", "Mantap sesinya!"),
];

pub fn localized_quick_phrase(phrase_id: &str, locale: Locale) -> Option<&'static str> {
    QUICK_PHRASES
        .iter()
        .find(|(id, _, _)| *id == phrase_id)
        .map(|(_, en, id)| match locale {
            Locale::En => *en,
            Locale::Id => *id,
        })
}

pub fn sanitize_line(raw: &str, max_chars: usize) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string();
    cleaned.chars().take(max_chars).collect()
}
