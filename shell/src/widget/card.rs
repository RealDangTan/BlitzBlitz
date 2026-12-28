//! Lời nhắc trên điện thoại: chữ và nút của thông báo, và tấm nhắc. `Reminders.kt` và `RemindActivity.kt` hỏi rồi chuyển
//! mỗi lần bấm về đây. Tấm của một việc nằm ở đáy màn hình, cùng các nút như thẻ nhắc trên PC: Xong, Báo lại, đóng, và bấm
//! chữ thì mở app. Tấm của một Habit thì phủ cả màn hình, xem [`super::hold`]. Đơn vị của tấm nhắc là dp.

use super::hold::{self, Hold, Step};
use super::paint::{Font, Pen, Text, tone, var};
use super::{Face, House, Tap};
use blitz_core::act::{Action, Later};
use blitz_core::note::{self as markdown, Mark};
use blitz_core::remind::{self, Card, Reminder, What};
use blitz_core::wire::Oops;
use blitz_core::{Clock, Data, Day, Hue, Id, Millis, Task, fmt, habits, t, vi};
use serde::{Deserialize, Serialize};

/// Các lựa chọn của "Báo lại", như `reminder_card.rs`.
const LATER: [(&str, Later); 4] =
    [(vi!("10 phút"), Later::Soon), (vi!("1 tiếng"), Later::Hour), (vi!("Tối nay"), Later::Evening), (vi!("Ngày mai"), Later::Tomorrow)];

/// Tấm cao bằng chừng này của màn hình, và không thấp hơn chỗ đủ cho chữ và nút.
const PART: f32 = 0.2;
const LEAST: f32 = 164.0;
/// Khoảng thở dưới hàng nút, để nút không chen vào phím điều hướng của Android.
const AIR: f32 = 36.0;

/// Một lần Kotlin hỏi về một thẻ.
#[derive(Clone, Debug, Deserialize)]
pub struct Ask {
    pub what: What,
    pub id: Id,
    pub at: Millis,
    /// Điều vừa bấm. Không có thì chỉ vẽ.
    #[serde(default)]
    pub tap: Option<Tap>,
    /// Cỡ màn hình: rộng và cao.
    #[serde(default)]
    pub size: (f32, f32),
    /// Chỗ của thanh trạng thái Android ở trên, và của thanh vuốt hay bàn phím ở đáy.
    #[serde(default)]
    pub top: f32,
    #[serde(default)]
    pub foot: f32,
    /// Tấm của Habit đang ở bước nào.
    #[serde(default)]
    pub step: Step,
    /// Đang chọn giờ "Báo lại".
    #[serde(default)]
    pub picking: bool,
    /// Còn bao nhiêu thẻ đợi sau thẻ này.
    #[serde(default)]
    pub more: usize,
}

/// Hình của tấm nhắc.
#[derive(Debug, Serialize)]
pub struct Sheet {
    #[serde(flatten)]
    pub face: Face,
    /// Chỉ Habit mới có, và có thì tấm phủ cả màn hình.
    pub hold: Option<Hold>,
}

/// Habit vừa được ghi một lần.
#[derive(Debug, PartialEq, Serialize)]
pub struct Won {
    /// "+10 XP, vì Habit. +2 xu". Trống khi không có gì.
    pub prize: String,
    /// Mừng xong thì mời kể lại ngày này.
    pub day: Option<Day>,
}

/// Bấm thì làm điều đó, không bấm thì vẽ. Không có tấm là không còn gì để hiện: việc đã xong hay đã xóa, hay Habit đã làm đủ.
pub fn serve(house: &House, mut ask: Ask) -> Result<(Option<Sheet>, Option<Won>), Oops> {
    let r = Reminder { at: ask.at, what: ask.what, id: ask.id.clone() };
    match ask.tap.take() {
        Some(tap) => Ok((None, answer(house, r, tap)?)),
        None => Ok((house.with(|h| sheet(h.data(), &h.clock(), &r, &ask)), None)),
    }
}

pub fn sheet(data: &Data, clock: &Clock, r: &Reminder, ask: &Ask) -> Option<Sheet> {
    match r.what {
        What::Task => draw(data, clock, r, ask).map(|face| Sheet { face, hold: None }),
        What::Habit => hold::draw(data, clock, r, ask).map(|(face, hold)| Sheet { face, hold: Some(hold) }),
    }
}

