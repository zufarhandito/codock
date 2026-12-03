#![cfg(windows)]

use crate::assets::AssetBank;
use crate::audio::{AudioHandle, AudioPreset, MusicStation};
use crate::core::dock::{
    bottom_deck_hover_rect, compute_dock_ratio, compute_window_pos_for_edge,
    detect_drop_edge_multi, resolve_monitor_by_origin, DockEdge, SnapSlide, WorkArea,
};
use crate::core::state::{GameState, QuickPopoverKind, UiMode};
use crate::net::room::OutgoingNetAction;
use crate::net::{NetCmd, NetHandle};
use crate::platform::tray::{
    TrayHandle, IDM_MUSIC_8BIT, IDM_MUSIC_BIOME, IDM_MUSIC_LOFI, IDM_MUSIC_OFF, IDM_MUSIC_PIANO,
    IDM_PRESET_CAMP, IDM_PRESET_LOFI, IDM_PRESET_WORK, IDM_PRESET_ZEN, IDM_QUICK_AGENDA,
    IDM_QUICK_AUDIO, IDM_QUICK_TASKS, IDM_QUIT, IDM_RESET_POS, IDM_SCALE_1X, IDM_SCALE_2X,
    IDM_SCALE_3X, IDM_TOGGLE_AUDIO, IDM_TOGGLE_EXPAND, IDM_TOGGLE_FOCUS, IDM_TOGGLE_HIDE,
    IDM_TOGGLE_NOTCH, IDM_TOGGLE_STARTUP, WM_TRAY_ICON,
};
use crate::renderer::almanac_ui::{
    self, AlmanacAction, AlmanacHitRect, AlmanacModal, AlmanacState, AlmanacView, ALMANAC_H,
    ALMANAC_W,
};
use crate::renderer::ui::{self, HitRect, UiAction};
use crate::renderer::Framebuffer;
use crate::storage;
use crate::sync::{SyncCommand, SyncHandle};
use crate::updater::UpdateHandle;
use std::path::PathBuf;
use std::ptr;
use std::time::Instant;
use windows_sys::Win32::Foundation::{
    BOOL, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EnumDisplayMonitors, GetDC,
    GetMonitorInfoW, MonitorFromWindow, ReleaseDC, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, HMONITOR,
    MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, RegisterHotKey, ReleaseCapture, SetCapture, TrackMouseEvent, UnregisterHotKey,
    MOD_ALT, MOD_NOREPEAT, MOD_SHIFT, TME_LEAVE, TRACKMOUSEEVENT, VK_BACK, VK_CONTROL, VK_DOWN,
    VK_ESCAPE, VK_LEFT, VK_NEXT, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetWindowLongPtrW, LoadCursorW, LoadIconW, PostQuitMessage, RegisterClassExW, SetCursor,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    SystemParametersInfoW, TranslateMessage, UpdateLayeredWindow, CS_DBLCLKS, CS_HREDRAW,
    CS_VREDRAW, GWLP_USERDATA, HWND_NOTOPMOST, HWND_TOPMOST, IDC_ARROW, IDC_HAND, MSG,
    SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOW, ULW_ALPHA,
    WA_INACTIVE, WM_ACTIVATE, WM_CHAR, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_HOTKEY, WM_KEYDOWN,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONUP,
    WM_SETCURSOR, WM_TIMER, WNDCLASSEXW, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, WS_SYSMENU,
};

const WM_MOUSELEAVE: u32 = 0x02A3;
const TIMER_ID: usize = 1;
const ALMANAC_CLASS_NAME: &str = "CodockAlmanacWindowClass";
const HOTKEY_TASKS: i32 = 101;
const HOTKEY_AGENDA: i32 = 102;
const HOTKEY_AUDIO: i32 = 103;
const HOTKEY_FOCUS: i32 = 104;

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn copy_text_to_clipboard(text: &str) -> bool {
    const CF_UNICODETEXT: u32 = 13;
    let wide = wide_null(text);
    let bytes = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return false;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if hmem.is_null() {
            CloseClipboard();
            return false;
        }
        let locked = GlobalLock(hmem) as *mut u16;
        if !locked.is_null() {
            ptr::copy_nonoverlapping(wide.as_ptr(), locked, wide.len());
            GlobalUnlock(hmem);
            SetClipboardData(CF_UNICODETEXT, hmem);
        }
        CloseClipboard();
        true
    }
}

pub fn paste_text_from_clipboard() -> Option<String> {
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return None;
        }
        let handle = GetClipboardData(CF_UNICODETEXT);
        let result = if !handle.is_null() {
            let ptr = GlobalLock(handle) as *const u16;
            if !ptr.is_null() {
                let mut len = 0usize;
                while len < 1024 && *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(ptr, len);
                let text = String::from_utf16_lossy(slice);
                GlobalUnlock(handle);
                Some(text)
            } else {
                None
            }
        } else {
            None
        };
        CloseClipboard();
        result
    }
}

fn primary_work_area_rect() -> RECT {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rc as *mut _ as *mut _, 0);
    }
    rc
}

fn rect_to_work_area(rc: RECT) -> WorkArea {
    WorkArea {
        left: rc.left,
        top: rc.top,
        right: rc.right,
        bottom: rc.bottom,
    }
}

fn primary_work_area() -> WorkArea {
    rect_to_work_area(primary_work_area_rect())
}

unsafe extern "system" fn enum_monitors_proc(
    hmon: HMONITOR,
    _hdc: HDC,
    _lprc: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let out = &mut *(lparam as *mut Vec<WorkArea>);
    let mut info: MONITORINFO = std::mem::zeroed();
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(hmon, &mut info) != 0 {
        out.push(rect_to_work_area(info.rcWork));
    }
    1
}

/// Enumerate work areas of all connected monitors (handles negative virtual-desktop coordinates).
fn enumerate_monitors() -> Vec<WorkArea> {
    let mut monitors = Vec::with_capacity(4);
    unsafe {
        let ptr = &mut monitors as *mut Vec<WorkArea> as LPARAM;
        EnumDisplayMonitors(ptr::null_mut(), ptr::null(), Some(enum_monitors_proc), ptr);
    }
    if monitors.is_empty() {
        monitors.push(primary_work_area());
    }
    monitors
}

fn work_area_for_hwnd(hwnd: HWND) -> WorkArea {
    unsafe {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if !hmon.is_null() {
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(hmon, &mut info) != 0 {
                return rect_to_work_area(info.rcWork);
            }
        }
    }
    primary_work_area()
}

struct DibSurface {
    hdc: HDC,
    bitmap: HBITMAP,
    bits: *mut u8,
    width: i32,
    height: i32,
}

impl DibSurface {
    fn new() -> Self {
        Self {
            hdc: ptr::null_mut(),
            bitmap: ptr::null_mut(),
            bits: ptr::null_mut(),
            width: 0,
            height: 0,
        }
    }

    fn ensure_size(&mut self, w: i32, h: i32) {
        if self.width == w && self.height == h && !self.bitmap.is_null() {
            return;
        }
        self.destroy();
        unsafe {
            let screen_dc = GetDC(ptr::null_mut());
            let mem_dc = CreateCompatibleDC(screen_dc);
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [std::mem::zeroed(); 1],
            };
            let mut bits: *mut std::ffi::c_void = ptr::null_mut();
            let hbm = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if !hbm.is_null() {
                SelectObject(mem_dc, hbm as _);
            }
            ReleaseDC(ptr::null_mut(), screen_dc);
            self.hdc = mem_dc;
            self.bitmap = hbm;
            self.bits = bits as *mut u8;
            self.width = w;
            self.height = h;
        }
    }

    fn destroy(&mut self) {
        unsafe {
            if !self.bitmap.is_null() {
                DeleteObject(self.bitmap as _);
                self.bitmap = ptr::null_mut();
            }
            if !self.hdc.is_null() {
                DeleteDC(self.hdc);
                self.hdc = ptr::null_mut();
            }
            self.bits = ptr::null_mut();
            self.width = 0;
            self.height = 0;
        }
    }
}

