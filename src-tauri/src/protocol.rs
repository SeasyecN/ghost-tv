//! Per-user `ghosttv://` custom URL protocol registration (no admin/UAC required).
//!
//! Writes `HKCU\Software\Classes\ghosttv` pointing to the running executable so both
//! NSIS installs and portable `.exe` binaries handle `ghosttv://play?...` deep links.

pub fn register_url_protocol() {
    #[cfg(windows)]
    {
        windows_impl::register();
    }
}

#[cfg(windows)]
mod windows_impl {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE,
        REG_OPTION_NON_VOLATILE, REG_SZ,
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

    fn write_string_values(subkey: &str, values: &[(Option<&str>, &str)]) {
        let subkey_wide = to_wide_null(subkey);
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
            return;
        }

        for (name, data) in values {
            let name_wide = name.map(to_wide_null);
            let name_ptr = match &name_wide {
                Some(buf) => PCWSTR::from_raw(buf.as_ptr()),
                None => PCWSTR::null(),
            };
            let data_bytes = to_wide_bytes(data);
            unsafe {
                let _ = RegSetValueExW(
                    hkey,
                    name_ptr,
                    None,
                    REG_SZ,
                    Some(data_bytes.as_slice()),
                );
            }
        }

        unsafe {
            let _ = RegCloseKey(hkey);
        }
    }

    pub fn register() {
        let Ok(exe_path) = std::env::current_exe() else {
            return;
        };
        let exe_lossy = exe_path.to_string_lossy();
        let clean_exe = exe_lossy.strip_prefix(r"\\?\").unwrap_or(&exe_lossy);

        let icon_value = format!("\"{clean_exe}\",0");
        let command_value = format!("\"{clean_exe}\" \"%1\"");

        write_string_values(
            r"Software\Classes\ghosttv",
            &[(None, "URL:GhostTV Protocol"), (Some("URL Protocol"), "")],
        );
        write_string_values(
            r"Software\Classes\ghosttv\DefaultIcon",
            &[(None, icon_value.as_str())],
        );
        write_string_values(
            r"Software\Classes\ghosttv\shell\open\command",
            &[(None, command_value.as_str())],
        );
    }
}
