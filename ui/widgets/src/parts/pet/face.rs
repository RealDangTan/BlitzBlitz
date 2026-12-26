//! Nét mặt: mắt, miệng, dáng và nhịp. Dùng chung cho mọi loài.
use super::{BOOK, Coat, INK, art, fill, line, oval};

pub struct Face {
    pub name: &'static str,
    /// Trống là không thấy mắt, vì đang quay lưng.
    pub eyes: &'static str,
    /// Trống là miệng riêng của loài.
    pub mouth: &'static str,
    /// Đuôi của tên hoạt ảnh `pet-…`.
    pub pose: &'static str,
    /// Một nhịp mấy giây.
    pub beat: f64,
}

const fn face(name: &'static str, eyes: &'static str, mouth: &'static str, pose: &'static str, beat: f64) -> Face {
    Face { name, eyes, mouth, pose, beat }
}

pub const FACES: [Face; 37] = [
    face("idle", "mo", "", "breathe", 2.6),
    face("happy", "cong", "", "hop", 0.8),
    face("vui", "cong", "cuoi", "breathe", 1.8),
    face("mung", "cong", "cuoi", "hop", 0.7),
    face("cuoi", "cong", "ha", "munch", 0.42),
    face("them-an", "mo", "liem", "breathe", 2.2),
    face("them-choi", "mo", "mim", "breathe", 3.0),
    face("buon-ngu", "nua", "be", "nod", 3.4),
    face("lam", "mo", "lech", "breathe", 2.6),
    face("ngap", "nham", "ngap", "breathe", 2.6),
    face("ngu", "nham", "", "doze", 4.2),
    face("ha-mieng", "mo", "ha", "breathe", 1.2),
    face("nhai", "cong", "nhai", "munch", 0.36),
    face("no-cang", "nham", "phung", "breathe", 3.0),
    face("che", "nhan", "le", "shake", 0.34),
    face("le", "mo", "le", "breathe", 2.2),
    face("lim-dim", "nham", "cuoi", "lean", 2.4),
    face("suong", "cong", "le", "thump", 0.16),
    face("doi", "liec", "phinh", "breathe", 3.0),
    face("liec", "liec", "mim", "breathe", 3.0),
    face("quay-lung", "", "khong", "breathe", 3.0),
    face("ngac-nhien", "tron", "o", "start", 0.5),
    face("tron-mat", "tron", "", "breathe", 2.6),
    face("bi-nhac", "tron", "o", "dangle", 0.7),
    face("giu-nuoc", "nhan", "cuoi", "shake", 0.16),
    face("nhan", "nhan", "mim", "shake", 0.5),
    face("phong", "tron", "phung", "breathe", 1.6),
    face("lech", "mo", "lech", "lean", 3.0),
    face("nua", "nua", "", "breathe", 3.2),
    face("nham", "nham", "", "breathe", 3.4),
    face("lam-viec", "mo", "", "breathe", 3.2),
    face("mua", "cong", "cuoi", "dance", 1.1),
    face("lan", "nham", "cuoi", "roll", 0.9),
    face("vay", "cong", "cuoi", "breathe", 1.4),
    face("chay", "mo", "cuoi", "run", 0.34),
    face("bay", "tron", "cuoi", "dangle", 0.9),
    face("hat", "nham", "ngap", "dance", 1.4),
];

pub fn face_of(name: &str) -> &'static Face {
    FACES.iter().find(|f| f.name == name).unwrap_or(&FACES[0])
}

fn open(x: f64, y: f64, big: f64) -> String {
    fill(&oval(x, y, 4.7 * big, 7.6 * big), INK) + &fill(&oval(x + 1.7, y - 3.0 * big, 1.8 * big, 1.8 * big), "#ffffff")
}

/// Mí mắt sụp một nửa.
fn half(x: f64, y: f64, big: f64, lean: f64) -> String {
    let (a, b) = (4.7 * big, 7.6 * big);
    let low = format!("M{} {y}H{}A{a} {} 0 0 1 {} {y}Z", x - a, x + a, b * 0.8, x - a);
    let lid = format!("M{} {}Q{x} {} {} {}", x - a - 2.5, y + lean, y - 3.0, x + a + 2.5, y - lean);
    fill(&low, INK) + &line(&lid, INK, 3.0)
}

