//! Nhịp chạy nền, hai lần mỗi giây: nhắc giờ, Pomodoro hết giờ, sang ngày mới, sao lưu mỗi ngày, tìm bản mới, lấy thêm từ cho
//! Flashcard.

use crate::{Shell, commands, lock};
use blitz_core::act::{Action, pomo_over};
use blitz_core::remind::{self, Reminder, What};
use blitz_core::time::{DAY_MS, HOUR_MS, Millis};
use blitz_core::wire::{Event, SyncState};
use blitz_core::Day;
use std::sync::Arc;
use std::time::Duration;

/// Lời nhắc đã tính tới lúc nào, để tắt app rồi mở lại vẫn nhắc bù mà không nhắc hai lần.
const REMINDED: &str = "reminded";
/// Các thẻ chưa ai trả lời. Android tắt app lúc nào cũng được, mà bấm cả nhóm thông báo thì mọi thông báo trong nhóm mất
/// theo, nên mở lại phải còn thẻ.
const DUE: &str = "due";
/// Mở app muộn hơn chừng này thì thôi nhắc bù. Trên điện thoại, thông báo buổi sáng có khi tối mới được bấm. Không để lâu
/// hơn nữa, kẻo người không hay trả lời mở app là gặp cả chồng thẻ cũ.
pub const LATE: Millis = if cfg!(mobile) { DAY_MS } else { 12 * HOUR_MS };
/// Đồng hồ nhảy quá chừng này giữa hai nhịp nghĩa là máy vừa ngủ dậy.
const SLEPT: Millis = 10_000;
/// Vừa mở app hay vừa ngủ dậy thì đợi đồng bộ nhiều nhất chừng này rồi mới nhắc bù: lời nhắc đó có thể đã được trả lời
/// trên máy khác.
const CATCH_UP: Millis = 6_000;
/// Cách bấy lâu thì xem Flashcard còn đủ từ không. Người dùng vừa chọn ngôn ngữ xong là đang ngồi đợi.
const WORDS: Millis = 2_000;
/// Kho ảnh nhỏ được chiếm tối đa.
const THUMBS: u64 = 300_000_000;

pub fn start(shell: Arc<Shell>) {
    std::thread::Builder::new()
        .name("nhip".into())
        .spawn(move || {
            commands::sweep_imports(&shell.places.cache);
            let mut beat = Beat::new(&shell);
            loop {
                beat.once(&shell);
                std::thread::sleep(Duration::from_millis(500));
            }
        })
        .expect("máy cấp được luồng");
}

struct Beat {
    reminded: Millis,
    /// Thẻ còn chờ trả lời từ lần chạy trước, đưa lại đúng một lần.
    left: Vec<Reminder>,
    saved: Millis,
    last: Millis,
    /// Lúc mở app hoặc lúc máy vừa ngủ dậy.
    woke: Millis,
    today: Day,
    /// Lần dọn dẹp gần nhất từ khi mở app.
    cleaned: Option<Millis>,
    /// Lần xem kho từ gần nhất.
    stocked: Millis,
}

impl Beat {
    fn new(shell: &Shell) -> Beat {
        let home = shell.home();
        let clock = home.clock();
        let reminded = home.store.get(REMINDED).ok().flatten().unwrap_or(clock.now).clamp(clock.now - LATE, clock.now);
        let left = if cfg!(mobile) { home.store.get(DUE).ok().flatten().unwrap_or_default() } else { vec![] };
        Beat { reminded, left, saved: 0, last: clock.now, woke: clock.now, today: clock.today(), cleaned: None, stocked: 0 }
    }

    fn once(&mut self, shell: &Shell) {
        let clock = shell.home().clock();
        if clock.now - self.last > SLEPT {
            self.woke = clock.now;
            if let Some(sync) = lock(&shell.sync).as_ref() {
                sync.retry();
            }
        }
        self.last = clock.now;
        if clock.today() != self.today {
            self.today = clock.today();
            let _ = shell.change(|h| h.act(Action::Roll));
            shell.tell(Event::NewDay);
        }
        if !self.is_behind(shell, clock.now) {
            self.remind(shell, clock.now);
        }
        pomo(shell, clock.now);
        #[cfg(desktop)]
        crate::window::forget_hidden(shell);
        self.clean(shell, clock.now);
        if !(0..WORDS).contains(&(clock.now - self.stocked)) {
            self.stocked = clock.now;
            crate::words::look(shell);
        }
    }

