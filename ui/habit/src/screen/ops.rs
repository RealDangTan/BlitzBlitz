//! Những việc màn Habit làm được. Mỗi hàm là một lần gửi sang phần nền, kèm câu báo và nút Hoàn tác khi cần.

use super::scene::{Bubble, FIRST_GROUP, GroupRow, Scene, Thing, photo_tall, pill_wide};
use crate::plan::{GHOST, Plan, Xy};
use crate::prelude::*;
use blitz_core::habits::{self, Tally};
use blitz_core::{Amount, Habit, Spot};
use kit::geo::Rect;
use std::cell::RefCell;
use std::rc::Rc;

const TYPING_MS: u64 = 400;

/// ". Chuỗi 5 ngày" hoặc ". Tuần này 2 trên 4 ngày", nói khi hôm nay vừa đủ. Chuỗi mới có một ngày thì chưa nói.
fn so_far(d: &Data, h: &Habit, today: Day) -> String {
    match (habits::week(d, h, today), habits::streak(d, h, today)) {
        (Some(week), _) => format!(". {}", week.text()),
        (None, streak) if streak.long > 1 => format!(". {}", streak.text()),
        _ => String::new(),
    }
}

/// Habit đó, và ngày đó của nó. Ngày chưa ghi gì thì theo Daily goal đang đặt.
pub(super) fn day_of<'a>(d: &'a Data, id: &str, day: Day, today: Day) -> Option<(&'a Habit, Tally)> {
    let h = d.habits.get(id)?;
    let empty = Tally { times: 0, goal: h.per_day() };
    Some((h, habits::by_day(d, h, today).get(&day).copied().unwrap_or(empty)))
}

/// Câu báo của lần đầu người dùng tự đặt chỗ.
const FIRST_PLACED: &str = vi!("Từ giờ mọi thứ đứng yên ở chỗ bạn đặt");
/// Bề cao chia bề ngang của ảnh vẽ sẵn, và của ảnh mà app chưa đo được.
const DRAWN: f64 = 109.0 / 146.0;

fn spot((x, y): Xy) -> Option<Spot> {
    Some(Spot { x, y })
}

fn center(r: &Rect) -> Xy {
    (r.cx(), r.cy())
}

fn around((x, y): Xy, w: f64, h: f64) -> Rect {
    Rect { x: (x - w / 2.0).round(), y: (y - h / 2.0).round(), w, h }
}

/// Mọi thứ đang có trên canvas, và chỗ của từng thứ. Thứ chưa có chỗ thì lấy đúng chỗ đang thấy, nên lần đầu người dùng
/// kéo một thứ thì những thứ khác không nhúc nhích.
struct Seats {
    groups: Vec<HabitGroup>,
    habits: Vec<Habit>,
    pins: Vec<HabitPin>,
}

impl Seats {
    fn new(d: &Data, scene: &Scene, plan: &Plan) -> Seats {
        let mut groups: Vec<HabitGroup> = d.live_habit_groups().into_iter().cloned().collect();
        if groups.is_empty() {
            groups.push(first_section());
        }
        for g in &mut groups {
            g.at = g.at.or_else(|| spot(center(plan.pills.get(&g.id)?)));
        }
        let habits = scene.bubbles.iter().filter_map(|b| {
            let mut h = d.habits.get(&b.id)?.clone();
            if b.at.is_none() {
                h.at = beside_name(plan, &b.group, (plan.at.get(&b.id)?.x, plan.at.get(&b.id)?.y));
            }
            Some(h)
        });
        let pins = scene.things.iter().filter_map(|t| {
            let p = d.habit_pins.get(&t.id)?.clone();
            let r = plan.items.get(&t.id)?;
            Some(HabitPin { at: p.at.or(spot((r.x, r.y))), ..p })
        });
        Seats { habits: habits.collect(), pins: pins.collect(), groups }
    }

    /// Một lần ghi, chỉ gồm những thứ thật sự đổi. Section đứng trước, vì thứ tạo mới phải nằm cuối.
    fn save(self, d: &Data) -> Option<Action> {
        let groups = self.groups.into_iter().filter(|g| d.habit_groups.get(&g.id) != Some(g)).map(Record::from);
        let habits = self.habits.into_iter().filter(|h| d.habits.get(&h.id) != Some(h)).map(Record::from);
        let pins = self.pins.into_iter().filter(|p| d.habit_pins.get(&p.id) != Some(p)).map(Record::from);
        let all: Vec<Record> = groups.chain(habits).chain(pins).collect();
        (!all.is_empty()).then_some(Action::Save(all))
    }
}

/// Lệch bao xa so với tên của section.
fn beside_name(plan: &Plan, group: &str, (x, y): Xy) -> Option<Spot> {
    let (gx, gy) = center(plan.pills.get(group)?);
    spot((x - gx, y - gy))
}

fn first_section() -> HabitGroup {
    HabitGroup { name: t!(FIRST_GROUP).into(), hue: Hue::Coral, order: 1.0, ..HabitGroup::default() }
}

impl State {
    // ---- Đọc

