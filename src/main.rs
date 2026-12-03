#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod audio;
mod core;
mod net;
mod platform;
mod renderer;
mod storage;
mod sync;
mod updater;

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
    let unlock_all = args.iter().any(|a| a == "--unlock-all");
    let mock_update = args.iter().any(|a| a == "--mock-update");

    let root = resolve_resource_root();
    let cfg = GameConfig::load(&root);
    let assets = AssetBank::load_from_root(&root);
    let save_path = storage::default_save_path();
    let save = storage::load_save(&save_path);
    let locale = Locale::detect_os();

    let mut state = GameState::new(cfg, save.clone(), fast_demo, locale);
    state.sync_ui.mock_mode = mock_google;
    state.unlock_all_biomes = unlock_all;

    if dump_preview {
        dump_rust_ui_previews(&root, &assets, &mut state);
        return;
    }

    let db_path = storage::default_sync_db_path(mock_google);
    let avatar_dir = storage::default_avatar_dir();
    let updates_dir = storage::default_updates_dir();
    let sync_handle = SyncHandle::spawn(
        root,
        db_path,
        avatar_dir,
        save_path.clone(),
        save,
        state.sync_feature_flags(),
        mock_google,
    );
    let update_handle = updater::UpdateHandle::spawn(updates_dir, mock_update);
    let net_handle = net::NetHandle::spawn();

    if let Err(err) = platform::run_app(state, assets, save_path, sync_handle, update_handle, net_handle) {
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

    // Start preview captures from a clean deterministic state so local save.json never shifts previews
    state.unlock_all_biomes = true;
    state.save.active_biome = core::biome::BiomeId::CozyRiverbank.id().to_string();
    state.save.settings.sound_enabled = true;
    state.save.settings.ambient_volume = 65;
    state.save.settings.sfx_volume = 75;
    state.save.basket.clear();
    state.save.materials.clear();
    state.save.rod_level = 2;
    state.save.boat_level = 1;
    state.save.basket_level = 2;

    // Seed sample catches (including Phase 3A Trophy grades & Phase 4A Locked Spirit Koi!)
    state.save.basket.push(core::state::BasketItem {
        item_id: "fish_carp".to_string(),
        weight_g: 460,
        grade: 1,
        locked: false,
    });
    state.save.basket.push(core::state::BasketItem {
        item_id: "fish_trout".to_string(),
        weight_g: 910,
        grade: 2,
        locked: false,
    });
    state.save.basket.push(core::state::BasketItem {
        item_id: "fish_spirit_koi".to_string(),
        weight_g: 3120,
        grade: 3,
        locked: true,
    });
    state.save.basket.push(core::state::BasketItem {
        item_id: "fish_arowana".to_string(),
        weight_g: 2180,
        grade: 3,
        locked: true,
    });
    state.save.basket.push(core::state::BasketItem {
        item_id: "fish_bluegill".to_string(),
        weight_g: 340,
        grade: 1,
        locked: false,
    });
    state.save.basket.push(core::state::BasketItem {
        item_id: "fish_eel".to_string(),
        weight_g: 960,
        grade: 2,
        locked: false,
    });
    // Seed sample Phase 4B materials & crafted Phase 4C gear for visual inspection
    state.add_material("mat_driftwood", 6);
    state.add_material("mat_river_moss", 5);
    state.add_material("mat_glow_pebble", 3);
    state.add_material("mat_river_pearl", 2);
    state.add_material("mat_golden_scale", 1);
    for gid in [
        "charm_frog_bell",
        "hat_bamboo",
        "hat_beanie",
        "bobber_duck",
        "bobber_lantern",
        "decor_coffee",
        "decor_bonsai",
    ] {
        if !state.is_gear_unlocked(gid) {
            state.save.unlocked_gear.push(gid.to_string());
        }
    }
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

    // 1. Peek mode (180x90) — showcases pixel-art Pin icon + 150ms hover tooltip!
    state.ui_mode = UiMode::Minimized;
    state.hovered = true;
    state.hovered_action = Some(renderer::ui::UiAction::ToggleNotchAutoHide);
    state.hovered_action_timer = 0.20;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_peek_2x.png"));
    state.set_hovered_hit(None);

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

    // 1c. Phase 3B — Night Cozy Rain + River Frenzy + Lv.3 Lantern Sampan + Lv.5 River Spirit Rod + Perched Si Kodock!
    let prev_rod = state.save.rod_level;
    let prev_boat = state.save.boat_level;
    let prev_time = state.save.settings.time_mode.clone();
    let prev_wthr = state.save.settings.weather_mode.clone();
    state.save.rod_level = 5;
    state.save.boat_level = 3;
    state.save.settings.time_mode = "night".to_string();
    state.save.settings.weather_mode = "rain".to_string();
    state.frenzy_timer = 18.0;
    state.wildlife.frog = Some(core::state::FrogEvent {
        spot: core::state::FrogSpot::RightDock,
        elapsed: 0.9,
        sit_duration: 2.8,
        crouch_duration: 0.28,
        jump_duration: 0.62,
        splash_duration: 0.30,
        blessed: false,
    });
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_rain_frenzy_lantern_2x.png"));
    state.save.rod_level = prev_rod;
    state.save.boat_level = prev_boat;
    state.save.settings.time_mode = prev_time;
    state.save.settings.weather_mode = prev_wthr;
    state.frenzy_timer = 0.0;
    state.wildlife.frog = None;

    // 1d. 4-Plane Smooth Translucent Depth Mist Previews (Morning/Day + Night!)
    let prev_tod_m = state.save.settings.time_mode.clone();
    let prev_wthr_m = state.save.settings.weather_mode.clone();
    let prev_boat_m = state.save.boat_level;
    let prev_rod_m = state.save.rod_level;
    state.save.settings.weather_mode = "misty".to_string();
    state.wildlife.frog = Some(core::state::FrogEvent {
        spot: core::state::FrogSpot::RightDock,
        elapsed: 0.9,
        sit_duration: 2.8,
        crouch_duration: 0.28,
        jump_duration: 0.62,
        splash_duration: 0.30,
        blessed: false,
    });

    state.save.settings.time_mode = "morning".to_string();
    state.save.boat_level = 2;
    state.save.rod_level = 4;
    state.anim_time = 0.0;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_misty_day_2x.png"));

    state.save.settings.time_mode = "night".to_string();
    state.save.boat_level = 3;
    state.save.rod_level = 5;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_misty_night_2x.png"));

    state.save.settings.time_mode = prev_tod_m;
    state.save.settings.weather_mode = prev_wthr_m;
    state.save.boat_level = prev_boat_m;
    state.save.rod_level = prev_rod_m;
    state.wildlife.frog = None;

    // 1e. Phase 4C — Custom Diorama Showcase (Bamboo Caping + Glowing Lantern Float + Steaming Coffee Mug at Evening!)
    state.save.equipped_hat = "hat_bamboo".to_string();
    state.save.equipped_bobber = "bobber_lantern".to_string();
    state.save.equipped_decor = "decor_coffee".to_string();
    state.save.equipped_charm = "charm_frog_bell".to_string();
    state.save.settings.time_mode = "evening".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.save.boat_level = 2;
    state.save.rod_level = 4;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_custom_diorama_2x.png"));
    state.save.settings.time_mode = "day".to_string();

    // 2. Expanded Tab 1 (Focus & Local Tasks)
    state.ui_mode = UiMode::Expanded;
    state.active_tab = ActiveTab::FocusTasks;
    state.focus_sub_view = FocusSubView::Tasks;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_focus_2x.png"));

    // 3. Expanded BAG & SHOP — 5-Pillar Redesign: BAG (Fish / Gear / Craft) & SHOP (Store / Orders)
    state.save.coins = 420;
    state.save.bait_counts.insert("bait_moss".to_string(), 3);
    state.save.bait_counts.insert("bait_firefly".to_string(), 2);
    state.save.equipped_bait = "bait_firefly".to_string();
    state.save.frog_blessing_catches = 3;
    if state.save.daily_orders.len() >= 3 {
        state.save.daily_orders[0].progress = 1;
        state.save.daily_orders[0].claimed = false;
        state.save.daily_orders[1].progress = state.save.daily_orders[1].target; // Ready to CLAIM!
        state.save.daily_orders[1].claimed = false;
        state.save.daily_orders[2].progress = state.save.daily_orders[2].target;
        state.save.daily_orders[2].claimed = true; // DONE!
    }
    state.active_tab = ActiveTab::Bag;

    // 3a. BAG -> FISH view (with locked 3* Spirit Koi selected!)
    state.bag_sub_view = core::state::BagSubView::Fish;
    state.selected_basket_idx = 2; // Locked 3* Spirit Koi!
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_bag_2x.png"));

    // 3b. BAG -> GEAR view (direct level-2 access to Hats, Bobbers, Charms, Dock Decor!)
    state.bag_sub_view = core::state::BagSubView::Gear;
    state.selected_gear_idx = 2; // Bamboo Caping!
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_bag_gear_2x.png"));

    // 3c. BAG -> CRAFT view (Tackle Bench STYLE recipes)
    state.bag_sub_view = core::state::BagSubView::Craft;
    state.craft_filter = core::crafting::CraftCategory::Style;
    state.selected_recipe_idx = 0; // Raincoat Hood (ready to craft!)
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_craft_2x.png"));
    state.bag_sub_view = core::state::BagSubView::Fish;

    // 3d. SHOP -> STORE view (all 4 baits + Rod/Boat/Basket)
    state.active_tab = ActiveTab::Shop;
    state.shop_sub_view = core::state::ShopSubView::Store;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_market_2x.png"));

    // 3e. SHOP -> ORDERS view (Daily Fishing Orders)
    state.shop_sub_view = core::state::ShopSubView::Orders;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_orders_2x.png"));
    state.shop_sub_view = core::state::ShopSubView::Store;

    // 4. WORLD -> Full-Width FISHPEDIA Page 1 & Page 2 + Career Stats Strip
    state.active_tab = ActiveTab::World;
    state.world_sub_view = core::state::WorldSubView::Fishpedia;
    state.save.stats.frog_blessings = 2;
    state.log_page = 0;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_log_2x.png"));

    state.log_page = 1;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_log_p2_2x.png"));
    state.log_page = 0;
    state.world_sub_view = core::state::WorldSubView::Spots;

    // 4b. SETUP -> GENERAL (Spacious 2-Column Display & Window + Cozy Audio Studio w/ Custom Mixer!)
    state.active_tab = ActiveTab::Setup;
    state.setup_sub_view = core::state::SetupSubView::General;
    state.save.settings.mixer_rain = true;
    state.save.settings.mixer_campfire = true;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_setup_general_2x.png"));
    state.save.settings.mixer_rain = false;
    state.save.settings.mixer_campfire = false;

    // 4c. FOCUS -> STATS (Cozy Focus Streak & 7-Day Weekly Focus Pixel Bar Chart!)
    let today_nd = chrono::NaiveDate::parse_from_str(&state.today_date, "%Y-%m-%d")
        .unwrap_or_else(|_| chrono::Local::now().date_naive());
    let sample_week = [25u32, 50, 0, 45, 75, 50, 60];
    for (idx, mins) in sample_week.iter().enumerate() {
        let d = today_nd - chrono::Duration::days((6 - idx) as i64);
        let key = d.format("%Y-%m-%d").to_string();
        if *mins > 0 {
            state.save.daily_focus_minutes.insert(key, *mins);
        } else {
            state.save.daily_focus_minutes.remove(&key);
        }
    }
    state.save.stats.best_focus_streak = 7;
    state.active_tab = ActiveTab::FocusTasks;
    state.focus_sub_view = core::state::FocusSubView::Stats;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_focus_stats_2x.png"));
    state.focus_sub_view = core::state::FocusSubView::Tasks;

    // 4d. Living Taskbar Micro-Behaviors (Night sleeping Si Kodock 'z Z' + discovered Message Bottle!)
    {
        let mut pfb = Framebuffer::new(320, 44);
        let mut phits = Vec::new();
        let prev_mode = state.ui_mode;
        let prev_edge = state.save.settings.dock_edge;
        let prev_auto = state.save.settings.notch_auto_hide;
        let prev_time = state.save.settings.time_mode.clone();
        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = core::dock::DockEdge::Bottom;
        state.save.settings.notch_auto_hide = true;
        state.save.settings.time_mode = "night".to_string();
        state.dock.force_collapse();
        state.dock.promenade_logical_w = 320;
        state.dock.taskbar_frog.x = 76.0;
        state.dock.taskbar_frog.phase = core::dock::TaskbarFrogPhase::Sleeping;
        state.dock.taskbar_frog.active_find = Some(core::dock::FrogFind {
            x: 112,
            sprite_id: "loot_bottle",
            material_id: Some("mat_river_pearl"),
            bonus_coins: 5,
            timer: 30.0,
        });
        ui::render_app(&mut pfb, assets, state, &mut phits);
        save_fb_png_2x(&pfb, &preview_dir.join("rust_frog_micro_2x.png"));
        state.dock.taskbar_frog.active_find = None;
        state.dock.taskbar_frog.phase = core::dock::TaskbarFrogPhase::Sitting;
        state.ui_mode = prev_mode;
        state.save.settings.dock_edge = prev_edge;
        state.save.settings.notch_auto_hide = prev_auto;
        state.save.settings.time_mode = prev_time;
    }

    // 5. SETUP -> ACCOUNT (Guest / Logged-Out)
    state.sync_ui.mock_mode = true;
    state.active_tab = ActiveTab::Setup;
    state.setup_sub_view = core::state::SetupSubView::Account;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_profile_guest_2x.png"));

    // 6. Seed Mock Google Connected state for SETUP -> ACCOUNT, Compact Agenda & Google Tasks previews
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

    state.active_tab = ActiveTab::Setup;
    state.setup_sub_view = core::state::SetupSubView::Account;
    ui::render_app(&mut fb, assets, state, &mut hits);
    save_fb_png_2x(&fb, &preview_dir.join("rust_tab_profile_connected_2x.png"));

    // 7. Compact Agenda inside FOCUS tab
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

    // 10. 3-Side Smart Notch Redesign Live Rust Showcase
    let mut sheet = Framebuffer::new(480, 232);
    sheet.fill_rect(0, 0, 480, 232, [22, 20, 28, 255]);
    let mut tmp_fb = Framebuffer::new(460, 44);
    let mut tmp_hits = Vec::new();

    let blit_fb = |dst: &mut Framebuffer, src: &Framebuffer, dx: i32, dy: i32| {
        for y in 0..src.height as i32 {
            for x in 0..src.width as i32 {
                let si = (((y as u32) * src.width + (x as u32)) * 4) as usize;
                let a = src.pixels[si + 3];
                if a > 0 {
                    dst.put_pixel(
                        dx + x,
                        dy + y,
                        [src.pixels[si], src.pixels[si + 1], src.pixels[si + 2], a],
                    );
                }
            }
        }
    };

    state.ui_mode = UiMode::Minimized;
    state.save.settings.notch_auto_hide = true;
    state.hovered = false;
    state.dock.dragging = false;
    state.dock.drag_preview_edge = None;
    state.timer.running = true;
    state.save.rod_level = 5;

    renderer::font::draw_text(
        &mut sheet,
        10,
        6,
        "1. TOP EDGE: LUSH ORGANIC OVERHANGING BIOME (DAY / NIGHT+RAIN / CATCH)",
        renderer::palette::PARCHMENT_MID,
    );
    sheet.fill_rect(10, 16, 460, 2, [46, 44, 58, 255]);

    // 10a. Top Day
    state.save.settings.dock_edge = core::dock::DockEdge::Top;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.dock.force_collapse();
    state.dock.activity_morph = 0.0;
    state.dock.catch_toast = None;
    state.fishing.phase = core::fishing::FishingPhase::Waiting;
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut sheet, &tmp_fb, 12, 18);

    // 10b. Top Night + Rain
    state.save.settings.time_mode = "night".to_string();
    state.save.settings.weather_mode = "rain".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut sheet, &tmp_fb, 156, 18);

    // 10c. Top Live Catch Morph
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.dock.show_catch_toast(
        "fish_spirit_koi".to_string(),
        "Spirit Koi".to_string(),
        "*** 3120G +192C".to_string(),
        "Mythic".to_string(),
        3,
        true,
    );
    state.dock.activity_morph = 1.0;
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut sheet, &tmp_fb, 300, 18);

    // 10d. Left & Right Slim Living Tabs (18x60)
    renderer::font::draw_text(
        &mut sheet,
        10,
        58,
        "2. LEFT (DAY) & RIGHT (NIGHT): SLIM 18X60 LIVING TABS",
        renderer::palette::PARCHMENT_MID,
    );
    state.dock.catch_toast = None;
    state.dock.activity_morph = 0.0;

    state.save.settings.dock_edge = core::dock::DockEdge::Left;
    state.save.settings.time_mode = "day".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut sheet, &tmp_fb, 14, 70);

    state.save.settings.dock_edge = core::dock::DockEdge::Right;
    state.save.settings.time_mode = "night".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut sheet, &tmp_fb, 444, 70);

    // 10e. Bottom Full-Taskbar Lush Transparent Promenade (460x44)
    renderer::font::draw_text(
        &mut sheet,
        10,
        142,
        "3. BOTTOM: FULL-TASKBAR TRANSPARENT LUSH PROMENADE (460X44 LIVE RUST)",
        renderer::palette::PARCHMENT_MID,
    );
    // Simulated dark IDE + taskbar behind the 100% transparent promenade
    sheet.fill_rect(10, 154, 460, 52, [30, 32, 42, 255]);
    sheet.fill_rect(10, 154, 56, 52, [38, 40, 52, 255]);
    for row in 0..4 {
        let ly = 160 + row * 9;
        sheet.fill_rect(18, ly, 32, 2, [72, 78, 98, 255]);
        sheet.fill_rect(78, ly, 44, 2, [104, 120, 152, 255]);
        sheet.fill_rect(128, ly, 78, 2, [72, 78, 98, 255]);
    }
    sheet.fill_rect(10, 206, 460, 16, [18, 20, 26, 255]);
    sheet.fill_rect(10, 206, 460, 1, [52, 56, 68, 255]);

    state.save.settings.dock_edge = core::dock::DockEdge::Bottom;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.save.settings.set_dock_ratio(0.84);
    state.dock.promenade_logical_w = 460;
    state.dock.taskbar_frog.x = 110.0;
    state.dock.taskbar_frog.y_lift = 14.0;
    state.dock.taskbar_frog.phase = core::dock::TaskbarFrogPhase::Jumping;
    state.dock.taskbar_frog.phase_elapsed = 0.18;
    state.dock.taskbar_frog.phase_duration = 0.50;
    state.dock.taskbar_frog.facing_right = true;
    state.dock.taskbar_frog.sparkle_timer = 1.0;
    state.fishing.phase = core::fishing::FishingPhase::Reeling;
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut sheet, &tmp_fb, 10, 162);

    save_fb_png_2x(&sheet, &preview_dir.join("rust_notch_states_2x.png"));

    // 11. Phase 5: Multi-Biome World Map Tab + Bamboo Mist Gorge Live Renders
    state.save.active_biome = core::biome::BiomeId::BambooMistGorge.id().to_string();
    state.world_selected_biome = core::biome::BiomeId::BambooMistGorge;
    state.log_biome_filter = core::biome::BiomeId::BambooMistGorge;
    state.biome_transition_timer = 0.0;
    state.dock.catch_toast = None;
    state.dock.activity_morph = 0.0;
    state.save.collection.insert(
        "fish_bamboo_minnow".to_string(),
        core::state::CollectionEntry {
            caught_count: 4,
            max_weight_g: 98,
            best_grade: 2,
        },
    );
    state.save.collection.insert(
        "fish_emerald_perch".to_string(),
        core::state::CollectionEntry {
            caught_count: 2,
            max_weight_g: 680,
            best_grade: 3,
        },
    );
    state.save.collection.insert(
        "fish_cloud_koi".to_string(),
        core::state::CollectionEntry {
            caught_count: 1,
            max_weight_g: 1750,
            best_grade: 3,
        },
    );
    state.save.equipped_hat = "hat_bamboo".to_string();
    state.save.equipped_bobber = "bobber_lantern".to_string();
    state.save.equipped_decor = "decor_coffee".to_string();

    // 11a. Standalone Bamboo Mist Gorge Day Diorama (180x90)
    state.ui_mode = UiMode::Minimized;
    state.save.settings.dock_edge = core::dock::DockEdge::Floating;
    state.save.settings.notch_auto_hide = false;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.fishing.phase = core::fishing::FishingPhase::Waiting;
    let mut bmg_fb = Framebuffer::new(180, 90);
    let mut bmg_hits = Vec::new();
    ui::render_app(&mut bmg_fb, assets, state, &mut bmg_hits);
    save_fb_png_2x(&bmg_fb, &preview_dir.join("rust_bamboo_gorge_day_2x.png"));

    // 11b. Standalone Bamboo Mist Gorge Day Misty Diorama (180x90)
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "misty".to_string();
    ui::render_app(&mut bmg_fb, assets, state, &mut bmg_hits);
    save_fb_png_2x(
        &bmg_fb,
        &preview_dir.join("rust_bamboo_gorge_day_misty_2x.png"),
    );

    // 11b2. Standalone Bamboo Mist Gorge Evening Diorama (180x90)
    state.save.settings.time_mode = "evening".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut bmg_fb, assets, state, &mut bmg_hits);
    save_fb_png_2x(
        &bmg_fb,
        &preview_dir.join("rust_bamboo_gorge_evening_2x.png"),
    );

    // 11b3. Standalone Bamboo Mist Gorge Night Diorama (180x90)
    state.save.settings.time_mode = "night".to_string();
    state.save.settings.weather_mode = "misty".to_string();
    ui::render_app(&mut bmg_fb, assets, state, &mut bmg_hits);
    save_fb_png_2x(&bmg_fb, &preview_dir.join("rust_bamboo_gorge_night_2x.png"));

    // 11c. Expanded WORLD -> SPOTS Tab (360x240): Full-Width Global Archipelago World Map Overview
    state.ui_mode = UiMode::Expanded;
    state.active_tab = ActiveTab::World;
    state.world_sub_view = core::state::WorldSubView::Spots;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.save.active_biome = core::biome::BiomeId::CozyRiverbank.id().to_string();
    state.anim_time = 0.0;
    state.close_world_spot_card();
    state.snap_world_map_pan();
    let mut world_fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
    ui::render_app(&mut world_fb, assets, state, &mut bmg_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_tab_world_2x.png"));

    // 11c2. Expanded WORLD -> SPOTS Tab with Bamboo Mist Gorge Pin Clicked (Auto-Pan + Floating Drawer)
    state.select_world_biome(core::biome::BiomeId::BambooMistGorge);
    state.snap_world_map_pan();
    ui::render_app(&mut world_fb, assets, state, &mut bmg_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_tab_world_selected_2x.png"));

    // 11d. Expanded WORLD -> Full-Width FISHPEDIA filtered to Bamboo Mist Gorge
    state.save.active_biome = core::biome::BiomeId::BambooMistGorge.id().to_string();
    state.active_tab = ActiveTab::World;
    state.world_sub_view = core::state::WorldSubView::Fishpedia;
    state.log_biome_filter = core::biome::BiomeId::BambooMistGorge;
    state.log_page = 0;
    ui::render_app(&mut world_fb, assets, state, &mut bmg_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_tab_log_bamboo_2x.png"));

    // 11e. Bamboo Mist Gorge Smart Notch Showcase (Top Day/Night, Left/Right Tabs & Bottom Promenade)
    let mut bsheet = Framebuffer::new(480, 168);
    bsheet.fill_rect(0, 0, 480, 168, [22, 20, 28, 255]);
    state.ui_mode = UiMode::Minimized;
    state.save.settings.notch_auto_hide = true;
    state.dock.force_collapse();
    renderer::font::draw_text(
        &mut bsheet,
        10,
        6,
        "BAMBOO MIST GORGE: TOP (DAY/NIGHT), LEFT/RIGHT TABS & BOTTOM PROMENADE",
        renderer::palette::PARCHMENT_MID,
    );
    bsheet.fill_rect(10, 16, 460, 2, [46, 44, 58, 255]);

    state.save.settings.dock_edge = core::dock::DockEdge::Top;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut bsheet, &tmp_fb, 14, 24);

    state.save.settings.time_mode = "night".to_string();
    state.save.settings.weather_mode = "misty".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut bsheet, &tmp_fb, 166, 24);

    // Left (Day) & Right (Night) Slim Living Bookmark Tabs
    state.save.settings.dock_edge = core::dock::DockEdge::Left;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut bsheet, &tmp_fb, 376, 22);

    state.save.settings.dock_edge = core::dock::DockEdge::Right;
    state.save.settings.time_mode = "night".to_string();
    state.save.settings.weather_mode = "misty".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut bsheet, &tmp_fb, 424, 22);

    bsheet.fill_rect(10, 88, 460, 54, [30, 32, 42, 255]);
    bsheet.fill_rect(10, 142, 460, 16, [18, 20, 26, 255]);
    bsheet.fill_rect(10, 142, 460, 1, [52, 56, 68, 255]);
    state.save.settings.dock_edge = core::dock::DockEdge::Bottom;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.dock.promenade_logical_w = 460;
    state.fishing.phase = core::fishing::FishingPhase::Waiting;
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut bsheet, &tmp_fb, 10, 98);

    save_fb_png_2x(&bsheet, &preview_dir.join("rust_bamboo_notch_2x.png"));

    // 12a. Standalone Coral Cove Day Diorama (180x90)
    state.ui_mode = UiMode::Minimized;
    state.save.settings.dock_edge = core::dock::DockEdge::Floating;
    state.save.settings.notch_auto_hide = false;
    state.save.active_biome = core::biome::BiomeId::CoralCove.id().to_string();
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.fishing.phase = core::fishing::FishingPhase::Waiting;
    state.anim_time = 2.4;
    let mut cc_fb = Framebuffer::new(180, 90);
    let mut cc_hits = Vec::new();
    ui::render_app(&mut cc_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&cc_fb, &preview_dir.join("rust_coral_cove_day_2x.png"));

    // 12a2. Standalone Coral Cove Day Misty Diorama (180x90 — sea-mist strictly above waterline!)
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "misty".to_string();
    ui::render_app(&mut cc_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&cc_fb, &preview_dir.join("rust_coral_cove_day_misty_2x.png"));

    // 12b. Standalone Coral Cove Evening Diorama (180x90)
    state.save.settings.time_mode = "evening".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut cc_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&cc_fb, &preview_dir.join("rust_coral_cove_evening_2x.png"));

    // 12c. Standalone Coral Cove Night Diorama (180x90)
    state.save.settings.time_mode = "night".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut cc_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&cc_fb, &preview_dir.join("rust_coral_cove_night_2x.png"));

    // 12d. Expanded WORLD -> SPOTS Tab (360x240) with Coral Cove Pin Clicked (Auto-Pan + Drawer)
    state.ui_mode = UiMode::Expanded;
    state.active_tab = ActiveTab::World;
    state.world_sub_view = core::state::WorldSubView::Spots;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.save.active_biome = core::biome::BiomeId::CozyRiverbank.id().to_string();
    state.anim_time = 0.0;
    state.select_world_biome(core::biome::BiomeId::CoralCove);
    state.snap_world_map_pan();
    ui::render_app(&mut world_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_tab_world_coral_2x.png"));

    // 12e. Expanded WORLD -> Full-Width FISHPEDIA filtered to Coral Cove (3 biome filter pills)
    state.save.active_biome = core::biome::BiomeId::CoralCove.id().to_string();
    state.active_tab = ActiveTab::World;
    state.world_sub_view = core::state::WorldSubView::Fishpedia;
    state.log_biome_filter = core::biome::BiomeId::CoralCove;
    state.log_page = 0;
    ui::render_app(&mut world_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_tab_log_coral_2x.png"));

    // 12f. Coral Cove Smart Notch Showcase (Top Day/Night, Left/Right Tabs & Bottom Promenade)
    let mut csheet = Framebuffer::new(480, 168);
    csheet.fill_rect(0, 0, 480, 168, [22, 20, 28, 255]);
    state.ui_mode = UiMode::Minimized;
    state.save.settings.notch_auto_hide = true;
    state.dock.force_collapse();
    renderer::font::draw_text(
        &mut csheet,
        10,
        6,
        "CORAL COVE: TOP (DAY/NIGHT), LEFT/RIGHT TABS & BOTTOM PROMENADE",
        renderer::palette::PARCHMENT_MID,
    );
    csheet.fill_rect(10, 16, 460, 2, [46, 44, 58, 255]);

    state.save.settings.dock_edge = core::dock::DockEdge::Top;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut csheet, &tmp_fb, 14, 24);

    state.save.settings.time_mode = "night".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut csheet, &tmp_fb, 166, 24);

    // Left (Day) & Right (Night) Slim Living Bookmark Tabs
    state.save.settings.dock_edge = core::dock::DockEdge::Left;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut csheet, &tmp_fb, 376, 22);

    state.save.settings.dock_edge = core::dock::DockEdge::Right;
    state.save.settings.time_mode = "night".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut csheet, &tmp_fb, 424, 22);

    csheet.fill_rect(10, 88, 460, 54, [30, 32, 42, 255]);
    csheet.fill_rect(10, 142, 460, 16, [18, 20, 26, 255]);
    csheet.fill_rect(10, 142, 460, 1, [52, 56, 68, 255]);
    state.save.settings.dock_edge = core::dock::DockEdge::Bottom;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.dock.promenade_logical_w = 460;
    state.fishing.phase = core::fishing::FishingPhase::Waiting;
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut csheet, &tmp_fb, 10, 98);

    save_fb_png_2x(&csheet, &preview_dir.join("rust_coral_notch_2x.png"));

    // 13. Feature 15: Break Session Haul Card (Expanded 360x240 + Peek 180x90)
    state.save.active_biome = core::biome::BiomeId::CozyRiverbank.id().to_string();
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.save.settings.dock_edge = core::dock::DockEdge::Floating;
    state.save.settings.notch_auto_hide = false;
    state.timer.phase = core::timer::TimerPhase::Break;
    state.timer.running = true;
    state.timer.remaining_secs = 295.0;
    state.fishing.phase = core::fishing::FishingPhase::BreakCoffee;
    state.session_haul = Some(core::state::SessionHaulSummary {
        focus_minutes: 25,
        fish_caught: 4,
        new_species: 1,
        coins_earned: 30,
        materials_dropped: 2,
        best_sprite_id: Some("fish_golden_carp".to_string()),
        best_fish_name: Some("Golden Carp".to_string()),
        best_grade: 3,
        best_weight_g: 1420,
        dismissed: false,
    });
    state.ui_mode = UiMode::Expanded;
    state.active_tab = ActiveTab::FocusTasks;
    ui::render_app(&mut world_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_session_haul_expanded_2x.png"));

    state.ui_mode = UiMode::Minimized;
    state.hovered = false;
    ui::render_app(&mut cc_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&cc_fb, &preview_dir.join("rust_session_haul_peek_2x.png"));
    state.session_haul = None;

    // 14. Feature 16 — Modular Paper-Doll Wardrobe Studio & Live Try-On Outfit Boutique!
    let prev_app = state.angler_appearance();
    for id in [
        "hat_cap",
        "hat_sunhat",
        "shirt_sailor",
        "shirt_sage",
        "outer_vest",
        "outer_haori",
        "outer_raincoat",
        "scarf_amber",
        "pants_cargo",
        "pants_shorts",
        "boots_rain",
        "boots_sandal",
    ] {
        if !state.save.unlocked_gear.iter().any(|x| x == id) {
            state.save.unlocked_gear.push(id.to_string());
        }
    }
    state.save.equipped_skin = "skin_sand".to_string();
    state.save.equipped_hair = "hair_honey".to_string();
    state.save.equipped_hat = "hat_cap".to_string();
    state.save.equipped_shirt = "shirt_sailor".to_string();
    state.save.equipped_outer = "outer_vest".to_string();
    state.save.equipped_scarf = "scarf_amber".to_string();
    state.save.equipped_pants = "pants_cargo".to_string();
    state.save.equipped_boots = "boots_rain".to_string();
    state.save.coins = 250;
    state.fishing.phase = core::fishing::FishingPhase::Waiting;
    state.ui_mode = UiMode::Expanded;
    state.active_tab = ActiveTab::Bag;
    state.bag_sub_view = core::state::BagSubView::Gear;
    state.wardrobe_tab = core::state::WardrobeTab::Slot(core::wardrobe::WardrobeSlot::Outer);
    state.wardrobe_pose = 0;
    ui::render_app(&mut world_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_wardrobe_studio_2x.png"));

    // Outfit Boutique Live Try-On (previewing a summer/coastal garment!)
    state.active_tab = ActiveTab::Shop;
    state.shop_sub_view = core::state::ShopSubView::Outfit;
    state.outfit_filter = core::wardrobe::OutfitFilter::All;
    state.outfit_selected_idx = 1; // Sun Straw Hat live try-on
    state.outfit_scroll = 0;
    ui::render_app(&mut world_fb, assets, state, &mut cc_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_outfit_boutique_2x.png"));

    state.save.equipped_skin = prev_app.skin;
    state.save.equipped_hair = prev_app.hair;
    state.save.equipped_hat = prev_app.hat;
    state.save.equipped_shirt = prev_app.shirt;
    state.save.equipped_outer = prev_app.outer;
    state.save.equipped_scarf = prev_app.scarf;
    state.save.equipped_pants = prev_app.pants;
    state.save.equipped_boots = prev_app.boots;

    // 15. Feature 19 — Biome 4: Maple Vale (Tall 180x135 Day / Evening / Night + World Map + Notch!)
    state.save.active_biome = core::biome::BiomeId::MapleVale.id().to_string();
    state.save.boat_level = 3;
    state.fishing.phase = core::fishing::FishingPhase::Waiting;
    state.anim_time = 4.2; // Stag deer strolling promenade, fox trotting by lodges, duck gliding on lake!
    state.ui_mode = UiMode::Minimized;
    state.save.settings.dock_edge = core::dock::DockEdge::Floating;
    state.save.settings.notch_auto_hide = false;
    state.hovered = false;
    let mut mv_fb = Framebuffer::new(180, 135);
    let mut mv_hits = Vec::new();

    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut mv_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&mv_fb, &preview_dir.join("rust_maple_vale_day_2x.png"));

    state.save.settings.time_mode = "evening".to_string();
    ui::render_app(&mut mv_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&mv_fb, &preview_dir.join("rust_maple_vale_evening_2x.png"));

    state.save.settings.time_mode = "night".to_string();
    ui::render_app(&mut mv_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&mv_fb, &preview_dir.join("rust_maple_vale_night_2x.png"));

    // Expanded 360x240 with Maple Vale World Map Overview + cropped 180x90 Maple Vale diorama
    state.ui_mode = UiMode::Expanded;
    state.active_tab = ActiveTab::World;
    state.world_sub_view = core::state::WorldSubView::Spots;
    state.world_map_card_open = false;
    state.snap_world_map_pan();
    state.save.settings.time_mode = "evening".to_string();
    ui::render_app(&mut world_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_maple_vale_world_2x.png"));

    // Maple Vale Smart Notch Sheet (Top Day/Night, Left/Right Tabs, Bottom Promenade)
    let mut msheet = Framebuffer::new(480, 168);
    msheet.fill_rect(0, 0, 480, 168, [22, 20, 28, 255]);
    state.ui_mode = UiMode::Minimized;
    state.save.settings.notch_auto_hide = true;
    state.dock.force_collapse();
    renderer::font::draw_text(
        &mut msheet,
        10,
        6,
        "MAPLE VALE: TOP (DAY/NIGHT), LEFT/RIGHT TABS & BOTTOM PROMENADE",
        renderer::palette::PARCHMENT_MID,
    );
    msheet.fill_rect(10, 16, 460, 2, [46, 44, 58, 255]);

    state.save.settings.dock_edge = core::dock::DockEdge::Top;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut msheet, &tmp_fb, 14, 24);

    state.save.settings.time_mode = "night".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut msheet, &tmp_fb, 166, 24);

    state.save.settings.dock_edge = core::dock::DockEdge::Left;
    state.save.settings.time_mode = "day".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut msheet, &tmp_fb, 376, 22);

    state.save.settings.dock_edge = core::dock::DockEdge::Right;
    state.save.settings.time_mode = "night".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut msheet, &tmp_fb, 424, 22);

    msheet.fill_rect(10, 88, 460, 54, [30, 32, 42, 255]);
    msheet.fill_rect(10, 142, 460, 16, [18, 20, 26, 255]);
    msheet.fill_rect(10, 142, 460, 1, [52, 56, 68, 255]);
    state.save.settings.dock_edge = core::dock::DockEdge::Bottom;
    state.save.settings.time_mode = "evening".to_string();
    state.dock.promenade_logical_w = 460;
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut msheet, &tmp_fb, 10, 98);
    save_fb_png_2x(&msheet, &preview_dir.join("rust_maple_vale_notch_2x.png"));

    // 16. Feature 20–23 Previews: Maple Vale Petted Wildlife Hearts, Almanac Monthly Focus Heatmap & Recurring Scope Modal
    state.save.active_biome = core::biome::BiomeId::MapleVale.id().to_string();
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.save.settings.dock_edge = core::dock::DockEdge::Floating;
    state.save.settings.notch_auto_hide = false;
    state.ui_mode = UiMode::Minimized;
    state.hovered = false;
    state.anim_time = 4.2;
    state.maple_deer_react_timer = 1.95;
    state.maple_fox_react_timer = 1.85;
    ui::render_app(&mut mv_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&mv_fb, &preview_dir.join("rust_maple_vale_wildlife_pet_2x.png"));
    state.maple_deer_react_timer = 0.0;
    state.maple_fox_react_timer = 0.0;

    // 16b. Feature 26 Previews: Biome 5 — Frostpine Valley (Day, Night, Pet Hearts, World Map, Smart Notch & Journal)
    state.save.active_biome = core::biome::BiomeId::FrostpineValley.id().to_string();
    state.save.equipped_decor = "decor_yuzu_tub".to_string();
    state.save.rod_level = 3;
    state.fishing.phase = core::fishing::FishingPhase::Waiting;
    state.anim_time = 3.6;
    state.ui_mode = UiMode::Minimized;
    state.save.settings.dock_edge = core::dock::DockEdge::Floating;
    state.save.settings.notch_auto_hide = false;
    state.hovered = false;

    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    state.frost_capybara_react_timer = 1.9;
    state.frost_bird_react_timer = 1.8;
    ui::render_app(&mut mv_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&mv_fb, &preview_dir.join("rust_frostpine_day_2x.png"));
    state.frost_capybara_react_timer = 0.0;
    state.frost_bird_react_timer = 0.0;

    state.save.settings.time_mode = "night".to_string();
    state.save.settings.weather_mode = "misty".to_string();
    ui::render_app(&mut mv_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&mv_fb, &preview_dir.join("rust_frostpine_night_2x.png"));

    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "misty".to_string();
    ui::render_app(&mut mv_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&mv_fb, &preview_dir.join("rust_frostpine_misty_2x.png"));

    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "rain".to_string();
    ui::render_app(&mut mv_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&mv_fb, &preview_dir.join("rust_frostpine_snowstorm_2x.png"));

    // Expanded 360x240 World Map showing Frostpine Valley northeast pin + cropped 180x90 Frostpine Valley diorama
    state.ui_mode = UiMode::Expanded;
    state.active_tab = ActiveTab::World;
    state.world_sub_view = core::state::WorldSubView::Spots;
    state.world_map_card_open = false;
    state.snap_world_map_pan();
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut world_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_frostpine_world_2x.png"));

    // Expanded Journal Ch.5 + 5-pill header layout check
    state.world_sub_view = core::state::WorldSubView::Journal;
    state.journal_selected_chapter = 4;
    ui::render_app(&mut world_fb, assets, state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_frostpine_journal_2x.png"));

    // Frostpine Valley 4-Edge Smart Notch Sheet (Top Day/Night, Left/Right Tabs, Bottom Winter Promenade)
    let mut fsheet = Framebuffer::new(480, 168);
    fsheet.fill_rect(0, 0, 480, 168, [22, 20, 28, 255]);
    state.ui_mode = UiMode::Minimized;
    state.save.settings.notch_auto_hide = true;
    state.dock.force_collapse();
    renderer::font::draw_text(
        &mut fsheet,
        10,
        6,
        "FROSTPINE VALLEY: TOP (DAY/NIGHT), LEFT/RIGHT TABS & BOTTOM PROMENADE",
        renderer::palette::WATER_FOAM,
    );
    fsheet.fill_rect(10, 16, 460, 2, [46, 44, 58, 255]);

    state.save.settings.dock_edge = core::dock::DockEdge::Top;
    state.save.settings.time_mode = "day".to_string();
    state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut fsheet, &tmp_fb, 14, 24);

    state.save.settings.time_mode = "night".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut fsheet, &tmp_fb, 166, 24);

    state.save.settings.dock_edge = core::dock::DockEdge::Left;
    state.save.settings.time_mode = "day".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut fsheet, &tmp_fb, 376, 22);

    state.save.settings.dock_edge = core::dock::DockEdge::Right;
    state.save.settings.time_mode = "night".to_string();
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut fsheet, &tmp_fb, 424, 22);

    fsheet.fill_rect(10, 88, 460, 54, [30, 32, 42, 255]);
    fsheet.fill_rect(10, 142, 460, 16, [18, 20, 26, 255]);
    fsheet.fill_rect(10, 142, 460, 1, [52, 56, 68, 255]);
    state.save.settings.dock_edge = core::dock::DockEdge::Bottom;
    state.save.settings.time_mode = "night".to_string();
    state.dock.promenade_logical_w = 460;
    ui::render_app(&mut tmp_fb, assets, state, &mut tmp_hits);
    blit_fb(&mut fsheet, &tmp_fb, 10, 98);
    save_fb_png_2x(&fsheet, &preview_dir.join("rust_frostpine_notch_2x.png"));
    state.save.equipped_decor = "decor_coffee".to_string();

    // Angler's Almanac Monthly Focus Heatmap + Recurring Scope Modal Previews
    let today_d = chrono::Local::now().date_naive();
    for (days_ago, mins, stamps) in [
        (0, 75u32, 3u32),
        (1, 135, 5),
        (2, 40, 2),
        (3, 18, 1),
        (5, 95, 3),
        (7, 50, 2),
        (9, 125, 4),
        (12, 25, 1),
    ] {
        let dk = (today_d - chrono::Duration::days(days_ago))
            .format("%Y-%m-%d")
            .to_string();
        state.save.daily_focus_minutes.insert(dk.clone(), mins);
        state.save.focus_stamps.insert(dk, stamps);
    }
    let mut alm_fb = Framebuffer::new(renderer::almanac_ui::ALMANAC_W, renderer::almanac_ui::ALMANAC_H);
    let mut alm_hits = Vec::new();
    let mut alm_state = renderer::almanac_ui::AlmanacState::new(2);
    alm_state.heatmap_mode = true;
    renderer::almanac_ui::render_almanac(&mut alm_fb, assets, state, &alm_state, &mut alm_hits);
    save_fb_png_2x(&alm_fb, &preview_dir.join("rust_almanac_heatmap_2x.png"));

    alm_state.heatmap_mode = false;
    alm_state.modal = Some(renderer::almanac_ui::AlmanacModal::RecurringConfirm {
        draft: renderer::almanac_ui::EventEditorDraft {
            is_new: false,
            local_id: "rec_demo".to_string(),
            google_event_id: Some("g_rec_1".to_string()),
            recurring_event_id: Some("g_series_1".to_string()),
            etag: None,
            hangout_link: None,
            calendar_id: "primary".to_string(),
            read_only: false,
            title: "Daily Standup".to_string(),
            date_str: today_d.format("%Y-%m-%d").to_string(),
            all_day: false,
            start_time: "09:30".to_string(),
            end_time: "10:00".to_string(),
            description: String::new(),
            focused_field: renderer::almanac_ui::EditorField::Title,
        },
        is_delete: false,
    });
    renderer::almanac_ui::render_almanac(&mut alm_fb, assets, state, &alm_state, &mut alm_hits);
    save_fb_png_2x(&alm_fb, &preview_dir.join("rust_almanac_recurring_2x.png"));

    // 17. Feature 21 — "The Old Angler's Journal" Previews (Journal, Grandpa Letter, Bundles, Habitat Clues & Locked Map Drawer)
    let mut j_save = core::state::SaveData::default();
    j_save.rod_level = 2;
    j_save.boat_level = 1;
    j_save.stats.completed_sessions = 2;
    j_save.stats.total_focus_minutes = 55;
    j_save.stats.frog_blessings = 1;
    for fid in ["fish_carp", "fish_bluegill", "fish_trout", "fish_loach", "fish_catfish"] {
        j_save.collection.insert(
            fid.to_string(),
            core::state::CollectionEntry {
                caught_count: 2,
                max_weight_g: 750,
                best_grade: 2,
            },
        );
    }
    j_save.basket.push(core::state::BasketItem {
        item_id: "fish_carp".to_string(),
        weight_g: 480,
        grade: 1,
        locked: false,
    });
    j_save.basket.push(core::state::BasketItem {
        item_id: "fish_trout".to_string(),
        weight_g: 910,
        grade: 2,
        locked: false,
    });
    j_save.materials.insert("mat_river_moss".to_string(), 4);
    j_save.journal.donated_bundle_slots.push("bnd_river:0".to_string());
    j_save.journal.migrated_v1 = true;

    let mut j_state = GameState::new(state.cfg.clone(), j_save, false, Locale::En);
    j_state.ui_mode = UiMode::Expanded;
    j_state.active_tab = ActiveTab::World;
    j_state.world_sub_view = core::state::WorldSubView::Journal;
    j_state.journal_selected_chapter = 0;
    j_state.save.settings.time_mode = "day".to_string();
    j_state.save.settings.weather_mode = "sunny".to_string();
    ui::render_app(&mut world_fb, assets, &j_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_world_journal_2x.png"));

    // Grandpa's Letter Parchment Reader Overlay
    j_state.open_story_letter("letter_ch1_intro");
    ui::render_app(&mut world_fb, assets, &j_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_world_letter_2x.png"));
    j_state.close_story_letter();

    // Cozy Bundles Pane (Riverbank Heritage with 1 donated + Trout ready to donate!)
    j_state.world_sub_view = core::state::WorldSubView::Bundles;
    j_state.bundle_selected_idx = 0;
    j_state.bundle_selected_slot = 1; // fish_trout ready to donate
    ui::render_app(&mut world_fb, assets, &j_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_world_bundles_2x.png"));

    // Fishpedia Habitat Clues (Riverbank page 2 showing undiscovered eel/turtle/koi/arowana/golden_carp/spirit_koi clues!)
    j_state.world_sub_view = core::state::WorldSubView::Fishpedia;
    j_state.log_biome_filter = core::biome::BiomeId::CozyRiverbank;
    j_state.log_page = 1;
    ui::render_app(&mut world_fb, assets, &j_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_fishpedia_clues_2x.png"));

    // Locked Biome Spot Drawer on World Map (Bamboo Gorge locked -> [OPEN JOURNAL] CTA!)
    j_state.world_sub_view = core::state::WorldSubView::Spots;
    j_state.select_world_biome(core::biome::BiomeId::BambooMistGorge);
    j_state.snap_world_map_pan();
    ui::render_app(&mut world_fb, assets, &j_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_world_map_locked_2x.png"));

    // Feature 22 — Expanded Hover Highlight + 150ms Tooltip preview on Wardrobe 10-icon strip
    j_state.active_tab = ActiveTab::Bag;
    j_state.bag_sub_view = core::state::BagSubView::Gear;
    j_state.wardrobe_tab = core::state::WardrobeTab::Slot(core::wardrobe::WardrobeSlot::Outer);
    j_state.hovered = true;
    j_state.hovered_action = Some(ui::UiAction::SetWardrobeTab(core::state::WardrobeTab::Gear));
    j_state.hovered_action_timer = 0.25;
    ui::render_app(&mut world_fb, assets, &j_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_expanded_tooltip_2x.png"));
    j_state.hovered = false;
    j_state.hovered_action = None;

    // Feature 23 — Auto-Updater Modal Previews (Available, Downloading Progress & Ready To Restart!)
    j_state.active_tab = ActiveTab::Setup;
    j_state.update_status = updater::UpdateStatus::Available(updater::mock_update_info());
    j_state.update_modal_open = true;
    ui::render_app(&mut world_fb, assets, &j_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_update_available_2x.png"));

    j_state.update_status = updater::UpdateStatus::Downloading {
        version: "0.1.1".to_string(),
        downloaded: 2_180_000,
        total: 3_580_000,
    };
    ui::render_app(&mut world_fb, assets, &j_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_update_progress_2x.png"));

    j_state.update_status = updater::UpdateStatus::ReadyToRestart {
        version: "0.1.1".to_string(),
        staging_dir: std::path::PathBuf::from("mock_staging"),
    };
    ui::render_app(&mut world_fb, assets, &j_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_update_ready_2x.png"));
    j_state.update_modal_open = false;

    // ------------------------------------------------------------------
    // Feature 24 Preview Dumps: Peek 1-Click Quick-Bar, 3 Quick-Popovers & 6-Pillar Audio Tab
    // ------------------------------------------------------------------
    let mut f24 = GameState::new(
        j_state.cfg.clone(),
        crate::core::state::SaveData::default(),
        true,
        Locale::En,
    );
    f24.save.coins = 420;
    f24.save.settings.sound_enabled = true;
    f24.apply_audio_preset(crate::audio::AudioPreset::RainyLofi);
    f24.save.tasks.push(crate::core::state::TaskItem {
        id: "t1".to_string(),
        title: "Review PR #42 & merge".to_string(),
        completed: false,
        rewarded: false,
    });
    f24.save.tasks.push(crate::core::state::TaskItem {
        id: "t2".to_string(),
        title: "Draft Codock v0.2.0 notes".to_string(),
        completed: true,
        rewarded: true,
    });
    f24.save.tasks.push(crate::core::state::TaskItem {
        id: "t3".to_string(),
        title: "Buy coffee beans".to_string(),
        completed: false,
        rewarded: false,
    });
    f24.anim_time = 2.4;

    // 1. Peek 1-Click Quick-Bar + Wooden Mini-Radio & BPM Music Notes
    f24.ui_mode = UiMode::Minimized;
    f24.save.settings.notch_auto_hide = false;
    f24.hovered = true;
    let mut peek_fb = Framebuffer::new(crate::renderer::scene::MIN_W, crate::renderer::scene::MIN_H);
    ui::render_app(&mut peek_fb, assets, &f24, &mut mv_hits);
    save_fb_png_2x(&peek_fb, &preview_dir.join("rust_peek_quickbar_2x.png"));

    // 2. Quick Popover: Tasks
    f24.open_quick_popover(crate::core::state::QuickPopoverKind::Tasks);
    let mut pop_fb = Framebuffer::new(ui::POPOVER_W, ui::POPOVER_H);
    ui::render_app(&mut pop_fb, assets, &f24, &mut mv_hits);
    save_fb_png_2x(&pop_fb, &preview_dir.join("rust_popover_tasks_2x.png"));

    // 3. Quick Popover: Agenda
    f24.switch_quick_popover(crate::core::state::QuickPopoverKind::Agenda);
    ui::render_app(&mut pop_fb, assets, &f24, &mut mv_hits);
    save_fb_png_2x(&pop_fb, &preview_dir.join("rust_popover_agenda_2x.png"));

    // 4. Quick Popover: Audio Cassette Studio
    f24.switch_quick_popover(crate::core::state::QuickPopoverKind::Audio);
    ui::render_app(&mut pop_fb, assets, &f24, &mut mv_hits);
    save_fb_png_2x(&pop_fb, &preview_dir.join("rust_popover_audio_2x.png"));

    // 5. Expanded Full 6-Pillar Audio Studio Tab
    f24.ui_mode = UiMode::Expanded;
    f24.active_tab = ActiveTab::Audio;
    ui::render_app(&mut world_fb, assets, &f24, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_tab_audio_2x.png"));

    // 6. Feature 25 Preview: Focus Custom Timer Mode + Focus Goal in Companion Card
    f24.active_tab = ActiveTab::FocusTasks;
    f24.save.focus_goal = "Ship Codock v0.2.1 polish".to_string();
    f24.toast_text = None;
    f24.set_timer_mode(core::timer::TimerMode::Custom);
    f24.adjust_custom_focus_minutes(10); // 45m focus
    ui::render_app(&mut world_fb, assets, &f24, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_tab_focus_custom_2x.png"));

    // 7. Feature 27 Preview: Cozy Room Multiplayer (Host + 3 Guests in Frostpine & Riverbank + WORLD -> PARTY)
    let mut mp_state = GameState::new(state.cfg.clone(), core::state::SaveData::default(), true, Locale::Id);
    mp_state.mp.status = net::room::ConnectionStatus::Connected;
    mp_state.mp.nick_input = "Zufar".to_string();
    mp_state.mp.server_url_input = "wss://mp.codock.app/ws".to_string();
    mp_state.mp.public_rooms = vec![
        net::protocol::PublicRoomSummary {
            room_code: "FROS77".to_string(),
            host_name: "Zufar".to_string(),
            biome_id: "frostpine_valley".to_string(),
            member_count: 4,
            max_members: 8,
            locked: false,
        },
        net::protocol::PublicRoomSummary {
            room_code: "COZY24".to_string(),
            host_name: "Ayu".to_string(),
            biome_id: "cozy_riverbank".to_string(),
            member_count: 2,
            max_members: 8,
            locked: false,
        },
        net::protocol::PublicRoomSummary {
            room_code: "MAPL88".to_string(),
            host_name: "Raka".to_string(),
            biome_id: "maple_vale".to_string(),
            member_count: 3,
            max_members: 8,
            locked: false,
        },
    ];
    mp_state.ui_mode = UiMode::Expanded;
    mp_state.active_tab = ActiveTab::World;
    mp_state.world_sub_view = core::state::WorldSubView::Party;
    ui::render_app(&mut world_fb, assets, &mp_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_tab_world_party_lobby_2x.png"));

    // Populate a cozy 4-player room (Host + 3 Guests with distinct Paper-Doll outfits, emotes, speech bubbles & catch!)
    let local_id = mp_state.mp.local_player_id.clone();
    let g1_app = net::protocol::GuestAppearanceDto {
        skin: "skin_warm".to_string(),
        hair: "hair_amber".to_string(),
        hat: "hat_beanie".to_string(),
        shirt: "shirt_sage".to_string(),
        outer: "outer_none".to_string(),
        scarf: "scarf_amber".to_string(),
        pants: "pants_khaki".to_string(),
        boots: "boots_rain".to_string(),
        rod_level: 4,
        boat_level: 2,
        bobber: "bobber_classic".to_string(),
    };
    let g2_app = net::protocol::GuestAppearanceDto {
        skin: "skin_tan".to_string(),
        hair: "hair_night".to_string(),
        hat: "hat_rainhood".to_string(),
        shirt: "shirt_cream".to_string(),
        outer: "outer_vest".to_string(),
        scarf: "scarf_moss".to_string(),
        pants: "pants_cargo".to_string(),
        boots: "boots_sneaker".to_string(),
        rod_level: 5,
        boat_level: 3,
        bobber: "bobber_lantern".to_string(),
    };
    let g3_app = net::protocol::GuestAppearanceDto {
        skin: "skin_cream".to_string(),
        hair: "hair_auburn".to_string(),
        hat: "hat_cap".to_string(),
        shirt: "shirt_coral".to_string(),
        outer: "outer_overalls".to_string(),
        scarf: "scarf_pearl".to_string(),
        pants: "pants_slate".to_string(),
        boots: "boots_moss".to_string(),
        rod_level: 3,
        boat_level: 1,
        bobber: "bobber_classic".to_string(),
    };
    mp_state.mp.apply_server_msg(
        net::protocol::ServerMsg::RoomSnapshot {
            room_code: "FROS77".to_string(),
            host_id: local_id.clone(),
            biome_id: "frostpine_valley".to_string(),
            is_public: true,
            locked: false,
            members: vec![
                net::protocol::RoomMemberDto {
                    player_id: local_id.clone(),
                    nickname: "Zufar".to_string(),
                    tier: "free".to_string(),
                    appearance: mp_state.local_guest_appearance(),
                    fishing_phase: "Waiting".to_string(),
                    is_focusing: true,
                    public_goal: Some("Coding Codock".to_string()),
                },
                net::protocol::RoomMemberDto {
                    player_id: "g1".to_string(),
                    nickname: "Ayu".to_string(),
                    tier: "free".to_string(),
                    appearance: g1_app,
                    fishing_phase: "Waiting".to_string(),
                    is_focusing: true,
                    public_goal: None,
                },
                net::protocol::RoomMemberDto {
                    player_id: "g2".to_string(),
                    nickname: "Budi".to_string(),
                    tier: "free".to_string(),
                    appearance: g2_app,
                    fishing_phase: "Reeling".to_string(),
                    is_focusing: true,
                    public_goal: None,
                },
                net::protocol::RoomMemberDto {
                    player_id: "g3".to_string(),
                    nickname: "Raka".to_string(),
                    tier: "free".to_string(),
                    appearance: g3_app,
                    fishing_phase: "BreakCoffee".to_string(),
                    is_focusing: false,
                    public_goal: None,
                },
            ],
            visible_guest_ids: vec!["g1".into(), "g2".into(), "g3".into()],
            recent_chat: vec![
                net::protocol::EphemeralChatDto {
                    player_id: local_id.clone(),
                    nickname: "Zufar".to_string(),
                    text: "Halo semua, ayo fokus!".to_string(),
                    phrase_id: None,
                    ts_unix: 100,
                },
                net::protocol::EphemeralChatDto {
                    player_id: "g1".to_string(),
                    nickname: "Ayu".to_string(),
                    text: "Adem banget saljunya!".to_string(),
                    phrase_id: None,
                    ts_unix: 101,
                },
            ],
        },
        Locale::Id,
        false,
    );
    mp_state.mp.apply_server_msg(
        net::protocol::ServerMsg::MemberChat {
            entry: net::protocol::EphemeralChatDto {
                player_id: "g1".to_string(),
                nickname: "Ayu".to_string(),
                text: "Adem banget!".to_string(),
                phrase_id: None,
                ts_unix: 102,
            },
        },
        Locale::Id,
        false,
    );
    mp_state.mp.apply_server_msg(
        net::protocol::ServerMsg::MemberEmote {
            player_id: "g3".to_string(),
            emote_id: "coffee".to_string(),
        },
        Locale::Id,
        false,
    );
    mp_state.mp.apply_server_msg(
        net::protocol::ServerMsg::MemberCatch {
            player_id: "g2".to_string(),
            nickname: "Budi".to_string(),
            fish_id: "fish_aurora_trout".to_string(),
            weight_g: 890,
            grade: 3,
            bait: None,
        },
        Locale::Id,
        false,
    );
    mp_state.mp.local_emote = Some(("wave".to_string(), 3.0));

    // Render WORLD -> PARTY Active Room UI
    ui::render_app(&mut world_fb, assets, &mp_state, &mut mv_hits);
    save_fb_png_2x(&world_fb, &preview_dir.join("rust_tab_world_party_room_2x.png"));

    // Render 4 Players live in Frostpine Valley (180x135)
    mp_state.ui_mode = UiMode::Minimized;
    mp_state.save.settings.dock_edge = core::dock::DockEdge::Floating;
    mp_state.save.settings.notch_auto_hide = false;
    mp_state.save.settings.time_mode = "day".to_string();
    mp_state.save.settings.weather_mode = "sunny".to_string();
    mp_state.fishing.phase = core::fishing::FishingPhase::Waiting;
    mp_state.anim_time = 2.4;
    let mut mp_frost_fb = Framebuffer::new(180, 135);
    ui::render_app(&mut mp_frost_fb, assets, &mp_state, &mut mv_hits);
    save_fb_png_2x(&mp_frost_fb, &preview_dir.join("rust_mp_frostpine_4players_2x.png"));

    // Render 4 Players live in Cozy Riverbank (180x90)
    mp_state.mp.room_biome = Some(core::biome::BiomeId::CozyRiverbank);
    let mut mp_river_fb = Framebuffer::new(180, 90);
    ui::render_app(&mut mp_river_fb, assets, &mp_state, &mut mv_hits);
    save_fb_png_2x(&mp_river_fb, &preview_dir.join("rust_mp_riverbank_4players_2x.png"));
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
            completed_minutes: 1,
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
            locked: true,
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
            167,
            "All 167 modular sprites (147 prior + 20 Feature 26 Frostpine Valley assets) must load"
        );
        assert_eq!(bank.fallback_count, 0, "Zero missing-asset fallbacks expected");

        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);
        let mut fb = Framebuffer::new(180, 90);
        let mut hits = Vec::new();
        ui::render_app(&mut fb, &bank, &state, &mut hits);

        assert!(!fb.hit_test_scaled(10, 10, 2), "Empty sky pixel must pass clicks through");
        assert!(!fb.hit_test_scaled(0, 140, 2), "Far-left outer edge must remain transparent");
        assert!(!fb.hit_test_scaled(358, 140, 2), "Far-right outer edge must remain transparent");
        assert!(fb.hit_test_scaled(80, 140, 2), "Solid water pixel must capture clicks");
        assert!(fb.hit_test_scaled(180, 174, 2), "Progress bar must capture clicks");

        // Verify 4-plane translucent Misty rendering strictly preserves binary window alpha (0 or 255)
        state.save.settings.weather_mode = "misty".to_string();
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(
                chunk[3] == 0 || chunk[3] == 255,
                "Misty rendering must preserve strict binary window alpha (0 or 255), got {}",
                chunk[3]
            );
        }
        assert!(!fb.hit_test_scaled(10, 10, 2), "Misty sky corner must remain click-through");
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
        // Pin event time to a daytime slot so the test never flakes near local midnight.
        if let Some(ev) = state
            .sync_ui
            .events
            .iter_mut()
            .find(|e| e.local_id == "gcal:work@codock.dev:mock_ev_2")
        {
            ev.start_iso = "2026-11-27T10:00:00+07:00".to_string();
            ev.end_iso = "2026-11-27T10:30:00+07:00".to_string();
        }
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
        assert_eq!(
            cfg.items.len(),
            45,
            "12 Riverbank + 8 Bamboo Gorge + 8 Coral Cove + 8 Maple Vale + 8 Frostpine Valley fish + 1 Message Bottle expected"
        );
        assert_eq!(cfg.fish_items().len(), 44);
        assert_eq!(cfg.fish_for_biome("cozy_riverbank").len(), 12);
        assert_eq!(cfg.fish_for_biome("bamboo_mist_gorge").len(), 8);
        assert_eq!(cfg.fish_for_biome("coral_cove").len(), 8);
        assert_eq!(cfg.fish_for_biome("maple_vale").len(), 8);
        assert_eq!(cfg.fish_for_biome("frostpine_valley").len(), 8);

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

    // =========================================================================
    // Build 3 Phase 3B Tests — Weather, Frenzy, Frog Blessing, Daily Orders & Gear
    // =========================================================================

    #[test]
    fn test_weather_species_weights_speed_and_deep_work_auto_rain() {
        use crate::core::state::WeatherKind;
        use crate::core::timer::TimerMode;

        let cfg = GameConfig::embedded_default();
        let sun = FishingMachine::effective_weights_ext(&cfg, TimeOfDay::Day, WeatherKind::Sunny, 0.0, false);
        let rain = FishingMachine::effective_weights_ext(&cfg, TimeOfDay::Day, WeatherKind::CozyRain, 0.0, false);
        let mist = FishingMachine::effective_weights_ext(&cfg, TimeOfDay::Day, WeatherKind::Misty, 0.0, false);
        let get_w = |tbl: &[(&core::config::ItemDef, f64)], id: &str| {
            tbl.iter().find(|(it, _)| it.id == id).unwrap().1
        };

        // Cozy Rain boosts rain-loving species (+25%) & catch speed (1.10x)
        assert!(get_w(&rain, "fish_catfish") > get_w(&sun, "fish_catfish"));
        assert!(get_w(&rain, "fish_eel") > get_w(&sun, "fish_eel"));
        assert!(get_w(&rain, "fish_turtle") > get_w(&sun, "fish_turtle"));
        assert!(get_w(&rain, "fish_snakehead") > get_w(&sun, "fish_snakehead"));
        assert!((WeatherKind::CozyRain.speed_multiplier() - 1.10).abs() < 1e-6);
        assert!((WeatherKind::Breezy.speed_multiplier() - 1.10).abs() < 1e-6);

        // Misty boosts rare/mystic species (+30%)
        assert!(get_w(&mist, "fish_koi") > get_w(&sun, "fish_koi"));
        assert!(get_w(&mist, "fish_arowana") > get_w(&sun, "fish_arowana"));
        assert!(get_w(&mist, "fish_golden_carp") > get_w(&sun, "fish_golden_carp"));
        assert!(get_w(&mist, "fish_spirit_koi") > get_w(&sun, "fish_spirit_koi"));

        // Deep Work auto-enables CozyRain in "auto" weather mode, but manual override wins
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.auto_weather = WeatherKind::Sunny;
        state.set_timer_mode(TimerMode::DeepWork);
        state.timer.running = true;
        assert_eq!(state.effective_weather(), WeatherKind::CozyRain);

        state.save.settings.weather_mode = "misty".to_string();
        assert_eq!(state.effective_weather(), WeatherKind::Misty);
    }

    #[test]
    fn test_river_frenzy_activation_and_luck_boost() {
        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.timer.running = true;
        let base_luck_before = state.total_base_luck();
        assert!(!state.is_frenzy_active());

        // Drive cooldown to trigger River Frenzy during active focus
        state.frenzy_cooldown = 0.2;
        state.tick(0.35);
        assert!(state.is_frenzy_active(), "River Frenzy must activate when cooldown elapses during focus");
        assert!(
            state.total_base_luck() >= base_luck_before + 0.14,
            "River Frenzy must grant +15% Luck"
        );
    }

    #[test]
    fn test_clickable_frog_blessing_and_anti_double_click() {
        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg.clone(), SaveData::default(), true, Locale::En);
        state.save.coins = 20;
        let base_luck_before = state.total_base_luck();

        // Spawn perched Si Kodock
        state.wildlife.frog = Some(core::state::FrogEvent {
            spot: core::state::FrogSpot::LeftBoulder,
            elapsed: 0.5,
            sit_duration: 2.5,
            crouch_duration: 0.28,
            jump_duration: 0.62,
            splash_duration: 0.30,
            blessed: false,
        });

        assert!(state.click_frog(), "First click on perched Si Kodock must grant Blessing");
        assert_eq!(state.save.frog_blessing_catches, 3);
        assert_eq!(state.save.coins, 25);
        assert_eq!(state.save.stats.frog_blessings, 1);
        assert!(state.total_base_luck() >= base_luck_before + 0.14);

        // Second click during the same visit MUST NOT double-reward
        assert!(!state.click_frog(), "Clicking Si Kodock twice in one visit must be ignored");
        assert_eq!(state.save.coins, 25);
        assert_eq!(state.save.stats.frog_blessings, 1);

        // Landing a catch decrements blessing counter cleanly (3 -> 2)
        let sample = core::fishing::CatchOutcome {
            item_id: "fish_carp".to_string(),
            sprite_id: "fish_carp".to_string(),
            rarity: "Common".to_string(),
            weight_g: 500,
            grade: 1,
            used_star_bait: false,
            perfect_hook: false,
            bonus_coins: 0,
            bonus_star_bait: false,
        };
        state.handle_catch(sample);
        assert_eq!(state.save.frog_blessing_catches, 2);
    }

    #[test]
    fn test_daily_orders_and_new_baits_rods_boats_progression() {
        use crate::core::state::{DailyOrderKind, WeatherKind};

        let cfg = GameConfig::embedded_default();
        assert_eq!(cfg.rod_upgrades.len(), 5, "Rod upgrades must span Lv.1..5");
        assert_eq!(cfg.boat_upgrades.len(), 3, "Boat upgrades must span Lv.1..3");

        // 1. Deterministic 3 Daily Orders per date
        let o1 = economy::generate_daily_orders("2026-11-26", &cfg);
        let o2 = economy::generate_daily_orders("2026-11-26", &cfg);
        assert_eq!(o1.len(), 3);
        assert_eq!(o1, o2, "Daily orders must be 100% deterministic per YYYY-MM-DD");

        // 2. Progress tracking & single-claim rewards
        let mut state = GameState::new(cfg.clone(), SaveData::default(), true, Locale::En);
        state.save.daily_orders = o1;
        state.save.coins = 100;
        let species_target = match &state.save.daily_orders[0].kind {
            DailyOrderKind::CatchSpecies { item_id } => item_id.clone(),
            _ => panic!("Order 0 should be CatchSpecies"),
        };
        for _ in 0..2 {
            state.handle_catch(core::fishing::CatchOutcome {
                item_id: species_target.clone(),
                sprite_id: species_target.clone(),
                rarity: "Common".to_string(),
                weight_g: 900,
                grade: 3, // Also completes Order 1 (Trophy/Rare)!
                used_star_bait: false,
                perfect_hook: false,
                bonus_coins: 0,
                bonus_star_bait: false,
            });
        }
        assert!(state.save.daily_orders[0].is_claimable());
        assert!(state.save.daily_orders[1].is_claimable());
        let coins_before = state.save.coins;
        assert!(state.claim_daily_order(0));
        assert_eq!(state.save.coins, coins_before + 40);
        assert!(state.bait_count("bait_moss") >= 3);
        assert!(!state.claim_daily_order(0), "Already claimed order must not double-pay");

        // 3. Firefly bait boosts night/rare species even during Daytime; Moss bait boosts fish weight
        let base_day = FishingMachine::effective_weights_ext(&cfg, TimeOfDay::Day, WeatherKind::Sunny, 0.0, false);
        let ff_day = FishingMachine::effective_weights_ext(&cfg, TimeOfDay::Day, WeatherKind::Sunny, 0.25, true);
        let get_w = |tbl: &[(&core::config::ItemDef, f64)], id: &str| {
            tbl.iter().find(|(it, _)| it.id == id).unwrap().1
        };
        assert!(get_w(&ff_day, "fish_eel") > get_w(&base_day, "fish_eel") * 1.4);
        assert!(get_w(&ff_day, "fish_spirit_koi") > get_w(&base_day, "fish_spirit_koi") * 1.5);

        let mut rng_a = fastrand::Rng::with_seed(99);
        let mut rng_b = fastrand::Rng::with_seed(99);
        let mut sum_base = 0u64;
        let mut sum_moss = 0u64;
        for _ in 0..1500 {
            sum_base += FishingMachine::roll_catch_ext(&cfg, TimeOfDay::Day, WeatherKind::Sunny, 0.0, 0.0, false, false, &mut rng_a).weight_g as u64;
            sum_moss += FishingMachine::roll_catch_ext(&cfg, TimeOfDay::Day, WeatherKind::Sunny, 0.0, 0.35, false, false, &mut rng_b).weight_g as u64;
        }
        assert!(sum_moss > sum_base, "Moss + Boat weight bonus must increase average catch weight");

        // 4. Rod Lv.4-5 & Boat Lv.1-3 purchases + Moss/Firefly pack purchases
        state.save.coins = 5000;
        assert!(economy::buy_moss_pack(&mut state.save, &cfg));
        assert!(economy::buy_firefly_pack(&mut state.save, &cfg));
        for expected_rod in 2..=5 {
            assert!(economy::buy_next_rod(&mut state.save, &cfg));
            assert_eq!(state.save.rod_level, expected_rod);
        }
        assert!(!economy::buy_next_rod(&mut state.save, &cfg));
        for expected_boat in 2..=3 {
            assert!(economy::buy_next_boat(&mut state.save, &cfg));
            assert_eq!(state.save.boat_level, expected_boat);
        }
        assert!(!economy::buy_next_boat(&mut state.save, &cfg));
    }

    // =========================================================================
    // Magnetic Multi-Edge Smart Notch Tests
    // =========================================================================

    #[test]
    fn test_magnetic_edge_detection_and_top_right_safety_margin() {
        use crate::core::dock::{
            compute_dock_ratio, compute_window_pos_for_edge, detect_drop_edge, DockEdge, WorkArea,
            TOP_RIGHT_SAFE_MARGIN_PX,
        };

        let work = WorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };

        // Top / Bottom / Left / Right magnetic snap zones
        assert_eq!(detect_drop_edge(600, 12, 360, 180, work), DockEdge::Top);
        assert_eq!(detect_drop_edge(600, 845, 360, 180, work), DockEdge::Bottom);
        assert_eq!(detect_drop_edge(10, 420, 360, 180, work), DockEdge::Left);
        assert_eq!(detect_drop_edge(1545, 420, 360, 180, work), DockEdge::Right);

        // Far from all edges -> Floating
        assert_eq!(detect_drop_edge(700, 420, 360, 180, work), DockEdge::Floating);

        // Normalized ratio clamping
        assert!((compute_dock_ratio(DockEdge::Top, 780, 0, 360, 180, work) - 0.5).abs() < 0.01);

        // Top edge MUST enforce TOP_RIGHT_SAFE_MARGIN_PX so `_ [] X` caption buttons stay unobstructed
        let (tx, ty) = compute_window_pos_for_edge(DockEdge::Top, 0.99, 176, 32, work);
        assert_eq!(ty, work.top);
        assert!(
            tx + 176 <= work.right - TOP_RIGHT_SAFE_MARGIN_PX,
            "Top notch right edge ({}) must stay left of caption buttons ({})",
            tx + 176,
            work.right - TOP_RIGHT_SAFE_MARGIN_PX
        );

        // Bottom / Left / Right flush alignment
        let (_, by) = compute_window_pos_for_edge(DockEdge::Bottom, 0.90, 176, 32, work);
        assert_eq!(by + 32, work.bottom);
        let (lx, _) = compute_window_pos_for_edge(DockEdge::Left, 0.50, 44, 112, work);
        assert_eq!(lx, work.left);
        let (rx, _) = compute_window_pos_for_edge(DockEdge::Right, 0.50, 44, 112, work);
        assert_eq!(rx + 44, work.right);
    }

    #[test]
    fn test_dock_hover_intent_leave_grace_and_live_catch_morph() {
        use crate::core::dock::{DockEdge, NOTCH_TOP_CATCH_W, NOTCH_TOP_IDLE_W};

        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.set_dock_edge(DockEdge::Top, 0.5);
        state.save.settings.notch_auto_hide = true;
        state.dock.reveal = 0.0;
        state.dock.leave_grace_timer = 0.0;
        state.dock.hover_intent_timer = 0.0;
        state.hovered = false;

        // 1. Brief cursor graze (< 0.13s hover intent) must NOT pop open the diorama
        state.hovered = true;
        state.tick(0.06);
        assert_eq!(state.dock.reveal, 0.0, "Brief graze under hover intent must stay collapsed");

        // 2. Sustained hover past 0.13s opens smoothly to 1.0 while holding stage size CONSTANT (zero GDI realloc!)
        state.tick(0.10); // crosses 0.13s hover intent -> mid-reveal
        assert!(state.dock.is_animating(state.hovered));
        assert_eq!(state.active_logical_size(), (core::dock::BAY_W, core::dock::BAY_H));
        for _ in 0..24 {
            state.tick(0.03);
        }
        assert!(
            (state.dock.reveal - 1.0).abs() < 1e-4,
            "Sustained hover must reveal full diorama"
        );

        // 2b. 150ms tooltip hover progression on Peek toolbar button
        state.set_hovered_hit(Some((renderer::ui::UiAction::ToggleNotchAutoHide, 132, 4, 14, 14)));
        assert!(state.needs_tooltip_timer());
        state.tick(0.10);
        assert!(state.hovered_action_timer < 0.15);
        state.tick(0.06);
        assert!(state.hovered_action_timer >= 0.15, "Tooltip must activate once hover reaches 150ms");

        // 3. Mouse leaves -> stays flagged as animating (64 FPS!) during 0.45s leave grace, then collapses cleanly
        state.hovered = false;
        assert!(state.dock.is_animating(state.hovered));
        state.tick(0.20);
        assert!(
            state.dock.reveal > 0.95,
            "Leave grace must prevent jitter collapse on brief cursor exit"
        );
        assert!(state.hovered_action.is_none(), "Leaving widget must clear hovered tooltip immediately");
        for _ in 0..34 {
            state.tick(0.03);
        }
        assert!(
            state.dock.reveal < 0.01,
            "After leave grace + close transition, dock must return to compact Top Biome notch"
        );
        assert_eq!(state.active_logical_size().0, NOTCH_TOP_IDLE_W);

        // 4. Catch while collapsed -> triggers live catch toast & expands visible notch width inside fixed stage
        state.handle_catch(core::fishing::CatchOutcome {
            item_id: "fish_spirit_koi".to_string(),
            sprite_id: "fish_spirit_koi".to_string(),
            rarity: "Mythic".to_string(),
            weight_g: 2950,
            grade: 3,
            used_star_bait: true,
            perfect_hook: false,
            bonus_coins: 0,
            bonus_star_bait: false,
        });
        assert!(state.dock.catch_toast.is_some());
        for _ in 0..15 {
            state.tick(0.03);
        }
        assert!(state.dock.activity_morph > 0.95);
        assert_eq!(state.visible_logical_size().0, NOTCH_TOP_CATCH_W);
        assert_eq!(state.active_logical_size().0, NOTCH_TOP_CATCH_W);

        // 5. After 3.0s toast expires -> smoothly shrinks back to idle Top Biome notch
        for _ in 0..130 {
            state.tick(0.03);
        }
        assert!(state.dock.catch_toast.is_none());
        assert_eq!(state.active_logical_size().0, NOTCH_TOP_IDLE_W);
    }

    #[test]
    fn test_bottom_promenade_frog_hopping_blessing_and_deck_hover_bounds() {
        use crate::core::dock::{
            bottom_deck_hover_rect, DockEdge, BOTTOM_PROMENADE_H,
        };

        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.set_dock_edge(DockEdge::Bottom, 0.85);
        state.save.settings.notch_auto_hide = true;
        state.dock.set_promenade_width_from_work(1920, 2);
        state.dock.force_collapse();
        state.hovered = false;

        assert_eq!(state.active_logical_size(), (960, BOTTOM_PROMENADE_H));
        let (hx, hy, hw, hh) = bottom_deck_hover_rect(960, 0.85);
        assert!(hx >= 0 && hx + hw <= 960);
        assert_eq!((hy, hh), (0, BOTTOM_PROMENADE_H as i32));

        // Autonomous taskbar frog hops across the taskbar over time
        // (allow up to 20s sim time in case Si Kodock starts with a cozy croak/nap behavior)
        let start_x = state.dock.taskbar_frog.x;
        let mut saw_jump = false;
        let mut max_dx = 0.0f64;
        for _ in 0..700 {
            state.tick(0.05);
            if state.dock.taskbar_frog.y_lift > 1.0 {
                saw_jump = true;
            }
            max_dx = max_dx.max((state.dock.taskbar_frog.x - start_x).abs());
        }
        assert!(saw_jump, "Taskbar frog must perform parabolic hops across taskbar");
        assert!(
            max_dx > 25.0,
            "Taskbar frog must travel horizontally along the taskbar (max_dx={max_dx})"
        );

        // Clicking Si Kodock on Bottom Promenade grants Frog Blessing (+15% Luck 3x & +5C)
        let prev_coins = state.save.coins;
        assert!(state.click_frog());
        assert_eq!(state.save.frog_blessing_catches, 3);
        assert_eq!(state.save.coins, prev_coins + 5);
        assert!(state.dock.taskbar_frog.sparkle_timer > 0.5);
    }

    #[test]
    fn test_notch_rendering_all_edges_preserve_hard_binary_alpha() {
        use crate::core::dock::DockEdge;

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.save.settings.notch_auto_hide = true;
        state.ui_mode = UiMode::Minimized;
        state.dock.promenade_logical_w = 460;

        let mut fb = Framebuffer::new(180, 90);
        let mut hits = Vec::new();

        for edge in [
            DockEdge::Top,
            DockEdge::Bottom,
            DockEdge::Left,
            DockEdge::Right,
            DockEdge::Floating,
        ] {
            state.save.settings.dock_edge = edge;

            for reveal in [0.0, 0.5, 1.0] {
                state.dock.reveal = reveal;
                state.dock.activity_morph = 0.0;
                state.dock.catch_toast = None;
                state.fishing.phase = core::fishing::FishingPhase::Waiting;
                ui::render_app(&mut fb, &bank, &state, &mut hits);
                for chunk in fb.pixels.chunks_exact(4) {
                    assert!(
                        chunk[3] == 0 || chunk[3] == 255,
                        "Edge {edge:?} reveal={reveal} produced invalid alpha {}",
                        chunk[3]
                    );
                }
            }

            // Also verify Bite state emits clickable QuickHook hit rect & hard alpha
            if edge.is_docked() {
                state.dock.reveal = 0.0;
                state.dock.activity_morph = 1.0;
                state.fishing.phase = core::fishing::FishingPhase::Reeling;
                ui::render_app(&mut fb, &bank, &state, &mut hits);
                assert!(
                    hits.iter().any(|h| h.action == renderer::ui::UiAction::QuickHook),
                    "Collapsed Bite state on {edge:?} must expose clickable QuickHook action"
                );
                if edge == DockEdge::Bottom {
                    assert!(
                        hits.iter().any(|h| h.action == renderer::ui::UiAction::ClickFrog),
                        "Bottom Promenade must expose clickable Si Kodock frog action"
                    );
                }
                for chunk in fb.pixels.chunks_exact(4) {
                    assert!(chunk[3] == 0 || chunk[3] == 255);
                }
            }
        }
    }

    // =========================================================================
    // Phase 4 (4A + 4B + 4C) — RPG Bag Lock, Tackle Bench Crafting & Live Cosmetics
    // =========================================================================

    #[test]
    fn test_phase4_trophy_lock_protects_sell_one_and_sell_all() {
        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg.clone(), SaveData::default(), true, Locale::En);
        state.save.basket.push(core::state::BasketItem {
            item_id: "fish_carp".to_string(),
            weight_g: 420,
            grade: 1,
            locked: false,
        });
        state.save.basket.push(core::state::BasketItem {
            item_id: "fish_spirit_koi".to_string(),
            weight_g: 3150,
            grade: 3,
            locked: true,
        });
        state.save.basket.push(core::state::BasketItem {
            item_id: "fish_trout".to_string(),
            weight_g: 880,
            grade: 2,
            locked: false,
        });

        // 1. sell_one refuses to sell locked Spirit Koi at index 1
        assert!(
            economy::sell_one(&mut state.save, 1, &state.featured_fish_id, &cfg).is_none(),
            "Locked trophy fish must be protected from Sell 1"
        );
        assert_eq!(state.save.basket.len(), 3);

        // 2. sell_all sells only the 2 unlocked fish and preserves the locked Spirit Koi!
        let (sold_cnt, earned) = economy::sell_all(&mut state.save, &state.featured_fish_id, &cfg);
        assert_eq!(sold_cnt, 2);
        assert!(earned > 0);
        assert_eq!(state.save.basket.len(), 1);
        assert_eq!(state.save.basket[0].item_id, "fish_spirit_koi");
        assert!(state.save.basket[0].locked);

        // 3. Toggling lock off allows selling it cleanly
        state.selected_basket_idx = 0;
        assert!(state.toggle_lock_selected_fish());
        assert!(!state.save.basket[0].locked);
        assert!(economy::sell_one(&mut state.save, 0, &state.featured_fish_id, &cfg).is_some());
        assert!(state.save.basket.is_empty());

        // 4. Backward compatibility: legacy JSON BasketItem without `locked` defaults to false
        let legacy: core::state::BasketItem =
            serde_json::from_str(r#"{"item_id":"fish_carp","weight_g":450}"#).unwrap();
        assert!(!legacy.locked);
    }

    #[test]
    fn test_phase4_tackle_bench_crafting_auto_equip_and_charms() {
        use crate::core::state::WeatherKind;

        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);

        // Default unlocked gear includes classic hat & bobber
        assert!(state.is_gear_unlocked("hat_straw"));
        assert!(state.is_gear_unlocked("bobber_classic"));
        assert!(!state.is_gear_unlocked("charm_frog_bell"));

        // Seed crafting materials
        state.add_material("mat_driftwood", 10);
        state.add_material("mat_river_moss", 10);
        state.add_material("mat_glow_pebble", 10);
        state.add_material("mat_river_pearl", 10);
        state.add_material("mat_golden_scale", 5);

        // 1. Craft repeatable bait recipe (Moss Crumb x3)
        let moss_before = state.bait_count("bait_moss");
        assert!(state.can_craft("rcp_bait_moss"));
        assert!(state.craft_recipe("rcp_bait_moss"));
        assert_eq!(state.bait_count("bait_moss"), moss_before + 3);

        // 2. Craft Frog Bell charm -> unlocks & auto-equips + cannot be crafted twice!
        assert!(state.craft_recipe("rcp_charm_frog_bell"));
        assert!(state.is_gear_unlocked("charm_frog_bell"));
        assert_eq!(state.save.equipped_charm, "charm_frog_bell");
        assert!(!state.can_craft("rcp_charm_frog_bell"));

        // Frog Bell grants 4x Frog Blessing instead of 3x!
        state.wildlife.frog = Some(core::state::FrogEvent {
            spot: core::state::FrogSpot::RightDock,
            elapsed: 0.5,
            sit_duration: 2.8,
            crouch_duration: 0.28,
            jump_duration: 0.62,
            splash_duration: 0.30,
            blessed: false,
        });
        assert!(state.click_frog());
        assert_eq!(state.save.frog_blessing_catches, 4);

        // 3. Craft & equip Raindrop Charm -> adds +12% Luck during CozyRain
        assert!(state.craft_recipe("rcp_charm_raindrop"));
        assert_eq!(state.save.equipped_charm, "charm_raindrop");
        state.save.settings.weather_mode = "sunny".to_string();
        let luck_sunny = state.total_base_luck();
        state.save.settings.weather_mode = "rain".to_string();
        let luck_rain = state.total_base_luck();
        assert!(
            (luck_rain - luck_sunny - 0.12).abs() < 1e-6,
            "Raindrop Charm must grant +12% luck in CozyRain (diff={})",
            luck_rain - luck_sunny
        );
        assert_eq!(state.effective_weather(), WeatherKind::CozyRain);

        // 4. Craft Style cosmetics -> unlocks & auto-equips Hat, Bobber, Dock Decor
        assert!(state.craft_recipe("rcp_hat_bamboo"));
        assert_eq!(state.save.equipped_hat, "hat_bamboo");
        assert!(state.craft_recipe("rcp_bobber_lantern"));
        assert_eq!(state.save.equipped_bobber, "bobber_lantern");
        assert!(state.craft_recipe("rcp_decor_coffee"));
        assert_eq!(state.save.equipped_decor, "decor_coffee");

        // Toggling equipped Dock Decor removes it cleanly back to "none"
        state.equip_or_toggle_gear("decor_coffee");
        assert_eq!(state.save.equipped_decor, "none");
        state.equip_or_toggle_gear("decor_coffee");
        assert_eq!(state.save.equipped_decor, "decor_coffee");
    }

    #[test]
    fn test_phase4_custom_diorama_and_rpg_ui_preserve_hard_alpha() {
        use crate::core::crafting::CraftCategory;
        use crate::core::dock::DockEdge;
        use crate::core::state::{BagSubView, ShopSubView};

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);

        state.save.basket.push(core::state::BasketItem {
            item_id: "fish_spirit_koi".to_string(),
            weight_g: 3100,
            grade: 3,
            locked: true,
        });
        state.add_material("mat_driftwood", 4);
        state.add_material("mat_river_moss", 3);
        state.save.equipped_hat = "hat_bamboo".to_string();
        state.save.equipped_bobber = "bobber_lantern".to_string();
        state.save.equipped_decor = "decor_coffee".to_string();
        state.save.settings.time_mode = "night".to_string();

        let mut fb = Framebuffer::new(180, 90);
        let mut hits = Vec::new();

        // 1. Main Diorama (180x90) wearing custom Hat + Glowing Lantern Bobber + Steaming Coffee Mug
        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = DockEdge::Floating;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 2. Bottom Promenade wearing custom Hat + Lantern Bobber + Coffee Mug
        state.save.settings.dock_edge = DockEdge::Bottom;
        state.save.settings.notch_auto_hide = true;
        state.dock.force_collapse();
        state.dock.promenade_logical_w = 460;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 3. Expanded 5-Pillar BAG (Fish / Mats / Gear / Craft) & SHOP (Store / Orders)
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::Bag;
        for sub in [
            BagSubView::Fish,
            BagSubView::Mats,
            BagSubView::Gear,
            BagSubView::Craft,
        ] {
            state.bag_sub_view = sub;
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            assert!(!hits.is_empty());
            for chunk in fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }
        state.bag_sub_view = BagSubView::Craft;
        for cat in [CraftCategory::Bait, CraftCategory::Charm, CraftCategory::Style] {
            state.craft_filter = cat;
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            assert!(!hits.is_empty());
        }

        state.active_tab = ActiveTab::Shop;
        for sub in [ShopSubView::Store, ShopSubView::Orders] {
            state.shop_sub_view = sub;
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            assert!(!hits.is_empty());
            for chunk in fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }
    }

    // =========================================================================
    // Phase 5 (5A + 5B) — Multi-Biome Foundation, Anti-P2W Parity & Bamboo Mist Gorge
    // =========================================================================

    #[test]
    fn test_phase5_biome_economy_parity_and_native_isolation() {
        use crate::core::biome::BiomeId;
        use crate::core::state::WeatherKind;

        let cfg = GameConfig::embedded_default();

        // 1. Verify exact 1.0x Normalized Economy Parity (weighted expected coin value within +-2%)
        let expected_avg_coin = |biome_id: &str| -> f64 {
            let weights = FishingMachine::effective_weights_biome(
                &cfg,
                biome_id,
                TimeOfDay::Day,
                WeatherKind::Sunny,
                0.0,
                false,
            );
            let mut sum_w = 0.0;
            let mut sum_val = 0.0;
            for (it, w) in weights {
                if it.is_fish {
                    sum_w += w;
                    sum_val += w * (it.base_price as f64);
                }
            }
            sum_val / sum_w.max(1e-9)
        };
        let river_ev = expected_avg_coin(BiomeId::CozyRiverbank.id());
        let bamboo_ev = expected_avg_coin(BiomeId::BambooMistGorge.id());
        let rel_diff = (river_ev - bamboo_ev).abs() / river_ev;
        assert!(
            rel_diff <= 0.02,
            "Anti-P2W Economy Parity violated! Riverbank EV={river_ev:.2}g vs Bamboo EV={bamboo_ev:.2}g (diff={:.2}%)",
            rel_diff * 100.0
        );

        // 2. Verify strict native species isolation across 2000 rolls per biome
        let mut rng = fastrand::Rng::with_seed(2026);
        for _ in 0..2000 {
            let r_catch = FishingMachine::roll_catch_biome(
                &cfg,
                BiomeId::CozyRiverbank.id(),
                TimeOfDay::Day,
                WeatherKind::Sunny,
                0.25,
                0.0,
                false,
                false,
                &mut rng,
            );
            let r_item = cfg.find_item(&r_catch.item_id).unwrap();
            assert!(
                r_item.matches_biome(BiomeId::CozyRiverbank.id()),
                "Riverbank rolled foreign species {}",
                r_item.id
            );

            let b_catch = FishingMachine::roll_catch_biome(
                &cfg,
                BiomeId::BambooMistGorge.id(),
                TimeOfDay::Night,
                WeatherKind::Misty,
                0.25,
                0.0,
                false,
                false,
                &mut rng,
            );
            let b_item = cfg.find_item(&b_catch.item_id).unwrap();
            assert!(
                b_item.matches_biome(BiomeId::BambooMistGorge.id()),
                "Bamboo Mist Gorge rolled foreign species {}",
                b_item.id
            );
        }
    }

    #[test]
    fn test_phase5_sailing_preserves_focus_timer_and_pluggable_access() {
        use crate::core::biome::{BiomeAccess, BiomeDef, BiomeId};

        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.unlock_all_biomes = true;

        // Start Focus timer & tick 12 seconds
        state.toggle_focus();
        state.tick(12.0);
        assert!(state.timer.running);
        let rem_before = state.timer.remaining_secs;

        // Bamboo Mist Gorge is immediately open (FreeOpen)
        assert!(state.is_biome_unlocked(BiomeId::BambooMistGorge));
        assert!(state.sail_to_biome(BiomeId::BambooMistGorge));
        assert_eq!(state.active_biome(), BiomeId::BambooMistGorge);
        assert!(state.biome_transition_timer > 0.4);

        // Focus timer must remain uninterrupted with exact remaining time!
        assert!(state.timer.running, "Sailing must NEVER pause active Pomodoro timer");
        assert!(
            (state.timer.remaining_secs - rem_before).abs() < 1e-6,
            "Sailing must preserve exact remaining Pomodoro seconds"
        );

        // Sailing persists cleanly in SaveData roundtrip
        let json = serde_json::to_string(&state.save).unwrap();
        let loaded: SaveData = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.active_biome, "bamboo_mist_gorge");

        // Pluggable BiomeAccess policies (Starter / FreeOpen / Unlockable / DlcEntitlement)
        let mut probe = *BiomeId::BambooMistGorge.def();
        probe.access = BiomeAccess::Unlockable {
            min_boat_level: 2,
            min_unique_fish: 6,
            coin_cost: 150,
        };
        assert!(!probe.is_unlocked(&["cozy_riverbank".to_string()], &[]));
        assert!(probe.is_unlocked(&["bamboo_mist_gorge".to_string()], &[]));
        assert!(!probe.can_unlock(1, 6, 150));
        assert!(probe.can_unlock(2, 6, 150));

        probe.access = BiomeAccess::DlcEntitlement {
            steam_app_id: 999_001,
        };
        assert!(!probe.is_unlocked(&["bamboo_mist_gorge".to_string()], &[]));
        assert!(probe.is_unlocked(&[], &[999_001]));
        let _parity_check: f64 = BiomeDef::unlock_coin_cost(&probe) as f64;
        assert_eq!(_parity_check, 0.0);
    }

    #[test]
    fn test_phase5_bamboo_gorge_world_tab_and_notch_hard_alpha() {
        use crate::core::biome::BiomeId;
        use crate::core::dock::DockEdge;
        use crate::renderer::ui::UiAction;

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.unlock_all_biomes = true;

        let mut fb = Framebuffer::new(360, 240);
        let mut hits = Vec::new();

        // 1. WORLD tab with Bamboo Mist Gorge selected -> exposes SailBiome action & hard alpha
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::World;
        state.select_world_biome(BiomeId::BambooMistGorge);
        state.snap_world_map_pan();
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(
            hits.iter()
                .any(|h| h.action == UiAction::SailBiome(BiomeId::BambooMistGorge)),
            "WORLD tab must expose clickable SailBiome button for unlocked Bamboo Mist Gorge"
        );
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 2. WORLD -> Fishpedia sub-view with biome filter pills -> exposes SetLogBiome & hard alpha
        state.active_tab = ActiveTab::World;
        state.world_sub_view = core::state::WorldSubView::Fishpedia;
        state.log_biome_filter = BiomeId::BambooMistGorge;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(
            hits.iter()
                .any(|h| h.action == UiAction::SetLogBiome(BiomeId::CozyRiverbank))
                && hits
                    .iter()
                    .any(|h| h.action == UiAction::SetLogBiome(BiomeId::BambooMistGorge)),
            "WORLD -> Fishpedia must expose per-biome filter pills"
        );

        // 3. Bamboo Mist Gorge Main Diorama (Day, Night, Mid-Transition Wipe) & Smart Notch Edges
        state.sail_to_biome(BiomeId::BambooMistGorge);
        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = DockEdge::Floating;
        for (time_mode, wipe) in [("day", 0.0), ("night", 0.0), ("day", 0.28)] {
            state.save.settings.time_mode = time_mode.to_string();
            state.biome_transition_timer = wipe;
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            for chunk in fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }

        state.biome_transition_timer = 0.0;
        state.save.settings.notch_auto_hide = true;
        state.dock.force_collapse();
        state.dock.promenade_logical_w = 460;
        for edge in [DockEdge::Top, DockEdge::Left, DockEdge::Right, DockEdge::Bottom] {
            state.save.settings.dock_edge = edge;
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            for chunk in fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }
    }

    // =========================================================================
    // Phase 6 — Biome 3: Coral Cove (Teluk Karang) Parity, Isolation & Render QA
    // =========================================================================

    #[test]
    fn test_phase6_coral_cove_economy_parity_and_isolation() {
        use crate::core::biome::BiomeId;
        use crate::core::state::WeatherKind;

        let cfg = GameConfig::embedded_default();

        // 1. Verify exact 1.0x Normalized Economy Parity across all 3 biomes (+-2%)
        let expected_avg_coin = |biome_id: &str| -> f64 {
            let weights = FishingMachine::effective_weights_biome(
                &cfg,
                biome_id,
                TimeOfDay::Day,
                WeatherKind::Sunny,
                0.0,
                false,
            );
            let mut sum_w = 0.0;
            let mut sum_val = 0.0;
            for (it, w) in weights {
                if it.is_fish {
                    sum_w += w;
                    sum_val += w * (it.base_price as f64);
                }
            }
            sum_val / sum_w.max(1e-9)
        };

        let river_ev = expected_avg_coin(BiomeId::CozyRiverbank.id());
        let bamboo_ev = expected_avg_coin(BiomeId::BambooMistGorge.id());
        let coral_ev = expected_avg_coin(BiomeId::CoralCove.id());

        let diff_river = (coral_ev - river_ev).abs() / river_ev;
        let diff_bamboo = (coral_ev - bamboo_ev).abs() / bamboo_ev;
        assert!(
            diff_river <= 0.02 && diff_bamboo <= 0.02,
            "Anti-P2W Economy Parity violated! River={river_ev:.2}g Bamboo={bamboo_ev:.2}g Coral={coral_ev:.2}g"
        );

        // 2. Verify all 8 native Coral Cove marine species exist and are strictly isolated across 2000 rolls
        let coral_fish: Vec<_> = cfg
            .items_for_biome(BiomeId::CoralCove.id())
            .into_iter()
            .filter(|it| it.is_fish)
            .collect();
        assert_eq!(coral_fish.len(), 8, "Coral Cove must define 8 native marine species");

        let mut rng = fastrand::Rng::with_seed(6060);
        for _ in 0..2000 {
            let c_catch = FishingMachine::roll_catch_biome(
                &cfg,
                BiomeId::CoralCove.id(),
                TimeOfDay::Night,
                WeatherKind::CozyRain,
                0.35,
                0.0,
                false,
                true,
                &mut rng,
            );
            let c_item = cfg.find_item(&c_catch.item_id).unwrap();
            assert!(
                c_item.matches_biome(BiomeId::CoralCove.id()),
                "Coral Cove rolled foreign species {}",
                c_item.id
            );
        }
    }

    #[test]
    fn test_phase6_coral_cove_world_log_and_notch_hard_alpha() {
        use crate::core::biome::BiomeId;
        use crate::core::dock::DockEdge;
        use crate::renderer::ui::UiAction;

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.unlock_all_biomes = true;

        // 1. Sailing to Coral Cove is FreeOpen, preserves active Focus timer, and roundtrips cleanly
        state.toggle_focus();
        state.tick(7.5);
        let rem_before = state.timer.remaining_secs;
        assert!(state.is_biome_unlocked(BiomeId::CoralCove));
        assert!(state.sail_to_biome(BiomeId::CoralCove));
        assert_eq!(state.active_biome(), BiomeId::CoralCove);
        assert!(state.timer.running);
        assert!((state.timer.remaining_secs - rem_before).abs() < 1e-6);

        let json = serde_json::to_string(&state.save).unwrap();
        let loaded: SaveData = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.active_biome, "coral_cove");

        let mut fb = Framebuffer::new(360, 240);
        let mut hits = Vec::new();

        // 2. WORLD tab exposes all 3 biome selectors & SailBiome(CoralCove) when on another biome
        state.save.active_biome = BiomeId::CozyRiverbank.id().to_string();
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::World;
        state.select_world_biome(BiomeId::CoralCove);
        state.snap_world_map_pan();
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::CozyRiverbank)));
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::BambooMistGorge)));
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::CoralCove)));
        assert!(hits.iter().any(|h| h.action == UiAction::SailBiome(BiomeId::CoralCove)));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 3. WORLD -> Fishpedia exposes all 3 biome filter pills (RIVER / BAMBOO / CORAL)
        state.active_tab = ActiveTab::World;
        state.world_sub_view = core::state::WorldSubView::Fishpedia;
        state.log_biome_filter = BiomeId::CoralCove;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::SetLogBiome(BiomeId::CozyRiverbank)));
        assert!(hits.iter().any(|h| h.action == UiAction::SetLogBiome(BiomeId::BambooMistGorge)));
        assert!(hits.iter().any(|h| h.action == UiAction::SetLogBiome(BiomeId::CoralCove)));

        // 4. Coral Cove Diorama across Day/Evening/Night/Misty/Rain/Transition preserves hard binary alpha & open sky click-through
        state.sail_to_biome(BiomeId::CoralCove);
        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = DockEdge::Floating;
        let mut mini_fb = Framebuffer::new(180, 90);
        for (time_mode, weather_mode, wipe) in [
            ("day", "sunny", 0.0),
            ("evening", "sunny", 0.0),
            ("night", "sunny", 0.0),
            ("day", "rain", 0.0),
            ("day", "misty", 0.0),
            ("day", "sunny", 0.25),
        ] {
            state.save.settings.time_mode = time_mode.to_string();
            state.save.settings.weather_mode = weather_mode.to_string();
            state.biome_transition_timer = wipe;
            ui::render_app(&mut mini_fb, &bank, &state, &mut hits);
            for chunk in mini_fb.pixels.chunks_exact(4) {
                assert!(
                    chunk[3] == 0 || chunk[3] == 255,
                    "Coral Cove ({time_mode}/{weather_mode}) must preserve strict binary window alpha, got {}",
                    chunk[3]
                );
            }
            if wipe == 0.0 {
                assert!(
                    !mini_fb.hit_test_scaled(6, 6, 2),
                    "Coral Cove top-left sky corner must remain transparent click-through"
                );
            }
        }

        // 4b. Verify Coral Cove Misty weather stays strictly ABOVE the waterline (y <= 43):
        // every underwater pixel (y >= 44) must remain 100% identical to Sunny!
        state.biome_transition_timer = 0.0;
        state.save.settings.time_mode = "day".to_string();
        state.save.settings.weather_mode = "sunny".to_string();
        let mut sunny_fb = Framebuffer::new(180, 90);
        ui::render_app(&mut sunny_fb, &bank, &state, &mut hits);
        state.save.settings.weather_mode = "misty".to_string();
        let mut misty_fb = Framebuffer::new(180, 90);
        ui::render_app(&mut misty_fb, &bank, &state, &mut hits);
        let underwater_start = (44 * 180 * 4) as usize;
        assert_eq!(
            &sunny_fb.pixels[underwater_start..],
            &misty_fb.pixels[underwater_start..],
            "Coral Cove Misty fog must stay strictly above waterline (y<=43) and never bleed underwater!"
        );
        assert_ne!(
            &sunny_fb.pixels[..underwater_start],
            &misty_fb.pixels[..underwater_start],
            "Coral Cove Misty fog must visibly appear above the sea surface (y<=43)"
        );

        // 5. All 4 Smart Notch edges (Top, Left, Right, Bottom Promenade) in Coral Cove preserve hard binary alpha
        state.biome_transition_timer = 0.0;
        state.save.settings.weather_mode = "sunny".to_string();
        state.save.settings.notch_auto_hide = true;
        state.dock.force_collapse();
        state.dock.promenade_logical_w = 460;
        for edge in [DockEdge::Top, DockEdge::Left, DockEdge::Right, DockEdge::Bottom] {
            state.save.settings.dock_edge = edge;
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            for chunk in fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }
    }

    #[test]
    fn test_procedural_audio_engine_biomes_sfx_and_stealth_mute() {
        use crate::audio::{AudioSnapshot, CozySynth, SfxEvent};
        use crate::core::biome::BiomeId;
        use crate::core::state::{TimeOfDay, WeatherKind};

        let mut snap = AudioSnapshot {
            enabled: true,
            muted_by_stealth: false,
            biome: BiomeId::CozyRiverbank,
            weather: WeatherKind::Sunny,
            time_of_day: TimeOfDay::Day,
            ambient_volume: 0.70,
            sfx_volume: 0.80,
            is_frenzy: false,
            mixer_rain: false,
            mixer_campfire: false,
            mixer_breeze: false,
            ..AudioSnapshot::default()
        };
        let mut synth = CozySynth::new(snap);
        let mut buf = vec![0i16; 4096 * 2];

        // 1. Verify all 3 biomes + CozyRain + Night render smooth non-silent stereo PCM without clipping
        for (biome, weather, tod) in [
            (BiomeId::CozyRiverbank, WeatherKind::Sunny, TimeOfDay::Day),
            (BiomeId::CozyRiverbank, WeatherKind::CozyRain, TimeOfDay::Night),
            (BiomeId::BambooMistGorge, WeatherKind::Misty, TimeOfDay::Morning),
            (BiomeId::CoralCove, WeatherKind::Breezy, TimeOfDay::Evening),
        ] {
            snap.biome = biome;
            snap.weather = weather;
            snap.time_of_day = tod;
            synth.update_snapshot(snap);

            let mut energy: f64 = 0.0;
            let mut peak: i32 = 0;
            for _ in 0..8 {
                synth.render_i16(&mut buf);
                for &s in &buf {
                    let v = (s as i32).abs();
                    peak = peak.max(v);
                    energy += (s as f64) * (s as f64);
                }
            }
            let rms = (energy / (buf.len() as f64 * 8.0)).sqrt();
            assert!(
                rms > 40.0,
                "Expected audible ambient soundscape for {:?}/{:?}, got RMS={rms:.2}",
                biome,
                weather
            );
            assert!(
                peak <= 32_767,
                "Soft limiter must prevent hard clipping, got peak={peak}"
            );
            assert!(!synth.is_effectively_silent());
        }

        // 2. Verify polyphonic SFX synthesis renders audible transients even with ambient muted (0%)
        snap.ambient_volume = 0.0;
        snap.sfx_volume = 0.85;
        synth.update_snapshot(snap);
        for _ in 0..16 {
            synth.render_i16(&mut buf);
        }
        for ev in [
            SfxEvent::Cast,
            SfxEvent::Bite,
            SfxEvent::Catch {
                stars: 3,
                is_rare: true,
            },
            SfxEvent::FrogRibbit,
            SfxEvent::FocusComplete,
            SfxEvent::BreakComplete,
            SfxEvent::FrenzyStart,
            SfxEvent::SailWhoosh,
            SfxEvent::CoinClink,
        ] {
            synth.trigger_sfx(ev);
            synth.render_i16(&mut buf);
            let peak = buf.iter().map(|&s| (s as i32).abs()).max().unwrap_or(0);
            assert!(
                peak > 150,
                "Expected audible transient for SFX {:?}, got peak={peak}",
                ev
            );
        }

        // 3. Verify Meeting Stealth auto-mute smoothly fades to silence (0% CPU idle gate)
        snap.ambient_volume = 0.70;
        snap.muted_by_stealth = true;
        synth.update_snapshot(snap);
        for _ in 0..30 {
            synth.render_i16(&mut buf);
        }
        assert!(
            synth.is_effectively_silent(),
            "Synth must reach silence after Meeting Stealth fade-out"
        );
        let tail_peak = buf.iter().map(|&s| (s as i32).abs()).max().unwrap_or(0);
        assert!(
            tail_peak <= 2,
            "Muted stealth tail must be silent, got peak={tail_peak}"
        );

        // 4. Verify manual Audio OFF also fades to silence cleanly
        snap.muted_by_stealth = false;
        snap.enabled = true;
        synth.update_snapshot(snap);
        for _ in 0..10 {
            synth.render_i16(&mut buf);
        }
        assert!(!synth.is_effectively_silent());
        snap.enabled = false;
        synth.update_snapshot(snap);
        for _ in 0..30 {
            synth.render_i16(&mut buf);
        }
        assert!(synth.is_effectively_silent());
    }

    #[test]
    fn test_audio_settings_backward_compat_ui_and_triggers() {
        use crate::audio::SfxEvent;
        use crate::core::biome::BiomeId;
        use crate::core::state::SettingsData;
        use crate::renderer::ui::UiAction;

        // 1. Legacy save.json without ambient_volume / sfx_volume deserializes with cozy defaults (65 / 75)
        let legacy_json = r#"{"always_on_top":true,"scale":2,"sound_enabled":false,"time_mode":"auto","focus_minutes":25,"break_minutes":5}"#;
        let parsed: SettingsData = serde_json::from_str(legacy_json).expect("legacy settings json");
        assert!(!parsed.sound_enabled);
        assert_eq!(parsed.ambient_volume, 65);
        assert_eq!(parsed.sfx_volume, 75);

        // 2. State helpers, volume cycles, and SFX triggers
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let cfg = GameConfig::load(&root);
        let bank = AssetBank::load_from_root(&root);
        let mut state = GameState::new(cfg, crate::core::state::SaveData::default(), true, Locale::En);
        assert!(state.save.settings.sound_enabled);
        assert_eq!(state.save.settings.ambient_volume, 65);
        assert_eq!(state.save.settings.sfx_volume, 75);

        state.toggle_sound();
        assert!(!state.save.settings.sound_enabled);
        assert!(!state.audio_snapshot().enabled);
        state.toggle_sound();
        assert!(state.save.settings.sound_enabled);
        assert!(state.audio_snapshot().enabled);

        let before_amb = state.save.settings.ambient_volume;
        state.cycle_ambient_volume();
        assert_ne!(state.save.settings.ambient_volume, before_amb);

        let _ = state.take_pending_sfx();
        state.cycle_sfx_volume();
        assert!(state.take_pending_sfx().contains(&SfxEvent::CoinClink));

        state.save.unlocked_biomes.push(BiomeId::BambooMistGorge.id().to_string());
        assert!(state.sail_to_biome(BiomeId::BambooMistGorge));
        assert!(state.take_pending_sfx().contains(&SfxEvent::SailWhoosh));

        // 3. Peek Toolbar exposes 1-click speaker button & LOG Settings exposes Audio/AMB/SFX controls with strict binary alpha
        let mut mini_fb = Framebuffer::new(180, 90);
        let mut hits = Vec::new();
        state.ui_mode = UiMode::Minimized;
        state.hovered = true;
        ui::render_app(&mut mini_fb, &bank, &state, &mut hits);
        assert!(
            hits.iter().any(|h| h.action == UiAction::ToggleSound),
            "Peek Toolbar must expose 1-click ToggleSound speaker button"
        );
        for chunk in mini_fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        let mut exp_fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::Audio;
        ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::ToggleSound));
        assert!(hits.iter().any(|h| h.action == UiAction::CycleAmbientVolume));
        assert!(hits.iter().any(|h| h.action == UiAction::CycleSfxVolume));
        assert!(hits.iter().any(|h| h.action == UiAction::TestAudioChime));
        for chunk in exp_fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }
    }

    #[test]
    fn test_feature14_five_pillar_navigation_and_hard_alpha() {
        use crate::audio::SfxEvent;
        use crate::core::biome::BiomeId;
        use crate::core::state::{
            ActiveTab, BagSubView, FocusSubView, SetupSubView, ShopSubView, WorldSubView,
        };
        use crate::renderer::ui::{apply_ui_action, UiAction};

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.ui_mode = UiMode::Expanded;

        let mut fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();

        // 1. Top bar always exposes all 5 pillars + Quick Mute Speaker + Minimize + Companion OpenBaitShop
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        for tab in [
            ActiveTab::FocusTasks,
            ActiveTab::World,
            ActiveTab::Bag,
            ActiveTab::Shop,
            ActiveTab::Setup,
        ] {
            assert!(
                hits.iter().any(|h| h.action == UiAction::SelectTab(tab)),
                "Top bar must expose 5-pillar tab {tab:?}"
            );
        }
        assert!(hits.iter().any(|h| h.action == UiAction::ToggleSound));
        assert!(hits.iter().any(|h| h.action == UiAction::ToggleExpand));
        assert!(hits.iter().any(|h| h.action == UiAction::OpenBaitShop));

        // 2. Cross-tab shortcuts: OpenBiomeDex, OpenBaitShop, OpenAccountSetup, TestAudioChime
        apply_ui_action(&mut state, UiAction::OpenBiomeDex(BiomeId::CoralCove));
        assert_eq!(state.active_tab, ActiveTab::World);
        assert_eq!(state.world_sub_view, WorldSubView::Fishpedia);
        assert_eq!(state.log_biome_filter, BiomeId::CoralCove);

        apply_ui_action(&mut state, UiAction::OpenBaitShop);
        assert_eq!(state.active_tab, ActiveTab::Shop);
        assert_eq!(state.shop_sub_view, ShopSubView::Store);

        apply_ui_action(&mut state, UiAction::OpenAccountSetup);
        assert_eq!(state.active_tab, ActiveTab::Setup);
        assert_eq!(state.setup_sub_view, SetupSubView::Account);

        let _ = state.take_pending_sfx();
        apply_ui_action(&mut state, UiAction::TestAudioChime);
        assert!(
            state
                .take_pending_sfx()
                .iter()
                .any(|e| matches!(e, SfxEvent::Catch { .. })),
            "TestAudioChime must emit an audible chime SFX when sound is enabled"
        );

        // 3. Render every single tab & sub-view and verify strict binary window alpha (0 or 255)
        let views: Vec<(ActiveTab, Box<dyn Fn(&mut GameState)>)> = vec![
            (ActiveTab::FocusTasks, Box::new(|s| s.focus_sub_view = FocusSubView::Tasks)),
            (ActiveTab::FocusTasks, Box::new(|s| s.focus_sub_view = FocusSubView::Agenda)),
            (ActiveTab::World, Box::new(|s| s.world_sub_view = WorldSubView::Spots)),
            (ActiveTab::World, Box::new(|s| s.world_sub_view = WorldSubView::Fishpedia)),
            (ActiveTab::Bag, Box::new(|s| s.bag_sub_view = BagSubView::Fish)),
            (ActiveTab::Bag, Box::new(|s| s.bag_sub_view = BagSubView::Mats)),
            (ActiveTab::Bag, Box::new(|s| s.bag_sub_view = BagSubView::Gear)),
            (ActiveTab::Bag, Box::new(|s| s.bag_sub_view = BagSubView::Craft)),
            (ActiveTab::Shop, Box::new(|s| s.shop_sub_view = ShopSubView::Store)),
            (ActiveTab::Shop, Box::new(|s| s.shop_sub_view = ShopSubView::Orders)),
            (ActiveTab::Setup, Box::new(|s| s.setup_sub_view = SetupSubView::General)),
            (ActiveTab::Setup, Box::new(|s| s.setup_sub_view = SetupSubView::Account)),
        ];
        for (tab, prep) in views {
            state.active_tab = tab;
            prep(&mut state);
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            for chunk in fb.pixels.chunks_exact(4) {
                assert!(
                    chunk[3] == 0 || chunk[3] == 255,
                    "5-pillar view {tab:?} produced non-binary alpha {}",
                    chunk[3]
                );
            }
        }
    }

    #[test]
    fn test_session_haul_card_break_summary_no_extra_bonus_and_hard_alpha() {
        use crate::core::fishing::CatchOutcome;
        use crate::core::state::{ActiveTab, BagSubView};
        use crate::renderer::ui::{apply_ui_action, UiAction};

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let completion_bonus = cfg.session_completion_bonus_coins;
        let mut save = SaveData::default();
        save.coins = 100;
        let mut state = GameState::new(cfg, save, true, Locale::Id);

        // Start a Focus session (fast_demo = 60s focus -> 1m)
        state.toggle_focus();
        assert!(state.timer.is_actively_focusing());
        assert!(state.active_session_haul().is_none());

        // Land 2 catches during Focus (1st new species, 2nd repeat with quick-hook +5C)
        state.handle_catch(CatchOutcome {
            item_id: "fish_loach".to_string(),
            sprite_id: "fish_loach".to_string(),
            weight_g: 180,
            rarity: "Common".to_string(),
            used_star_bait: false,
            grade: 1,
            perfect_hook: false,
            bonus_coins: 0,
            bonus_star_bait: false,
        });
        state.handle_catch(CatchOutcome {
            item_id: "fish_golden_carp".to_string(),
            sprite_id: "fish_golden_carp".to_string(),
            weight_g: 9999,
            rarity: "Rare".to_string(),
            used_star_bait: false,
            grade: 3,
            perfect_hook: true,
            bonus_coins: 5,
            bonus_star_bait: false,
        });

        let coins_before_complete = state.save.coins;
        assert_eq!(coins_before_complete, 105);

        // Complete the Focus session -> transitions to Break & spawns Session Haul Card
        for _ in 0..125 {
            state.tick(0.5);
            if state.timer.is_on_break() {
                break;
            }
        }
        assert!(state.timer.is_on_break());

        // Zero extra bonus coins added beyond standard session_completion_bonus_coins!
        assert_eq!(
            state.save.coins,
            coins_before_complete + completion_bonus,
            "Session Haul Card must not grant any extra bonus coins"
        );

        let haul = state
            .active_session_haul()
            .expect("Session Haul Card must appear automatically upon entering Break")
            .clone();
        assert_eq!(haul.focus_minutes, 1);
        assert!(haul.fish_caught >= 2);
        assert!(haul.new_species >= 2);
        assert!(haul.coins_earned >= completion_bonus + 5);
        assert_eq!(haul.best_sprite_id.as_deref(), Some("fish_golden_carp"));
        assert_eq!(haul.best_grade, 3);

        // Render both Expanded (360x240) and Peek (180x90) Haul Card -> verify hit buttons & hard binary alpha
        let mut exp_fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();
        state.ui_mode = UiMode::Expanded;
        ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::DismissSessionHaul));
        assert!(hits.iter().any(|h| h.action == UiAction::OpenHaulBag));
        for chunk in exp_fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        let mut mini_fb = Framebuffer::new(180, 90);
        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = core::dock::DockEdge::Floating;
        state.save.settings.notch_auto_hide = false;
        ui::render_app(&mut mini_fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::DismissSessionHaul));
        for chunk in mini_fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // OpenHaulBag dismisses the card and jumps straight to BAG -> FISH
        apply_ui_action(&mut state, UiAction::OpenHaulBag);
        assert!(state.active_session_haul().is_none());
        assert_eq!(state.active_tab, ActiveTab::Bag);
        assert_eq!(state.bag_sub_view, BagSubView::Fish);
    }

    #[test]
    fn test_feature16_modular_wardrobe_boutique_craft_and_hard_alpha() {
        use crate::core::state::{ActiveTab, BagSubView, ShopSubView, WardrobeTab};
        use crate::core::wardrobe::{OutfitFilter, WardrobeSlot};
        use crate::renderer::ui::{apply_ui_action, UiAction};

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);

        // 1. Legacy SaveData without wardrobe fields deserializes cleanly to classic defaults
        let legacy_json = r#"{"version":1,"coins":200,"rod_level":1,"basket_level":1,"boat_level":1,"equipped_bait":"none","bait_counts":{},"basket":[],"collection":{},"tasks":[],"stats":{"total_focus_minutes":0,"completed_sessions":0},"settings":{"scale":2,"sound_enabled":true,"always_on_top":true,"time_mode":"auto","focus_minutes":25,"break_minutes":5}}"#;
        let legacy_save: SaveData =
            serde_json::from_str(legacy_json).expect("Legacy save must deserialize with wardrobe defaults");
        assert_eq!(legacy_save.equipped_skin, "skin_peach");
        assert_eq!(legacy_save.equipped_hair, "hair_bark");
        assert_eq!(legacy_save.equipped_shirt, "shirt_terracotta");
        assert_eq!(legacy_save.equipped_outer, "outer_overalls");
        assert_eq!(legacy_save.equipped_scarf, "scarf_terracotta");
        assert_eq!(legacy_save.equipped_pants, "pants_denim");
        assert_eq!(legacy_save.equipped_boots, "boots_cedar");

        let mut state = GameState::new(cfg, legacy_save, true, Locale::Id);
        let base_rod_lvl = state.save.rod_level;
        let base_boat_lvl = state.save.boat_level;

        // 2. All Skin & Hair options + bare head / no outer / no scarf are free from start
        assert!(state.is_gear_unlocked("skin_oak"));
        assert!(state.is_gear_unlocked("hair_silver"));
        assert!(state.is_gear_unlocked("hat_none"));
        assert!(state.is_gear_unlocked("outer_none"));
        assert!(state.is_gear_unlocked("scarf_none"));

        assert!(state.equip_or_toggle_gear("skin_oak"));
        assert!(state.equip_or_toggle_gear("hair_silver"));
        assert!(state.equip_or_toggle_gear("hat_none"));
        assert_eq!(state.save.equipped_skin, "skin_oak");
        assert_eq!(state.save.equipped_hair, "hair_silver");
        assert_eq!(state.save.equipped_hat, "hat_none");

        // 3. Boutique purchase deducts exact coins, unlocks & equips live, zero stat mutation!
        assert!(!state.is_gear_unlocked("outer_vest"));
        let coins_before = state.save.coins;
        assert!(state.buy_wardrobe_item("outer_vest")); // 120C
        assert_eq!(state.save.coins, coins_before - 120);
        assert!(state.is_gear_unlocked("outer_vest"));
        assert_eq!(state.save.equipped_outer, "outer_vest");
        // Pure cosmetic guarantee: rod/boat/luck untouched
        assert_eq!(state.save.rod_level, base_rod_lvl);
        assert_eq!(state.save.boat_level, base_boat_lvl);

        // Insufficient coins guard (80C left, cardigan costs 145C)
        assert!(!state.buy_wardrobe_item("outer_cardigan"));
        assert!(!state.is_gear_unlocked("outer_cardigan"));
        assert_eq!(state.save.coins, 80);

        // 4. Crafting a wardrobe garment (`rcp_outer_raincoat`) unlocks & auto-equips!
        state.add_material("mat_river_moss", 2);
        state.add_material("mat_glow_pebble", 2);
        assert!(state.craft_recipe("rcp_outer_raincoat"));
        assert!(state.is_gear_unlocked("outer_raincoat"));
        assert_eq!(state.save.equipped_outer, "outer_raincoat");

        // 5. Randomize keeps Skin & Hair identity untouched while only picking owned clothes
        state.randomize_wardrobe();
        assert_eq!(state.save.equipped_skin, "skin_oak");
        assert_eq!(state.save.equipped_hair, "hair_silver");
        assert!(state.is_gear_unlocked(&state.save.equipped_outer));
        assert!(state.is_gear_unlocked(&state.save.equipped_pants));

        // 6. Render Wardrobe Studio (`BAG -> GEAR`), Boutique Try-On (`SHOP -> OUTFIT`), and Peek Diorama -> strict binary alpha!
        let mut exp_fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::Bag;
        state.bag_sub_view = BagSubView::Gear;
        for tab in [
            WardrobeTab::Slot(WardrobeSlot::Hat),
            WardrobeTab::Slot(WardrobeSlot::Shirt),
            WardrobeTab::Slot(WardrobeSlot::Outer),
            WardrobeTab::Slot(WardrobeSlot::Scarf),
            WardrobeTab::Slot(WardrobeSlot::Pants),
            WardrobeTab::Slot(WardrobeSlot::Boots),
            WardrobeTab::Slot(WardrobeSlot::Skin),
            WardrobeTab::Slot(WardrobeSlot::Hair),
            WardrobeTab::Gear,
        ] {
            apply_ui_action(&mut state, UiAction::SetWardrobeTab(tab));
            ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
            for chunk in exp_fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }

        // Open Outfit Boutique via shortcut action & render all 4 filters
        apply_ui_action(&mut state, UiAction::OpenOutfitBoutique);
        assert_eq!(state.active_tab, ActiveTab::Shop);
        assert_eq!(state.shop_sub_view, ShopSubView::Outfit);
        for flt in [
            OutfitFilter::All,
            OutfitFilter::Hat,
            OutfitFilter::Top,
            OutfitFilter::Bottom,
        ] {
            apply_ui_action(&mut state, UiAction::SetOutfitFilter(flt));
            ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
            for chunk in exp_fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }
    }

    #[test]
    fn test_feature17_global_world_map_overview_drawer_and_hard_alpha() {
        use crate::core::biome::BiomeId;
        use crate::core::state::{ActiveTab, UiMode, WorldSubView};
        use crate::renderer::ui::{apply_ui_action, UiAction};
        use crate::renderer::world_map;

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.unlock_all_biomes = true;

        let mut fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();

        // 1. Default WORLD -> SPOTS opens in Full-Width Archipelago Overview (no drawer blocking east frontier)
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::World;
        state.world_sub_view = WorldSubView::Spots;
        assert!(!state.world_map_card_open);
        assert_eq!(state.world_map_pan_x, 0.0);

        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::CozyRiverbank)));
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::BambooMistGorge)));
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::CoralCove)));
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::MapleVale)));
        assert!(
            hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::FrostpineValley)),
            "Overview map must expose clickable northeast Frostpine Valley waypoint"
        );
        assert!(
            !hits.iter().any(|h| h.action == UiAction::CloseWorldSpotCard),
            "Overview map must not render spot drawer close button before a pin is clicked"
        );
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(
                chunk[3] == 0 || chunk[3] == 255,
                "Translucent world map clouds must strictly preserve hard binary window alpha"
            );
        }

        // 2. Clicking '???' frontier shows localized toast without opening a broken biome card
        apply_ui_action(&mut state, UiAction::WorldFrontierHint);
        assert!(state.toast_text.is_some());
        assert!(!state.world_map_card_open);

        // 3. Clicking a fishing spot pin opens the floating Spot Detail Drawer & smoothly pans camera left
        apply_ui_action(&mut state, UiAction::SelectWorldBiome(BiomeId::BambooMistGorge));
        assert!(state.world_map_card_open);
        assert_eq!(state.world_selected_biome, BiomeId::BambooMistGorge);
        for _ in 0..30 {
            state.tick(0.05);
        }
        assert!(
            (state.world_map_pan_x - world_map::PAN_WHEN_DRAWER_OPEN).abs() < 0.5,
            "Map camera must smoothly ease to PAN_WHEN_DRAWER_OPEN when drawer opens"
        );

        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::CozyRiverbank)));
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::BambooMistGorge)));
        assert!(hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::CoralCove)));
        assert!(hits.iter().any(|h| h.action == UiAction::SailBiome(BiomeId::BambooMistGorge)));
        assert!(hits.iter().any(|h| h.action == UiAction::CloseWorldSpotCard));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 4. Closing the Spot Detail Drawer returns smoothly to Full-Width Overview & works in Indonesian locale
        apply_ui_action(&mut state, UiAction::CloseWorldSpotCard);
        assert!(!state.world_map_card_open);
        for _ in 0..30 {
            state.tick(0.05);
        }
        assert!(state.world_map_pan_x.abs() < 0.5);

        state.locale = Locale::Id;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }
    }

    #[test]
    fn test_feature18_streak_mixer_frog_behaviors_and_cozy_lighting() {
        use crate::audio::synth::CozySynth;
        use crate::core::dock::{DockEdge, FrogFind, TaskbarFrogPhase};
        use crate::core::state::{ActiveTab, FocusSubView, UiMode};
        use crate::renderer::ui::{apply_ui_action, UiAction};

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);

        // 1. Focus Streak & Weekly Pixel Chart (stress-free streak preserves yesterday before today starts!)
        let today = chrono::NaiveDate::parse_from_str(&state.today_date, "%Y-%m-%d").unwrap();
        let d1 = (today - chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
        let d2 = (today - chrono::Duration::days(2)).format("%Y-%m-%d").to_string();
        state.record_focus_minute_for_day(&d2, 25);
        state.record_focus_minute_for_day(&d1, 50);
        assert_eq!(
            state.current_focus_streak(),
            2,
            "Cozy streak must preserve 2-day streak from yesterday before today's first focus"
        );
        let today_k = state.today_date.clone();
        state.record_focus_minute_for_day(&today_k, 30);
        assert_eq!(state.current_focus_streak(), 3);
        assert!(state.save.stats.best_focus_streak >= 3);

        let bars = state.weekly_focus_bars();
        assert_eq!(bars.len(), 7);
        assert_eq!(bars[6].1, 30);
        assert!(bars[6].2, "Last bar must be flagged as today");
        assert_eq!(bars[5].1, 50);

        let mut fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::FocusTasks;
        state.focus_sub_view = FocusSubView::Stats;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::SetFocusSubView(FocusSubView::Stats)));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 2. Custom Cozy Soundscape Mixer (RAIN / FIRE / WIND) + Campfire DSP synthesis
        state.active_tab = ActiveTab::Audio;
        state.save.settings.weather_mode = "sunny".to_string();
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::ToggleMixerRain));
        assert!(hits.iter().any(|h| h.action == UiAction::ToggleMixerCampfire));
        assert!(hits.iter().any(|h| h.action == UiAction::ToggleMixerBreeze));

        apply_ui_action(&mut state, UiAction::ToggleMixerCampfire);
        apply_ui_action(&mut state, UiAction::ToggleMixerRain);
        let snap = state.audio_snapshot();
        assert!(snap.mixer_campfire && snap.mixer_rain && !snap.mixer_breeze);

        let mut synth = CozySynth::new(snap);
        let mut pcm = vec![0i16; 4096 * 2];
        for _ in 0..4 {
            synth.render_i16(&mut pcm);
        }
        let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 200, "Campfire + Rain mixer must synthesize audible stereo audio");

        // 3. Si Kodock Living Taskbar Micro-Behaviors: Celebration hops, Night sleep 'z Z', and Treasure pickup
        state.dock.taskbar_frog.trigger_celebration(320);
        assert_eq!(state.dock.taskbar_frog.phase, TaskbarFrogPhase::Jumping);
        assert!(state.dock.taskbar_frog.celebration_hops > 0);

        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = DockEdge::Bottom;
        state.save.settings.notch_auto_hide = true;
        state.save.settings.time_mode = "night".to_string();
        state.dock.force_collapse();
        state.dock.promenade_logical_w = 320;
        state.dock.taskbar_frog.phase = TaskbarFrogPhase::Sleeping;
        state.dock.taskbar_frog.active_find = Some(FrogFind {
            x: 112,
            sprite_id: "loot_bottle",
            material_id: Some("mat_river_pearl"),
            bonus_coins: 5,
            timer: 30.0,
        });
        let mut pfb = Framebuffer::new(320, 44);
        ui::render_app(&mut pfb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::CollectFrogFind));
        for chunk in pfb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }
        let coins_before = state.save.coins;
        let pearls_before = state.material_count("mat_river_pearl");
        apply_ui_action(&mut state, UiAction::CollectFrogFind);
        assert_eq!(state.save.coins, coins_before + 5);
        assert_eq!(state.material_count("mat_river_pearl"), pearls_before + 1);
        assert!(state.dock.taskbar_frog.active_find.is_none());

        // 4. CPU "Shader-Style" Cozy Lighting Polish (Night + CozyRain + Boat Lv.3 -> strict hard binary alpha!)
        state.save.settings.dock_edge = DockEdge::Floating;
        state.save.settings.notch_auto_hide = false;
        state.save.settings.weather_mode = "rain".to_string();
        state.save.boat_level = 3;
        let mut dfb = Framebuffer::new(180, 90);
        ui::render_app(&mut dfb, &bank, &state, &mut hits);
        assert!(!dfb.hit_test_scaled(6, 6, 2), "Open night sky must stay click-through");
        for chunk in dfb.pixels.chunks_exact(4) {
            assert!(
                chunk[3] == 0 || chunk[3] == 255,
                "Cozy radial lantern lighting & rain ripples must preserve strict hard binary alpha"
            );
        }
    }

    #[test]
    fn test_feature19_maple_vale_tall_diorama_wildlife_parity_and_hard_alpha() {
        use crate::audio::CozySynth;
        use crate::core::biome::BiomeId;
        use crate::core::dock::DockEdge;
        use crate::core::fishing::FishingMachine;
        use crate::core::state::{ActiveTab, TimeOfDay, UiMode, WeatherKind, WorldSubView};
        use crate::renderer::ui::{self, apply_ui_action, UiAction};
        use crate::renderer::Framebuffer;

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);

        // 1. Native species count & strict 1.0x Anti-P2W economy parity against Cozy Riverbank
        let river_fish = cfg.fish_for_biome("cozy_riverbank");
        let maple_fish = cfg.fish_for_biome("maple_vale");
        assert_eq!(maple_fish.len(), 8, "Maple Vale must have 8 distinct native autumn species");
        for it in &maple_fish {
            assert_eq!(it.biome_id, "maple_vale");
            assert!(bank.sprites.contains_key(&it.sprite_id));
        }
        let avg_val = |biome_id: &str| -> f64 {
            let w = FishingMachine::effective_weights_biome(
                &cfg,
                biome_id,
                TimeOfDay::Day,
                WeatherKind::Sunny,
                0.0,
                false,
            );
            let sum_w: f64 = w.iter().filter(|(it, _)| it.is_fish).map(|(_, wt)| *wt).sum();
            let exp_c: f64 = w
                .iter()
                .filter(|(it, _)| it.is_fish)
                .map(|(it, wt)| (it.base_price as f64) * (*wt / sum_w))
                .sum();
            exp_c
        };
        let r_avg = avg_val("cozy_riverbank");
        let m_avg = avg_val("maple_vale");
        assert!(
            (r_avg - m_avg).abs() / r_avg < 0.04,
            "Maple Vale must maintain strict 1.0x anti-P2W parity (river={r_avg:.2}, maple={m_avg:.2}, count={})",
            river_fish.len()
        );

        // 2. Dynamic per-biome Peek height (180x135 for Maple Vale vs 180x90 for Riverbank)
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);
        state.unlock_all_biomes = true;
        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = DockEdge::Floating;
        state.save.settings.notch_auto_hide = false;
        assert_eq!(state.active_logical_size(), (180, 90));
        assert!(state.sail_to_biome(BiomeId::MapleVale));
        assert_eq!(state.active_biome(), BiomeId::MapleVale);
        assert_eq!(state.active_logical_size(), (180, 135));

        // 3. Tall 180x135 Day / Evening / Night / Rain renders + organic open-left sky click-through + hard binary alpha
        let mut mv_fb = Framebuffer::new(180, 135);
        let mut hits = Vec::new();
        for (tod, weather) in [
            ("day", "sunny"),
            ("evening", "sunny"),
            ("night", "rain"),
            ("morning", "misty"),
        ] {
            state.save.settings.time_mode = tod.to_string();
            state.save.settings.weather_mode = weather.to_string();
            state.anim_time = 4.2;
            state.save.boat_level = 3;
            ui::render_app(&mut mv_fb, &bank, &state, &mut hits);
            assert_eq!((mv_fb.width, mv_fb.height), (180, 135));
            assert!(
                !mv_fb.hit_test_scaled(6, 6, 2),
                "Open upper-left sky must remain click-through in Maple Vale ({tod}/{weather})"
            );
            assert!(
                !mv_fb.hit_test_scaled(4, 120, 2),
                "Non-boxy far-left outer edge must remain transparent in Maple Vale ({tod}/{weather})"
            );
            for chunk in mv_fb.pixels.chunks_exact(4) {
                assert!(
                    chunk[3] == 0 || chunk[3] == 255,
                    "Maple Vale ({tod}/{weather}) must preserve strict hard binary alpha"
                );
            }
        }

        // 4. Expanded 360x240 (World Map 4th pin MAPLE + cropped 180x90 Maple Vale diorama) + Smart Notch edges
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::World;
        state.world_sub_view = WorldSubView::Spots;
        state.world_map_card_open = false;
        state.snap_world_map_pan();
        let mut exp_fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
        assert!(
            hits.iter().any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::MapleVale)),
            "World Map must expose clickable MAPLE pin on Eastern Isle"
        );
        apply_ui_action(&mut state, UiAction::SelectWorldBiome(BiomeId::MapleVale));
        state.snap_world_map_pan();
        assert!(state.world_map_pan_x < -100.0);
        ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
        for chunk in exp_fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // All 4 Smart Notch edges in Maple Vale preserve strict hard binary alpha
        state.ui_mode = UiMode::Minimized;
        state.save.settings.notch_auto_hide = true;
        state.dock.force_collapse();
        for edge in [DockEdge::Top, DockEdge::Bottom, DockEdge::Left, DockEdge::Right] {
            state.save.settings.dock_edge = edge;
            let mut nfb = Framebuffer::new(180, 90);
            ui::render_app(&mut nfb, &bank, &state, &mut hits);
            for chunk in nfb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }

        // 5. Maple Vale procedural audio renders smooth non-silent stereo PCM
        let snap = state.audio_snapshot();
        assert_eq!(snap.biome, BiomeId::MapleVale);
        let mut synth = CozySynth::new(snap);
        let mut pcm = vec![0i16; 4096 * 2];
        for _ in 0..4 {
            synth.render_i16(&mut pcm);
        }
        let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 150, "Maple Vale procedural soundscape must produce audible stereo audio");
    }

    #[test]
    fn test_feature20_multi_monitor_edge_snapping_and_unplug_fallback() {
        use crate::core::dock::{
            compute_dock_ratio, compute_window_pos_for_edge, detect_drop_edge_multi,
            resolve_monitor_by_origin, select_monitor_for_point, DockEdge, WorkArea,
            TOP_RIGHT_SAFE_MARGIN_PX,
        };

        // Virtual desktop: Left vertical/1080p monitor (negative X), Primary 1080p, Right 2560p ultrawide
        let left_mon = WorkArea {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1040,
        };
        let primary = WorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let right_ultra = WorkArea {
            left: 1920,
            top: 0,
            right: 4480,
            bottom: 1400,
        };
        let monitors = [left_mon, primary, right_ultra];

        // 1. Snapping on negative-X left monitor (Top-Right must respect left_mon's own right edge!)
        let (work, edge) =
            detect_drop_edge_multi(-420, 12, 360, 180, -240, 30, &monitors, primary);
        assert_eq!(work, left_mon);
        assert_eq!(edge, DockEdge::Top);
        let ratio = compute_dock_ratio(edge, -420, 12, 360, 180, work);
        let (sx, sy) = compute_window_pos_for_edge(edge, ratio, 360, 180, work);
        assert_eq!(sy, left_mon.top);
        assert!(
            sx + 360 <= left_mon.right - TOP_RIGHT_SAFE_MARGIN_PX,
            "Top-Right safety margin must apply on secondary negative-X monitor"
        );

        // 2. Dragging across shared seam into right ultrawide monitor snaps to right_ultra Left edge
        let (work2, edge2) =
            detect_drop_edge_multi(1860, 420, 360, 180, 1940, 480, &monitors, primary);
        assert_eq!(work2, right_ultra);
        assert_eq!(edge2, DockEdge::Left);
        let (lx, _) = compute_window_pos_for_edge(edge2, 0.5, 360, 180, work2);
        assert_eq!(lx, 1920);

        // 3. Floating inside right ultrawide stays clamped to right_ultra, NOT primary
        let (work3, edge3) =
            detect_drop_edge_multi(2600, 400, 360, 180, 2780, 490, &monitors, primary);
        assert_eq!(work3, right_ultra);
        assert_eq!(edge3, DockEdge::Floating);
        let (cx, cy) = work3.clamp_window_pos(2600, 400, 360, 180);
        assert_eq!((cx, cy), (2600, 400));

        // 4. Cursor slightly below work area (over taskbar on right_ultra) picks nearest monitor
        assert_eq!(select_monitor_for_point(3000, 1430, &monitors), Some(right_ultra));

        // 5. Persisting dock_monitor_origin restores cleanly & falls back to primary if unplugged
        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);
        state.set_dock_edge_on_monitor(DockEdge::Bottom, 0.8, Some(right_ultra.origin()));
        assert_eq!(state.save.settings.dock_monitor_origin, Some([1920, 0]));
        assert_eq!(
            resolve_monitor_by_origin(state.save.settings.dock_monitor_origin, &monitors, primary),
            right_ultra
        );
        // Simulate unplugging right ultrawide -> graceful fallback to primary!
        let remaining = [left_mon, primary];
        assert_eq!(
            resolve_monitor_by_origin(state.save.settings.dock_monitor_origin, &remaining, primary),
            primary
        );
        // Bottom Promenade width adapts to ultrawide monitor width
        state.dock.set_promenade_width_from_work(right_ultra.width(), 2);
        assert_eq!(state.dock.promenade_logical_w, 1280);
    }

    #[test]
    fn test_feature21_almanac_ux_scroll_shortcuts_and_recurring_scope() {
        use crate::renderer::almanac_ui::{
            self, AlmanacAction, AlmanacModal, AlmanacState, AlmanacView, EditorField, ALMANAC_H,
            ALMANAC_W,
        };
        use crate::sync::db::CalendarRow;

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);
        state.sync_ui.account = Some(crate::sync::GoogleAccountView {
            sub: "u_alm".to_string(),
            email: "a@b.com".to_string(),
            display_name: "Angler".to_string(),
            avatar_rgba_24x24: None,
            granted_scopes: GrantedScopes::default(),
            last_sync_at: None,
        });
        for i in 0..6 {
            state.sync_ui.calendars.push(CalendarRow {
                calendar_id: format!("cal_{i}"),
                account_sub: "u_alm".to_string(),
                summary: format!("Cal {i}"),
                background_color: Some("#73A675".to_string()),
                is_primary: i == 0,
                is_visible: true,
                access_role: "owner".to_string(),
            });
        }
        let today = chrono::Local::now().date_naive();
        for i in 0..6 {
            let st = format!("{}T{:02}:00:00+07:00", today.format("%Y-%m-%d"), 8 + i);
            let en = format!("{}T{:02}:30:00+07:00", today.format("%Y-%m-%d"), 8 + i);
            state.sync_ui.events.push(CalendarEventRow {
                local_id: format!("ev_{i}"),
                google_event_id: Some(format!("gev_{i}")),
                recurring_event_id: if i == 0 {
                    Some("rec_series_1".to_string())
                } else {
                    None
                },
                account_sub: "u_alm".to_string(),
                calendar_id: "cal_0".to_string(),
                summary: format!("Standup {i}"),
                description: None,
                location: None,
                start_iso: st,
                end_iso: en,
                is_all_day: false,
                status: "confirmed".to_string(),
                hangout_link: None,
                etag: None,
                updated_at: None,
                is_dirty: false,
            });
        }

        let mut alm = AlmanacState::new(2);
        let init_month = alm.display_month;

        // 1. Zone-aware wheel scroll: Calendars, Day Inspector, Month Grid & Week Grid
        assert!(almanac_ui::handle_almanac_wheel(&mut state, &mut alm, 40, 100, 1));
        assert_eq!(alm.cal_scroll, 1);
        assert!(almanac_ui::handle_almanac_wheel(&mut state, &mut alm, 40, 200, 1));
        assert_eq!(alm.day_ev_scroll, 1);
        assert!(almanac_ui::handle_almanac_wheel(&mut state, &mut alm, 220, 120, 1));
        assert_ne!(alm.display_month, init_month);

        // 2. Single-key shortcuts (T -> Today, W -> Week, Wheel -> Week Hours, H -> Heatmap, M -> Month, N -> New)
        assert!(almanac_ui::handle_almanac_shortcut(&mut state, &mut alm, 't').is_some());
        assert_eq!(alm.selected_date, today);
        assert!(almanac_ui::handle_almanac_shortcut(&mut state, &mut alm, 'w').is_some());
        assert_eq!(alm.view, AlmanacView::Week);
        let h0 = alm.week_start_hour;
        assert!(almanac_ui::handle_almanac_wheel(&mut state, &mut alm, 220, 120, 1));
        assert_eq!(alm.week_start_hour, h0 + 1);
        assert!(almanac_ui::handle_almanac_shortcut(&mut state, &mut alm, 'h').is_some());
        assert!(alm.heatmap_mode);
        assert_eq!(alm.view, AlmanacView::Month);

        // 3. Shift+Tab reverse editor cycling
        assert!(almanac_ui::handle_almanac_shortcut(&mut state, &mut alm, 'n').is_some());
        assert!(matches!(alm.modal, Some(AlmanacModal::Editor(_))));
        assert!(almanac_ui::handle_almanac_shift_tab(&mut alm));
        if let Some(AlmanacModal::Editor(d)) = &alm.modal {
            assert_eq!(d.focused_field, EditorField::Description);
        } else {
            panic!("Expected editor modal");
        }
        almanac_ui::apply_almanac_action(&mut state, &mut alm, AlmanacAction::ModalCancel);

        // 4. Recurring single-instance vs series UX & clear scope notice + strict hard binary alpha
        almanac_ui::apply_almanac_action(&mut state, &mut alm, AlmanacAction::EditEvent("ev_0".to_string()));
        almanac_ui::apply_almanac_action(&mut state, &mut alm, AlmanacAction::ModalSave);
        assert!(matches!(alm.modal, Some(AlmanacModal::RecurringConfirm { is_delete: false, .. })));

        let mut fb = Framebuffer::new(ALMANAC_W, ALMANAC_H);
        let mut hits = Vec::new();
        almanac_ui::render_almanac(&mut fb, &bank, &state, &alm, &mut hits);
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        let out = almanac_ui::apply_almanac_action(
            &mut state,
            &mut alm,
            AlmanacAction::RecurringConfirm {
                apply_to_series: false,
            },
        );
        assert!(!out.commands.is_empty());
        assert!(alm
            .notice
            .as_deref()
            .unwrap_or("")
            .contains("occurrence only"));
    }

    #[test]
    fn test_feature22_focus_history_week_paging_and_almanac_heatmap() {
        use crate::core::state::{ActiveTab, FocusSubView, UiMode};
        use crate::renderer::almanac_ui::{self, AlmanacAction, AlmanacState, ALMANAC_H, ALMANAC_W};
        use crate::renderer::ui::{apply_ui_action, UiAction};

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);

        let today = chrono::NaiveDate::parse_from_str(&state.today_date, "%Y-%m-%d").unwrap();
        let last_wk_day = (today - chrono::Duration::days(8))
            .format("%Y-%m-%d")
            .to_string();
        state.record_focus_minute_for_day(&state.today_date.clone(), 45);
        state.record_focus_minute_for_day(&last_wk_day, 130);

        // 1. Weekly Focus Chart Paging in FOCUS -> STATS
        assert_eq!(state.stats_week_offset, 0);
        assert_eq!(state.weekly_focus_bars()[6].1, 45);
        assert_eq!(state.weekly_focus_range_label(), "LAST 7D");

        apply_ui_action(&mut state, UiAction::CycleStatsWeek(-1));
        assert_eq!(state.stats_week_offset, 1);
        let prev_bars = state.weekly_focus_bars();
        assert!(
            prev_bars.iter().any(|(_, m, _)| *m == 130),
            "Paging back 1 week must show the 130m day recorded 8 days ago"
        );
        assert!(
            prev_bars.iter().all(|(_, _, is_t)| !*is_t),
            "Past week bars must not be marked as today"
        );
        assert_ne!(state.weekly_focus_range_label(), "LAST 7D");

        // Clamped safely at 0 when stepping forward past current week
        apply_ui_action(&mut state, UiAction::CycleStatsWeek(5));
        assert_eq!(state.stats_week_offset, 0);

        let mut fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::FocusTasks;
        state.focus_sub_view = FocusSubView::Stats;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::CycleStatsWeek(-1)));
        assert!(hits.iter().any(|h| h.action == UiAction::CycleStatsWeek(1)));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 2. Monthly Focus Summary & Almanac Heatmap Toggle
        use chrono::Datelike;
        let (m_mins, m_days, _) = state.monthly_focus_summary(today.year(), today.month());
        assert!(m_mins >= 45 && m_days >= 1);

        let mut alm = AlmanacState::new(2);
        almanac_ui::apply_almanac_action(&mut state, &mut alm, AlmanacAction::ToggleHeatmap);
        assert!(alm.heatmap_mode);
        let mut afb = Framebuffer::new(ALMANAC_W, ALMANAC_H);
        let mut ahits = Vec::new();
        almanac_ui::render_almanac(&mut afb, &bank, &state, &alm, &mut ahits);
        assert!(ahits.iter().any(|h| h.action == AlmanacAction::ToggleHeatmap));
        for chunk in afb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }
    }

    #[test]
    fn test_feature23_maple_vale_wildlife_pet_micro_interactions() {
        use crate::core::biome::BiomeId;
        use crate::core::dock::DockEdge;
        use crate::core::state::UiMode;
        use crate::renderer::ui::{apply_ui_action, UiAction};

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.unlock_all_biomes = true;

        assert!(state.sail_to_biome(BiomeId::MapleVale));
        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = DockEdge::Floating;
        state.save.settings.notch_auto_hide = false;
        state.anim_time = 4.2;

        // 1. Both Stag Deer & Red Fox expose clickable HitRects in Maple Vale Peek (180x135)
        let mut mv_fb = Framebuffer::new(180, 135);
        let mut hits = Vec::new();
        ui::render_app(&mut mv_fb, &bank, &state, &mut hits);
        assert!(
            hits.iter().any(|h| h.action == UiAction::PetMapleDeer),
            "Stag Deer must be clickable in Maple Vale"
        );
        assert!(
            hits.iter().any(|h| h.action == UiAction::PetMapleFox),
            "Red Fox must be clickable in Maple Vale"
        );

        // 2. Petting Stag Deer grants +3C off cooldown & activates heart/sparkle animation
        let coins0 = state.save.coins;
        apply_ui_action(&mut state, UiAction::PetMapleDeer);
        assert_eq!(state.save.coins, coins0 + 3);
        assert!(state.maple_deer_react_timer > 2.0);
        assert!(state.maple_deer_cooldown > 0.0);
        // Petting again during cooldown still plays heart animation without coin farming!
        apply_ui_action(&mut state, UiAction::PetMapleDeer);
        assert_eq!(state.save.coins, coins0 + 3);
        assert!(state.maple_deer_react_timer > 2.0);

        // 3. Petting Red Fox grants +3C off cooldown & activates heart/sparkle hop
        let coins1 = state.save.coins;
        apply_ui_action(&mut state, UiAction::PetMapleFox);
        assert_eq!(state.save.coins, coins1 + 3);
        assert!(state.maple_fox_react_timer > 2.0);

        // 4. Render with active heart/sparkle bursts in both Peek (180x135) and Expanded (360x240) -> strict binary alpha!
        ui::render_app(&mut mv_fb, &bank, &state, &mut hits);
        for chunk in mv_fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        state.ui_mode = UiMode::Expanded;
        let mut exp_fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::PetMapleDeer));
        assert!(hits.iter().any(|h| h.action == UiAction::PetMapleFox));
        for chunk in exp_fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 5. Timers decay cleanly on tick
        state.tick(0.5);
        assert!(state.maple_deer_react_timer < 2.0);
        assert!(state.maple_fox_react_timer < 2.0);
    }

    // =========================================================================
    // Feature 21 Tests — "The Old Angler's Journal" (Story, Letters, Bundles & Clues)
    // =========================================================================

    #[test]
    fn test_feature21_journal_chapter_progression_and_guided_biome_unlocks() {
        use crate::core::biome::BiomeId;
        use crate::core::journal;
        use crate::core::state::CollectionEntry;

        let root = resolve_resource_root();
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);

        // 1. Fresh player starts on Cozy Riverbank; Chapters 2..4 biomes are guided & locked
        assert!(state.is_biome_unlocked(BiomeId::CozyRiverbank));
        assert!(!state.is_biome_unlocked(BiomeId::BambooMistGorge));
        assert!(!state.is_biome_unlocked(BiomeId::CoralCove));
        assert!(!state.is_biome_unlocked(BiomeId::MapleVale));
        assert!(!state.sail_to_biome(BiomeId::BambooMistGorge));
        assert!(
            state.journal_has_notification() && state.world_has_notification(),
            "Unread intro Grandpa Letter must illuminate the WORLD/JOURNAL notification dot"
        );

        // --unlock-all flag grants QA access without mutating SaveData.unlocked_biomes
        state.unlock_all_biomes = true;
        assert!(state.is_biome_unlocked(BiomeId::MapleVale));
        state.unlock_all_biomes = false;
        assert!(!state.is_biome_unlocked(BiomeId::MapleVale));

        // 2. Complete Ch.1 objectives -> claim unlocks Bamboo Mist Gorge + rewards + Letter #2
        assert!(!state.claim_story_chapter("ch1_riverbank"));
        state.save.stats.completed_sessions = 2;
        state.save.rod_level = 2;
        state.save.stats.frog_blessings = 1;
        for fid in ["fish_carp", "fish_bluegill", "fish_trout", "fish_loach", "fish_catfish"] {
            state.save.collection.insert(
                fid.to_string(),
                CollectionEntry {
                    caught_count: 1,
                    max_weight_g: 500,
                    best_grade: 1,
                },
            );
        }
        assert!(journal::is_chapter_ready_to_claim(
            &state,
            journal::find_chapter("ch1_riverbank").unwrap()
        ));
        let coins0 = state.save.coins;
        assert!(state.claim_story_chapter("ch1_riverbank"));
        assert!(!state.claim_story_chapter("ch1_riverbank"), "Anti double-claim");
        assert_eq!(state.save.coins, coins0 + 50);
        assert!(state.bait_count("bait_moss") >= 3);
        assert!(state.is_biome_unlocked(BiomeId::BambooMistGorge));
        assert_eq!(
            state.journal_letter_modal.as_deref(),
            Some("letter_ch2_bamboo"),
            "Claiming Ch.1 opens Grandpa's Letter #2"
        );

        // 3. Complete Ch.2 -> unlocks Coral Cove
        for fid in [
            "fish_bamboo_minnow",
            "fish_jade_goby",
            "fish_emerald_perch",
            "fish_mist_loach",
            "fish_gorge_crab",
        ] {
            state.save.collection.insert(
                fid.to_string(),
                CollectionEntry {
                    caught_count: 1,
                    max_weight_g: 500,
                    best_grade: 1,
                },
            );
        }
        state.save.journal.orders_claimed_total = 3;
        state.save.journal.items_crafted_total = 2;
        state.save.boat_level = 2;
        assert!(state.claim_story_chapter("ch2_bamboo"));
        assert!(state.is_biome_unlocked(BiomeId::CoralCove));
        assert!(state.material_count("mat_river_pearl") >= 2);

        // 4. Complete Ch.3 -> unlocks Maple Vale
        for fid in [
            "fish_clownfish",
            "fish_blue_tang",
            "fish_butterflyfish",
            "fish_reef_crab",
            "fish_reef_squid",
            "fish_seahorse",
        ] {
            state.save.collection.insert(
                fid.to_string(),
                CollectionEntry {
                    caught_count: 1,
                    max_weight_g: 500,
                    best_grade: 2,
                },
            );
        }
        state.save.journal.trophy_catches_total = 5;
        state.save.unlocked_gear.push("charm_frog_bell".to_string());
        state.save.boat_level = 3;
        assert!(state.claim_story_chapter("ch3_coral"));
        assert!(state.is_biome_unlocked(BiomeId::MapleVale));

        // 5. Complete Ch.4 -> Base Finale ("Keeper of Codock Island") + Keeper Crown + Finale Letter!
        for fid in [
            "fish_maple_minnow",
            "fish_amber_bitterling",
            "fish_copper_loach",
            "fish_crimson_perch",
            "fish_autumn_crayfish",
            "fish_golden_medaka",
            "fish_ember_koi",
        ] {
            state.save.collection.insert(
                fid.to_string(),
                CollectionEntry {
                    caught_count: 1,
                    max_weight_g: 1500,
                    best_grade: 3,
                },
            );
        }
        state.save.journal.petted_maple_deer = true;
        state.save.journal.petted_maple_fox = true;
        state.save.stats.total_focus_minutes = 600;
        state.save.journal.claimed_bundles.push("bnd_river".to_string());
        state.save.journal.claimed_bundles.push("bnd_bamboo".to_string());
        assert!(state.claim_story_chapter("ch4_maple"));
        assert!(journal::is_base_story_complete(&state.save));
        assert!(state.is_gear_unlocked("hat_keeper_crown"));
        assert_eq!(state.save.equipped_hat, "hat_keeper_crown");
        assert_eq!(state.journal_letter_modal.as_deref(), Some("letter_finale"));
    }

    #[test]
    fn test_feature21_retroactive_migration_and_monotonic_cloud_merge() {
        use crate::core::biome::BiomeId;
        use crate::core::journal;

        let root = resolve_resource_root();
        let cfg = GameConfig::load(&root);

        // Simulate a pre-Feature-21 legacy JSON save (stripping `journal` field completely!)
        let mut seed = SaveData::default();
        seed.coins = 420;
        seed.rod_level = 2;
        seed.boat_level = 2;
        seed.active_biome = "coral_cove".to_string();
        seed.unlocked_biomes = vec!["cozy_riverbank".to_string()];
        seed.unlocked_gear = vec!["charm_frog_bell".to_string(), "bobber_duck".to_string()];
        seed.collection.insert(
            "fish_carp".to_string(),
            core::state::CollectionEntry {
                caught_count: 3,
                max_weight_g: 740,
                best_grade: 3,
            },
        );
        seed.collection.insert(
            "fish_arowana".to_string(),
            core::state::CollectionEntry {
                caught_count: 2,
                max_weight_g: 2100,
                best_grade: 2,
            },
        );
        seed.collection.insert(
            "fish_crimson_perch".to_string(),
            core::state::CollectionEntry {
                caught_count: 1,
                max_weight_g: 900,
                best_grade: 2,
            },
        );
        seed.daily_orders = vec![core::state::DailyOrder {
            id: "ord1".to_string(),
            kind: core::state::DailyOrderKind::CatchTrophyOrRare,
            target: 1,
            progress: 1,
            reward_coins: 25,
            reward_bait_id: "bait_moss".to_string(),
            reward_bait_qty: 2,
            claimed: true,
        }];
        let mut val = serde_json::to_value(&seed).unwrap();
        val.as_object_mut().unwrap().remove("journal");
        let legacy_save: SaveData = serde_json::from_value(val)
            .expect("Legacy JSON without journal field must deserialize cleanly");
        assert!(!legacy_save.journal.migrated_v1);

        let state = GameState::new(cfg, legacy_save, false, Locale::En);
        assert!(state.save.journal.migrated_v1);
        // Active biome & biome with discovered fish MUST remain unlocked (zero player lock-out!)
        assert!(state.is_biome_unlocked(BiomeId::CoralCove));
        assert!(state.is_biome_unlocked(BiomeId::MapleVale));
        // Lifetime counters backfilled cleanly
        assert!(state.save.journal.trophy_catches_total >= 3);
        assert!(state.save.journal.rare_or_mythic_catches_total >= 2);
        assert!(state.save.journal.items_crafted_total >= 2);
        assert!(state.save.journal.orders_claimed_total >= 1);
        // Intro letter remains unread so returning veteran can still read Grandpa's story!
        assert!(journal::is_letter_unread(
            &state.save,
            journal::find_letter("letter_ch1_intro").unwrap()
        ));

        // Monotonic Cloud Save Merge: newer cloud save NEVER drops locally donated bundle slots or read letters!
        let mut local = SaveData::default();
        local.updated_at = 1000;
        local.journal.read_letters.push("letter_ch1_intro".to_string());
        local.journal.donated_bundle_slots.push("bnd_river:0".to_string());
        local.journal.orders_claimed_total = 4;

        let mut cloud = SaveData::default();
        cloud.updated_at = 2000;
        cloud.coins = 300;
        cloud.journal.claimed_chapters.push("ch1_riverbank".to_string());
        cloud.journal.orders_claimed_total = 2;

        let dir = std::env::temp_dir().join("codock_f21_monotonic_merge_test");
        let _ = std::fs::remove_dir_all(&dir);
        let save_path = dir.join("save_data.json");
        storage::write_save_atomic(&save_path, &local).unwrap();
        apply_cloud_save_with_backup(&save_path, &cloud).unwrap();
        let merged = storage::load_save(&save_path);
        assert_eq!(merged.coins, 300);
        assert!(merged.journal.claimed_chapters.contains(&"ch1_riverbank".to_string()));
        assert!(merged.journal.read_letters.contains(&"letter_ch1_intro".to_string()));
        assert!(merged.journal.donated_bundle_slots.contains(&"bnd_river:0".to_string()));
        assert_eq!(merged.journal.orders_claimed_total, 4);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_feature21_cozy_bundles_manual_donation_lock_safety_and_rewards() {
        use crate::core::journal;
        use crate::core::state::BasketItem;

        let root = resolve_resource_root();
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);

        // 1. Subtle bag hint only flags species for unlocked incomplete bundles
        assert!(state.is_item_needed_by_bundle("fish_carp"));
        assert!(state.is_item_needed_by_bundle("fish_trout"));
        assert!(
            !state.is_item_needed_by_bundle("fish_clownfish"),
            "Locked Coral Cove bundle must not nag fresh players in Riverbank"
        );

        // 2. Strict Trophy Lock safety: locked fish is NEVER consumed by donation!
        state.save.basket.push(BasketItem {
            item_id: "fish_trout".to_string(),
            weight_g: 1200,
            grade: 3,
            locked: true,
        });
        assert!(!state.donate_bundle_slot("bnd_river", 1));
        assert_eq!(state.save.basket.len(), 1);
        assert!(!state.is_bundle_slot_donated("bnd_river", 1));

        // 3. Lowest-grade unlocked fish is donated first; higher-grade Trophy stays untouched!
        state.save.basket.push(BasketItem {
            item_id: "fish_trout".to_string(),
            weight_g: 1050,
            grade: 3,
            locked: false,
        });
        state.save.basket.push(BasketItem {
            item_id: "fish_trout".to_string(),
            weight_g: 420,
            grade: 1,
            locked: false,
        });
        assert!(state.donate_bundle_slot("bnd_river", 1));
        assert!(state.is_bundle_slot_donated("bnd_river", 1));
        assert!(!state.is_item_needed_by_bundle("fish_trout"));
        assert_eq!(state.save.basket.len(), 2);
        assert!(
            state.save.basket.iter().all(|b| b.grade == 3),
            "Donation must consume the lowest-grade 1* fish and keep both 3* trophies intact"
        );

        // 4. Complete remaining 3 Riverbank slots -> auto-awards River Lily Float + 60C + 2 Firefly!
        state.save.basket.push(BasketItem {
            item_id: "fish_carp".to_string(),
            weight_g: 400,
            grade: 1,
            locked: false,
        });
        state.save.basket.push(BasketItem {
            item_id: "fish_eel".to_string(),
            weight_g: 600,
            grade: 1,
            locked: false,
        });
        state.add_material("mat_river_moss", 3);
        let coins0 = state.save.coins;
        assert!(state.donate_bundle_slot("bnd_river", 0));
        assert!(state.donate_bundle_slot("bnd_river", 2));
        assert!(state.donate_bundle_slot("bnd_river", 3));
        assert!(state.is_bundle_claimed("bnd_river"));
        assert_eq!(state.material_count("mat_river_moss"), 0);
        assert_eq!(state.save.coins, coins0 + 60);
        assert!(state.is_gear_unlocked("bobber_lily"));
        assert_eq!(state.save.equipped_bobber, "bobber_lily");

        // 5. Complete all 4 Bundles -> Grand Perfection Reward (`outer_heritage` Grandpa's Coat)!
        state.unlock_all_biomes = true;
        for b in &journal::COZY_BUNDLES[1..] {
            for (slot_i, sl) in b.slots.iter().enumerate() {
                match sl.kind {
                    journal::BundleItemKind::Fish { item_id } => {
                        state.save.basket.push(BasketItem {
                            item_id: item_id.to_string(),
                            weight_g: 500,
                            grade: 1,
                            locked: false,
                        });
                    }
                    journal::BundleItemKind::Material { mat_id, qty } => {
                        state.add_material(mat_id, qty);
                    }
                }
                assert!(state.donate_bundle_slot(b.id, slot_i));
            }
            assert!(state.is_bundle_claimed(b.id));
            assert!(state.is_gear_unlocked(b.reward_gear_id));
        }
        assert!(state.save.journal.grand_bundle_claimed);
        assert!(state.is_gear_unlocked(journal::GRAND_BUNDLE_REWARD_GEAR));
        assert_eq!(state.save.equipped_outer, journal::GRAND_BUNDLE_REWARD_GEAR);
    }

    #[test]
    fn test_feature21_fishpedia_habitat_clues_base_isolation_and_hard_alpha() {
        use crate::core::biome::BiomeId;
        use crate::core::journal;
        use crate::core::state::{ActiveTab, BagSubView, BasketItem, UiMode, WorldSubView};
        use crate::renderer::ui::{apply_ui_action, UiAction};

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);

        // 1. Habitat clues accurately reflect time_bonus + fishing.rs rain/mist rules (EN + ID)
        let eel = cfg.find_item("fish_eel").unwrap();
        let (eel_en1, _) = journal::habitat_clue(eel, Locale::En);
        let (eel_id1, _) = journal::habitat_clue(eel, Locale::Id);
        assert!(eel_en1.contains("Night") && eel_en1.contains("Rain"));
        assert!(eel_id1.contains("Malam") && eel_id1.contains("Hujan"));

        let ember = cfg.find_item("fish_ember_koi").unwrap();
        let (emb_en1, emb_en2) = journal::habitat_clue(ember, Locale::En);
        assert_eq!(emb_en1, "Misty");
        assert!(emb_en2.contains("Star"));

        let arowana = cfg.find_item("fish_arowana").unwrap();
        let (aro_en1, _) = journal::habitat_clue(arowana, Locale::En);
        assert!(aro_en1.contains("Evening") && aro_en1.contains("Mist"));

        let carp = cfg.find_item("fish_carp").unwrap();
        let (carp_en1, carp_en2) = journal::habitat_clue(carp, Locale::En);
        assert_eq!(carp_en1, "Any time");
        assert_eq!(carp_en2, "Any bait");

        // 2. Base completion count isolates base-game 44 species cleanly
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);
        assert_eq!(state.base_discovered_fish_count(), (0, 44));
        state.save.basket.push(BasketItem {
            item_id: "fish_carp".to_string(),
            weight_g: 420,
            grade: 1,
            locked: false,
        });

        // 3. Render every new Feature 21 UI view & verify interactive HitRects + strict binary alpha (0/255)
        let mut fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();
        state.ui_mode = UiMode::Expanded;

        // 3a. WORLD -> SPOTS locked Bamboo Gorge drawer exposes [OPEN JOURNAL]
        state.active_tab = ActiveTab::World;
        state.world_sub_view = WorldSubView::Spots;
        state.select_world_biome(BiomeId::BambooMistGorge);
        state.snap_world_map_pan();
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::OpenJournal));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 3b. Clicking [OPEN JOURNAL] lands on WORLD -> JOURNAL
        apply_ui_action(&mut state, UiAction::OpenJournal);
        assert_eq!(state.world_sub_view, WorldSubView::Journal);
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits
            .iter()
            .any(|h| h.action == UiAction::OpenStoryLetter("letter_ch1_intro".to_string())));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 3c. Opening Grandpa's Letter modal blocks underlying pane clicks and exposes [CLOSE]
        apply_ui_action(
            &mut state,
            UiAction::OpenStoryLetter("letter_ch1_intro".to_string()),
        );
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::CloseStoryLetter));
        assert!(
            !hits.iter().any(|h| h.action == UiAction::SelectJournalChapter(1)),
            "Letter reader modal must prevent click-through to underlying chapter tabs"
        );
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }
        apply_ui_action(&mut state, UiAction::CloseStoryLetter);

        // 3d. WORLD -> BUNDLES exposes manual [DONATE] for ready Carp slot
        state.world_sub_view = WorldSubView::Bundles;
        state.bundle_selected_idx = 0;
        state.bundle_selected_slot = 0;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits
            .iter()
            .any(|h| h.action == UiAction::DonateBundleSlot("bnd_river".to_string(), 0)));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 3e. WORLD -> FISHPEDIA & BAG -> FISH (with BND hint) preserve strict hard binary alpha
        state.world_sub_view = WorldSubView::Fishpedia;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        state.active_tab = ActiveTab::Bag;
        state.bag_sub_view = BagSubView::Fish;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }
    }

    #[test]
    fn test_feature22_icon_first_hover_tooltip_wheel_shortcuts_and_bundle_jump() {
        use crate::core::biome::BiomeId;
        use crate::core::state::{
            ActiveTab, BagSubView, BasketItem, FocusSubView, ShopSubView, UiMode, WardrobeTab,
            WorldSubView,
        };
        use crate::core::wardrobe::WardrobeSlot;
        use crate::renderer::ui::{
            self, apply_ui_action, handle_expanded_shortcut, handle_expanded_wheel, UiAction,
        };

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);
        state.ui_mode = UiMode::Expanded;
        state.save.basket.push(BasketItem {
            item_id: "fish_trout".to_string(),
            weight_g: 720,
            grade: 2,
            locked: false,
        });

        // 1. BAG -> FISH exposes 1-click [BND] jump shortcut straight to Trout's Riverbank Bundle slot!
        state.active_tab = ActiveTab::Bag;
        state.bag_sub_view = BagSubView::Fish;
        let mut fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits
            .iter()
            .any(|h| h.action == UiAction::OpenBundleForFish("fish_trout".to_string())));
        apply_ui_action(&mut state, UiAction::OpenBundleForFish("fish_trout".to_string()));
        assert_eq!(state.active_tab, ActiveTab::World);
        assert_eq!(state.world_sub_view, WorldSubView::Bundles);
        assert_eq!(state.bundle_selected_idx, 0);
        assert_eq!(state.bundle_selected_slot, 1);

        // 2. Dashboard mouse wheel scrolls Fishpedia, Focus Stats, Outfit Boutique, and Wardrobe!
        state.world_sub_view = WorldSubView::Fishpedia;
        state.log_page = 0;
        assert!(handle_expanded_wheel(&mut state, 1));
        assert_eq!(state.log_page, 1);

        state.active_tab = ActiveTab::FocusTasks;
        state.focus_sub_view = FocusSubView::Stats;
        assert!(handle_expanded_wheel(&mut state, 1));
        assert_eq!(state.stats_week_offset, 1);

        state.active_tab = ActiveTab::Shop;
        state.shop_sub_view = ShopSubView::Outfit;
        assert!(handle_expanded_wheel(&mut state, 1));
        assert_eq!(state.outfit_scroll, 1);

        // 3. Keyboard shortcuts: 1..6 switch tabs, Space toggles focus, M toggles audio, Esc layers cleanly
        assert!(handle_expanded_shortcut(&mut state, 0x34)); // '4' -> Bag
        assert_eq!(state.active_tab, ActiveTab::Bag);
        assert!(handle_expanded_shortcut(&mut state, 0x33)); // '3' -> World
        assert_eq!(state.active_tab, ActiveTab::World);
        assert!(handle_expanded_shortcut(&mut state, 0x32)); // '2' -> Audio
        assert_eq!(state.active_tab, ActiveTab::Audio);
        let run0 = state.timer.running;
        assert!(handle_expanded_shortcut(&mut state, 0x20)); // Space
        assert_ne!(state.timer.running, run0);
        let snd0 = state.save.settings.sound_enabled;
        assert!(handle_expanded_shortcut(&mut state, 0x4D)); // 'M'
        assert_ne!(state.save.settings.sound_enabled, snd0);

        // Esc layered dismiss: Letter modal -> Spot drawer -> Minimize
        state.open_story_letter("letter_ch1_intro");
        state.select_world_biome(BiomeId::BambooMistGorge);
        assert!(handle_expanded_shortcut(&mut state, 0x1B));
        assert!(state.journal_letter_modal.is_none());
        assert!(state.world_map_card_open);
        assert!(handle_expanded_shortcut(&mut state, 0x1B));
        assert!(!state.world_map_card_open);
        assert_eq!(state.ui_mode, UiMode::Expanded);
        assert!(handle_expanded_shortcut(&mut state, 0x1B));
        assert_eq!(state.ui_mode, UiMode::Minimized);

        // 4. Expanded hover highlight + 150ms tooltip on Wardrobe 10-icon strip preserves strict hard binary alpha!
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::Bag;
        state.bag_sub_view = BagSubView::Gear;
        state.wardrobe_tab = WardrobeTab::Slot(WardrobeSlot::Outer);
        state.hovered = true;
        state.hovered_action = Some(UiAction::SetWardrobeTab(WardrobeTab::Gear));
        state.hovered_action_timer = 0.25;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(
                chunk[3] == 0 || chunk[3] == 255,
                "Expanded hover tooltip must strictly preserve hard binary alpha"
            );
        }
    }

    #[test]
    fn test_feature23_auto_updater_semver_sha256_script_and_ui_hard_alpha() {
        use crate::core::state::{ActiveTab, UiMode};
        use crate::renderer::ui::{self, apply_ui_action, UiAction};
        use crate::updater::{
            build_apply_update_script, is_newer_version, mock_update_info,
            parse_github_release_json, parse_semver, parse_sha256_for_asset, UpdateStatus,
        };
        use std::path::Path;

        // 1. Semver parsing & comparison
        assert_eq!(parse_semver("v0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_semver("0.2.1-beta"), Some((0, 2, 1)));
        assert!(is_newer_version("0.1.0", "v0.1.1"));
        assert!(is_newer_version("0.1.9", "v0.2.0"));
        assert!(!is_newer_version("0.1.0", "v0.1.0"));
        assert!(!is_newer_version("0.2.0", "v0.1.9"));

        // 2. GitHub release JSON parser & SHA256SUMS matching
        let gh_json = r###"{
            "tag_name": "v0.2.0",
            "body": "## What's New\n- Cozy lantern glow\n- Bug fixes",
            "draft": false,
            "prerelease": false,
            "assets": [
                {
                    "name": "Codock-v0.2.0-windows-x64.zip",
                    "browser_download_url": "https://github.com/zufarhandito/codock/releases/download/v0.2.0/Codock-v0.2.0-windows-x64.zip",
                    "size": 3600000
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://github.com/zufarhandito/codock/releases/download/v0.2.0/SHA256SUMS.txt",
                    "size": 98
                }
            ]
        }"###;
        let info = parse_github_release_json(gh_json, "0.1.0")
            .unwrap()
            .expect("v0.2.0 must be detected as newer than 0.1.0");
        assert_eq!(info.version, "0.2.0");
        assert_eq!(info.asset_name, "Codock-v0.2.0-windows-x64.zip");
        assert!(info.sha256_url.is_some());
        assert!(parse_github_release_json(gh_json, "0.2.0").unwrap().is_none());

        let sha_sample = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789  Codock-v0.2.0-windows-x64.zip\n";
        assert_eq!(
            parse_sha256_for_asset(sha_sample, "Codock-v0.2.0-windows-x64.zip").as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789")
        );

        // 3. Apply script waits for PID, backs up codock.exe, copies assets & data, and relaunches
        let script = build_apply_update_script(Path::new("C:\\stg"), Path::new("C:\\Codock"), 4242);
        assert!(script.contains("PID=4242"));
        assert!(script.contains("codock.exe.bak"));
        assert!(script.contains("start \"\" \"%DST%\\codock.exe\""));

        // 4. UI state machine & strict binary alpha across Available -> Downloading -> ReadyToRestart
        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::Setup;

        state.apply_update_status(UpdateStatus::Available(mock_update_info()));
        assert!(state.update_modal_open);
        let mut fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::StartUpdateDownload));
        assert!(hits.iter().any(|h| h.action == UiAction::DismissUpdateModal));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // Click UPDATE NOW -> queues download command & renders Downloading progress bar
        apply_ui_action(&mut state, UiAction::StartUpdateDownload);
        assert!(state.pending_update_cmd.is_some());
        assert!(matches!(state.update_status, UpdateStatus::Downloading { .. }));
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // ReadyToRestart -> exposes RESTART NOW & queues staging path cleanly
        state.apply_update_status(UpdateStatus::ReadyToRestart {
            version: "0.1.1".to_string(),
            staging_dir: std::path::PathBuf::from("mock_staging"),
        });
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::RestartToApplyUpdate));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }
        apply_ui_action(&mut state, UiAction::RestartToApplyUpdate);
        assert!(state.pending_restart_staging.is_some());
    }

    #[test]
    fn test_feature24_procedural_music_stations_mixer_presets_and_stealth_zero() {
        use crate::audio::{AudioPreset, AudioSnapshot, CozySynth, MusicStation};
        use crate::core::biome::BiomeId;

        let mut buf = vec![0i16; 4096 * 2];

        // 1. Verify all 4 procedural music stations synthesize bounded non-silent stereo PCM
        for (station, biome) in [
            (MusicStation::LoFi, BiomeId::CozyRiverbank),
            (MusicStation::Piano, BiomeId::CozyRiverbank),
            (MusicStation::Biome, BiomeId::BambooMistGorge),
            (MusicStation::Biome, BiomeId::CoralCove),
            (MusicStation::Biome, BiomeId::MapleVale),
            (MusicStation::EightBit, BiomeId::CozyRiverbank),
        ] {
            let snap = AudioSnapshot {
                enabled: true,
                muted_by_stealth: false,
                biome,
                ambient_volume: 0.0, // Isolate music engine output!
                sfx_volume: 0.0,
                music_station: station,
                music_volume: 0.85,
                pomodoro_auto_mood: true,
                is_break: false,
                ..AudioSnapshot::default()
            };
            let mut synth = CozySynth::new(snap);
            let mut max_peak = 0u16;
            for _ in 0..8 {
                synth.render_i16(&mut buf);
                max_peak = max_peak.max(buf.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0));
            }
            assert!(
                max_peak > 450 && max_peak < 32_767,
                "Music station {:?} ({:?}) must emit warm non-clipping PCM (peak={max_peak})",
                station,
                biome
            );
        }

        // 2. Extended 6-layer mixer (Vinyl, Brown Noise, Distant Thunder) + Mood Presets
        let cfg = GameConfig::embedded_default();
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::En);
        state.apply_audio_preset(AudioPreset::DeepWork);
        assert_eq!(state.save.settings.music_station, MusicStation::Piano);
        assert!(state.save.settings.mixer_brown_noise);
        assert!(!state.save.settings.mixer_rain);

        state.apply_audio_preset(AudioPreset::RainyLofi);
        assert_eq!(state.save.settings.music_station, MusicStation::LoFi);
        assert!(state.save.settings.mixer_rain && state.save.settings.mixer_vinyl);

        let mut snap = state.audio_snapshot();
        snap.mixer_thunder = true;
        let mut synth = CozySynth::new(snap);
        for _ in 0..6 {
            synth.render_i16(&mut buf);
        }
        assert!(!synth.is_effectively_silent());

        // 3. Meeting Stealth smoothly fades everything (Music + 6 Mixer Layers) to 0% CPU silent
        snap.muted_by_stealth = true;
        synth.update_snapshot(snap);
        for _ in 0..36 {
            synth.render_i16(&mut buf);
        }
        assert!(
            synth.is_effectively_silent(),
            "Meeting Stealth must fade procedural music + mixer cleanly to silence"
        );
    }

    #[test]
    fn test_feature24_quick_popovers_pin_autoclose_six_pillars_and_hard_alpha() {
        use crate::audio::MusicStation;
        use crate::core::state::{ActiveTab, QuickPopoverKind, UiMode};
        use crate::renderer::ui::{apply_ui_action, handle_expanded_shortcut, UiAction};

        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);

        // 1. Backward-compatible v0.1.0 SaveData JSON deserializes cleanly with defaults
        let old_json = serde_json::to_string(&SaveData::default()).unwrap();
        let parsed: SaveData = serde_json::from_str(&old_json).unwrap();
        assert_eq!(parsed.settings.music_station, MusicStation::LoFi);
        assert_eq!(parsed.settings.music_volume, 70);
        assert!(parsed.settings.global_hotkeys_enabled);
        assert!(parsed.settings.pomodoro_auto_mood);

        let mut state = GameState::new(cfg, parsed, true, Locale::En);
        state.save.settings.sound_enabled = true;
        state.save.settings.notch_auto_hide = false;
        state.hovered = true;
        state.anim_time = 1.5;

        // 2. Peek 1-Click Quick-Bar exposes [Tasks], [Agenda], [Audio] directly from Minimized
        let mut fb = Framebuffer::new(crate::renderer::scene::MIN_W, crate::renderer::scene::MIN_H);
        let mut hits = Vec::new();
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::OpenQuickPopover(QuickPopoverKind::Tasks)));
        assert!(hits.iter().any(|h| h.action == UiAction::OpenQuickPopover(QuickPopoverKind::Agenda)));
        assert!(hits.iter().any(|h| h.action == UiAction::OpenQuickPopover(QuickPopoverKind::Audio)));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 3. All 3 Quick Popovers render at 264x240 with hard binary alpha & smart auto-close + Pin
        for kind in [
            QuickPopoverKind::Tasks,
            QuickPopoverKind::Agenda,
            QuickPopoverKind::Audio,
        ] {
            apply_ui_action(&mut state, UiAction::SwitchQuickPopover(kind));
            assert_eq!(state.ui_mode, UiMode::QuickPopover(kind));
            assert_eq!(state.active_logical_size(), (ui::POPOVER_W, ui::POPOVER_H));
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            assert!(hits.iter().any(|h| h.action == UiAction::TogglePopoverPin));
            assert!(hits.iter().any(|h| h.action == UiAction::OpenFullFromPopover));
            assert!(hits.iter().any(|h| h.action == UiAction::CloseQuickPopover));
            for chunk in fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }

        // Unpinned popover auto-closes on external focus loss; pinned popover stays open!
        assert!(!state.popover_pinned);
        assert!(state.on_window_focus_lost());
        assert_eq!(state.ui_mode, UiMode::Minimized);

        state.open_quick_popover(QuickPopoverKind::Audio);
        state.toggle_popover_pin();
        assert!(state.popover_pinned);
        assert!(!state.on_window_focus_lost());
        assert_eq!(state.ui_mode, UiMode::QuickPopover(QuickPopoverKind::Audio));

        // 4. Open Full Dashboard from Audio Popover -> lands on 6-Pillar ActiveTab::Audio
        apply_ui_action(&mut state, UiAction::OpenFullFromPopover);
        assert_eq!(state.ui_mode, UiMode::Expanded);
        assert_eq!(state.active_tab, ActiveTab::Audio);
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::SetMusicStation(MusicStation::Piano)));
        assert!(hits.iter().any(|h| h.action == UiAction::ToggleMixerBrownNoise));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // Shortcut '6' switches cleanly to Setup (6-pillar nav!)
        assert!(handle_expanded_shortcut(&mut state, 0x36));
        assert_eq!(state.active_tab, ActiveTab::Setup);
    }

    #[test]
    fn test_feature25_startup_custom_timer_focus_goal_and_ui_hard_alpha() {
        use crate::core::state::{ActiveTab, SetupSubView, UiMode};
        use crate::core::timer::TimerMode;
        use crate::platform::startup::format_startup_command;
        use crate::renderer::ui::{apply_ui_action, UiAction};
        use std::path::Path;

        // 1. Windows Startup command formatting quotes paths with spaces safely
        let cmd = format_startup_command(Path::new("C:\\Users\\Cozy Dev\\Apps\\codock.exe"));
        assert_eq!(cmd, "\"C:\\Users\\Cozy Dev\\Apps\\codock.exe\"");

        // 2. Custom Timer duration clamping (10..=120m focus, 5..=30m break) & session logging
        let root = resolve_resource_root();
        let bank = AssetBank::load_from_root(&root);
        let cfg = GameConfig::load(&root);
        let mut state = GameState::new(cfg, SaveData::default(), false, Locale::En);
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::FocusTasks;

        apply_ui_action(&mut state, UiAction::SetTimerMode(TimerMode::Custom));
        assert_eq!(state.timer.mode, TimerMode::Custom);
        assert_eq!(state.timer.display_clock(), "35:00");

        apply_ui_action(&mut state, UiAction::AdjustCustomFocus(10));
        assert_eq!(state.save.settings.custom_focus_minutes, 45);
        assert_eq!(state.timer.display_clock(), "45:00");

        apply_ui_action(&mut state, UiAction::AdjustCustomFocus(200));
        assert_eq!(state.save.settings.custom_focus_minutes, 120);

        apply_ui_action(&mut state, UiAction::AdjustCustomBreak(10));
        assert_eq!(state.save.settings.custom_break_minutes, 15);

        // 3. Focus Goal privacy mask under Meeting Stealth & session history logging
        state.save.focus_goal = "Refactor auth API".to_string();
        assert_eq!(state.active_focus_goal_display(), Some("Refactor auth API"));
        state.meeting_stealth_active = true;
        assert_eq!(state.active_focus_goal_display(), Some("[Focus Session]"));
        state.meeting_stealth_active = false;

        // Complete a fast-demo custom session -> logs FocusSessionLog with goal!
        let mut demo = GameState::new(GameConfig::embedded_default(), SaveData::default(), true, Locale::En);
        demo.save.focus_goal = "Write tests".to_string();
        demo.set_timer_mode(TimerMode::Custom);
        demo.toggle_focus();
        for _ in 0..260 {
            demo.tick(0.25);
        }
        assert_eq!(demo.save.recent_focus_sessions.len(), 1);
        assert_eq!(demo.save.recent_focus_sessions[0].goal, "Write tests");

        // 4. UI exposes Custom Timer controls, Focus Goal input, and Startup toggle with hard alpha
        let mut fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        let mut hits = Vec::new();
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::AdjustCustomFocus(5)));
        assert!(hits.iter().any(|h| h.action == UiAction::AdjustCustomBreak(5)));
        assert!(hits.iter().any(|h| h.action == UiAction::FocusGoalInput));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        state.active_tab = ActiveTab::Setup;
        state.setup_sub_view = SetupSubView::General;
        ui::render_app(&mut fb, &bank, &state, &mut hits);
        assert!(hits.iter().any(|h| h.action == UiAction::ToggleLaunchOnStartup));
        for chunk in fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }
    }

    #[test]
    fn test_feature26_frostpine_valley_biome_wildlife_audio_and_journal() {
        use crate::audio::music::MusicStation;
        use crate::audio::synth::{AudioSnapshot, CozySynth};
        use crate::core::biome::BiomeId;
        use crate::core::dock::DockEdge;
        use crate::core::fishing::FishingMachine;
        use crate::core::journal;
        use crate::core::state::{SaveData, TimeOfDay, WeatherKind, WorldSubView};
        use crate::renderer::ui::{apply_ui_action, UiAction};

        let root = resolve_resource_root();
        let cfg = GameConfig::load(&root);
        let bank = AssetBank::load_from_root(&root);

        // 1. Verify all 8 Frostpine Valley winter species & exact 1.0x Anti-P2W economy parity
        let frost_fish = cfg.fish_for_biome("frostpine_valley");
        assert_eq!(frost_fish.len(), 8);
        assert!(frost_fish.iter().any(|f| f.id == "fish_celestial_sturgeon" && f.rarity == "Mythic"));
        assert!(frost_fish.iter().any(|f| f.id == "fish_aurora_trout" && f.rarity == "Rare"));
        let avg_val = |biome_id: &str| -> f64 {
            let weights = FishingMachine::effective_weights_biome(
                &cfg,
                biome_id,
                TimeOfDay::Day,
                WeatherKind::Sunny,
                0.0,
                false,
            );
            let sum_w: f64 = weights.iter().map(|(_, w)| *w).sum();
            weights.iter().map(|(it, w)| (it.base_price as f64) * (*w / sum_w)).sum()
        };
        let m_avg = avg_val("maple_vale");
        let f_avg = avg_val("frostpine_valley");
        assert!(
            (f_avg - m_avg).abs() / m_avg < 0.02,
            "Frostpine Valley must maintain 1.0x Anti-P2W economy parity: frost={:.2}, maple={:.2}",
            f_avg,
            m_avg
        );

        // 2. Retroactive unlock guard: pre-existing saves with ch4_maple claimed automatically unlock Frostpine
        let mut legacy = SaveData::default();
        legacy.journal.claimed_chapters.push("ch4_maple".to_string());
        legacy.journal.migrated_v1 = true;
        let mut state = GameState::new(cfg.clone(), legacy, true, Locale::En);
        assert!(
            state.is_biome_unlocked(BiomeId::FrostpineValley),
            "Saves that completed Ch.4 must retroactively unlock Frostpine Valley"
        );
        assert!(state.sail_to_biome(BiomeId::FrostpineValley));
        assert_eq!(state.active_biome().peek_dimensions(), (180, 135));

        // 3. Render 180x135 Peek (Day + Night Misty) & verify hard binary alpha + non-boxy organic silhouette + pettable wildlife hitboxes!
        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = DockEdge::Floating;
        state.save.settings.notch_auto_hide = false;
        let mut fb = Framebuffer::new(180, 135);
        let mut hits = Vec::new();
        for (tod_s, w_s) in [("day", "sunny"), ("evening", "breezy"), ("night", "misty"), ("day", "rain")] {
            state.save.settings.time_mode = tod_s.to_string();
            state.save.settings.weather_mode = w_s.to_string();
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            for chunk in fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
            // Top-left & bottom-left outer corners must remain transparent (non-boxy silhouette!)
            assert_eq!(fb.alpha_at(0, 0), 0);
            assert_eq!(fb.alpha_at(179, 0), 0);
            assert_eq!(fb.alpha_at(0, 134), 0);
            assert_eq!(fb.alpha_at(179, 134), 0);
        }
        assert!(hits.iter().any(|h| h.action == UiAction::PetFrostCapybara));
        assert!(hits.iter().any(|h| h.action == UiAction::PetFrostBird));

        // 4. Petting Capybara & Shima-Enaga awards coins, triggers heart timers & completes Ch.5 wildlife objective!
        let coins_before = state.save.coins;
        apply_ui_action(&mut state, UiAction::PetFrostCapybara);
        apply_ui_action(&mut state, UiAction::PetFrostBird);
        assert!(state.save.journal.petted_frost_capybara);
        assert!(state.save.journal.petted_frost_bird);
        assert!(state.frost_capybara_react_timer > 1.5);
        assert!(state.frost_bird_react_timer > 1.5);
        assert!(state.save.coins >= coins_before + 6);
        let (cur, target, done) =
            journal::eval_objective(&state, journal::ObjectiveKind::GreetFrostpineWildlife);
        assert_eq!((cur, target, done), (2, 2, true));

        // 5. World Map northeast node exposes Frostpine Valley pin, Expanded Journal & Bundles render cleanly
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::World;
        state.world_sub_view = WorldSubView::Spots;
        state.world_map_card_open = false;
        let mut exp_fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
        assert!(hits
            .iter()
            .any(|h| h.action == UiAction::SelectWorldBiome(BiomeId::FrostpineValley)));
        for sub in [WorldSubView::Journal, WorldSubView::Bundles, WorldSubView::Fishpedia] {
            state.world_sub_view = sub;
            ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
            for chunk in exp_fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }

        // 6. All 4 Smart Notch edges render Frostpine Valley with strict binary alpha
        state.ui_mode = UiMode::Minimized;
        state.save.settings.notch_auto_hide = true;
        state.dock.force_collapse();
        for edge in [DockEdge::Top, DockEdge::Left, DockEdge::Right, DockEdge::Bottom] {
            state.save.settings.dock_edge = edge;
            let mut nfb = Framebuffer::new(180, 90);
            ui::render_app(&mut nfb, &bank, &state, &mut hits);
            for chunk in nfb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255);
            }
        }

        // 7. Frostpine Valley procedural Winter Audio & BIOME: FROST (62 BPM) Music Engine render clean stereo PCM
        let mut snap = AudioSnapshot::default();
        snap.enabled = true;
        snap.biome = BiomeId::FrostpineValley;
        snap.music_station = MusicStation::Biome;
        snap.music_volume = 0.7;
        snap.ambient_volume = 0.7;
        assert_eq!(MusicStation::Biome.display_title(BiomeId::FrostpineValley), "BIOME: FROST");
        assert_eq!(MusicStation::Biome.bpm(BiomeId::FrostpineValley), 62);
        let mut synth = CozySynth::new(snap);
        let mut pcm = vec![0i16; 4096 * 2];
        synth.render_i16(&mut pcm);
        let peak = pcm.iter().map(|&s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 120 && peak < i16::MAX as u16, "Frostpine audio peak out of bounds: {peak}");
    }

    #[test]
    fn test_feature27_multiplayer_cozy_room_guests_ephemeral_chat_and_hard_alpha() {
        use crate::core::biome::BiomeId;
        use crate::core::dock::DockEdge;
        use crate::core::fishing::{BaitEffectProfile, FishingPhase};
        use crate::core::state::{ActiveTab, SaveData, UiMode, WorldSubView};
        use crate::core::timer::{TimerMode, TimerPhase};
        use crate::net::protocol::{
            EphemeralChatDto, GuestAppearanceDto, RoomMemberDto, ServerMsg,
        };
        use crate::net::room::ConnectionStatus;
        use crate::renderer::ui::{self, apply_ui_action, UiAction};

        let root = resolve_resource_root();
        let cfg = GameConfig::load(&root);
        let bank = AssetBank::load_from_root(&root);
        // Fresh guest save: ONLY cozy_riverbank is unlocked!
        let mut state = GameState::new(cfg, SaveData::default(), true, Locale::Id);
        assert!(!state.is_biome_unlocked(BiomeId::FrostpineValley));
        assert_eq!(state.active_biome(), BiomeId::CozyRiverbank);

        // 1. Future-proof BaitEffectProfile -> BaitNetworkSummary mapping
        let star_prof = BaitEffectProfile::from_equipped_id("bait_star").unwrap();
        let summary = star_prof.to_network_summary();
        assert_eq!(summary.bait_id, "bait_star");
        assert_eq!(summary.scent_id.as_deref(), Some("scent_celestial"));

        // 2. Guest joins Host's Frostpine Valley room -> Free Biome Visiting without unlocking solo!
        state.mp.status = ConnectionStatus::Connected;
        let my_id = state.mp.local_player_id.clone();
        state.mp.apply_server_msg(
            ServerMsg::RoomSnapshot {
                room_code: "COZY99".to_string(),
                host_id: "host_1".to_string(),
                biome_id: "frostpine_valley".to_string(),
                is_public: true,
                locked: false,
                members: vec![
                    RoomMemberDto {
                        player_id: "host_1".to_string(),
                        nickname: "Zufar".to_string(),
                        tier: "free".to_string(),
                        appearance: GuestAppearanceDto::default(),
                        fishing_phase: "Waiting".to_string(),
                        is_focusing: true,
                        public_goal: None,
                    },
                    RoomMemberDto {
                        player_id: my_id.clone(),
                        nickname: "GuestMe".to_string(),
                        tier: "free".to_string(),
                        appearance: state.local_guest_appearance(),
                        fishing_phase: "Waiting".to_string(),
                        is_focusing: true,
                        public_goal: None,
                    },
                    RoomMemberDto {
                        player_id: "g2".to_string(),
                        nickname: "Ayu".to_string(),
                        tier: "free".to_string(),
                        appearance: GuestAppearanceDto {
                            rod_level: 4,
                            boat_level: 2,
                            ..Default::default()
                        },
                        fishing_phase: "Reeling".to_string(),
                        is_focusing: true,
                        public_goal: None,
                    },
                    RoomMemberDto {
                        player_id: "g3".to_string(),
                        nickname: "Budi".to_string(),
                        tier: "free".to_string(),
                        appearance: GuestAppearanceDto {
                            rod_level: 5,
                            boat_level: 3,
                            ..Default::default()
                        },
                        fishing_phase: "BreakCoffee".to_string(),
                        is_focusing: false,
                        public_goal: None,
                    },
                ],
                visible_guest_ids: vec!["g2".into(), "g3".into(), my_id.clone()],
                recent_chat: vec![],
            },
            Locale::Id,
            false,
        );
        assert!(state.mp.in_room());
        assert_eq!(state.active_biome(), BiomeId::FrostpineValley);
        assert!(
            !state.is_biome_unlocked(BiomeId::FrostpineValley),
            "Free Biome Visiting must NOT permanently unlock locked solo biomes!"
        );
        assert_eq!(state.mp.visible_other_anglers().len(), 3);

        // 3. 3-Tier Ephemeral Chat (Custom msg + Quick Phrase + Emote + Catch Popup)
        state.mp.apply_server_msg(
            ServerMsg::MemberChat {
                entry: EphemeralChatDto {
                    player_id: "host_1".to_string(),
                    nickname: "Zufar".to_string(),
                    text: "Halo mabar!".to_string(),
                    phrase_id: None,
                    ts_unix: 1000,
                },
            },
            Locale::Id,
            false,
        );
        state.mp.apply_server_msg(
            ServerMsg::MemberChat {
                entry: EphemeralChatDto {
                    player_id: "g2".to_string(),
                    nickname: "Ayu".to_string(),
                    text: "Let's focus together!".to_string(),
                    phrase_id: Some("focus_go".to_string()),
                    ts_unix: 1001,
                },
            },
            Locale::Id,
            false,
        );
        state.mp.apply_server_msg(
            ServerMsg::MemberEmote {
                player_id: "g3".to_string(),
                emote_id: "coffee".to_string(),
            },
            Locale::Id,
            false,
        );
        state.mp.apply_server_msg(
            ServerMsg::MemberCatch {
                player_id: "g2".to_string(),
                nickname: "Ayu".to_string(),
                fish_id: "fish_aurora_trout".to_string(),
                weight_g: 850,
                grade: 3,
                bait: Some(summary),
            },
            Locale::Id,
            false,
        );
        assert_eq!(state.mp.ephemeral_chat.len(), 2);
        assert_eq!(state.mp.ephemeral_chat[1].text, "Ayo fokus!");

        // 4. Render 4 Players (Host + 3 Guests) across ALL 5 Biomes -> strict hard binary alpha!
        state.ui_mode = UiMode::Minimized;
        state.save.settings.dock_edge = DockEdge::Floating;
        state.save.settings.notch_auto_hide = false;
        state.fishing.phase = FishingPhase::Waiting;
        let mut hits = Vec::new();
        for biome in [
            BiomeId::CozyRiverbank,
            BiomeId::BambooMistGorge,
            BiomeId::CoralCove,
            BiomeId::MapleVale,
            BiomeId::FrostpineValley,
        ] {
            state.mp.room_biome = Some(biome);
            let (pw, ph) = biome.peek_dimensions();
            let mut fb = Framebuffer::new(pw, ph);
            ui::render_app(&mut fb, &bank, &state, &mut hits);
            for chunk in fb.pixels.chunks_exact(4) {
                assert!(chunk[3] == 0 || chunk[3] == 255, "Non-binary alpha on {biome:?}");
            }
        }

        // 5. Render WORLD -> PARTY In-Room & Lobby UI with strict binary alpha
        state.ui_mode = UiMode::Expanded;
        state.active_tab = ActiveTab::World;
        state.world_sub_view = WorldSubView::Party;
        let mut exp_fb = Framebuffer::new(ui::EXP_W, ui::EXP_H);
        ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
        for chunk in exp_fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }

        // 6. Privacy Guards: Deep Work hide-guests & Meeting Stealth
        state.save.settings.mp_hide_guests_deep_work = true;
        state.timer.mode = TimerMode::DeepWork;
        state.timer.phase = TimerPhase::Focus;
        state.timer.running = true;
        assert!(state.should_hide_mp_guests());
        state.save.settings.mp_hide_guests_deep_work = false;
        assert!(!state.should_hide_mp_guests());
        state.meeting_stealth_active = true;
        assert!(state.should_hide_mp_guests());
        state.meeting_stealth_active = false;

        // 7. Leaving room completely WIPES ephemeral chat & restores guest's home biome!
        apply_ui_action(&mut state, UiAction::MpLeaveRoom);
        assert!(!state.mp.in_room());
        assert!(
            state.mp.ephemeral_chat.is_empty(),
            "Ephemeral chat MUST be wiped to 0 on room leave!"
        );
        assert_eq!(state.active_biome(), BiomeId::CozyRiverbank);

        // Lobby UI also renders strictly hard binary alpha
        ui::render_app(&mut exp_fb, &bank, &state, &mut hits);
        for chunk in exp_fb.pixels.chunks_exact(4) {
            assert!(chunk[3] == 0 || chunk[3] == 255);
        }
    }
}
