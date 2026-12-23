use crate::storage::atomic_write;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NetworkRecoveryState {
    pub proxy_modified: bool,
    pub prev_proxy_enable: u32,
    pub prev_proxy_server: Option<String>,
    pub prev_proxy_override: Option<String>,
    pub kill_switch_armed: bool,
    pub tun_was_active: bool,
}

impl NetworkRecoveryState {
    pub fn load(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn save(&self, path: &Path) {
        if let Ok(bytes) = serde_json::to_vec_pretty(self) {
            let _ = atomic_write(path, &bytes);
        }
    }

    pub fn clear(path: &Path) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(windows)]
mod win_proxy {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Networking::WinInet::{
        InternetSetOptionW, INTERNET_OPTION_REFRESH, INTERNET_OPTION_SETTINGS_CHANGED,
    };
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
        HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_DWORD, REG_SZ,
    };

    const SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn read_dword(hkey: HKEY, name: &str) -> u32 {
        let w = to_wide(name);
        let mut val: u32 = 0;
        let mut sz: u32 = 4;
        let mut ty: u32 = 0;
        let st = unsafe {
            RegQueryValueExW(
                hkey,
                w.as_ptr(),
                std::ptr::null_mut(),
                &mut ty,
                &mut val as *mut u32 as *mut u8,
                &mut sz,
            )
        };
        if st == 0 { val } else { 0 }
    }

    fn read_string(hkey: HKEY, name: &str) -> Option<String> {
        let w = to_wide(name);
        let mut sz: u32 = 0;
        let mut ty: u32 = 0;
        let st = unsafe {
            RegQueryValueExW(
                hkey,
                w.as_ptr(),
                std::ptr::null_mut(),
                &mut ty,
                std::ptr::null_mut(),
                &mut sz,
            )
        };
        if st != 0 || sz < 2 {
            return None;
        }
        let mut buf = vec![0u16; (sz as usize) / 2];
        let st2 = unsafe {
            RegQueryValueExW(
                hkey,
                w.as_ptr(),
                std::ptr::null_mut(),
                &mut ty,
                buf.as_mut_ptr() as *mut u8,
                &mut sz,
            )
        };
        if st2 != 0 {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]))
    }

    pub fn snapshot_current() -> Result<(u32, Option<String>, Option<String>), String> {
        let sk = to_wide(SUBKEY);
        let mut hkey: HKEY = std::ptr::null_mut();
        let st = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sk.as_ptr(), 0, KEY_READ, &mut hkey) };
        if st != 0 {
            return Err(format!("Cannot read Windows Internet Settings (code {st})"));
        }
        let enabled = read_dword(hkey, "ProxyEnable");
        let server = read_string(hkey, "ProxyServer");
        let override_str = read_string(hkey, "ProxyOverride");
        unsafe { RegCloseKey(hkey) };
        Ok((enabled, server, override_str))
    }

    pub fn apply(enable: u32, server: Option<&str>, bypass: Option<&str>) -> Result<(), String> {
        let sk = to_wide(SUBKEY);
        let mut hkey: HKEY = std::ptr::null_mut();
        let st = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                sk.as_ptr(),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            )
        };
        if st != 0 {
            return Err(format!("Cannot open Windows Internet Settings for write (code {st})"));
        }

        let k_enable = to_wide("ProxyEnable");
        let k_server = to_wide("ProxyServer");
        let k_override = to_wide("ProxyOverride");

        unsafe {
            let st1 = RegSetValueExW(
                hkey,
                k_enable.as_ptr(),
                0,
                REG_DWORD,
                &enable as *const u32 as *const u8,
                4,
            );
            if st1 != 0 {
                RegCloseKey(hkey);
                return Err(format!("Failed setting ProxyEnable (code {st1})"));
            }

            if let Some(s) = server {
                let ws = to_wide(s);
                let _ = RegSetValueExW(
                    hkey,
                    k_server.as_ptr(),
                    0,
                    REG_SZ,
                    ws.as_ptr() as *const u8,
                    (ws.len() * 2) as u32,
                );
            } else {
                let _ = RegDeleteValueW(hkey, k_server.as_ptr());
            }

            if let Some(b) = bypass {
                let wb = to_wide(b);
                let _ = RegSetValueExW(
                    hkey,
                    k_override.as_ptr(),
                    0,
                    REG_SZ,
                    wb.as_ptr() as *const u8,
                    (wb.len() * 2) as u32,
                );
            } else {
                let _ = RegDeleteValueW(hkey, k_override.as_ptr());
            }

            RegCloseKey(hkey);

            // Notify Windows WinINet / Chromium / Edge / system apps immediately
            InternetSetOptionW(
                std::ptr::null_mut(),
                INTERNET_OPTION_SETTINGS_CHANGED,
                std::ptr::null_mut(),
                0,
            );
            InternetSetOptionW(
                std::ptr::null_mut(),
                INTERNET_OPTION_REFRESH,
                std::ptr::null_mut(),
                0,
            );
        }
        Ok(())
    }
}

pub fn enable_system_proxy(
    recovery_path: &Path,
    http_host: &str,
    http_port: u16,
    bypass: &str,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        // Only capture original Windows proxy state if we haven't already modified it
        let mut rec = NetworkRecoveryState::load(recovery_path).unwrap_or_default();
        if !rec.proxy_modified {
            let (en, srv, ovr) = win_proxy::snapshot_current()?;
            // Guard against capturing our own stale local port
            let is_stale_self = srv
                .as_deref()
                .map(|s| s.contains(&format!("127.0.0.1:{http_port}")))
                .unwrap_or(false);
            if !is_stale_self {
                rec.prev_proxy_enable = en;
                rec.prev_proxy_server = srv;
                rec.prev_proxy_override = ovr;
            }
            rec.proxy_modified = true;
            rec.save(recovery_path);
        }
        let proxy_addr = format!("{http_host}:{http_port}");
        win_proxy::apply(1, Some(&proxy_addr), Some(bypass))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (recovery_path, http_host, http_port, bypass);
        Ok(())
    }
}

pub fn restore_system_proxy(recovery_path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        if let Some(mut rec) = NetworkRecoveryState::load(recovery_path) {
            if rec.proxy_modified {
                win_proxy::apply(
                    rec.prev_proxy_enable,
                    rec.prev_proxy_server.as_deref(),
                    rec.prev_proxy_override.as_deref(),
                )?;
                rec.proxy_modified = false;
                if !rec.kill_switch_armed && !rec.tun_was_active {
                    NetworkRecoveryState::clear(recovery_path);
                } else {
                    rec.save(recovery_path);
                }
                return Ok(());
            }
        }
        // Safe fallback: if current proxy points to localhost Hunnter port, turn it off
        if let Ok((en, srv, ovr)) = win_proxy::snapshot_current() {
            if en == 1 {
                if let Some(ref s) = srv {
                    if s.starts_with("127.0.0.1:108") || s.starts_with("http=127.0.0.1:108") {
                        win_proxy::apply(0, None, ovr.as_deref())?;
                    }
                }
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = recovery_path;
        Ok(())
    }
}