    pub(crate) fn bubble(self, id: &str) -> Option<Bubble> {
        self.scene.with_untracked(|s| s.bubble(id).cloned())
    }

    pub(crate) fn group(self, id: &str) -> Option<GroupRow> {
        self.scene.with_untracked(|s| s.group(id).cloned())
    }

    pub(crate) fn name(self, id: &str) -> String {
        self.app.peek(|d| d.habits.get(id).map(|h| h.name.clone())).unwrap_or_default()
    }

    // ---- Ghi

    /// Đổi lần lượt: lần sau đọc dữ liệu sau khi lần trước đã ghi xong, nên hai lần bấm nhanh không đè nhau.
    /// `then` trả về câu báo; trống thì không báo.
    pub(crate) fn change(self, make: impl FnOnce(&Data) -> Option<Action> + 'static, then: impl FnOnce(&Reply) -> String + 'static) {
        let line = self.line.get_value();
        spawn_local(async move {
            let _turn = line.lock().await;
            if let Some(action) = self.app.peek(make) {
                match self.app.act(action).await {
                    Ok(reply) => {
                        let text = then(&reply);
                        if !text.is_empty() {
                            self.app.say_undo(text, reply.batch);
                        }
                    }
                    Err(e) => self.app.say(e.0),
                }
            }
            self.landed();
        });
    }

    /// Như [`State::change`], cho việc đặt chỗ: lần đầu thì chỗ của mọi thứ khác được ghi cùng, trong một lần Hoàn tác.
    fn place(self, f: impl FnOnce(&mut Seats, &Scene, &Plan) -> Option<String> + 'static, then: impl FnOnce(&Reply) + 'static) {
        let first = !self.plan.with_untracked(|p| p.placed);
        let said = Rc::new(RefCell::new(String::new()));
        let tell = said.clone();
        let make = move |d: &Data| {
            self.scene.with_untracked(|scene| {
                self.plan.with_untracked(|plan| {
                    let mut all = Seats::new(d, scene, plan);
                    *tell.borrow_mut() = f(&mut all, scene, plan)?;
                    all.save(d)
                })
            })
        };
        self.change(make, move |reply| {
            then(reply);
            let said = said.take();
            if said.is_empty() && first { t!(FIRST_PLACED).into() } else { said }
        });
    }

    /// Sửa vài ô của một habit.
    pub(crate) fn edit(self, id: &str, f: impl FnOnce(&mut Habit) + 'static) {
        self.edit_said(id, f, "");
    }

    fn edit_said(self, id: &str, f: impl FnOnce(&mut Habit) + 'static, said: impl Into<String>) {
        let (id, said) = (id.to_owned(), said.into());
        let make = move |d: &Data| {
            let old = d.habits.get(&id)?;
            let mut new = old.clone();
            f(&mut new);
            (new != *old).then(|| Action::Save(vec![new.into()]))
        };
        self.change(make, move |_| said);
    }

    // ---- Chữ đang gõ

    /// Giữ chữ đang gõ trên màn ngay, lưu sau khi ngừng gõ một nhịp.
    pub(crate) fn type_in(self, field: Field, text: String) {
        self.typed.update(|t| {
            t.insert(field.clone(), text);
        });
        self.later(format!("{field:?}"), TYPING_MS, move || self.keep_text(field, false));
    }

    /// `done`: người dùng đã gõ xong. Chưa xong thì dấu cách ở cuối tên vẫn phải còn trên ô nhập.
    fn keep_text(self, field: Field, done: bool) {
        let Some(text) = self.typed.with_untracked(|t| t.get(&field).cloned()) else { return };
        // Tên trống thì chưa lưu: người dùng đang xóa để gõ lại.
        let name = matches!(field, Field::Name(_) | Field::Group(_));
        if name && text.trim().is_empty() {
            return;
        }
        let (same, saved) = (field.clone(), text.clone());
        let done = done || !name || text.trim() == text;
        let make = move |d: &Data| record_with(d, &field, text).map(|r| Action::Save(vec![r]));
        self.change(make, move |_| {
            self.typed.update(|t| {
                if done && t.get(&same) == Some(&saved) {
                    t.remove(&same);
                }
            });
            String::new()
        });
    }

    /// Lưu ngay mọi chữ còn đang chờ. Tên bị xóa trống thì trở lại tên cũ.
    pub(crate) fn keep_all_text(self) {
        self.never("cue");
        self.keep_cue();
        for field in self.typed.with_untracked(|t| t.keys().cloned().collect::<Vec<_>>()) {
            self.never(&format!("{field:?}"));
            self.keep_text(field, true);
        }
        let blank = |f: &Field, t: &String| t.trim().is_empty() && matches!(f, Field::Name(_) | Field::Group(_));
        if self.typed.with_untracked(|t| t.iter().any(|(f, t)| blank(f, t))) {
            self.typed.update(|t| t.retain(|f, text| !blank(f, text)));
        }
    }

    // ---- Một lần làm

