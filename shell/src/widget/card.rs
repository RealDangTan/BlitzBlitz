//! Tấm nhắc ở đáy màn hình điện thoại, hiện cả khi máy đang khóa. `RemindActivity.kt` hỏi vẽ rồi chuyển mỗi lần bấm
//! về đây. Cùng các nút như thẻ nhắc trên PC: Xong, Báo lại, đóng, và bấm chữ thì mở app. Đơn vị là dp.

use super::paint::{Font, Pen, Text, tone, var};
use super::{Face, House, Tap};
use blitz_core::act::{Action, Later};
use blitz_core::remind::{self, Reminder, What};
use blitz_core::wire::Oops;
use blitz_core::{Clock, Data, Hue, Id, Millis, fmt, t, vi};
use serde::Deserialize;

/// Các lựa chọn của "Báo lại", như `reminder_card.rs`.
const LATER: [(&str, Later); 4] =
    [(vi!("10 phút"), Later::Soon), (vi!("1 tiếng"), Later::Hour), (vi!("Tối nay"), Later::Evening), (vi!("Ngày mai"), Later::Tomorrow)];

/// Tấm cao bằng chừng này của màn hình, và không thấp hơn chỗ đủ cho chữ và nút.
const PART: f32 = 0.2;
const LEAST: f32 = 164.0;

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
    /// Chỗ của thanh vuốt Android ở đáy, tấm phải đứng cao hơn.
    #[serde(default)]
    pub foot: f32,
    /// Đang chọn giờ "Báo lại".
    #[serde(default)]
    pub picking: bool,
    /// Còn bao nhiêu thẻ đợi sau thẻ này.
    #[serde(default)]
    pub more: usize,
}

/// `None` là không còn thẻ để hiện: vừa trả lời xong, việc đã xong hay đã xóa, hay Habit đã làm đủ.
pub fn serve(house: &House, ask: Ask) -> Result<Option<Face>, Oops> {
    let r = Reminder { at: ask.at, what: ask.what, id: ask.id };
    match ask.tap {
        Some(tap) => answer(house, r, tap).map(|()| None),
        None => Ok(house.with(|h| draw(h.data(), &h.clock(), &r, ask.size, ask.foot, ask.picking, ask.more))),
    }
}

fn answer(house: &House, r: Reminder, tap: Tap) -> Result<(), Oops> {
    match tap {
        Tap::Done(id) => {
            house.change(|h| h.act(Action::Done { id, on: None }))?;
        }
        Tap::Press(habit) => {
            house.change(|h| h.act(Action::Press { habit, amount: Default::default(), on: None }))?;
        }
        Tap::Snooze(to) if r.what == What::Task => {
            house.change(|h| h.act(Action::Snooze { id: r.id.clone(), to }))?;
        }
        // Lời nhắc của Habit chỉ có giờ của mỗi ngày, nên "Báo lại" nằm ở danh sách riêng.
        Tap::Snooze(to) => match house {
            House::Live(shell) => {
                crate::commands::later_habit(shell, r.id, to);
                return Ok(());
            }
            House::Cold(home) => {
                let home = home.borrow();
                let at = to.at(&home.data().prefs(), &home.clock());
                home.snooze_habit(&r.id, at)?;
            }
        },
        _ => {}
    }
    // App đang mở thì thẻ nhắc trong app của việc này cũng coi như đã trả lời.
    if let House::Live(shell) = house {
        crate::commands::answered(shell, r.id);
    }
    Ok(())
}

