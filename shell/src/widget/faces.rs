//! Mười hai widget, theo các mẫu W1 tới W12 của bản vẽ (`.tools/design/Wg*.dc.html`). Thêm Flashcard ở cuối file. Nuôi thú ở `pet.rs`.
//!
//! Mỗi hàm vẽ phần bên trong viền, góc trên trái là (0, 0), rộng `w` cao `h`. Trả về câu cho trình đọc màn hình.
//! Màn hình chính chỉ nhận bấm, nên không có nhấn giữ, kéo hay gõ chữ; cần những thứ đó thì mở app.

use super::board;
use super::paint::{Area, Font, Ink, Pen, Text, WHITE, oval, tone, var};
use super::{Kind, Look, Tap};
use blitz_core::act::Dealing;
use blitz_core::deck::{self, Face};
use blitz_core::focus::small;
use blitz_core::time::{MINUTE_MS, add_days, days_between, week_start, weekday};
use blitz_core::today::{self, by_priority};
use blitz_core::wire::Go;
use blitz_core::{Completion, Data, Day, Did, Effort, Habit, Hue, Id, Millis, Priority, Task, fmt, habits, t};
use chrono::Datelike;
use std::cmp::Reverse;

/// Viền của widget, và phần đáy dày hơn.
pub const RIM: f32 = 2.0;
const FOOT: f32 = 6.0;
/// Tới giờ rồi thì việc còn đứng ở Việc kế tiếp thêm bấy lâu.
const NEXT_STAYS: Millis = 60 * MINUTE_MS;

/// Chỗ của widget trong ô mà launcher dành cho nó.
pub struct Tile {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
}

#[derive(Clone, Copy)]
enum Shade {
    White,
    Tint,
    Face,
}

pub fn face(look: &Look, kind: Kind, pen: &mut Pen, tile: Tile) -> String {
    let (hue, shade) = match kind {
        Kind::Zet | Kind::Profile => (Hue::Grape, Shade::Tint),
        Kind::Lot => (Hue::Yellow, Shade::Face),
        Kind::Pet => (Hue::Sky, Shade::Tint),
        Kind::Flash => (Hue::Mint, Shade::Tint),
        _ => (Hue::Sky, Shade::White),
    };
    let (fill, rim) = match shade {
        Shade::White => (var("--paper"), var("--line-2")),
        Shade::Tint => (tone(hue, "--halo"), tone(hue, "--light")),
        Shade::Face => (tone(hue, "--face"), tone(hue, "--edge")),
    };
    pen.plate([tile.x, tile.y, tile.w, tile.h], tile.r, fill, rim, RIM, FOOT);
    let (w, h) = (tile.w - 2.0 * RIM, tile.h - RIM - FOOT);
    pen.push([0.0; 3], [tile.x + RIM, tile.y + RIM, 1.0], Some([0.0, 0.0, w, h, tile.r - RIM]));
    let draw = match kind {
        Kind::Zet => zet,
        Kind::Add => add,
        Kind::Next => next,
        Kind::Lot => lot,
        Kind::Week => week,
        Kind::Matrix => matrix,
        Kind::Habit => habit,
        Kind::Bubbles => bubbles,
        Kind::Profile => profile,
        Kind::Board => recent_board,
        Kind::Photo => photo,
        Kind::Count => count,
        Kind::Pet => super::pet::face,
        Kind::Flash => flash,
    };
    let say = draw(look, pen, w, h);
    pen.pop();
    say
}

pub(super) fn baloo(at: Area, text: impl Into<String>, size: f32, line: f32, ink: Ink) -> Text {
    Text::new(at, text, Font::Baloo, size, line, ink)
}

pub(super) fn nunito(at: Area, text: impl Into<String>, size: f32, line: f32, ink: Ink) -> Text {
    Text::new(at, text, Font::Nunito, size, line, ink)
}

pub(super) fn open(go: Go) -> Tap {
    Tap::Open(Some(go))
}

/// Chưa có gì để vẽ: Zét và một câu, bấm vào thì mở app.
fn hollow(pen: &mut Pen, w: f32, h: f32, text: &str) -> String {
    hollow_to(pen, w, h, text, Tap::Open(None))
}

fn hollow_to(pen: &mut Pen, w: f32, h: f32, text: &str, tap: Tap) -> String {
    let size = (h * 0.42).min(84.0);
    pen.zet((w - size) / 2.0, h * 0.12, size, false, true);
    let top = h * 0.16 + size;
    pen.text(nunito([14.0, top, w - 28.0, h - top - 8.0], text, 15.0, 19.0, var("--ink-2")).rows(3).side(0.5).middle());
    pen.tap([0.0, 0.0, w, h], text, tap);
    text.to_owned()
}

/// Ô tick của một việc trong danh sách, và nó vừa được tick ở widget này chưa.
fn tick(look: &Look, pen: &mut Pen, x: f32, y: f32, size: f32, task: &Task) -> bool {
    let done = look.is_last(&task.id) && look.data.tasks.get(&task.id).is_some_and(Task::is_done);
    let tap = if done { Tap::Undo } else { Tap::Done(task.id.clone()) };
    pen.tick(x, y, size, task.priority, &task.title, done, tap);
    done
}

fn title_ink(done: bool) -> Ink {
    var(if done { "--ink-3" } else { "--ink" })
}