pub fn eyes(kind: &str, [a, b, y]: [f64; 3], big: f64, coat: &Coat) -> String {
    let both = |draw: &dyn Fn(f64) -> String| draw(a) + &draw(b);
    match kind {
        "" => String::new(),
        "nua" => half(a, y + 1.0, big, 3.2) + &half(b, y + 1.0, big, -3.2),
        "nhan" => line(&format!("M{} {}l8 5l-8 5M{} {}l-8 5l8 5", a - 5.0, y - 5.0, b + 5.0, y - 5.0), INK, 3.6),
        "tron" => both(&|x| fill(&oval(x, y, 9.5, 10.5), "#ffffff") + &fill(&oval(x, y, 5.0, 6.0), INK) + &fill(&oval(x + 1.7, y - 2.4, 1.8, 1.8), "#ffffff")),
        "liec" => {
            let lid = |x: f64, way: f64| {
                let cover = format!("M{} {}H{}V{}L{} {}Z", x - 9.0 * way, y - 12.0, x + 9.0 * way, y - 2.0, x - 9.0 * way, y - 4.5);
                fill(&cover, coat[0]) + &line(&format!("M{} {}L{} {}", x - 7.5, y - 3.5 - 1.2 * way, x + 7.5, y - 3.5 + 1.2 * way), INK, 3.0)
            };
            both(&|x| open(x, y, big)) + &lid(a, 1.0) + &lid(b, -1.0)
        }
        "cong" => both(&|x| line(&format!("M{} {}q6-10 12 0", x - 6.0, y + 3.0), INK, 4.0)),
        "nham" => both(&|x| line(&format!("M{} {y}q6 6 12 0", x - 6.0), INK, 3.6)),
        _ => both(&|x| open(x, y, big)),
    }
}

/// Miệng. Trống là miệng riêng của loài `sp`.
pub fn mouth(kind: &str, sp: &str, coat: &Coat) -> String {
    let name = if kind.is_empty() { format!("{sp}-lip") } else { format!("mieng-{kind}") };
    art(BOOK, &name, coat)
}

