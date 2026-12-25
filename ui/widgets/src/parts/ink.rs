//! Ghép nét thành ruột của một thẻ `<svg>`, đưa vào bằng `inner_html`. Dùng cho hình đổi theo loài hay món đồ.

pub(super) const INK: &str = "#23284a";

/// Hình bầu dục, tâm ở (x, y).
pub(super) fn oval(x: f64, y: f64, a: f64, b: f64) -> String {
    format!("M{} {y}a{a} {b} 0 1 0 {w} 0a{a} {b} 0 1 0 -{w} 0Z", x - a, w = a * 2.0)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oval_starts_and_ends_at_its_left_side() {
        assert_eq!(oval(60.0, 115.0, 40.0, 5.5), "M20 115a40 5.5 0 1 0 80 0a40 5.5 0 1 0 -80 0Z");
    }
}