/// W1. Zét nói việc kế tiếp của hôm nay, tick ngay tại chỗ.
fn zet(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let now = today::today(look.data, &look.clock);
    let left = now.count();
    let first = now.picks.iter().chain(&now.due).chain(&now.rest).chain(&now.carried).next();
    let cheer = look.last.is_some();
    pen.path(oval(68.0, h - 19.0, 56.0, 7.0), Some(tone(Hue::Grape, "--light")), None, 0.0);
    pen.zet(10.0, h - 134.0, 116.0, cheer || first.is_none(), true);
    pen.tap([0.0, 0.0, 132.0, h], t!("Mở BlitzBlitz"), Tap::Open(None));

    let bubble = [140.0, 12.0, w - 152.0, h - 88.0];
    let paper = var("--paper");
    pen.block(bubble, 18.0, paper);
    pen.push([0.0; 3], [128.0, 50.0, 1.0], None);
    pen.path("M16 0v22L1.5 13Q0 11.5 2 10.3Z", Some(paper), None, 0.0);
    pen.pop();
    let (x, wide) = (154.0, w - 180.0);
    let button = [140.0, h - 62.0, w - 152.0, 52.0];
    let speak = |pen: &mut Pen, text: &str| {
        pen.text(baloo([x, 16.0, wide, h - 96.0], text, 20.0, 24.0, var("--ink")).rows(3).middle());
    };
    if cheer {
        let text = if left > 0 { t!("Hay quá! Còn {left} việc nữa thôi.", left) } else { t!("Hay quá! Việc cuối của hôm nay đấy.").into() };
        speak(pen, &text);
        pen.button(button, Hue::Gray, "undo-2", t!("Hoàn tác"), Tap::Undo);
        return text;
    }
    let Some(task) = first else {
        let worked = look.data.completions.values().any(|c| c.day == look.today && c.what != Did::Habit);
        let text = if worked { t!("Hôm nay xong hết rồi. Nghỉ thôi!") } else { t!("Hôm nay chưa có việc nào.") };
        speak(pen, text);
        pen.button(button, Hue::Yellow, "plus", t!("Thêm việc"), open(Go::QuickAdd));
        return text.into();
    };
    let slot = fmt::slot(task, look.today);
    let when = if slot.is_empty() { t!("Hôm nay").to_owned() } else { slot };
    let ink = var("--ink-2");
    pen.text(nunito([x, 21.0, wide * 0.55, 20.0], when.as_str(), 14.0, 20.0, ink).shrink(11.0));
    pen.text(nunito([x + wide * 0.55, 21.0, wide * 0.45, 20.0], t!("còn {left} việc", left), 14.0, 20.0, ink).side(1.0).shrink(11.0));
    let rows = (((h - 88.0 - 38.0) / 24.0) as usize).max(2);
    pen.text(baloo([x, 41.0, wide, rows as f32 * 24.0], task.title.as_str(), 20.0, 24.0, var("--ink")).rows(rows));
    pen.tap(bubble, task.title.as_str(), open(Go::Task(task.id.clone())));
    pen.button(button, Hue::Mint, "check", t!("Xong"), Tap::Done(task.id.clone()));
    format!("{when}: {}", task.title)
}

/// W2. Bấm là mở app với ô thêm việc đã sẵn con trỏ, bấm nút micro thì app mở ra và nghe luôn.
fn add(_: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let y = (h - 54.0) / 2.0;
    pen.zet(12.0, y + 1.0, 52.0, false, false);
    pen.plate([74.0, y, w - 84.0, 54.0], 17.0, var("--page"), var("--line-2"), 2.0, 2.0);
    let text = nunito([90.0, y, w - 156.0, 54.0], t!("Thêm việc"), 17.0, 22.0, var("--ink-2"));
    pen.text(text.middle().icon("plus", 20.0, 10.0, 3.0));
    pen.icon("mic", w - 50.0, y + 16.0, 22.0, None, var("--ink-2"), 2.4);
    pen.tap([0.0, 0.0, w, h], t!("Thêm việc"), open(Go::QuickAdd));
    pen.tap([w - 66.0, y, 56.0, 54.0], t!("Nói để thêm task"), open(Go::Voice));
    t!("Thêm việc").into()
}

/// Việc có giờ sắp tới gần nhất, và lúc của nó. Qua giờ rồi thì còn đứng đó thêm một lúc.
fn upcoming<'a>(look: &'a Look) -> Option<(Millis, &'a Task)> {
    let data: &Data = &look.seen;
    let at = |t: &Task| {
        let (plan, minute) = (t.plan?, t.time?);
        let from = plan.start.max(look.today);
        (0..2).map(|n| add_days(from, n)).filter(|d| *d <= plan.end).map(|d| look.clock.at(d, minute)).find(|at| at + NEXT_STAYS > look.clock.now)
    };
    if let Some(task) = look.last.and_then(|l| data.tasks.get(&l.id)) {
        return Some((task.plan.zip(task.time).map(|(p, m)| look.clock.at(p.start.max(look.today).min(p.end), m))?, task));
    }
    let all = data.tasks.values().filter(|t| data.is_active(t)).filter_map(|t| Some((at(t)?, t)));
    all.min_by(|(a, x), (b, y)| a.cmp(b).then_with(|| by_priority(x, y)))
}