    /// Cho bong bóng nảy lên và bắn giấy.
    pub(crate) fn cheer(self, id: &str) {
        self.burst.update(|b| *b.entry(id.to_owned()).or_default() += 1);
    }

    /// Nhấn giữ xong: ghi ngay một lần, tính là việc của ngày thường.
    pub(crate) fn press(self, id: Id) {
        self.last.set(Some(id.clone()));
        self.cheer(&id);
        let today = self.app.now().today();
        let act = Action::Press { habit: id.clone(), amount: Amount::Full, on: None };
        self.change(
            move |_| Some(act),
            move |reply| {
                self.invite_log(&id, today);
                let Some((name, times, goal, two, so_far)) = self.app.peek(|d| {
                    let h = d.habits.get(&id)?;
                    let two = !h.least.trim().is_empty();
                    Some((h.name.clone(), habits::times_on(d, &id, today), h.per_day(), two, so_far(d, h, today)))
                }) else {
                    return String::new();
                };
                self.just.set(two.then(|| (id, self.next_said())));
                let said = match times {
                    _ if times < goal => t!("{name}, {times}/{goal} hôm nay", name, times, goal),
                    _ if times == goal && goal > 1 => t!("{name} đủ {goal} lần hôm nay{so_far}", name, goal, so_far),
                    0 | 1 => t!("Đã ghi {name}{so_far}", name, so_far),
                    _ => t!("{name}, lần {times} hôm nay", name, times),
                };
                said + &reply.reward()
            },
        );
    }

    /// Số của câu báo sắp hiện, để biết chip "Bản nhẹ" còn thuộc về câu đang hiện không.
    fn next_said(self) -> u32 {
        self.app.said.with_untracked(|s| s.as_ref().map_or(0, |s| s.no)) + 1
    }

    /// Đổi mức của lần ghi gần nhất hôm nay.
    pub(crate) fn set_amount(self, id: Id, amount: Amount, said: bool) {
        let today = self.app.now().today();
        let (who, name) = (id.clone(), self.name(&id));
        let make = move |d: &Data| last_today(d, &who, today).map(|c| Action::Amount { completion: c.id.clone(), amount });
        self.change(make, move |_| if said { t!("{name}, ghi là bản nhẹ", name) } else { String::new() });
    }

    pub(crate) fn undo_one(self, id: Id) {
        let (day, name) = (self.app.now().today(), self.name(&id));
        self.change(move |_| Some(Action::Unpress { habit: id, day }), move |_| t!("Đã bớt một lần {name}", name));
    }

    pub(crate) fn rest(self, id: Id, on: bool) {
        let (day, name) = (self.app.now().today(), self.name(&id));
        let said = if on { t!("{name} nghỉ hôm nay", name) } else { t!("{name} hết nghỉ hôm nay", name) };
        self.change(move |_| Some(Action::Rest { habit: id, day, on }), move |_| said);
    }

    /// Bấm một ngày trên lịch là ghi một lần cho ngày đó. Ngày đã đủ: habit một lần một ngày thì bỏ ngày đó, còn habit
    /// nhiều lần thì giữ nguyên, để bấm nhanh quá tay không mất gì.
    pub(crate) fn turn_day(self, id: Id, day: Day) {
        let today = self.app.now().today();
        if day > today {
            return;
        }
        self.day.set(Some(day));
        let date = blitz_core::fmt::date(day, today);
        // Bấm nhanh nhiều lần thì các lượt xếp hàng, nên đếm lúc tới lượt chứ không đếm lúc bấm.
        let (who, what) = (id.clone(), id);
        let make = move |d: &Data| {
            let (h, now) = day_of(d, &who, day, today)?;
            Some(match (now.is_full(), now.goal.max(h.per_day())) {
                (true, 1) => Action::Many(vec![Action::Unpress { habit: who, day }; now.times as usize]),
                (true, _) => return None,
                _ => Action::Press { habit: who, amount: Amount::Full, on: Some(day) },
            })
        };
        self.change(make, move |reply| {
            self.invite_log(&what, day);
            let now = self.app.peek(|d| day_of(d, &what, day, today).map(|x| x.1)).unwrap_or_default();
            let said = match (now.times, now.goal) {
                (0, _) => t!("Đã bỏ ngày {date}", date),
                (n, goal) if n < goal => t!("{date}: {n}/{goal} lần", date, n, goal),
                (_, 1) => t!("Đã ghi ngày {date}", date),
                (_, goal) => t!("{date}: đủ {goal} lần", date, goal),
            };
            said + &reply.reward()
        });
    }

    pub(crate) fn less_day(self, id: Id, day: Day) {
        let date = blitz_core::fmt::date(day, self.app.now().today());
        self.change(move |_| Some(Action::Unpress { habit: id, day }), move |_| t!("Đã bớt một lần ngày {date}", date));
    }

    // ---- Chi tiết

