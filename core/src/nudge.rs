//! Lời nhắc Habit biết im (docs/development-note.md, N1 tới N3). Chỉ cho Habit có đúng một giờ nhắc.

use crate::data::Data;
use crate::habits::{is_rest, presses, times_on};
use crate::model::*;
use crate::remind::is_quiet;
use crate::rules::*;
use crate::time::*;
use std::collections::BTreeMap;

/// Mỗi Habit mỗi ngày một bản ghi, nên nhiều máy cùng hiện thẻ thì vẫn là một.
pub fn id(habit: &str, day: Day) -> Id {
    format!("n-{habit}-{day}")
}

/// N1: mấy thẻ gần nhất đều hiện mà hết ngày vẫn không có lần ghi nào, nên đang thôi nhắc.
pub fn is_resting(data: &Data, habit: &Habit, today: Day) -> bool {
    only_time(habit).is_some() && ignored(data, habit, &shown(data, habit), today)
}

/// N2: Weekly review nên hỏi "Đổi sang lúc nào?". Một lần cho mỗi lần đặt giờ.
pub fn wants_new_time(data: &Data, habit: &Habit, today: Day) -> bool {
    habit.cue_asked < Some(since(habit)) && habit.is_live() && habit.settled.is_none() && is_resting(data, habit, today)
}

/// Lời nhắc của một Habit sẽ hiện lúc nào, và ngày nào thì thôi. Đọc các lần nhấn một lần, dùng cho nhiều ngày.
pub(crate) struct Nudges<'a> {
    data: &'a Data,
    habit: &'a Habit,
    /// Những ngày đã hiện thẻ, và lời nhắc của thẻ đó là lúc nào.
    shown: BTreeMap<Day, Millis>,
    /// N3: đã làm đều.
    steady: bool,
    /// Phút hiện thẻ, từ nửa đêm đầu ngày đó: 1 giờ sáng thuộc ngày hôm trước nên là 1500.
    pub minute: Minute,
}

impl<'a> Nudges<'a> {
    /// `None` khi Habit không có đúng một giờ nhắc.
    pub fn of(data: &'a Data, habit: &'a Habit, clock: &Clock) -> Option<Nudges<'a>> {
        let cue = only_time(habit)?;
        let cue = if cue < clock.day_start as Minute * 60 { cue + 1440 } else { cue };
        let usual = usual(data, habit, clock.today());
        // Giờ thường làm rơi vào giờ im lặng thì nhắc theo Cue: thẻ không kêu lúc khuya dễ bị lỡ.
        let hush = data.prefs().hush;
        let minute = usual.filter(|m| !is_quiet(hush, m % 1440)).map_or(cue, |m| m.max(cue));
        Some(Nudges { data, habit, shown: shown(data, habit), steady: usual.is_some(), minute })
    }

    /// Lời nhắc lúc `at` của ngày đó còn được hiện thẻ không. Mỗi ngày một lời nhắc, nên đã nhắc ở giờ khác thì thôi. Thẻ
    /// của chính lời nhắc này đã hiện ở máy khác thì máy này vẫn phải hiện: ở đó có thể không có ai. Có ai trả lời chưa thì
    /// [`crate::remind::Reminder::still_due`] xét, các điều kiện chung thì [`crate::habits::wants_reminder`] xét.
    pub fn allows(&self, day: Day, at: Millis) -> bool {
        let began = self.steady && times_on(self.data, &self.habit.id, day) > 0;
        let other = self.shown.get(&day).is_some_and(|was| *was != at);
        !began && !other && !ignored(self.data, self.habit, &self.shown, day)
    }

    /// Tính tiếp các ngày sau như thể thẻ ngày này đã hiện. Điện thoại giao lời nhắc trước nhiều ngày, nên nếu người dùng
    /// không mở app thì nó cũng tự im sau đúng số thẻ đó.
    pub fn show(&mut self, day: Day, at: Millis) {
        self.shown.insert(day, at);
    }
}

fn only_time(habit: &Habit) -> Option<Minute> {
    match &habit.cue {
        Some(Cue::Time(all)) if all.len() == 1 => Some(all[0]),
        _ => None,
    }
}

/// Mọi thứ đếm lại từ lần cuối người dùng đổi Cue hoặc bấm bật lại.
fn since(habit: &Habit) -> Millis {
    habit.cue_at.unwrap_or(0)
}

fn shown(data: &Data, habit: &Habit) -> BTreeMap<Day, Millis> {
    data.nudges.values().filter(|n| n.habit == habit.id && n.at >= since(habit)).map(|n| (n.day, n.at)).collect()
}

