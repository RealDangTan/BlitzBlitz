//! Ghi file PDF: mỗi trang là một tấm JPEG phủ kín trang.

/// Một trang. `w` và `h` là cỡ trang tính bằng điểm ảnh của board.
pub struct Leaf {
    pub jpeg: Vec<u8>,
    /// Cỡ của tấm ảnh.
    pub pixels: (u32, u32),
    pub w: f64,
    pub h: f64,
}

/// Một điểm ảnh của board là 0,75 điểm in.
const POINT: f64 = 0.75;
/// Trang PDF không được dài hơn chừng này điểm in.
const LONGEST: f64 = 14_400.0;

pub fn write(leaves: &[Leaf]) -> Vec<u8> {
    let mut out = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut at = vec![];
    // Hai mục đầu là gốc và danh sách trang, sau đó mỗi trang có ba mục: trang, nét vẽ và ảnh.
    let page = |i: usize| 3 + i * 3;
    let mut add = |head: String, stream: Option<&[u8]>| {
        at.push(out.len());
        out.extend(format!("{} 0 obj\n{head}\n", at.len()).bytes());
        if let Some(stream) = stream {
            out.extend(b"stream\n");
            out.extend(stream);
            out.extend(b"\nendstream\n");
        }
        out.extend(b"endobj\n");
    };
    let kids: Vec<String> = (0..leaves.len()).map(|i| format!("{} 0 R", page(i))).collect();
    add("<< /Type /Catalog /Pages 2 0 R >>".into(), None);
    add(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), leaves.len()), None);
    for (i, leaf) in leaves.iter().enumerate() {
        let k = POINT.min(LONGEST / leaf.w.max(leaf.h));
        let (w, h, no) = (leaf.w * k, leaf.h * k, page(i));
        add(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.2} {h:.2}] /Resources << /XObject << /Im {} 0 R >> >> /Contents {} 0 R >>", no + 2, no + 1), None);
        let draw = format!("q {w:.2} 0 0 {h:.2} 0 0 cm /Im Do Q");
        add(format!("<< /Length {} >>", draw.len()), Some(draw.as_bytes()));
        let (across, down) = leaf.pixels;
        add(format!("<< /Type /XObject /Subtype /Image /Width {across} /Height {down} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>", leaf.jpeg.len()), Some(&leaf.jpeg));
    }
    let (start, many) = (out.len(), at.len() + 1);
    out.extend(format!("xref\n0 {many}\n0000000000 65535 f \n").bytes());
    at.iter().for_each(|at| out.extend(format!("{at:010} 00000 n \n").bytes()));
    out.extend(format!("trailer\n<< /Size {many} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n").bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf(jpeg: &[u8], w: f64, h: f64) -> Leaf {
        Leaf { jpeg: jpeg.to_vec(), pixels: (w as u32 * 2, h as u32 * 2), w, h }
    }

    fn find(all: &[u8], what: &str) -> usize {
        all.windows(what.len()).position(|w| w == what.as_bytes()).unwrap_or_else(|| panic!("thiếu {what}"))
    }

    #[test]
    fn every_part_is_where_the_table_says() {
        // Byte bất kỳ trong ảnh, kể cả chữ giống lệnh của PDF, không được làm lệch bảng.
        let file = write(&[leaf(&[0xff, 0xd8, 0, 10, 13], 400.0, 200.0), leaf(b"endobj", 100.0, 300.0)]);
        assert!(file.starts_with(b"%PDF-1.4\n") && file.ends_with(b"%%EOF\n"));
        let table = find(&file, "xref\n0 9\n");
        let tail = String::from_utf8_lossy(&file[table..]).into_owned();
        assert!(tail.contains(&format!("startxref\n{table}\n")) && tail.contains("/Size 9 /Root 1 0 R"));
        let spots: Vec<usize> = tail.lines().filter(|l| l.ends_with(" n ")).map(|l| l[..10].parse().unwrap()).collect();
        assert_eq!(spots.len(), 8);
        for (i, at) in spots.into_iter().enumerate() {
            assert!(file[at..].starts_with(format!("{} 0 obj\n", i + 1).as_bytes()), "mục {}", i + 1);
        }
    }

    #[test]
    fn a_page_is_as_big_as_what_is_on_it() {
        let file = write(&[leaf(b"x", 400.0, 200.0), leaf(b"y", 40_000.0, 100.0)]);
        find(&file, "/Kids [3 0 R 6 0 R] /Count 2");
        find(&file, "/MediaBox [0 0 300.00 150.00]");
        find(&file, "/Width 800 /Height 400");
        // Trang quá dài thì thu lại cho vừa mức PDF cho phép.
        find(&file, "/MediaBox [0 0 14400.00 36.00]");
    }
}
