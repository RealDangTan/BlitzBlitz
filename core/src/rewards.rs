//! Quà lên Level. Cả bậc thang nằm trong một bảng, `LADDER`; vì sao xếp như vậy thì xem mục 3.12 của
//! docs/game-nuoi-thu.md.
//!
//! Không có gì được cất: tới Level nào thì có ngay mọi quà tới Level đó, tính lại từ XP mỗi lần cần. Nhờ vậy hai máy
//! luôn thấy như nhau và không quả trứng nào ra hai lần. Riêng xu là [`level_box`], Level nào từ 2 trở lên cũng có, và vào
//! thẳng ví ở [`crate::coins`].

use crate::data::Data;
use crate::model::CountLook;
use crate::rules::level_box;
use crate::wire::WidgetKind;
use crate::{isle, progress, t, vi};

/// Một thứ mà Level tặng. Shop cũng bán những thứ cùng loại, xem [`crate::shop::DRESS`].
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
    /// Một hình nền của màn Tasks. Tranh cũng nằm ở giao diện, dưới cùng mã và cùng tên này.
    Wall { code: &'static str, name: &'static str },
    /// Một icon của app. Tranh cũng nằm ở giao diện, còn file icon cho từng hệ máy thì `node scripts/icons.mjs` tạo ra từ
    /// tranh đó.
    Icon { code: &'static str, name: &'static str },
}

const fn cover(code: &'static str, name: &'static str) -> Gift {
    Gift::Cover { code, name }
}

const fn wall(code: &'static str, name: &'static str) -> Gift {
    Gift::Wall { code, name }
}

const fn icon(code: &'static str, name: &'static str) -> Gift {
    Gift::Icon { code, name }
}

