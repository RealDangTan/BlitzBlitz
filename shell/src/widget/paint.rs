//! Nét vẽ của widget trên điện thoại. Rust tính chỗ, màu và chữ; `Painter.kt` chỉ vẽ lại đúng danh sách này, nên bố cục
//! thử được trên PC. Đơn vị là px của bản vẽ, mỗi nơi vẽ tự phóng ra cho vừa ô của nó.

use super::Tap;
use blitz_core::{Hue, Priority, t};
use serde::Serialize;

/// Một màu cho bản sáng và bản tối, dạng `0xAARRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Ink(pub u32, pub u32);

impl Ink {
    /// Cùng màu ở cả hai bản.
    pub const fn both(rgb: u32) -> Ink {
        Ink(0xff00_0000 | rgb, 0xff00_0000 | rgb)
    }

    /// Nhạt đi, từ 0 là không thấy tới 1 là như cũ.
    pub fn fade(self, by: f32) -> Ink {
        let one = |c: u32| (c & 0x00ff_ffff) | ((((c >> 24) as f32 * by) as u32) << 24);
        Ink(one(self.0), one(self.1))
    }
}

impl From<(u32, u32)> for Ink {
    /// Cặp `rrggbb` của bản sáng và bản tối.
    fn from((day, night): (u32, u32)) -> Ink {
        Ink(0xff00_0000 | day, 0xff00_0000 | night)
    }
}

pub const WHITE: Ink = Ink::both(0xffffff);

/// Nơi duy nhất giữ mọi màu của app.
const CSS: &str = include_str!("../../../ui/app/assets/bz.css");

/// Màu `name` mà bộ chọn `scope` đặt trong bz.css. Dòng sau thắng dòng trước, nên có `light-dark()` thì lấy cả hai.
fn css(scope: &str, name: &str) -> Option<Ink> {
    let bodies = CSS.lines().filter_map(|l| l.strip_prefix(scope)?.strip_prefix('{')?.strip_suffix('}'));
    let value = |body: &'static str| body.split(';').find_map(|d| d.split_once(':').filter(|(k, _)| *k == name)).map(|(_, v)| v);
    let value = bodies.filter_map(value).next_back()?;
    let hex = |s: &str| u32::from_str_radix(s.trim().strip_prefix('#')?, 16).ok().map(|n| 0xff00_0000 | n);
    match value.strip_prefix("light-dark(") {
        Some(pair) => pair.strip_suffix(')')?.split_once(',').and_then(|(a, b)| Some(Ink(hex(a)?, hex(b)?))),
        None => hex(value).map(|c| Ink(c, c)),
    }
}

/// Màu gõ sai tên thì ra xám, và test `every_colour_is_in_the_css` sẽ báo.
const LOST: Ink = Ink::both(0x808080);

/// Màu chung, như `--paper`.
pub fn var(name: &str) -> Ink {
    css(":root", name).unwrap_or(LOST)
}

/// Màu của một Hue, như `--face`.
pub fn tone(hue: Hue, name: &str) -> Ink {
    css(&format!("[data-hue=\"{}\"]", hue.as_str()), name).unwrap_or(LOST)
}

pub fn priority(p: Priority) -> Ink {
    css(&format!("[data-priority=\"{}\"]", p.as_str()), "--pr").unwrap_or(LOST)
}

/// Chỗ và cỡ: trái, trên, rộng, cao.
pub type Area = [f32; 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Font {
    Baloo,
    Nunito,
    Hand,
}

type Strokes = &'static [(&'static str, bool)];

/// Icon đứng trước chữ, cả hai canh giữa như một cụm.
#[derive(Clone, Debug, Serialize)]
pub struct Glyph {
    strokes: Strokes,
    size: f32,
    gap: f32,
    line: Ink,
    wide: f32,
}

#[derive(Clone, Debug, Serialize)]
pub struct Text {
    at: Area,
    text: String,
    font: Font,
    size: f32,
    /// Bề cao một dòng.
    line: f32,
    /// Nhiều nhất bấy nhiêu dòng, dài hơn thì có dấu ba chấm.
    rows: usize,
    ink: Ink,
    /// 0 là sát trái, 0.5 là giữa, 1 là sát phải.
    side: f32,
    /// Nằm giữa theo bề cao của `at`, thay vì bắt đầu từ trên.
    middle: bool,
    /// Một dòng mà không đủ chỗ thì chữ nhỏ lại, nhiều nhất tới cỡ này.
    least: f32,
    strike: bool,
    glyph: Option<Glyph>,
}

impl Text {
    pub fn new(at: Area, text: impl Into<String>, font: Font, size: f32, line: f32, ink: Ink) -> Text {
        let text = text.into();
        Text { at, text, font, size, line, rows: 1, ink, side: 0.0, middle: false, least: size, strike: false, glyph: None }
    }