    /// Có thể còn thiếu những gì máy khác làm lúc máy này tắt.
    fn is_behind(&self, shell: &Shell, now: Millis) -> bool {
        if !(0..CATCH_UP).contains(&(now - self.woke)) || lock(&shell.sync).is_none() {
            return false;
        }
        match &*lock(&shell.sync_state) {
            // Đã ghép máy mà còn `Off` là luồng đồng bộ chưa kịp chạy.
            SyncState::Off | SyncState::Working => true,
            SyncState::Synced(at) => *at < self.woke,
            SyncState::Offline | SyncState::Failed(_) => false,
        }
    }

    fn remind(&mut self, shell: &Shell, to: Millis) {
        // Người dùng chỉnh đồng hồ lùi lại thì tính tiếp từ giờ mới.
        let from = self.reminded.min(to);
        self.reminded = to;
        let (left, found) = {
            let home = shell.home();
            let clock = home.clock();
            let mut left = std::mem::take(&mut self.left);
            left.retain(|r| to - r.at < LATE && r.still_due(home.data(), &clock));
            let found = remind::fresh(home.data(), &clock, from, to);
            let mut due = lock(&shell.due);
            for r in left.iter().chain(&found) {
                due.retain(|d| d.id != r.id);
                due.push(r.clone());
            }
            if cfg!(mobile) && !found.is_empty() {
                let _ = home.store.set(DUE, &*due);
            }
            drop(due);
            if !found.is_empty() || to - self.saved > 5 * 60_000 {
                self.saved = to;
                let _ = home.store.set(REMINDED, &to);
            }
            (left, found)
        };
        for r in left {
            show(shell, r);
        }
        if found.is_empty() {
            return;
        }
        let cards = {
            let home = shell.home();
            if cfg!(desktop) { home.local.popup } else { home.data().prefs().card }
        };
        for r in found {
            // Tắt thẻ trong Cài đặt thì có thể người dùng chưa hề thấy lời nhắc, nên không tính là lờ đi.
            if cards && r.what == What::Habit {
                let _ = shell.change(|h| h.act(Action::Nudged { habit: r.id.clone(), at: r.at }));
            }
            show(shell, r);
        }
    }

    fn clean(&mut self, shell: &Shell, now: Millis) {
        if self.cleaned.is_some_and(|at| now - at < HOUR_MS) {
            return;
        }
        self.cleaned = Some(now);
        crate::update::look(shell);
        let (due, paired) = {
            let home = shell.home();
            let due = home.local.backup && home.local.backup_at.is_none_or(|at| now - at >= DAY_MS || at > now);
            (due, home.store.get::<serde_json::Value>(crate::peer::CONFIG).ok().flatten().is_some())
        };
        if due && let Err(e) = commands::make_backup(shell) {
            eprintln!("sao lưu: {e}");
        }
        let home = shell.home();
        let _ = home.store.trim_log(now, paired);
        let _ = home.store.media_sweep(home.data(), now);
        let tongues = home.local.tongues.clone();
        drop(home);
        let _ = blitz_files::sweep_thumbs(&shell.places.cache.join("thumbs"), THUMBS);
        shell.brain.tidy(&tongues);
    }
}

/// Cửa sổ nào cũng được báo, dù cửa sổ chính có đang mở hay không. Lớp desktop rung chuông, và thẻ thì chỉ hiện một nơi:
/// cạnh Zét trên desktop, hoặc trong cửa sổ chính khi người dùng đã tắt `Local::popup`. Zét đứng ở màn hình nào thì chỉ
/// giao diện biết, nên nơi vẽ thẻ do từng cửa sổ tự xét.
fn show(shell: &Shell, r: Reminder) {
    #[cfg(desktop)]
    for label in shell.desks.on_top() {
        shell.tell_to(&label, Event::Remind(r.clone()));
    }
    shell.tell_main(Event::Remind(r));
}

/// Lượt đang chạy đã hết giờ thì sang lượt sau.
fn pomo(shell: &Shell, now: Millis) {
    let over = pomo_over(shell.home().data(), now);
    let Some((kind, next)) = over else { return };
    if shell.change(|h| h.act(next)).is_ok() {
        shell.tell(Event::Pomo(kind));
    }
}