/// "còn 3 giờ 30 phút". Còn hơn hai tiếng thì chỉ nói "còn hơn", để không phải vẽ lại mỗi phút.
fn wait(look: &Look, at: Millis) -> String {
    let day = look.clock.day_of(at);
    if day != look.today {
        let far = days_between(look.today, day) > 1;
        return if far { format!("{}, {}", fmt::weekday_short(weekday(day)), fmt::date(day, look.today)) } else { fmt::day(day, look.today) };
    }
    let left = (at - look.clock.now + MINUTE_MS - 1).div_euclid(MINUTE_MS);
    if left <= 0 {
        look.until(at + NEXT_STAYS);
        return t!("đến giờ rồi").into();
    }
    let step = if left > 120 { 30 } else if left > 10 { 5 } else { 1 };
    let round = left / step * step;
    look.until(at - (round - 1) * MINUTE_MS);
    let over = left > 120 && left > round;
    match (round / 60, round % 60) {
        (0, m) => t!("còn {m} phút", m),
        (h, 0) if over => t!("còn hơn {h} giờ", h),
        (h, 0) => t!("còn {h} giờ", h),
        (h, m) if over => t!("còn hơn {h} giờ {m} phút", h, m),
        (h, m) => t!("còn {h} giờ {m} phút", h, m),
    }
}

/// W3. Mấy giờ phải làm gì, và còn bao lâu nữa.
fn next(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let Some((at, task)) = upcoming(look) else {
        return hollow(pen, w, h, t!("Không còn việc nào có giờ"));
    };
    let (top, go) = (h - 74.0, open(Go::Task(task.id.clone())));
    let ink = tone(Hue::Sky, "--hink");
    pen.block([0.0, 0.0, w, top], 0.0, tone(Hue::Sky, "--face"));
    let (clock, wait) = (task.time.map(fmt::time).unwrap_or_default(), wait(look, at));
    let y = (top - 78.0) / 2.0;
    pen.text(baloo([16.0, y, w - 28.0, 50.0], clock.as_str(), 46.0, 50.0, ink).shrink(30.0));
    pen.text(nunito([16.0, y + 54.0, w - 28.0, 20.0], wait.as_str(), 14.0, 20.0, ink).shrink(11.0));
    pen.tap([0.0, 0.0, w, top], format!("{clock}, {wait}"), go.clone());
    let done = tick(look, pen, 4.0, top + 17.0, 24.0, task);
    let title = nunito([46.0, top + 4.0, w - 58.0, 66.0], task.title.as_str(), 15.0, 19.0, title_ink(done));
    pen.text(title.rows(3).middle().strike(done));
    pen.tap([44.0, top, w - 44.0, 74.0], task.title.as_str(), go);
    format!("{clock}, {wait}: {}", task.title)
}

