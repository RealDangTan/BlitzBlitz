//! Kiểu của một món: phông chữ, nét viền, nền, và hai đầu mũi tên. Bản ghi chỉ giữ tên ngắn; ở đây là danh sách để chọn,
//! và cách đổi tên đó thành thứ để vẽ.

use blitz_core::model::{BoardItem, Hue, ItemKind};
use blitz_core::paint::Paint;
use blitz_core::{shape, vi};

/// Một phông chữ trên board.
#[derive(Debug, PartialEq)]
pub struct Font {
    pub key: &'static str,
    /// Tên phông, viết như nhau ở mọi ngôn ngữ.
    pub name: &'static str,
    pub css: &'static str,
    pub weight: u16,
    pub line: f64,
    /// Chữ của phông này rộng gấp mấy lần chữ của phông app.
    pub wide: f64,
}

/// Nunito là phông của app. Hai phông cuối quen thuộc trên các board brainstorm, và cả bốn đều có đủ dấu tiếng Việt.
pub static FONTS: [Font; 4] = [
    Font { key: "", name: "Nunito", css: "Nunito, sans-serif", weight: 800, line: 1.2, wide: 1.0 },
    Font { key: "hand", name: "Patrick Hand", css: "'Patrick Hand', 'Segoe Print', cursive", weight: 400, line: 1.2, wide: 0.86 },
    Font { key: "inter", name: "Inter", css: "Inter, Nunito, sans-serif", weight: 600, line: 1.25, wide: 1.06 },
    Font { key: "marker", name: "Shantell Sans", css: "'Shantell Sans', 'Patrick Hand', cursive", weight: 600, line: 1.25, wide: 1.06 },
];

impl Font {
    /// Phông của món này. Phông của một bản app mới hơn thì hiện bằng phông của app.
    pub fn of(i: &BoardItem) -> &'static Font {
        let key = if i.hand { "hand" } else { i.font.as_str() };
        FONTS.iter().find(|f| f.key == key).unwrap_or(&FONTS[0])
    }

    /// Đổi phông của món. Chữ viết tay có ô riêng trong bản ghi, để bản app cũ vẫn hiện đúng.
    pub fn wear(key: &str, i: &mut BoardItem) {
        i.hand = key == "hand";
        i.font = if i.hand { String::new() } else { key.to_owned() };
    }

    /// Bề cao một dòng so với cỡ chữ. Chữ viết tay cỡ to thì các dòng sít lại.
    pub fn leading(&self, size: f64) -> f64 {
        if self.key == "hand" && size > 24.0 { 1.1 } else { self.line }
    }

    /// Phần CSS của chữ cỡ `size`.
    pub fn look(&self, size: f64) -> String {
        format!("font-family: {}; font-weight: {}; line-height: {}; font-size: {size}px", self.css, self.weight, self.leading(size))
    }
}

/// Các cách canh chữ.
pub const ALIGNS: [(&str, &str); 3] = [("left", vi!("Canh trái")), ("center", vi!("Canh giữa")), ("right", vi!("Canh phải"))];

fn side(word: &str, other: &'static str) -> &'static str {
    ALIGNS.iter().map(|(k, _)| *k).find(|k| *k == word).unwrap_or(other)
}

/// Chữ của món này canh về đâu. Chưa chọn thì hình canh giữa, chữ và ghi chú canh trái.
pub fn aligned(i: &BoardItem) -> &'static str {
    side(&i.align, if i.kind == ItemKind::Shape { "center" } else { "left" })
}

/// Dòng chữ đứng ở đâu trong chỗ còn thừa: 0 là sát trái, 1 là sát phải.
pub fn lean(align: &str) -> f64 {
    match align {
        "center" => 0.5,
        "right" => 1.0,
        _ => 0.0,
    }
}

