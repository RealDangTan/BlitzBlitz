//! Đổi từ CSS mà trình duyệt đã tính xong sang SVG: màu, khung bo góc, bóng, phép xoay, và chữ đã chia dòng. Chỉ có chữ
//! vào và chữ ra, không đụng tới trang.

use crate::geo::{Rect, num};

/// Số viết gọn trong SVG.
pub fn n(v: f64) -> String {
    num((v * 100.0).round() / 100.0).to_string()
}

pub fn px(v: &str) -> f64 {
    v.trim().trim_end_matches("px").parse().unwrap_or(0.0)
}

/// Chữ đặt được vào SVG. Ký tự điều khiển làm hỏng cả file nên bỏ đi.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out += "&amp;",
            '<' => out += "&lt;",
            '>' => out += "&gt;",
            '"' => out += "&quot;",
            '\t' | '\n' | '\r' => out.push(' '),
            '\u{fffe}' | '\u{ffff}' => {}
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

// ---- Màu

#[derive(Clone, Debug, PartialEq)]
pub struct Color {
    pub code: String,
    pub alpha: f64,
}

/// Màu mà trình duyệt đã tính ra, như `rgb(37, 96, 240)`. `None` khi không có màu hoặc trong suốt hẳn.
pub fn color(css: &str) -> Option<Color> {
    let (kind, rest) = css.trim().split_once('(')?;
    let parts: Vec<&str> = rest.trim_end_matches(')').split([',', ' ', '/']).filter(|p| !p.is_empty()).collect();
    // `color(srgb …)` tính mỗi kênh từ 0 tới 1, còn `rgb(…)` thì tới 255.
    let (channels, most) = match (kind, parts.split_first()) {
        ("rgb" | "rgba", _) => (&parts[..], 1.0),
        ("color", Some((&"srgb", rest))) => (rest, 255.0),
        _ => return None,
    };
    let part = |i: usize| channels.get(i)?.parse::<f64>().ok();
    let one = |i: usize| part(i).map(|v| (v * most).round().clamp(0.0, 255.0) as u8);
    let alpha = part(3).unwrap_or(1.0);
    (alpha > 0.0).then_some(Color { code: format!("#{:02x}{:02x}{:02x}", one(0)?, one(1)?, one(2)?), alpha })
}

/// Màu viết thành thuộc tính `name`, là `fill` hoặc `stroke`.
pub fn paint(name: &str, color: Option<&Color>) -> String {
    match color {
        None => format!(" {name}=\"none\""),
        Some(Color { code, alpha }) if *alpha < 1.0 => format!(" {name}=\"{code}\" {name}-opacity=\"{}\"", n(*alpha)),
        Some(Color { code, .. }) => format!(" {name}=\"{code}\""),
    }
}

// ---- Khung bo góc

/// Bán kính ngang và dọc của bốn góc: trên trái, trên phải, dưới phải, dưới trái.
pub type Corners = [(f64, f64); 4];

/// Một góc viết trong CSS: `14px`, `50%`, hoặc hai số cho ngang và dọc.
pub fn corner(css: &str, r: &Rect) -> (f64, f64) {
    let mut parts = css.split_whitespace();
    let read = |v: &str, side: f64| v.strip_suffix('%').map_or_else(|| px(v), |p| p.parse::<f64>().unwrap_or(0.0) / 100.0 * side);
    let x = parts.next().unwrap_or_default();
    (read(x, r.w), read(parts.next().unwrap_or(x), r.h))
}

/// Khung thụt vào `by`: trên, phải, dưới, trái. Số âm thì nới ra.
pub fn inset(r: &Rect, by: [f64; 4]) -> Rect {
    let [top, right, bottom, left] = by;
    Rect { x: r.x + left, y: r.y + top, w: (r.w - left - right).max(0.0), h: (r.h - top - bottom).max(0.0) }
}

/// Góc của khung sau khi thụt vào `by`. Góc vuông thì vẫn vuông.
pub fn shrink(c: &Corners, by: [f64; 4]) -> Corners {
    let [top, right, bottom, left] = by;
    let cut = |(x, y): (f64, f64), across: f64, down: f64| if x > 0.0 && y > 0.0 { ((x - across).max(0.0), (y - down).max(0.0)) } else { (0.0, 0.0) };
    [cut(c[0], left, top), cut(c[1], right, top), cut(c[2], right, bottom), cut(c[3], left, bottom)]
}

