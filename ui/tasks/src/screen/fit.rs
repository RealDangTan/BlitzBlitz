//! Các nấc bề rộng của màn Tasks. Mọi chỗ tự thu gọn đều hỏi ở đây, tính theo bề rộng còn lại của bảng ([`State::w`]),
//! không theo cỡ cửa sổ: dock, bảng chi tiết và cỡ chữ đều đã trừ đi rồi.
use crate::prelude::*;
use blitz_core::list::Place;

/// Thanh trên thu gọn tới đâu, từ chật tới rộng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fit {
    /// Group by, Filter và nút ẩn hiện công cụ nằm chung một nút "…".
    Tools,
    /// Bốn kiểu xem gộp thành một nút có menu.
    Looks,
    /// Các nút chỉ còn icon.
    Icons,
    /// Các nút có đủ chữ.
    Words,
}

const LOOKS: f64 = 480.0;
const ICONS: f64 = 650.0;
/// Từ đây trở lên là bảng rộng: nút có chữ, thanh Add task và Zét đứng cạnh nhau với cỡ đầy đủ.
const WIDE: f64 = 800.0;
/// Dòng tổng Effort và nút chọn trọng tâm của Hôm nay.
const TODAY: f64 = 260.0;
/// Bộ nút của lịch, gồm cả hai lề, khi viết đủ chữ.
const CALENDAR_NAV: f64 = 500.0;
/// Lịch rộng tới đây thì có thêm cột "Chưa có ngày".
const CALENDAR_SIDE: f64 = 1000.0;
/// Rail và dock bên trái.
const LEFT: f64 = 348.0;
/// Bề ngang của bảng chi tiết.
pub const PANEL: f64 = 440.0;
/// Bảng còn hẹp hơn mức này thì bảng chi tiết nằm đè lên, không ép bảng nữa.
const LEAST_BOARD: f64 = 480.0;

fn fit(w: f64) -> Fit {
    match w {
        w if w >= WIDE => Fit::Words,
        w if w >= ICONS => Fit::Icons,
        w if w >= LOOKS => Fit::Looks,
        _ => Fit::Tools,
    }
}

/// Hôm nay có nhóm nút riêng. Không đủ chỗ thì nó rời thanh trên trước khi các nút khác bị gộp.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Top {
    fit: Fit,
    today: bool,
}

fn top(w: f64, today: bool) -> Top {
    let head = today && w - TODAY >= ICONS;
    let left = if head { w - TODAY } else { w };
    // Nhóm đó còn phải đứng ngoài thì các nút chưa có chữ, để nới cửa sổ ra là chữ chỉ có thêm chứ không mất đi.
    let most = if head == today { Fit::Words } else { Fit::Icons };
    Top { fit: fit(left).min(most), today: head }
}

fn now(s: State) -> Top {
    let today = s.place.with(|p| *p == Place::Today) && !s.searching();
    top(s.w.get(), today)
}

/// Thanh trên của màn đang mở. Điện thoại có bố cục riêng, luôn là icon.
pub fn top_fit(s: State) -> Fit {
    if s.phone { Fit::Icons } else { now(s).fit }
}

/// Thanh trên chật thì dòng tổng Effort và nút chọn trọng tâm của Hôm nay xuống đầu bảng.
pub fn head_below(s: State) -> bool {
    s.phone || !now(s).today
}

/// Bề rộng thanh trên còn lại cho một nhóm nút khác, như thanh đi lại của Lịch.
pub fn top_room(s: State) -> f64 {
    s.w.get() - if head_below(s) { 0.0 } else { TODAY }
}

pub fn narrow(s: State) -> bool {
    s.w.get() < WIDE
}

/// Bảng hẹp quá thì bộ nút của lịch dùng bản ngắn của điện thoại.
pub fn short_nav(s: State) -> bool {
    s.phone || s.w.get() < CALENDAR_NAV
}

pub fn calendar_side(w: f64) -> bool {
    w >= CALENDAR_SIDE
}

/// Bảng chi tiết nằm đè lên bảng thay vì đứng cạnh.
pub fn panel_covers(s: State) -> bool {
    s.rw.get() - LEFT - PANEL < LEAST_BOARD
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_bar_folds_one_step_at_a_time() {
        assert_eq!([352.0, 552.0, 652.0, 800.0].map(fit), [Fit::Tools, Fit::Looks, Fit::Icons, Fit::Words]);
    }

    #[test]
    fn a_wider_board_never_takes_anything_away() {
        for today in [false, true] {
            let steps: Vec<_> = (300..1500).map(|w| top(w as f64, today)).collect();
            assert!(steps.windows(2).all(|p| p[0].fit <= p[1].fit && p[0].today <= p[1].today));
            assert_eq!(steps.last(), Some(&Top { fit: Fit::Words, today }));
        }
    }
}