    pub(crate) fn open(self, id: Id) {
        self.keep_all_text();
        self.menu.set(None);
        self.form.set(None);
        self.edit_sec.set(None);
        self.edit_item.set(None);
        self.last.set(Some(id.clone()));
        if self.sel.with_untracked(|s| s.as_ref() == Some(&id)) {
            return;
        }
        self.month.set(self.app.now().today());
        self.editing.set(false);
        self.day.set(None);
        self.cue.set(None);
        self.amounts.set(false);
        self.sel.set(Some(id));
    }

    pub(crate) fn close(self) {
        self.keep_all_text();
        self.sel.set(None);
        self.editing.set(false);
        self.cue.set(None);
    }

    pub(crate) fn stow(self, id: Id) {
        self.close();
        let name = self.name(&id);
        self.edit_said(&id, |h| h.stowed = true, t!("Đã cất {name}", name));
    }

    pub(crate) fn bring(self, id: Id) {
        self.last.set(Some(id.clone()));
        let name = self.name(&id);
        self.edit_said(&id, |h| h.stowed = false, t!("{name} đã trở lại", name));
        self.later("born", 160, move || {
            self.cheer(&id);
            self.show_habit(id);
        });
    }

    pub(crate) fn trash(self, id: Id) {
        self.close();
        let name = self.name(&id);
        self.change(move |_| Some(Action::Trash { kind: Kind::Habit, id }), move |_| t!("Đã đưa {name} vào Thùng rác", name));
    }

    /// Kéo xong một bong bóng. `to` là section nó được thả vào, khi đó màu đi theo section, trừ khi habit có màu riêng.
    pub(crate) fn place_habit(self, id: Id, to: Option<Id>, by: Xy) {
        self.last.set(Some(id.clone()));
        if let Some(to) = &to {
            self.last_sec.set(to.clone());
        }
        let put = move |all: &mut Seats, scene: &Scene, plan: &Plan| {
            let b = scene.bubbles.iter().find(|b| b.id == id)?;
            let (old, new) = (scene.group(&b.group)?, scene.group(to.as_ref().unwrap_or(&b.group))?);
            let r = plan.at.get(&id)?;
            let h = all.habits.iter_mut().find(|h| h.id == id)?;
            h.at = beside_name(plan, &new.id, (r.x + by.0, r.y + by.1));
            if to.is_none() {
                return Some(String::new());
            }
            if h.hue == old.hue {
                h.hue = new.hue;
            }
            h.group = Some(new.id.clone());
            Some(t!("{} sang {}", b.name, new.name))
        };
        self.place(put, |_| {});
    }

    /// Đổi section trong bảng chi tiết hay menu: app tìm chỗ cho nó cạnh section mới.
    pub(crate) fn move_to(self, id: &str, to: &str, said: bool) {
        let (Some(b), Some(new)) = (self.bubble(id), self.group(to)) else { return };
        if b.group == new.id {
            return;
        }
        let old = self.group(&b.group).map(|g| g.hue);
        let text = if said { t!("{} sang {}", b.name, new.name) } else { String::new() };
        self.last_sec.set(new.id.clone());
        self.edit_said(
            id,
            move |h| {
                if Some(h.hue) == old {
                    h.hue = new.hue;
                }
                h.group = Some(new.id);
                h.at = None;
            },
            text,
        );
    }

    // ---- Tạo habit

    /// `at` là chỗ vừa thả trên canvas. Bấm thay vì kéo, trên canvas đã có chỗ, thì đứng ở chỗ trống gần giữa phần đang thấy.
    pub(crate) fn new_habit(self, group: Option<Id>, at: Option<Xy>) {
        self.keep_all_text();
        let (group, at) = match (group, at) {
            (None, None) => {
                let at = self.vacant(120.0, 120.0).map(|r| center(&r));
                (at.and_then(|at| self.plan.with_untracked(|p| p.nearest(at, "").map(|(id, _)| id.to_owned()))), at)
            }
            given => given,
        };
        let last = self.last_sec.get_untracked();
        let Some(g) = group.and_then(|id| self.group(&id)).or_else(|| self.group(&last)).or_else(|| self.scene.with_untracked(|s| s.groups.first().cloned())) else { return };
        self.sel.set(None);
        self.menu.set(None);
        self.edit_sec.set(None);
        self.edit_item.set(None);
        self.last_sec.set(g.id.clone());
        self.form.set(Some(Form { at, ..Form::blank(&g) }));
        self.focus_name();
    }

    /// Đưa con trỏ vào ô tên của form.
    pub(crate) fn focus_name(self) {
        self.later("name", 30, move || {
            if let Some(el) = self.name_in.get_untracked() {
                focus_end(&el);
            }
        });
    }

    /// Mở form cho một habit làm ngay sau habit này.
    pub(crate) fn new_after(self, first: Id) {
        let group = self.bubble(&first).map(|b| b.group);
        self.new_habit(group, None);
        self.form.update(|f| {
            if let Some(f) = f {
                f.cue = CueDraft::After(Some(first));
            }
        });
    }

