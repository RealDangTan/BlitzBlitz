//! D24. Hũ quà: phần đã tích, luôn tính lại từ XP (docs/development-note.md, G1).

use crate::data::Data;
use crate::model::*;
use crate::progress;
use crate::rules::XP_PER_HOUR;
use crate::time::Millis;
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Món đầu nên vừa tầm vài ngày, để người dùng thấy hũ đầy thật một lần.
pub const FIRST_JAR: (u16, u16) = (10, 15);
/// Vài năm làm đều mới tới số này. Gõ nhầm thêm một số 0 thì dừng ở đây.
pub const JAR_HOURS_MOST: u16 = 2_000;

/// Hũ đang để dành, cùng phần đã tích trong đó.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub jar: Jar,
    pub xp: i64,
    /// Lúc hũ đầy, nếu đã đầy.
    pub full: Option<Millis>,
}

/// Một món đã nhận, và những việc đã đổi lấy nó, việc nhiều công sức nhất trước.
#[derive(Clone, Debug, PartialEq)]
pub struct Gift {
    pub jar: Jar,
    pub works: Vec<Work>,
}

/// Một việc hay Habit đã góp vào hũ. Làm nhiều lần thì gom lại thành một.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Work {
    pub title: String,
    pub times: usize,
    pub xp: i64,
}

impl Saved {
    fn price(&self) -> i64 {
        price(&self.jar)
    }

    pub fn is_full(&self) -> bool {
        self.xp >= self.price()
    }

    /// Số giờ tròn đã tích, nhiều nhất bằng giá của hũ.
    pub fn hours(&self) -> i64 {
        self.xp.min(self.price()) / XP_PER_HOUR as i64
    }

    /// Còn mấy giờ. Làm tròn lên, nên cộng với [`Saved::hours`] luôn ra đúng giá.
    pub fn left(&self) -> i64 {
        i64::from(self.jar.hours) - self.hours()
    }

    /// Hũ có chỗ cho `most` viên bi thì đang có mấy viên. Đã tích là phải thấy một viên; chưa đầy thì còn chỗ trống.
    pub fn marbles(&self, most: usize) -> usize {
        match self.xp {
            0 => 0,
            _ if self.is_full() => most,
            xp => (xp as usize * most / self.price().max(1) as usize).clamp(1, most.saturating_sub(1).max(1)),
        }
    }
}

fn price(jar: &Jar) -> i64 {
    i64::from(jar.hours) * XP_PER_HOUR as i64
}

fn end(jar: &Jar) -> Option<Millis> {
    jar.got.or(jar.dropped)
}

/// Những gì đã vào một hũ.
struct Fill<'a> {
    jar: &'a Jar,
    /// Phần dư của hũ trước.
    kept: i64,
    gains: Vec<(&'a Completion, i64)>,
}

impl Fill<'_> {
    fn xp(&self) -> i64 {
        self.kept + self.gains.iter().map(|(_, xp)| xp).sum::<i64>()
    }

    fn full_at(&self) -> Option<Millis> {
        let (price, mut xp) = (price(self.jar), self.kept);
        if xp >= price {
            return self.jar.created;
        }
        let mut gains: Vec<(Option<Millis>, i64)> = self.gains.iter().map(|(c, xp)| (c.created, *xp)).collect();
        gains.sort_unstable();
        gains.into_iter().find_map(|(at, more)| {
            xp += more;
            if xp >= price { at } else { None }
        })
    }

    fn works(&self) -> Vec<Work> {
        let mut all: BTreeMap<(bool, &str), Work> = BTreeMap::new();
        let mut last = "";
        for (c, xp) in &self.gains {
            let w = all.entry((c.what == Did::Habit, &c.of)).or_default();
            // Theo thứ tự thời gian, nên tên cuối cùng là tên mới nhất.
            w.title.clone_from(&c.title);
            w.xp += xp;
            // XP mừng quay lại đi liền sau XP của chính lần tick đó, không phải một lần làm nữa.
            w.times += usize::from(last != c.id);
            last = &c.id;
        }
        let mut works: Vec<Work> = all.into_values().collect();
        works.sort_by_key(|w| Reverse(w.xp));
        works
    }
}