impl Drop for DibSurface {
    fn drop(&mut self) {
        self.destroy();
    }
}

struct AlmanacWindow {
    hwnd: HWND,
    ui_state: AlmanacState,
    fb: Framebuffer,
    dib: DibSurface,
    hits: Vec<AlmanacHitRect>,
    pos_x: i32,
    pos_y: i32,
    dragging: bool,
    drag_start_cursor: POINT,
    drag_start_pos: (i32, i32),
}

struct AppRuntime {
    hinstance: HINSTANCE,
    hwnd: HWND,
    state: GameState,
    assets: AssetBank,
    save_path: PathBuf,
    sync: SyncHandle,
    updater: UpdateHandle,
    net: NetHandle,
    audio: AudioHandle,
    fb: Framebuffer,
    dib: DibSurface,
    hits: Vec<HitRect>,
    almanac: Option<AlmanacWindow>,
    active_work: WorkArea,
    float_x: i32,
    float_y: i32,
    dragging: bool,
    drag_start_cursor: POINT,
    drag_start_pos: (i32, i32),
    tracking_mouse: bool,
    current_timer_ms: u32,
    last_tick: Instant,
    last_save: Instant,
    _tray: Option<TrayHandle>,
}

impl AppRuntime {
    fn sync_audio(&mut self) {
        self.audio.update(self.state.audio_snapshot());
        for ev in self.state.take_pending_sfx() {
            self.audio.play_sfx(ev);
        }
    }

    fn pump_net(&mut self) {
        while let Some(ev) = self.net.try_recv() {
            self.state.apply_net_event(ev);
        }
        let pending = std::mem::take(&mut self.state.mp.pending_actions);
        for act in pending {
            match act {
                OutgoingNetAction::Connect { url, hello } => {
                    self.net.send(NetCmd::Connect { url, hello });
                }
                OutgoingNetAction::Disconnect => {
                    self.net.send(NetCmd::Disconnect);
                }
                OutgoingNetAction::Send(msg) => {
                    self.net.send(NetCmd::Send(msg));
                }
            }
        }
    }

    fn pump_updater(&mut self) {
        for st in self.updater.drain() {
            self.state.apply_update_status(st);
        }
        if let Some(cmd) = self.state.pending_update_cmd.take() {
            self.updater.send(cmd);
        }
        if let Some(staging_dir) = self.state.pending_restart_staging.take() {
            self.flush_save(true);
            if self.updater.mock_mode {
                self.state.update_modal_open = false;
                self.state.update_status = crate::updater::UpdateStatus::UpToDate;
                self.state.set_toast("Mock Restart! Update applied cleanly.");
                return;
            }
            match crate::updater::launch_staged_update_and_prepare_exit(
                &storage::default_updates_dir(),
                &staging_dir,
            ) {
                Ok(()) => unsafe {
                    PostQuitMessage(0);
                },
                Err(err) => {
                    self.state.apply_update_status(crate::updater::UpdateStatus::Error(err));
                    self.state.update_modal_open = true;
                }
            }
        }
    }

    fn sync_promenade_width(&mut self) {
        if !self.dragging {
            let monitors = enumerate_monitors();
            let primary = primary_work_area();
            self.active_work = resolve_monitor_by_origin(
                self.state.save.settings.dock_monitor_origin,
                &monitors,
                primary,
            );
        }
        self.state
            .dock
            .set_promenade_width_from_work(self.active_work.width(), self.state.save.settings.scale);
    }

    fn logical_size(&self) -> (u32, u32) {
        self.state.active_logical_size()
    }

    fn window_rect(&self) -> (i32, i32, i32, i32) {
        let (lw, lh) = self.logical_size();
        let s = self.state.save.settings.scale.clamp(1, 3) as i32;
        let w = (lw as i32) * s;
        let h = (lh as i32) * s;
        let work = self.active_work;

        if self.dragging {
            return (self.float_x, self.float_y, w, h);
        }
        if let Some(slide) = &self.state.dock.snap_slide {
            let (sx, sy) = slide.current_pos();
            return (sx, sy, w, h);
        }
        let edge = self.state.save.settings.dock_edge;
        if self.state.dock.is_bottom_promenade_active(
            edge,
            self.state.save.settings.notch_auto_hide,
            self.state.ui_mode,
        ) {
            // Full-monitor transparent taskbar promenade anchored flush on top of this monitor's taskbar
            return (work.left, work.bottom - h, w, h);
        }
        if edge.is_docked() {
            let ratio = self.state.save.settings.dock_ratio();
            let (x, y) = compute_window_pos_for_edge(edge, ratio, w, h, work);
            (x, y, w, h)
        } else {
            let (x, y) = work.clamp_window_pos(self.float_x, self.float_y, w, h);
            (x, y, w, h)
        }
    }

