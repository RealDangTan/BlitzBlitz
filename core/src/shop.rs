//! Shop trong Profile: đang bán gì, giá hôm nay, và món nào đã là của người dùng.
//!
//! Đồ cho đảo lấy từ [`GOODS`], widget thì nằm ở đây. Cửa hàng bên trong widget Đảo nhỏ cũng hỏi giá ở đây, nên một
//! món không bao giờ có hai giá. Mua gì cũng thành một [`Decor`](crate::model::Decor).

use crate::data::Data;
use crate::id;
use crate::isle::{GOODS, Good, ISLE};
use crate::model::{Decor, Hue, Id};
use crate::progress;
use crate::rewards::{self, Gift};
use crate::rules::{SALE_OFF, STALL_SIZE};
use crate::time::Clock;
use crate::vi;
use crate::wire::{Local, WidgetKind};

/// Widget bán bằng Xu, xếp theo nhóm. Các widget có từ đầu, ô thêm nhanh (gắn với phím tắt) và thẻ nhắc to (gắn với lời
/// nhắc) thì có sẵn, không phải mua. Giá là số tạm; món rẻ nhất vừa đúng số Xu có lúc mới mở đảo.
pub const WIDGETS: [(WidgetKind, Good); 30] = [
    sold(WidgetKind::Now, "widget-now", vi!("Việc đang làm"), vi!("Luôn thấy việc đang làm, xong thì tick ngay tại chỗ."), 40),
    sold(WidgetKind::Three, "widget-three", vi!("Ba việc hôm nay"), vi!("Ba việc trọng tâm của hôm nay, to và dễ thấy."), 60),
    sold(WidgetKind::Resume, "widget-resume", vi!("Dừng ở đâu rồi?"), vi!("Dừng tay thì ghi một câu, lần sau biết làm tiếp từ đâu."), 80),
    sold(WidgetKind::Pile, "widget-pile", vi!("Chồng việc"), vi!("Có việc chen ngang thì việc cũ nằm chờ ở đây."), 80),
    sold(WidgetKind::Free, "widget-free", vi!("Bạn còn bao lâu?"), vi!("Chọn bạn còn bao lâu, app đưa một việc vừa khít."), 120),
    sold(WidgetKind::Dice, "widget-dice", vi!("Bốc một việc"), vi!("Chưa biết làm gì thì bốc thử một việc nhỏ."), 200),
    sold(WidgetKind::Flow, "widget-flow", vi!("Đếm xuôi"), vi!("Làm tới khi muốn nghỉ, không cần đặt giờ trước."), 60),
    sold(WidgetKind::Soon, "widget-soon", vi!("Sắp tới giờ"), vi!("Việc có giờ kế tiếp, đổi màu khi gần tới."), 60),
    sold(WidgetKind::Line, "widget-line", vi!("Vạch thời gian"), vi!("Một vạch mảnh ở mép trên màn hình, chạy theo lượt đang làm."), 80),
    sold(WidgetKind::Day, "widget-day", vi!("Vạch của ngày"), vi!("Hôm nay đã đi tới đâu, việc có giờ nằm ở đoạn nào."), 100),
    sold(WidgetKind::Pace, "widget-pace", vi!("Nhịp tuần này"), vi!("Mỗi habit còn mấy ngày nữa là đủ tuần này."), 100),
    sold(WidgetKind::Days, "widget-days", vi!("Đếm ngày"), vi!("Còn bao nhiêu ngày nữa tới Tết, sinh nhật hay ngày nộp bài."), 120),
    sold(WidgetKind::Week, "widget-week", vi!("Tuần này"), vi!("Bảy ngày trên một hàng, bấm ngày nào thì xem việc ngày đó."), 180),
    sold(WidgetKind::Park, "widget-park", vi!("Chợt nghĩ ra gì à?"), vi!("Ghi vội một ý lúc đang làm, hết lượt mới xem lại."), 60),
    sold(WidgetKind::Log, "widget-log", vi!("Nhật ký công việc"), vi!("Viết một dòng về việc vừa làm được."), 100),
    sold(WidgetKind::Month, "widget-month", vi!("Lịch tháng"), vi!("Lịch tháng nhỏ, bấm một ngày để xem việc hôm đó."), 120),
    sold(WidgetKind::Board, "widget-board", vi!("Board gần đây"), vi!("Board vừa sửa, bấm là mở đúng board đó."), 120),
    sold(WidgetKind::Shelf, "widget-shelf", vi!("Kệ thả file"), vi!("Kéo file lại gần để gửi tạm, lúc cần thì mở."), 150),
    sold(WidgetKind::Break, "widget-break", vi!("Zét rủ nghỉ"), vi!("Làm lâu thì Zét rủ nghỉ, và chờ tới khi bạn ngừng gõ."), 80),
    sold(WidgetKind::Sound, "widget-sound", vi!("Âm nền"), vi!("Tiếng mưa, sóng biển, quán cà phê để nghe lúc làm việc."), 160),
    sold(WidgetKind::Music, "widget-music", vi!("Nút nhạc"), vi!("Bài đang phát trên máy, kèm nút dừng và chuyển bài."), 160),
    sold(WidgetKind::Mate, "widget-mate", vi!("Zét ngồi làm cùng"), vi!("Zét ngồi làm việc cạnh bạn trong lượt tập trung."), 200),
    sold(WidgetKind::Done, "widget-done", vi!("Đã xong hôm nay"), vi!("Những việc và habit đã xong hôm nay, mới nhất ở trên."), 60),
    sold(WidgetKind::Old, "widget-old", vi!("Còn muốn làm không?"), vi!("Mỗi ngày hỏi về một việc cũ: làm, để sau hay thôi."), 80),
    sold(WidgetKind::Jar, "widget-jar", vi!("Hũ quà"), vi!("Để dành giờ công sức cho một món quà thật."), 100),
    sold(WidgetKind::Close, "widget-close", vi!("Khép ngày"), vi!("Từ 18:00, nhìn lại việc đã xong rồi chọn việc cho ngày mai."), 120),
    sold(WidgetKind::Year, "widget-year", vi!("Năm của tôi"), vi!("Mỗi ô một ngày, càng nhiều việc xong càng đậm."), 180),
    sold(WidgetKind::Weeks, "widget-weeks", vi!("Đời theo tuần"), vi!("Mỗi ô một tuần, tô theo Project được làm nhiều nhất."), 240),
    sold(WidgetKind::Photo, "widget-photo", vi!("Khung ảnh"), vi!("Ảnh bạn đã thêm vào Habit, Task hay Profile. Bấm vào để đổi tấm khác."), 150),
    sold(WidgetKind::Strip, "widget-strip", vi!("Đảo nhỏ ở mép dưới"), vi!("Mấy con thú của bạn đi lại ở mép dưới màn hình."), 240),
];