/// W4. Không biết làm gì thì bốc đại một việc nhỏ.
fn lot(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let all = small(look.data);
    let got = look.stay.item.as_ref().and_then(|id| look.data.tasks.get(id)).filter(|t| look.data.is_active(t));
    let others: Vec<&&Task> = all.iter().filter(|t| got.is_none_or(|g| g.id != t.id)).collect();
    let ink = tone(Hue::Yellow, "--hink");
    let (x, y) = ((w - 136.0) / 2.0, (h - 144.0) / 2.0);
    let (cx, cy, card) = (x + 68.0, y + 52.0, [x, y, 136.0, 104.0]);
    for (hue, turn) in [(Hue::Coral, -9.0), (Hue::Sky, 7.0)] {
        pen.push([turn, cx, cy], [0.0, 0.0, 1.0], None);
        pen.plate(card, 16.0, tone(hue, "--face"), tone(hue, "--edge"), 2.0, 2.0);
        pen.pop();
    }
    let label = [8.0, h - 46.0, w - 16.0, 44.0];
    let say = |pen: &mut Pen, text: &str| pen.text(baloo(label, text, 18.0, 21.0, ink).side(0.5).middle().shrink(13.0));
    pen.push([-2.0, cx, cy], [0.0, 0.0, 1.0], None);
    pen.plate(card, 16.0, var("--paper"), tone(Hue::Yellow, "--edge"), 2.0, 6.0);
    let inside = [x + 14.0, y + 12.0, 108.0, 46.0];
    if let Some(task) = got {
        pen.text(baloo(inside, task.title.as_str(), 18.0, 23.0, var("--ink")).rows(2));
        let long = nunito([x + 14.0, y + 70.0, 108.0, 18.0], task.effort.label(), 14.0, 18.0, var("--ink-2"));
        pen.text(long.middle().icon("clock", 16.0, 6.0, 2.6));
    } else if others.is_empty() {
        pen.text(baloo([x + 10.0, y + 10.0, 116.0, 80.0], t!("Hết việc nhỏ rồi"), 18.0, 23.0, var("--ink")).rows(3).side(0.5).middle());
    } else {
        pen.text(baloo([x, y, 136.0, 98.0], "?", 60.0, 69.0, tone(Hue::Yellow, "--tink")).side(0.5).middle());
    }
    pen.pop();

    if let Some(task) = got {
        pen.tap(card, task.title.as_str(), open(Go::Task(task.id.clone())));
    }
    // Lá kế tiếp được chọn sẵn từ lúc vẽ, nên bấm là hiện ngay.
    let dice = (look.clock.now as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 33;
    let draw = others.get(dice as usize % others.len().max(1)).map(|t| Tap::Show(t.id.clone()));
    match (got, draw) {
        (got, Some(draw)) => {
            let text = if got.is_some() { t!("Bốc lại") } else { t!("Bốc một việc") };
            say(pen, text);
            pen.tap(if got.is_some() { [0.0, h - 48.0, w, 48.0] } else { [0.0, 0.0, w, h] }, text, draw);
        }
        (Some(_), None) => say(pen, t!("Còn đúng việc này")),
        (None, None) => {
            say(pen, t!("Thêm việc"));
            pen.tap([0.0, 0.0, w, h], t!("Thêm việc"), open(Go::QuickAdd));
        }
    }
    got.map_or(t!("Bốc một việc").into(), |t| t.title.clone())
}

/// Việc của một ngày: định làm hôm đó, hoặc tới hạn hôm đó.
fn on_day(data: &Data, day: Day) -> Vec<&Task> {
    let here = |t: &&Task| t.plan.is_some_and(|p| p.covers(day)) || t.deadline == Some(day);
    let mut all: Vec<&Task> = data.tasks.values().filter(|t| data.is_active(t)).filter(here).collect();
    all.sort_by(|a, b| by_priority(a, b));
    all
}

/// W5. Bảy ngày của tuần này, bấm ngày nào thì xem việc ngày đó.
fn week(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let start = week_start(look.today, look.data.prefs().sunday_first);
    let days: Vec<Day> = (0..7).map(|n| add_days(start, n)).collect();
    let chosen = look.stay.day.filter(|(day, on)| *on == look.today && days.contains(day)).map_or(look.today, |(day, _)| day);
    let wide = (w - 28.0) / 7.0;
    for (i, day) in days.into_iter().enumerate() {
        let tasks = on_day(&look.seen, day);
        let (x, on) = (8.0 + i as f32 * (wide + 2.0), day == chosen);
        let ink = match (on, day == look.today) {
            (true, _) => tone(Hue::Sky, "--hink"),
            (_, true) => tone(Hue::Sky, "--tink"),
            _ => var("--ink-2"),
        };
        if on || day == look.today {
            pen.block([x, 8.0, wide, 78.0], 16.0, tone(Hue::Sky, if on { "--face" } else { "--halo" }));
        }
        pen.text(nunito([x, 14.0, wide, 17.0], fmt::weekday_short(weekday(day)), 13.0, 17.0, ink).side(0.5));
        pen.text(baloo([x, 31.0, wide, 28.0], day.day().to_string(), 23.0, 28.0, ink).side(0.5));
        let dots = tasks.len().min(3) as f32;
        let mut cx = x + (wide - dots * 11.0 + 3.0) / 2.0 + 4.0;
        for task in tasks.iter().take(3) {
            pen.path(oval(cx, 66.0, 4.0, 4.0), Some(var("--paper")), None, 0.0);
            pen.path(oval(cx, 66.0, 3.0, 3.0), Some(super::paint::priority(task.priority)), None, 0.0);
            cx += 11.0;
        }
        let (name, n) = (fmt::weekday_long(weekday(day)), tasks.len());
        let say = if n > 0 { t!("{name}, {n} việc", name, n) } else { t!("{name}, không có việc", name) };
        pen.tap([x, 0.0, wide, 88.0], say, Tap::Day(day));
    }

    let tasks = on_day(&look.seen, chosen);
    if tasks.is_empty() {
        let at = [14.0, 88.0, w - 28.0, h - 92.0];
        pen.text(nunito(at, t!("Ngày này còn trống"), 16.0, 21.0, var("--ink-2")).side(0.5).middle());
        return format!("{}: {}", fmt::day(chosen, look.today), t!("Ngày này còn trống"));
    }
    let rows = (((h - 89.0) / 41.0) as usize).max(2);
    let more = tasks.len().saturating_sub(rows);
    for (i, task) in tasks.iter().take(rows).enumerate() {
        let y = 89.0 + i as f32 * 41.0;
        let done = tick(look, pen, 8.0, y, 24.0, task);
        let tail = if more > 0 && i + 1 == rows { t!("+{more} việc", more) } else { task.time.map(fmt::time).unwrap_or_default() };
        // Chữ Nunito cỡ 14 rộng chừng 8 px mỗi chữ.
        let end = if tail.is_empty() { 0.0 } else { tail.chars().count() as f32 * 8.4 + 8.0 };
        pen.text(nunito([50.0, y, w - 64.0 - end, 41.0], task.title.as_str(), 16.0, 21.0, title_ink(done)).middle().strike(done));
        pen.text(nunito([w - 14.0 - end, y, end, 41.0], tail, 14.0, 18.0, var("--ink-2")).side(1.0).middle().shrink(10.0));
        pen.tap([50.0, y, w - 50.0, 41.0], task.title.as_str(), open(Go::Task(task.id.clone())));
    }
    format!("{}: {}", fmt::day(chosen, look.today), tasks[0].title)
}

/// Bốn ô của Priority Matrix, từ trái sang phải, trên xuống dưới: quan trọng ở trên, tốn sức ở bên phải.
const ZONES: [Hue; 4] = [Hue::Mint, Hue::Yellow, Hue::Sky, Hue::Grape];

fn zone_of(t: &Task) -> usize {
    let (low, big) = (t.priority < Priority::Medium, t.effort.is_big());
    low as usize * 2 + big as usize
}

fn zone_name(zone: usize) -> &'static str {
    match zone {
        0 => t!("Quan trọng, làm nhanh"),
        1 => t!("Quan trọng, tốn sức"),
        2 => t!("Rảnh thì làm"),
        _ => t!("Tốn sức, để sau"),
    }
}