/// Quà của từng Level, chưa kể xu. Level nào cũng có một món riêng, và món lớn nằm ở Level chia hết cho năm. Mã đã phát
/// hành thì không đổi, và một món đã có chỗ thì chỉ được dời lên sớm hơn, để không ai mất thứ đang dùng.
const LADDER: [(i64, &[Gift]); 69] = [
    (2, &[cover("cau-vong", vi!("Cầu vồng"))]),
    (3, &[Gift::Look(CountLook::Candy), icon("xanh", vi!("Xanh điện"))]),
    (4, &[Gift::Wear("mu-ech")]),
    (5, &[Gift::Egg("cu-den")]),
    (6, &[Gift::Wear("kinh-tim")]),
    (7, &[Gift::Look(CountLook::Waves), icon("ech", vi!("Ếch con"))]),
    (8, &[cover("rung-nam", vi!("Rừng nấm"))]),
    (9, &[Gift::Wear("ca-vat")]),
    (10, &[Gift::Widget(WidgetKind::Jar), Gift::Wear("mu-phu-thuy")]),
    (11, &[Gift::Look(CountLook::Chalk)]),
    (12, &[cover("xu-keo", vi!("Xứ kẹo")), icon("song", vi!("Con sóng"))]),
    (13, &[Gift::Wear("kinh-pixel")]),
    (14, &[wall("ca-ro", vi!("Giấy ca rô"))]),
    (15, &[Gift::Egg("meo-may"), Gift::Widget(WidgetKind::Photo)]),
    (16, &[Gift::Look(CountLook::Night)]),
    (17, &[Gift::Wear("tai-nghe")]),
    (18, &[cover("day-bien", vi!("Đáy biển")), icon("muc", vi!("Nét mực"))]),
    (19, &[wall("rung-thong", vi!("Rừng thông"))]),
    (20, &[Gift::Widget(WidgetKind::Mate), Gift::Wear("ao-choang")]),
    (21, &[Gift::Wear("mu-cao-boi")]),
    (22, &[Gift::Look(CountLook::Neon)]),
    (23, &[wall("pho-len-den", vi!("Phố lên đèn"))]),
    (24, &[cover("ngan-ha", vi!("Ngân hà")), icon("cau-vong", vi!("Dải cầu vồng"))]),
    (25, &[Gift::Egg("de-suong"), Gift::Widget(WidgetKind::Year)]),
    (26, &[Gift::Wear("kinh-sao")]),
    (27, &[Gift::Wear("sung-ky-lan")]),
    (28, &[cover("dao-bay", vi!("Đảo bay"))]),
    (29, &[wall("bien-som", vi!("Biển sớm"))]),
    (30, &[Gift::Look(CountLook::Gold), Gift::Widget(WidgetKind::Weeks)]),
    (31, &[Gift::Wear("vong-hat"), icon("tuyet", vi!("Ngày tuyết"))]),
    (32, &[Gift::Look(CountLook::Snow)]),
    (33, &[cover("mua-thu", vi!("Mùa thu"))]),
    (34, &[Gift::Wear("mu-len")]),
    (35, &[Gift::Egg("gau-mat")]),
    (36, &[Gift::Look(CountLook::Wood)]),
    (37, &[wall("la-nhiet-doi", vi!("Lá nhiệt đới"))]),
    (38, &[cover("sa-mac", vi!("Sa mạc")), icon("vu-tru", vi!("Phi hành gia"))]),
    (39, &[Gift::Wear("kinh-3d")]),
    (40, &[wall("dong-hoa", vi!("Đồng hoa"))]),
    (41, &[Gift::Look(CountLook::Sakura)]),
    (42, &[cover("nui-tuyet", vi!("Núi tuyết"))]),
    (43, &[wall("may-bay-giay", vi!("Máy bay giấy"))]),
    (44, &[Gift::Wear("vong-den")]),
    (45, &[Gift::Egg("cut-tuyet")]),
    (46, &[Gift::Look(CountLook::Circuit), icon("neon", vi!("Biển neon"))]),
    (47, &[cover("khinh-khi-cau", vi!("Khinh khí cầu"))]),
    (48, &[wall("duoi-nuoc", vi!("Dưới làn nước"))]),
    (49, &[Gift::Wear("mu-cuop-bien")]),
    (50, &[wall("hoang-hon", vi!("Núi hoàng hôn"))]),
    (51, &[Gift::Look(CountLook::Aurora)]),
    (52, &[cover("tau-dem", vi!("Chuyến tàu đêm"))]),
    (53, &[wall("tram-vu-tru", vi!("Trạm vũ trụ"))]),
    (54, &[Gift::Wear("kinh-mat-meo")]),
    (55, &[Gift::Egg("huou-sao")]),
    (56, &[Gift::Look(CountLook::Glass), icon("vang", vi!("Mạ vàng"))]),
    (57, &[cover("vuon-tre", vi!("Vườn tre"))]),
    (58, &[wall("mua-roi", vi!("Mưa bên cửa sổ"))]),
    (59, &[Gift::Wear("khan-sao")]),
    (60, &[wall("den-troi", vi!("Đèn trời"))]),
    (61, &[cover("lau-dai", vi!("Lâu đài"))]),
    (62, &[wall("gach-bong", vi!("Gạch bông"))]),
    (63, &[cover("pho-may", vi!("Phố trên mây"))]),
    (64, &[Gift::Wear("sung-rong")]),
    (65, &[Gift::Egg("rong-than")]),
    (66, &[wall("rung-dom-dom", vi!("Rừng đom đóm"))]),
    (67, &[cover("cong-vien", vi!("Công viên trò chơi"))]),
    (68, &[Gift::Look(CountLook::Holo)]),
    (69, &[Gift::Wear("nguyet-que")]),
    (LAST, &[wall("dai-ngan-ha", vi!("Dải ngân hà")), icon("kim-cuong", vi!("Kim cương"))]),
];

/// Bậc cao nhất có quà riêng. Qua bậc này thì mỗi Level vẫn có hộp xu.
pub const LAST: i64 = 70;

/// Quà của một Level: món riêng đứng trước, xu đứng cuối.
pub fn gifts(level: i64) -> Vec<Gift> {
    let own = LADDER.iter().filter(|(n, _)| *n == level).flat_map(|(_, gifts)| gifts.iter().copied());
    own.chain((level > 1).then(|| Gift::Coins(level_box(level)))).collect()
}

