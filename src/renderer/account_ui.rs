//! Module 1: Account Menu ("Angler Card") rendered inside the 360x240 Expanded Panel
//! strictly adhering to `Cozy Riverbank 24` palette and 1px `#241F2B` outlines.

use crate::assets::AssetBank;
use crate::core::i18n;
use crate::core::state::GameState;
use crate::renderer::font;
use crate::renderer::palette;
use crate::renderer::ui::{draw_button, HitRect, SyncSettingKind, UiAction};
use crate::renderer::Framebuffer;
use crate::sync::profile;
use crate::sync::SyncStatus;
use chrono::Utc;

pub fn sync_status_led_color(status: &SyncStatus) -> [u8; 4] {
    match status {
        SyncStatus::Synced => palette::SAGE_LEAF,
        SyncStatus::Connecting | SyncStatus::Syncing => palette::AMBER_GOLD,
        SyncStatus::Disconnected | SyncStatus::Offline { .. } => palette::MUTED_STONE,
        SyncStatus::AuthExpired | SyncStatus::Error(_) => palette::SOFT_BERRY,
    }
}

pub fn render_tab_profile(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);

    let Some(acc) = &state.sync_ui.account else {
        render_logged_out(fb, assets, state, s, hits);
        return;
    };

    // -------------------------------------------------------------------------
    // Left Column (x=10..186): Angler Identity Card + Sync Status + Actions
    // -------------------------------------------------------------------------
    fb.fill_rect(10, 42, 176, 79, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 42, 176, 79, palette::CEDAR_BASE);

    // 24x24 Pixelated Avatar (click to toggle Google Photo vs Mascot Si Kodock!)
    let av_x = 15;
    let av_y = 47;
    if state.save.settings.avatar_use_mascot {
        fb.fill_rect(av_x, av_y, 24, 24, palette::RIVER_SHALLOW);
        fb.stroke_rect(av_x, av_y, 24, 24, palette::INK_PLUM);
        fb.blit_sprite(assets.get("fx_frog"), 0, av_x + 4, av_y + 4, None);
    } else if let Some(rgba) = &acc.avatar_rgba_24x24 {
        fb.blit_rgba_block(av_x, av_y, 24, 24, rgba);
    } else {
        fb.fill_rect(av_x, av_y, 24, 24, palette::RIVER_SHALLOW);
        fb.stroke_rect(av_x, av_y, 24, 24, palette::INK_PLUM);
        fb.blit_sprite(assets.get("fx_frog"), 0, av_x + 4, av_y + 4, None);
    }
    hits.push(HitRect::new(av_x, av_y, 24, 24, UiAction::ToggleAvatarMascot));

    // Display Name & Email (masked when Meeting Stealth is active)
    font::draw_text_clipped(fb, 44, 48, 138, &acc.display_name, palette::INK_PLUM);
    let email_disp = if state.meeting_stealth_active {
        profile::mask_email(&acc.email)
    } else {
        acc.email.clone()
    };
    font::draw_text_clipped(fb, 44, 59, 138, &email_disp, palette::BARK_DARK);

    // Sync LED + Status Line
    let led_col = sync_status_led_color(&state.sync_ui.status);
    fb.fill_rect(15, 76, 6, 6, led_col);
    fb.stroke_rect(15, 76, 6, 6, palette::INK_PLUM);

    let status_lbl = match &state.sync_ui.status {
        SyncStatus::Synced => {
            if let Some(ts) = acc.last_sync_at {
                let mins = ((Utc::now().timestamp() - ts).max(0)) / 60;
                if mins == 0 {
                    "Synced (just now)".to_string()
                } else {
                    format!("Synced ({}m ago)", mins)
                }
            } else {
                "Synced".to_string()
            }
        }
        SyncStatus::Connecting => "Connecting...".to_string(),
        SyncStatus::Syncing => "Syncing...".to_string(),
        SyncStatus::Offline { queued } => format!("Offline ({} queued)", queued),
        SyncStatus::AuthExpired => "Auth Expired - Reconnect".to_string(),
        SyncStatus::Error(e) => format!("Err: {}", e),
        SyncStatus::Disconnected => "Offline".to_string(),
    };
    font::draw_text_clipped(fb, 25, 75, 156, &status_lbl, palette::INK_PLUM);

    // Granular Scope Warning OR Meeting Stealth / Almanac Stamp Summary
    if let Some(missing) = acc.granted_scopes.missing_permissions_summary() {
        fb.fill_rect(14, 87, 168, 13, palette::TERRACOTTA);
        fb.stroke_rect(14, 87, 168, 13, palette::INK_PLUM);
        font::draw_text_clipped(fb, 17, 90, 162, &missing, palette::CREAM_PAPER);
    } else if state.meeting_stealth_active {
        fb.fill_rect(14, 87, 168, 13, palette::DENIM_COZY);
        fb.stroke_rect(14, 87, 168, 13, palette::INK_PLUM);
        font::draw_text_clipped(fb, 17, 90, 162, "Meeting Stealth ON", palette::CREAM_PAPER);
    } else {
        let total_stamps: u32 = state.save.focus_stamps.values().sum();
        let summary = format!(
            "Stamps:{} | Cal:{} | Lists:{}",
            total_stamps,
            state.sync_ui.calendars.len(),
            state.sync_ui.task_lists.len()
        );
        font::draw_text_clipped(fb, 15, 90, 166, &summary, palette::CEDAR_BASE);
    }

    // Subtle tip: click avatar to switch mascot
    let av_hint = if state.save.settings.avatar_use_mascot {
        "Avatar: Si Kodock (click)"
    } else {
        "Avatar: Pixelated (click)"
    };
    font::draw_text_clipped(fb, 15, 107, 166, av_hint, palette::MUTED_STONE);

    // Action Buttons Row (y=124..140)
    let sync_btn_w = if state.sync_ui.mock_mode { 64 } else { 86 };
    let disc_btn_w = if state.sync_ui.mock_mode { 64 } else { 86 };
    draw_button(
        fb,
        10,
        124,
        sync_btn_w,
        16,
        s.sync_now,
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        UiAction::SyncNow,
    );
    draw_button(
        fb,
        10 + sync_btn_w + 4,
        124,
        disc_btn_w,
        16,
        s.disconnect,
        palette::TERRACOTTA,
        palette::CREAM_PAPER,
        hits,
        UiAction::DisconnectGoogle,
    );

    if state.sync_ui.mock_mode {
        let off_bg = if state.sync_ui.mock_offline {
            palette::SOFT_BERRY
        } else {
            palette::DENIM_COZY
        };
        let off_lbl = if state.sync_ui.mock_offline {
            "NET:0"
        } else {
            "NET:1"
        };
        draw_button(
            fb,
            10 + sync_btn_w + disc_btn_w + 8,
            124,
            40,
            16,
            off_lbl,
            off_bg,
            palette::CREAM_PAPER,
            hits,
            UiAction::ToggleMockOffline,
        );
    }

    // Divider
    fb.fill_rect(191, 42, 1, 98, palette::CEDAR_BASE);

    // -------------------------------------------------------------------------
    // Right Column (x=196..350): Independent Feature Toggles
    // -------------------------------------------------------------------------
    let toggles = [
        (
            s.toggle_cal,
            state.save.settings.google_calendar_enabled,
            SyncSettingKind::Calendar,
        ),
        (
            s.toggle_tasks,
            state.save.settings.google_tasks_enabled,
            SyncSettingKind::Tasks,
        ),
        (
            s.toggle_autofocus,
            state.save.settings.google_auto_focus_calendar,
            SyncSettingKind::AutoFocus,
        ),
        (
            s.toggle_cloud,
            state.save.settings.google_cloud_save_enabled,
            SyncSettingKind::CloudSave,
        ),
        (
            s.toggle_stealth,
            state.save.settings.meeting_stealth_enabled,
            SyncSettingKind::MeetingStealth,
        ),
    ];

    for (i, (label, is_on, kind)) in toggles.into_iter().enumerate() {
        let ry = 43 + (i as i32) * 19;
        fb.fill_rect(196, ry, 154, 17, palette::PARCHMENT_MID);
        fb.stroke_rect(196, ry, 154, 17, palette::CEDAR_BASE);
        font::draw_text_clipped(fb, 201, ry + 5, 100, label, palette::INK_PLUM);
        draw_button(
            fb,
            306,
            ry + 2,
            40,
            13,
            if is_on { s.on_lbl } else { s.off_lbl },
            if is_on {
                palette::SAGE_LEAF
            } else {
                palette::MUTED_STONE
            },
            if is_on {
                palette::INK_PLUM
            } else {
                palette::CREAM_PAPER
            },
            hits,
            UiAction::ToggleSyncSetting(kind),
        );
    }
}

