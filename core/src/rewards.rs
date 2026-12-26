//! Quà lên Level. Cả bậc thang nằm trong một bảng, `LADDER`; vì sao xếp như vậy thì xem mục 3.12 của
//! docs/game-nuoi-thu.md.
//!
//! Không có gì được cất: tới Level nào thì có ngay mọi quà tới Level đó, tính lại từ XP mỗi lần cần. Nhờ vậy hai máy
//! luôn thấy như nhau và không quả trứng nào ra hai lần. Riêng xu là [`level_box`], Level nào cũng có, và chỉ tính những
//! Level lên sau khi mở đảo.

use crate::data::Data;
use crate::model::CountLook;
use crate::rules::level_box;
use crate::wire::WidgetKind;
use crate::{isle, progress, t, vi};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gift {
    /// Hộp xu.
    Coins(i64),
    /// Một widget trong Shop, khỏi phải mua.
    Widget(WidgetKind),
    /// Đồ đeo cho thú, theo mã trong [`isle::WEARS`].
    Wear(&'static str),
    /// Trứng của một loài, theo mã trong [`isle::SPECIES`].
    Egg(&'static str),
    /// Một kiểu thẻ đếm ngày.
    Look(CountLook),
    /// Một ảnh bìa có sẵn. Tranh nằm ở giao diện, dưới cùng mã và cùng tên này.
    Cover { code: &'static str, name: &'static str },
}

/// Quà của từng Level, chưa kể xu. Món lớn nằm ở Level chia hết cho năm. Mã đã phát hành thì không đổi, và một món đã có
/// chỗ thì chỉ được dời lên sớm hơn, để không ai mất thứ đang dùng.
const LADDER: [(i64, &[Gift]); 23] = [
    (2, &[Gift::Cover { code: "cau-vong", name: vi!("Cầu vồng") }]),
    (3, &[Gift::Look(CountLook::Candy)]),
    (4, &[Gift::Wear("mu-ech")]),
    (5, &[Gift::Egg("cu-den")]),
    (6, &[Gift::Wear("kinh-tim")]),
    (7, &[Gift::Look(CountLook::Waves)]),
    (8, &[Gift::Cover { code: "rung-nam", name: vi!("Rừng nấm") }]),
    (9, &[Gift::Wear("ca-vat")]),
    (10, &[Gift::Widget(WidgetKind::Jar), Gift::Wear("mu-phu-thuy")]),
    (11, &[Gift::Look(CountLook::Chalk)]),
    (12, &[Gift::Cover { code: "xu-keo", name: vi!("Xứ kẹo") }]),
    (13, &[Gift::Wear("kinh-pixel")]),
    (15, &[Gift::Egg("meo-may"), Gift::Widget(WidgetKind::Photo)]),
    (16, &[Gift::Look(CountLook::Night)]),
    (17, &[Gift::Wear("tai-nghe")]),
    (18, &[Gift::Cover { code: "day-bien", name: vi!("Đáy biển") }]),
    (20, &[Gift::Widget(WidgetKind::Mate), Gift::Wear("ao-choang")]),
    (22, &[Gift::Look(CountLook::Neon)]),
    (24, &[Gift::Cover { code: "ngan-ha", name: vi!("Ngân hà") }]),
    (25, &[Gift::Egg("de-suong"), Gift::Widget(WidgetKind::Year)]),
    (27, &[Gift::Wear("sung-ky-lan")]),
    (28, &[Gift::Cover { code: "dao-bay", name: vi!("Đảo bay") }]),
    (LAST, &[Gift::Look(CountLook::Gold), Gift::Widget(WidgetKind::Weeks)]),
];

/// Bậc cao nhất có quà riêng. Qua bậc này thì mỗi Level vẫn có hộp xu.
pub const LAST: i64 = 30;

/// Quà của một Level: món riêng đứng trước, xu đứng cuối.
pub fn gifts(level: i64) -> Vec<Gift> {
    let own = LADDER.iter().filter(|(n, _)| *n == level).flat_map(|(_, gifts)| gifts.iter().copied());
    own.chain((level > 1).then(|| Gift::Coins(level_box(level)))).collect()
}

/// Level đầu tiên có quà như vậy. `None` là món không nằm trong bảng.
fn level_with(is_it: impl Fn(&Gift) -> bool) -> Option<i64> {
    LADDER.iter().find(|(_, gifts)| gifts.iter().any(&is_it)).map(|(n, _)| *n)
}

pub fn level_of(gift: Gift) -> Option<i64> {
    level_with(|g| *g == gift)
}

/// Level mở ảnh bìa này. `None` là mẫu ai cũng dùng được.
pub fn cover_level(code: &str) -> Option<i64> {
    level_with(|g| matches!(g, Gift::Cover { code: c, .. } if *c == code))
}

/// Level mở kiểu thẻ đếm ngày này. `None` là kiểu ai cũng dùng được.
pub fn look_level(look: CountLook) -> Option<i64> {
    level_of(Gift::Look(look))
}

pub fn has_look(data: &Data, look: CountLook) -> bool {
    look_level(look).is_none_or(|n| progress::level(data).level >= n)
}

/// Mọi quả trứng của các Level tới `level`: Level nào, loài nào.
pub(crate) fn eggs(level: i64) -> Vec<(i64, &'static str)> {
    let of = |g: &Gift| if let Gift::Egg(sp) = g { Some(*sp) } else { None };
    LADDER.iter().filter(|(n, _)| *n <= level).flat_map(|(n, gifts)| gifts.iter().filter_map(of).map(move |sp| (*n, sp))).collect()
}

/// Level gần nhất phía trước có quà riêng. Hết bảng thì là Level kế.
pub fn next(level: i64) -> i64 {
    LADDER.iter().map(|(n, _)| *n).find(|n| *n > level).unwrap_or(level + 1)
}

/// Một bậc trên trang Level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rung {
    pub level: i64,
    /// Đã tới bậc này.
    pub done: bool,
    /// Còn bao nhiêu XP nữa thì tới. Tới rồi thì là 0.
    pub left: i64,
    pub gifts: Vec<Gift>,
}

/// Cả bậc thang, từ Level 2 tới hết bảng và ít nhất vài bậc phía trước. Những Level lên trước khi mở đảo không có xu
/// trong ví, nên ở đây cũng không kể xu.
pub fn path(data: &Data) -> Vec<Rung> {
    const AHEAD: i64 = 3;
    let now = progress::level(data);
    let opened = isle::opening_level(data);
    let rung = |level: i64| {
        let done = level <= now.level;
        let paid = !done || opened.is_some_and(|from| level > from);
        let gifts = gifts(level).into_iter().filter(|g| paid || !matches!(g, Gift::Coins(_))).collect();
        Rung { level, done, left: now.left_to(level), gifts }
    };
    (2..=LAST.max(now.level + AHEAD)).map(rung).collect()
}

/// Những gì mở ra khi đi từ Level `from` lên Level `to`, gọi thành tên để báo. Xu của nhiều Level gộp làm một, và chỉ kể
/// khi đã mở đảo.
pub fn told(from: i64, to: i64, isle_open: bool) -> Vec<String> {
    let mut coins = 0;
    let mut out = Vec::new();
    for gift in (from + 1..=to).flat_map(gifts) {
        match gift {
            Gift::Coins(n) => coins += n,
            _ => out.push(gift.name()),
        }
    }
    if isle_open && coins > 0 {
        out.push(Gift::Coins(coins).name());
    }
    out
}

impl Gift {
    /// Tên để đọc lên: "Kính trái tim", "Trứng Cú Đèn", "190 xu".
    pub fn name(self) -> String {
        match self {
            Gift::Coins(n) => t!("{} xu", n),
            Gift::Widget(kind) => t!("Widget {}", kind.label()),
            Gift::Wear(code) => isle::wear_of(code).map_or("", |w| t!(w.name)).to_owned(),
            Gift::Egg(sp) => {
                let name = isle::species(sp).map_or("", |s| t!(s.name));
                t!("Trứng {name}", name)
            }
            Gift::Look(look) => t!("Thẻ đếm ngày {}", look.label()),
            Gift::Cover { name, .. } => t!("Ảnh bìa {}", t!(name)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isle::Need;
    use crate::shop;
    use std::collections::HashSet;

    fn all() -> Vec<(i64, Gift)> {
        (1..=LAST).flat_map(|n| gifts(n).into_iter().map(move |g| (n, g))).collect()
    }

    fn price(gift: Gift) -> i64 {
        match gift {
            Gift::Coins(n) => n,
            Gift::Widget(kind) => shop::good(kind).expect("chỉ tặng widget có bán").price,
            _ => 0,
        }
    }

    #[test]
    fn every_level_gives_something_and_every_fifth_one_gives_something_big() {
        assert!(gifts(0).is_empty() && gifts(1).is_empty());
        for n in 2..=LAST + 20 {
            assert_eq!(gifts(n).last(), Some(&Gift::Coins(level_box(n))), "Level {n}");
        }
        for n in (5..=LAST).step_by(5) {
            assert!(gifts(n).iter().any(|g| matches!(g, Gift::Egg(_) | Gift::Widget(_))), "Level {n}");
        }
        assert!(LADDER.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(LADDER[LADDER.len() - 1].0, LAST);
    }

    #[test]
    fn every_gift_is_real_and_given_once() {
        let mut seen = HashSet::new();
        for (n, gift) in all() {
            assert!(!gift.name().is_empty() && seen.insert(gift.name()), "Level {n}: {gift:?}");
            match gift {
                Gift::Wear(code) => assert!(isle::wear_of(code).is_some_and(|w| w.need == Need::Gift(code)), "{code}"),
                Gift::Egg(sp) => assert!(isle::species(sp).is_some(), "{sp}"),
                _ => {}
            }
        }
        for w in isle::WEARS {
            assert_eq!(matches!(w.need, Need::Gift(_)), level_of(Gift::Wear(w.code)).is_some(), "{}", w.code);
        }
    }

    #[test]
    fn free_widgets_start_at_level_ten_and_are_far_apart() {
        let at: Vec<i64> = all().into_iter().filter(|(_, g)| matches!(g, Gift::Widget(_))).map(|(n, _)| n).collect();
        assert!(at[0] >= 10 && at.windows(2).all(|w| w[1] - w[0] >= 5), "{at:?}");
    }

    #[test]
    fn the_six_special_looks_open_one_by_one_and_the_rest_are_free() {
        let special = [CountLook::Candy, CountLook::Waves, CountLook::Chalk, CountLook::Night, CountLook::Neon, CountLook::Gold];
        let levels: Vec<i64> = special.iter().map(|l| look_level(*l).expect("phải có trong bảng")).collect();
        assert!(levels.windows(2).all(|w| w[0] < w[1]), "{levels:?}");
        for look in CountLook::ALL {
            assert_eq!(look_level(look).is_some(), special.contains(&look), "{look:?}");
            assert_eq!(has_look(&Data::default(), look), !special.contains(&look), "{look:?}");
        }
    }

    /// Bảng cân bằng ở mục 3.12 của docs/game-nuoi-thu.md. Đổi quà thì đổi cả hai nơi.
    #[test]
    fn the_ladder_stays_a_modest_share_of_what_there_is_to_buy() {
        let worth = |level: i64| (2..=level).flat_map(gifts).map(price).sum::<i64>();
        assert_eq!([10, 20, LAST].map(worth), [1_090, 3_490, 6_960]);
        let widgets: i64 = shop::WIDGETS.iter().map(|w| w.1.price).sum();
        assert!(worth(20) < widgets);
        // Phần tặng thêm so với hộp xu vốn có: nhiều nhất một phần tư giá của mọi widget.
        let extra: i64 = all().into_iter().filter(|(_, g)| matches!(g, Gift::Widget(_))).map(|(_, g)| price(g)).sum();
        assert!(extra * 4 <= widgets, "{extra} / {widgets}");
    }

    #[test]
    fn the_next_gift_skips_levels_with_only_coins() {
        assert_eq!([1, 13, 14, 29].map(next), [2, 15, 15, 30]);
        assert_eq!(next(LAST), LAST + 1);
    }

    #[test]
    fn good_news_names_the_gifts_and_adds_up_the_coins() {
        assert_eq!(told(1, 3, true), ["Ảnh bìa Cầu vồng", "Thẻ đếm ngày Viên kẹo", "150 xu"]);
        assert_eq!(told(4, 5, false), ["Trứng Cú Đèn"]);
        assert!(told(13, 14, false).is_empty() && told(5, 5, true).is_empty());
    }
}
