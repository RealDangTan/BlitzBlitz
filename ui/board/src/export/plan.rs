//! Xuất những món nào, chia mấy trang, to bao nhiêu và file tên gì. Chỉ có số vào và số ra.

use crate::prelude::*;
use std::collections::HashSet;
use std::ops::Deref;

/// Xuất tới đâu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    All,
    Frame(Id),
    Picked(Vec<Id>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Pdf,
    Svg,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Png, Format::Pdf, Format::Svg];

    pub fn name(self) -> &'static str {
        match self {
            Format::Png => "PNG",
            Format::Pdf => "PDF",
            Format::Svg => "SVG",
        }
    }
}

/// Khoảng trống quanh nội dung, đủ chỗ cho nhãn khung và đáy của món.
pub const EDGE: f64 = 24.0;
/// Trình duyệt không vẽ được ảnh có cạnh dài hơn chừng này.
const SIDE: f64 = 16_384.0;
/// Ảnh nhiều điểm hơn nữa thì ngốn cả GB bộ nhớ và máy yếu sẽ báo lỗi.
pub const AREA: f64 = 100_000_000.0;
/// Trên điện thoại: chừng 100 MB bộ nhớ. Quá mức thì Android tắt luôn app chứ không báo lỗi.
pub const AREA_TOUCH: f64 = 25_000_000.0;

/// Ảnh to gấp mấy lần cỡ thật: gấp đôi cho nét, trừ khi board lớn quá mức vẽ được. `area` là số điểm ảnh nhiều nhất.
pub fn scale(w: f64, h: f64, area: f64) -> f64 {
    2.0_f64.min(SIDE / w.max(h)).min((area / (w * h)).sqrt())
}

/// Các món trên từng trang, giữ đúng lớp của board. `split` thì mỗi khung một trang, và những món còn lại chung một trang.
pub fn pages<T: Deref<Target = Thing> + Clone>(all: &[T], reach: &Reach, split: bool) -> Vec<Vec<T>> {
    let every = || all.iter().map(|t| t.id.clone()).collect::<HashSet<Id>>();
    let lots = match reach {
        Reach::Picked(ids) => vec![gather(all, ids)],
        Reach::Frame(id) => vec![gather(all, std::slice::from_ref(id))],
        Reach::All if split => {
            let ids = every();
            // Khung nằm trong khung khác thì ở luôn trên trang của khung ngoài.
            let mut frames: Vec<&T> = all.iter().filter(|t| t.what() == What::Frame && t.frame.as_ref().is_none_or(|f| !ids.contains(f))).collect();
            frames.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
            let mut lots: Vec<HashSet<Id>> = frames.iter().map(|f| gather(all, std::slice::from_ref(&f.id))).collect();
            let mut rest: HashSet<Id> = ids.into_iter().filter(|id| !lots.iter().any(|l| l.contains(id))).collect();
            // Mũi tên nối hai khung khác nhau thì kéo theo hai đầu của nó, để không lơ lửng một mình.
            let ends: Vec<Id> = all.iter().filter(|t| t.is_link() && rest.contains(&t.id)).flat_map(|t| [&t.from, &t.to]).flatten().cloned().collect();
            rest.extend(ends);
            lots.push(rest);
            lots
        }
        Reach::All => vec![every()],
    };
    lots.into_iter().map(|ids| all.iter().filter(|t| ids.contains(&t.id)).cloned().collect::<Vec<T>>()).filter(|lot| !lot.is_empty()).collect()
}

/// Các món này, mọi thứ nằm trong khung của chúng, và những mũi tên nối chúng với nhau.
fn gather<T: Deref<Target = Thing>>(all: &[T], ids: &[Id]) -> HashSet<Id> {
    let mut lot: HashSet<Id> = ids.iter().cloned().collect();
    let tied = |t: &T, lot: &HashSet<Id>| t.is_link() && [&t.from, &t.to].into_iter().all(|id| id.as_ref().is_some_and(|id| lot.contains(id)));
    loop {
        let more: Vec<Id> = all.iter().filter(|t| !lot.contains(&t.id) && (t.frame.as_ref().is_some_and(|f| lot.contains(f)) || tied(t, &lot))).map(|t| t.id.clone()).collect();
        if more.is_empty() {
            return lot;
        }
        lot.extend(more);
    }
}