    /// Tách một habit khỏi habit đứng trước nó. Habit khác đang nối sau nó thì vẫn nối.
    pub(crate) fn unlink(self, id: Id) {
        let said = t!("Đã tách {}", self.name(&id));
        // Bảng chi tiết đang mở thì bỏ Cue chọn dở của nó, để hiện đúng Cue vừa lưu.
        self.cue.set(None);
        self.edit_said(&id, |h| h.cue = None, said);
    }

    pub(crate) fn to_step(self, step: FormStep) {
        self.form.update(|f| {
            if let Some(f) = f {
                f.step = step;
            }
        });
    }

    /// Xong một bước của form: sang bước kế, hoặc thêm habit khi đã hết bước. Chưa có tên thì về lại ô tên.
    pub(crate) fn next_step(self) {
        let Some((step, bare)) = self.form.with_untracked(|f| f.as_ref().map(|f| (f.step, f.title.trim().is_empty()))) else { return };
        match step.next() {
            _ if bare => {
                self.to_step(FormStep::What);
                self.focus_name();
            }
            Some(next) => self.to_step(next),
            None => self.save_form(),
        }
    }

    fn save_form(self) {
        let Some(f) = self.form.get_untracked() else { return };
        let name = f.title.trim().to_owned();
        let said = t!("Đã thêm {name}. Giữ bong bóng để ghi", name);
        let ghost = self.plan.with_untracked(|p| p.at.get(GHOST).filter(|_| p.placed || f.at.is_some()).map(|r| (r.x, r.y)));
        self.form.set(None);
        let make = move |d: &Data| {
            Habit {
                name,
                icon: f.icon,
                hue: f.hue,
                group: Some(f.group).filter(|g| !g.is_empty()),
                order: d.habits.values().map(|h| h.order).fold(0.0, f64::max) + 1.0,
                cue: f.cue.cue(),
                least: f.least.trim().into(),
                full: f.full.trim().into(),
                identity: f.who.trim().into(),
                weekly_goal: f.goal,
                weekdays: f.weekdays,
                daily_goal: f.daily,
                journal: f.journal,
                ..Habit::default()
            }
        };
        let born = move |reply: &Reply| {
            let Some(id) = reply.made.last().cloned() else { return };
            self.last.set(Some(id.clone()));
            self.later("born", 60, move || {
                self.cheer(&id);
                self.show_habit(id);
            });
        };
        let Some(at) = ghost else {
            return self.change(move |d| Some(Action::Save(vec![make(d).into()])), move |reply| {
                born(reply);
                said
            });
        };
        let put = move |all: &mut Seats, _: &Scene, plan: &Plan| {
            let h = self.app.peek(make);
            let at = beside_name(plan, h.group.as_deref().unwrap_or_default(), at);
            all.habits.push(Habit { at, ..h });
            Some(said)
        };
        self.place(put, born);
    }

    // ---- Section

    /// Chỗ trống gần giữa phần đang thấy, cho món mới khi người dùng bấm vào khay thay vì kéo. `None` khi canvas còn do
    /// app tự xếp: món mới cũng để app xếp.
    fn vacant(self, w: f64, h: f64) -> Option<Rect> {
        let (m, c) = (untrack(|| self.window()).middle(), self.camera.get_untracked());
        self.plan.with_untracked(|p| p.placed.then(|| p.free(around((c.at(m).x, c.at(m).y), w, h))))
    }

    /// Thôi mọi việc đang dở trước khi đặt một món mới lên canvas.
    fn clear_hands(self) {
        self.keep_all_text();
        self.form.set(None);
        self.menu.set(None);
        self.edit_sec.set(None);
        self.edit_item.set(None);
    }

    pub(crate) fn new_section(self, at: Option<Xy>) {
        self.clear_hands();
        self.sel.set(None);
        let used: Vec<Hue> = self.scene.with_untracked(|s| s.groups.iter().map(|g| g.hue).collect());
        let hue = [Hue::Mint, Hue::Yellow, Hue::Pink, Hue::Coral, Hue::Sky, Hue::Grape].into_iter().find(|h| !used.contains(h)).unwrap_or(Hue::Mint);
        // Dưới tên còn chỗ trống "Thêm habit vào đây".
        const UNDER: f64 = 170.0;
        let at = at.or_else(|| self.vacant(pill_wide(t!(NEW_SECTION)).max(180.0), 40.0 + UNDER).map(|r| (r.cx(), r.y + 20.0)));
        let new = move |d: &Data| {
            let last = d.live_habit_groups().iter().map(|g| g.order).fold(1.0, f64::max);
            HabitGroup { name: t!(NEW_SECTION).into(), hue, order: last + 1.0, ..HabitGroup::default() }
        };
        let named = move |reply: &Reply| {
            if let Some(id) = reply.made.last().cloned() {
                // Ô tên để trống sẵn; không gõ gì thì vẫn có tên "Section mới".
                self.typed.update(|t| {
                    t.insert(Field::Group(id.clone()), String::new());
                });
                self.last_sec.set(id.clone());
                self.edit_sec.set(Some(id));
            }
        };
        if let Some(at) = at {
            let put = move |all: &mut Seats, _: &Scene, _: &Plan| {
                all.groups.push(HabitGroup { at: spot(at), ..self.app.peek(new) });
                Some(String::new())
            };
            return self.place(put, named);
        }
        let make = move |d: &Data| {
            // Section đứng tạm phải thành thật trước, không thì habit cũ dồn hết sang section mới.
            let first = d.live_habit_groups().is_empty().then(first_section);
            Some(Action::Save(first.into_iter().chain([new(d)]).map(Record::from).collect()))
        };
        self.change(make, move |reply| {
            named(reply);
            String::new()
        });
    }

