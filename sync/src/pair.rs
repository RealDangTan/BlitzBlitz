//! Ghép máy: khóa bí mật, chuỗi ghép và mã QR.

use blitz_core::t;
use blitz_core::model::Id;
use blitz_core::wire::Oops;
use data_encoding::{Encoding, HEXLOWER, Specification};
use qrcode::{Color, EcLevel, QrCode};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::net::Ipv4Addr;
use std::sync::LazyLock;

/// Khóa bí mật chung của các máy. Ai có nó thì đọc và sửa được mọi thứ.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(pub(crate) [u8; 32]);

impl Secret {
    pub fn random() -> Result<Secret, Oops> {
        Ok(Secret(random()?))
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(…)")
    }
}

impl Serialize for Secret {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&HEXLOWER.encode(&self.0))
    }
}

impl<'de> Deserialize<'de> for Secret {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        let bytes = HEXLOWER.decode(text.as_bytes()).ok().and_then(|b| b.try_into().ok());
        bytes.map(Secret).ok_or_else(|| serde::de::Error::custom(t!("khóa ghép máy không đúng")))
    }
}

/// Thứ một máy cần nhớ để nối vào phòng chung. Có khóa bí mật bên trong, nên không ghi vào log.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Config {
    /// Tên miền của server, kèm cổng nếu có.
    pub server: String,
    pub secret: Secret,
    /// Id của lần ghép này, khác với id của máy trong `Ledger`: máy đã bị gỡ rồi ghép lại thì có id mới.
    pub seat: Id,
    /// Tên và icon để máy khác nhận ra: `monitor`, `smartphone` hoặc `tablet`.
    pub name: String,
    pub icon: String,
}

impl Config {
    /// Máy đầu tiên: tạo khóa mới cho server ở địa chỉ `server`.
    pub fn first(server: &str, name: &str, icon: &str) -> Result<Config, Oops> {
        Config::new(host(server)?, Secret::random()?, name, icon)
    }

    /// Các máy sau: đọc chuỗi ghép quét được hoặc gõ tay.
    pub fn join(pair: &str, name: &str, icon: &str) -> Result<Config, Oops> {
        let (server, secret) = parse_pair(pair)?;
        Config::new(server, secret, name, icon)
    }

    fn new(server: String, secret: Secret, name: &str, icon: &str) -> Result<Config, Oops> {
        let seat = HEXLOWER.encode(&random::<8>()?);
        Ok(Config { server, secret, seat, name: name.chars().take(60).collect(), icon: icon.into() })
    }

    /// Chuỗi ghép để hiện thành QR và để gõ tay: `TEN-MIEN/XXXX-XXXX-…`. Toàn chữ hoa nên mã QR nhỏ hơn hẳn.
    pub fn pair_text(&self) -> String {
        let mut bytes = self.secret.0.to_vec();
        bytes.extend(checksum(&self.server, &self.secret));
        let code = LETTERS.encode(&bytes);
        let groups: Vec<&str> = (0..code.len()).step_by(4).map(|i| &code[i..i + 4]).collect();
        format!("{}/{}", self.server.to_uppercase(), groups.join("-"))
    }

    /// Mã phòng, để điền vào biến `ROOMS` của server khi muốn server chỉ nhận đúng phòng này.
    pub fn room(&self) -> String {
        crate::seal::Keys::new(&self.secret).room
    }

    pub(crate) fn url(&self, room: &str) -> String {
        let scheme = if is_nearby(&self.server) { "ws" } else { "wss" };
        format!("{scheme}://{}/v1/room/{room}", self.server)
    }
}

/// Bảng chữ Crockford: không có I, L, O, U. Gõ nhầm O thành 0, gõ chữ thường, thừa dấu cách đều đọc được.
static LETTERS: LazyLock<Encoding> = LazyLock::new(|| {
    let mut spec = Specification::new();
    spec.symbols.push_str("0123456789ABCDEFGHJKMNPQRSTVWXYZ");
    spec.translate.from.push_str("abcdefghjkmnpqrstvwxyzoOiIlL");
    spec.translate.to.push_str("ABCDEFGHJKMNPQRSTVWXYZ001111");
    spec.ignore.push_str("- \t\r\n");
    spec.encoding().expect("bảng chữ cố định")
});

