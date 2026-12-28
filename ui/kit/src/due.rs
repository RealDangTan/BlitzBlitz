//! Thẻ nhắc của một Habit, từ lúc hiện ra tới lúc đóng: nhấn giữ để ghi, ăn mừng, rồi kể lại nếu Habit đó bật "Nhật ký".
//! Trong app, trên desktop hay phủ cả màn hình điện thoại thì cũng đi qua đây.

use crate::app::App;
use blitz_core::act::Action;
use blitz_core::remind::{self, Card, HabitFace};
use blitz_core::{Day, habits, t};
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::time::Duration;

/// Đủ để thấy bong bóng nảy, giấy bắn xong và đọc hết câu mừng.
const CHEER: Duration = Duration::from_millis(1700);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DueStep {
    /// Đang chờ người dùng nhấn giữ.
    #[default]
    Ask,
    /// Vừa ghi xong.
    Won,
    /// Đang kể lại hôm nay.
    Tell,
}

#[derive(Clone, Copy)]
pub struct HabitDue {
    app: App,
    card: StoredValue<Card>,
    /// Ngày được ghi. Kể xong lúc đã sang ngày mới thì vẫn là kể về ngày đó.
    day: StoredValue<Day>,
    /// Có báo ở góc màn kèm nút Hoàn tác không.
    toast: bool,
    pub step: RwSignal<DueStep>,
    pub face: Memo<HabitFace>,
    /// Phần thưởng của lần ghi này: "+10 XP, vì Habit. +2 xu".
    pub prize: RwSignal<String>,
    pub feel: RwSignal<u8>,
    pub text: RwSignal<String>,
    skip: StoredValue<bool>,
}

impl HabitDue {
    /// Gọi trong component hiện thẻ. Component mất đi bằng đường nào (nút đóng, phím `, nút Back, sang màn khác) thì phần
    /// đã viết cũng được giữ; chỉ [`HabitDue::skip`] mới bỏ.
    pub fn new(app: App, card: Card, toast: bool) -> HabitDue {
        let id = card.id.clone();
        let own = HabitDue {
            app,
            day: StoredValue::new(app.now().today()),
            toast,
            step: RwSignal::new(DueStep::Ask),
            face: app.memo(move |d, clock| remind::habit_face(d, clock, &id).unwrap_or_default()),
            prize: RwSignal::new(String::new()),
            feel: RwSignal::new(0),
            text: RwSignal::new(String::new()),
            skip: StoredValue::new(false),
            card: StoredValue::new(card),
        };
        // Hoàn tác lần ghi khi chưa viết gì thì không còn gì để kể.
        Effect::new(move |was: Option<u32>| {
            let now = own.face.with(|f| f.today);
            if own.step.get_untracked() == DueStep::Tell && was.is_some_and(|was| was > now) && own.told().is_none() {
                own.close();
            }
            now
        });
        on_cleanup(move || own.leave());
        own
    }

    fn id(self) -> String {
        self.card.with_value(|c| c.id.clone())
    }

    /// Sức và lời kể đang có trên thẻ. Chưa chọn và chưa viết gì thì `None`.
    fn told(self) -> Option<(u8, String)> {
        let now = (self.feel.get_untracked(), self.text.with_untracked(|t| t.trim().to_owned()));
        (now != Default::default()).then_some(now)
    }

    /// Đã giữ đủ lâu: ghi một lần cho hôm nay.
    pub fn win(self) {
        if self.step.get_untracked() != DueStep::Ask {
            return;
        }
        let (app, card) = (self.app, self.card.get_value());
        let (name, done, goal) = self.face.with_untracked(|f| (f.title.clone(), f.today + 1, f.goal));
        self.day.set_value(app.now().today());
        self.step.set(DueStep::Won);
        app.end_due(&card.id);
        app.won.set(Some(card.clone()));
        spawn_local(async move {
            let press = Action::Press { habit: card.id.clone(), amount: Default::default(), on: None };
            match app.act(press).await {
                Ok(r) => {
                    let prize = r.reward();
                    if self.toast {
                        let said = if done < goal { t!("{name}, {}/{goal} hôm nay", done, name, goal) } else { t!("Xong “{name}” hôm nay", name) };
                        app.say_undo(said + &prize, r.batch);
                    }
                    self.prize.try_set(prize.trim_start_matches(['.', ' ']).to_owned());
                }
                Err(e) => {
                    app.say(e.0);
                    app.end_due(&card.id);
                }
            }
        });
        set_timeout(move || self.after(), CHEER);
    }

    /// Mừng xong: Habit có bật "Nhật ký" và hôm nay vừa đủ thì mời kể, không thì đóng.
    fn after(self) {
        if self.step.try_get_untracked() != Some(DueStep::Won) {
            return;
        }
        let (app, id, day) = (self.app, self.id(), self.day.get_value());
        if app.peek(|d| habits::invites_log(d, &id, day, app.now().today())) {
            self.step.set(DueStep::Tell);
        } else {
            self.close();
        }
    }

    /// Đóng thẻ. Chưa ghi thì Habit không đổi gì, đang kể thì giữ phần đã viết.
    pub fn close(self) {
        self.app.end_due(&self.id());
    }

    /// Đóng thẻ và bỏ phần vừa viết.
    pub fn skip(self) {
        self.skip.set_value(true);
        self.close();
    }

    fn leave(self) {
        let (app, id) = (self.app, self.id());
        if app.won.with_untracked(|c| c.as_ref().is_some_and(|c| c.id == id)) {
            app.won.set(None);
        }
        let Some((feel, text)) = self.told().filter(|_| !self.skip.get_value()) else { return };
        let log = Action::Log { habit: id, day: self.day.get_value(), feel, text };
        if self.toast {
            app.send_undoable(log, |_| t!("Đã lưu nhật ký").to_owned());
        } else {
            app.send(log);
        }
    }
}