const fn sold(kind: WidgetKind, code: &'static str, name: &'static str, line: &'static str, price: i64) -> (WidgetKind, Good) {
    (kind, Good { code, name, line, price })
}

/// Widget này bán dưới tên và giá nào. `None` là có sẵn.
pub fn good(kind: WidgetKind) -> Option<Good> {
    WIDGETS.iter().find(|w| w.0 == kind).map(|w| w.1)
}

/// Level tặng món này, xem [`rewards`]. `None` là không Level nào tặng.
pub fn gift_level(code: &str) -> Option<i64> {
    WIDGETS.iter().find(|w| w.1.code == code).and_then(|w| rewards::level_of(Gift::Widget(w.0)))
}

/// Màu thẻ của widget thứ `i`, khác màu của chính widget đó để hình nổi lên.
fn card_hue(i: usize, kind: WidgetKind) -> Hue {
    const HUES: [Hue; 6] = [Hue::Yellow, Hue::Mint, Hue::Coral, Hue::Sky, Hue::Grape, Hue::Pink];
    let hue = HUES[i % HUES.len()];
    if hue == kind.look().1 { HUES[(i + 3) % HUES.len()] } else { hue }
}

/// Một món trong Shop, giá và tình trạng tính cho lúc này.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ware {
    pub good: Good,
    /// `None` là đồ cho đảo, mua mấy cái cũng được. Widget thì chỉ mua một lần.
    pub widget: Option<WidgetKind>,
    pub hue: Hue,
    /// Giá đang bán. Giá gốc là `good.price`.
    pub price: i64,
    /// Đang ở Sạp hôm nay, và đang được giữ lại ở đó.
    pub sale: bool,
    pub kept: bool,
    /// Đang có mấy cái.
    pub have: usize,
    /// Widget đang bật từ trước khi có Shop, nên khỏi mua.
    pub given: bool,
    /// Level tặng món này, và đã tới Level đó chưa.
    pub gift: Option<i64>,
    pub gifted: bool,
}

impl Ware {
    /// Widget đã là của người dùng, không mua thêm được nữa.
    pub fn is_mine(&self) -> bool {
        self.given || self.gifted || (self.widget.is_some() && self.have > 0)
    }
}