/// Đường bao của khung bo góc. Góc to quá thì thu lại cho vừa cạnh, như trình duyệt làm.
pub fn rounded(r: &Rect, c: &Corners) -> String {
    let fit = |side: f64, both: f64| if both > side { side / both } else { 1.0 };
    let k = fit(r.w, c[0].0 + c[1].0).min(fit(r.h, c[1].1 + c[2].1)).min(fit(r.w, c[2].0 + c[3].0)).min(fit(r.h, c[3].1 + c[0].1));
    let [a, b, d, e] = c.map(|(x, y)| (x * k, y * k));
    let arc = |(x, y): (f64, f64), to: (f64, f64)| if x > 0.0 && y > 0.0 { format!("A{} {} 0 0 1 {} {}", n(x), n(y), n(to.0), n(to.1)) } else { String::new() };
    let (x, y, right, low) = (r.x, r.y, r.r(), r.b());
    format!(
        "M{} {}H{}{}V{}{}H{}{}V{}{}Z",
        n(x + a.0),
        n(y),
        n(right - b.0),
        arc(b, (right, y + b.1)),
        n(low - d.1),
        arc(d, (right - d.0, low)),
        n(x + e.0),
        arc(e, (x, low - e.1)),
        n(y + a.1),
        arc(a, (x + a.0, y)),
    )
}

/// Phần chung của hai khung.
pub fn cross(a: &Rect, b: &Rect) -> Rect {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    Rect { x, y, w: (a.r().min(b.r()) - x).max(0.0), h: (a.b().min(b.b()) - y).max(0.0) }
}

// ---- Bóng, phép xoay, địa chỉ ảnh

#[derive(Debug, PartialEq)]
pub struct Shadow {
    pub color: Color,
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    pub spread: f64,
}

/// Các bóng trong `box-shadow` đã tính xong. Trình duyệt luôn viết màu trước, rồi mới tới các số.
pub fn shadows(css: &str) -> Vec<Shadow> {
    // Dấu phẩy trong ngoặc là của màu, không phải chỗ hết một bóng.
    let mut deep = 0;
    let parts = css.split(|c: char| {
        deep += i32::from(c == '(') - i32::from(c == ')');
        c == ',' && deep == 0
    });
    parts.filter(|p| !p.contains("inset")).filter_map(shadow).collect()
}

fn shadow(css: &str) -> Option<Shadow> {
    let (ink, sizes) = css.split_at(css.find(')')? + 1);
    let mut sizes = sizes.split_whitespace().map(px);
    let mut next = || sizes.next().unwrap_or(0.0);
    Some(Shadow { color: color(ink)?, x: next(), y: next(), blur: next(), spread: next() })
}

/// Bóng của hình dán, viết là `drop-shadow(…)`.
pub fn drop_shadow(css: &str) -> Option<Shadow> {
    shadow(css.trim().strip_prefix("drop-shadow(")?.strip_suffix(')')?)
}

/// Phép xoay đã tính xong. `None` khi món đứng thẳng.
pub fn matrix(css: &str) -> Option<[f64; 6]> {
    let inner = css.trim().strip_prefix("matrix(")?.strip_suffix(')')?;
    let m: Vec<f64> = inner.split(',').filter_map(|v| v.trim().parse().ok()).collect();
    let m: [f64; 6] = m.try_into().ok()?;
    (m != [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]).then_some(m)
}

/// Mọi địa chỉ nằm trong `background-image`, theo thứ tự từ trên xuống.
pub fn urls(css: &str) -> Vec<String> {
    css.split("url(\"").skip(1).filter_map(|p| p.split_once("\")")).map(|(url, _)| url.to_owned()).collect()
}

// ---- Chữ

/// Một ký tự, và chỗ trình duyệt đã đặt nó: mép trái, mép trên, mép phải, bề cao.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Letter {
    pub ch: char,
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub h: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub h: f64,
}

/// Khoảng trắng, kể cả ký tự không bề ngang giữ chỗ cho dòng trống.
pub fn blank(c: char) -> bool {
    c.is_whitespace() || c == '\u{200b}'
}