    pub fn rows(self, rows: usize) -> Text {
        Text { rows, ..self }
    }

    pub fn side(self, side: f32) -> Text {
        Text { side, ..self }
    }

    pub fn middle(self) -> Text {
        Text { middle: true, ..self }
    }

    pub fn shrink(self, least: f32) -> Text {
        Text { least, ..self }
    }

    pub fn strike(self, strike: bool) -> Text {
        Text { strike, ..self }
    }

    pub fn icon(self, name: &str, size: f32, gap: f32, wide: f32) -> Text {
        let glyph = Some(Glyph { strokes: super::icons::paths(name), size, gap, line: self.ink, wide });
        Text { glyph, ..self }
    }
}

/// Một nét vẽ, theo thứ tự từ dưới lên trên.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Op {
    /// Nhớ cách vẽ đang dùng, xoay quanh một điểm (độ, x, y), dời gốc và phóng (x, y, mấy lần), rồi chỉ vẽ trong khung bo
    /// góc (trái, trên, rộng, cao, góc). `Pop` lấy lại cách vẽ cũ.
    Push { turn: [f32; 3], shift: [f32; 3], clip: Option<[f32; 5]> },
    /// Như `Push`, cho hình lấy từ SVG: dời gốc (x, y), phóng riêng từng chiều, số âm là lật gương, rồi chỉ vẽ bên trong một
    /// đường SVG.
    Bend { shift: [f32; 2], scale: [f32; 2], clip: Option<String> },
    Pop,
    /// Hình chữ nhật bo góc.
    Block { at: Area, r: f32, fill: Ink },
    /// Nét SVG.
    Path { d: String, fill: Option<Ink>, line: Option<Ink>, wide: f32 },
    Text(Text),
    /// Ảnh trong máy, phủ kín khung.
    Image { at: Area, r: f32, file: String },
}

/// Một chỗ bấm được.
#[derive(Clone, Debug, Serialize)]
pub struct Spot {
    pub at: Area,
    /// Cho trình đọc màn hình.
    pub say: String,
    pub tap: Tap,
}

/// Mặt giấy của một widget: những gì đã vẽ và những chỗ bấm được.
#[derive(Clone, Debug, Default)]
pub struct Pen {
    pub ops: Vec<Op>,
    pub taps: Vec<Spot>,
}

/// Hình bầu dục, dạng nét SVG.
pub fn oval(cx: f32, cy: f32, rx: f32, ry: f32) -> String {
    format!("M{} {cy}a{rx} {ry} 0 1 0 {} 0a{rx} {ry} 0 1 0 {} 0z", cx - rx, 2.0 * rx, -2.0 * rx)
}

const ZET: &str = "M29.5 19.1Q34 8 46 8L62 8Q74 8 69.9 19.3L69.1 21.7Q65 33 76 34.4L78 34.6Q89 36 82.1 45.8L56.9 81.2Q50 91 44 90.5L43 90.5Q37 90 40.7 79L41.3 77Q45 66 33.1 64.6L23.9 63.4Q12 62 16.5 50.9Z";

impl Pen {
    pub fn push(&mut self, turn: [f32; 3], shift: [f32; 3], clip: Option<[f32; 5]>) {
        self.ops.push(Op::Push { turn, shift, clip });
    }

    pub fn pop(&mut self) {
        self.ops.push(Op::Pop);
    }

    pub fn block(&mut self, at: Area, r: f32, fill: Ink) {
        self.ops.push(Op::Block { at, r, fill });
    }

    /// Khối có viền và đáy dày, như mọi nút và thẻ của app.
    pub fn plate(&mut self, at: Area, r: f32, fill: Ink, rim: Ink, line: f32, foot: f32) {
        let [x, y, w, h] = at;
        self.block(at, r, rim);
        self.block([x + line, y + line, w - 2.0 * line, h - line - foot], r - line, fill);
    }

    pub fn path(&mut self, d: impl Into<String>, fill: Option<Ink>, line: Option<Ink>, wide: f32) {
        self.ops.push(Op::Path { d: d.into(), fill, line, wide });
    }

    pub fn text(&mut self, text: Text) {
        self.ops.push(Op::Text(text));
    }

    pub fn image(&mut self, at: Area, r: f32, file: String) {
        self.ops.push(Op::Image { at, r, file });
    }

    pub fn tap(&mut self, at: Area, say: impl Into<String>, tap: Tap) {
        self.taps.push(Spot { at, say: say.into(), tap });
    }

    /// Icon của app, `size` là cạnh ô vuông của nó.
    #[allow(clippy::too_many_arguments)]
    pub fn icon(&mut self, name: &str, x: f32, y: f32, size: f32, fill: Option<Ink>, line: Ink, wide: f32) {
        self.push([0.0; 3], [x, y, size / 24.0], None);
        for (d, bare) in super::icons::paths(name) {
            self.path(*d, fill.filter(|_| !bare), Some(line), wide);
        }
        self.pop();
    }

