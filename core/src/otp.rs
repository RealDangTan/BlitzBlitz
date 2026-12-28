//! Mã xác thực hai lớp, loại đổi theo giờ (TOTP, RFC 6238) như trong Google Authenticator: tính mã, và đọc khóa mà trang
//! web đưa ra.
//!
//! Khóa chỉ đi qua đây chứ không nằm lại: nơi cất là kho mật khẩu của máy, xem `docs/adr/0011`. Vì vậy [`Otp`] không in ra
//! được, và không câu báo lỗi nào ở đây nhắc lại thứ người dùng vừa dán.

use crate::t;
use crate::time::Millis;
use crate::wire::Oops;
use hmac::{Hmac, KeyInit, Mac};
use percent_encoding::{NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use sha1::Sha1;
use sha2::{Sha256, Sha512};

/// Kho mật khẩu của Windows chỉ nhận 2.560 byte cho mỗi mục. Hai mức này giữ cho [`Otp::link`] luôn vừa.
const NAME_MOST: usize = 60;
const SECRET_MOST: usize = 128;
/// Khóa dán bằng tay mà ngắn hơn chừng này byte thì gần như chắc là dán nhầm: khóa của các trang web dài từ 10 byte.
const SECRET_LEAST: usize = 8;
const PERIOD: u32 = 30;
/// Bảng chữ của Base32 (RFC 4648), kiểu viết của mọi khóa.
const LETTERS: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hash {
    Sha1,
    Sha256,
    Sha512,
}

impl Hash {
    fn as_str(self) -> &'static str {
        match self {
            Hash::Sha1 => "SHA1",
            Hash::Sha256 => "SHA256",
            Hash::Sha512 => "SHA512",
        }
    }

    fn parse(name: &str) -> Option<Hash> {
        let name = name.replace('-', "");
        [Hash::Sha1, Hash::Sha256, Hash::Sha512].into_iter().find(|h| h.as_str().eq_ignore_ascii_case(&name))
    }

    fn sign(self, key: &[u8], message: &[u8]) -> Vec<u8> {
        macro_rules! with {
            ($hash:ty) => {{
                let mut mac = <Hmac<$hash> as KeyInit>::new_from_slice(key).expect("khóa dài bao nhiêu cũng được");
                mac.update(message);
                mac.finalize().into_bytes().to_vec()
            }};
        }
        match self {
            Hash::Sha1 => with!(Sha1),
            Hash::Sha256 => with!(Sha256),
            Hash::Sha512 => with!(Sha512),
        }
    }
}

/// Một tài khoản cùng khóa của nó.
#[derive(Clone, PartialEq, Eq)]
pub struct Otp {
    /// Trang web hay app, như "GitHub". Có thể trống.
    pub issuer: String,
    /// Tên đăng nhập ở nơi đó. Có thể trống.
    pub name: String,
    secret: Vec<u8>,
    hash: Hash,
    digits: u32,
    period: u32,
}

/// Những gì đọc được trong một lần dán.
pub struct Found {
    pub list: Vec<Otp>,
    /// Số tài khoản trong gói chuyển mà app không tính mã được, như loại đếm lượt.
    pub skipped: usize,
    /// Google chia gói chuyển lớn thành mấy mã QR. Một là chỉ có mã này.
    pub parts: usize,
}

impl Otp {
    /// Mã đúng ở lúc `now`, và lúc nó hết hạn.
    pub fn code(&self, now: Millis) -> (String, Millis) {
        let step = self.period_ms();
        let turn = now.div_euclid(step);
        let mac = self.hash.sign(&self.secret, &turn.to_be_bytes());
        let from = usize::from(mac[mac.len() - 1] & 15);
        let four = [mac[from] & 0x7f, mac[from + 1], mac[from + 2], mac[from + 3]];
        let code = u32::from_be_bytes(four) % 10u32.pow(self.digits);
        (format!("{code:0width$}", width = self.digits as usize), (turn + 1) * step)
    }

    /// Mỗi mã sống bao lâu.
    pub fn period_ms(&self) -> Millis {
        Millis::from(self.period) * 1000
    }

