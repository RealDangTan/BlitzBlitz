//! Khóa API và mã truy cập, cất trong kho mật khẩu của Windows (Credential Manager), Keychain của macOS hay kho của
//! Linux; trên Android thì mã hóa bằng Android Keystore (`Vault.kt`). Không cất cạnh dữ liệu của app, để không lọt vào bản sao lưu hay lên cloud.

use blitz_core::t;
use blitz_core::wire::Oops;

/// Bản thử có dữ liệu riêng thì cũng có khóa riêng.
fn place(name: &str) -> String {
    let app = if crate::sandbox().is_some() { "BlitzBlitz (thử)" } else { "BlitzBlitz" };
    format!("{app}/{name}")
}

/// Thứ dán vào từ trang web hay kèm dấu cách và dấu xuống dòng. Khóa thật chỉ gồm chữ cái ASCII, số và dấu.
pub fn tidy(secret: &str) -> Result<&str, Oops> {
    let secret = secret.trim();
    if secret.chars().all(|c| c.is_ascii_graphic() || c == ' ') && secret.len() <= 2_000 {
        Ok(secret)
    } else {
        Err(Oops(t!("Khóa này có chữ lạ, có thể bạn chép dư. Bạn chép lại rồi dán nhé.").into()))
    }
}

#[cfg(windows)]
mod os {
    use super::*;
    use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
    use windows_sys::Win32::Security::Credentials::{
        CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW, CredWriteW,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    pub fn get(name: &str) -> Option<String> {
        let name = wide(&place(name));
        let mut found: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: `name` kết thúc bằng 0 và sống hết lời gọi. Khi trả về khác 0 thì `found` trỏ tới một bản ghi hợp lệ,
        // chỉ được đọc trước khi trả lại bằng `CredFree`.
        unsafe {
            if CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut found) == 0 {
                return None;
            }
            let one = &*found;
            let bytes = match one.CredentialBlob.is_null() {
                true => vec![],
                false => std::slice::from_raw_parts(one.CredentialBlob, one.CredentialBlobSize as usize).to_vec(),
            };
            CredFree(found.cast());
            String::from_utf8(bytes).ok().filter(|s| !s.is_empty())
        }
    }

    pub fn set(name: &str, secret: Option<&str>) -> Result<(), Oops> {
        let mut name = wide(&place(name));
        // SAFETY: mọi con trỏ trong `one` trỏ vào `name`, `user` và `bytes`, đều sống hết lời gọi; Windows chép lại chúng.
        let done = unsafe {
            match secret.filter(|s| !s.is_empty()) {
                None => CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) != 0 || GetLastError() == ERROR_NOT_FOUND,
                Some(secret) => {
                    let mut user = wide("BlitzBlitz");
                    let mut bytes = secret.as_bytes().to_vec();
                    let one = CREDENTIALW {
                        Type: CRED_TYPE_GENERIC,
                        TargetName: name.as_mut_ptr(),
                        CredentialBlobSize: bytes.len() as u32,
                        CredentialBlob: bytes.as_mut_ptr(),
                        Persist: CRED_PERSIST_LOCAL_MACHINE,
                        UserName: user.as_mut_ptr(),
                        ..Default::default()
                    };
                    CredWriteW(&one, 0) != 0
                }
            }
        };
        done.then_some(()).ok_or_else(|| Oops(t!("Windows không cất được khóa này. Bạn thử lại nhé.").into()))
    }
}

/// Hai hàm này đợi luồng chính của Android trả lời, nên đừng gọi chúng từ chính luồng đó.
#[cfg(target_os = "android")]
mod os {
    use super::*;
    use crate::phone;

    pub fn get(name: &str) -> Option<String> {
        phone::secret(&place(name)).inspect_err(|e| eprintln!("đọc khóa: {e}")).ok().flatten()
    }

    pub fn set(name: &str, secret: Option<&str>) -> Result<(), Oops> {
        phone::keep_secret(&place(name), secret.unwrap_or_default()).map_err(|e| {
            eprintln!("cất khóa: {e}");
            Oops(t!("Android không cất được khóa này. Bạn thử lại nhé.").into())
        })
    }
}

/// Keychain trên macOS, Secret Service (GNOME Keyring, KWallet) trên Linux.
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod os {
    use super::*;
    use keyring::{Entry, Error};

    fn entry(name: &str) -> Result<Entry, Error> {
        Entry::new("BlitzBlitz", &place(name))
    }

    pub fn get(name: &str) -> Option<String> {
        match entry(name).and_then(|e| e.get_password()) {
            Ok(secret) => Some(secret).filter(|s| !s.is_empty()),
            Err(Error::NoEntry) => None,
            Err(e) => {
                eprintln!("đọc khóa: {e}");
                None
            }
        }
    }

    pub fn set(name: &str, secret: Option<&str>) -> Result<(), Oops> {
        let done = entry(name).and_then(|e| match secret.filter(|s| !s.is_empty()) {
            Some(secret) => e.set_password(secret),
            None => match e.delete_credential() {
                Err(Error::NoEntry) => Ok(()),
                other => other,
            },
        });
        done.map_err(|e| {
            eprintln!("cất khóa: {e}");
            Oops(t!("Kho mật khẩu của máy không cất được khóa này. Bạn mở khóa kho đó rồi thử lại nhé.").into())
        })
    }
}

pub use os::{get, set};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_key_is_trimmed_and_odd_letters_are_refused() {
        assert_eq!(tidy("  sk-or-v1-abc\r\n"), Ok("sk-or-v1-abc"));
        assert!(tidy("sk-ổ").is_err() && tidy("sk\n1").is_err());
    }

    #[cfg(windows)]
    #[test]
    fn a_secret_is_kept_replaced_and_removed() {
        let name = format!("bài thử {}", std::process::id());
        assert_eq!(get(&name), None);
        set(&name, Some("một")).unwrap();
        set(&name, Some("hai")).unwrap();
        assert_eq!(get(&name).as_deref(), Some("hai"));
        set(&name, None).unwrap();
        set(&name, None).unwrap();
        assert_eq!(get(&name), None);
    }
}