/// W6. Priority Matrix thu nhỏ: mỗi ô bao nhiêu việc, và việc trong ô đang chọn.
fn matrix(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let at = look.stay.zone.min(3);
    let side = (h - 24.0).min(w * 0.45);
    let one = (side - 8.0) / 2.0;
    for (zone, hue) in ZONES.into_iter().enumerate() {
        let n = look.data.open_tasks().filter(|t| zone_of(t) == zone).count();
        let on = zone == at;
        let area = [12.0 + (zone % 2) as f32 * (one + 8.0), 12.0 + (zone / 2) as f32 * (one + 8.0), one, one];
        let (fill, rim, line, ink) = if on { ("--face", "--edge", 3.0, "--hink") } else { ("--halo", "--light", 2.0, "--tink") };
        pen.plate(area, 18.0, tone(hue, fill), tone(hue, rim), line, line);
        pen.text(baloo(area, n.to_string(), 30.0, 34.0, tone(hue, ink)).side(0.5).middle().shrink(18.0));
        let name = zone_name(zone);
        pen.tap(area, t!("{name}, {n} việc", name, n), Tap::Zone(zone));
    }

    let x = side + 20.0;
    pen.text(nunito([x + 8.0, 10.0, w - x - 20.0, 28.0], zone_name(at), 14.0, 28.0, var("--ink-2")).shrink(11.0));
    let mut tasks: Vec<&Task> = look.seen.open_tasks().filter(|t| zone_of(t) == at).collect();
    tasks.sort_by(|a, b| by_priority(a, b));
    let rows = (((h - 46.0) / 43.0) as usize).max(1);
    for (i, task) in tasks.iter().take(rows).enumerate() {
        let y = 38.0 + i as f32 * 43.0;
        let done = tick(look, pen, x, y + 1.5, 22.0, task);
        pen.text(nunito([x + 40.0, y, w - x - 52.0, 43.0], task.title.as_str(), 15.0, 18.0, title_ink(done)).rows(2).middle().strike(done));
        pen.tap([x + 40.0, y, w - x - 40.0, 43.0], task.title.as_str(), open(Go::Task(task.id.clone())));
    }
    if tasks.is_empty() {
        let area = [x + 8.0, 38.0, w - x - 20.0, h - 46.0];
        pen.text(nunito(area, t!("Ô này còn trống"), 15.0, 19.0, var("--ink-2")).rows(2).side(0.5).middle());
    }
    zone_name(at).into()
}

/// W7. Một habit, nước dâng lên theo số lần đã làm hôm nay. Habit nào thì chọn lúc đặt widget.
fn habit(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let all = look.data.live_habits();
    let picked = look.stay.item.as_ref().and_then(|id| all.iter().find(|h| h.id == *id));
    let Some(habit) = picked.or(all.first()) else {
        return hollow(pen, w, h, t!("Chưa có habit nào"));
    };
    let (n, goal) = (habits::times_on(look.data, &habit.id, look.today), habit.per_day());
    let (hue, id) = (habit.hue, habit.id.clone());
    let (water, ink) = (tone(hue, "--fill"), tone(hue, "--tink"));
    let level = 20.0 + (h - 34.0) * (n as f32 / goal.max(1) as f32).min(1.0);
    pen.block([0.0, h - level, w, level], 0.0, water);
    pen.push([0.0; 3], [0.0, h - level - 13.0, w / 180.0], None);
    pen.path("M0 7Q22 -4 45 6T90 7T135 6T180 7V16H0Z", Some(water), None, 0.0);
    pen.pop();

    let top = (h - 176.0) / 2.0 + 10.0;
    let times = if goal > 1 { format!("{n}/{goal}") } else { n.to_string() };
    pen.text(baloo([8.0, top, w - 16.0, 70.0], times, 66.0, 70.0, ink).side(0.5).shrink(40.0));
    pen.text(nunito([10.0, top + 72.0, w - 20.0, 20.0], habit.name.as_str(), 15.0, 20.0, ink).side(0.5).shrink(11.0));
    let name = &habit.name;
    let say = t!("{name}, hôm nay {n} trên {goal} lần", name, n, goal);
    pen.tap([0.0, 0.0, w, h - 62.0], say.as_str(), open(Go::Habit(id.clone())));

    let (y, line, edge) = (h - 60.0, tone(hue, "--hink"), tone(hue, "--edge"));
    // Hai nút giữ nền sáng ở cả hai bản, để icon đậm trên đó luôn rõ.
    pen.plate([12.0, y, 50.0, 50.0], 16.0, WHITE, edge, 2.0, 6.0);
    pen.icon("minus", 26.0, y + 12.0, 22.0, None, line, 3.4);
    if n > 0 {
        pen.tap([6.0, y - 2.0, 60.0, 60.0], t!("Bớt một lần: {name}", name), Tap::Unpress(id.clone()));
    }
    let wide = w - 82.0;
    pen.plate([70.0, y, wide, 50.0], 16.0, WHITE, edge, 2.0, 6.0);
    let x = 70.0 + (wide - 50.0) / 2.0;
    pen.icon("plus", x, y + 13.0, 20.0, None, line, 3.4);
    pen.icon(&habit.icon, x + 25.0, y + 10.0, 25.0, Some(WHITE), line, 2.2);
    pen.tap([66.0, y - 2.0, w - 66.0, 60.0], t!("Thêm một lần: {name}", name), Tap::Press(id));
    say
}

/// Chỗ của sáu bong bóng: tâm và bán kính, to trước.
const BUBBLES: [(f32, f32, f32); 6] =
    [(56.0, 60.0, 48.0), (150.0, 108.0, 46.0), (234.0, 58.0, 45.0), (304.0, 122.0, 37.0), (335.0, 46.0, 35.0), (62.0, 142.0, 24.0)];