/// Kính, vẽ theo chỗ hai con mắt của loài.
pub fn glasses(code: &str, [a, b, y]: [f64; 3]) -> String {
    let ring = |x: f64, r: f64| oval(x, y, r, r);
    let bridge = |r: f64, d: f64| format!("M{} {y}q{} {d} {} 0", a + r, (b - a - 2.0 * r) / 2.0, b - a - 2.0 * r);
    let shine = |x: f64, color: &str| line(&format!("M{} {}l4-3", x - 5.0, y - 5.0), color, 2.0);
    match code {
        "kinh-tron" | "lam-viec" => {
            let rim = if code == "lam-viec" { INK } else { "#b98500" };
            line(&(ring(a, 10.5) + &ring(b, 10.5) + &bridge(10.5, -4.0)), rim, 2.8) + &shine(a, "#ffffff") + &shine(b, "#ffffff")
        }
        "kinh-ram" => {
            let lens = |x: f64| fill(&format!("M{} {}H{}Q{} {} {x} {}Q{} {} {} {}Z", x - 12.0, y - 7.0, x + 12.0, x + 12.0, y + 9.0, y + 9.0, x - 12.0, y + 9.0, x - 12.0, y - 7.0), INK);
            lens(a) + &lens(b) + &line(&format!("M{} {}H{}", a - 13.0, y - 6.0, b + 13.0), INK, 4.0) + &shine(a, "#8a93c4") + &shine(b, "#8a93c4")
        }
        "kinh-mot-mat" => {
            let chain = format!("M{} {}q8 12 2 26", b + 9.0, y + 6.0);
            fill(&ring(b, 11.0), "#ffffff40") + &line(&ring(b, 11.0), "#b98500", 3.0) + &line(&chain, "#e0a800", 2.0) + &shine(b, "#ffffff")
        }
        "kinh-boi" => {
            let strap = format!("M{} {y}H{}M{} {y}H{}", a - 26.0, a - 13.0, b + 13.0, b + 26.0);
            let lens = |x: f64| fill(&oval(x, y, 12.5, 11.0), "#9fe0ff99") + &line(&oval(x, y, 12.5, 11.0), "#ff6a4d", 4.0) + &shine(x, "#ffffff");
            line(&strap, "#c23a22", 5.0) + &lens(a) + &lens(b) + &line(&bridge(12.5, 0.0), "#ff6a4d", 4.0)
        }
        "kinh-tim" => {
            let heart = |x: f64| {
                let at = |dx: f64, dy: f64| format!("{} {}", x + dx, y + dy);
                let right = [at(3.0, -12.0), at(13.0, -12.0), at(13.0, -4.0), at(13.0, 2.0), at(5.0, 7.0), at(0.0, 12.0)];
                let left = [at(-5.0, 7.0), at(-13.0, 2.0), at(-13.0, -4.0), at(-13.0, -12.0), at(-3.0, -12.0), at(0.0, -5.0)];
                format!("M{}C{}C{}Z", at(0.0, 12.0), left.join(" "), right.join(" "))
            };
            let lens = |x: f64| fill(&heart(x), "#ff8fc099") + &line(&heart(x), "#e0356f", 3.0) + &shine(x, "#ffffff");
            lens(a) + &lens(b)
        }
        "kinh-pixel" => {
            let bar = format!("M{} {}H{}V{}H{}Z", a - 16.0, y - 9.0, b + 16.0, y - 4.0, a - 16.0);
            let lens = |x: f64| fill(&format!("M{} {}H{}V{}H{}V{}H{}V{}H{}Z", x - 11.0, y - 5.0, x + 11.0, y + 3.0, x + 7.0, y + 7.0, x - 7.0, y + 3.0, x - 11.0), INK);
            let glint = |x: f64| fill(&format!("M{} {}h4v4h-4ZM{} {y}h4v4h-4Z", x - 8.0, y - 4.0, x - 4.0), "#ffffff");
            fill(&bar, INK) + &lens(a) + &lens(b) + &glint(a) + &glint(b)
        }
        "kinh-sao" => {
            let shape = |x: f64| format!("M{x} {}l4.4 7.9l8.9 1.8l-6.2 6.6l1.1 9l-8.2 -3.8l-8.2 3.8l1.1 -9l-6.2 -6.6l8.9 -1.8Z", y - 14.0);
            let lens = |x: f64| fill(&shape(x), "#ffe27a99") + &line(&shape(x), "#e0a800", 3.0) + &shine(x, "#ffffff");
            line(&bridge(11.0, -2.0), "#e0a800", 3.0) + &lens(a) + &lens(b)
        }
        "kinh-3d" => {
            let pane = |x: f64| format!("M{} {}h21v16h-21Z", x - 10.5, y - 8.0);
            let arms = format!("M{} {}h-5M{} {}h5M{} {}H{}", a - 11.0, y - 5.0, b + 11.0, y - 5.0, a + 11.0, y - 4.0, b - 11.0);
            let frame = pane(a) + &pane(b) + &arms;
            line(&frame, "#8b97bd", 6.4) + &fill(&pane(a), "#ff4f5fa6") + &fill(&pane(b), "#29b6f6a6") + &line(&frame, "#ffffff", 3.4)
        }
        "kinh-mat-meo" => {
            let lens = |x: f64, way: f64| {
                let at = |dx: f64, dy: f64| format!("{} {}", x + dx * way, y + dy);
                let rim = format!("M{}Q{} {}Q{} {}Q{} {}Z", at(-11.0, -5.0), at(3.0, -9.0), at(17.0, -13.0), at(15.0, 9.0), at(1.0, 9.0), at(-12.0, 8.0), at(-11.0, -5.0));
                let gem = oval(x + 12.6 * way, y - 8.4, 1.6, 1.6);
                fill(&rim, "#ffd5e580") + &line(&rim, "#c22f68", 3.6) + &fill(&gem, "#ffe98f")
            };
            line(&bridge(11.0, -3.0), "#c22f68", 3.6) + &lens(a, -1.0) + &lens(b, 1.0)
        }
        "kinh-hoa" => {
            let petals = |x: f64, down: f64, r: f64| [(0.0, -11.4), (9.9, -5.7), (9.9, 5.7), (0.0, 11.4), (-9.9, 5.7), (-9.9, -5.7)].map(|(dx, dy)| oval(x + dx, y + dy + down, r, r)).concat();
            let lens = |x: f64| fill(&petals(x, 1.4, 5.0), "#c24c86") + &fill(&petals(x, 0.0, 4.6), "#ff9fc8") + &fill(&ring(x, 7.6), "#fff8dc4d") + &line(&ring(x, 7.6), "#ffd21f", 2.8);
            line(&bridge(12.0, -2.0), "#c24c86", 3.0) + &lens(a) + &lens(b)
        }
        "kinh-cau-vong" => {
            let puffs = |x: f64, down: f64| oval(x - 5.0, y + 12.0 + down, 5.0, 3.8) + &oval(x + 5.0, y + 12.0 + down, 5.0, 3.8) + &oval(x, y + 10.5 + down, 4.6, 4.2);
            let rings = |x: f64| line(&ring(x, 13.0), "#ff5f6d", 2.6) + &line(&ring(x, 10.8), "#ffd21f", 2.6) + &line(&ring(x, 8.6), "#4cc3ff", 2.6);
            let lens = |x: f64| rings(x) + &fill(&puffs(x, 1.8), "#a9bce0") + &fill(&puffs(x, 0.0), "#ffffff") + &shine(x, "#ffffff");
            line(&bridge(13.0, -2.0), "#ff5f6d", 2.6) + &lens(a) + &lens(b)
        }
        _ => String::new(),
    }
}