/// Mọi món, widget trước rồi tới đồ cho đảo. `given` là [`Local::given`] của máy này.
pub fn wares(data: &Data, clock: &Clock, given: &[WidgetKind]) -> Vec<Ware> {
    let (stall, kept, level) = (stall(data, clock), kept(data), progress::level(data).level);
    let ware = |good: Good, widget: Option<WidgetKind>, hue: Hue| {
        let sale = stall.contains(&good.code);
        let price = if sale { good.price * (100 - SALE_OFF) / 100 } else { good.price };
        let gift = gift_level(good.code);
        Ware {
            good,
            widget,
            hue,
            price,
            sale,
            kept: sale && kept == Some(good.code),
            have: owned(data, good.code).count(),
            given: widget.is_some_and(|kind| given.contains(&kind)),
            gift,
            gifted: gift.is_some_and(|n| level >= n),
        }
    };
    const ISLE_HUES: [Hue; 8] = [Hue::Yellow, Hue::Coral, Hue::Grape, Hue::Pink, Hue::Mint, Hue::Pink, Hue::Coral, Hue::Sky];
    let widgets = WIDGETS.iter().enumerate().map(|(i, (kind, good))| ware(*good, Some(*kind), card_hue(i, *kind)));
    widgets.chain(GOODS.iter().zip(ISLE_HUES).map(|(good, hue)| ware(*good, None, hue))).collect()
}

pub fn ware(data: &Data, clock: &Clock, code: &str) -> Option<Ware> {
    wares(data, clock, &[]).into_iter().find(|w| w.good.code == code)
}

/// Những món bớt giá hôm nay. Sạp chỉ bày món chưa từng mua, đổi lúc bắt đầu ngày mới. Món đang giữ thì ở lại tới khi mua.
/// Mua xong thì chỗ đó để trống tới hôm sau.
pub fn stall(data: &Data, clock: &Clock) -> Vec<&'static str> {
    let today = clock.today();
    let opens = Some(clock.start_of(today));
    let bought = |code: &str| data.decors.values().filter(|d| d.item == code).map(|d| d.created).min();
    let mut out: Vec<&str> = GOODS.iter().map(|g| g.code).filter(|code| bought(code).is_none_or(|at| at >= opens)).collect();
    out.sort_by_key(|code| id::roll(&["stall", &today.to_string(), code], 1_000_000));
    // Món đang giữ mà hôm nay không bốc trúng thì đứng đầu, không chen vào giữa hai món mới.
    if let Some(at) = kept(data).and_then(|k| out.iter().position(|code| *code == k)).filter(|at| *at >= STALL_SIZE) {
        let k = out.remove(at);
        out.insert(0, k);
    }
    out.truncate(STALL_SIZE);
    out.retain(|code| bought(code).is_none());
    out
}

fn kept(data: &Data) -> Option<&'static str> {
    let kept = &data.isles.get(ISLE)?.kept;
    GOODS.iter().map(|g| g.code).find(|code| code == kept)
}

fn owned<'a>(data: &'a Data, code: &'a str) -> impl Iterator<Item = &'a Decor> {
    data.decors.values().filter(move |d| d.item == code && d.returned.is_none())
}

/// Bấm "Trả lại" ở Shop thì trả cái nào: cái đang cất trước, rồi mới tới cái đang đặt trên đảo, mới mua trước.
pub fn to_return<'a>(data: &'a Data, code: &'a str) -> Option<&'a Decor> {
    owned(data, code).max_by_key(|d| (d.at.is_none(), d.created, &d.id))
}

/// Bản ghi của một widget đã mua. Id tính ra được, nên hai máy cùng mua thì vẫn là một món và chỉ trả một lần.
pub(crate) fn widget_id(code: &str) -> Id {
    id::derived(&["shop", code])
}

/// Người dùng bật được widget này chưa. Widget đang bật từ trước khi có Shop thì vẫn là của họ, và có món thì một Level tặng.
pub fn has_widget(data: &Data, local: &Local, kind: WidgetKind) -> bool {
    let gifted = |code: &str| gift_level(code).is_some_and(|n| progress::level(data).level >= n);
    good(kind).is_none_or(|good| local.given.contains(&kind) || owned(data, good.code).next().is_some() || gifted(good.code))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::WidgetGroup;

    #[test]
    fn every_widget_but_the_basic_ones_is_sold_under_its_own_name() {
        for kind in WidgetKind::ALL {
            let basic = kind.group() == WidgetGroup::Main || matches!(kind, WidgetKind::Quick | WidgetKind::Loud);
            match good(kind) {
                Some(g) => assert_eq!((basic, g.code, g.name), (false, format!("widget-{}", kind.as_str()).as_str(), kind.label())),
                None => assert!(basic, "{kind:?}"),
            }
        }
    }
}