    /// Nút có icon và chữ ở giữa.
    pub fn button(&mut self, at: Area, hue: Hue, icon: &str, label: &str, tap: Tap) {
        let [x, y, w, h] = at;
        self.plate(at, 16.0, tone(hue, "--face"), tone(hue, "--edge"), 2.0, 6.0);
        let inside = [x + 8.0, y + 2.0, w - 16.0, h - 8.0];
        let text = Text::new(inside, label, Font::Baloo, 18.0, 21.0, tone(hue, "--hink"));
        self.text(text.side(0.5).middle().shrink(13.0).icon(icon, 20.0, 8.0, 3.2));
        self.tap(at, label, tap);
    }

    /// Ô tick, `size` là cạnh ô. Chỗ bấm luôn là 40 px quanh nó. Đã xong thì bấm là hoàn tác.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(&mut self, x: f32, y: f32, size: f32, p: Priority, title: &str, done: bool, tap: Tap) {
        let (bx, by) = (x + (40.0 - size) / 2.0, y + (40.0 - size) / 2.0);
        if done {
            self.plate([bx, by, size, size], 8.0, tone(Hue::Mint, "--face"), tone(Hue::Mint, "--edge"), 2.0, 2.0);
            let at = (size - 15.0) / 2.0;
            self.icon("check", bx + at, by + at, 15.0, None, tone(Hue::Mint, "--hink"), 3.6);
        } else {
            self.plate([bx, by, size, size], 8.0, var("--paper"), priority(p), 3.0, 3.0);
        }
        let say = if done { t!("Hoàn tác: {title}", title) } else { t!("Đánh dấu xong: {title}", title) };
        self.tap([x, y, 40.0, 40.0], say, tap);
    }

    /// Zét, trong một ô vuông cạnh `size`. Vui thì nhún lên và giơ hai tay.
    pub fn zet(&mut self, x: f32, y: f32, size: f32, happy: bool, hands: bool) {
        let k = size / 112.0;
        let ink = Ink::both(0x23284a);
        let turn = if happy { [-7.0, x + size / 2.0, y + size / 2.0] } else { [0.0; 3] };
        let lift = if happy { 12.0 * k } else { 0.0 };
        self.push(turn, [x + 4.0 * k, y + 5.0 * k - lift, k], None);
        self.push([0.0; 3], [0.0, 6.0, 1.0], None);
        self.path(ZET, Some(Ink::both(0xe0a800)), None, 0.0);
        self.pop();
        self.path(ZET, Some(Ink::both(0xffd21f)), None, 0.0);
        self.path("M38 15h22", None, Some(Ink::both(0xfff3b8)), 5.0);
        if happy {
            self.path("M37 48.5q5.5 -9 11 0M54 48.5q5.5 -9 11 0", None, Some(ink), 4.0);
        } else {
            for (cx, shine) in [(42.5, 44.0), (59.5, 61.0)] {
                self.path(oval(cx, 46.0, 4.6, 7.8), Some(ink), None, 0.0);
                self.path(oval(shine, 43.0, 1.7, 1.7), Some(WHITE), None, 0.0);
            }
        }
        if hands {
            let at = if happy { [(6.0, 24.0), (97.0, 12.0)] } else { [(7.0, 50.0), (96.0, 25.0)] };
            for (cx, cy) in at {
                self.path(oval(cx, cy, 7.5, 7.5), Some(Ink::both(0xffae00)), None, 0.0);
            }
        }
        self.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_colour_is_in_the_css() {
        for name in ["--paper", "--page", "--line", "--line-2", "--line-3", "--ink", "--ink-2", "--ink-3", "--ink-4", "--blue", "--red", "--green", "--violet"] {
            assert!(css(":root", name).is_some(), "{name}");
        }
        for hue in Hue::PICK.into_iter().chain([Hue::Gray]) {
            for name in ["--face", "--edge", "--hink", "--tint", "--halo", "--light", "--tink", "--fill"] {
                assert_ne!(tone(hue, name), LOST, "{} {name}", hue.as_str());
            }
        }
        for p in Priority::ALL {
            assert_ne!(priority(p), LOST, "{}", p.as_str());
        }
    }

    #[test]
    fn a_colour_knows_its_dark_side() {
        assert_eq!(var("--paper"), Ink(0xffff_ffff, 0xff1e_2239));
        assert_eq!(tone(Hue::Sky, "--face"), Ink::both(0x4cc3ff));
        assert_eq!(WHITE.fade(0.5), Ink(0x7fff_ffff, 0x7fff_ffff));
    }
}
