//! Bản mới của app, lấy từ trang Release trên GitHub.
//!
//! Mỗi Release kèm `ban-moi.json`, do `scripts/release.mjs` viết và ký: số bản, có gì mới, và băm của từng file cài. App chỉ tin
//! file đó khi chữ ký khớp với [`KEY`], và chỉ nhận file cài đúng băm, nên ai chiếm được trang Release cũng không đưa được
//! chương trình lạ vào máy người dùng. Lý do ở docs/adr/0009.
//!
//! Module này không thuộc phần AI. Nó ở đây vì phần tải file lớn ([`crate::fetch`]) ở đây.

use crate::Stop;
use crate::fetch::{Item, Lost, Pace, fetch, is_whole};
use crate::net::agent;
use blitz_core::t;
use blitz_core::wire::{News, Oops};
use data_encoding::BASE64;
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Khóa công khai. Khóa ký nằm trên PC của người làm app. Đổi khóa này thì mọi app đã cài không nhận bản mới nữa.
const KEY: &str = "escZ78saM933LVi+lpT0yQcjTHLVHmG7wO3aefik2I8=";

const HOME: &str = "https://github.com/RealDangTan/BlitzBlitz/releases";
const LETTER: &str = "ban-moi.json";
const WAIT: Duration = Duration::from_secs(30);
/// Tin thật chưa tới 2 KB.
const MOST: u64 = 64 << 10;

/// Tên của máy này trong tin, và đuôi của file cài.
const SYSTEM: (&str, &str) = if cfg!(target_os = "android") {
    ("android", "apk")
} else if cfg!(target_os = "macos") {
    ("macos", "dmg")
} else if cfg!(target_os = "linux") {
    ("linux", "AppImage")
} else {
    ("windows", "exe")
};

#[derive(Deserialize)]
struct Sealed {
    /// JSON của [`Letter`], giữ nguyên từng chữ vì chữ ký tính trên đó.
    signed: String,
    sig: String,
}

#[derive(Deserialize)]
struct Letter {
    version: String,
    notes: Vec<News>,
    files: BTreeMap<String, Attached>,
}

#[derive(Deserialize)]
struct Attached {
    name: String,
    bytes: u64,
    sha256: String,
}

/// Một bản mới hơn bản đang chạy.
#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub notes: Vec<News>,
    /// Trang của bản này trên GitHub.
    pub page: String,
    item: Item,
}

/// Nơi hỏi: GitHub, hoặc một địa chỉ khác lúc thử. Chữ ký thì ở đâu cũng phải đúng.
#[derive(Clone, Debug, Default)]
pub struct Source {
    base: Option<String>,
}

impl Source {
    pub fn at(base: &str) -> Self {
        Self { base: Some(base.trim_end_matches('/').into()) }
    }

    /// Bản mới nhất, nếu nó mới hơn `now` và có file cho máy này.
    pub fn newer(&self, now: &str) -> Result<Option<Release>, Oops> {
        self.newer_by(now, KEY)
    }

    fn newer_by(&self, now: &str, key: &str) -> Result<Option<Release>, Oops> {
        let url = match &self.base {
            Some(base) => format!("{base}/{LETTER}"),
            None => format!("{HOME}/latest/download/{LETTER}"),
        };
        let text = read(&url).ok_or_else(|| Oops(t!("Chưa hỏi được có bản mới hay không. Bạn xem lại mạng rồi thử lại nhé.").into()))?;
        let letter = unseal(&text, key).ok_or_else(|| Oops(t!("Tin về bản mới không đúng chữ ký, nên app không nhận.").into()))?;
        let (Some(new), Some(old)) = (number(&letter.version), number(now)) else { return Ok(None) };
        let Some(file) = letter.files.get(SYSTEM.0).filter(|_| new > old) else { return Ok(None) };
        let page = format!("{HOME}/tag/v{}", letter.version);
        // Lấy theo đúng số bản, không theo "latest": có thể vừa có thêm bản nữa sau khi đọc tin này.
        let from = self.base.clone().unwrap_or_else(|| format!("{HOME}/download/v{}", letter.version));
        let item = Item { url: format!("{from}/{}", file.name), bytes: file.bytes, sha256: file.sha256.clone() };
        Ok(Some(Release { version: letter.version, notes: letter.notes, page, item }))
    }
}