    /// Returns `true` when the cursor is inside the hover-to-reveal region.
    /// For the Bottom Full-Taskbar Promenade, ONLY hovering the Angler's Mini-Dock Grove
    /// triggers the 180x90 diorama reveal (hovering Si Kodock or scattered bushes will NOT pop it!).
    fn cursor_in_reveal_zone(&self) -> bool {
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            if GetCursorPos(&mut pt) == 0 {
                return false;
            }
        }
        let (wx, wy, ww, wh) = self.window_rect();
        if pt.x < wx || pt.x >= wx + ww || pt.y < wy || pt.y >= wy + wh {
            return false;
        }
        let edge = self.state.save.settings.dock_edge;
        if self.state.dock.is_bottom_promenade_active(
            edge,
            self.state.save.settings.notch_auto_hide,
            self.state.ui_mode,
        ) {
            let s = self.state.save.settings.scale.clamp(1, 3) as i32;
            let lx = (pt.x - wx) / s;
            let ly = (pt.y - wy) / s;
            let (rx, ry, rw, rh) = bottom_deck_hover_rect(
                self.state.dock.promenade_logical_w,
                self.state.save.settings.dock_ratio(),
            );
            return lx >= rx && lx < rx + rw && ly >= ry && ly < ry + rh;
        }
        true
    }

    /// Update `state.hovered_action` from current screen cursor position against `self.hits`.
    /// Returns `true` if the hovered action changed so caller can repaint immediately.
    fn update_hovered_button_from_cursor(&mut self) -> bool {
        let prev = self.state.hovered_action.clone();
        if !self.state.hovered || self.dragging {
            self.state.set_hovered_hit(None);
            return prev.is_some();
        }
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            if GetCursorPos(&mut pt) == 0 {
                self.state.set_hovered_hit(None);
                return prev.is_some();
            }
        }
        let (wx, wy, ww, wh) = self.window_rect();
        if pt.x < wx || pt.x >= wx + ww || pt.y < wy || pt.y >= wy + wh {
            self.state.set_hovered_hit(None);
            return prev.is_some();
        }
        let s = self.state.save.settings.scale.clamp(1, 3) as i32;
        let lx = (pt.x - wx) / s;
        let ly = (pt.y - wy) / s;
        let matched = self
            .hits
            .iter()
            .rev()
            .find(|hr| hr.contains(lx, ly))
            .map(|hr| (hr.action.clone(), hr.x, hr.y, hr.w, hr.h));
        self.state.set_hovered_hit(matched);
        self.state.hovered_action != prev
    }

    fn sync_global_hotkeys(&self) {
        self.unregister_global_hotkeys();
        if !self.state.save.settings.global_hotkeys_enabled {
            return;
        }
        let mods = MOD_ALT | MOD_SHIFT | MOD_NOREPEAT;
        unsafe {
            let _ = RegisterHotKey(self.hwnd, HOTKEY_TASKS, mods, 0x54); // Alt+Shift+T
            let _ = RegisterHotKey(self.hwnd, HOTKEY_AGENDA, mods, 0x43); // Alt+Shift+C
            let _ = RegisterHotKey(self.hwnd, HOTKEY_AUDIO, mods, 0x4C); // Alt+Shift+L
            let _ = RegisterHotKey(self.hwnd, HOTKEY_FOCUS, mods, 0x46); // Alt+Shift+F
        }
    }

    fn unregister_global_hotkeys(&self) {
        unsafe {
            for id in [HOTKEY_TASKS, HOTKEY_AGENDA, HOTKEY_AUDIO, HOTKEY_FOCUS] {
                let _ = UnregisterHotKey(self.hwnd, id);
            }
        }
    }

    fn update_topmost(&self) {
        let insert_after = if self.state.save.settings.always_on_top {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        unsafe {
            SetWindowPos(
                self.hwnd,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    fn desired_timer_ms(&self) -> u32 {
        let frog_jumping = self.state.dock.is_bottom_promenade_active(
            self.state.save.settings.dock_edge,
            self.state.save.settings.notch_auto_hide,
            self.state.ui_mode,
        ) && self.state.dock.taskbar_frog.is_jumping();

        if self.state.hidden_to_tray {
            1000 // 1 FPS logic-only when hidden to tray
        } else if self.dragging
            || self.state.dock.is_animating(self.state.hovered)
            || self.state.needs_tooltip_timer()
        {
            10 // Fires on every 15.625ms Windows tick = true 64 FPS silky motion!
        } else if frog_jumping {
            16 // Smooth 60 FPS parabolic taskbar frog leaps, drops to 15 FPS when sitting!
        } else if self.almanac.is_some()
            || self.state.ui_mode != UiMode::Minimized
            || self.state.hovered
        {
            33 // ~30 FPS for responsive hover/UI interaction
        } else {
            66 // ~15 FPS ultra-low CPU idle
        }
    }

    fn sync_adaptive_timer(&mut self) {
        let desired = self.desired_timer_ms();
        if desired != self.current_timer_ms {
            self.current_timer_ms = desired;
            unsafe {
                SetTimer(self.hwnd, TIMER_ID, desired, None);
            }
        }
    }

    fn render_and_present(&mut self) {
        if self.state.hidden_to_tray {
            return;
        }
        ui::render_app(&mut self.fb, &self.assets, &self.state, &mut self.hits);
        if self.hits.capacity() > 256 && self.hits.len() < 32 {
            self.hits.shrink_to_fit();
        }
        let scale = self.state.save.settings.scale.clamp(1, 3);

        let (wx, wy, ww, wh) = self.window_rect();
        self.dib.ensure_size(ww, wh);
        if self.dib.bits.is_null() {
            return;
        }

        unsafe {
            let len = (ww * wh * 4) as usize;
            let dib_slice = std::slice::from_raw_parts_mut(self.dib.bits, len);
            self.fb.scale_to_bgra_premul(scale, dib_slice);
            let screen_dc = GetDC(ptr::null_mut());
            let pt_dst = POINT { x: wx, y: wy };
            let sz = SIZE { cx: ww, cy: wh };
            let pt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                self.hwnd,
                screen_dc,
                &pt_dst,
                &sz,
                self.dib.hdc,
                &pt_src,
                0,
                &blend,
                ULW_ALPHA,
            );
            ReleaseDC(ptr::null_mut(), screen_dc);
        }
    }

    fn flush_save(&mut self, force: bool) {
        if !self.state.dirty_save {
            return;
        }
        if !force && self.last_save.elapsed().as_secs_f64() < 1.0 {
            return;
        }
        storage::touch_save_timestamp(&mut self.state.save);
        if storage::write_save_atomic(&self.save_path, &self.state.save).is_ok() {
            self.state.dirty_save = false;
            self.last_save = Instant::now();
            self.sync
                .send(SyncCommand::QueueCloudSave(self.state.save.clone()));
        }
    }

    fn drain_sync_events(&mut self) -> bool {
        let events = self.sync.drain_events();
        let had_any = !events.is_empty();
        for ev in events {
            self.state.apply_sync_event(ev);
        }
        had_any
    }

    fn toggle_hide_to_tray(&mut self) {
        self.state.hidden_to_tray = !self.state.hidden_to_tray;
        unsafe {
            ShowWindow(
                self.hwnd,
                if self.state.hidden_to_tray {
                    SW_HIDE
                } else {
                    SW_SHOW
                },
            );
        }
        self.sync_adaptive_timer();
        if !self.state.hidden_to_tray {
            self.render_and_present();
        }
    }

    fn reset_position(&mut self) {
        self.active_work = primary_work_area();
        self.state
            .set_dock_edge_on_monitor(DockEdge::Bottom, 0.90, None);
        self.state.dock.snap_slide = None;
        self.state.dock.force_reveal();
        self.sync_promenade_width();
        let (wx, wy, _, _) = self.window_rect();
        self.float_x = wx;
        self.float_y = wy;
        self.sync_adaptive_timer();
        self.render_and_present();
    }

    fn open_almanac(&mut self, open_new_event: bool) {
        if let Some(win) = &mut self.almanac {
            if open_new_event {
                let today = chrono::Local::now().date_naive();
                if self.state.sync_ui.is_connected() {
                    win.ui_state.open_new_event(&self.state, today, None);
                } else {
                    win.ui_state.notice =
                        Some("Connect Google in SETUP -> ACCOUNT to sync events".to_string());
                }
            }
            let hwnd = win.hwnd;
            unsafe {
                ShowWindow(hwnd, SW_SHOW);
                SetForegroundWindow(hwnd);
            }
            self.render_and_present_almanac();
            return;
        }

        let init_scale = self.state.save.settings.scale.clamp(1, 2);
        let mut ui_state = AlmanacState::new(init_scale);
        if open_new_event {
            let today = chrono::Local::now().date_naive();
            if self.state.sync_ui.is_connected() {
                ui_state.open_new_event(&self.state, today, None);
            } else {
                ui_state.notice =
                    Some("Connect Google in SETUP -> ACCOUNT to sync events".to_string());
            }
        }

        let ww = (ALMANAC_W * ui_state.scale) as i32;
        let wh = (ALMANAC_H * ui_state.scale) as i32;
        let rc = self.active_work;
        let pos_x = rc.left + (rc.width() - ww) / 2;
        let pos_y = rc.top + (rc.height() - wh) / 2;

        let class_name = wide_null(ALMANAC_CLASS_NAME);
        let title = wide_null("Codock - Angler's Almanac");

        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_APPWINDOW,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_SYSMENU,
                pos_x,
                pos_y,
                ww,
                wh,
                ptr::null_mut(),
                ptr::null_mut(),
                self.hinstance,
                ptr::null(),
            )
        };
        if hwnd.is_null() {
            self.state.set_toast("Failed to open Almanac window");
            return;
        }

        let raw_ptr: *mut AppRuntime = self as *mut AppRuntime;
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);
        }

        self.almanac = Some(AlmanacWindow {
            hwnd,
            ui_state,
            fb: Framebuffer::new(ALMANAC_W, ALMANAC_H),
            dib: DibSurface::new(),
            hits: Vec::with_capacity(128),
            pos_x,
            pos_y,
            dragging: false,
            drag_start_cursor: POINT { x: 0, y: 0 },
            drag_start_pos: (pos_x, pos_y),
        });

        self.render_and_present_almanac();
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
        self.sync_adaptive_timer();
    }

    /// Closes Angler's Almanac and immediately drops its Framebuffer, BGRA vec, and DIBSurface
    /// so all secondary-window pixel memory is reclaimed cleanly back to the OS.
    fn close_almanac(&mut self) {
        let Some(win) = self.almanac.take() else {
            return;
        };
        unsafe {
            SetWindowLongPtrW(win.hwnd, GWLP_USERDATA, 0);
            DestroyWindow(win.hwnd);
        }
        drop(win);
        self.sync_adaptive_timer();
    }

    fn render_and_present_almanac(&mut self) {
        let Some(win) = &mut self.almanac else {
            return;
        };
        almanac_ui::render_almanac(
            &mut win.fb,
            &self.assets,
            &self.state,
            &win.ui_state,
            &mut win.hits,
        );
        let scale = win.ui_state.scale.clamp(1, 2);

        let ww = (ALMANAC_W * scale) as i32;
        let wh = (ALMANAC_H * scale) as i32;
        win.dib.ensure_size(ww, wh);
        if win.dib.bits.is_null() {
            return;
        }

        unsafe {
            let len = (ww * wh * 4) as usize;
            let dib_slice = std::slice::from_raw_parts_mut(win.dib.bits, len);
            win.fb.scale_to_bgra_premul(scale, dib_slice);
            let screen_dc = GetDC(ptr::null_mut());
            let pt_dst = POINT {
                x: win.pos_x,
                y: win.pos_y,
            };
            let sz = SIZE { cx: ww, cy: wh };
            let pt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                win.hwnd,
                screen_dc,
                &pt_dst,
                &sz,
                win.dib.hdc,
                &pt_src,
                0,
                &blend,
                ULW_ALPHA,
            );
            ReleaseDC(ptr::null_mut(), screen_dc);
        }
    }

    fn handle_almanac_click(&mut self, client_x: i32, client_y: i32) {
        let matched = {
            let Some(win) = &self.almanac else {
                return;
            };
            let s = win.ui_state.scale.clamp(1, 2) as i32;
            let lx = client_x / s;
            let ly = client_y / s;
            win.hits
                .iter()
                .rev()
                .find(|hr| hr.contains(lx, ly))
                .map(|hr| hr.action.clone())
        };

        let Some(action) = matched else {
            return;
        };

        let outcome = {
            let Some(win) = &mut self.almanac else {
                return;
            };
            almanac_ui::apply_almanac_action(&mut self.state, &mut win.ui_state, action)
        };

        for cmd in outcome.commands {
            self.sync.send(cmd);
        }

        if outcome.close_window {
            self.close_almanac();
            if outcome.redraw_main_widget {
                self.render_and_present();
                self.flush_save(false);
            }
            return;
        }

        if outcome.start_drag {
            if let Some(win) = &mut self.almanac {
                let mut pt = POINT { x: 0, y: 0 };
                unsafe {
                    GetCursorPos(&mut pt);
                    SetCapture(win.hwnd);
                }
                win.dragging = true;
                win.drag_start_cursor = pt;
                win.drag_start_pos = (win.pos_x, win.pos_y);
            }
            return;
        }

        if outcome.scale_changed {
            if let Some(win) = &mut self.almanac {
                let ww = (ALMANAC_W * win.ui_state.scale) as i32;
                let wh = (ALMANAC_H * win.ui_state.scale) as i32;
                let rc = work_area_for_hwnd(win.hwnd);
                let (cx, cy) = rc.clamp_window_pos(win.pos_x, win.pos_y, ww, wh);
                win.pos_x = cx;
                win.pos_y = cy;
            }
        }

        self.render_and_present_almanac();
        if outcome.redraw_main_widget {
            self.render_and_present();
            self.flush_save(false);
        }
    }

    fn handle_click(&mut self, client_x: i32, client_y: i32) {
        let s = self.state.save.settings.scale.clamp(1, 3) as i32;
        let lx = client_x / s;
        let ly = client_y / s;

        // Check topmost hit rect first (reverse iteration)
        let matched = self
            .hits
            .iter()
            .rev()
            .find(|hr| hr.contains(lx, ly))
            .map(|hr| hr.action.clone());

        if let Some(action) = matched {
            let open_almanac_mode = match &action {
                UiAction::OpenAlmanac => Some(false),
                UiAction::QuickNewEvent => Some(true),
                _ => None,
            };
            let prev_top = self.state.save.settings.always_on_top;
            let prev_hk = self.state.save.settings.global_hotkeys_enabled;
            let prev_mode = self.state.ui_mode;
            let cmds = ui::apply_ui_action(&mut self.state, action);
            for cmd in cmds {
                self.sync.send(cmd);
            }
            if self.state.save.settings.always_on_top != prev_top {
                self.update_topmost();
            }
            if self.state.save.settings.global_hotkeys_enabled != prev_hk {
                self.sync_global_hotkeys();
            }
            if self.state.ui_mode.is_popover() && !prev_mode.is_popover() {
                unsafe {
                    SetForegroundWindow(self.hwnd);
                }
            }
            if let Some(open_new_event) = open_almanac_mode {
                self.open_almanac(open_new_event);
            }
            self.pump_updater();
            self.pump_net();
            self.sync_audio();
            self.sync_adaptive_timer();
            self.render_and_present();
            self.flush_save(false);
            return;
        }

        // Clicked outside task/goal/party input -> unfocus inputs & start window drag!
        self.state.task_input_focused = false;
        self.state.focus_goal_focused = false;
        self.state.mp.focused_input = None;
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut pt);
            SetCapture(self.hwnd);
        }
        let (wx, wy, _, _) = self.window_rect();
        if self.state.ui_mode == UiMode::Minimized && self.state.dock.reveal < 0.8 {
            // Dragging directly from collapsed Notch/Tab -> pop full diorama centered under cursor
            let s = self.state.save.settings.scale.clamp(1, 3) as i32;
            let (pw, ph) = self.state.active_biome().peek_dimensions();
            let fw = (pw as i32) * s;
            let fh = (ph as i32) * s;
            let (cx, cy) = self
                .active_work
                .clamp_window_pos(pt.x - fw / 2, pt.y - fh / 2, fw, fh);
            self.float_x = cx;
            self.float_y = cy;
        } else {
            self.float_x = wx;
            self.float_y = wy;
        }
        self.dragging = true;
        self.state.dock.dragging = true;
        self.state.dock.snap_slide = None;
        self.state.dock.force_reveal();
        self.drag_start_cursor = pt;
        self.drag_start_pos = (self.float_x, self.float_y);
        self.sync_adaptive_timer();
        self.render_and_present();
    }
}

