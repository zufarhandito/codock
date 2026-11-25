#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod core;
mod platform;
mod renderer;
mod storage;
mod sync;

use assets::AssetBank;
use core::config::{resolve_resource_root, GameConfig};
use core::i18n::Locale;
use core::state::{ActiveTab, FocusSubView, GameState, UiMode};
use renderer::ui;
use renderer::Framebuffer;
use std::path::Path;
use sync::SyncHandle;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let fast_demo = args.iter().any(|a| a == "--fast-demo");
    let mock_google = args.iter().any(|a| a == "--mock-google");
    let dump_preview = args.iter().any(|a| a == "--dump-preview");

    let root = resolve_resource_root();
    let cfg = GameConfig::load(&root);
    let assets = AssetBank::load_from_root(&root);
    let save_path = storage::default_save_path();
    let save = storage::load_save(&save_path);
    let locale = Locale::detect_os();

    let mut state = GameState::new(cfg, save.clone(), fast_demo, locale);
    state.sync_ui.mock_mode = mock_google;

    if dump_preview {
        dump_rust_ui_previews(&root, &assets, &mut state);
        return;
    }

    let db_path = storage::default_sync_db_path(mock_google);
    let avatar_dir = storage::default_avatar_dir();
    let sync_handle = SyncHandle::spawn(
        root,
        db_path,
        avatar_dir,
        save_path.clone(),
        save,
        state.sync_feature_flags(),
        mock_google,
    );

    if let Err(err) = platform::run_app(state, assets, save_path, sync_handle) {
        eprintln!("Codock error: {err}");
    }
}