/// W8. Bấm một cái là đã làm. Habit làm nhiều nhất trong 30 ngày qua đứng ở bong bóng to nhất, như màn Habit.
fn bubbles(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let often = habits::counts(look.data, habits::Span::Month, look.today, look.today);
    let mut all: Vec<&Habit> = look.data.live_habits();
    all.sort_by_key(|h| Reverse(often.get(&h.id).copied().unwrap_or(0)));
    if all.is_empty() {
        return hollow(pen, w, h, t!("Chưa có habit nào"));
    }
    let (kx, ky) = (w / 376.0, h / 176.0);
    let mut full = 0;
    let shown = all.len().min(BUBBLES.len());
    for (habit, (x, y, r0)) in all.into_iter().zip(BUBBLES) {
        let (n, goal, hue) = (habits::times_on(look.data, &habit.id, look.today), habit.per_day(), habit.hue);
        let done = n >= goal;
        full += done as usize;
        let (x, y, r) = (x * kx, y * ky, if done { r0 + 3.0 } else { r0 });
        let (fill, rim, ink) = if done { ("--tint", "--light", "--tink") } else { ("--face", "--edge", "--hink") };
        let ink = tone(hue, ink);
        pen.path(oval(x, y, r, r), Some(tone(hue, rim)), None, 0.0);
        pen.path(oval(x, y - 2.5, r - 2.0, r - 4.5), Some(tone(hue, fill)), None, 0.0);
        let (sx, sy) = (x - r * 0.42, y - r * 0.68);
        pen.push([-36.0, sx, sy], [0.0, 0.0, 1.0], None);
        pen.path(oval(sx, sy, r * 0.2, r * 0.1), Some(WHITE.fade(if done { 0.35 } else { 0.65 })), None, 0.0);
        pen.pop();

        let size = (r0 * 0.62).round();
        // Bong bóng nhỏ quá thì chỉ có icon.
        let named = r0 > 30.0;
        let line = if !named { 0.0 } else if r0 > 40.0 { 15.0 } else { 13.0 };
        let top = y - 2.5 - (size + line * 1.15) / 2.0;
        if done {
            pen.icon("check", x - size / 2.0, top, size, None, ink, 3.8);
        } else {
            pen.icon(&habit.icon, x - size / 2.0, top, size, Some(WHITE), ink, 2.0);
        }
        if named {
            // Cần nhiều lần mới đủ thì con số thay cho tên, để thấy lần bấm vừa rồi đã được ghi.
            let text = if goal > 1 && n > 0 && !done { format!("{n}/{goal}") } else { habit.name.clone() };
            pen.text(baloo([x - r + 9.0, top + size, 2.0 * r - 18.0, line * 1.15], text, line, line * 1.15, ink).side(0.5).shrink(9.0));
        }
        let name = &habit.name;
        let (say, tap) = if done {
            (t!("{name}, hôm nay đã làm. Bấm để bớt một lần", name), Tap::Unpress(habit.id.clone()))
        } else {
            (t!("{name}, bấm là đã làm một lần", name), Tap::Press(habit.id.clone()))
        };
        let reach = r0 * 1.7;
        pen.tap([x - reach / 2.0, y - reach / 2.0, reach, reach], say, tap);
    }
    t!("Hôm nay xong {full} trên {shown} habit", full, shown)
}

/// Việc lớn vừa xong mấy ngày nay mà chưa có Result nào. Việc vừa lưu ở widget này thì còn đứng đó.
fn fresh_work<'a>(look: &Look<'a>) -> Vec<&'a Completion> {
    let data = look.data;
    let least = data.prefs().ask_result.unwrap_or(Effort::HalfDay);
    let recent = |c: &&Completion| c.what == Did::Task && !c.sample && (0..7).contains(&days_between(c.day, look.today));
    let kept = |c: &Completion| data.outcomes.values().any(|o| o.trashed.is_none() && o.completion.as_ref() == Some(&c.id));
    let mut all: Vec<&Completion> =
        data.completions.values().filter(recent).filter(|c| c.effort >= least).filter(|c| look.is_last(&c.id) || !kept(c)).collect();
    all.sort_by_key(|c| Reverse(c.at));
    all
}

/// W9. Việc lớn vừa xong, bấm là thành một Result trong Profile.
fn profile(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let all = fresh_work(look);
    let ink = tone(Hue::Grape, "--tink");
    if all.is_empty() {
        return hollow(pen, w, h, t!("Xong việc lớn thì nó hiện ở đây để bạn lưu vào Profile"));
    }
    let head = t!("Vừa làm xong, lưu vào Profile?");
    pen.icon("user-round", 16.0, 11.0, 24.0, Some(tone(Hue::Grape, "--fill")), ink, 2.0);
    pen.text(baloo([49.0, 0.0, w - 63.0, 46.0], head, 18.0, 21.0, ink).middle().shrink(13.0));
    let rows = (((h - 46.0) / 62.0) as usize).max(2);
    for (i, c) in all.into_iter().take(rows).enumerate() {
        let y = 46.0 + i as f32 * 62.0;
        pen.block([10.0, y, w - 20.0, 56.0], 17.0, var("--paper"));
        let folder = c.folder.as_ref().map(|f| f.id.as_str());
        let (icon, hue) = look.data.folder_look(folder);
        pen.block([18.0, y + 8.0, 48.0, 40.0], 10.0, tone(hue, "--tint"));
        pen.icon(icon, 30.0, y + 16.0, 24.0, Some(tone(hue, "--fill")), tone(hue, "--tink"), 2.0);
        let title = nunito([76.0, y, w - 198.0, 56.0], c.title.as_str(), 15.0, 19.0, var("--ink"));
        pen.text(title.rows(2).middle());
        let kept = look.is_last(&c.id);
        let (hue, icon, label) = if kept { (Hue::Mint, "check", t!("Đã lưu")) } else { (Hue::Yellow, "plus", t!("Lưu")) };
        let button = [w - 110.0, y + 6.0, 94.0, 44.0];
        pen.plate(button, 14.0, tone(hue, "--face"), tone(hue, "--edge"), 2.0, 5.0);
        let text = nunito([w - 106.0, y + 8.0, 86.0, 37.0], label, 15.0, 19.0, tone(hue, "--hink"));
        pen.text(text.side(0.5).middle().shrink(11.0).icon(icon, 17.0, 5.0, 3.4));
        let title = &c.title;
        let (say, tap) = if kept {
            (t!("Bỏ khỏi Profile: {title}", title), Tap::Undo)
        } else {
            (t!("Lưu vào Profile: {title}", title), Tap::Keep(c.id.clone()))
        };
        pen.tap([w - 114.0, y, 104.0, 56.0], say, tap);
    }
    head.into()
}