/// Ngày `today` chưa hết nên chưa tính. Rest day không phải là lờ. Ghi bù cũng là ghi.
fn ignored(data: &Data, habit: &Habit, shown: &BTreeMap<Day, Millis>, today: Day) -> bool {
    let last = shown.range(..today).rev().map(|(day, _)| *day).filter(|day| !is_rest(data, &habit.id, *day)).take(NUDGES_TO_REST);
    last.filter(|day| times_on(data, &habit.id, *day) == 0).count() == NUDGES_TO_REST
}

/// Giờ thường làm: giờ đứng giữa của lần nhấn đầu tiên trong các ngày có làm gần nhất. Hôm nay không tính, để giờ nhắc
/// không đổi giữa ngày. Chưa đủ ngày thì `None`.
fn usual(data: &Data, habit: &Habit, today: Day) -> Option<Minute> {
    let mut first: BTreeMap<Day, Minute> = BTreeMap::new();
    // Ghi bù thì lúc làm chỉ là đoán, và khác lúc ghi.
    for c in presses(data, &habit.id).filter(|c| c.at >= since(habit) && c.day < today && c.created == Some(c.at)) {
        let minute = ((c.at - Clock::new(0, c.tz).at(c.day, 0)) / MINUTE_MS) as Minute;
        first.entry(c.day).and_modify(|m| *m = minute.min(*m)).or_insert(minute);
    }
    let mut last: Vec<Minute> = first.into_values().rev().take(STEADY_DAYS).collect();
    last.sort_unstable();
    (last.len() == STEADY_DAYS).then(|| (last[(STEADY_DAYS - 1) / 2] + last[STEADY_DAYS / 2]) / 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::habits::rest_id;
    use crate::remind;

    /// Ngày `n` của tháng 12, lúc trưa.
    fn noon(n: u32) -> Clock {
        let c = Clock::new(0, 420);
        Clock { now: c.at(d(n), 720), ..c }
    }

    fn d(n: u32) -> Day {
        Day::from_ymd_opt(2026, 12, n).unwrap()
    }

    fn habit(times: &[Minute]) -> Data {
        let mut data = Data::default();
        data.put(Habit { id: "h".into(), created: Some(1), cue: Cue::times(times.to_vec()), ..Habit::default() }.into());
        data
    }

    /// Nhấn vào ngày `day`, `minute` phút sau nửa đêm đầu ngày đó.
    fn press(data: &mut Data, day: u32, minute: Minute) {
        let at = noon(day).at(d(day), minute);
        let id = format!("c{}", data.completions.len());
        data.put(Completion { id, created: Some(at), what: Did::Habit, of: "h".into(), at, tz: 420, day: d(day), ..Completion::default() }.into());
    }

    /// Ghi bù: ghi hai ngày sau, lúc làm được đoán là buổi trưa.
    fn fill_in(data: &mut Data, day: u32) {
        press(data, day, 720);
        let last = data.completions.values_mut().find(|c| c.day == d(day)).unwrap();
        last.created = Some(last.at + 2 * DAY_MS);
    }

    /// Thẻ đã hiện lúc 8 giờ sáng những ngày này.
    fn show(data: &mut Data, days: &[u32]) {
        for n in days {
            let at = noon(*n).at(d(*n), 480);
            data.put(Nudge { id: id("h", d(*n)), created: Some(at), habit: "h".into(), day: d(*n), at }.into());
        }
    }

    fn set(data: &mut Data, f: impl FnOnce(&mut Habit)) {
        f(data.habits.get_mut("h").unwrap());
    }

    fn resting(data: &Data, day: u32) -> bool {
        is_resting(data, &data.habits["h"], d(day))
    }

    fn asks(data: &Data, day: u32) -> bool {
        wants_new_time(data, &data.habits["h"], d(day))
    }

    /// Các thẻ hiện từ 4 giờ sáng ngày `from` tới trước 4 giờ sáng ngày `to`, tính lúc đầu khoảng: "15 8:00".
    fn cards(data: &Data, from: u32, to: u32) -> Vec<String> {
        let c = noon(from);
        let start = c.start_of(d(from));
        let found = remind::between(data, &Clock { now: start, ..c }, start, c.start_of(d(to)) - 1);
        let text = |at: Millis| {
            let day = c.day_of(at);
            let minute = (at - c.at(day, 0)) / MINUTE_MS;
            format!("{} {}:{:02}", days_between(d(1), day) + 1, minute / 60, minute % 60)
        };
        found.iter().map(|r| text(r.at)).collect()
    }

    fn card(data: &Data, day: u32) -> Option<String> {
        cards(data, day, day + 1).pop()
    }

    #[test]
    fn three_ignored_cards_in_a_row_stop_the_reminder() {
        let mut data = habit(&[480]);
        show(&mut data, &[20, 21, 22]);
        assert!(!resting(&data, 22), "hôm nay chưa hết");
        assert!(resting(&data, 23));
        assert_eq!(card(&data, 23), None);
        // Làm rồi ghi mà không bấm vào thẻ thì không phải là lờ.
        let mut did = data.clone();
        press(&mut did, 21, 1200);
        assert!(!resting(&did, 23));
        assert_eq!(card(&did, 23).as_deref(), Some("23 8:00"));
        show(&mut did, &[23, 24]);
        assert!(resting(&did, 25));
    }

    #[test]
    fn filling_in_a_day_later_means_it_was_not_ignored() {
        let mut data = habit(&[480]);
        show(&mut data, &[20, 21, 22]);
        fill_in(&mut data, 22);
        assert!(!resting(&data, 24));
    }

    #[test]
    fn a_rest_day_is_not_an_ignored_card() {
        let mut data = habit(&[480]);
        show(&mut data, &[20, 21, 22]);
        data.put(RestDay { id: rest_id("h", d(21)), created: Some(1), habit: "h".into(), day: d(21) }.into());
        assert!(!resting(&data, 23));
        show(&mut data, &[23]);
        assert!(resting(&data, 24));
    }

    #[test]
    fn a_new_time_is_asked_for_once() {
        let mut data = habit(&[480]);
        assert!(!asks(&data, 23));
        show(&mut data, &[20, 21, 22]);
        assert!(asks(&data, 23));
        set(&mut data, |h| h.cue_asked = Some(noon(23).now));
        assert!(!asks(&data, 24));
        // Bật lại rồi lại bị lờ thì được hỏi lại.
        set(&mut data, |h| h.cue_at = Some(noon(24).now));
        assert!(!resting(&data, 25) && !asks(&data, 25));
        show(&mut data, &[25, 26, 27]);
        assert!(asks(&data, 28));
        set(&mut data, |h| h.stowed = true);
        assert!(!asks(&data, 28));
    }

    #[test]
    fn a_habit_with_many_times_is_left_alone() {
        let mut data = habit(&[480, 1200]);
        show(&mut data, &[20, 21, 22]);
        (1..=14).for_each(|day| press(&mut data, day, 540));
        assert!(!resting(&data, 23));
        assert_eq!(cards(&data, 23, 24), ["23 8:00", "23 20:00"]);
    }

    #[test]
    fn reminders_given_out_ahead_stop_by_themselves() {
        let mut data = habit(&[480]);
        assert_eq!(cards(&data, 15, 29), ["15 8:00", "16 8:00", "17 8:00"]);
        // Đã lờ một thẻ thì chỉ còn hai.
        show(&mut data, &[14]);
        assert_eq!(cards(&data, 15, 29), ["15 8:00", "16 8:00"]);
        press(&mut data, 14, 1200);
        assert_eq!(cards(&data, 15, 29).len(), 3);
    }

    #[test]
    fn days_asleep_are_not_ignored_cards() {
        let data = habit(&[480]);
        // Máy ngủ từ tối 14, mở lại trưa 20. Không thẻ nào hiện trong lúc đó, nên thẻ hôm nay vẫn phải hiện.
        let found = remind::fresh(&data, &noon(20), noon(14).now, noon(20).now);
        assert_eq!(found.iter().map(|r| r.at).collect::<Vec<_>>(), [noon(20).at(d(20), 480)]);
    }

    #[test]
    fn a_cue_in_the_quiet_hours_shows_at_its_own_time() {
        let data = habit(&[1410]);
        assert_eq!(cards(&data, 15, 29), ["15 23:30", "16 23:30", "17 23:30"]);
    }

    #[test]
    fn a_card_shown_on_another_device_still_shows_here() {
        let mut data = habit(&[480]);
        show(&mut data, &[15]);
        let at = noon(15).at(d(15), 480);
        let fresh = |data: &Data, from: Millis, to: Millis| -> Vec<Millis> {
            remind::fresh(data, &Clock { now: to, ..noon(15) }, from, to).iter().map(|r| r.at).collect()
        };
        assert_eq!(fresh(&data, at - 500, at), [at], "máy kia nhanh hơn một nhịp");
        assert_eq!(fresh(&data, noon(14).now, noon(15).now), [at], "máy này mở muộn");
        // Đồng hồ máy kia chạy nhanh: thẻ đã hiện ở đó mà ở đây chưa tới giờ, điện thoại vẫn phải giữ chuông.
        let early = Clock { now: at - 2000, ..noon(15) };
        assert_eq!(remind::between(&data, &early, early.now, at + 1)[0].at, at);
        // Đã đóng hay đã làm thì thôi, dù là ở máy nào.
        let mut closed = data.clone();
        set(&mut closed, |h| h.heard = Some(at));
        assert!(fresh(&closed, at - 500, at).is_empty() && fresh(&closed, noon(14).now, noon(15).now).is_empty());
        let mut did = data.clone();
        press(&mut did, 15, 470);
        assert!(fresh(&did, at - 500, at).is_empty());
        // Ba thẻ trước đều bị lờ thì vẫn im, dù máy kia đã lỡ hiện thêm một thẻ.
        show(&mut data, &[12, 13, 14]);
        assert!(fresh(&data, at - 500, at).is_empty());
    }

    #[test]
    fn a_day_has_one_card_even_when_devices_disagree_on_the_time() {
        let mut data = habit(&[480]);
        (1..=14).for_each(|day| press(&mut data, day, 540));
        assert_eq!(card(&data, 15).as_deref(), Some("15 9:00"));
        // Máy kia chưa nhận đủ các lần nhấn nên đã nhắc theo Cue.
        show(&mut data, &[15]);
        assert_eq!(card(&data, 15), None);
        // Đổi giờ thì giờ mới có tác dụng ngay hôm đó.
        set(&mut data, |h| (h.cue, h.cue_at) = (Cue::times([900]), Some(noon(15).now)));
        assert_eq!(card(&data, 15).as_deref(), Some("15 15:00"));
    }

    #[test]
    fn a_steady_habit_is_reminded_at_its_usual_time() {
        let mut data = habit(&[480]);
        // Bảy ngày lúc 8:30, bảy ngày lúc 9:00. Lần nhấn thứ hai trong ngày không tính.
        for day in 1..=13 {
            press(&mut data, day, if day <= 7 { 510 } else { 540 });
            press(&mut data, day, 1200);
        }
        assert_eq!(card(&data, 15).as_deref(), Some("15 8:00"), "mới 13 ngày");
        press(&mut data, 14, 540);
        assert_eq!(card(&data, 15).as_deref(), Some("15 8:45"));
        // Làm nhiều lần một ngày: đã bắt đầu rồi thì khỏi nhắc.
        set(&mut data, |h| h.daily_goal = 3);
        assert_eq!(card(&data, 15).as_deref(), Some("15 8:45"));
        press(&mut data, 15, 500);
        assert_eq!(card(&data, 15), None);
        assert_eq!(card(&data, 16).as_deref(), Some("16 8:45"));
    }

    #[test]
    fn a_usual_time_before_the_cue_changes_nothing() {
        let mut data = habit(&[480]);
        (1..=14).for_each(|day| press(&mut data, day, 420));
        assert_eq!(card(&data, 15).as_deref(), Some("15 8:00"));
    }

    #[test]
    fn filled_in_days_say_nothing_about_the_usual_time() {
        let mut data = habit(&[480]);
        (1..=13).for_each(|day| press(&mut data, day, 540));
        fill_in(&mut data, 14);
        assert_eq!(card(&data, 15).as_deref(), Some("15 8:00"));
    }

    #[test]
    fn a_new_cue_forgets_the_old_usual_time() {
        let mut data = habit(&[480]);
        (1..=14).for_each(|day| press(&mut data, day, 1200));
        assert_eq!(card(&data, 15).as_deref(), Some("15 20:00"));
        set(&mut data, |h| h.cue_at = Some(noon(14).now));
        assert_eq!(card(&data, 15).as_deref(), Some("15 8:00"));
    }

    #[test]
    fn a_usual_time_in_the_quiet_hours_falls_back_to_the_cue() {
        let mut data = habit(&[1260]);
        data.put(Prefs { hush: Some((23, 7)), created: Some(1), ..data.prefs() }.into());
        (1..=14).for_each(|day| press(&mut data, day, 1440 + 30));
        assert_eq!(card(&data, 15).as_deref(), Some("15 21:00"));
        data.put(Prefs { hush: None, created: Some(1), ..data.prefs() }.into());
        assert_eq!(card(&data, 15).as_deref(), Some("15 24:30"));
        // Cue lúc 1 giờ sáng thuộc ngày hôm trước, nên muộn hơn giờ thường làm.
        set(&mut data, |h| h.cue = Cue::times([60]));
        assert_eq!(card(&data, 15).as_deref(), Some("15 25:00"));
    }
}