/// Tên file, bỏ những ký tự mà Windows không nhận.
pub fn file_name(title: &str, kind: Format) -> String {
    let safe: String = title.chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { ' ' } else { c }).collect();
    let words: Vec<&str> = safe.split_whitespace().collect();
    let short: String = words.join(" ").chars().take(80).collect();
    let name = short.trim_matches([' ', '.']);
    format!("{}.{}", if name.is_empty() { "Board" } else { name }, kind.name().to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thing(id: &str, kind: ItemKind, change: impl Fn(&mut BoardItem)) -> Thing {
        let mut item = BoardItem { id: id.into(), kind, ..BoardItem::default() };
        change(&mut item);
        Thing { item, task: None }
    }

    fn link(id: &str, from: &str, to: &str) -> Thing {
        thing(id, ItemKind::Arrow, |i| (i.from, i.to) = (Some(from.into()), Some(to.into())))
    }

    /// Hai khung, mỗi khung có đồ; một ghi chú đứng ngoài; mũi tên trong khung và mũi tên nối hai khung.
    fn board() -> Vec<Thing> {
        let inside = |id: &str, frame: &str| thing(id, ItemKind::Note, |i| i.frame = Some(frame.into()));
        vec![
            thing("low", ItemKind::Frame, |i| i.y = 500.0),
            thing("top", ItemKind::Frame, |_| {}),
            inside("a", "top"),
            inside("b", "top"),
            inside("c", "low"),
            thing("out", ItemKind::Note, |_| {}),
            link("ab", "a", "b"),
            link("ac", "a", "c"),
        ]
    }

    fn ids(all: &[Thing], reach: Reach, split: bool) -> Vec<Vec<String>> {
        let all: Vec<&Thing> = all.iter().collect();
        pages(&all, &reach, split).iter().map(|lot| lot.iter().map(|t| t.id.clone()).collect()).collect()
    }

    #[test]
    fn a_frame_brings_its_things_and_the_arrows_between_them() {
        assert_eq!(ids(&board(), Reach::Frame("top".into()), false), [["top", "a", "b", "ab"]]);
        assert_eq!(ids(&board(), Reach::Picked(vec!["a".into(), "c".into()]), false), [["a", "c", "ac"]]);
        assert_eq!(ids(&board(), Reach::All, false)[0].len(), 8);
    }

    #[test]
    fn each_frame_gets_a_page_and_nothing_is_lost() {
        let got = ids(&board(), Reach::All, true);
        assert_eq!(got, [vec!["top", "a", "b", "ab"], vec!["low", "c"], vec!["a", "c", "out", "ac"]]);
        // Không còn gì nằm ngoài thì không thêm trang trống.
        assert_eq!(ids(&board()[..2], Reach::All, true).len(), 2);
        assert!(ids(&[], Reach::All, true).is_empty());
    }

    #[test]
    fn a_huge_board_comes_out_smaller() {
        assert_eq!((scale(1000.0, 800.0, AREA), scale(1000.0, 800.0, AREA_TOUCH)), (2.0, 2.0));
        for (w, h) in [(40_000.0, 300.0), (300.0, 40_000.0), (20_000.0, 20_000.0)] {
            for area in [AREA, AREA_TOUCH] {
                let k = scale(w, h, area);
                assert!(k < 2.0 && w * k <= SIDE + 0.01 && h * k <= SIDE + 0.01 && w * h * k * k <= area * 1.001, "{w} x {h}");
            }
        }
    }

    #[test]
    fn the_file_is_named_after_the_board() {
        assert_eq!(file_name("Kế hoạch: Q1/2027?", Format::Png), "Kế hoạch Q1 2027.png");
        assert_eq!((file_name("  ", Format::Pdf), file_name("...", Format::Svg)), ("Board.pdf".to_owned(), "Board.svg".to_owned()));
    }
}