impl Release {
    /// Chỗ của file cài trong `dir`. Số bản đã được soát là chỉ có chữ số và dấu chấm.
    pub fn file(&self, dir: &Path) -> PathBuf {
        dir.join(format!("BlitzBlitz-{}.{}", self.version, SYSTEM.1))
    }

    pub fn bytes(&self) -> u64 {
        self.item.bytes
    }

    /// File cài đã có đủ, và đúng băm.
    pub fn is_in(&self, dir: &Path) -> bool {
        is_whole(&self.item, &self.file(dir))
    }

    /// Tải file cài vào `dir`. Dở dang thì lần sau tải tiếp. `on_progress` nhận phần trăm, chỉ khi con số đổi.
    pub fn download(&self, dir: &Path, on_progress: &mut dyn FnMut(u8)) -> Result<(), Oops> {
        fs::create_dir_all(dir).map_err(|e| lost(Lost::Disk(e)))?;
        let mut last = None;
        fetch(&self.item, &self.file(dir), Pace::default(), &Stop::new(), &mut |have| {
            let now = (have * 100 / self.item.bytes.max(1)).min(99) as u8;
            if last != Some(now) {
                last = Some(now);
                on_progress(now);
            }
        })
        .map_err(lost)
    }
}

/// Bỏ mọi file cài trong `dir`, trừ của bản `keep`.
pub fn tidy(dir: &Path, keep: Option<&Release>) {
    let kept = keep.map(|r| r.file(dir));
    let is_kept = |path: &Path| kept.as_ref().is_some_and(|k| path == k || path == crate::fetch::part_of(k));
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        if !is_kept(&entry.path()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn read(url: &str) -> Option<String> {
    // GitHub chuyển sang địa chỉ của bản mới nhất, rồi sang kho file của nó.
    let mut answer = agent(url, WAIT, WAIT, 10).get(url).call().ok().filter(|a| a.status().as_u16() == 200)?;
    answer.body_mut().with_config().limit(MOST).read_to_string().ok()
}

fn unseal(text: &str, key: &str) -> Option<Letter> {
    let sealed: Sealed = serde_json::from_str(text).ok()?;
    let (key, sig) = (BASE64.decode(key.as_bytes()).ok()?, BASE64.decode(sealed.sig.as_bytes()).ok()?);
    UnparsedPublicKey::new(&ED25519, key).verify(sealed.signed.as_bytes(), &sig).ok()?;
    serde_json::from_str(&sealed.signed).ok()
}

/// `1.12.0` thành ba số, để `1.12` đứng sau `1.9`.
fn number(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<&str> = version.split('.').collect();
    let parts: [&str; 3] = parts.try_into().ok()?;
    let digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit()).then(|| p.parse().ok()).flatten();
    let [a, b, c] = parts.map(digits);
    Some([a?, b?, c?])
}

fn lost(l: Lost) -> Oops {
    Oops(match l {
        Lost::Stopped | Lost::Busy | Lost::Offline => t!("Mất mạng giữa chừng. Phần đã tải vẫn còn, lần sau app tải tiếp.").into(),
        Lost::Gone | Lost::Wrong => t!("File của bản mới bị hỏng nên app đã bỏ. Bạn thử lại sau nhé.").into(),
        Lost::Disk(e) if e.kind() == io::ErrorKind::StorageFull => t!("Ổ đĩa đã đầy. Hãy dọn bớt chỗ trống rồi thử lại.").into(),
        Lost::Disk(_) => t!("Không ghi được vào thư mục của app. Bạn thử lại sau một lát nhé.").into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::stand_in;
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use serde_json::json;

    /// Một tin do `scripts/release.mjs` ký bằng khóa thật, cho bản 1.2.0.
    const REAL: &str = include_str!("update/ban-moi.json");

    struct Signer(Ed25519KeyPair);

    impl Signer {
        fn new() -> Signer {
            Signer(Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap())
        }

        fn key(&self) -> String {
            BASE64.encode(self.0.public_key().as_ref())
        }

        fn letter(&self, version: &str) -> String {
            let file = json!({ "name": "cai.exe", "bytes": 3, "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" });
            let signed = json!({
                "version": version,
                "notes": [{ "vi": "Tự cập nhật", "en": "Updates itself" }],
                "files": { "windows": file, "android": file },
            });
            let signed = signed.to_string();
            json!({ "sig": BASE64.encode(self.0.sign(signed.as_bytes()).as_ref()), "signed": signed }).to_string()
        }

        fn ask(&self, letter: &str, now: &str) -> Result<Option<Release>, Oops> {
            let s = stand_in::serve(&[(200, "", letter)]);
            Source::at(&s.url).newer_by(now, &self.key())
        }
    }

    #[test]
    fn the_release_script_and_the_app_agree() {
        let letter = unseal(REAL, KEY).unwrap();
        assert_eq!(number(&letter.version), Some([1, 2, 0]));
        assert!(!letter.notes.is_empty());
        for system in ["windows", "android"] {
            let file = &letter.files[system];
            assert!(file.bytes > 5_000_000 && file.sha256.len() == 64, "{system}");
        }
    }

    #[test]
    fn only_a_newer_version_is_offered() {
        let s = Signer::new();
        let got = s.ask(&s.letter("1.10.0"), "1.9.3").unwrap().unwrap();
        assert_eq!((got.version.as_str(), got.notes[0].en.as_str()), ("1.10.0", "Updates itself"));
        for old in ["1.10.0", "1.10.1", "2.0.0"] {
            assert!(s.ask(&s.letter("1.10.0"), old).unwrap().is_none(), "{old}");
        }
        for odd in ["1.10", "1.10.0-beta", "../../x", "+1.10.0", ""] {
            assert!(s.ask(&s.letter(odd), "1.0.0").unwrap().is_none(), "{odd}");
        }
    }

    #[test]
    fn a_letter_signed_by_anyone_else_is_refused() {
        let s = Signer::new();
        let good = s.letter("9.0.0");
        assert!(unseal(&good, &s.key()).is_some());
        assert!(unseal(&good, KEY).is_none());
        // Sửa một chữ trong phần đã ký, hoặc bỏ chữ ký.
        assert!(unseal(&good.replace("9.0.0", "9.0.1"), &s.key()).is_none());
        for bad in [r#"{"signed":"{}","sig":""}"#, "{}", "<html>", ""] {
            assert!(unseal(bad, &s.key()).is_none(), "{bad}");
        }
        assert!(s.ask(&good.replace("cai.exe", "xau.exe"), "1.0.0").is_err());
    }

    #[test]
    fn a_missing_letter_is_an_error_and_not_the_latest_version() {
        let s = stand_in::serve(&[(404, "", "")]);
        assert!(Source::at(&s.url).newer("1.0.0").is_err());
    }

    #[test]
    fn the_file_is_kept_only_when_it_is_the_signed_one() {
        let (signer, dir) = (Signer::new(), crate::temp("update"));
        let letter = signer.letter("2.0.0");
        let s = stand_in::serve(&[(200, "", &letter), (200, "", "abd"), (200, "", "abc")]);
        let release = Source::at(&s.url).newer_by("1.0.0", &signer.key()).unwrap().unwrap();
        fs::write(dir.join("BlitzBlitz-1.9.0.exe"), "cũ").unwrap();
        assert!(release.download(&dir, &mut |_| {}).is_err() && !release.is_in(&dir));
        release.download(&dir, &mut |_| {}).unwrap();
        assert!(release.is_in(&dir) && s.nth(2).line.starts_with("GET /cai.exe "));
        // Ai đó đổi file sau khi tải thì không cài nữa.
        fs::write(release.file(&dir), "xyz").unwrap();
        assert!(!release.is_in(&dir));
        tidy(&dir, Some(&release));
        assert!(release.file(&dir).exists() && !dir.join("BlitzBlitz-1.9.0.exe").exists());
        tidy(&dir, None);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
    }
}
