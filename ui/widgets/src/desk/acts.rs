//! Việc xảy ra khi bấm: Zét nói, Task và Habit, lời nhắc, Pomodoro.

use super::place;
use super::rows;
use super::state::{State, hosts, point, widget};
use crate::prelude::*;
use blitz_core::act::Later;
use blitz_core::remind::{Card, What};
use blitz_core::wire::{Adrift, Drift, Go, Size, WidgetKind};
use blitz_core::{Plan, fmt};
use std::cell::Cell;
use std::rc::Rc;

type Point = (f64, f64);

impl State {
    // ---- Zét

    /// Zét có đứng ở cửa sổ này không.
    pub fn has_zet(self) -> bool {
        let zet = self.widget(WidgetKind::Zet);
        zet.on && zet.desk && hosts(self.app, self.stage)
    }

    pub fn zet_size(self) -> Point {
        let k = match self.widget(WidgetKind::Zet).options.size {
            Size::Small => 0.75,
            Size::Medium => 1.0,
            Size::Large => 1.3,
        };
        ((place::ZET.0 * k).round(), (place::ZET.1 * k).round())
    }

    /// Nhảy lên rồi nói. Tắt "Zét nhảy mừng" trong Cài đặt thì chỉ nói.
    pub fn hop(self, say: impl Into<String>) {
        if self.app.peek(|d| d.prefs().cheer) {
            self.leap();
        }
        self.tell(say);
    }

    pub fn leap(self) {
        self.turn.update_value(|t| *t += 1);
        self.mood.set(Some(if self.turn.get_value() % 2 == 1 { "jump-a" } else { "jump-b" }));
        self.later("mood", 900, move || self.mood.set(None));
    }

    pub fn tell(self, say: impl Into<String>) {
        self.tell_for(say, 3200);
    }

    pub fn tell_for(self, say: impl Into<String>, ms: u64) {
        // Zét ở màn hình khác thì câu này hiện thành thông báo ngay tại đây.
        if !untrack(|| self.has_zet()) {
            self.app.say(say);
            return;
        }
        self.say.set(say.into());
        self.later("say", ms, move || self.say.set(String::new()));
    }

    pub fn tap_zet(self) {
        // Đang nhảy xuống để đi thì bấm không làm gì nữa.
        if self.moved.get_value() || !untrack(|| self.has_zet()) {
            return;
        }
        self.halt();
        self.toggle_inbox();
    }

    /// Đang đi dạo thì đứng lại ngay tại chỗ.
    pub fn halt(self) {
        if self.walk.get_untracked().is_none() {
            return;
        }
        self.stop("walk");
        self.zet.set(Some(self.feet_now()));
        self.walk.set(None);
        if let Some(steps) = self.steps.try_update_value(Option::take).flatten() {
            steps.cancel();
        }
    }

    /// Kéo Zét đi bất cứ đâu, kể cả sang màn hình khác.
    pub fn grab_zet(self, e: ev::PointerEvent) {
        if e.button() != 0 || !untrack(|| self.has_zet()) {
            return;
        }
        self.halt();
        let from = point(&e);
        let (start, size) = untrack(|| (self.feet(), self.zet_size()));
        self.moved.set_value(false);
        self.held.set(true);
        // Thả ra ở `p` thì nó đứng ở màn hình nào, chỗ nào trên đó, và đó có phải màn khác không.
        let aim = move |p: Point| {
            let (stage, p, away) = self.stage.get_untracked().under(p);
            let at = stage.zet_at((start.0 - from.0 + p.0, start.1 - from.1 + p.1), size);
            (stage, at, away)
        };
        let last = Rc::new(Cell::new(from));
        let seen = last.clone();
        let go = move |v: ev::PointerEvent| {
            if self.gone() {
                return;
            }
            let p = point(&v);
            seen.set(p);
            if !self.moved.get_value() {
                if (p.0 - from.0).hypot(p.1 - from.1) < 6.0 {
                    return;
                }
                self.moved.set_value(true);
                self.close_pop();
            }
            let (stage, at, away) = aim(p);
            if !away {
                self.zet.set(Some(stage.zet(Some(at), size)));
            }
            self.drift(away.then_some(Drift { what: Adrift::Widget(WidgetKind::Zet), at, tuck: None, tab: false }));
        };
        Drag::start(go, move |v| {
            if self.gone() {
                return;
            }
            self.held.set(false);
            if self.moved.get_value() {
                // Bị hệ thống ngắt giữa chừng thì trình duyệt báo chuột ở (0, 0).
                let p = if v.type_() == "pointercancel" { last.get() } else { point(&v) };
                let (_, at, _) = aim(p);
                self.tune(WidgetKind::Zet, |w| w.at = Some(at));
                self.zet.set(None);
                self.drift(None);
                self.rest_hand();
            }
        });
    }

    /// Chỗ hai chân Zét. Zét đang tắt thì là góc phải dưới.
    pub fn feet(self) -> Point {
        let zet = self.widget(WidgetKind::Zet);
        let at = zet.at.filter(|_| zet.on && zet.desk);
        let (stage, size) = (self.stage.get(), self.zet_size());
        self.zet.get().map_or_else(|| stage.zet(at, size), |feet| stage.keep_zet(feet, size))
    }