/// Các kiểu nét. Mũi tên dùng ba kiểu đầu, viền hình dùng cả bốn.
pub const LINES: [(&str, &str); 4] = [("", vi!("Nét liền")), ("dash", vi!("Nét đứt")), ("dot", vi!("Nét chấm")), ("none", vi!("Không viền"))];
/// Độ dày viền của hình, và của mũi tên. 0 trong bản ghi là số thứ hai.
pub const RIMS: [f64; 3] = [2.0, 3.0, 5.0];
pub const THICKS: [f64; 3] = [2.0, 3.0, 5.0];
/// Cỡ chữ trong hình, và của món chữ.
pub const LETTERS: [(f64, &str); 4] = [(14.0, vi!("Chữ nhỏ")), (17.0, vi!("Chữ vừa")), (24.0, vi!("Chữ to")), (34.0, vi!("Chữ rất to"))];
pub const HEADINGS: [(f64, &str); 4] = [(18.0, vi!("Chữ nhỏ")), (26.0, vi!("Chữ vừa")), (42.0, vi!("Chữ to")), (64.0, vi!("Chữ rất to"))];

/// Món `i` mặc kiểu của `from`: hình, màu, viền, phông, cách canh chữ, nét và hai đầu. Chỗ đứng, cỡ khung và chữ của `i` giữ nguyên.
pub fn dress(from: &BoardItem, i: BoardItem) -> BoardItem {
    let BoardItem { look, hue, paint, ink, line, rim, hollow, raw, font, hand, align, size, start, end, .. } = from.clone();
    BoardItem { look, hue, paint, ink, line, rim, hollow, raw, font, hand, align, size, start, end, ..i }
}

/// Chấm màu của Mood board. Nó là màu mẫu, nên màu của nó nằm thẳng trong `ink`.
fn is_dot(i: &BoardItem) -> bool {
    i.kind == ItemKind::Shape && i.look == "dot"
}

/// Tô món bằng một màu có sẵn. `None` là không màu.
pub fn wash(i: &mut BoardItem, hue: Option<Hue>) {
    match hue {
        Some(hue) if is_dot(i) => i.ink = Paint::of(hue).code(),
        _ => i.hue = hue,
    }
    i.paint.clear();
}

/// Tô món bằng màu tự chọn. Mã màu không đọc được thì giữ màu cũ.
pub fn wash_own(i: &mut BoardItem, code: &str) {
    let Some(paint) = Paint::read(code) else { return };
    if is_dot(i) {
        i.ink = paint.code();
    } else {
        (i.hue, i.paint) = (Some(paint.nearest()), paint.code());
    }
}

/// Màu món đang mang, cho hàng chọn màu: tên màu có sẵn, hoặc `own` cùng mã của màu tự chọn.
pub fn washed(i: &BoardItem) -> (&'static str, String) {
    if is_dot(i) {
        let ready = Hue::PICK.into_iter().find(|h| Paint::of(*h).code() == i.ink);
        return match (ready, Paint::read(&i.ink)) {
            (Some(hue), _) => (hue.as_str(), String::new()),
            (None, Some(paint)) => ("own", paint.code()),
            (None, None) => ("gray", String::new()),
        };
    }
    match Paint::read(&i.paint) {
        Some(paint) => ("own", paint.code()),
        None => (i.hue.map_or("gray", |h| h.as_str()), String::new()),
    }
}

fn line(word: &str) -> &'static str {
    LINES.iter().map(|(k, _)| *k).find(|k| *k == word).unwrap_or("")
}

/// `stroke-dasharray` của một kiểu nét. Đầu nét bo tròn nên mỗi gạch dài thêm đúng một bề dày, và gạch dài 0 là một chấm.
pub fn dashes(line: &str, thick: f64) -> String {
    let part = |k: f64| (thick * k * 100.0).round() / 100.0;
    match line {
        "dash" => format!("{} {}", part(2.4), part(2.8)),
        "dot" => format!("0 {}", part(2.2)),
        _ => "none".into(),
    }
}

/// Viền, nền và chữ của một hình.
#[derive(Clone, Debug, PartialEq)]
pub struct Skin {
    pub line: &'static str,
    /// Độ dày viền. 0 là không viền.
    pub rim: f64,
    /// Màu viền `#rrggbb`. Trống thì theo màu của hình.
    pub ink: String,
    pub hollow: bool,
    /// Hình trơn: phẳng, và góc nào cũng nhọn.
    pub raw: bool,
    pub font: &'static Font,
    pub size: f64,
    /// Chữ canh về đâu: `left`, `center`, `right`.
    pub align: &'static str,
}