/// Level tặng món này. `None` là không Level nào tặng.
pub fn level_of(gift: Gift) -> Option<i64> {
    LADDER.iter().find(|(_, gifts)| gifts.contains(&gift)).map(|(n, _)| *n)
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

/// Cả bậc thang, từ Level 2 tới hết bảng và ít nhất vài bậc phía trước.
pub fn path(data: &Data) -> Vec<Rung> {
    const AHEAD: i64 = 3;
    let now = progress::level(data);
    let rung = |level: i64| Rung { level, done: level <= now.level, left: now.left_to(level), gifts: gifts(level) };
    (2..=LAST.max(now.level + AHEAD)).map(rung).collect()
}

/// Những gì mở ra khi đi từ Level `from` lên Level `to`, gọi thành tên để báo. Xu của nhiều Level gộp làm một.
pub fn told(from: i64, to: i64) -> Vec<String> {
    let mut coins = 0;
    let mut out = Vec::new();
    for gift in (from + 1..=to).flat_map(gifts) {
        match gift {
            Gift::Coins(n) => coins += n,
            _ => out.push(gift.name()),
        }
    }
    if coins > 0 {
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
            Gift::Wall { name, .. } => t!("Hình nền {}", t!(name)),
            Gift::Icon { name, .. } => t!("Icon app {}", t!(name)),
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
    fn every_level_gives_something_of_its_own_and_every_fifth_one_gives_something_big() {
        assert!(gifts(0).is_empty() && gifts(1).is_empty());
        for n in 2..=LAST + 20 {
            assert_eq!(gifts(n).last(), Some(&Gift::Coins(level_box(n))), "Level {n}");
        }
        assert!((2..=LAST).eq(LADDER.iter().map(|l| l.0)) && LADDER.iter().all(|l| !l.1.is_empty()));
        for n in (5..=LAST).step_by(5) {
            assert!(gifts(n).iter().any(|g| matches!(g, Gift::Egg(_) | Gift::Widget(_) | Gift::Wall { .. })), "Level {n}");
        }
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
    fn the_special_looks_open_one_by_one() {
        let looks: Vec<CountLook> = all().into_iter().filter_map(|(_, g)| if let Gift::Look(l) = g { Some(l) } else { None }).collect();
        // Mười hai kiểu đầu ai cũng có, bốn kiểu cuối bán ở Shop, còn lại là quà, xếp đúng thứ tự sẽ mở.
        assert_eq!(looks, CountLook::ALL[12..CountLook::ALL.len() - 4]);
    }

    /// Bảng cân bằng ở mục 3.12 của docs/game-nuoi-thu.md. Đổi quà thì đổi cả hai nơi.
    #[test]
    fn the_ladder_stays_a_modest_share_of_what_there_is_to_buy() {
        let worth = |level: i64| (2..=level).flat_map(gifts).map(price).sum::<i64>();
        assert_eq!([10, 20, 30, LAST].map(worth), [1_090, 3_490, 6_960, 29_160]);
        // Mọi món mua một lần: widget cho vui và đồ làm đẹp.
        let once: i64 = shop::WIDGETS.iter().map(|w| w.1.price).chain(shop::DRESS.iter().map(|d| d.1.price)).sum();
        assert_eq!(once, 11_450);
        assert!(worth(20) < once);
        // Phần tặng thêm so với hộp xu vốn có: nhiều nhất một phần tư giá của chừng đó món.
        let extra: i64 = all().into_iter().filter(|(_, g)| matches!(g, Gift::Widget(_))).map(|(_, g)| price(g)).sum();
        assert!(extra * 4 <= once, "{extra} / {once}");
    }

    #[test]
    fn the_next_gift_is_one_level_away() {
        assert_eq!([1, 13, 29, LAST - 1, LAST].map(next), [2, 14, 30, LAST, LAST + 1]);
    }

    #[test]
    fn good_news_names_the_gifts_and_adds_up_the_coins() {
        assert_eq!(told(1, 3), ["Ảnh bìa Cầu vồng", "Thẻ đếm ngày Viên kẹo", "Icon app Xanh điện", "150 xu"]);
        assert_eq!(told(4, 5), ["Trứng Cú Đèn", "100 xu"]);
        assert_eq!(told(LAST, LAST + 1), [format!("{} xu", level_box(LAST + 1))]);
        assert!(told(5, 5).is_empty());
    }
}
