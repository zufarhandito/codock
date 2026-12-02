//! Pure-Rust Windows Startup (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`) helper.
//!
//! Zero external crates — links directly against `advapi32.dll` on Windows and only
//! modifies the current user's HKCU Run key (never requires admin privileges).

use std::path::Path;

pub const RUN_VALUE_NAME: &str = "Codock";

/// Format the quoted command string stored in the Windows Run registry key.
pub fn format_startup_command(exe_path: &Path) -> String {
    format!("\"{}\"", exe_path.display())
}

#[cfg(windows)]
mod win_reg {
    use super::{format_startup_command, RUN_VALUE_NAME};
    use std::ffi::c_void;
    use std::ptr;

    type HKEY = *mut c_void;
    const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
    const KEY_READ: u32 = 0x0002_0019;
    const KEY_SET_VALUE: u32 = 0x0000_0002;
    const REG_SZ: u32 = 1;
    const ERROR_SUCCESS: i32 = 0;
    const ERROR_FILE_NOT_FOUND: i32 = 2;

    const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: HKEY,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut HKEY,
        ) -> i32;
        fn RegQueryValueExW(
            hkey: HKEY,
            lp_value_name: *const u16,
            lp_reserved: *const u32,
            lp_type: *mut u32,
            lp_data: *mut u8,
            lpcb_data: *mut u32,
        ) -> i32;
        fn RegSetValueExW(
            hkey: HKEY,
            lp_value_name: *const u16,
            reserved: u32,
            dw_type: u32,
            lp_data: *const u8,
            cb_data: u32,
        ) -> i32;
        fn RegDeleteValueW(hkey: HKEY, lp_value_name: *const u16) -> i32;
        fn RegCloseKey(hkey: HKEY) -> i32;
    }

    fn wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn is_enabled() -> bool {
        let subkey = wide_null(RUN_SUBKEY);
        let val_name = wide_null(RUN_VALUE_NAME);
        let mut hkey: HKEY = ptr::null_mut();
        let opened = unsafe {
            RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey)
        };
        if opened != ERROR_SUCCESS || hkey.is_null() {
            return false;
        }
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let res = unsafe {
            RegQueryValueExW(
                hkey,
                val_name.as_ptr(),
                ptr::null(),
                &mut ty,
                ptr::null_mut(),
                &mut size,
            )
        };
        unsafe {
            RegCloseKey(hkey);
        }
        res == ERROR_SUCCESS && ty == REG_SZ && size >= 4
    }

    pub fn set_enabled(enabled: bool) -> Result<(), String> {
        let subkey = wide_null(RUN_SUBKEY);
        let val_name = wide_null(RUN_VALUE_NAME);
        let mut hkey: HKEY = ptr::null_mut();
        let opened = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            )
        };
        if opened != ERROR_SUCCESS || hkey.is_null() {
            return Err(format!("RegOpenKeyExW failed ({opened})"));
        }
        let res = if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let cmd = format_startup_command(&exe);
            let wide = wide_null(&cmd);
            let byte_len = (wide.len() * 2) as u32;
            unsafe {
                RegSetValueExW(
                    hkey,
                    val_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr() as *const u8,
                    byte_len,
                )
            }
        } else {
            let del = unsafe { RegDeleteValueW(hkey, val_name.as_ptr()) };
            if del == ERROR_FILE_NOT_FOUND {
                ERROR_SUCCESS
            } else {
                del
            }
        };
        unsafe {
            RegCloseKey(hkey);
        }
        if res == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!("Registry startup update failed ({res})"))
        }
    }
}

pub fn is_startup_enabled() -> bool {
    #[cfg(windows)]
    {
        win_reg::is_enabled()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn set_startup_enabled(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        win_reg::set_enabled(enabled)
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}