/// Hình của riêng tấm trượt, rộng bằng màn hình `(w, h)` và chừa `foot` ở đáy.
pub fn draw(data: &Data, clock: &Clock, r: &Reminder, (w, h): (f32, f32), foot: f32, picking: bool, more: usize) -> Option<Face> {
    let card = remind::card(data, clock, std::slice::from_ref(r))?;
    let tall = (h * PART).max(LEAST + foot);
    let wide = (w - 32.0).min(448.0);
    let x = (w - wide) / 2.0;
    let mut pen = Pen::default();
    // Chỉ bo hai góc trên: đáy tấm kéo xuống quá hình cho khuất.
    pen.plate([0.0, 0.0, w, tall + 40.0], 22.0, var("--paper"), tone(Hue::Yellow, "--face"), 3.0, 0.0);

    let mut lead = 0.0;
    if let Some((icon, hue)) = &card.icon {
        pen.icon(icon, x, 13.0, 22.0, Some(tone(*hue, "--fill")), tone(*hue, "--tink"), 2.0);
        lead = 30.0;
    }
    let mut end = x + wide - 28.0;
    if more > 0 {
        end -= 36.0;
        pen.text(Text::new([end, 14.0, 28.0, 20.0], format!("+{more}"), Font::Nunito, 14.0, 20.0, var("--ink-2")).side(1.0));
    }
    // Đang chọn giờ thì các nút cần chỗ của tên việc, nên tên lên dòng đầu.
    let first = if picking { card.title.as_str() } else { card.line.as_str() };
    let line = [x + lead, 14.0, end - x - lead, 20.0];
    pen.text(Text::new(line, first, Font::Nunito, 15.0, 20.0, var("--ink-3")).shrink(12.0));
    pen.icon("x", x + wide - 20.0, 14.0, 20.0, None, var("--ink-3"), 3.0);
    pen.tap([x + wide - 32.0, 2.0, 44.0, 44.0], t!("Đóng, chưa đổi gì"), Tap::Close);

    // Nút đứng sát đáy, phần còn lại ở trên là của chữ.
    let top = tall - foot - if picking { 114.0 } else { 62.0 };
    if !picking {
        let title = [x, 40.0, wide, top - 46.0];
        pen.text(Text::new(title, card.title.as_str(), Font::Baloo, 22.0, 26.0, var("--ink")).rows(2).middle());
    }
    pen.tap([x - 8.0, 4.0, wide - 32.0, top - 8.0], card.title.as_str(), Tap::Open(Some(card.go())));

    let half = (wide - 8.0) / 2.0;
    let right = x + half + 8.0;
    if picking {
        for (i, (label, to)) in LATER.into_iter().enumerate() {
            let at = [if i % 2 == 0 { x } else { right }, top + (i / 2) as f32 * 56.0, half, 48.0];
            pen.button(at, Hue::Gray, "clock", t!(label), Tap::Snooze(to));
        }
    } else {
        // Ghi chú và đếm ngày không tick xong được: nút chính là "Đã xem".
        let (label, tap) = match card.what {
            _ if !card.tick => (t!("Đã xem"), Tap::Close),
            What::Task => (t!("Xong"), Tap::Done(card.id.clone())),
            What::Habit => (t!("Xong"), Tap::Press(card.id.clone())),
        };
        pen.button([x, top, half, 52.0], Hue::Mint, "check", label, tap);
        pen.button([right, top, half, 52.0], Hue::Gray, "clock", t!("Báo lại"), Tap::Pick);
    }
    let say = format!("{}, {}", card.title, card.line);
    Some(Face { w, h: tall, say, ops: pen.ops, taps: pen.taps })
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

        let ask = |what, id: &str, tap| Ask { what, id: id.into(), at: now.now, tap, size: (412.0, 860.0), foot: 24.0, picking: false, more: 0 };
        let taps = |ask| serve(&house, ask).unwrap().map(|face| face.taps.into_iter().map(|t| t.tap).collect::<Vec<_>>());
        // Tấm chỉ chiếm phần dưới màn hình.
        assert!(serve(&house, ask(What::Task, &id, None)).unwrap().unwrap().h < 860.0 / 4.0);

        let shown = taps(ask(What::Task, &id, None)).unwrap();
        assert!([Tap::Done(id.clone()), Tap::Pick, Tap::Close].iter().all(|t| shown.contains(t)));
        assert_eq!(taps(ask(What::Task, &id, Some(Tap::Done(id.clone())))), None);
        assert_eq!(taps(ask(What::Task, &id, None)), None);

        assert!(taps(ask(What::Habit, "h", None)).unwrap().contains(&Tap::Press("h".into())));
        taps(ask(What::Habit, "h", Some(Tap::Snooze(Later::Soon))));
        assert_eq!(house.with(|h| h.snoozed_habits().len()), 1);
        drop(house);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