    /// Như [`State::feet`], đo ngay trên màn hình, vì lúc đi dạo thì Zét còn ở giữa đường.
    pub fn feet_now(self) -> Point {
        let seen = self.root.get_untracked().and_then(|r| r.query_selector(".zet").ok().flatten());
        let measure = |z: web_sys::Element| {
            let r = z.get_bounding_client_rect();
            ((r.left() + r.right()) / 2.0, r.bottom() + self.floor.get_untracked())
        };
        seen.map_or_else(|| untrack(|| self.feet()), measure)
    }

    // ---- Task và Habit

    pub fn rows_now(self) -> Vec<blitz_core::Task> {
        let late = self.app.local.with_untracked(|l| widget(l, WidgetKind::Today).options.late);
        let clock = self.app.now();
        self.app.peek(|d| rows::tasks(d, &clock, late))
    }

    pub fn flip(self, id: &str) {
        let done = self.app.peek(|d| d.tasks.get(id).is_some_and(|t| t.done_at.is_some()));
        if done {
            self.app.send(Action::Undone { id: id.into() });
            return;
        }
        // Việc lặp lại thì biến khỏi hôm nay ngay, nên phải có chỗ để lấy lại. Việc thường thì bấm lại vào ô là đủ.
        self.app.send_undoable(Action::Done { id: id.into(), on: None }, move |r| {
            let more = self.done_more(r);
            if more.is_empty() { more } else { t!("Xong rồi{more}", more) }
        });
    }

    /// ". Lên Level 9. Lần tới: Ngày mai". Trống khi không có gì để nói thêm.
    pub(super) fn done_more(self, r: &Reply) -> String {
        let next = r.next.map(|d| t!(". Lần tới: {}", fmt::day(d, self.app.now().today()))).unwrap_or_default();
        r.news() + &next
    }

    pub fn add(self, text: RwSignal<String>, e: ev::KeyboardEvent) {
        if e.key() != "Enter" || e.is_composing() {
            return;
        }
        let title = text.get_untracked().trim().to_owned();
        if title.is_empty() {
            return;
        }
        e.prevent_default();
        text.set(String::new());
        let plan = Some(Plan::on(self.app.now().today()));
        self.app.send(Action::Add(Draft { title, plan, ..Draft::default() }));
    }

    pub fn press(self, habit: &str) {
        let today = self.app.now().today();
        if self.app.peek(|d| d.habits.get(habit).is_some_and(|h| !blitz_core::habits::is_full(d, h, today))) {
            self.app.send(Action::Press { habit: habit.into(), amount: Default::default(), on: None });
        }
    }

    /// Bấm nhanh vào một habit: đã đủ thì bỏ lượt gần nhất của hôm nay, chưa đủ thì nhắc rằng phải nhấn giữ.
    pub fn unpress(self, habit: &str) {
        let today = self.app.now().today();
        let Some(h) = self.app.peek(|d| d.habits.get(habit).cloned()) else { return };
        let (name, many) = (h.name.clone(), h.per_day() > 1);
        if self.app.peek(|d| !blitz_core::habits::is_full(d, &h, today)) {
            self.tell(t!("Nhấn giữ để ghi nha."));
            return;
        }
        let action = Action::Unpress { habit: habit.into(), day: today };
        self.app.send_undoable(action, move |_| if many { t!("Đã bớt một lần {name}", name) } else { t!("Đã bỏ lượt {name} hôm nay", name) });
    }

    pub fn open_task(self, id: Id) {
        self.open_main(Go::Task(id));
    }

    pub fn open_main(self, go: Go) {
        spawn_local(async move {
            if let Err(e) = api::open_main(Some(go)).await {
                self.app.say(e.0);
            }
        });
    }

    // ---- Nhắc giờ

    /// Trả lời hoặc đóng lời nhắc đang hiện.
    pub fn end_due(self, id: &str) {
        self.app.end_due(id);
    }

    /// Đóng thẻ nhắc đang hiện mà không đổi gì ở việc đó. Trả về có thẻ nào để đóng không.
    pub fn shut_card(self) -> bool {
        let id = self.loud.get_untracked().or_else(|| self.card.get_untracked()).map(|c| c.id);
        id.is_some_and(|id| {
            self.end_due(&id);
            true
        })
    }

    /// Nút "Xong" trên thẻ của một việc. Habit thì ghi bằng cách nhấn giữ bong bóng.
    pub fn due_done(self, c: &Card) {
        self.end_due(&c.id);
        if !c.tick {
            return;
        }
        if untrack(|| self.has_zet()) {
            self.flip(&c.id);
        } else {
            // Zét đang tắt: thẻ đóng là hết, không để câu nào ở lại trên desktop.
            self.app.send(Action::Done { id: c.id.clone(), on: None });
        }
    }

    pub fn due_later(self, c: Card, to: Later) {
        self.end_due(&c.id);
        let app = self.app;
        spawn_local(async move {
            let at = match c.what {
                What::Task => {
                    let done = app.act(Action::Snooze { id: c.id.clone(), to }).await;
                    done.map(|_| app.peek(|d| d.tasks.get(&c.id).and_then(|t| t.snoozed)))
                }
                What::Habit => api::habit_later(&c.id, to).await.map(Some),
            };
            match at {
                Err(e) => app.say(e.0),
                Ok(_) if self.gone() || !untrack(|| self.has_zet()) => {}
                Ok(at) => self.tell(rows::later_text(to, at.map(|now| Clock { now, ..app.now() }))),
            }
        });
    }
}