impl Default for Skin {
    fn default() -> Self {
        Skin { line: "", rim: RIMS[1], ink: String::new(), hollow: false, raw: false, font: &FONTS[0], size: LETTERS[1].0, align: "center" }
    }
}

impl Skin {
    pub fn read(i: &BoardItem) -> Skin {
        let or = |v: f64, other: f64| if v > 0.0 { v } else { other };
        // Icon chỉ có nét, bỏ nét thì không còn gì để thấy.
        let line = match line(&i.line) {
            "none" if shape::icon(&i.look).is_some() => "",
            line => line,
        };
        Skin {
            line,
            rim: if line == "none" { 0.0 } else { or(i.rim, RIMS[1]) },
            ink: i.ink.clone(),
            hollow: i.hollow,
            raw: i.raw,
            font: Font::of(i),
            size: or(i.size, LETTERS[1].0),
            align: side(&i.align, "center"),
        }
    }

    /// Bề cao một dòng chữ.
    pub fn step(&self) -> f64 {
        self.font.leading(self.size) * self.size
    }

    /// Đáy dày như mọi nút của app. Hình trơn, hình viền đứt, không viền hay không nền thì phẳng.
    pub fn lip(&self) -> f64 {
        if self.line.is_empty() && !self.hollow && !self.raw { 3.0 } else { 0.0 }
    }

    /// `stroke-linejoin` của viền.
    pub fn join(&self) -> &'static str {
        if self.raw { "miter" } else { "round" }
    }
}

/// Một đầu của mũi tên trông ra sao.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    None,
    Arrow,
    Triangle,
    Circle,
    Diamond,
    Bar,
}

impl Cap {
    /// Tên trong bản ghi, và tên trên màn hình.
    pub const ALL: [(Cap, &'static str, &'static str); 6] = [
        (Cap::None, "none", vi!("Đầu trơn")),
        (Cap::Arrow, "arrow", vi!("Mũi tên hở")),
        (Cap::Triangle, "triangle", vi!("Tam giác")),
        (Cap::Circle, "circle", vi!("Chấm tròn")),
        (Cap::Diamond, "diamond", vi!("Hình thoi")),
        (Cap::Bar, "bar", vi!("Vạch ngang")),
    ];

    fn read(word: &str, other: Cap) -> Cap {
        Cap::ALL.iter().find(|(_, w, _)| *w == word).map_or(other, |(cap, ..)| *cap)
    }

