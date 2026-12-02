#![cfg(windows)]

use crate::assets::sprite::SpriteSheet;
use crate::audio::{AudioPreset, MusicStation};
use crate::core::i18n::{self, Locale};
use std::ptr;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, GetDC, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos,
    SetForegroundWindow, TrackPopupMenu, HICON, ICONINFO, MF_CHECKED, MF_POPUP, MF_SEPARATOR,
    MF_STRING, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP,
};

pub const WM_TRAY_ICON: u32 = WM_APP + 1;
pub const TRAY_UID: u32 = 1001;

pub const IDM_TOGGLE_FOCUS: usize = 2001;
pub const IDM_TOGGLE_EXPAND: usize = 2002;
pub const IDM_TOGGLE_HIDE: usize = 2003;
pub const IDM_SCALE_1X: usize = 2004;
pub const IDM_SCALE_2X: usize = 2005;
pub const IDM_SCALE_3X: usize = 2006;
pub const IDM_RESET_POS: usize = 2007;
pub const IDM_QUIT: usize = 2008;
pub const IDM_TOGGLE_NOTCH: usize = 2009;
pub const IDM_TOGGLE_AUDIO: usize = 2010;
pub const IDM_QUICK_TASKS: usize = 2011;
pub const IDM_QUICK_AGENDA: usize = 2012;
pub const IDM_QUICK_AUDIO: usize = 2013;
pub const IDM_MUSIC_LOFI: usize = 2020;
pub const IDM_MUSIC_PIANO: usize = 2021;
pub const IDM_MUSIC_BIOME: usize = 2022;
pub const IDM_MUSIC_8BIT: usize = 2023;
pub const IDM_MUSIC_OFF: usize = 2024;
pub const IDM_PRESET_LOFI: usize = 2030;
pub const IDM_PRESET_WORK: usize = 2031;
pub const IDM_PRESET_CAMP: usize = 2032;
pub const IDM_PRESET_ZEN: usize = 2033;
pub const IDM_TOGGLE_STARTUP: usize = 2040;

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Convert a 16x16 pixel art SpriteSheet directly into a crisp native Win32 HICON.
pub fn create_hicon_from_sprite(sprite: &SpriteSheet) -> HICON {
    unsafe {
        let w = 16i32;
        let h = 16i32;
        let hdc = GetDC(ptr::null_mut());
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down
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
        let hbm_color = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        ReleaseDC(ptr::null_mut(), hdc);

        if hbm_color.is_null() || bits.is_null() {
            return ptr::null_mut();
        }

        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize);
        for y in 0..16u32 {
            for x in 0..16u32 {
                let sx = (x * sprite.frame_width) / 16;
                let sy = (y * sprite.frame_height) / 16;
                let rgba = sprite.pixel_in_frame(0, sx, sy);
                let i = ((y * 16 + x) * 4) as usize;
                dst[i] = rgba[2];
                dst[i + 1] = rgba[1];
                dst[i + 2] = rgba[0];
                dst[i + 3] = rgba[3];
            }
        }

        // Monochrome mask bitmap (0 = opaque, 1 = transparent — Windows honors 32bpp alpha)
        let mask_bytes = [0u8; 32];
        let hbm_mask = CreateBitmap(w, h, 1, 1, mask_bytes.as_ptr() as *const _);

        let ii = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let icon = CreateIconIndirect(&ii);
        DeleteObject(hbm_color as _);
        if !hbm_mask.is_null() {
            DeleteObject(hbm_mask as _);
        }
        icon
    }
}

pub struct TrayHandle {
    hwnd: HWND,
    icon: HICON,
    added: bool,
}

