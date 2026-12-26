//! Ghép nét thành ruột của một thẻ `<svg>`, đưa vào bằng `inner_html`. Dùng cho hình đổi theo loài hay món đồ.
//!
//! Hình của nhà thú nằm trong các file chữ ở `parts/art/*.txt`, đọc bằng [`art`]. Mỗi hình mở đầu bằng `# tên`, rồi mỗi
//! dòng là một mảng màu:
//!
//! | Dòng | Là gì |
//! |---|---|
//! | `f màu đường` | Tô kín một đường SVG |
//! | `l màu dày đường` | Kẻ nét theo một đường SVG |
//! | `o màu x y rộng cao …` | Các hình bầu dục, bốn số một cái |
//! | `s màu x y to …` | Các ngôi sao bốn cánh, ba số một cái |
//!
//! Màu là `#hex`, thêm `/0.5` là độ đậm, hoặc `@face`, `@edge`, `@light`, `@mark` để lấy theo màu của con thú.

pub(super) const INK: &str = "#23284a";

/// Màu của một con thú: mặt, cạnh dưới, chỗ sáng, vệt đậm.
pub(super) type Coat = [&'static str; 4];

/// Cho những hình không lấy màu của con thú nào.
pub(super) const PLAIN: Coat = ["#ffffff", "#c9cfe6", "#ffffff", "#c9cfe6"];

/// Hình bầu dục, tâm ở (x, y).
pub(super) fn oval(x: f64, y: f64, a: f64, b: f64) -> String {
    format!("M{} {y}a{a} {b} 0 1 0 {w} 0a{a} {b} 0 1 0 -{w} 0Z", x - a, w = a * 2.0)
}

/// Ngôi sao bốn cánh, tâm ở (x, y).
pub(super) fn star(x: f64, y: f64, r: f64) -> String {
    let (left, right, up, down) = (x - r, x + r, y - r, y + r);
    format!("M{x} {up}Q{x} {y} {right} {y}Q{x} {y} {x} {down}Q{x} {y} {left} {y}Q{x} {y} {x} {up}Z")
}

/// Một mảng màu.
pub(super) fn fill(d: &str, color: &str) -> String {
    format!(r#"<path d="{d}" fill="{color}"></path>"#)
}

/// Một nét vẽ.
pub(super) fn line(d: &str, color: &str, wide: f64) -> String {
    format!(r#"<path d="{d}" fill="none" stroke="{color}" stroke-width="{wide}" stroke-linecap="round" stroke-linejoin="round"></path>"#)
}

pub(super) fn group(attrs: &str, inside: &str) -> String {
    format!("<g {attrs}>{inside}</g>")
}

/// Hình tên `name` trong file chữ `book`. Không có hình đó thì trống.
pub(super) fn art(book: &str, name: &str, coat: &Coat) -> String {
    let mine = book.lines().skip_while(|l| l.strip_prefix("# ") != Some(name)).skip(1);
    mine.take_while(|l| !l.starts_with('#')).map(|l| stroke(l, coat)).collect()
}

/// Mọi tên hình trong một file chữ.
#[cfg(test)]
pub(super) fn names(book: &str) -> impl Iterator<Item = &str> {
    book.lines().filter_map(|l| l.strip_prefix("# "))
}

fn stroke(row: &str, coat: &Coat) -> String {
    let mut words = row.splitn(3, ' ');
    let (Some(kind), Some(color), Some(rest)) = (words.next(), words.next(), words.next()) else { return String::new() };
    let (color, thin) = color.split_once('/').unwrap_or((color, ""));
    let color = match color {
        "@face" => coat[0],
        "@edge" => coat[1],
        "@light" => coat[2],
        "@mark" => coat[3],
        own => own,
    };
    let numbers = || rest.split(' ').filter_map(|n| n.parse().ok()).collect::<Vec<f64>>();
    let drawn = match kind {
        "l" => rest.split_once(' ').map_or_else(String::new, |(wide, d)| line(d, color, wide.parse().unwrap_or(2.0))),
        "o" => numbers().as_chunks().0.iter().map(|&[x, y, rx, ry]| fill(&oval(x, y, rx, ry), color)).collect(),
        "s" => numbers().as_chunks().0.iter().map(|&[x, y, r]| fill(&star(x, y, r), color)).collect(),
        _ => fill(rest, color),
    };
    if thin.is_empty() { drawn } else { group(&format!(r#"opacity="{thin}""#), &drawn) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oval_starts_and_ends_at_its_left_side() {
        assert_eq!(oval(60.0, 115.0, 40.0, 5.5), "M20 115a40 5.5 0 1 0 80 0a40 5.5 0 1 0 -80 0Z");
    }

    #[test]
    fn a_picture_ends_where_the_next_one_starts() {
        let book = "# a\nf @face M0 0Z\nl #111/0.5 3 M1 1h2\n# b\no #222 5 5 2 1 9 5 2 1\n";
        let a = art(book, "a", &PLAIN);
        assert_eq!(a.matches("<path").count(), 2);
        assert!(a.contains("#ffffff") && a.contains(r#"opacity="0.5""#) && a.contains(r#"stroke-width="3""#));
        assert_eq!(art(book, "b", &PLAIN).matches("<path").count(), 2);
        assert_eq!(art(book, "c", &PLAIN), "");
    }
}