    /// Kéo xong một section: habit tính chỗ theo tên section nên tự đi theo, ghi chú và ảnh gắn với nó thì dời cùng.
    pub(crate) fn place_section(self, id: Id, by: Xy) {
        let put = move |all: &mut Seats, scene: &Scene, plan: &Plan| {
            let (x, y) = center(plan.pills.get(&id)?);
            all.groups.iter_mut().find(|g| g.id == id)?.at = spot((x + by.0, y + by.1));
            for t in scene.things.iter().filter(|t| t.near.as_ref() == Some(&id)) {
                let r = plan.items.get(&t.id)?;
                let by = plan.stay(r, by);
                if let Some(p) = all.pins.iter_mut().find(|p| p.id == t.id) {
                    p.at = spot((r.x + by.0, r.y + by.1));
                }
            }
            Some(String::new())
        };
        self.place(put, |_| {});
    }

    pub(crate) fn edit_section(self, id: Id) {
        self.keep_all_text();
        self.edit_item.set(None);
        if !id.is_empty() {
            self.edit_sec.set(Some(id));
            return;
        }
        // Bấm vào section đứng tạm: giờ mới tạo nó.
        let make = |_: &Data| Some(Action::Save(vec![first_section().into()]));
        self.change(make, move |reply| {
            self.edit_sec.set(reply.made.first().cloned());
            String::new()
        });
    }

    pub(crate) fn end_section(self) {
        self.edit_sec.set(None);
        self.keep_all_text();
    }

    /// Đổi màu section. Habit đang cùng màu với section thì đổi theo.
    pub(crate) fn paint_section(self, id: Id, hue: Hue) {
        let mine: Vec<Id> = self.scene.with_untracked(|s| s.bubbles.iter().filter(|b| b.group == id).map(|b| b.id.clone()).collect());
        let make = move |d: &Data| {
            let g = d.habit_groups.get(&id)?;
            let same = d.habits.values().filter(|h| (mine.contains(&h.id) || h.group.as_ref() == Some(&id)) && h.hue == g.hue);
            let mut save: Vec<Record> = same.map(|h| Habit { hue, ..h.clone() }.into()).collect();
            save.push(HabitGroup { hue, ..g.clone() }.into());
            Some(Action::Save(save))
        };
        self.change(make, |_| String::new());
    }

    pub(crate) fn drop_section(self, id: Id) {
        self.edit_sec.set(None);
        self.keep_all_text();
        let name = self.group(&id).map(|g| g.name).unwrap_or_default();
        self.change(move |_| Some(Action::Trash { kind: Kind::HabitGroup, id }), move |_| t!("Đã bỏ section {name}", name));
    }

    // ---- Ghi chú và ảnh

    /// Bề cao chia bề ngang của ảnh trong khung này.
    pub(crate) fn ratio(self, t: &Thing) -> f64 {
        let seen = self.ratios.with_untracked(|r| r.get(&t.art).copied());
        // Ảnh của người dùng chưa tải xong thì tin cỡ đã lưu.
        seen.unwrap_or(if t.art.starts_with("media:") { (t.h - 53.0) / (t.w - 22.0) } else { DRAWN })
    }

    /// Thêm ghi chú hoặc ảnh. `typing` là mở ra gõ được ngay món đầu tiên. `at` là tâm chỗ vừa thả.
    fn new_pins(self, pins: Vec<HabitPin>, at: Option<Xy>, typing: bool) {
        let count = pins.len();
        let open = move |reply: &Reply| {
            if typing {
                self.edit_item.set(reply.made.len().checked_sub(count).and_then(|i| reply.made.get(i).cloned()));
            }
        };
        let (w, h) = pins.first().map_or((0.0, 0.0), |p| (p.w, p.h));
        let first = match at {
            Some(at) => Some(around(at, w, h)),
            None => self.vacant(w, h),
        };
        let Some(first) = first else {
            return self.change(move |_| Some(Action::Save(pins.into_iter().map(Record::from).collect())), move |reply| {
                open(reply);
                String::new()
            });
        };
        let put = move |all: &mut Seats, _: &Scene, plan: &Plan| {
            // Ảnh thả cùng lúc thì xòe ra cạnh nhau như xấp ảnh.
            for (i, p) in pins.into_iter().enumerate() {
                let r = Rect { w: p.w, h: p.h, ..first };
                let (dx, dy) = plan.stay(&r, (i as f64 * 36.0, i as f64 * 28.0));
                let r = Rect { x: r.x + dx, y: r.y + dy, ..r };
                all.pins.push(HabitPin { group: pinned_to(plan, &r), at: spot((r.x, r.y)), ..p });
            }
            Some(String::new())
        };
        self.place(put, open);
    }