/// Đọc chuỗi ghép, trả về địa chỉ server và khóa.
pub fn parse_pair(text: &str) -> Result<(String, Secret), Oops> {
    let (server, code) = text
        .trim()
        .rsplit_once('/')
        .ok_or_else(|| Oops(t!("Mã ghép thiếu địa chỉ của kho. Mã đúng có dạng TEN-MIEN/XXXX-XXXX-…").into()))?;
    let server = host(server)?;
    let wrong = || Oops(t!("Mã ghép có chữ chưa đúng. Bạn xem lại từng nhóm 4 chữ giúp mình nhé.").into());
    let bytes = LETTERS.decode(code.as_bytes()).map_err(|_| wrong())?;
    let (secret, check) = bytes.split_first_chunk::<32>().ok_or_else(wrong)?;
    let secret = Secret(*secret);
    if check != checksum(&server, &secret) { Err(wrong()) } else { Ok((server, secret)) }
}

/// Ba byte, vừa tròn 56 chữ cùng với khóa, đủ để bắt gần như mọi lỗi gõ ở cả hai phần.
fn checksum(server: &str, secret: &Secret) -> [u8; 3] {
    let hash = Sha256::new().chain_update(b"blitz-pair").chain_update(secret.0).chain_update(server).finalize();
    [hash[0], hash[1], hash[2]]
}

/// Rút địa chỉ người dùng dán vào (`https://Ten.workers.dev/`) thành tên miền viết thường.
fn host(text: &str) -> Result<String, Oops> {
    let text = text.trim().to_lowercase();
    let text = ["https://", "http://", "wss://", "ws://"].iter().find_map(|s| text.strip_prefix(s)).unwrap_or(&text);
    let text = text.trim_end_matches('/');
    // Người mới hay chép nhầm địa chỉ của trang quản lý đang mở.
    let site = text.split('/').next().unwrap_or(text);
    if ["dash.cloudflare.com", "deploy.workers.cloudflare.com", "github.com", "gitlab.com"].contains(&site) {
        return Err(Oops(t!("Đây là trang quản lý, chưa phải địa chỉ của kho. Địa chỉ của kho có đuôi workers.dev.").into()));
    }
    let (name, port) = text.split_once(':').map_or((text, None), |(name, port)| (name, Some(port)));
    let ok = !name.is_empty()
        && (name.contains('.') || name == "localhost")
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        && port.is_none_or(|p| p.parse::<u16>().is_ok());
    if ok { Ok(text.to_owned()) } else { Err(Oops(t!("Địa chỉ của kho chưa đúng. Ví dụ: blitzblitz.ten-ban.workers.dev").into())) }
}

/// Máy chủ chạy thử trên chính máy này hoặc trong mạng nhà thì không có chứng chỉ, nên nối không qua TLS.
fn is_nearby(server: &str) -> bool {
    let name = server.split(':').next().unwrap_or(server);
    name == "localhost" || name.parse::<Ipv4Addr>().is_ok_and(|ip| ip.is_loopback() || ip.is_private())
}

/// Mã QR dạng SVG, lấy màu chữ của nơi đặt nó và có sẵn viền trống để máy ảnh nhận ra.
pub fn qr_svg(text: &str) -> Result<String, Oops> {
    let code = QrCode::with_error_correction_level(text, EcLevel::M)
        .map_err(|_| Oops(t!("Chuỗi này quá dài để làm mã QR.").into()))?;
    let width = code.width();
    let mut path = String::new();
    for (i, color) in code.to_colors().into_iter().enumerate() {
        if color == Color::Dark {
            path.push_str(&format!("M{} {}h1v1h-1z", i % width + 4, i / width + 4));
        }
    }
    let side = width + 8;
    Ok(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}" shape-rendering="crispEdges"><path fill="currentColor" d="{path}"/></svg>"#
    ))
}

