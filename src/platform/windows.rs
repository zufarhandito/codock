#![cfg(windows)]

use crate::assets::AssetBank;
use crate::core::state::{GameState, UiMode};
use crate::platform::tray::{
    TrayHandle, IDM_QUIT, IDM_RESET_POS, IDM_SCALE_1X, IDM_SCALE_2X, IDM_SCALE_3X,
    IDM_TOGGLE_EXPAND, IDM_TOGGLE_FOCUS, IDM_TOGGLE_HIDE, WM_TRAY_ICON,
};
use crate::renderer::almanac_ui::{
    self, AlmanacAction, AlmanacHitRect, AlmanacModal, AlmanacState, AlmanacView, ALMANAC_H,
    ALMANAC_W,
};
use crate::renderer::scene::{MIN_H, MIN_W};
use crate::renderer::ui::{self, HitRect, UiAction, EXP_H, EXP_W};
use crate::renderer::Framebuffer;
use crate::storage;
use crate::sync::{SyncCommand, SyncHandle};
use std::path::PathBuf;
use std::ptr;
use std::time::Instant;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    DIB_RGB_COLORS, HBITMAP, HDC,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_BACK, VK_ESCAPE,
    VK_LEFT, VK_RETURN, VK_RIGHT, VK_TAB,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetWindowLongPtrW, LoadCursorW, PostQuitMessage, RegisterClassExW, SetForegroundWindow,
    SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, SystemParametersInfoW,
    TranslateMessage, UpdateLayeredWindow, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA,
    HWND_NOTOPMOST, HWND_TOPMOST, IDC_ARROW, MSG, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SW_HIDE, SW_SHOW, ULW_ALPHA, WM_CHAR, WM_CLOSE, WM_COMMAND, WM_DESTROY,
    WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_RBUTTONUP, WM_TIMER, WNDCLASSEXW, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, WS_SYSMENU,
};

