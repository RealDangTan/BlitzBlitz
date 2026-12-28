//! Năm mức sức của Nhật ký Habit: tên, màu và cục pin có mặt. App và tấm nhắc của Android cùng vẽ từ đây.

use crate::model::Hue;
use crate::rules::FEELS;
use crate::t;

/// Nói về pin còn hay hết, không nói làm giỏi hay dở. 0 là không chọn.
pub fn name(feel: u8) -> &'static str {
    ["", t!("Cạn"), t!("Hơi mệt"), t!("Bình thường"), t!("Khỏe"), t!("Căng tràn")][at(feel)]
}

pub fn hue(feel: u8) -> Hue {
    [Hue::Gray, Hue::Coral, Hue::Yellow, Hue::Sky, Hue::Mint, Hue::Grape][at(feel)]
}

/// Pin đầy tới đâu, trên 32. Tính theo khung hình 40 x 48, như các nét bên dưới.
pub fn fill(feel: u8) -> u8 {
    [0, 8, 14, 20, 26, 32][at(feel)]
}

pub fn eyes(feel: u8) -> &'static str {
    match feel {
        0 | 1 => "M12 25h5M23 25h5",
        2 => "M12 24q2.5 2.5 5 0M23 24q2.5 2.5 5 0",
        3 | 4 => "M14.5 23v1.5M25.5 23v1.5",
        _ => "M12 25q2.5-4 5 0M23 25q2.5-4 5 0",
    }
}

/// Mức cao nhất cười hở miệng, nên miệng được tô kín.
pub fn mouth(feel: u8) -> &'static str {
    match feel {
        0 | 1 => "M18.5 32.5h3",
        2 => "M16.5 32.5q1.75-2 3.5 0t3.5 0",
        3 => "M16.5 31.5q3.5 1.5 7 0",
        4 => "M15.5 30q4.5 5.5 9 0",
        _ => "M15 30h10a5 5 0 0 1-10 0z",
    }
}

/// Đầu cực của pin, và mấy tia sáng quanh mức cao nhất.
pub const CAP: &str = "M15 6V4a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v2z";
pub const SPARKS: &str = "M2 4-1-1M38 4l3-5M-1 11h-4M41 11h4";

fn at(feel: u8) -> usize {
    usize::from(feel.min(FEELS))
}