fn render_logged_out(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    fb.fill_rect(10, 42, 340, 98, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 42, 340, 98, palette::CEDAR_BASE);

    // Mascot badge on left
    fb.fill_rect(18, 49, 36, 36, palette::RIVER_SHALLOW);
    fb.stroke_rect(18, 49, 36, 36, palette::INK_PLUM);
    fb.blit_sprite(assets.get("char_angler_idle"), 0, 20, 51, None);

    font::draw_text_clipped(fb, 62, 49, 280, s.profile_title, palette::BARK_DARK);
    font::draw_text_clipped(fb, 62, 61, 280, s.profile_guest_desc1, palette::INK_PLUM);
    font::draw_text_clipped(fb, 62, 71, 280, s.profile_guest_desc2, palette::INK_PLUM);
    font::draw_text_clipped(fb, 62, 81, 280, s.profile_guest_desc3, palette::INK_PLUM);

    let mode_note = if state.sync_ui.mock_mode {
        "MOCK MODE: Instant offline test (real SQLite DB)"
    } else {
        "Guest-first: works 100% offline. Zero backend server."
    };
    font::draw_text_clipped(fb, 18, 97, 324, mode_note, palette::CEDAR_BASE);

    let btn_lbl = if matches!(state.sync_ui.status, SyncStatus::Connecting) {
        "WAITING FOR BROWSER..."
    } else if state.sync_ui.mock_mode {
        s.connect_google_mock
    } else {
        s.connect_google
    };
    draw_button(
        fb,
        82,
        112,
        196,
        20,
        btn_lbl,
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        UiAction::ConnectGoogle,
    );
}