/// Mọi hũ đã xong theo thứ tự, và hũ đang để dành ở cuối nếu có.
///
/// Đi lần lượt qua từng hũ: XP ghi lúc nào thì vào hũ đang mở lúc đó, lúc không có hũ thì không vào đâu. Nhận quà thì
/// phần dư sang hũ kế, thôi một hũ thì phần trong đó đi theo nó. Tính theo lúc ghi chứ không theo ngày làm, để ghi bù
/// việc cũ vẫn vào hũ đang mở, và bỏ tick một việc cũ thì trừ đúng hũ đã nhận việc đó.
fn fills(data: &Data) -> Vec<Fill<'_>> {
    let mut jars: Vec<&Jar> = data.jars.values().collect();
    // Hai máy cùng đặt lúc mất mạng thì có hai hũ mở: hũ đặt trước được tích trước.
    jars.sort_by_key(|j| (end(j).unwrap_or(Millis::MAX), j.created, &j.id));
    let gains = progress::gains(data);
    let (mut kept, mut since) = (0, None);
    let mut out = Vec::new();
    for jar in jars {
        let (from, to) = (jar.created.max(since), end(jar));
        let mine = gains.iter().filter(|(c, ..)| c.created >= from && to.is_none_or(|to| c.created < Some(to)));
        let fill = Fill { jar, kept, gains: mine.map(|(c, xp, _)| (*c, *xp)).collect() };
        // Bỏ tick sau khi đã nhận thì phần dư có thể âm. Quà vẫn là đã nhận, nên hũ kế không gánh phần âm đó.
        kept = if jar.got.is_some() { (fill.xp() - price(jar)).max(0) } else { 0 };
        since = to;
        out.push(fill);
        if to.is_none() {
            break;
        }
    }
    out
}

/// Hũ đang để dành. `None` là chưa đặt món nào.
pub fn open(data: &Data) -> Option<Saved> {
    // Câu này được hỏi sau mỗi thay đổi, nên không có hũ thì khỏi tính lại XP.
    data.jars.values().find(|j| end(j).is_none())?;
    let now = fills(data).pop()?;
    Some(Saved { jar: now.jar.clone(), xp: now.xp(), full: now.full_at() })
}

