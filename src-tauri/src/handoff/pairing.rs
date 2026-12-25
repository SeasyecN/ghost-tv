//! 256-bit OS-CSPRNG pairing token generation, private persistence, and key rotation.

use ghost_core::session::{hex_encode_lower, is_valid_handoff_token};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PairingFile {
    version: u32,
    token: String,
}

#[derive(Clone)]
pub struct HandoffAuth {
    token: Arc<Mutex<String>>,
}

impl HandoffAuth {
    pub fn new(initial_token: String) -> Self {
        Self {
            token: Arc::new(Mutex::new(initial_token)),
        }
    }

    pub fn token(&self) -> String {
        self.token
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn set_token(&self, next: String) {
        if let Ok(mut guard) = self.token.lock() {
            *guard = next;
        }
    }
}

/// Loads a persisted 256-bit pairing token, or generates and saves a fresh one if absent/invalid.
/// On Windows, re-applies the protected private DACL to pre-existing valid token files created by
/// older versions without breaking load on read-only paths.
pub fn load_or_create_pairing_token(token_path: &Path) -> std::io::Result<String> {
    if let Ok(raw) = fs::read_to_string(token_path) {
        if let Ok(parsed) = serde_json::from_str::<PairingFile>(&raw) {
            if is_valid_handoff_token(&parsed.token) {
                let token = parsed.token.trim().to_string();
                #[cfg(windows)]
                {
                    let _ = write_pairing_json(token_path, &token);
                }
                return Ok(token);
            }
        }
    }
    regenerate_pairing_token(token_path)
}

/// Generates a fresh 256-bit OS-CSPRNG pairing token and persists it to `token_path`.
pub fn regenerate_pairing_token(token_path: &Path) -> std::io::Result<String> {
    let token = generate_pairing_token()?;
    write_pairing_json(token_path, &token)?;
    Ok(token)
}

/// Writes the local extension pairing config (`pairing.json`) into the extracted extension folder.
pub fn write_extension_pairing_file(ext_dir: &Path, token: &str) -> std::io::Result<()> {
    if !is_valid_handoff_token(token) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid pairing token",
        ));
    }
    write_pairing_json(&ext_dir.join("pairing.json"), token.trim())
}

fn write_pairing_json(path: &Path, token: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let body = serde_json::to_string_pretty(&PairingFile {
        version: 1,
        token: token.to_string(),
    })
    .map_err(|_| std::io::Error::other("serialize pairing file failed"))?;

    let tmp_path = path.with_extension("json.tmp");
    write_private_file(&tmp_path, body.as_bytes())?;
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    Ok(())
}

#[cfg(unix)]
fn write_private_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(windows)]
fn current_user_sid_string() -> std::io::Result<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    let mut token = HANDLE::default();
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }
        .map_err(|_| std::io::Error::other("open process token failed"))?;

    let result = (|| -> std::io::Result<String> {
        let mut needed: u32 = 0;
        let _ = unsafe { GetTokenInformation(token, TokenUser, None, 0, &mut needed) };
        if needed == 0 || needed > 64 * 1024 {
            return Err(std::io::Error::other("query token user size failed"));
        }

        let mut buf = vec![0u64; (needed as usize).div_ceil(8)];
        unsafe {
            GetTokenInformation(
                token,
                TokenUser,
                Some(buf.as_mut_ptr().cast()),
                needed,
                &mut needed,
            )
        }
        .map_err(|_| std::io::Error::other("get token user failed"))?;

        let user = unsafe { &*(buf.as_ptr() as *const TOKEN_USER) };
        let mut sid_pwstr = PWSTR::null();
        unsafe { ConvertSidToStringSidW(user.User.Sid, &mut sid_pwstr) }
            .map_err(|_| std::io::Error::other("convert sid to string failed"))?;

        let sid = unsafe { sid_pwstr.to_string() }
            .map_err(|_| std::io::Error::other("decode sid string failed"))?;
        unsafe {
            let _ = LocalFree(Some(HLOCAL(sid_pwstr.0.cast())));
        }
        Ok(sid)
    })();

    unsafe {
        let _ = CloseHandle(token);
    }
    result
}