    pub(crate) fn new_note(self, at: Option<Xy>) {
        self.clear_hands();
        let k = self.scene.with_untracked(|s| s.things.len()) + 1;
        let hue = [Hue::Pink, Hue::Sky, Hue::Mint, Hue::Yellow][k % 4];
        self.new_pins(vec![HabitPin { hue, tilt: [-3.0, 3.0, -2.0][k % 3], w: 178.0, h: 110.0, ..HabitPin::default() }], at, true);
    }

    /// Thêm một tờ y như vậy ngay cạnh.
    pub(crate) fn double_note(self, id: Id) {
        self.clear_hands();
        let Some(pin) = self.app.peek(|d| d.habit_pins.get(&id).cloned()) else { return };
        // Chữ vừa gõ có thể chưa kịp lưu.
        let text = self.scene.with_untracked(|s| s.thing(&id).map(|t| t.text.clone())).unwrap_or_default();
        let at = self.plan.with_untracked(|p| {
            let r = p.items.get(&id).filter(|_| p.placed)?;
            Some(center(&p.free(Rect { x: r.r() + 14.0, ..*r })))
        });
        self.new_pins(vec![HabitPin { id: Id::new(), created: None, text, ..pin }], at, false);
    }

    /// Chọn ảnh từ máy, rồi viết được chú thích ngay.
    pub(crate) fn new_photos(self, at: Option<Xy>) {
        self.clear_hands();
        browse(true, move |files| self.take_photos(files, at, true));
    }

    /// Dán ảnh lúc không gõ ở đâu cả thì ảnh lên canvas, như trên Board. Không mở chú thích, để dán liền mấy ảnh được.
    pub(crate) fn catch_paste(self) {
        let paste = move |e: ev::ClipboardEvent| {
            // Form tạo habit và thẻ kể lại đang mở thì để yên: đặt ảnh lên canvas sẽ đóng mất thứ đang viết dở.
            let busy = closest(&e, "input,textarea,[data-md]").is_some() || self.form.with_untracked(Option::is_some) || self.log.with_untracked(Option::is_some);
            let files = pasted(&e);
            if busy || files.is_empty() || e.default_prevented() {
                return;
            }
            e.prevent_default();
            self.clear_hands();
            self.take_photos(files, None, false);
        };
        let live = window_event_listener(ev::paste, paste);
        on_cleanup(move || live.remove());
    }

    /// Cất một bản của mỗi ảnh rồi ghim lên canvas; file gốc nằm yên chỗ cũ. `caption` là mở ra viết chú thích ngay.
    fn take_photos(self, files: Vec<web_sys::File>, at: Option<Xy>, caption: bool) {
        let k = self.scene.with_untracked(|s| s.things.len()) + 1;
        spawn_local(async move {
            let kept = keep_photos(self.app, files).await;
            // Điện thoại: đang viết chú thích thì câu báo bị giấu. Có file không nhận thì để người dùng đọc câu đó đã.
            let caption = caption && !(self.phone && kept.trouble.is_some());
            if let Some(why) = kept.trouble {
                self.app.say(why);
            }
            let mut sized = vec![];
            for a in kept.all {
                let size = real_size(&photo_url(&a.src).unwrap_or_default()).await;
                sized.push((a, size));
            }
            let pin = |(i, (a, size)): (usize, (Attach, Option<Xy>))| {
                let ratio = size.map_or(DRAWN, |(w, h)| h / w);
                let w = if ratio > 1.0 { 180.0 } else { 220.0 };
                let media = a.src.strip_prefix("media:").map(Into::into);
                HabitPin { media, tilt: [3.0, -3.0, 2.0][(k + i) % 3], w, h: photo_tall(w, ratio), ..HabitPin::default() }
            };
            let pins: Vec<HabitPin> = sized.into_iter().enumerate().map(pin).collect();
            if !pins.is_empty() {
                self.new_pins(pins, at, caption);
            }
        });
    }

    /// Kéo xong ghi chú hoặc ảnh. Thả sát một section thì từ đó nó đi theo section ấy.
    pub(crate) fn place_item(self, id: Id, by: Xy, seen: Rect) {
        let put = move |all: &mut Seats, _: &Scene, plan: &Plan| {
            let r = Rect { x: seen.x + by.0, y: seen.y + by.1, ..seen };
            let p = all.pins.iter_mut().find(|p| p.id == id)?;
            (p.at, p.group) = (spot((r.x, r.y)), pinned_to(plan, &r));
            Some(String::new())
        };
        self.place(put, |_| {});
    }

    pub(crate) fn resize_item(self, id: Id, w: f64, h: f64) {
        let put = move |all: &mut Seats, _: &Scene, _: &Plan| {
            let p = all.pins.iter_mut().find(|p| p.id == id)?;
            (p.w, p.h, p.fixed) = (w, h, p.media.is_none());
            Some(String::new())
        };
        self.place(put, |_| {});
    }