fn answer(house: &House, r: Reminder, tap: Tap) -> Result<Option<Won>, Oops> {
    // Kể lại là chuyện sau khi đã ghi, lúc đó lời nhắc hết hạn rồi.
    if let Tap::Log { day, feel, text } = tap {
        house.change(|h| h.act(Action::Log { habit: r.id, day, feel, text }))?;
        return Ok(None);
    }
    // Vừa được trả lời ở máy khác thì lần bấm này đã muộn: không tick thêm lần nữa, không báo lại một việc đã xong.
    if !house.with(|h| r.still_due(h.data(), &h.clock())) {
        return Ok(None);
    }
    let mut won = None;
    match tap {
        Tap::Done(id) => {
            house.change(|h| h.act(Action::Done { id, on: None }))?;
        }
        Tap::Press(habit) => {
            let done = house.change(|h| h.act(Action::Press { habit: habit.clone(), amount: Default::default(), on: None }))?;
            let day = house.with(|h| {
                let today = h.clock().today();
                habits::invites_log(h.data(), &habit, today, today).then_some(today)
            });
            won = Some(Won { prize: done.reply.reward().trim_start_matches(['.', ' ']).to_owned(), day });
        }
        Tap::Snooze(to) => {
            house.change(|h| h.act(Action::Snooze { id: r.id.clone(), to }))?;
        }
        _ => {}
    }
    house.change(|h| h.act(Action::Heard(r.clone())))?;
    // App đang mở thì thẻ nhắc trong app của việc này cũng coi như đã trả lời.
    if let House::Live(shell) = house {
        crate::commands::answered(shell, r.id);
    }
    Ok(won)
}

/// Nút chính của một lời nhắc. Ghi chú và đếm ngày không tick xong được, nên là "Đã xem".
fn main_act(card: &Card) -> (&'static str, Tap) {
    match card.what {
        _ if !card.tick => (t!("Đã xem"), Tap::Close),
        What::Task => (t!("Xong"), Tap::Done(card.id.clone())),
        What::Habit => (t!("Xong"), Tap::Press(card.id.clone())),
    }
}

/// Thông báo trên thanh của một lời nhắc. Tính đúng lúc lời nhắc tới, nên con số nào cũng là của lúc đó.
#[derive(Debug, Serialize)]
pub struct Note {
    pub title: String,
    /// Dòng thấy khi thông báo đang gọn.
    pub line: String,
    /// Kéo thông báo ra thì thấy: dòng gọn, rồi những điều giúp bắt tay vào làm.
    pub long: String,
    /// Android cho tối đa ba nút.
    pub acts: Vec<Act>,
}

#[derive(Debug, Serialize)]
pub struct Act {
    pub say: &'static str,
    pub tap: Tap,
}

/// `None` là không còn gì để nhắc: việc đã xong hay đã xóa, hay Habit đã làm đủ.
pub fn note(data: &Data, clock: &Clock, r: &Reminder) -> Option<Note> {
    let card = remind::card(data, clock, std::slice::from_ref(r))?;
    let today = clock.today();
    let mut line = vec![card.line.clone()];
    let mut more = Vec::new();
    match card.what {
        What::Task => more = about(data, clock, data.tasks.get(&card.id)?),
        What::Habit => {
            let habit = data.habits.get(&card.id)?;
            if habit.per_day() > 1 {
                line.push(t!("Hôm nay {}/{}", habits::times_on(data, &habit.id, today), habit.per_day()));
            }
            line.push(habits::streak(data, habit, today).text());
            more.extend(habits::week(data, habit, today).map(habits::Week::text));
            if !habit.least.is_empty() {
                more.push(t!("Ít nhất: {}", habit.least));
            }
        }
    }
    line.retain(|part| !part.is_empty());
    let line = line.join(" · ");
    let long = std::iter::once(line.clone()).chain(more).collect::<Vec<_>>().join("\n");
    let acts = [main_act(&card), (t!("10 phút"), Tap::Snooze(Later::Soon)), (t!("1 tiếng"), Tap::Snooze(Later::Hour))];
    Some(Note { title: card.title, line, long, acts: acts.map(|(say, tap)| Act { say, tap }).into() })
}

/// Hạn, Sub-task còn lại, chỗ bắt đầu lại, và vài dòng đầu của mô tả.
fn about(data: &Data, clock: &Clock, task: &Task) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(day) = task.deadline {
        out.push(t!("Hạn {}", fmt::day(day, clock.today())));
    }
    let mut subs: Vec<&Task> = data.subs(&task.id).collect();
    if !subs.is_empty() {
        subs.sort_by(|a, b| a.order.total_cmp(&b.order));
        out.push(t!("Xong {}/{} Sub-task", subs.iter().filter(|s| s.is_done()).count(), subs.len()));
        if let Some(next) = subs.iter().find(|s| s.is_open()) {
            let title = &next.title;
            out.push(t!("Tiếp theo: {title}", title));
        }
    }
    if !task.next_from.is_empty() {
        let words = &task.next_from;
        out.push(t!("Bắt đầu từ: {words}", words));
    }
    // Dòng Sub-task đã kể ở trên rồi.
    let body = markdown::peek(&task.note, usize::MAX).into_iter().filter(|p| !matches!(p.mark, Mark::Open | Mark::Done));
    out.extend(body.take(3).map(|p| p.text));
    out
}