#[cfg(windows)]
fn write_private_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::FromRawHandle;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, FILE_GENERIC_WRITE, FILE_SHARE_NONE,
    };

    let sid = current_user_sid_string()?;
    // Protected DACL: remove inherited broad access; grant full access only to current user,
    // SYSTEM, and built-in Administrators (browsers running as the same user can still read).
    let sddl = format!("D:P(A;;FA;;;{sid})(A;;FA;;;SY)(A;;FA;;;BA)");
    let sddl_wide: Vec<u16> = sddl.encode_utf16().chain(std::iter::once(0)).collect();
    let mut sd = PSECURITY_DESCRIPTOR::default();
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR::from_raw(sddl_wide.as_ptr()),
            SDDL_REVISION_1,
            &mut sd,
            None,
        )
    }
    .map_err(|_| std::io::Error::other("build protected security descriptor failed"))?;

    let sa = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: sd.0,
        bInheritHandle: false.into(),
    };
    let path_wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let handle_res = unsafe {
        CreateFileW(
            PCWSTR::from_raw(path_wide.as_ptr()),
            FILE_GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            Some(&sa),
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    };
    unsafe {
        let _ = LocalFree(Some(HLOCAL(sd.0)));
    }
    let handle = handle_res.map_err(|_| std::io::Error::other("create private file failed"))?;
    let mut file = unsafe { fs::File::from_raw_handle(handle.0) };
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(not(any(unix, windows)))]
fn write_private_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    fn read_file_dacl_sddl(path: &Path) -> String {
        use std::os::windows::ffi::OsStrExt;
        use windows::core::{PCWSTR, PWSTR};
        use windows::Win32::Foundation::{LocalFree, HLOCAL};
        use windows::Win32::Security::Authorization::{
            ConvertSecurityDescriptorToStringSecurityDescriptorW, SDDL_REVISION_1,
        };
        use windows::Win32::Security::{
            GetFileSecurityW, DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
        };

        let path_wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut needed: u32 = 0;
        let _ = unsafe {
            GetFileSecurityW(
                PCWSTR::from_raw(path_wide.as_ptr()),
                DACL_SECURITY_INFORMATION.0,
                None,
                0,
                &mut needed,
            )
        };
        assert!(needed > 0);
        let mut buf = vec![0u8; needed as usize];
        let ok = unsafe {
            GetFileSecurityW(
                PCWSTR::from_raw(path_wide.as_ptr()),
                DACL_SECURITY_INFORMATION.0,
                Some(PSECURITY_DESCRIPTOR(buf.as_mut_ptr().cast())),
                needed,
                &mut needed,
            )
        };
        assert!(ok.as_bool());
        let mut sddl_pwstr = PWSTR::null();
        unsafe {
            ConvertSecurityDescriptorToStringSecurityDescriptorW(
                PSECURITY_DESCRIPTOR(buf.as_mut_ptr().cast()),
                SDDL_REVISION_1,
                DACL_SECURITY_INFORMATION,
                &mut sddl_pwstr,
                None,
            )
        }
        .expect("convert sd to sddl");
        let sddl = unsafe { sddl_pwstr.to_string() }.expect("sddl utf16");
        unsafe {
            let _ = LocalFree(Some(HLOCAL(sddl_pwstr.0.cast())));
        }
        sddl
    }

    fn assert_protected_private_dacl_sddl(sddl: &str, user_sid: &str) {
        let Some(body) = sddl.strip_prefix("D:P(").and_then(|s| s.strip_suffix(')')) else {
            panic!("expected protected DACL SDDL, got {sddl}");
        };
        let mut saw_user = false;
        let mut saw_sy = false;
        let mut saw_ba = false;
        let is_builtin_admin = user_sid.ends_with("-500");

        for ace in body.split(")(") {
            let fields: Vec<&str> = ace.split(';').collect();
            assert_eq!(fields.len(), 6, "unexpected ACE format in {sddl}");
            assert_eq!(fields[0], "A", "expected allow ACE only in {sddl}");
            let trustee = fields[5];
            if trustee == user_sid || (is_builtin_admin && trustee == "LA") {
                saw_user = true;
            } else if trustee == "SY" || trustee == "S-1-5-18" {
                saw_sy = true;
            } else if trustee == "BA" || trustee == "S-1-5-32-544" {
                saw_ba = true;
            } else {
                panic!("unexpected trustee '{trustee}' in {sddl}");
            }
        }

        assert!(saw_user, "missing user SID ({user_sid}) in {sddl}");
        assert!(saw_sy, "missing SYSTEM ACE in {sddl}");
        assert!(saw_ba, "missing Administrators ACE in {sddl}");
    }

    #[test]
    fn windows_pairing_file_uses_protected_private_dacl() {
        let dir = std::env::temp_dir().join(format!("ghosttv-acl-test-{}", std::process::id()));
        let path = dir.join("handoff-pairing.json");
        let _ = fs::remove_dir_all(&dir);

        let token = regenerate_pairing_token(&path).expect("write pairing token");
        assert_eq!(token.len(), 64);

        let user_sid = current_user_sid_string().expect("current user sid");
        let sddl = read_file_dacl_sddl(&path);
        assert_protected_private_dacl_sddl(&sddl, &user_sid);

        // GitHub Actions `windows-latest` runs as built-in Administrator (RID -500),
        // which Windows SDDL compresses to the `LA` alias.
        assert_protected_private_dacl_sddl(
            "D:P(A;;FA;;;LA)(A;;FA;;;SY)(A;;FA;;;BA)",
            "S-1-5-21-1234567890-1234567890-1234567890-500",
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn upgrades_preexisting_pairing_file_acl_while_preserving_token() {
        let dir = std::env::temp_dir().join(format!(
            "ghosttv-acl-upgrade-test-{}",
            std::process::id()
        ));
        let path = dir.join("handoff-pairing.json");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");

        let legacy_token = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        fs::write(
            &path,
            format!(r#"{{"version":1,"token":"{legacy_token}"}}"#),
        )
        .expect("write legacy file with inherited ACL");

        let loaded = load_or_create_pairing_token(&path).expect("load and upgrade ACL");
        assert_eq!(loaded, legacy_token);

        let user_sid = current_user_sid_string().expect("current user sid");
        let sddl = read_file_dacl_sddl(&path);
        assert_protected_private_dacl_sddl(&sddl, &user_sid);

        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(windows)]
fn generate_pairing_token() -> std::io::Result<String> {
    use windows::Win32::Security::Cryptography::{
        BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    };

    let mut bytes = [0u8; 32];
    let status = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if status.is_err() {
        return Err(std::io::Error::other("os csprng failed"));
    }
    Ok(hex_encode_lower(&bytes))
}

#[cfg(not(windows))]
fn generate_pairing_token() -> std::io::Result<String> {
    use std::io::Read;

    let mut bytes = [0u8; 32];
    let mut file = fs::File::open("/dev/urandom")?;
    file.read_exact(&mut bytes)?;
    Ok(hex_encode_lower(&bytes))
}
