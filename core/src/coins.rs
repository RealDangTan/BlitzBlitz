//! Xu: từ đâu tới và còn bao nhiêu. Vì sao chọn những con số này thì xem mục 3.11 của docs/game-nuoi-thu.md.
//!
//! Như XP, số dư không được cất ở đâu mà luôn tính lại từ đầu, nên hai máy luôn thấy như nhau. Ai làm việc thật cũng có
//! xu, kể cả người không bao giờ mở Đảo nhỏ.

use crate::data::Data;
use crate::model::{Decor, Id};
use crate::progress::{self, Level};
use crate::rules::*;
use crate::shop;
use crate::time::Day;
use std::collections::BTreeSet;

/// Ví xu, tách theo nơi xu tới. Quà mở đầu là [`START_COINS`], ai cũng có nên không nằm ở đây.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Purse {
    /// Từ XP: cứ [`XP_PER_COIN`] XP được một xu.
    pub work: i64,
    /// Từ những ngày có làm, mỗi ngày [`DAY_COINS`].
    pub days: i64,
    /// Từ hộp xu của các Level.
    pub levels: i64,
    /// Từ những túi thám hiểm đã mở.
    pub trips: i64,
    /// Đã tiêu ở Shop và mua đất.
    pub spent: i64,
}

impl Purse {
    /// Số xu còn lại. Bỏ tick một việc mà xu của nó đã tiêu thì ở đây là 0, và việc xong sau đó bù phần thiếu trước.
    pub fn left(&self) -> i64 {
        (START_COINS + self.work + self.days + self.levels + self.trips - self.spent).max(0)
    }
}

pub fn purse(data: &Data) -> Purse {
    let gains = progress::gains(data);
    let xp = gains.iter().map(|g| g.1).sum();
    let days: BTreeSet<Day> = gains.iter().map(|g| g.0.day).collect();
    let level = Level::of(xp).level;
    // Mua rồi mới tới Level tặng đúng món đó thì số xu đã trả tự về lại, nên mua sớm không bao giờ thiệt.
    let gifted = |d: &Decor| shop::gift_level(&d.item).is_some_and(|n| level >= n);
    // Widget nay đã có sẵn cho mọi người cũng vậy: lần mua cũ không tính là đã tiêu nữa. Bản ghi vẫn nguyên, nên máy nào
    // cũng tính ra như nhau và xu chỉ về một lần.
    let back = |d: &Decor| d.returned.is_some() || gifted(d) || shop::is_freed(&d.item);
    let bought: i64 = data.decors.values().filter(|d| !back(d)).map(|d| d.paid).sum();
    let land: i64 = data.plots.values().map(|p| p.paid).sum();
    Purse {
        work: xp / XP_PER_COIN,
        days: days.len() as i64 * DAY_COINS,
        levels: (2..=level).map(level_box).sum(),
        trips: data.trips.values().filter(|t| t.opened.is_some()).map(|t| t.coins + t.extra).sum(),
        spent: bought + land,
    }
}

/// Xu mà những Completion vừa ghi này đem lại, để báo ngay lúc xong việc. Không kể hộp xu của Level, vì nó được báo riêng.
pub(crate) fn gained(data: &Data, done: &[Id]) -> i64 {
    let (new, old): (Vec<_>, Vec<_>) = progress::gains(data).into_iter().partition(|g| done.contains(&g.0.id));
    let fresh: BTreeSet<Day> = new.iter().map(|g| g.0.day).filter(|day| old.iter().all(|g| g.0.day != *day)).collect();
    let before: i64 = old.iter().map(|g| g.1).sum();
    let after = before + new.iter().map(|g| g.1).sum::<i64>();
    after / XP_PER_COIN - before / XP_PER_COIN + fresh.len() as i64 * DAY_COINS
}