    pub fn digits(&self) -> u32 {
        self.digits
    }

    /// Cùng một khóa, dù tên đặt khác nhau.
    pub fn same_key(&self, other: &Otp) -> bool {
        self.secret == other.secret
    }

    /// Viết lại thành link chuẩn, để cất vào kho và để làm mã QR cho app xác thực khác. Có khóa bên trong.
    pub fn link(&self) -> String {
        let safe = |s: &str| utf8_percent_encode(s, NON_ALPHANUMERIC).to_string();
        let (issuer, name) = (safe(&self.issuer), safe(&self.name));
        let label = if issuer.is_empty() { name } else { format!("{issuer}:{name}") };
        let from = if issuer.is_empty() { String::new() } else { format!("&issuer={issuer}") };
        let Otp { hash, digits, period, .. } = self;
        format!("otpauth://totp/{label}?secret={}{from}&algorithm={}&digits={digits}&period={period}", base32(&self.secret), hash.as_str())
    }

    fn new(issuer: &str, name: &str, secret: Vec<u8>) -> Otp {
        let short = |s: &str| s.trim().chars().take(NAME_MOST).collect();
        Otp { issuer: short(issuer), name: short(name), secret, hash: Hash::Sha1, digits: 6, period: PERIOD }
    }
}

/// Link của xác thực hai lớp, chứ không phải chữ khác hay trang web bất kỳ.
pub fn is_link(text: &str) -> bool {
    ["otpauth://", "otpauth-migration://"].iter().any(|scheme| after(text.trim(), scheme).is_some())
}

/// Phần còn lại khi chữ mở đầu bằng `scheme`, viết hoa hay thường đều được.
fn after<'a>(text: &'a str, scheme: &str) -> Option<&'a str> {
    let head = text.get(..scheme.len())?;
    head.eq_ignore_ascii_case(scheme).then(|| &text[scheme.len()..])
}

/// Đọc thứ người dùng dán vào, hay chữ trong một mã QR: link `otpauth://`, gói chuyển của Google Authenticator, hoặc chỉ
/// khóa. `name` là tên người dùng tự gõ, dùng khi trong đó không ghi tên.
pub fn read(text: &str, name: &str) -> Result<Found, Oops> {
    let text = text.trim();
    if let Some(rest) = after(text, "otpauth-migration://") {
        return moved(rest).ok_or_else(|| Oops(t!("App chưa đọc được mã chuyển tài khoản này. Bạn thêm từng tài khoản bằng mã QR của trang web nhé.").into()));
    }
    let one = match after(text, "otpauth://") {
        Some(rest) => link(rest, name)?,
        None => bare(text, name)?,
    };
    Ok(Found { list: vec![one], skipped: 0, parts: 1 })
}

fn bare(text: &str, name: &str) -> Result<Otp, Oops> {
    let secret = unbase32(text).filter(|s| (SECRET_LEAST..=SECRET_MOST).contains(&s.len()));
    let secret = secret.ok_or_else(|| Oops(t!("Đây chưa phải khóa. Khóa là dãy chữ cái và số từ 2 tới 7 mà trang web đưa khi bạn bật xác thực hai lớp.").into()))?;
    named(Otp::new("", "", secret), name)
}

/// Chưa có tên nào thì lấy tên người dùng gõ, không thì trong danh sách sẽ có một dòng trống.
fn named(otp: Otp, name: &str) -> Result<Otp, Oops> {
    match (otp.issuer.is_empty() && otp.name.is_empty(), name.trim()) {
        (false, _) => Ok(otp),
        (true, "") => Err(Oops(t!("Bạn đặt tên cho tài khoản này nhé").into())),
        (true, name) => Ok(Otp { issuer: name.chars().take(NAME_MOST).collect(), ..otp }),
    }
}

