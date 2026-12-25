//! Per-user Windows autostart registration via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
//!
//! Requires no admin privileges, extra crates, or background services.

use std::path::Path;

#[cfg(windows)]
const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const VALUE_NAME: &str = "GhostTV";

/// Formats and validates the quoted executable path written to the Run registry key.
pub fn format_autostart_command(exe_path: &Path) -> Result<String, String> {
    let raw = exe_path.to_string_lossy();
    let clean = raw.strip_prefix(r"\\?\").unwrap_or(&raw).trim();
    if clean.is_empty() {
        return Err("无法解析当前程序路径。".into());
    }
    if clean
        .bytes()
        .any(|b| b < 0x20 || b == 0x7F || b == b'"')
    {
        return Err("当前程序路径包含非法字符，无法写入开机自启。".into());
    }
    Ok(format!("\"{clean}\""))
}

pub fn is_enabled() -> bool {
    #[cfg(windows)]
    {
        windows_impl::is_value_present_in(RUN_SUBKEY, VALUE_NAME)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn set_enabled(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        if enabled {
            let exe = std::env::current_exe()
                .map_err(|_| "获取当前程序路径失败，无法开启开机自启。".to_string())?;
            let command = format_autostart_command(&exe)?;
            windows_impl::set_value_in(RUN_SUBKEY, VALUE_NAME, Some(&command))
        } else {
            windows_impl::set_value_in(RUN_SUBKEY, VALUE_NAME, None)
        }
    }
    #[cfg(not(windows))]
    {
        if enabled {
            Err("当前平台暂不支持开机自启。".into())
        } else {
            Ok(())
        }
    }
}

#[cfg(windows)]
mod windows_impl {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
        RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_EXPAND_SZ,
        REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE,
    };

    fn to_wide_null(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn to_wide_bytes(value: &str) -> Vec<u8> {
        let wide = to_wide_null(value);
        let mut bytes = Vec::with_capacity(wide.len() * 2);
        for unit in wide {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    pub(crate) fn is_value_present_in(subkey: &str, name: &str) -> bool {
        let subkey_wide = to_wide_null(subkey);
        let name_wide = to_wide_null(name);
        let mut hkey = HKEY::default();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR::from_raw(subkey_wide.as_ptr()),
                None,
                KEY_READ,
                &mut hkey,
            )
        };
        if status != ERROR_SUCCESS {
            return false;
        }

        let mut value_type = REG_VALUE_TYPE::default();
        let mut data_len: u32 = 0;
        let query_status = unsafe {
            RegQueryValueExW(
                hkey,
                PCWSTR::from_raw(name_wide.as_ptr()),
                None,
                Some(&mut value_type),
                None,
                Some(&mut data_len),
            )
        };
        unsafe {
            let _ = RegCloseKey(hkey);
        }

        query_status == ERROR_SUCCESS
            && (value_type == REG_SZ || value_type == REG_EXPAND_SZ)
            && data_len >= 4
    }

    pub(crate) fn set_value_in(
        subkey: &str,
        name: &str,
        value: Option<&str>,
    ) -> Result<(), String> {
        let subkey_wide = to_wide_null(subkey);
        let name_wide = to_wide_null(name);
        let mut hkey = HKEY::default();
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR::from_raw(subkey_wide.as_ptr()),
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut hkey,
                None,
            )
        };
        if status != ERROR_SUCCESS {
            return Err("写入当前用户启动项失败，请检查系统策略或注册表权限。".into());
        }

        let result = match value {
            Some(data) => {
                let bytes = to_wide_bytes(data);
                let set_status = unsafe {
                    RegSetValueExW(
                        hkey,
                        PCWSTR::from_raw(name_wide.as_ptr()),
                        None,
                        REG_SZ,
                        Some(bytes.as_slice()),
                    )
                };
                if set_status == ERROR_SUCCESS {
                    Ok(())
                } else {
                    Err("保存开机自启注册表项失败，请检查系统权限。".into())
                }
            }
            None => {
                let del_status =
                    unsafe { RegDeleteValueW(hkey, PCWSTR::from_raw(name_wide.as_ptr())) };
                if del_status == ERROR_SUCCESS || del_status == ERROR_FILE_NOT_FOUND {
                    Ok(())
                } else {
                    Err("移除开机自启注册表项失败，请检查系统权限。".into())
                }
            }
        };

        unsafe {
            let _ = RegCloseKey(hkey);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_validates_autostart_command() {
        assert_eq!(
            format_autostart_command(Path::new(r"C:\Program Files\GhostTV\ghost-tv.exe"))
                .expect("valid exe path"),
            r#""C:\Program Files\GhostTV\ghost-tv.exe""#
        );
        assert_eq!(
            format_autostart_command(Path::new(r"\\?\C:\Tools\ghost-tv.exe"))
                .expect("strip verbatim prefix"),
            r#""C:\Tools\ghost-tv.exe""#
        );
        assert!(format_autostart_command(Path::new("")).is_err());
        assert!(format_autostart_command(Path::new("   ")).is_err());
        assert!(format_autostart_command(Path::new(r#"C:\bad"path\ghost-tv.exe"#)).is_err());
        assert!(format_autostart_command(Path::new("C:\\bad\npath\\ghost-tv.exe")).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn round_trips_registry_value_in_temp_subkey() {
        use windows::core::PCWSTR;
        use windows::Win32::System::Registry::{RegDeleteKeyW, HKEY_CURRENT_USER};

        let subkey = format!(r"Software\GhostTV_AutostartTest_{}", std::process::id());
        struct Cleanup(String);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let wide: Vec<u16> = self.0.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe {
                    let _ = RegDeleteKeyW(HKEY_CURRENT_USER, PCWSTR::from_raw(wide.as_ptr()));
                }
            }
        }
        let _cleanup = Cleanup(subkey.clone());

        assert!(!windows_impl::is_value_present_in(&subkey, "GhostTV"));
        windows_impl::set_value_in(&subkey, "GhostTV", Some(r#""C:\GhostTV\ghost-tv.exe""#))
            .expect("write test value");
        assert!(windows_impl::is_value_present_in(&subkey, "GhostTV"));

        windows_impl::set_value_in(&subkey, "GhostTV", Some("")).expect("write empty value");
        assert!(!windows_impl::is_value_present_in(&subkey, "GhostTV"));

        windows_impl::set_value_in(&subkey, "GhostTV", None).expect("delete test value");
        assert!(!windows_impl::is_value_present_in(&subkey, "GhostTV"));

        // Deleting an already-absent value must remain idempotent.
        windows_impl::set_value_in(&subkey, "GhostTV", None).expect("idempotent delete");
    }
}