/// W10. Board vừa mở gần đây nhất.
fn recent_board(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let folders: Vec<Id> = look.data.live_board_folders().into_iter().map(|f| f.id.clone()).collect();
    let live = look.data.boards.values().filter(|b| b.trashed.is_none() && folders.contains(&b.folder));
    let Some(b) = live.max_by_key(|b| b.touched_at.max(b.created)) else {
        return hollow(pen, w, h, t!("Chưa có board nào"));
    };
    let top = h - 64.0;
    board::draw(look, pen, &b.id, w, top);
    pen.block([0.0, top, w, 2.0], 0.0, var("--line-2"));
    pen.icon("presentation", 12.0, top + 21.0, 24.0, Some(tone(Hue::Mint, "--fill")), tone(Hue::Mint, "--tink"), 2.0);
    pen.text(baloo([45.0, top + 2.0, w - 57.0, 62.0], b.name.as_str(), 17.0, 21.0, var("--ink")).rows(2).middle());
    pen.tap([0.0, 0.0, w, h], b.name.as_str(), open(Go::Board { id: b.id.clone(), show: Id::new() }));
    b.name.clone()
}

/// Món đang xem trong một dãy, và món kế tiếp khi bấm.
fn turn<'a, T>(all: &'a [T], item: Option<&Id>, id: impl Fn(&T) -> &Id) -> Option<(&'a T, Tap)> {
    let at = item.and_then(|item| all.iter().position(|x| id(x) == item)).unwrap_or(0);
    let next = all.get((at + 1) % all.len().max(1))?;
    Some((all.get(at)?, Tap::Show(id(next).clone())))
}

/// Android đọc được loại ảnh này.
fn shows(mime: &str) -> bool {
    matches!(mime, "image/png" | "image/jpeg" | "image/webp" | "image/gif" | "image/bmp")
}

/// W11. Ảnh người dùng đã đưa vào app, mới trước. Ảnh máy này chưa có file thì bỏ qua.
fn photo(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let face = look.data.me().photo;
    let mut all: Vec<_> = look.data.media.values().filter(|m| shows(&m.mime) && face.as_ref() != Some(&m.id)).collect();
    all.sort_by_key(|m| Reverse(m.created));
    let all: Vec<(&Id, &str, String)> = all.into_iter().filter_map(|m| Some((&m.id, m.name.as_str(), look.file(&m.id)?))).collect();
    let Some(((_, name, file), tap)) = turn(&all, look.stay.item.as_ref(), |(id, ..)| id) else {
        return hollow(pen, w, h, t!("Chưa có ảnh nào"));
    };
    let name = name.rsplit_once('.').map_or(*name, |(name, _)| name);
    pen.block([10.0, 10.0, w - 20.0, h - 54.0], 14.0, var("--line"));
    pen.image([10.0, 10.0, w - 20.0, h - 54.0], 14.0, file.clone());
    pen.text(Text::new([14.0, h - 44.0, w - 28.0, 44.0], name, Font::Hand, 23.0, 26.0, var("--ink")).side(0.5).middle().shrink(17.0));
    pen.tap([0.0, 0.0, w, h], t!("{name}, bấm để xem ảnh khác", name), tap);
    name.into()
}

/// W12. Tờ lịch đếm ngày, bấm để sang ngày khác. Ngày sắp tới gần nhất đứng đầu, ngày đang đếm lên đứng sau.
fn count(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let today = look.clock.wall_day();
    let live = look.data.tasks.values().filter(|t| look.data.is_shown(t));
    let mut all: Vec<_> = live.filter_map(|t| Some((t, t.reading(today)?))).collect();
    all.sort_by_key(|(t, r)| (r.up && !r.today, r.days, t.id.clone()));
    let Some(((task, read), tap)) = turn(&all, look.stay.item.as_ref(), |(t, _)| &t.id) else {
        return hollow(pen, w, h, t!("Chưa có đếm ngày nào"));
    };
    let hue = task.paper();
    pen.block([0.0, 0.0, w, 48.0], 0.0, tone(hue, "--face"));
    pen.block([0.0, 45.0, w, 3.0], 0.0, tone(hue, "--edge"));
    pen.text(baloo([12.0, 0.0, w - 24.0, 45.0], task.title.as_str(), 18.0, 21.0, tone(hue, "--hink")).side(0.5).middle().shrink(13.0));
    for x in [34.0, w - 44.0] {
        pen.block([x, 39.0, 10.0, 18.0], 5.0, var("--ink-2"));
    }
    let y = 58.0 + (h - 176.0) / 2.0;
    let text = if read.today || read.days == 0 {
        pen.text(baloo([8.0, y, w - 16.0, 104.0], t!("Hôm nay"), 38.0, 44.0, var("--ink")).side(0.5).middle().shrink(24.0));
        t!("Hôm nay").to_owned()
    } else {
        let unit = if read.up { t!("ngày rồi") } else { t!("ngày nữa") };
        pen.text(baloo([8.0, y, w - 16.0, 84.0], read.days.to_string(), 80.0, 84.0, var("--ink")).side(0.5).shrink(40.0));
        pen.text(nunito([8.0, y + 84.0, w - 16.0, 20.0], unit, 15.0, 20.0, var("--ink-2")).side(0.5));
        format!("{} {unit}", read.days)
    };
    let say = format!("{}, {text}", task.title);
    pen.tap([0.0, 0.0, w, h], say.as_str(), if all.len() > 1 { tap } else { open(Go::Task(task.id.clone())) });
    say
}