    /// Đuôi và mũi của một mũi tên.
    pub fn both(i: &BoardItem) -> (Cap, Cap) {
        (Cap::read(&i.start, Cap::None), Cap::read(&i.end, Cap::Triangle))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_is_kept_where_an_older_app_can_read_it() {
        let mut i = BoardItem::default();
        assert_eq!(Font::of(&i).name, "Nunito");
        Font::wear("hand", &mut i);
        assert_eq!((i.hand, i.font.as_str(), Font::of(&i).name), (true, "", "Patrick Hand"));
        Font::wear("inter", &mut i);
        assert_eq!((i.hand, i.font.as_str(), Font::of(&i).name), (false, "inter", "Inter"));
        i.font = "phông lạ".into();
        assert_eq!(Font::of(&i).name, "Nunito");
    }

    #[test]
    fn dressing_keeps_the_place_and_the_words() {
        let from = BoardItem { look: "star".into(), line: "dot".into(), font: "inter".into(), align: "right".into(), hollow: true, raw: true, x: 9.0, text: "cũ".into(), ..BoardItem::default() };
        let now = dress(&from, BoardItem { id: "a".into(), x: 1.0, w: 50.0, text: "mới".into(), ..BoardItem::default() });
        assert_eq!((now.id.as_str(), now.x, now.w, now.text.as_str()), ("a", 1.0, 50.0, "mới"));
        assert_eq!((now.look.as_str(), now.line.as_str(), now.font.as_str(), now.hollow, now.raw), ("star", "dot", "inter", true, true));
        assert_eq!(now.align, "right");
    }

    #[test]
    fn words_line_up_as_before_until_someone_chooses() {
        let item = |kind, align: &str| BoardItem { kind, align: align.into(), ..BoardItem::default() };
        assert_eq!([ItemKind::Shape, ItemKind::Text, ItemKind::Note].map(|kind| aligned(&item(kind, ""))), ["center", "left", "left"]);
        assert_eq!((aligned(&item(ItemKind::Shape, "left")), aligned(&item(ItemKind::Note, "right"))), ("left", "right"));
        // Cách canh của một bản app mới hơn thì hiện như chưa chọn.
        assert_eq!((aligned(&item(ItemKind::Shape, "justify")), Skin::read(&item(ItemKind::Shape, "justify")).align), ("center", "center"));
        assert_eq!(["left", "center", "right"].map(lean), [0.0, 0.5, 1.0]);
    }

    #[test]
    fn a_record_from_before_reads_without_the_new_field() {
        let old: BoardItem = serde_json::from_str(r#"{"id":"a","kind":"shape","text":"Mở app","font":"inter"}"#).unwrap();
        assert_eq!((old.align.as_str(), aligned(&old), old.text.as_str()), ("", "center", "Mở app"));
    }

    #[test]
    fn a_free_colour_goes_away_with_a_ready_one() {
        let mut i = BoardItem { hue: Some(Hue::Mint), ..BoardItem::default() };
        wash_own(&mut i, "#1B3A2A");
        assert_eq!((washed(&i), i.hue.is_some()), (("own", "#1b3a2a".into()), true));
        wash_own(&mut i, "xanh");
        assert_eq!(i.paint, "#1b3a2a");
        assert_eq!(dress(&i, BoardItem::default()).paint, i.paint);
        wash(&mut i, Some(Hue::Pink));
        assert_eq!((washed(&i), i.paint.as_str()), (("pink", String::new()), ""));
    }

    #[test]
    fn a_colour_dot_keeps_its_colour_as_ink() {
        let mut i = BoardItem { kind: ItemKind::Shape, look: "dot".into(), ink: "#7a4b2a".into(), ..BoardItem::default() };
        assert_eq!(washed(&i), ("own", "#7a4b2a".into()));
        wash(&mut i, Some(Hue::Sky));
        assert_eq!((i.ink.as_str(), i.hue, washed(&i)), ("#4cc3ff", None, ("sky", String::new())));
        wash_own(&mut i, "#123456");
        assert_eq!((i.ink.as_str(), i.paint.as_str()), ("#123456", ""));
    }

    #[test]
    fn a_shape_without_any_style_looks_as_before() {
        assert_eq!(Skin::read(&BoardItem::default()), Skin::default());
        assert_eq!(Skin::default().lip(), 3.0);
    }

    #[test]
    fn a_raw_shape_is_flat_but_keeps_its_border() {
        let skin = Skin::read(&BoardItem { raw: true, ..BoardItem::default() });
        assert_eq!((skin.lip(), skin.join(), skin.rim), (0.0, "miter", RIMS[1]));
    }

    #[test]
    fn an_icon_always_keeps_its_lines() {
        let item = |look: &str| BoardItem { kind: ItemKind::Shape, look: look.into(), line: "none".into(), ..BoardItem::default() };
        assert_eq!((Skin::read(&item("star")).rim, Skin::read(&item("icon:server")).rim), (0.0, 3.0));
    }

    #[test]
    fn arrows_from_before_keep_their_ends() {
        let mut i = BoardItem::default();
        assert_eq!(Cap::both(&i), (Cap::None, Cap::Triangle));
        (i.start, i.end) = ("circle".into(), "none".into());
        assert_eq!(Cap::both(&i), (Cap::Circle, Cap::None));
    }

    #[test]
    fn dashes_grow_with_the_line() {
        assert_eq!((dashes("", 3.0), dashes("dash", 3.0), dashes("dot", 5.0)), ("none".into(), "7.2 8.4".into(), "0 11".into()));
    }
}