pub(crate) fn random<const N: usize>() -> Result<[u8; N], Oops> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| Oops(t!("Máy không tạo được số ngẫu nhiên.").into()))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc() -> Config {
        Config::first("https://Blitz.Ten-Ban.workers.dev/", "PC", "monitor").unwrap()
    }

    #[test]
    fn a_phone_that_reads_the_pair_text_gets_the_same_room_but_its_own_seat() {
        let pc = pc();
        let phone = Config::join(&pc.pair_text(), "Điện thoại", "smartphone").unwrap();
        assert_eq!((&phone.server, &phone.secret), (&pc.server, &pc.secret));
        assert_eq!(phone.server, "blitz.ten-ban.workers.dev");
        assert_eq!(phone.room(), pc.room());
        assert_ne!(phone.seat, pc.seat);
    }

    #[test]
    fn typing_it_by_hand_forgives_case_spaces_and_lookalike_letters() {
        let pc = pc();
        let text = pc.pair_text();
        let (server, code) = text.split_once('/').unwrap();
        let code = code.to_lowercase().replace('-', " ").replace('0', "o").replace('1', "l");
        let (_, secret) = parse_pair(&format!("  https://{}/{code}\n", server.to_lowercase())).unwrap();
        assert_eq!(secret, pc.secret);
    }

    #[test]
    fn any_single_wrong_letter_is_noticed() {
        let text = pc().pair_text();
        let code = text.find('/').unwrap() + 1;
        for i in (code..text.len()).filter(|i| text.as_bytes()[*i] != b'-') {
            let mut typo = text.clone().into_bytes();
            typo[i] = if typo[i] == b'7' { b'8' } else { b'7' };
            assert!(parse_pair(std::str::from_utf8(&typo).unwrap()).is_err(), "chữ thứ {i}");
        }
        assert!(parse_pair(&text.replacen("BLITZ", "BLITS", 1)).is_err());
        for junk in ["", "/", "abc", "a.b/", "a.b/ééé", "không có gì/ABCD"] {
            assert!(parse_pair(junk).is_err(), "{junk}");
        }
    }

    #[test]
    fn only_a_server_at_home_is_reached_without_tls() {
        let url = |server: &str| Config { server: host(server).unwrap(), ..pc() }.url("r");
        assert_eq!(url("localhost:8787"), "ws://localhost:8787/v1/room/r");
        assert_eq!(url("http://192.168.1.5:8787"), "ws://192.168.1.5:8787/v1/room/r");
        assert_eq!(url("http://blitz.a.workers.dev"), "wss://blitz.a.workers.dev/v1/room/r");
        assert_eq!(url("8.8.8.8"), "wss://8.8.8.8/v1/room/r");
    }

    #[test]
    fn an_admin_page_is_not_taken_for_a_server() {
        for page in ["https://dash.cloudflare.com/abc123/workers/services/view/blitzblitz", "github.com/ten-ban/blitzblitz", "dash.cloudflare.com"] {
            assert!(host(page).unwrap_err().0.contains("workers.dev"), "{page}");
        }
        assert_eq!(host("https://blitzblitz.ten-ban.workers.dev/").unwrap(), "blitzblitz.ten-ban.workers.dev");
    }

    #[test]
    fn a_config_survives_storage_and_never_prints_its_secret() {
        let pc = pc();
        let text = serde_json::to_string(&pc).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&text).unwrap(), pc);
        assert!(!format!("{pc:?}").contains(&HEXLOWER.encode(&pc.secret.0)[..8]));
    }

    #[test]
    fn the_qr_code_stays_small_enough_to_scan() {
        let svg = qr_svg(&pc().pair_text()).unwrap();
        let side: usize = svg.split("viewBox=\"0 0 ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
        assert!(side <= 49, "{side} ô mỗi cạnh");
    }
}