/// Tấm trượt của một việc, rộng bằng màn hình và chừa `foot` ở đáy.
fn draw(data: &Data, clock: &Clock, r: &Reminder, ask: &Ask) -> Option<Face> {
    let card = remind::card(data, clock, std::slice::from_ref(r))?;
    let &Ask { size: (w, h), foot, picking, more, .. } = ask;
    let tall = (h * PART).max(LEAST + AIR + foot);
    let wide = (w - 32.0).min(448.0);
    let x = (w - wide) / 2.0;
    let mut pen = Pen::default();
    // Chỉ bo hai góc trên: đáy tấm kéo xuống quá hình cho khuất.
    pen.plate([0.0, 0.0, w, tall + 40.0], 22.0, var("--paper"), tone(Hue::Yellow, "--face"), 3.0, 0.0);

    let mut end = x + wide - 28.0;
    if more > 0 {
        end -= 36.0;
        pen.text(Text::new([end, 14.0, 28.0, 20.0], format!("+{more}"), Font::Nunito, 14.0, 20.0, var("--ink-2")).side(1.0));
    }
    // Đang chọn giờ thì các nút cần chỗ của tên việc, nên tên lên dòng đầu.
    let first = if picking { card.title.as_str() } else { card.line.as_str() };
    let line = [x, 14.0, end - x, 20.0];
    pen.text(Text::new(line, first, Font::Nunito, 15.0, 20.0, var("--ink-3")).shrink(12.0));
    pen.icon("x", x + wide - 20.0, 14.0, 20.0, None, var("--ink-3"), 3.0);
    pen.tap([x + wide - 32.0, 2.0, 44.0, 44.0], t!("Đóng, chưa đổi gì"), Tap::Close);

    // Nút đứng sát đáy, phần còn lại ở trên là của chữ.
    let top = tall - foot - AIR - if picking { 114.0 } else { 62.0 };
    if !picking {
        let title = [x, 40.0, wide, top - 46.0];
        pen.text(Text::new(title, card.title.as_str(), Font::Baloo, 22.0, 26.0, var("--ink")).rows(2).middle());
    }
    pen.tap([x - 8.0, 4.0, wide - 32.0, top - 8.0], card.title.as_str(), Tap::Open(Some(card.go())));

    if picking {
        later(&mut pen, x, top, wide);
    } else {
        let half = (wide - 8.0) / 2.0;
        let right = x + half + 8.0;
        let (label, tap) = main_act(&card);
        pen.button([x, top, half, 52.0], Hue::Mint, "check", label, tap);
        pen.button([right, top, half, 52.0], Hue::Gray, "clock", t!("Báo lại"), Tap::Pick);
    }
    let say = format!("{}, {}", card.title, card.line);
    Some(Face { w, h: tall, say, ops: pen.ops, taps: pen.taps })
}