/// Một mặt của thẻ trong khung `at`. Từ ngắn thì chữ to trên một dòng, câu dài thì chữ nhỏ và xuống dòng.
fn card_text(pen: &mut Pen, [x, y, w, h]: Area, text: &str) {
    if text.chars().count() <= 14 {
        pen.text(baloo([x, y, w, h], text, 30.0, 36.0, var("--ink")).side(0.5).middle().shrink(14.0));
    } else {
        let rows = (h / 21.0).max(1.0) as usize;
        pen.text(baloo([x, y, w, h], text, 17.0, 21.0, var("--ink")).rows(rows).side(0.5).middle());
    }
}

/// Flashcard của hôm nay. Bấm thẻ thì lật, lật rồi thì chọn nhớ hay chưa nhớ.
fn flash(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let round = deck::round(look.data, &look.clock);
    let card = match deck::face(look.data, &round) {
        Face::Card(card) => card,
        // Màn hình chính không có chỗ để chọn, nên mở thẳng bảng tùy chỉnh của Flashcard.
        Face::Ask => return hollow_to(pen, w, h, t!("Mỗi ngày vài từ mới. Bấm để chọn ngôn ngữ"), open(Go::Settings("flash".into()))),
        Face::Empty => return hollow(pen, w, h, t!("Chưa có thẻ nào. Viết thẻ trên máy tính nhé")),
        Face::Waiting => return hollow(pen, w, h, t!("Đang lấy từ mới. Mở app khi có mạng nhé")),
        Face::Over if round.spare == 0 => return hollow(pen, w, h, t!("Hôm nay học xong rồi")),
        Face::Over => {
            let text = t!("Hôm nay học xong rồi");
            let size = (h * 0.4).min(76.0);
            pen.zet((w - size) / 2.0, 8.0, size, true, true);
            pen.text(nunito([10.0, size + 8.0, w - 20.0, h - size - 66.0], text, 15.0, 19.0, var("--ink-2")).rows(2).side(0.5).middle());
            pen.tap([0.0, 0.0, w, h - 58.0], text, Tap::Open(None));
            pen.button([10.0, h - 56.0, w - 20.0, 48.0], Hue::Mint, "plus", t!("Học thêm"), Tap::Deck(Dealing::More));
            return text.into();
        }
    };
    let turned = look.stay.item.as_ref() == Some(&card.id);
    let paper = [10.0, 10.0, w - 20.0, h - 74.0];
    pen.plate(paper, 16.0, var("--paper"), tone(Hue::Mint, "--light"), 2.0, 6.0);
    let inside = [paper[0] + 10.0, paper[1] + 6.0, paper[2] - 20.0, paper[3] - 18.0];
    let foot = [10.0, h - 56.0, w - 20.0, 48.0];
    if turned {
        card_text(pen, inside, &card.back);
        let say = format!("{}: {}", card.front, card.back);
        pen.tap(paper, say.as_str(), Tap::Show(Id::new()));
        let half = (foot[2] - 8.0) / 2.0;
        for (x, hue, label, knew) in [(foot[0], Hue::Gray, t!("Chưa nhớ"), false), (foot[0] + half + 8.0, Hue::Mint, t!("Nhớ"), true)] {
            let at = [x, foot[1], half, foot[3]];
            pen.plate(at, 16.0, tone(hue, "--face"), tone(hue, "--edge"), 2.0, 6.0);
            // Hai nút nằm cạnh nhau nên không còn chỗ cho icon.
            let text = baloo([x + 6.0, foot[1] + 2.0, half - 12.0, foot[3] - 8.0], label, 17.0, 21.0, tone(hue, "--hink"));
            pen.text(text.side(0.5).middle().shrink(12.0));
            pen.tap(at, label, Tap::Deck(Dealing::Answer { card: card.id.clone(), knew }));
        }
        return say;
    }
    let flip = Tap::Show(card.id.clone());
    if card.read.is_empty() {
        card_text(pen, inside, &card.front);
    } else {
        let [x, y, wide, tall] = inside;
        card_text(pen, [x, y, wide, tall - 22.0], &card.front);
        pen.text(nunito([x, y + tall - 24.0, wide, 20.0], card.read.as_str(), 15.0, 20.0, var("--ink-2")).side(0.5).shrink(11.0));
    }
    let say = t!("{}. Bấm để lật", card.front);
    pen.tap(paper, say.as_str(), flip.clone());
    pen.button(foot, Hue::Mint, "rotate-ccw", t!("Lật thẻ"), flip);
    say
}