/// Phần sau `otpauth://`: `totp/GitHub:an?secret=…&issuer=GitHub`.
fn link(rest: &str, name: &str) -> Result<Otp, Oops> {
    let broken = || Oops(t!("Link này thiếu khóa hoặc bị cắt mất một đoạn. Bạn chép lại rồi dán nhé.").into());
    let odd = || Oops(t!("App chưa tính được loại mã này.").into());
    let (kind, rest) = rest.split_once('/').ok_or_else(broken)?;
    if !kind.eq_ignore_ascii_case("totp") {
        return Err(odd());
    }
    let (label, query) = rest.split_once('?').ok_or_else(broken)?;
    let plain = |s: &str| percent_decode_str(s).decode_utf8_lossy().into_owned();
    let ask = |key: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v);
    // Dấu hai chấm giữa hai tên có khi cũng bị đổi thành `%3A`.
    let label = if label.contains(':') { label.to_owned() } else { label.replace("%3A", ":").replace("%3a", ":") };
    let (from, who) = label.split_once(':').map_or_else(|| (String::new(), plain(&label)), |(from, who)| (plain(from), plain(who)));
    // Vài trang web viết dấu cách của tên thành dấu cộng.
    let issuer = ask("issuer").map(|v| plain(&v.replace('+', " "))).filter(|v| !v.trim().is_empty()).unwrap_or(from);
    let secret = ask("secret").and_then(|v| unbase32(&plain(v))).filter(|s| (1..=SECRET_MOST).contains(&s.len())).ok_or_else(broken)?;
    let mut otp = Otp::new(&issuer, &who, secret);
    let number = |key: &str, usual: u32| ask(key).map_or(Some(usual), |v| v.parse().ok());
    otp.hash = ask("algorithm").map_or(Some(Hash::Sha1), Hash::parse).ok_or_else(odd)?;
    otp.digits = number("digits", 6).filter(|n| (6..=8).contains(n)).ok_or_else(odd)?;
    otp.period = number("period", PERIOD).filter(|n| (5..=600).contains(n)).ok_or_else(odd)?;
    named(otp, name)
}

// ---- Gói chuyển của Google Authenticator. Google không công bố kiểu viết này, nên thứ gì lạ thì coi như không đọc được.

/// Phần sau `otpauth-migration://`: `offline?data=…`, bên trong là một gói protobuf viết bằng Base64.
fn moved(rest: &str) -> Option<Found> {
    let data = rest.split_once('?')?.1.split('&').find_map(|p| p.strip_prefix("data="))?;
    let bytes = unbase64(&percent_decode_str(data).decode_utf8().ok()?)?;
    let mut found = Found { list: vec![], skipped: 0, parts: 1 };
    for (at, value) in cells(&bytes)? {
        match (at, value) {
            (1, Cell::Bytes(one)) => match account(one)? {
                Some(otp) => found.list.push(otp),
                None => found.skipped += 1,
            },
            (3, Cell::Number(n)) => found.parts = usize::try_from(n).ok()?.max(1),
            _ => {}
        }
    }
    (found.list.len() + found.skipped > 0).then_some(found)
}

/// Một tài khoản trong gói. `Some(None)` là loại mà app không tính mã được.
fn account(bytes: &[u8]) -> Option<Option<Otp>> {
    let (mut secret, mut name, mut issuer) = (&[][..], "", "");
    let (mut hash, mut digits, mut kind) = (0, 0, 0);
    for (at, value) in cells(bytes)? {
        match (at, value) {
            (1, Cell::Bytes(b)) => secret = b,
            (2, Cell::Bytes(b)) => name = std::str::from_utf8(b).ok()?,
            (3, Cell::Bytes(b)) => issuer = std::str::from_utf8(b).ok()?,
            (4, Cell::Number(n)) => hash = n,
            (5, Cell::Number(n)) => digits = n,
            (6, Cell::Number(n)) => kind = n,
            _ => {}
        }
    }
    let hash = match hash {
        0 | 1 => Some(Hash::Sha1),
        2 => Some(Hash::Sha256),
        3 => Some(Hash::Sha512),
        _ => None,
    };
    let digits = [6, 6, 8].get(usize::try_from(digits).ok()?).copied();
    let (Some(hash), Some(digits), 2, 1..=SECRET_MOST) = (hash, digits, kind, secret.len()) else { return Some(None) };
    // Tên thường viết liền cả nơi đăng nhập: "GitHub:an".
    let (from, who) = name.split_once(':').unwrap_or(("", name));
    let issuer = if issuer.trim().is_empty() { from } else { issuer };
    let otp = Otp { hash, digits, ..Otp::new(issuer, who, secret.to_vec()) };
    // Một tài khoản không tên thì đừng làm hỏng cả gói.
    Some(named(otp, t!("Tài khoản")).ok())
}