const WM_MOUSELEAVE: u32 = 0x02A3;
const TIMER_ID: usize = 1;
const ALMANAC_CLASS_NAME: &str = "CodockAlmanacWindowClass";

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn work_area_rect() -> RECT {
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

fn work_area_bottom_right() -> (i32, i32) {
    let rc = work_area_rect();
    (rc.right, rc.bottom)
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
    scaled_bgra: Vec<u8>,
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
    fb: Framebuffer,
    scaled_bgra: Vec<u8>,
    dib: DibSurface,
    hits: Vec<HitRect>,
    almanac: Option<AlmanacWindow>,
    anchor_right: i32,
    anchor_bottom: i32,
    dragging: bool,
    drag_start_cursor: POINT,
    drag_start_anchor: (i32, i32),
    tracking_mouse: bool,
    current_timer_ms: u32,
    last_tick: Instant,
    last_save: Instant,
    _tray: Option<TrayHandle>,
}

impl AppRuntime {
    fn logical_size(&self) -> (u32, u32) {
        match self.state.ui_mode {
            UiMode::Minimized => (MIN_W, MIN_H),
            UiMode::Expanded => (EXP_W, EXP_H),
        }
    }

    fn window_rect(&self) -> (i32, i32, i32, i32) {
        let (lw, lh) = self.logical_size();
        let s = self.state.save.settings.scale.clamp(1, 3) as i32;
        let w = (lw as i32) * s;
        let h = (lh as i32) * s;
        let x = self.anchor_right - w;
        let y = self.anchor_bottom - h;
        (x, y, w, h)
    }

    fn cursor_in_window_bounds(&self) -> bool {
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            if GetCursorPos(&mut pt) == 0 {
                return false;
            }
        }
        let (wx, wy, ww, wh) = self.window_rect();
        pt.x >= wx && pt.x < wx + ww && pt.y >= wy && pt.y < wy + wh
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
        if self.almanac.is_some() {
            33 // ~30 FPS while Angler's Almanac is open for smooth cursor/sync feedback
        } else if self.state.hidden_to_tray {
            1000 // 1 FPS logic-only when hidden to tray
        } else if self.state.ui_mode == UiMode::Expanded || self.state.hovered || self.dragging {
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
        let scale = self.state.save.settings.scale.clamp(1, 3);
        self.fb.scale_to_bgra_premul(scale, &mut self.scaled_bgra);

        let (wx, wy, ww, wh) = self.window_rect();
        self.dib.ensure_size(ww, wh);
        if self.dib.bits.is_null() {
            return;
        }

        unsafe {
            let len = (ww * wh * 4) as usize;
            if self.scaled_bgra.len() == len {
                ptr::copy_nonoverlapping(self.scaled_bgra.as_ptr(), self.dib.bits, len);
            }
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
        let (rx, ry) = work_area_bottom_right();
        self.anchor_right = rx;
        self.anchor_bottom = ry;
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
                        Some("Connect Google in USER tab to sync events".to_string());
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
                ui_state.notice = Some("Connect Google in USER tab to sync events".to_string());
            }
        }

        let ww = (ALMANAC_W * ui_state.scale) as i32;
        let wh = (ALMANAC_H * ui_state.scale) as i32;
        let rc = work_area_rect();
        let pos_x = rc.left + ((rc.right - rc.left) - ww) / 2;
        let pos_y = rc.top + ((rc.bottom - rc.top) - wh) / 2;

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
            scaled_bgra: Vec::new(),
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
        win.fb.scale_to_bgra_premul(scale, &mut win.scaled_bgra);

        let ww = (ALMANAC_W * scale) as i32;
        let wh = (ALMANAC_H * scale) as i32;
        win.dib.ensure_size(ww, wh);
        if win.dib.bits.is_null() {
            return;
        }

        unsafe {
            let len = (ww * wh * 4) as usize;
            if win.scaled_bgra.len() == len {
                ptr::copy_nonoverlapping(win.scaled_bgra.as_ptr(), win.dib.bits, len);
            }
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
                let rc = work_area_rect();
                win.pos_x = win.pos_x.clamp(rc.left, (rc.right - ww).max(rc.left));
                win.pos_y = win.pos_y.clamp(rc.top, (rc.bottom - wh).max(rc.top));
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
            let cmds = ui::apply_ui_action(&mut self.state, action);
            for cmd in cmds {
                self.sync.send(cmd);
            }
            if self.state.save.settings.always_on_top != prev_top {
                self.update_topmost();
            }
            if let Some(open_new_event) = open_almanac_mode {
                self.open_almanac(open_new_event);
            }
            self.sync_adaptive_timer();
            self.render_and_present();
            self.flush_save(false);
            return;
        }

        // Clicked outside task input -> unfocus input & start window drag!
        self.state.task_input_focused = false;
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut pt);
            SetCapture(self.hwnd);
        }
        self.dragging = true;
        self.drag_start_cursor = pt;
        self.drag_start_anchor = (self.anchor_right, self.anchor_bottom);
        self.sync_adaptive_timer();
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
                let is_week_no_modal = app
                    .almanac
                    .as_ref()
                    .map(|w| w.ui_state.modal.is_none() && w.ui_state.view == AlmanacView::Week)
                    .unwrap_or(false);
                if is_week_no_modal {
                    if let Some(win) = &mut app.almanac {
                        let _ = almanac_ui::apply_almanac_action(
                            &mut app.state,
                            &mut win.ui_state,
                            AlmanacAction::ScrollWeekHours(step),
                        );
                    }
                    app.render_and_present_almanac();
                }
            }
            0
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wparam as u32) {
                let changed = app
                    .almanac
                    .as_mut()
                    .map(|w| almanac_ui::handle_almanac_char(&mut w.ui_state, ch))
                    .unwrap_or(false);
                if changed {
                    app.render_and_present_almanac();
                }
            }
            0
        }
        WM_KEYDOWN => {
            let vk = wparam as u16;
            if vk == VK_BACK {
                let changed = app
                    .almanac
                    .as_mut()
                    .map(|w| almanac_ui::handle_almanac_backspace(&mut w.ui_state))
                    .unwrap_or(false);
                if changed {
                    app.render_and_present_almanac();
                }
            } else if vk == VK_TAB {
                let changed = app
                    .almanac
                    .as_mut()
                    .map(|w| almanac_ui::handle_almanac_tab(&mut w.ui_state))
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
            } else if vk == VK_LEFT || vk == VK_RIGHT {
                let no_modal = app
                    .almanac
                    .as_ref()
                    .map(|w| w.ui_state.modal.is_none())
                    .unwrap_or(false);
                if no_modal {
                    let delta = if vk == VK_LEFT { -1 } else { 1 };
                    if let Some(win) = &mut app.almanac {
                        let _ = almanac_ui::apply_almanac_action(
                            &mut app.state,
                            &mut win.ui_state,
                            AlmanacAction::StepPeriod(delta),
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
            let dt = now.duration_since(app.last_tick).as_secs_f64();
            app.last_tick = now;

            // Dismiss Peek Mode hover cleanly once cursor leaves the widget bounding box
            if app.state.hovered && !app.dragging && !app.cursor_in_window_bounds() {
                app.state.hovered = false;
                app.tracking_mouse = false;
            }

            let _ = app.drain_sync_events();
            app.state.tick(dt);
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
                app.anchor_right = app.drag_start_anchor.0 + (pt.x - app.drag_start_cursor.x);
                app.anchor_bottom = app.drag_start_anchor.1 + (pt.y - app.drag_start_cursor.y);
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
            if !app.state.hovered {
                app.state.hovered = true;
                app.sync_adaptive_timer();
                app.render_and_present();
            }
            0
        }
        WM_MOUSELEAVE => {
            app.tracking_mouse = false;
            // With WS_EX_LAYERED per-pixel alpha, moving over transparent sky triggers WM_MOUSELEAVE.
            // Keep Peek Mode toolbar visible while cursor stays inside the widget box so the user
            // can reach and click the floating Start/Pause & Maximize buttons cleanly!
            if app.state.hovered && !app.cursor_in_window_bounds() {
                app.state.hovered = false;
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
                app.dragging = false;
                ReleaseCapture();
                app.sync_adaptive_timer();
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
            TrayHandle::show_context_menu(hwnd, app.state.locale, app.state.save.settings.scale);
            0
        }
        WM_CHAR => {
            if app.state.ui_mode == UiMode::Expanded && app.state.task_input_focused {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if ch.is_ascii() && !ch.is_ascii_control() && app.state.task_input.len() < 42 {
                        app.state.task_input.push(ch);
                        app.render_and_present();
                    }
                }
            }
            0
        }
        WM_KEYDOWN => {
            if app.state.ui_mode == UiMode::Expanded && app.state.task_input_focused {
                let vk = wparam as u16;
                if vk == VK_BACK {
                    app.state.task_input.pop();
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
                IDM_TOGGLE_EXPAND => {
                    if app.state.hidden_to_tray {
                        app.toggle_hide_to_tray();
                    }
                    app.state.toggle_expand();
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
            app.sync_adaptive_timer();
            app.render_and_present();
            app.flush_save(false);
            0
        }
        WM_DESTROY => {
            app.close_almanac();
            app.flush_save(true);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn run_windows_app(
    state: GameState,
    assets: AssetBank,
    save_path: PathBuf,
    sync: SyncHandle,
) -> Result<(), String> {
    unsafe {
        let hinstance = GetModuleHandleW(ptr::null());
        let class_name = wide_null("CodockLayeredWidgetClass");

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: ptr::null_mut(),
        };

        if RegisterClassExW(&wc) == 0 {
            return Err("RegisterClassExW failed".to_string());
        }

        let almanac_class_name = wide_null(ALMANAC_CLASS_NAME);
        let almanac_wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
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
        let (anchor_right, anchor_bottom) = work_area_bottom_right();
        let s = state.save.settings.scale.clamp(1, 3) as i32;
        let init_w = (MIN_W as i32) * s;
        let init_h = (MIN_H as i32) * s;

        let hwnd = CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            anchor_right - init_w,
            anchor_bottom - init_h,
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

        let mut runtime = Box::new(AppRuntime {
            hinstance,
            hwnd,
            state,
            assets,
            save_path,
            sync,
            fb: Framebuffer::new(MIN_W, MIN_H),
            scaled_bgra: Vec::new(),
            dib: DibSurface::new(),
            hits: Vec::with_capacity(64),
            almanac: None,
            anchor_right,
            anchor_bottom,
            dragging: false,
            drag_start_cursor: POINT { x: 0, y: 0 },
            drag_start_anchor: (anchor_right, anchor_bottom),
            tracking_mouse: false,
            current_timer_ms: 66,
            last_tick: Instant::now(),
            last_save: Instant::now(),
            _tray: Some(tray),
        });

        let raw_ptr: *mut AppRuntime = &mut *runtime;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);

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