/// Mọi món đã nhận, mới nhất trước.
pub fn gifts(data: &Data) -> Vec<Gift> {
    let taken = fills(data).into_iter().rev().filter(|f| f.jar.got.is_some());
    taken.map(|f| Gift { jar: f.jar.clone(), works: f.works() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::Clock;

    fn jar(id: &str, created: Millis, hours: u16) -> Jar {
        Jar { id: id.into(), created: Some(created), name: "Tai nghe mới".into(), hours, ..Jar::default() }
    }

    fn done(data: &mut Data, id: &str, at: Millis, effort: Effort) {
        let day = Clock::new(at, 420).today();
        let c = Completion { id: id.into(), created: Some(at), of: id.into(), at, tz: 420, day, effort, ..Completion::default() };
        data.put(c.into());
    }

    /// 440 XP: 8 + 1 + 1 + 1 giờ.
    fn eleven_hours(data: &mut Data, at: Millis) {
        done(data, "a", at, Effort::FullDay);
        done(data, "b", at + 1, Effort::Hour);
        done(data, "c", at + 2, Effort::Hour);
        done(data, "d", at + 3, Effort::Hour);
    }

    #[test]
    fn ten_hours_with_440_xp_is_full_and_the_next_starts_at_one() {
        let mut data = Data::default();
        data.put(jar("j1", 100, 10).into());
        eleven_hours(&mut data, 200);
        let full = open(&data).unwrap();
        assert_eq!((full.xp, full.is_full(), full.hours(), full.left(), full.marbles(36)), (440, true, 10, 0, 36));
        assert_eq!(full.full, Some(202), "8 + 1 + 1 giờ là vừa đủ 10");

        data.put(Jar { got: Some(300), ..full.jar }.into());
        assert_eq!(open(&data), None, "đã nhận, chưa đặt món mới");
        assert_eq!(progress::xp(&data), 440, "nhận quà không trừ XP");
        data.put(jar("j2", 400, 20).into());
        let next = open(&data).unwrap();
        assert_eq!((next.jar.id.as_str(), next.hours(), next.left(), next.full), ("j2", 1, 19, None));
    }

    #[test]
    fn unticking_after_the_gift_never_puts_the_next_jar_in_debt() {
        let mut data = Data::default();
        data.put(Jar { got: Some(300), ..jar("j1", 100, 10) }.into());
        eleven_hours(&mut data, 200);
        data.put(jar("j2", 400, 20).into());
        data.completions.remove("a");
        assert_eq!(open(&data).unwrap().xp, 0);
        done(&mut data, "e", 500, Effort::Hour);
        assert_eq!(open(&data).unwrap().hours(), 1, "việc mới vẫn vào hũ kế từ số 0");
    }

    #[test]
    fn work_done_without_a_jar_goes_nowhere() {
        let mut data = Data::default();
        done(&mut data, "a", 50, Effort::FullDay);
        data.put(jar("j1", 100, 10).into());
        assert_eq!(open(&data).unwrap().xp, 0, "làm trước khi đặt hũ");

        data.put(Jar { got: Some(300), ..jar("j1", 100, 10) }.into());
        eleven_hours(&mut data, 200);
        done(&mut data, "e", 350, Effort::HalfDay);
        data.put(jar("j2", 400, 20).into());
        assert_eq!(open(&data).unwrap().hours(), 1, "chỉ có phần dư, không có việc làm giữa hai hũ");
    }

    #[test]
    fn a_dropped_jar_takes_only_itself() {
        let mut data = Data::default();
        data.put(Jar { dropped: Some(300), ..jar("j1", 100, 10) }.into());
        eleven_hours(&mut data, 200);
        data.put(jar("j2", 400, 20).into());
        assert_eq!((open(&data).unwrap().xp, progress::xp(&data)), (0, 440));
    }

    #[test]
    fn a_new_price_keeps_what_is_inside() {
        let mut data = Data::default();
        data.put(jar("j1", 100, 10).into());
        eleven_hours(&mut data, 200);
        data.put(jar("j1", 100, 22).into());
        let half = open(&data).unwrap();
        assert_eq!((half.is_full(), half.hours(), half.left(), half.marbles(36)), (false, 11, 11, 18));
    }

    #[test]
    fn a_quarter_hour_shows_one_marble_and_no_full_hour() {
        let mut data = Data::default();
        data.put(jar("j1", 100, 10).into());
        assert_eq!(open(&data).unwrap().marbles(36), 0);
        done(&mut data, "a", 200, Effort::Quarter);
        let s = open(&data).unwrap();
        assert_eq!((s.hours(), s.left(), s.marbles(36)), (0, 10, 1));
        done(&mut data, "b", 300, Effort::FullDay);
        done(&mut data, "c", 400, Effort::Hour);
        done(&mut data, "d", 500, Effort::Quarter);
        done(&mut data, "e", 600, Effort::Quarter);
        let s = open(&data).unwrap();
        assert_eq!((s.left(), s.marbles(36)), (1, 35), "còn 10 XP nữa mới đầy thì vẫn chừa một chỗ");
    }

    #[test]
    fn a_gift_remembers_the_work_that_paid_for_it() {
        let mut data = Data::default();
        data.put(Jar { got: Some(300), ..jar("j1", 100, 10) }.into());
        data.put(Jar { dropped: Some(400), ..jar("j2", 300, 10) }.into());
        data.put(Jar { got: Some(600), ..jar("j3", 400, 1) }.into());
        data.put(jar("j4", 600, 20).into());
        done(&mut data, "bỏ đi", 350, Effort::FullDay);
        done(&mut data, "nhỏ", 110, Effort::Hour);
        done(&mut data, "lớn", 120, Effort::FullDay);
        done(&mut data, "sau", 700, Effort::FullDay);
        for (id, at, title) in [("r1", 500, "Báo cáo tuần"), ("r2", 510, "Báo cáo tháng")] {
            done(&mut data, id, at, Effort::Hour);
            let c = data.completions[id].clone();
            data.put(Completion { of: "báo cáo".into(), title: title.into(), ..c }.into());
        }

        let all = gifts(&data);
        let ids: Vec<&str> = all.iter().map(|g| g.jar.id.as_str()).collect();
        assert_eq!(ids, ["j3", "j1"], "món mới nhận trước, hũ đã thôi không phải là quà");
        assert_eq!(all[0].works, [Work { title: "Báo cáo tháng".into(), times: 2, xp: 80 }]);
        assert_eq!(all[1].works.iter().map(|w| w.xp).collect::<Vec<_>>(), [320, 40]);
    }

    #[test]
    fn what_is_left_over_can_fill_the_next_jar_at_once() {
        let mut data = Data::default();
        data.put(Jar { got: Some(300), ..jar("j1", 100, 10) }.into());
        eleven_hours(&mut data, 200);
        data.put(jar("j2", 400, 1).into());
        let next = open(&data).unwrap();
        assert_eq!((next.xp, next.is_full(), next.full), (40, true, Some(400)));
    }

    #[test]
    fn two_devices_setting_a_jar_at_once_fill_the_first_one() {
        let mut data = Data::default();
        data.put(jar("j2", 150, 5).into());
        data.put(jar("j1", 100, 10).into());
        eleven_hours(&mut data, 200);
        assert_eq!(open(&data).unwrap().jar.id, "j1");
    }
}