/// Gom các ký tự thành từng dòng, đúng như trình duyệt đã xuống dòng. Chữ nằm ngoài khung `seen` thì bỏ. Chữ bị bỏ giữa
/// chừng thì dòng cuối còn thấy kết bằng dấu ba chấm, rộng `dot`.
///
/// Trả về kèm việc có chữ nào bị bỏ không.
pub fn rows(letters: &[Letter], seen: Option<&Rect>, dot: f64) -> (Vec<Row>, bool) {
    let mut lines: Vec<Vec<Letter>> = vec![];
    for l in letters {
        match lines.last_mut() {
            Some(line) if l.y < line[0].y + line[0].h / 2.0 => line.push(*l),
            _ => lines.push(vec![*l]),
        }
    }
    lines.retain(|line| line.iter().any(|l| !blank(l.ch)));
    let all = lines.len();
    if let Some(s) = seen {
        lines.retain(|line| {
            let (l, middle) = (line[0], line[0].y + line[0].h / 2.0);
            middle > s.y && middle < s.b() && l.x < s.r()
        });
    }
    let (mut lost, many) = (lines.len() < all, lines.len());
    let short = lost;
    let rows = lines.into_iter().enumerate().map(|(i, line)| {
        let from = line.iter().position(|l| !blank(l.ch)).unwrap_or(0);
        let mut line = &line[from..];
        let bare = |line: &[Letter]| line.iter().rposition(|l| !blank(l.ch)).map_or(0, |i| i + 1);
        line = &line[..bare(line)];
        let end = |line: &[Letter]| line.iter().fold(f64::MIN, |r, l| r.max(l.r));
        let most = seen.map_or(f64::MAX, Rect::r);
        // Bề ngang trình duyệt làm tròn, nên lố dưới một điểm thì vẫn là vừa.
        let long = end(line) > most + 1.0;
        let cut = long || (short && i + 1 == many);
        if cut {
            while line.len() > 1 && end(line) + dot > most {
                line = &line[..line.len() - 1];
            }
            line = &line[..bare(line)];
        }
        lost |= long;
        let mut text: String = line.iter().map(|l| l.ch).collect();
        if cut {
            text.push('…');
        }
        Row { text, x: line[0].x, y: line[0].y, r: end(line) + if cut { dot } else { 0.0 }, h: line[0].h }
    });
    let rows = rows.collect();
    (rows, lost)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: Rect = Rect { x: 10.0, y: 20.0, w: 100.0, h: 50.0 };

    #[test]
    fn colours_come_out_as_codes() {
        let read = |css: &str| color(css).map(|c| (c.code, c.alpha));
        assert_eq!(read("rgb(37, 96, 240)"), Some(("#2560f0".into(), 1.0)));
        assert_eq!(read("rgba(255, 255, 255, 0.45)"), Some(("#ffffff".into(), 0.45)));
        assert_eq!(read("color(srgb 1 0.5 0 / 0.2)"), Some(("#ff8000".into(), 0.2)));
        assert!(["none", "", "rgba(0, 0, 0, 0)", "url(#a)"].iter().all(|css| color(css).is_none()));
        assert_eq!(paint("fill", color("rgba(0, 0, 0, 0.5)").as_ref()), r##" fill="#000000" fill-opacity="0.5""##);
        assert_eq!(paint("stroke", None), r#" stroke="none""#);
    }

    #[test]
    fn a_box_keeps_its_corners() {
        assert_eq!(rounded(&BOX, &[(0.0, 0.0); 4]), "M10 20H110V70H10V20Z");
        assert_eq!(rounded(&BOX, &[(6.0, 6.0); 4]), "M16 20H104A6 6 0 0 1 110 26V64A6 6 0 0 1 104 70H16A6 6 0 0 1 10 64V26A6 6 0 0 1 16 20Z");
        // Góc to hơn cả cạnh thì thu lại, không gập vào trong.
        assert_eq!(rounded(&BOX, &[(80.0, 80.0); 4]), rounded(&BOX, &[(25.0, 25.0); 4]));
        assert_eq!((corner("50%", &BOX), corner("14px", &BOX), corner("6px 8px", &BOX)), ((50.0, 25.0), (14.0, 14.0), (6.0, 8.0)));
        assert_eq!(shrink(&[(12.0, 12.0); 4], [0.0, 0.0, 4.0, 0.0]), [(12.0, 12.0), (12.0, 12.0), (12.0, 8.0), (12.0, 8.0)]);
        assert_eq!(inset(&BOX, [1.0, 2.0, 3.0, 4.0]), Rect { x: 14.0, y: 21.0, w: 94.0, h: 46.0 });
    }

    #[test]
    fn shadows_and_turns_are_read_from_css() {
        let two = shadows("rgb(224, 168, 0) 0px 5px 0px 0px, rgba(0, 0, 0, 0.2) 1px 2px 3px 4px");
        assert_eq!(two.iter().map(|s| (s.x, s.y, s.blur, s.spread)).collect::<Vec<_>>(), [(0.0, 5.0, 0.0, 0.0), (1.0, 2.0, 3.0, 4.0)]);
        assert!(shadows("none").is_empty());
        assert_eq!(drop_shadow("drop-shadow(rgba(35, 40, 74, 0.28) 0px 1.5px 1px)").map(|s| (s.color.code, s.y, s.blur)), Some(("#23284a".into(), 1.5, 1.0)));
        assert_eq!(matrix("matrix(0, 1, -1, 0, 0, 0)"), Some([0.0, 1.0, -1.0, 0.0, 0.0, 0.0]));
        assert_eq!((matrix("none"), matrix("matrix(1, 0, 0, 1, 0, 0)")), (None, None));
        assert_eq!(urls(r#"url("http://a/1.png"), url("http://a/2.png")"#), ["http://a/1.png", "http://a/2.png"]);
    }

    #[test]
    fn nothing_typed_can_break_the_file() {
        assert_eq!(escape("a < b & \"c\"\u{1}\n"), "a &lt; b &amp; &quot;c&quot; ");
        assert_eq!((n(12.0), n(1.005 + 0.001), n(-0.001)), ("12".into(), "1.01".into(), "0".into()));
    }

    /// Chữ mỗi ký tự rộng 10, dòng cao 20 và mỗi dòng lọt `wide` ký tự.
    fn typed(text: &str, wide: usize) -> Vec<Letter> {
        let place = |(i, ch): (usize, char)| Letter { ch, x: (i % wide) as f64 * 10.0, y: (i / wide) as f64 * 20.0, r: (i % wide) as f64 * 10.0 + 10.0, h: 20.0 };
        text.chars().enumerate().map(place).collect()
    }

    fn texts(got: &(Vec<Row>, bool)) -> Vec<&str> {
        got.0.iter().map(|r| r.text.as_str()).collect()
    }

    #[test]
    fn lines_break_where_the_browser_broke_them() {
        let got = rows(&typed("một hai ba", 4), None, 8.0);
        assert_eq!((texts(&got), got.1), (vec!["một", "hai", "ba"], false));
        // Khoảng trắng đầu dòng không tính vào chỗ bắt đầu của chữ.
        let got = rows(&typed("  a", 4), None, 8.0);
        assert_eq!((got.0[0].text.as_str(), got.0[0].x, got.0[0].r), ("a", 20.0, 30.0));
        assert!(rows(&typed(" \u{200b} ", 4), None, 8.0).0.is_empty());
    }

    #[test]
    fn hidden_words_end_in_dots() {
        let seen = |w: f64, h: f64| Rect { x: 0.0, y: 0.0, w, h };
        // Dòng thứ ba nằm dưới khung.
        let got = rows(&typed("một hai ba", 4), Some(&seen(40.0, 40.0)), 8.0);
        assert_eq!((texts(&got), got.1), (vec!["một", "hai…"], true));
        // Một dòng dài quá khung thì bớt chữ cho vừa cả dấu ba chấm.
        let got = rows(&typed("abcdefgh", 20), Some(&seen(50.0, 20.0)), 8.0);
        assert_eq!((texts(&got), got.0[0].r <= 50.0, got.1), (vec!["abcd…"], true, true));
        // Vừa khít thì để nguyên.
        assert_eq!(texts(&rows(&typed("abcde", 20), Some(&seen(50.0, 20.0)), 8.0)), ["abcde"]);
        // Nằm ngoài hẳn thì không còn dòng nào.
        assert_eq!(rows(&typed("abc", 20), Some(&seen(0.0, 0.0)), 8.0), (vec![], true));
    }
}