impl TrayHandle {
    pub fn add(hwnd: HWND, sprite: &SpriteSheet) -> Self {
        let icon = create_hicon_from_sprite(sprite);
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = TRAY_UID;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY_ICON;
        nid.hIcon = icon;
        let tip = wide_null("Codock - Cozy Riverbank Companion");
        let n = tip.len().min(nid.szTip.len());
        nid.szTip[..n].copy_from_slice(&tip[..n]);

        let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &nid) != 0 };
        Self {
            hwnd,
            icon,
            added: ok,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show_context_menu(
        hwnd: HWND,
        locale: Locale,
        current_scale: u32,
        notch_auto_hide: bool,
        sound_enabled: bool,
        music_station: MusicStation,
        active_preset: Option<AudioPreset>,
        launch_on_startup: bool,
    ) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            let s = i18n::strings(locale);
            let id = matches!(locale, Locale::Id);

            let add_item = |target, item_id: usize, text: &str, checked: bool| {
                let w = wide_null(text);
                let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
                AppendMenuW(target, flags, item_id, w.as_ptr());
            };

            add_item(menu, IDM_TOGGLE_FOCUS, s.tray_start_pause, false);
            add_item(
                menu,
                IDM_QUICK_TASKS,
                if id { "Tugas Cepat (Alt+Shift+T)" } else { "Quick Tasks (Alt+Shift+T)" },
                false,
            );
            add_item(
                menu,
                IDM_QUICK_AGENDA,
                if id { "Agenda & Almanak (Alt+Shift+C)" } else { "Quick Agenda (Alt+Shift+C)" },
                false,
            );
            add_item(
                menu,
                IDM_QUICK_AUDIO,
                if id { "Studio Lo-Fi (Alt+Shift+L)" } else { "Lo-Fi Studio (Alt+Shift+L)" },
                false,
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

            // Submenu: Quick Music Stations & 1-Click Presets
            let music_menu = CreatePopupMenu();
            if !music_menu.is_null() {
                add_item(music_menu, IDM_MUSIC_LOFI, "Lo-Fi Beats (72 BPM)", music_station == MusicStation::LoFi);
                add_item(music_menu, IDM_MUSIC_PIANO, "Cozy Piano (No Drums)", music_station == MusicStation::Piano);
                add_item(music_menu, IDM_MUSIC_BIOME, "Biome Adaptive Radio", music_station == MusicStation::Biome);
                add_item(music_menu, IDM_MUSIC_8BIT, "8-Bit Lullaby", music_station == MusicStation::EightBit);
                add_item(music_menu, IDM_MUSIC_OFF, "Music OFF (Ambience Only)", music_station == MusicStation::Off);
                AppendMenuW(music_menu, MF_SEPARATOR, 0, ptr::null());
                add_item(music_menu, IDM_PRESET_LOFI, "Preset: Rainy Lo-Fi", active_preset == Some(AudioPreset::RainyLofi));
                add_item(music_menu, IDM_PRESET_WORK, "Preset: Deep Work", active_preset == Some(AudioPreset::DeepWork));
                add_item(music_menu, IDM_PRESET_CAMP, "Preset: Night Camp", active_preset == Some(AudioPreset::NightCamp));
                add_item(music_menu, IDM_PRESET_ZEN, "Preset: Zen Study", active_preset == Some(AudioPreset::ZenStudy));
                let sub_lbl = wide_null(if id { "Musik & Preset" } else { "Music & Presets" });
                AppendMenuW(menu, MF_POPUP, music_menu as usize, sub_lbl.as_ptr());
            }

            add_item(menu, IDM_TOGGLE_AUDIO, s.tray_audio, sound_enabled);
            add_item(menu, IDM_TOGGLE_EXPAND, s.tray_expand_min, false);
            add_item(menu, IDM_TOGGLE_NOTCH, "Notch Auto-Hide", notch_auto_hide);
            add_item(
                menu,
                IDM_TOGGLE_STARTUP,
                if id { "Buka Otomatis saat Windows Nyala" } else { "Launch on Windows Startup" },
                launch_on_startup,
            );
            add_item(menu, IDM_TOGGLE_HIDE, s.tray_hide_show, false);
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            add_item(menu, IDM_SCALE_1X, "Scale: 1x", current_scale == 1);
            add_item(menu, IDM_SCALE_2X, "Scale: 2x", current_scale == 2);
            add_item(menu, IDM_SCALE_3X, "Scale: 3x", current_scale == 3);
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            add_item(menu, IDM_RESET_POS, s.tray_reset_pos, false);
            add_item(menu, IDM_QUIT, s.tray_quit, false);

            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
            TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN,
                pt.x,
                pt.y,
                0,
                hwnd,
                ptr::null(),
            );
            DestroyMenu(menu);
        }
    }
}

impl Drop for TrayHandle {
    fn drop(&mut self) {
        unsafe {
            if self.added {
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = self.hwnd;
                nid.uID = TRAY_UID;
                Shell_NotifyIconW(NIM_DELETE, &nid);
            }
            if !self.icon.is_null() {
                DestroyIcon(self.icon);
            }
        }
    }
}