    pub(crate) fn paint_note(self, id: Id, hue: Hue) {
        let make = move |d: &Data| {
            let p = d.habit_pins.get(&id).filter(|p| p.hue != hue)?;
            Some(Action::Save(vec![HabitPin { hue, ..p.clone() }.into()]))
        };
        self.change(make, |_| String::new());
    }

    /// Mở ghi chú, hay chú thích của ảnh, ra gõ.
    pub(crate) fn write_item(self, id: Id) {
        if self.edit_item.with_untracked(|x| x.as_ref() != Some(&id)) {
            self.keep_all_text();
            self.edit_sec.set(None);
            self.edit_item.set(Some(id));
        }
    }

    pub(crate) fn drop_item(self, id: Id, note: bool) {
        self.edit_item.set(None);
        self.hover_item.set(None);
        self.keep_all_text();
        let said = if note { t!("Đã xóa ghi chú") } else { t!("Đã xóa ảnh") };
        self.change(move |_| Some(Action::Remove { items: vec![(Kind::HabitPin, id)] }), move |_| said.into());
    }

    pub(crate) fn end_item(self) {
        self.edit_item.set(None);
        self.keep_all_text();
    }
}

/// Tên của section mới khi người dùng không gõ gì.
const NEW_SECTION: &str = vi!("Section mới");

impl Form {
    pub fn blank(g: &GroupRow) -> Form {
        Form {
            step: FormStep::What,
            title: String::new(),
            icon: "leaf".into(),
            hue: g.hue,
            own: false,
            group: g.id.clone(),
            at: None,
            goal: None,
            weekdays: vec![],
            daily: 1,
            cue: CueDraft::None,
            who: String::new(),
            least: String::new(),
            full: String::new(),
            journal: false,
        }
    }
}

/// Section mà món này đứng sát. Section đứng tạm thì chưa có gì để gắn vào.
fn pinned_to(plan: &Plan, r: &Rect) -> Option<Id> {
    plan.beside(r).filter(|id| !id.is_empty()).map(Into::into)
}

/// Lần ghi gần nhất hôm nay.
pub fn last_today<'a>(d: &'a Data, habit: &'a str, today: Day) -> Option<&'a blitz_core::Completion> {
    habits::presses(d, habit).filter(|c| c.day == today).max_by_key(|c| c.at)
}

fn record_with(d: &Data, field: &Field, text: String) -> Option<Record> {
    let habit = |id: &Id, f: fn(&mut Habit, String), text: String| {
        let mut h = d.habits.get(id)?.clone();
        f(&mut h, text);
        Some(Record::from(h))
    };
    match field {
        Field::Name(id) => habit(id, |h, t| h.name = t.trim().into(), text),
        Field::Least(id) => habit(id, |h, t| h.least = t, text),
        Field::Full(id) => habit(id, |h, t| h.full = t, text),
        Field::Fun(id) => habit(id, |h, t| h.fun = t, text),
        Field::Identity(id) => habit(id, |h, t| h.identity = t, text),
        Field::Group(id) => Some(HabitGroup { name: text.trim().into(), ..d.habit_groups.get(id)?.clone() }.into()),
        Field::Pin(id) => Some(HabitPin { text, ..d.habit_pins.get(id)?.clone() }.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(d: &Data) -> (Scene, Plan) {
        let clock = Clock::new(1_798_080_060_000, 420);
        let s = super::super::scene::scene(d, &clock, habits::Span::Month, &Default::default(), &Default::default());
        let p = super::super::scene::ask(&s, None, 0.0, "", StoredValue::default()).plan(&mut Default::default(), "");
        (s, p)
    }

    #[test]
    fn placing_one_thing_saves_where_everything_stands() {
        let owner = Owner::new();
        owner.set();
        let mut d = Data::default();
        demo::habits::records().into_iter().for_each(|r| d.put(r));
        let (s, before) = shown(&d);
        assert!(!before.placed);
        let Some(Action::Save(all)) = Seats::new(&d, &s, &before).save(&d) else { panic!() };
        assert_eq!(all.len(), before.pills.len() + before.at.len() + before.items.len());
        all.into_iter().for_each(|r| d.put(r));
        let (s, after) = shown(&d);
        assert!(after.placed);
        assert_eq!((&before.at, &before.items), (&after.at, &after.items));
        // Lần sau không còn gì phải ghi thêm.
        assert!(Seats::new(&d, &s, &after).save(&d).is_none());
    }

    #[test]
    fn typing_changes_only_its_own_field() {
        let mut d = Data::default();
        d.put(Habit { id: "h".into(), name: "Đọc".into(), note: "a".into(), ..Habit::default() }.into());
        let Some(Record::Habit(h)) = record_with(&d, &Field::Name("h".into()), " Đọc sách ".into()) else { panic!() };
        assert_eq!((h.name.as_str(), h.note.as_str()), ("Đọc sách", "a"));
        assert!(record_with(&d, &Field::Name("gone".into()), "x".into()).is_none());
    }
}
