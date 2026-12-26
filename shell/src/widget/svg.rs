//! Đọc ruột SVG của con thú thành nét vẽ. Hình được ghép ở `ui/widgets/src/parts/pet/draw.rs`, nên chỉ cần hiểu đúng những
//! thẻ mà file đó dùng: `<g>` với `transform`, `opacity`, `clip-path`; `<path>`; và `<clipPath>` có một `<path>` bên trong.
//! `style` chỉ mang hoạt ảnh, mà widget thì đứng yên, nên bỏ qua.

use super::paint::{Ink, Op, Pen};

/// Vẽ `art` tại chỗ mà bút đang đứng.
pub fn draw(pen: &mut Pen, art: &str) {
    let mut clips: Vec<(&str, &str)> = Vec::new();
    let mut naming = None;
    // Mỗi `<g>` đang mở: đã `Push` mấy lần, và mọi thứ trong nó mờ đi mấy phần.
    let mut open: Vec<(usize, f32)> = Vec::new();
    for tag in art.split('<').filter_map(|t| Some(t.split_once('>')?.0)) {
        let get = |name: &str| attr(tag, name);
        let fade = open.last().map_or(1.0, |o| o.1);
        match tag.split([' ', '/']).next().unwrap_or_default() {
            "clipPath" => naming = get("id"),
            "g" => {
                let (from, thin) = (pen.ops.len(), get("opacity").and_then(|o| o.parse().ok()).unwrap_or(1.0));
                if let Some([x, y, sx, sy]) = get("transform").map(place) {
                    pen.ops.push(Op::Bend { shift: [x, y], scale: [sx, sy], clip: None });
                }
                let cut = get("clip-path").and_then(|c| c.strip_prefix("url(#")?.strip_suffix(')'));
                if let Some((_, d)) = cut.and_then(|id| clips.iter().find(|c| c.0 == id)) {
                    pen.ops.push(Op::Bend { shift: [0.0; 2], scale: [1.0; 2], clip: Some((*d).to_owned()) });
                }
                open.push((pen.ops.len() - from, fade * thin));
            }
            "path" => {
                let d = get("d").unwrap_or_default();
                if let Some(id) = naming {
                    clips.push((id, d));
                    continue;
                }
                let ink = |name| get(name).and_then(colour).map(|c| c.fade(fade));
                let wide = get("stroke-width").and_then(|w| w.parse().ok()).unwrap_or(1.0);
                pen.path(d, ink("fill"), ink("stroke"), wide);
            }
            // Thẻ đóng bắt đầu bằng dấu gạch chéo, nên tên của nó nằm sau dấu đó.
            "" if tag == "/clipPath" => naming = None,
            "" if tag == "/g" => (0..open.pop().map_or(0, |o| o.0)).for_each(|_| pen.pop()),
            _ => {}
        }
    }
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = tag;
    while let Some((before, after)) = rest.split_once("=\"") {
        let (value, next) = after.split_once('"')?;
        if before.rsplit(' ').next() == Some(name) {
            return Some(value);
        }
        rest = next;
    }
    None
}

/// Gộp các `translate` và `scale` nối nhau: dời bao nhiêu, rồi phóng mấy lần theo từng chiều.
fn place(all: &str) -> [f32; 4] {
    all.split(')').filter_map(|one| one.trim().split_once('(')).fold([0.0, 0.0, 1.0, 1.0], |[x, y, sx, sy], (what, by)| {
        let by: Vec<f32> = by.split([' ', ',']).filter_map(|n| n.parse().ok()).collect();
        let a = by.first().copied().unwrap_or_default();
        match what {
            "translate" => [x + a * sx, y + by.get(1).copied().unwrap_or(0.0) * sy, sx, sy],
            "scale" => [x, y, sx * a, sy * by.get(1).copied().unwrap_or(a)],
            _ => [x, y, sx, sy],
        }
    })
}

/// `#rrggbb`, hoặc `#rrggbbaa` khi nhìn xuyên được. `none` là không tô.
fn colour(value: &str) -> Option<Ink> {
    let hex = value.strip_prefix('#')?;
    let n = u32::from_str_radix(hex, 16).ok()?;
    let argb = if hex.len() == 8 { n.rotate_right(8) } else { 0xff00_0000 | n };
    Some(Ink(argb, argb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_of_moves_becomes_one() {
        // Phóng quanh điểm (60, 114): điểm đó phải đứng yên.
        let [x, y, sx, sy] = place("translate(60 114) scale(1.13 .97) translate(-60 -114)");
        assert!((60.0 * sx + x - 60.0).abs() < 1e-3 && (114.0 * sy + y - 114.0).abs() < 1e-3);
        assert_eq!(place("translate(120 0) scale(-1 1)"), [120.0, 0.0, -1.0, 1.0]);
        assert_eq!(place("scale(.7)"), [0.0, 0.0, 0.7, 0.7]);
    }

    #[test]
    fn groups_fade_clip_and_close() {
        let mut pen = Pen::default();
        let art = r##"<clipPath id="a"><path d="M0 0Z"></path></clipPath><g opacity=".5"><g clip-path="url(#a)"><path d="M1 1Z" fill="#ffffff80"></path></g></g><path d="M2 2Z" fill="none" stroke="#23284a" stroke-width="3"></path>"##;
        draw(&mut pen, art);
        let [Op::Bend { clip: Some(cut), .. }, Op::Path { fill: Some(thin), .. }, Op::Pop, Op::Path { d, fill: None, line: Some(line), wide }] = &pen.ops[..] else {
            panic!("{:?}", pen.ops)
        };
        assert_eq!((cut.as_str(), d.as_str(), *wide), ("M0 0Z", "M2 2Z", 3.0));
        assert_eq!((thin.0 >> 24, *line), (0x40, Ink::both(0x23284a)));
    }
}