enum Cell<'a> {
    Number(u64),
    Bytes(&'a [u8]),
}

/// Các ô của một gói protobuf: số thứ tự và giá trị.
fn cells(mut bytes: &[u8]) -> Option<Vec<(u64, Cell<'_>)>> {
    let mut all = vec![];
    while !bytes.is_empty() {
        let tag = number(&mut bytes)?;
        let value = match tag & 7 {
            0 => Cell::Number(number(&mut bytes)?),
            2 => {
                let long = usize::try_from(number(&mut bytes)?).ok()?;
                let (head, rest) = bytes.split_at_checked(long)?;
                bytes = rest;
                Cell::Bytes(head)
            }
            _ => return None,
        };
        all.push((tag >> 3, value));
    }
    Some(all)
}

fn number(bytes: &mut &[u8]) -> Option<u64> {
    let mut all = 0;
    for shift in (0..64).step_by(7) {
        let (first, rest) = bytes.split_first()?;
        *bytes = rest;
        all |= u64::from(first & 0x7f) << shift;
        if first & 0x80 == 0 {
            return Some(all);
        }
    }
    None
}

// ---- Base32 và Base64

/// Chia lại một dãy bit: mỗi số vào mang `take` bit, mỗi số ra mang `give` bit. Phần lẻ ở cuối trả về riêng, đã dồn sang trái.
fn regroup(all: impl IntoIterator<Item = u8>, take: u32, give: u32) -> (Vec<u8>, Option<u8>) {
    let (mut held, mut bits, mut out) = (0u32, 0, Vec::new());
    for one in all {
        held = (held << take) | u32::from(one);
        bits += take;
        while bits >= give {
            bits -= give;
            out.push((held >> bits) as u8);
            held &= (1 << bits) - 1;
        }
    }
    (out, (bits > 0).then(|| (held << (give - bits)) as u8))
}

fn base32(bytes: &[u8]) -> String {
    let (all, last) = regroup(bytes.iter().copied(), 8, 5);
    all.into_iter().chain(last).map(|n| char::from(LETTERS[usize::from(n)])).collect()
}

/// Trang web hay viết khóa thành từng nhóm bốn chữ, có khi bằng chữ thường. Phần lẻ ở cuối thì bỏ.
fn unbase32(text: &str) -> Option<Vec<u8>> {
    let letters = text.bytes().filter(|c| !c.is_ascii_whitespace() && !matches!(c, b'-' | b'='));
    let values: Option<Vec<u8>> = letters.map(|c| LETTERS.iter().position(|l| *l == c.to_ascii_uppercase()).map(|n| n as u8)).collect();
    Some(regroup(values?, 5, 8).0)
}