/// Bốn lựa chọn của "Báo lại", hai hàng, cao 104.
pub fn later(pen: &mut Pen, x: f32, y: f32, wide: f32) {
    let half = (wide - 8.0) / 2.0;
    for (i, (label, to)) in LATER.into_iter().enumerate() {
        let at = [x + (i % 2) as f32 * (half + 8.0), y + (i / 2) as f32 * 56.0, half, 48.0];
        pen.button(at, Hue::Gray, "clock", t!(label), Tap::Snooze(to));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::Home;
    use blitz_core::{Cue, Habit, Plan};
    use std::cell::RefCell;

    #[test]
    fn a_covering_card_can_be_answered_with_the_app_closed() {
        let dir = std::env::temp_dir().join(format!("blitz-card-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let house = House::Cold(Box::new(RefCell::new(Home::open(&dir, &dir.join("backups")).unwrap())));
        let now = crate::home::now();
        let task = blitz_core::act::Draft { title: "Gọi mẹ".into(), plan: Some(Plan::on(now.today())), ..Default::default() };
        let id = house.change(|h| h.act(Action::Add(task))).unwrap().reply.made[0].clone();
        let habit = Habit { id: "h".into(), name: "Uống nước".into(), cue: Some(Cue::Time(vec![0])), ..Habit::default() };
        house.change(|h| h.act(Action::Save(vec![habit.into()]))).unwrap();

        let ask = |what, id: &str, tap| Ask {
            what,
            id: id.into(),
            at: now.now,
            tap,
            size: (412.0, 860.0),
            top: 30.0,
            foot: 24.0,
            step: Step::Ask,
            picking: false,
            more: 0,
        };
        let taps = |ask| serve(&house, ask).unwrap().0.map(|s| s.face.taps.into_iter().map(|t| t.tap).collect::<Vec<_>>());
        // Tấm chỉ chiếm phần dưới màn hình, và nút nào cũng đứng cao hơn thanh điều hướng một khoảng.
        let face = serve(&house, ask(What::Task, &id, None)).unwrap().0.unwrap().face;
        assert!(face.h < 860.0 / 3.0);
        assert!(face.taps.iter().all(|spot| spot.at[1] + spot.at[3] <= face.h - 24.0 - 32.0));

        let note_of = |what, id: &str| house.with(|h| note(h.data(), &h.clock(), &Reminder { at: now.now, what, id: id.into() }));
        let acts = |what, id: &str| note_of(what, id).map(|n| n.acts.into_iter().map(|a| a.tap).collect::<Vec<_>>());
        assert_eq!(acts(What::Task, &id).unwrap(), [Tap::Done(id.clone()), Tap::Snooze(Later::Soon), Tap::Snooze(Later::Hour)]);
        assert_eq!(acts(What::Habit, "h").unwrap()[0], Tap::Press("h".into()));

        let shown = taps(ask(What::Task, &id, None)).unwrap();
        assert!([Tap::Done(id.clone()), Tap::Pick, Tap::Close].iter().all(|t| shown.contains(t)));
        assert_eq!(taps(ask(What::Task, &id, Some(Tap::Done(id.clone())))), None);
        assert_eq!(taps(ask(What::Task, &id, None)), None);
        assert_eq!(acts(What::Task, &id), None);

        // Habit thì phủ cả màn hình, và ghi bằng cách nhấn giữ bong bóng.
        let sheet = serve(&house, ask(What::Habit, "h", None)).unwrap().0.unwrap();
        assert_eq!(sheet.face.h, 860.0);
        assert!(sheet.hold.unwrap().open);
        assert!(sheet.face.taps.iter().any(|t| t.tap == Tap::Pick));
        taps(ask(What::Habit, "h", Some(Tap::Snooze(Later::Soon))));
        assert!(house.with(|h| h.data().habits["h"].snoozed.is_some_and(|at| at > now.now)));
        // Bấm nút trên một thông báo đã cũ thì không tính thêm lần nào.
        let presses = || house.with(|h| h.data().completions.len());
        let before = presses();
        taps(ask(What::Habit, "h", Some(Tap::Press("h".into()))));
        assert_eq!((presses(), acts(What::Habit, "h")), (before, None));

        // Habit bật "Nhật ký": ghi xong thì kể lại ngay trên tấm, dù lời nhắc đã hết hạn. Bàn phím mở thì hai nút vẫn ở trên nó.
        let habit = Habit { id: "k".into(), name: "Đọc sách".into(), cue: Some(Cue::Time(vec![0])), journal: true, ..Habit::default() };
        house.change(|h| h.act(Action::Save(vec![habit.into()]))).unwrap();
        let (none, won) = serve(&house, ask(What::Habit, "k", Some(Tap::Press("k".into())))).unwrap();
        let day = won.unwrap().day.unwrap();
        assert!(none.is_none() && taps(ask(What::Habit, "k", None)).is_none());
        for foot in [24.0, 320.0] {
            let tell = serve(&house, Ask { step: Step::Tell(3), foot, ..ask(What::Habit, "k", None) }).unwrap().0.unwrap();
            assert!(tell.hold.unwrap().field.is_some());
            assert!([Tap::Skip, Tap::Close, Tap::Feel(0), Tap::Feel(5)].iter().all(|t| tell.face.taps.iter().any(|s| s.tap == *t)));
            assert!(tell.face.taps.iter().all(|s| s.at[1] + s.at[3] <= 860.0 - foot));
        }
        serve(&house, ask(What::Habit, "k", Some(Tap::Log { day, feel: 3, text: "Hai trang".into() }))).unwrap();
        assert_eq!(house.with(|h| habits::log_on(h.data(), "k", day).map(|l| (l.feel, l.text.clone()))), Some((3, "Hai trang".into())));
        drop(house);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