fn save_fb_png_2x(fb: &Framebuffer, path: &Path) {
    let scale = 2usize;
    let out_w = (fb.width as usize) * scale;
    let out_h = (fb.height as usize) * scale;
    let mut rgba = vec![0u8; out_w * out_h * 4];
    for y in 0..fb.height as usize {
        for x in 0..fb.width as usize {
            let si = (y * fb.width as usize + x) * 4;
            let px = &fb.pixels[si..si + 4];
            for dy in 0..scale {
                for dx in 0..scale {
                    let di = ((y * scale + dy) * out_w + (x * scale + dx)) * 4;
                    rgba[di..di + 4].copy_from_slice(px);
                }
            }
        }
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(file) = std::fs::File::create(path) {
        let w = std::io::BufWriter::new(file);
        let mut encoder = png::Encoder::new(w, out_w as u32, out_h as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        if let Ok(mut writer) = encoder.write_header() {
            let _ = writer.write_image_data(&rgba);
        }
    }
}

fn dump_rust_ui_previews(root: &Path, assets: &AssetBank, state: &mut GameState) {
    let mut fb = Framebuffer::new(180, 90);
    let mut hits = Vec::new();
    let preview_dir = root.join("preview");

    // Seed sample catches (including Phase 3A Trophy grades & new species) for visual inspection
    state.save.basket.push(core::state::BasketItem {
        item_id: "fish_carp".to_string(),
        weight_g: 460,
        grade: 1,
    });
    state.save.basket.push(core::state::BasketItem {
        item_id: "fish_trout".to_string(),
        weight_g: 910,
        grade: 2,
    });
    state.save.basket.push(core::state::BasketItem {
        item_id: "fish_spirit_koi".to_string(),
        weight_g: 3120,
        grade: 3,
    });
    for (id, cnt, max_w, best_g) in [
        ("fish_carp", 4, 620, 2),
        ("fish_loach", 3, 215, 3),
        ("fish_bluegill", 2, 380, 2),
        ("fish_trout", 2, 910, 2),
        ("fish_eel", 1, 980, 2),
        ("fish_arowana", 1, 2380, 3),
        ("fish_turtle", 1, 1850, 2),
        ("fish_spirit_koi", 1, 3120, 3),
    ] {
        let e = state.save.collection.entry(id.to_string()).or_default();
        e.caught_count = cnt;
        e.max_weight_g = max_w;
        e.best_grade = best_g;
    }
    state.save.stats.perfect_hooks = 5;
    state.timer.running = true;
    state.tick(0.6);

    // 1. Peek mode (180x90)
    state.ui_mode = UiMode::Minimized;
    state.hovered = true;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_peek_2x.png"));

    // 1b. Phase 3A — Trophy Mythic Catch Celebration (Quick-Hook + *** + sparkles!)
    state.hovered = false;
    state.fishing.phase = core::fishing::FishingPhase::Caught {
        item_id: "fish_spirit_koi".to_string(),
        sprite_id: "fish_spirit_koi".to_string(),
        rarity: "Mythic".to_string(),
        used_star_bait: true,
        grade: 3,
        perfect_hook: true,
        is_new_species: true,
        is_new_record: false,
    };
    state.fishing.phase_elapsed = 0.7;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_catch_trophy_2x.png"));
    state.fishing.phase = core::fishing::FishingPhase::Waiting;

    // 2. Expanded Tab 1 (Focus & Local Tasks)
    state.ui_mode = UiMode::Expanded;
    state.active_tab = ActiveTab::FocusTasks;
    state.focus_sub_view = FocusSubView::Tasks;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_focus_2x.png"));

    // 3. Expanded Tab 2 (Basket & Market with Trophy Stars)
    state.active_tab = ActiveTab::BasketMarket;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_market_2x.png"));

    // 4. Expanded Tab 3 (Fishpedia Page 1 & Page 2 + Settings)
    state.active_tab = ActiveTab::LogSettings;
    state.log_page = 0;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_log_2x.png"));

    state.log_page = 1;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_log_p2_2x.png"));
    state.log_page = 0;

    // 5. Phase 2A — Tab 4 Profile (Guest / Logged-Out)
    state.sync_ui.mock_mode = true;
    state.active_tab = ActiveTab::Profile;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_profile_guest_2x.png"));

    // 6. Phase 2A — Seed Mock Google Connected state for Profile, Compact Agenda & Google Tasks previews
    let mock = sync::mock::MockGoogleBackend::new();
    let avatar_rgba = sync::profile::generate_mock_angler_avatar_24x24();
    state.sync_ui.account = Some(sync::GoogleAccountView {
        sub: sync::mock::MOCK_SUB.to_string(),
        email: "angler@example.com".to_string(),
        display_name: "Codock Angler".to_string(),
        granted_scopes: sync::oauth::GrantedScopes::full_mock(),
        avatar_rgba_24x24: Some(avatar_rgba),
        last_sync_at: Some(chrono::Utc::now().timestamp()),
    });
    state.sync_ui.status = sync::SyncStatus::Synced;
    state.sync_ui.calendars = mock.calendars;
    state.sync_ui.events = mock.events;
    state.sync_ui.task_lists = mock.task_lists;
    state.sync_ui.google_tasks = mock.tasks;
    state.sync_ui.selected_task_list_id = Some("mock_list_primary".to_string());

    state.active_tab = ActiveTab::Profile;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_profile_connected_2x.png"));

    // 7. Phase 2A — Compact Agenda inside Tab 1
    state.active_tab = ActiveTab::FocusTasks;
    state.focus_sub_view = FocusSubView::Agenda;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_agenda_2x.png"));

    // 8. Phase 2A — Google Tasks switcher inside Tab 1
    state.focus_sub_view = FocusSubView::Tasks;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_gtasks_2x.png"));

    // 9. Phase 2B — Angler's Almanac (Month Grid, Week Schedule, Event Editor Modal)
    let today = chrono::Local::now().date_naive();
    state
        .save
        .focus_stamps
        .insert(today.format("%Y-%m-%d").to_string(), 3);
    state.save.focus_stamps.insert(
        (today - chrono::Duration::days(1))
            .format("%Y-%m-%d")
            .to_string(),
        1,
    );
    state.save.focus_stamps.insert(
        (today - chrono::Duration::days(3))
            .format("%Y-%m-%d")
            .to_string(),
        2,
    );

    let mut almanac = renderer::almanac_ui::AlmanacState::new(2);
    let mut almanac_fb = Framebuffer::new(
        renderer::almanac_ui::ALMANAC_W,
        renderer::almanac_ui::ALMANAC_H,
    );
    let mut almanac_hits = Vec::new();

    // 9a. Month View
    almanac.view = renderer::almanac_ui::AlmanacView::Month;
    renderer::almanac_ui::render_almanac(&mut almanac_fb, assets, state, &almanac, &mut almanac_hits);
    save_fb_png_2x(&almanac_fb, &preview_dir.join("rust_almanac_month_2x.png"));

    // 9b. Week View (scroll to include current mock events neatly)
    almanac.view = renderer::almanac_ui::AlmanacView::Week;
    let now_h = chrono::Timelike::hour(&chrono::Local::now());
    almanac.week_start_hour = now_h.saturating_sub(2).min(13);
    renderer::almanac_ui::render_almanac(&mut almanac_fb, assets, state, &almanac, &mut almanac_hits);
    save_fb_png_2x(&almanac_fb, &preview_dir.join("rust_almanac_week_2x.png"));

    // 9c. Event Editor Modal (editing the mock Team Standup with Google Meet + Recurring flag)
    almanac.view = renderer::almanac_ui::AlmanacView::Month;
    almanac.open_edit_event(state, "gcal:work@codock.dev:mock_ev_2");
    renderer::almanac_ui::render_almanac(&mut almanac_fb, assets, state, &almanac, &mut almanac_hits);
    save_fb_png_2x(&almanac_fb, &preview_dir.join("rust_almanac_editor_2x.png"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::economy;
    use crate::core::fishing::FishingMachine;
    use crate::core::state::{SaveData, TaskItem, TimeOfDay};
    use crate::core::timer::{FocusTimer, TimerEvent, TimerPhase};
    use crate::sync::db::{CalendarEventRow, SyncDb};
    use crate::sync::drive_save::{
        apply_cloud_save_with_backup, decide_cloud_merge, CloudMergeDecision,
    };
    use crate::sync::oauth::{
        generate_pkce, parse_and_validate_callback, pkce_s256_challenge, GrantedScopes,
    };
    use crate::sync::profile::{
        mask_email, pixelize_rgba_to_24x24, AVATAR_SIZE, COZY_RIVERBANK_24,
    };

    #[test]
    fn test_weighted_fishing_rng_and_luck_distribution() {
        let cfg = GameConfig::embedded_default();
        let mut rng_low = fastrand::Rng::with_seed(42);
        let mut rng_high = fastrand::Rng::with_seed(42);

        let trials = 4000;
        let mut rare_low = 0u32;
        let mut rare_high = 0u32;
        for _ in 0..trials {
            let low = FishingMachine::roll_catch(&cfg, TimeOfDay::Day, 0.0, false, &mut rng_low);
            if low.item_id == "fish_koi" || low.item_id == "fish_golden_carp" {
                rare_low += 1;
            }
            let high = FishingMachine::roll_catch(&cfg, TimeOfDay::Day, 0.85, true, &mut rng_high);
            if high.item_id == "fish_koi" || high.item_id == "fish_golden_carp" {
                rare_high += 1;
            }
        }
        assert!(
            rare_high > rare_low * 2,
            "High luck + star bait should substantially boost rare drops (low={rare_low}, high={rare_high})"
        );

        let day_w = FishingMachine::effective_weights(&cfg, TimeOfDay::Day, 0.0);
        let night_w = FishingMachine::effective_weights(&cfg, TimeOfDay::Night, 0.0);
        let morning_w = FishingMachine::effective_weights(&cfg, TimeOfDay::Morning, 0.0);
        let get_w = |tbl: &[(&core::config::ItemDef, f64)], id: &str| {
            tbl.iter().find(|(it, _)| it.id == id).unwrap().1
        };
        assert!(get_w(&night_w, "fish_catfish") > get_w(&day_w, "fish_catfish"));
        assert!(get_w(&morning_w, "fish_snakehead") > get_w(&day_w, "fish_snakehead"));
    }

    #[test]
    fn test_focus_timer_transition_and_bonus_coins() {
        let cfg = GameConfig::embedded_default();
        let mut timer = FocusTimer::new(25, 5, true, &cfg); // fast_demo: 60s focus, 20s break
        assert_eq!(timer.phase, TimerPhase::Focus);
        timer.toggle();

        let events = timer.tick(61.0, &cfg);
        assert_eq!(timer.phase, TimerPhase::Break);
        assert!(events.contains(&TimerEvent::FocusSessionCompleted {
            bonus_coins: cfg.session_completion_bonus_coins,
            linked_event_id: None,
        }));

        // Luck bonus caps at 0.50
        timer.phase = TimerPhase::Focus;
        timer.session_focus_secs = 90.0 * 60.0;
        assert!((timer.focus_luck_bonus() - 0.50).abs() < 1e-6);
    }

    #[test]
    fn test_daily_market_deterministic_and_30_percent_bonus() {
        let cfg = GameConfig::embedded_default();
        let f1 = economy::daily_featured_fish_id("2026-11-25", &cfg);
        let f2 = economy::daily_featured_fish_id("2026-11-25", &cfg);
        assert_eq!(f1, f2, "Daily featured fish must be deterministic per date");

        let base = cfg.find_item(&f1).unwrap().base_price;
        let boosted = economy::sell_price_for_item(&f1, &f1, &cfg);
        let expected = ((base as f64) * 1.3).round() as u32;
        assert_eq!(boosted, expected);

        let non_featured = cfg
            .fish_items()
            .into_iter()
            .find(|it| it.id != f1)
            .unwrap();
        assert_eq!(
            economy::sell_price_for_item(&non_featured.id, &f1, &cfg),
            non_featured.base_price
        );
    }

    #[test]
    fn test_task_reward_once_and_no_double_farming() {
        let cfg = GameConfig::embedded_default();
        let mut save = SaveData::default();
        save.coins = 10;
        save.bait_counts.insert("bait_star".to_string(), 0);
        save.tasks = vec![TaskItem {
            id: "unique_task".to_string(),
            title: "Write tests".to_string(),
            completed: false,
            rewarded: false,
        }];

        let first = economy::toggle_task_complete(&mut save, "unique_task", &cfg);
        assert!(first);
        assert_eq!(save.coins, 15);
        assert_eq!(*save.bait_counts.get("bait_star").unwrap(), 1);

        assert!(!economy::toggle_task_complete(&mut save, "unique_task", &cfg));
        assert!(!economy::toggle_task_complete(&mut save, "unique_task", &cfg));
        assert_eq!(save.coins, 15);
        assert_eq!(*save.bait_counts.get("bait_star").unwrap(), 1);
    }

    #[test]
    fn test_json_save_load_roundtrip() {
        let mut save = SaveData::default();
        save.coins = 175;
        save.rod_level = 2;
        save.basket_level = 2;
        save.equipped_bait = "bait_star".to_string();
        save.basket.push(core::state::BasketItem {
            item_id: "fish_golden_carp".to_string(),
            weight_g: 1540,
            grade: 2,
        });

        let tmp = std::env::temp_dir().join("codock_test_roundtrip_save.json");
        storage::write_save_atomic(&tmp, &save).expect("atomic save must succeed");
        let loaded = storage::load_save(&tmp);
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(save, loaded);
    }

    #[test]
    fn test_asset_manifest_and_hard_alpha_hit_test() {
        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        assert_eq!(
            bank.sprites.len(),
            48,
            "All 48 modular sprites (12 fish species + scenery + wildlife + UI) must load"
        );
        assert_eq!(bank.fallback_count, 0, "Zero missing-asset fallbacks expected");

        let cfg = GameConfig::load(&root);
        let state = GameState::new(cfg, SaveData::default(), false, Locale::En);
        let mut fb = Framebuffer::new(180, 90);
        let mut hits = Vec::new();
        ui::render_app(&mut fb, &bank, &state, &mut hits);

        assert!(!fb.hit_test_scaled(10, 10, 2), "Empty sky pixel must pass clicks through");
        assert!(!fb.hit_test_scaled(0, 140, 2), "Far-left outer edge must remain transparent");
        assert!(!fb.hit_test_scaled(358, 140, 2), "Far-right outer edge must remain transparent");
        assert!(fb.hit_test_scaled(80, 140, 2), "Solid water pixel must capture clicks");
        assert!(fb.hit_test_scaled(180, 174, 2), "Progress bar must capture clicks");
    }

    // =========================================================================
    // Build 2 Mandatory Automated Tests (Section 7 of Google Integration Spec)
    // =========================================================================

    #[test]
    fn test_pkce_s256_vector_and_oauth_state_validation() {
        // RFC 7636 Appendix B official test vector
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let expected_challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
        assert_eq!(pkce_s256_challenge(verifier), expected_challenge);

        // Fresh random PKCE generation
        let pkce = generate_pkce().expect("PKCE RNG must succeed");
        assert!(pkce.code_verifier.len() >= 43);
        assert_eq!(pkce_s256_challenge(&pkce.code_verifier), pkce.code_challenge);

        // Valid OAuth callback with matching state
        let ok_url = format!("/callback?state={}&code=auth_code_123", pkce.state);
        assert_eq!(
            parse_and_validate_callback(&ok_url, &pkce.state).unwrap(),
            "auth_code_123"
        );

        // State mismatch MUST fail (CSRF protection)
        let bad_url = "/callback?state=wrong_state&code=auth_code_123";
        assert!(parse_and_validate_callback(bad_url, &pkce.state).is_err());

        // User denied consent MUST fail cleanly
        let denied_url = format!("/callback?state={}&error=access_denied", pkce.state);
        assert!(parse_and_validate_callback(&denied_url, &pkce.state).is_err());
    }

    #[test]
    fn test_granular_consent_scope_parser() {
        // User unchecked Calendar & Drive, only allowed Profile + Tasks
        let partial = GrantedScopes::parse(
            "openid email profile https://www.googleapis.com/auth/tasks",
        );
        assert!(partial.profile);
        assert!(partial.tasks);
        assert!(!partial.calendar_events);
        assert!(!partial.calendar_list);
        assert!(!partial.drive_appdata);
        assert!(!partial.can_sync_calendar());
        let warn = partial
            .missing_permissions_summary()
            .expect("should report missing permissions");
        assert!(warn.contains("Calendar"));
        assert!(warn.contains("Cloud Save"));

        // Empty scope string never panics
        let empty = GrantedScopes::parse("");
        assert!(!empty.profile && !empty.tasks && !empty.can_sync_calendar());

        // Full mock scopes have zero missing permissions
        let full = GrantedScopes::full_mock();
        assert!(full.can_sync_calendar() && full.tasks && full.drive_appdata);
        assert!(full.missing_permissions_summary().is_none());
    }

    #[test]
    fn test_sqlite_outbox_enqueue_flush_and_conflict_handling() {
        let db = SyncDb::open_in_memory().expect("in-memory sqlite must open");
        let sub = "sub-test-001";

        // 1. Insert dirty local event & enqueue outbox
        let local_ev = CalendarEventRow {
            local_id: "gcal:primary:ev1".to_string(),
            google_event_id: Some("ev1".to_string()),
            recurring_event_id: None,
            account_sub: sub.to_string(),
            calendar_id: "primary".to_string(),
            summary: "Local Offline Edit".to_string(),
            description: None,
            location: None,
            start_iso: "2026-11-25T10:00:00+07:00".to_string(),
            end_iso: "2026-11-25T11:00:00+07:00".to_string(),
            is_all_day: false,
            status: "confirmed".to_string(),
            hangout_link: None,
            etag: Some("\"etag-v1\"".to_string()),
            updated_at: None,
            is_dirty: true,
        };
        db.upsert_event(&local_ev).unwrap();
        let outbox_id = db
            .enqueue_outbox(sub, "calendar_event", "update", &local_ev.local_id, "{}", 1000)
            .unwrap();
        assert_eq!(db.outbox_count(sub).unwrap(), 1);

        // 2. While dirty, remote pull MUST NOT clobber the local un-flushed edit
        let mut server_ev = local_ev.clone();
        server_ev.summary = "Server Newer Version".to_string();
        server_ev.etag = Some("\"etag-v2\"".to_string());
        server_ev.is_dirty = false;
        db.replace_clean_events_for_calendar(sub, "primary", &[server_ev.clone()])
            .unwrap();
        assert_eq!(
            db.get_event(&local_ev.local_id).unwrap().unwrap().summary,
            "Local Offline Edit"
        );

        // 3. Simulate 409/412 conflict resolution: clear dirty flag, drop stale outbox, re-fetch server version
        db.increment_outbox_retry(outbox_id).unwrap();
        assert_eq!(db.list_outbox(sub).unwrap()[0].retry_count, 1);
        let mut cleared = local_ev.clone();
        cleared.is_dirty = false;
        db.upsert_event(&cleared).unwrap();
        db.remove_outbox(outbox_id).unwrap();
        assert_eq!(db.outbox_count(sub).unwrap(), 0);

        db.replace_clean_events_for_calendar(sub, "primary", &[server_ev])
            .unwrap();
        assert_eq!(
            db.get_event(&local_ev.local_id).unwrap().unwrap().summary,
            "Server Newer Version"
        );
    }

    #[test]
    fn test_anti_double_reward_external_google_tasks() {
        let db = SyncDb::open_in_memory().expect("in-memory sqlite must open");
        let sub = "sub-test-002";

        // First completion on phone or desktop -> rewards ONCE
        assert!(db.claim_external_task_reward(sub, "gtask_99", 1000).unwrap());
        // Re-syncing or uncheck+recheck -> NEVER rewards a second time
        assert!(!db.claim_external_task_reward(sub, "gtask_99", 2000).unwrap());
        assert!(!db.claim_external_task_reward(sub, "gtask_99", 3000).unwrap());
        // Different Google account (`sub`) gets its own isolated key
        assert!(db
            .claim_external_task_reward("sub-other-003", "gtask_99", 3000)
            .unwrap());
    }

    #[test]
    fn test_cloud_save_timestamp_merge_and_backup_preservation() {
        // Fresh default local + progressed cloud -> PullCloud
        let fresh_local = SaveData::default();
        let mut cloud = SaveData::default();
        cloud.coins = 250;
        cloud.stats.total_focus_minutes = 120;
        cloud.updated_at = 2000;
        assert_eq!(decide_cloud_merge(&fresh_local, &cloud), CloudMergeDecision::PullCloud);

        // Offline local has higher focus minutes than newer cloud -> PushLocal (never wipe progress!)
        let mut offline_local = SaveData::default();
        offline_local.stats.total_focus_minutes = 200;
        offline_local.updated_at = 1500;
        assert_eq!(
            decide_cloud_merge(&offline_local, &cloud),
            CloudMergeDecision::PushLocal
        );

        // Cloud is newer AND has >= focus minutes -> PullCloud with save_data.backup.json preserved
        let mut older_local = SaveData::default();
        older_local.coins = 90;
        older_local.stats.total_focus_minutes = 60;
        older_local.updated_at = 1000;
        assert_eq!(decide_cloud_merge(&older_local, &cloud), CloudMergeDecision::PullCloud);

        let dir = std::env::temp_dir().join("codock_cloud_merge_test");
        let _ = std::fs::remove_dir_all(&dir);
        let save_path = dir.join("save_data.json");
        let backup_path = dir.join("save_data.backup.json");
        storage::write_save_atomic(&save_path, &older_local).unwrap();

        apply_cloud_save_with_backup(&save_path, &cloud).unwrap();
        assert!(backup_path.exists(), "save_data.backup.json must be created before overwrite");
        assert_eq!(storage::load_save(&backup_path), older_local);
        assert_eq!(storage::load_save(&save_path), cloud);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_avatar_pixelation_and_strict_cozy_riverbank_24_clamping() {
        // Construct a noisy 64x48 non-palette RGBA source including pure #000000 and neon magenta
        let w = 64u32;
        let h = 48u32;
        let mut src = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                src[i] = ((x * 17) % 256) as u8;
                src[i + 1] = ((y * 29) % 256) as u8;
                src[i + 2] = (((x + y) * 13) % 256) as u8;
                src[i + 3] = 255;
            }
        }
        // Inject pure #000000 pixel to ensure it is clamped away from pure black
        src[0..4].copy_from_slice(&[0, 0, 0, 255]);

        let out = pixelize_rgba_to_24x24(w, h, &src);
        assert_eq!(out.len(), (AVATAR_SIZE * AVATAR_SIZE * 4) as usize);

        for y in 0..AVATAR_SIZE {
            for x in 0..AVATAR_SIZE {
                let i = ((y * AVATAR_SIZE + x) * 4) as usize;
                let px = [out[i], out[i + 1], out[i + 2], out[i + 3]];
                assert_eq!(px[3], 255, "Avatar must enforce hard alpha 255");
                assert_ne!(px, [0, 0, 0, 255], "Pure #000000 is strictly forbidden");
                assert!(
                    COZY_RIVERBANK_24.contains(&px),
                    "Pixel ({x},{y}) = {px:?} must belong strictly to Cozy Riverbank 24"
                );
                if x == 0 || y == 0 || x == AVATAR_SIZE - 1 || y == AVATAR_SIZE - 1 {
                    assert_eq!(px, crate::renderer::palette::INK_PLUM);
                }
            }
        }

        // Verify email masking for Meeting Stealth mode
        assert_eq!(mask_email("angler@gmail.com"), "a***@gmail.com");
    }

    #[test]
    fn test_almanac_calendar_math_and_event_draft_validation() {
        use crate::renderer::almanac_ui::{
            build_event_row_from_draft, days_in_month, month_grid_dates, week_dates_for,
            EditorField, EventEditorDraft,
        };
        use chrono::{Datelike, NaiveDate, Weekday};

        assert_eq!(days_in_month(2024, 2), 29); // leap year
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 11), 30);

        let grid = month_grid_dates(2026, 11);
        assert_eq!(grid.len(), 42);
        assert_eq!(grid[0].weekday(), Weekday::Sun);
        assert_eq!(grid[0], NaiveDate::from_ymd_opt(2026, 11, 1).unwrap());

        let wk = week_dates_for(NaiveDate::from_ymd_opt(2026, 11, 25).unwrap());
        assert_eq!(wk[0], NaiveDate::from_ymd_opt(2026, 11, 22).unwrap());
        assert_eq!(wk[6], NaiveDate::from_ymd_opt(2026, 11, 28).unwrap());

        let mut draft = EventEditorDraft {
            is_new: true,
            local_id: "local:ev:1".to_string(),
            google_event_id: None,
            recurring_event_id: None,
            etag: None,
            hangout_link: None,
            calendar_id: "primary".to_string(),
            read_only: false,
            title: "   ".to_string(),
            date_str: "2026-11-25".to_string(),
            all_day: false,
            start_time: "09:00".to_string(),
            end_time: "10:00".to_string(),
            description: "Notes".to_string(),
            focused_field: EditorField::Title,
        };
        assert!(build_event_row_from_draft(&draft, "sub1").is_err());

        draft.title = "Deep Focus".to_string();
        draft.end_time = "08:30".to_string();
        assert!(build_event_row_from_draft(&draft, "sub1").is_err());

        draft.end_time = "10:30".to_string();
        let ev = build_event_row_from_draft(&draft, "sub1").unwrap();
        assert_eq!(ev.summary, "Deep Focus");
        assert!(!ev.is_all_day);
        assert!(ev.start_iso.starts_with("2026-11-25T09:00"));
        assert!(ev.end_iso.starts_with("2026-11-25T10:30"));

        draft.all_day = true;
        let all_day_ev = build_event_row_from_draft(&draft, "sub1").unwrap();
        assert!(all_day_ev.is_all_day);
        assert_eq!(all_day_ev.start_iso, "2026-11-25");
        assert_eq!(all_day_ev.end_iso, "2026-11-26");
    }

    #[test]
    fn test_almanac_recurring_event_confirm_and_visibility_toggle() {
        use crate::renderer::almanac_ui::{
            apply_almanac_action, AlmanacAction, AlmanacModal, AlmanacState,
        };
        use crate::sync::SyncCommand;

        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        let mock = sync::mock::MockGoogleBackend::new();
        state.sync_ui.account = Some(sync::GoogleAccountView {
            sub: sync::mock::MOCK_SUB.to_string(),
            email: "angler@example.com".to_string(),
            display_name: "Codock Angler".to_string(),
            granted_scopes: sync::oauth::GrantedScopes::full_mock(),
            avatar_rgba_24x24: None,
            last_sync_at: None,
        });
        state.sync_ui.calendars = mock.calendars;
        state.sync_ui.events = mock.events;

        let mut almanac = AlmanacState::new(2);

        // Toggle visibility of Work calendar -> emits ToggleCalendarVisible
        let vis_out = apply_almanac_action(
            &mut state,
            &mut almanac,
            AlmanacAction::ToggleCalendar("work@codock.dev".to_string()),
        );
        assert!(matches!(
            vis_out.commands.first(),
            Some(SyncCommand::ToggleCalendarVisible {
                calendar_id,
                visible: false
            }) if calendar_id == "work@codock.dev"
        ));

        // Open recurring event (mock_ev_2) and click Save -> must prompt RecurringConfirm first!
        almanac.open_edit_event(&state, "gcal:work@codock.dev:mock_ev_2");
        let save_out = apply_almanac_action(&mut state, &mut almanac, AlmanacAction::ModalSave);
        assert!(save_out.commands.is_empty());
        assert!(matches!(
            almanac.modal,
            Some(AlmanacModal::RecurringConfirm {
                is_delete: false,
                ..
            })
        ));

        // Confirm "All in Series" -> emits UpsertCalendarEvent with apply_to_series = true
        let conf_out = apply_almanac_action(
            &mut state,
            &mut almanac,
            AlmanacAction::RecurringConfirm {
                apply_to_series: true,
            },
        );
        assert!(almanac.modal.is_none());
        assert!(matches!(
            conf_out.commands.first(),
            Some(SyncCommand::UpsertCalendarEvent {
                is_new: false,
                apply_to_series: true,
                ..
            })
        ));
    }

    // =========================================================================
    // Build 3 Phase 3A Tests — Species Expansion, Trophy Grades, Quick-Hook & Manual Cast
    // =========================================================================

    #[test]
    fn test_trophy_grade_computation_and_sell_pricing() {
        let cfg = GameConfig::embedded_default();
        assert_eq!(cfg.items.len(), 13, "12 fish + 1 Message Bottle expected");
        assert_eq!(cfg.fish_items().len(), 12);

        let carp = cfg.find_item("fish_carp").unwrap(); // 280..780g (span 500)
        assert_eq!(FishingMachine::compute_grade(carp, 280), 1);
        assert_eq!(FishingMachine::compute_grade(carp, 579), 1);
        assert_eq!(FishingMachine::compute_grade(carp, 580), 2); // 60%
        assert_eq!(FishingMachine::compute_grade(carp, 704), 2);
        assert_eq!(FishingMachine::compute_grade(carp, 705), 3); // 85% Trophy!

        let bottle = cfg.find_item("loot_bottle").unwrap();
        assert_eq!(FishingMachine::compute_grade(bottle, 260), 1);

        // 3-star Trophy sells for 1.6x base, stacked with +30% daily featured bonus
        let base_spirit = cfg.find_item("fish_spirit_koi").unwrap().base_price;
        assert_eq!(
            economy::sell_price_with_grade("fish_spirit_koi", 1, "fish_carp", &cfg),
            base_spirit
        );
        assert_eq!(
            economy::sell_price_with_grade("fish_spirit_koi", 2, "fish_carp", &cfg),
            ((base_spirit as f64) * 1.25).round() as u32
        );
        assert_eq!(
            economy::sell_price_with_grade("fish_spirit_koi", 3, "fish_carp", &cfg),
            ((base_spirit as f64) * 1.6).round() as u32
        );

        // Backward-compatible deserialization when legacy BasketItem lacks `grade`
        let legacy: core::state::BasketItem =
            serde_json::from_str(r#"{"item_id":"fish_carp","weight_g":400}"#).unwrap();
        assert_eq!(legacy.effective_grade(), 1);
    }

    #[test]
    fn test_optional_quick_hook_bonus_and_passive_autofish() {
        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg.clone(), SaveData::default(), true, Locale::En);
        state.save.coins = 50;
        state.timer.running = true;

        // Drive state machine into Reeling (bite window)
        for _ in 0..40 {
            state.tick(0.35);
            if state.fishing.is_biting() {
                break;
            }
        }
        assert!(state.fishing.is_biting(), "Auto-fishing must reach bite window");

        // Case A: User clicks Quick-Hook -> immediate catch + +5C bonus + perfect_hook counter
        let hooked = state.trigger_quick_hook();
        assert!(hooked);
        assert_eq!(state.save.stats.perfect_hooks, 1);
        assert!(state.save.coins >= 55, "Perfect Hook must grant +5C bonus");
        assert_eq!(state.save.basket.len(), 1);
        assert!(matches!(
            state.fishing.phase,
            core::fishing::FishingPhase::Caught {
                perfect_hook: true,
                is_new_species: true,
                ..
            }
        ));

        // Case B: User ignores `!` -> passive auto-fishing still catches cleanly after 2.2s!
        let mut passive_caught = false;
        for _ in 0..80 {
            state.tick(0.35);
            if state.save.basket.len() >= 2 {
                passive_caught = true;
                break;
            }
        }
        assert!(passive_caught, "Ignoring bite must still auto-catch stress-free");
        assert_eq!(state.save.stats.perfect_hooks, 1);
    }

    #[test]
    fn test_manual_break_cast_and_new_time_of_day_species_weights() {
        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg.clone(), SaveData::default(), true, Locale::En);
        assert!(!state.timer.running);
        assert_eq!(state.fishing.phase, core::fishing::FishingPhase::BreakCoffee);

        // Meeting Stealth blocks manual cast politely
        state.meeting_stealth_active = true;
        assert!(!state.trigger_manual_cast());
        state.meeting_stealth_active = false;

        // Relaxed manual cast plays full cycle and returns to BreakCoffee afterward
        assert!(state.trigger_manual_cast());
        assert_eq!(state.fishing.phase, core::fishing::FishingPhase::Casting);
        for _ in 0..50 {
            state.tick(0.25);
        }
        assert_eq!(state.save.basket.len(), 1, "Manual cast must land 1 fish");
        assert_eq!(
            state.fishing.phase,
            core::fishing::FishingPhase::BreakCoffee,
            "After manual catch celebration, angler returns to BreakCoffee"
        );

        // Verify new time-of-day species niches
        let morn = FishingMachine::effective_weights(&cfg, TimeOfDay::Morning, 0.0);
        let day = FishingMachine::effective_weights(&cfg, TimeOfDay::Day, 0.0);
        let eve = FishingMachine::effective_weights(&cfg, TimeOfDay::Evening, 0.0);
        let night = FishingMachine::effective_weights(&cfg, TimeOfDay::Night, 0.0);
        let get_w = |tbl: &[(&core::config::ItemDef, f64)], id: &str| {
            tbl.iter().find(|(it, _)| it.id == id).unwrap().1
        };
        assert!(get_w(&day, "fish_bluegill") > get_w(&night, "fish_bluegill"));
        assert!(get_w(&morn, "fish_trout") > get_w(&day, "fish_trout"));
        assert!(get_w(&night, "fish_eel") > get_w(&day, "fish_eel"));
        assert!(get_w(&eve, "fish_arowana") > get_w(&day, "fish_arowana"));
    }
}