fn unbase64(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    };
    let values: Option<Vec<u8>> = text.bytes().filter(|c| *c != b'=').map(value).collect();
    Some(regroup(values?, 6, 8).0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Khóa mẫu của RFC 6238: "1234567890" lặp lại cho đủ cỡ của từng loại.
    fn sample(hash: Hash) -> Otp {
        let long = match hash {
            Hash::Sha1 => 20,
            Hash::Sha256 => 32,
            Hash::Sha512 => 64,
        };
        let secret = b"1234567890".iter().copied().cycle().take(long).collect();
        Otp { hash, digits: 8, ..Otp::new("Mẫu", "an", secret) }
    }

    fn one(text: &str) -> Otp {
        let Ok(found) = read(text, "") else { panic!("không đọc được") };
        assert_eq!((found.list.len(), found.skipped, found.parts), (1, 0, 1));
        found.list.into_iter().next().unwrap()
    }

    fn refused(text: &str, name: &str) -> String {
        read(text, name).err().expect("phải báo lỗi").0
    }

    #[test]
    fn codes_match_rfc_6238() {
        let table = [
            (59, "94287082", "46119246", "90693936"),
            (1_111_111_109, "07081804", "68084774", "25091201"),
            (1_111_111_111, "14050471", "67062674", "99943326"),
            (1_234_567_890, "89005924", "91819424", "93441116"),
            (2_000_000_000, "69279037", "90698825", "38618901"),
            (20_000_000_000, "65353130", "77737706", "47863826"),
        ];
        for (at, sha1, sha256, sha512) in table {
            for (hash, want) in [(Hash::Sha1, sha1), (Hash::Sha256, sha256), (Hash::Sha512, sha512)] {
                assert_eq!(sample(hash).code(at * 1000).0, want, "{at} {}", hash.as_str());
            }
        }
    }

    #[test]
    fn six_digit_codes_match_rfc_4226() {
        let otp = Otp { digits: 6, ..sample(Hash::Sha1) };
        let want = ["755224", "287082", "359152", "969429", "338314", "254676", "287922", "162583", "399871", "520489"];
        for (turn, want) in want.into_iter().enumerate() {
            assert_eq!(otp.code(turn as Millis * 30_000).0, want);
        }
    }

    #[test]
    fn a_code_ends_exactly_when_the_next_one_begins() {
        let otp = Otp { period: 60, ..sample(Hash::Sha1) };
        let (code, until) = otp.code(119_999);
        assert_eq!(until, 120_000);
        assert_eq!(otp.code(60_000), (code.clone(), until));
        assert_ne!(otp.code(until).0, code);
        assert_eq!(otp.code(until).1, 180_000);
    }

    #[test]
    fn a_link_from_a_website_is_read_whole() {
        let otp = one("otpauth://totp/Vi%20du:an%2Bmoi@example.com?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Vi+du&algorithm=SHA256&digits=8&period=60");
        assert_eq!((otp.issuer.as_str(), otp.name.as_str()), ("Vi du", "an+moi@example.com"));
        assert_eq!((otp.secret.as_slice(), otp.digits, otp.period), (&b"12345678901234567890"[..], 8, 60));
        assert!(otp.hash == Hash::Sha256);
        // Thiếu gì thì theo mặc định, và tên nơi đăng nhập có thể chỉ nằm trong nhãn.
        let otp = one(" OTPAUTH://TOTP/GitHub:an?secret=gezd gnbv ");
        assert_eq!((otp.issuer.as_str(), otp.name.as_str(), otp.digits, otp.period), ("GitHub", "an", 6, 30));
        assert!(otp.hash == Hash::Sha1);
        let otp = one("otpauth://totp/GitHub%3Aan?secret=GEZDGNBV");
        assert_eq!((otp.issuer.as_str(), otp.name.as_str()), ("GitHub", "an"));
        let otp = one("otpauth://totp/an?secret=GEZDGNBV");
        assert_eq!((otp.issuer.as_str(), otp.name.as_str()), ("", "an"));
        // Link không ghi tên thì lấy tên người dùng gõ.
        let Ok(found) = read("otpauth://totp/?secret=GEZDGNBV", "GitHub") else { panic!("không đọc được") };
        assert_eq!(found.list[0].issuer, "GitHub");
        assert!(refused("otpauth://totp/?secret=GEZDGNBV", " ").contains("đặt tên"));
    }

    #[test]
    fn only_links_of_two_step_codes_count_as_links() {
        assert!(is_link(" otpauth://totp/an") && is_link("OTPAUTH-MIGRATION://offline?data="));
        assert!(!is_link("https://example.com") && !is_link("GEZDGNBVGY3TQOJQ") && !is_link("ổ"));
    }

    #[test]
    fn what_is_kept_comes_back_the_same_and_fits_the_vault() {
        for hash in [Hash::Sha1, Hash::Sha256, Hash::Sha512] {
            let otp = Otp { period: 60, ..sample(hash) };
            assert!(one(&otp.link()) == otp);
        }
        let bare = Otp { issuer: String::new(), ..sample(Hash::Sha1) };
        assert!(one(&bare.link()) == bare);
        let colon = Otp { issuer: "Nhà: máy chủ".into(), ..sample(Hash::Sha1) };
        assert!(one(&colon.link()) == colon);
        let long = Otp::new(&"\u{1f600}".repeat(200), &"\u{1f600}".repeat(200), vec![255; SECRET_MOST]);
        assert!(long.link().len() <= 2_560 && one(&long.link()) == long);
    }

    #[test]
    fn a_bare_key_is_read_however_it_is_spaced_but_needs_a_name() {
        let Ok(found) = read("gezd gnbv-GY3T QOJQ\r\n", " GitHub ") else { panic!("không đọc được") };
        assert_eq!((found.list[0].issuer.as_str(), found.list[0].secret.as_slice()), ("GitHub", &b"1234567890"[..]));
        assert!(refused("GEZDGNBVGY3TQOJQ", " ").contains("đặt tên"));
        for odd in ["", "123456", "github", "https://example.com", "GEZDGNBVGY3TQOJ1", "mật khẩu"] {
            assert!(refused(odd, "GitHub").contains("chưa phải khóa"), "{odd}");
        }
    }

    #[test]
    fn a_refusal_never_repeats_what_was_pasted() {
        let key = "GEZDGNBVGY3TQOJQ";
        let links = [
            format!("otpauth://totp/an?secret={key}1"),
            format!("otpauth://hotp/an?secret={key}&counter=1"),
            format!("otpauth://totp/an?secret={key}&algorithm=MD5"),
            format!("otpauth://totp/an?secret={key}&digits=0"),
            format!("otpauth://totp/an?secret={key}&period=0"),
            format!("otpauth://totp/{key}"),
            format!("otpauth-migration://offline?data={key}"),
            format!("otpauth-migration://offline?{key}"),
            format!("{key}!"),
        ];
        for text in links {
            assert!(!refused(&text, "an").contains(key), "{text}");
        }
    }

    /// Một ô protobuf có độ dài, đủ cho dữ liệu ngắn trong bài thử.
    fn cell(at: u8, bytes: &[u8]) -> Vec<u8> {
        [&[(at << 3) | 2, bytes.len() as u8][..], bytes].concat()
    }

    fn pack(bytes: &[u8]) -> String {
        const ALL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let (all, last) = regroup(bytes.iter().copied(), 8, 6);
        let text: String = all.into_iter().chain(last).map(|n| char::from(ALL[usize::from(n)])).collect();
        format!("otpauth-migration://offline?data={}", utf8_percent_encode(&text, NON_ALPHANUMERIC))
    }

    #[test]
    fn a_google_transfer_brings_every_account_it_can() {
        let secret = cell(1, b"1234567890");
        let github = [&secret[..], &cell(2, b"GitHub:an"), &cell(3, b"GitHub"), &[4 << 3, 1, 5 << 3, 1, 6 << 3, 2]].concat();
        let long = [&secret[..], &cell(2, "Ví dụ:an".as_bytes()), &[4 << 3, 2, 5 << 3, 2, 6 << 3, 2]].concat();
        let counted = [&secret[..], &cell(2, b"cu"), &[4 << 3, 1, 5 << 3, 1, 6 << 3, 1, 7 << 3, 5]].concat();
        let all = [&cell(1, &github)[..], &cell(1, &long), &cell(1, &counted), &[2 << 3, 1, 3 << 3, 2, 4 << 3, 0]].concat();
        let Ok(found) = read(&pack(&all), "") else { panic!("không đọc được") };
        assert_eq!((found.list.len(), found.skipped, found.parts), (2, 1, 2));
        let [a, b] = [&found.list[0], &found.list[1]];
        assert_eq!((a.issuer.as_str(), a.name.as_str(), a.digits, a.period), ("GitHub", "an", 6, 30));
        assert_eq!((b.issuer.as_str(), b.name.as_str(), b.digits), ("Ví dụ", "an", 8));
        assert!(b.hash == Hash::Sha256 && a.secret == b"1234567890");
        // Gói bị cắt giữa chừng thì không thêm nửa vời.
        assert!(read(&pack(&all[..all.len() - 1]), "").is_err());
    }
}