fn lparam_xy(lparam: LPARAM) -> (i32, i32) {
    let x = (lparam & 0xFFFF) as i16 as i32;
    let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
    (x, y)
}

unsafe extern "system" fn almanac_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppRuntime;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let app = &mut *ptr;

    match msg {
        WM_CLOSE => {
            app.close_almanac();
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = lparam_xy(lparam);
            app.handle_almanac_click(x, y);
            0
        }
        WM_LBUTTONDBLCLK => {
            let (x, y) = lparam_xy(lparam);
            let dbl_date = app.almanac.as_ref().and_then(|win| {
                if win.ui_state.modal.is_some() {
                    return None;
                }
                let s = win.ui_state.scale.clamp(1, 2) as i32;
                let lx = x / s;
                let ly = y / s;
                win.hits.iter().rev().find(|hr| hr.contains(lx, ly)).and_then(|hr| {
                    if let AlmanacAction::SelectDate(d) = hr.action {
                        Some(d)
                    } else {
                        None
                    }
                })
            });
            if let Some(d) = dbl_date {
                if let Some(win) = &mut app.almanac {
                    let outcome = almanac_ui::apply_almanac_action(
                        &mut app.state,
                        &mut win.ui_state,
                        AlmanacAction::NewEventOn(d, None),
                    );
                    for cmd in outcome.commands {
                        app.sync.send(cmd);
                    }
                }
                app.render_and_present_almanac();
            }
            0
        }
        WM_MOUSEMOVE => {
            let dragging = app.almanac.as_ref().map(|w| w.dragging).unwrap_or(false);
            if dragging {
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                if let Some(win) = &mut app.almanac {
                    win.pos_x = win.drag_start_pos.0 + (pt.x - win.drag_start_cursor.x);
                    win.pos_y = win.drag_start_pos.1 + (pt.y - win.drag_start_cursor.y);
                }
                app.render_and_present_almanac();
            }
            0
        }
        WM_LBUTTONUP => {
            if let Some(win) = &mut app.almanac {
                if win.dragging {
                    win.dragging = false;
                    ReleaseCapture();
                }
            }
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as i16) as i32;
            if delta != 0 {
                let step = if delta > 0 { -1 } else { 1 };
                let (sx, sy) = lparam_xy(lparam);
                let changed = if let Some(win) = &mut app.almanac {
                    let s = win.ui_state.scale.clamp(1, 2) as i32;
                    let lx = (sx - win.pos_x) / s;
                    let ly = (sy - win.pos_y) / s;
                    almanac_ui::handle_almanac_wheel(&mut app.state, &mut win.ui_state, lx, ly, step)
                } else {
                    false
                };
                if changed {
                    app.render_and_present_almanac();
                }
            }
            0
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wparam as u32) {
                let has_modal = app
                    .almanac
                    .as_ref()
                    .map(|w| w.ui_state.modal.is_some())
                    .unwrap_or(false);
                if has_modal {
                    let changed = app
                        .almanac
                        .as_mut()
                        .map(|w| almanac_ui::handle_almanac_char(&mut w.ui_state, ch))
                        .unwrap_or(false);
                    if changed {
                        app.render_and_present_almanac();
                    }
                } else if let Some(win) = &mut app.almanac {
                    if let Some(outcome) =
                        almanac_ui::handle_almanac_shortcut(&mut app.state, &mut win.ui_state, ch)
                    {
                        for cmd in outcome.commands {
                            app.sync.send(cmd);
                        }
                        app.render_and_present_almanac();
                        if outcome.redraw_main_widget {
                            app.render_and_present();
                            app.flush_save(false);
                        }
                    }
                }
            }
            0
        }
        WM_KEYDOWN => {
            let vk = wparam as u16;
            let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
            if ctrl && vk == 0x56 {
                if let Some(clip) = paste_text_from_clipboard() {
                    let mut changed = false;
                    if let Some(win) = &mut app.almanac {
                        if win.ui_state.modal.is_some() {
                            for ch in clip.chars().filter(|c| c.is_ascii() && !c.is_ascii_control()) {
                                if almanac_ui::handle_almanac_char(&mut win.ui_state, ch) {
                                    changed = true;
                                }
                            }
                        }
                    }
                    if changed {
                        app.render_and_present_almanac();
                    }
                }
            } else if vk == VK_BACK {
                let changed = app
                    .almanac
                    .as_mut()
                    .map(|w| almanac_ui::handle_almanac_backspace(&mut w.ui_state))
                    .unwrap_or(false);
                if changed {
                    app.render_and_present_almanac();
                }
            } else if vk == VK_TAB {
                let shift = (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0;
                let changed = app
                    .almanac
                    .as_mut()
                    .map(|w| {
                        if shift {
                            almanac_ui::handle_almanac_shift_tab(&mut w.ui_state)
                        } else {
                            almanac_ui::handle_almanac_tab(&mut w.ui_state)
                        }
                    })
                    .unwrap_or(false);
                if changed {
                    app.render_and_present_almanac();
                }
            } else if vk == VK_RETURN {
                let is_editor = app
                    .almanac
                    .as_ref()
                    .map(|w| matches!(w.ui_state.modal, Some(AlmanacModal::Editor(_))))
                    .unwrap_or(false);
                if is_editor {
                    let outcome = {
                        let win = app.almanac.as_mut().unwrap();
                        almanac_ui::apply_almanac_action(
                            &mut app.state,
                            &mut win.ui_state,
                            AlmanacAction::ModalSave,
                        )
                    };
                    for cmd in outcome.commands {
                        app.sync.send(cmd);
                    }
                    app.render_and_present_almanac();
                    if outcome.redraw_main_widget {
                        app.render_and_present();
                        app.flush_save(false);
                    }
                }
            } else if vk == VK_ESCAPE {
                let modal_kind = app.almanac.as_ref().and_then(|w| match &w.ui_state.modal {
                    Some(AlmanacModal::RecurringConfirm { .. }) => Some(2),
                    Some(AlmanacModal::Editor(_)) => Some(1),
                    None => None,
                });
                match modal_kind {
                    Some(2) => {
                        if let Some(win) = &mut app.almanac {
                            let _ = almanac_ui::apply_almanac_action(
                                &mut app.state,
                                &mut win.ui_state,
                                AlmanacAction::RecurringBack,
                            );
                        }
                        app.render_and_present_almanac();
                    }
                    Some(1) => {
                        if let Some(win) = &mut app.almanac {
                            let _ = almanac_ui::apply_almanac_action(
                                &mut app.state,
                                &mut win.ui_state,
                                AlmanacAction::ModalCancel,
                            );
                        }
                        app.render_and_present_almanac();
                    }
                    _ => {
                        app.close_almanac();
                    }
                }
            } else if vk == VK_LEFT || vk == VK_RIGHT || vk == VK_PRIOR || vk == VK_NEXT {
                let no_modal = app
                    .almanac
                    .as_ref()
                    .map(|w| w.ui_state.modal.is_none())
                    .unwrap_or(false);
                if no_modal {
                    let delta = if vk == VK_LEFT || vk == VK_PRIOR { -1 } else { 1 };
                    if let Some(win) = &mut app.almanac {
                        let _ = almanac_ui::apply_almanac_action(
                            &mut app.state,
                            &mut win.ui_state,
                            AlmanacAction::StepPeriod(delta),
                        );
                    }
                    app.render_and_present_almanac();
                }
            } else if vk == VK_UP || vk == VK_DOWN {
                let view_no_modal = app.almanac.as_ref().and_then(|w| {
                    if w.ui_state.modal.is_none() {
                        Some(w.ui_state.view)
                    } else {
                        None
                    }
                });
                if let Some(view) = view_no_modal {
                    let action = match (view, vk == VK_UP) {
                        (AlmanacView::Month, true) => AlmanacAction::MoveSelectedDay(-7),
                        (AlmanacView::Month, false) => AlmanacAction::MoveSelectedDay(7),
                        (AlmanacView::Week, true) => AlmanacAction::ScrollWeekHours(-1),
                        (AlmanacView::Week, false) => AlmanacAction::ScrollWeekHours(1),
                    };
                    if let Some(win) = &mut app.almanac {
                        let _ = almanac_ui::apply_almanac_action(
                            &mut app.state,
                            &mut win.ui_state,
                            action,
                        );
                    }
                    app.render_and_present_almanac();
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppRuntime;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let app = &mut *ptr;

    match msg {
        WM_TIMER => {
            let now = Instant::now();
            let dt = now.duration_since(app.last_tick).as_secs_f64().min(0.05);
            app.last_tick = now;

            app.sync_promenade_width();

            // Dismiss Peek Mode hover cleanly once cursor leaves the active reveal zone
            if app.state.hovered && !app.dragging && !app.cursor_in_reveal_zone() {
                app.state.hovered = false;
                app.state.set_hovered_hit(None);
                app.tracking_mouse = false;
            } else if app.state.hovered && !app.dragging {
                let _ = app.update_hovered_button_from_cursor();
            }

            let _ = app.drain_sync_events();
            app.pump_updater();
            app.pump_net();
            app.state.tick(dt);
            app.pump_net();
            app.sync_audio();
            app.render_and_present();
            if app.almanac.is_some() {
                app.render_and_present_almanac();
            }
            app.flush_save(false);
            app.sync_adaptive_timer();
            0
        }
        WM_MOUSEMOVE => {
            if app.dragging {
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                app.float_x = app.drag_start_pos.0 + (pt.x - app.drag_start_cursor.x);
                app.float_y = app.drag_start_pos.1 + (pt.y - app.drag_start_cursor.y);
                let (_, _, ww, wh) = app.window_rect();
                let monitors = enumerate_monitors();
                let (target_work, preview) = detect_drop_edge_multi(
                    app.float_x,
                    app.float_y,
                    ww,
                    wh,
                    pt.x,
                    pt.y,
                    &monitors,
                    app.active_work,
                );
                app.active_work = target_work;
                app.state.dock.drag_preview_edge = Some(preview);
                app.render_and_present();
                return 0;
            }
            if !app.tracking_mouse {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tme);
                app.tracking_mouse = true;
            }
            let want_hover = app.cursor_in_reveal_zone();
            let hover_changed = app.state.hovered != want_hover;
            if hover_changed {
                app.state.hovered = want_hover;
            }
            let hit_changed = app.update_hovered_button_from_cursor();
            if hover_changed || hit_changed {
                app.sync_adaptive_timer();
                app.render_and_present();
            }
            0
        }
        WM_MOUSELEAVE => {
            app.tracking_mouse = false;
            // With WS_EX_LAYERED per-pixel alpha, moving over transparent sky triggers WM_MOUSELEAVE.
            // Keep Peek Mode toolbar & hover state active while cursor stays inside the reveal zone,
            // but immediately update hovered button so tooltips dismiss when sliding off a button!
            if app.state.hovered && !app.cursor_in_reveal_zone() {
                app.state.hovered = false;
                app.state.set_hovered_hit(None);
                app.sync_adaptive_timer();
                app.render_and_present();
            } else if app.update_hovered_button_from_cursor() {
                app.sync_adaptive_timer();
                app.render_and_present();
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = lparam_xy(lparam);
            app.handle_click(x, y);
            0
        }
        WM_LBUTTONUP => {
            if app.dragging {
                let (_, _, ww, wh) = app.window_rect();
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                let monitors = enumerate_monitors();
                let (work, edge) = detect_drop_edge_multi(
                    app.float_x,
                    app.float_y,
                    ww,
                    wh,
                    pt.x,
                    pt.y,
                    &monitors,
                    app.active_work,
                );
                app.active_work = work;

                app.dragging = false;
                app.state.dock.dragging = false;
                app.state.dock.drag_preview_edge = None;
                ReleaseCapture();

                if edge.is_docked() {
                    let ratio = compute_dock_ratio(edge, app.float_x, app.float_y, ww, wh, work);
                    app.state
                        .set_dock_edge_on_monitor(edge, ratio, Some(work.origin()));
                    app.sync_promenade_width();
                    // Compute final revealed window size & snapped position for smooth SnapSlide!
                    let (lw, lh) = app.logical_size();
                    let s = app.state.save.settings.scale.clamp(1, 3) as i32;
                    let target_w = (lw as i32) * s;
                    let target_h = (lh as i32) * s;
                    let (tx, ty) =
                        compute_window_pos_for_edge(edge, ratio, target_w, target_h, work);
                    app.state.dock.snap_slide =
                        Some(SnapSlide::new(app.float_x, app.float_y, tx, ty));
                    app.state.dock.leave_grace_timer = 0.65;
                    app.float_x = tx;
                    app.float_y = ty;
                } else {
                    app.state
                        .set_dock_edge_on_monitor(DockEdge::Floating, 0.90, Some(work.origin()));
                    let (cx, cy) = work.clamp_window_pos(app.float_x, app.float_y, ww, wh);
                    app.float_x = cx;
                    app.float_y = cy;
                    app.state.dock.snap_slide = None;
                }

                app.flush_save(false);
                app.sync_adaptive_timer();
                app.render_and_present();
            }
            0
        }
        WM_LBUTTONDBLCLK => {
            let (x, y) = lparam_xy(lparam);
            let s = app.state.save.settings.scale.clamp(1, 3) as i32;
            let lx = x / s;
            let ly = y / s;
            let hit_any = app.hits.iter().any(|hr| hr.contains(lx, ly));
            if !hit_any {
                app.state.toggle_expand();
                app.sync_adaptive_timer();
                app.render_and_present();
            }
            0
        }
        WM_RBUTTONUP => {
            TrayHandle::show_context_menu(
                hwnd,
                app.state.locale,
                app.state.save.settings.scale,
                app.state.save.settings.notch_auto_hide,
                app.state.save.settings.sound_enabled,
                app.state.save.settings.music_station,
                app.state.active_audio_preset,
                app.state.save.settings.launch_on_startup,
            );
            0
        }
        WM_ACTIVATE => {
            if (wparam & 0xFFFF) as u32 == WA_INACTIVE && app.state.on_window_focus_lost() {
                app.sync_adaptive_timer();
                app.render_and_present();
            }
            0
        }
        WM_HOTKEY => {
            let hk_id = wparam as i32;
            if app.state.hidden_to_tray {
                app.toggle_hide_to_tray();
            }
            match hk_id {
                HOTKEY_TASKS => {
                    app.state.open_quick_popover(QuickPopoverKind::Tasks);
                    if app.state.ui_mode.is_popover() {
                        SetForegroundWindow(hwnd);
                    }
                }
                HOTKEY_AGENDA => {
                    app.state.open_quick_popover(QuickPopoverKind::Agenda);
                    if app.state.ui_mode.is_popover() {
                        SetForegroundWindow(hwnd);
                    }
                }
                HOTKEY_AUDIO => {
                    app.state.open_quick_popover(QuickPopoverKind::Audio);
                    if app.state.ui_mode.is_popover() {
                        SetForegroundWindow(hwnd);
                    }
                }
                HOTKEY_FOCUS => {
                    app.state.toggle_focus();
                }
                _ => {}
            }
            app.sync_audio();
            app.sync_adaptive_timer();
            app.render_and_present();
            app.flush_save(false);
            0
        }
        WM_CHAR => {
            if app.state.ui_mode != UiMode::Minimized {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if ch.is_ascii() && !ch.is_ascii_control() {
                        if app.state.task_input_focused && app.state.task_input.len() < 42 {
                            app.state.task_input.push(ch);
                            app.render_and_present();
                        } else if app.state.focus_goal_focused && app.state.save.focus_goal.len() < 36 {
                            app.state.save.focus_goal.push(ch);
                            app.state.dirty_save = true;
                            app.render_and_present();
                        } else if let Some(field) = app.state.mp.focused_input {
                            match field {
                                "nick" if app.state.mp.nick_input.len() < 16 => {
                                    app.state.mp.nick_input.push(ch);
                                    app.render_and_present();
                                }
                                "server" if app.state.mp.server_url_input.len() < 96 => {
                                    app.state.mp.server_url_input.push(ch);
                                    app.render_and_present();
                                }
                                "code" if app.state.mp.join_code_input.len() < 6 && ch.is_ascii_alphanumeric() => {
                                    app.state.mp.join_code_input.push(ch.to_ascii_uppercase());
                                    app.render_and_present();
                                }
                                "chat" if app.state.mp.chat_input.len() < crate::net::protocol::MAX_CHAT_CHARS => {
                                    app.state.mp.chat_input.push(ch);
                                    app.render_and_present();
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            0
        }
        WM_SETCURSOR => {
            if (lparam & 0xFFFF) as u32 == 1 {
                let cursor_id = if app.state.hovered_action.is_some() && !app.dragging {
                    IDC_HAND
                } else {
                    IDC_ARROW
                };
                SetCursor(LoadCursorW(ptr::null_mut(), cursor_id));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as i16) as i32;
            if delta != 0 && app.state.ui_mode != UiMode::Minimized {
                let step = if delta > 0 { -1 } else { 1 };
                if ui::handle_expanded_wheel(&mut app.state, step) {
                    app.render_and_present();
                }
            }
            0
        }
        WM_KEYDOWN => {
            let vk = wparam as u16;
            let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
            if app.state.ui_mode != UiMode::Minimized && app.state.task_input_focused {
                if ctrl && vk == 0x56 {
                    if let Some(clip) = paste_text_from_clipboard() {
                        for ch in clip.chars().filter(|c| c.is_ascii() && !c.is_ascii_control()) {
                            if app.state.task_input.len() < 42 {
                                app.state.task_input.push(ch);
                            }
                        }
                        app.render_and_present();
                    }
                } else if vk == VK_BACK {
                    if ctrl {
                        app.state.task_input.clear();
                    } else {
                        app.state.task_input.pop();
                    }
                    app.render_and_present();
                } else if vk == VK_RETURN {
                    let cmds = ui::apply_ui_action(&mut app.state, UiAction::AddTask);
                    for cmd in cmds {
                        app.sync.send(cmd);
                    }
                    app.flush_save(false);
                    app.render_and_present();
                } else if vk == VK_ESCAPE {
                    app.state.task_input_focused = false;
                    app.render_and_present();
                }
            } else if app.state.ui_mode != UiMode::Minimized && app.state.focus_goal_focused {
                if ctrl && vk == 0x56 {
                    if let Some(clip) = paste_text_from_clipboard() {
                        for ch in clip.chars().filter(|c| c.is_ascii() && !c.is_ascii_control()) {
                            if app.state.save.focus_goal.len() < 36 {
                                app.state.save.focus_goal.push(ch);
                            }
                        }
                        app.state.dirty_save = true;
                        app.render_and_present();
                    }
                } else if vk == VK_BACK {
                    if ctrl {
                        app.state.save.focus_goal.clear();
                    } else {
                        app.state.save.focus_goal.pop();
                    }
                    app.state.dirty_save = true;
                    app.render_and_present();
                } else if vk == VK_RETURN || vk == VK_ESCAPE {
                    app.state.focus_goal_focused = false;
                    app.flush_save(false);
                    app.render_and_present();
                }
            } else if app.state.ui_mode != UiMode::Minimized && app.state.mp.focused_input.is_some() {
                let field = app.state.mp.focused_input.unwrap();
                if ctrl && vk == 0x56 {
                    if let Some(clip) = paste_text_from_clipboard() {
                        match field {
                            "nick" => {
                                for ch in clip.chars().filter(|c| c.is_ascii() && !c.is_ascii_control()) {
                                    if app.state.mp.nick_input.len() < 16 {
                                        app.state.mp.nick_input.push(ch);
                                    }
                                }
                            }
                            "server" => {
                                let clean: String = clip
                                    .trim()
                                    .chars()
                                    .filter(|c| c.is_ascii() && !c.is_ascii_control())
                                    .take(96)
                                    .collect();
                                if clean.starts_with("ws://") || clean.starts_with("wss://") {
                                    app.state.mp.server_url_input = clean;
                                } else {
                                    for ch in clean.chars() {
                                        if app.state.mp.server_url_input.len() < 96 {
                                            app.state.mp.server_url_input.push(ch);
                                        }
                                    }
                                }
                            }
                            "code" => {
                                let clean: String = clip
                                    .chars()
                                    .filter(|c| c.is_ascii_alphanumeric())
                                    .map(|c| c.to_ascii_uppercase())
                                    .take(6)
                                    .collect();
                                if clean.len() >= 4 {
                                    app.state.mp.join_code_input = clean;
                                } else {
                                    for ch in clean.chars() {
                                        if app.state.mp.join_code_input.len() < 6 {
                                            app.state.mp.join_code_input.push(ch);
                                        }
                                    }
                                }
                            }
                            "chat" => {
                                for ch in clip.chars().filter(|c| c.is_ascii() && !c.is_ascii_control()) {
                                    if app.state.mp.chat_input.len() < crate::net::protocol::MAX_CHAT_CHARS {
                                        app.state.mp.chat_input.push(ch);
                                    }
                                }
                            }
                            _ => {}
                        }
                        app.render_and_present();
                    }
                } else if vk == VK_BACK {
                    match field {
                        "nick" => {
                            if ctrl {
                                app.state.mp.nick_input.clear();
                            } else {
                                app.state.mp.nick_input.pop();
                            }
                        }
                        "server" => {
                            if ctrl {
                                app.state.mp.server_url_input.clear();
                            } else {
                                app.state.mp.server_url_input.pop();
                            }
                        }
                        "code" => {
                            if ctrl {
                                app.state.mp.join_code_input.clear();
                            } else {
                                app.state.mp.join_code_input.pop();
                            }
                        }
                        "chat" => {
                            if ctrl {
                                app.state.mp.chat_input.clear();
                            } else {
                                app.state.mp.chat_input.pop();
                            }
                        }
                        _ => {}
                    }
                    app.render_and_present();
                } else if vk == VK_RETURN {
                    match field {
                        "chat" => {
                            let txt = app.state.mp.chat_input.clone();
                            app.state.mp_send_chat(&txt);
                            app.pump_net();
                        }
                        "code" => {
                            let code = app.state.mp.join_code_input.clone();
                            app.state.mp_join_room(&code);
                            app.state.mp.focused_input = None;
                            app.pump_net();
                        }
                        "nick" | "server" => {
                            app.state.mp.focused_input = None;
                            app.state.mp_connect();
                            app.pump_net();
                            app.flush_save(false);
                        }
                        _ => {
                            app.state.mp.focused_input = None;
                        }
                    }
                    app.render_and_present();
                } else if vk == VK_ESCAPE {
                    app.state.mp.focused_input = None;
                    app.render_and_present();
                }
            } else if app.state.ui_mode != UiMode::Minimized
                && ui::handle_expanded_shortcut(&mut app.state, vk)
            {
                app.sync_audio();
                app.sync_adaptive_timer();
                app.flush_save(false);
                app.render_and_present();
            }
            0
        }
        WM_TRAY_ICON => {
            let event = (lparam & 0xFFFF) as u32;
            if event == WM_RBUTTONUP {
                TrayHandle::show_context_menu(
                    hwnd,
                    app.state.locale,
                    app.state.save.settings.scale,
                    app.state.save.settings.notch_auto_hide,
                    app.state.save.settings.sound_enabled,
                    app.state.save.settings.music_station,
                    app.state.active_audio_preset,
                    app.state.save.settings.launch_on_startup,
                );
            } else if event == WM_LBUTTONDBLCLK || event == WM_LBUTTONUP {
                if app.state.hidden_to_tray {
                    app.toggle_hide_to_tray();
                } else {
                    app.state.toggle_expand();
                    app.sync_adaptive_timer();
                    app.render_and_present();
                }
            }
            0
        }
        WM_COMMAND => {
            let cmd = wparam & 0xFFFF;
            match cmd {
                IDM_TOGGLE_FOCUS => app.state.toggle_focus(),
                IDM_QUICK_TASKS => {
                    if app.state.hidden_to_tray {
                        app.toggle_hide_to_tray();
                    }
                    app.state.open_quick_popover(QuickPopoverKind::Tasks);
                    SetForegroundWindow(hwnd);
                }
                IDM_QUICK_AGENDA => {
                    if app.state.hidden_to_tray {
                        app.toggle_hide_to_tray();
                    }
                    app.state.open_quick_popover(QuickPopoverKind::Agenda);
                    SetForegroundWindow(hwnd);
                }
                IDM_QUICK_AUDIO => {
                    if app.state.hidden_to_tray {
                        app.toggle_hide_to_tray();
                    }
                    app.state.open_quick_popover(QuickPopoverKind::Audio);
                    SetForegroundWindow(hwnd);
                }
                IDM_MUSIC_LOFI => app.state.set_music_station(MusicStation::LoFi),
                IDM_MUSIC_PIANO => app.state.set_music_station(MusicStation::Piano),
                IDM_MUSIC_BIOME => app.state.set_music_station(MusicStation::Biome),
                IDM_MUSIC_8BIT => app.state.set_music_station(MusicStation::EightBit),
                IDM_MUSIC_OFF => app.state.set_music_station(MusicStation::Off),
                IDM_PRESET_LOFI => app.state.apply_audio_preset(AudioPreset::RainyLofi),
                IDM_PRESET_WORK => app.state.apply_audio_preset(AudioPreset::DeepWork),
                IDM_PRESET_CAMP => app.state.apply_audio_preset(AudioPreset::NightCamp),
                IDM_PRESET_ZEN => app.state.apply_audio_preset(AudioPreset::ZenStudy),
                IDM_TOGGLE_STARTUP => app.state.toggle_launch_on_startup(),
                IDM_TOGGLE_EXPAND => {
                    if app.state.hidden_to_tray {
                        app.toggle_hide_to_tray();
                    }
                    app.state.toggle_expand();
                }
                IDM_TOGGLE_NOTCH => {
                    app.state.toggle_notch_auto_hide();
                }
                IDM_TOGGLE_AUDIO => {
                    app.state.toggle_sound();
                }
                IDM_TOGGLE_HIDE => {
                    app.toggle_hide_to_tray();
                    return 0;
                }
                IDM_SCALE_1X => app.state.set_scale(1),
                IDM_SCALE_2X => app.state.set_scale(2),
                IDM_SCALE_3X => app.state.set_scale(3),
                IDM_RESET_POS => app.reset_position(),
                IDM_QUIT => {
                    app.flush_save(true);
                    DestroyWindow(hwnd);
                    return 0;
                }
                _ => {}
            }
            app.sync_audio();
            app.sync_adaptive_timer();
            app.render_and_present();
            app.flush_save(false);
            0
        }
        WM_DESTROY => {
            app.unregister_global_hotkeys();
            app.close_almanac();
            app.flush_save(true);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn run_windows_app(
    mut state: GameState,
    assets: AssetBank,
    save_path: PathBuf,
    sync: SyncHandle,
    updater: UpdateHandle,
    net: NetHandle,
) -> Result<(), String> {
    unsafe {
        let hinstance = GetModuleHandleW(ptr::null());
        let app_icon = LoadIconW(hinstance, 1usize as *const u16);
        let class_name = wide_null("CodockLayeredWidgetClass");

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: app_icon,
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: app_icon,
        };

        if RegisterClassExW(&wc) == 0 {
            return Err("RegisterClassExW failed".to_string());
        }

        let almanac_class_name = wide_null(ALMANAC_CLASS_NAME);
        let almanac_wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(almanac_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: almanac_class_name.as_ptr(),
            hIconSm: ptr::null_mut(),
        };
        if RegisterClassExW(&almanac_wc) == 0 {
            return Err("RegisterClassExW (Almanac) failed".to_string());
        }

        let ex_style = WS_EX_LAYERED
            | WS_EX_TOOLWINDOW
            | if state.save.settings.always_on_top {
                WS_EX_TOPMOST
            } else {
                0
            };

        let title = wide_null("Codock");
        let monitors = enumerate_monitors();
        let primary = primary_work_area();
        let work = resolve_monitor_by_origin(
            state.save.settings.dock_monitor_origin,
            &monitors,
            primary,
        );
        state
            .dock
            .set_promenade_width_from_work(work.width(), state.save.settings.scale);
        let s = state.save.settings.scale.clamp(1, 3) as i32;
        let (init_lw, init_lh) = state.active_logical_size();
        let init_w = (init_lw as i32) * s;
        let init_h = (init_lh as i32) * s;
        let (init_x, init_y) = compute_window_pos_for_edge(
            state.save.settings.dock_edge,
            state.save.settings.dock_ratio(),
            init_w,
            init_h,
            work,
        );

        let hwnd = CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            init_x,
            init_y,
            init_w,
            init_h,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null(),
        );
        if hwnd.is_null() {
            return Err("CreateWindowExW failed".to_string());
        }

        let tray = TrayHandle::add(hwnd, assets.get("fish_carp"));
        let audio = AudioHandle::spawn(state.audio_snapshot());

        let mut runtime = Box::new(AppRuntime {
            hinstance,
            hwnd,
            state,
            assets,
            save_path,
            sync,
            updater,
            net,
            audio,
            fb: Framebuffer::new(init_lw, init_lh),
            dib: DibSurface::new(),
            hits: Vec::with_capacity(64),
            almanac: None,
            active_work: work,
            float_x: init_x,
            float_y: init_y,
            dragging: false,
            drag_start_cursor: POINT { x: 0, y: 0 },
            drag_start_pos: (init_x, init_y),
            tracking_mouse: false,
            current_timer_ms: 10,
            last_tick: Instant::now(),
            last_save: Instant::now(),
            _tray: Some(tray),
        });

        let raw_ptr: *mut AppRuntime = &mut *runtime;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);

        runtime.state.sync_startup_from_os();
        runtime.sync_global_hotkeys();
        runtime.render_and_present();
        ShowWindow(hwnd, SW_SHOW);
        SetTimer(hwnd, TIMER_ID, runtime.current_timer_ms, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // Detach user data pointer & close secondary window before Box drops cleanly
        runtime.close_almanac();
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        runtime.flush_save(true);
        let final_save = Some(runtime.state.save.clone());
        runtime.sync.shutdown(final_save);
    }
    Ok(())
}
