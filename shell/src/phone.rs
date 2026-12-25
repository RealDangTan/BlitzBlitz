//! Trên điện thoại app không chạy ngầm được lâu, nên lời nhắc được giao trước cho Android đặt giờ.
//!
//! App đang mở thì [`plan`] giao qua plugin thông báo. App đã tắt mà widget vừa đổi dữ liệu thì `cold` tính ra, và
//! `Widgets.kt` giao.

use blitz_core::t;
use crate::home::Home;
use crate::{Shell, lock};
use blitz_core::act::Action;
use blitz_core::remind::{self, Reminder, What};
use blitz_core::time::DAY_MS;
use blitz_core::wire::Oops;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::Manager;
use tauri_plugin_notification::{NotificationExt, PermissionState, Schedule};

/// Giao trước bao nhiêu ngày, và tối đa bao nhiêu lời nhắc. Mở app lần nào thì giao lại lần đó.
const AHEAD: i64 = 14 * DAY_MS;
const MOST: usize = 120;

/// Những lời nhắc Android đang giữ, để lần sau biết thẻ nào đã hiện lúc app đang tắt.
const GIVEN: &str = "given";

/// Lần trước đã dùng bao nhiêu số thẻ, tính từ 1. Lần này dùng ít hơn thì phải gỡ những số thừa.
const USED: &str = "bells";

static WAITING: AtomicBool = AtomicBool::new(false);

/// Giao lại toàn bộ lời nhắc sắp tới. Đổi liên tục thì chỉ giao một lần sau khi ngớt.
pub fn plan(shell: &Shell) {
    if WAITING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = shell.app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(1));
        WAITING.store(false, Ordering::SeqCst);
        let shell = app.state::<Arc<Shell>>().inner().clone();
        match note_shown(&shell) {
            // Vừa ghi thêm thì `change` đã gọi `plan` lần nữa, để lần đó giao.
            Ok(true) => return,
            Ok(false) => {}
            Err(e) => eprintln!("ghi lời nhắc đã hiện: {}", e.0),
        }
        if let Err(e) = give(&shell) {
            eprintln!("đặt giờ nhắc: {e}");
        }
    });
}

/// Ghi lại những thẻ Habit mà Android đã hiện từ lần giao trước. Trả về có ghi thêm gì không.
fn note_shown(shell: &Shell) -> Result<bool, Oops> {
    let shown = shown(&shell.home())?;
    Ok(!shell.change(|h| h.act(shown))?.touched.is_empty())
}

fn shown(home: &Home) -> Result<Action, Oops> {
    let now = home.clock().now;
    let given: Vec<Reminder> = home.store.get(GIVEN)?.unwrap_or_default();
    let past = given.into_iter().filter(|r| r.what == What::Habit && r.at <= now);
    Ok(Action::Many(past.map(|r| Action::Nudged { habit: r.id, at: r.at }).collect()))
}

/// Các lời nhắc sắp tới, cùng tên và câu trên thẻ. `again` là những habit được bấm "Báo lại".
fn coming(home: &Home, again: &[Reminder]) -> Vec<(Reminder, String, String)> {
    let (data, clock) = (home.data(), home.clock());
    let title = |r: &Reminder| match r.what {
        What::Task => data.tasks.get(&r.id).map(|t| (t.title.clone(), remind::words(&clock, t, r.at))),
        What::Habit => data.habits.get(&r.id).map(|h| (h.name.clone(), t!("Tới giờ của habit này rồi.").into())),
    };
    let mut all = remind::between(data, &clock, clock.now, clock.now + AHEAD);
    for r in again {
        if !all.contains(r) {
            all.push(r.clone());
        }
    }
    all.sort_by_key(|r| r.at);
    all.into_iter().filter_map(|r| title(&r).map(|(t, body)| (r, t, body))).take(MOST).collect()
}

/// Những số thẻ lần trước đã đặt mà lần này không dùng tới. Không gỡ thì chúng vẫn kêu, vì plugin chỉ tự thay thẻ cùng số.
fn spare(home: &Home, now: usize) -> Vec<i32> {
    let old = home.store.get::<usize>(USED).ok().flatten().unwrap_or(MOST);
    if let Err(e) = home.store.set(USED, &now) {
        eprintln!("nhớ số thẻ nhắc: {e}");
    }
    (now..old).map(|i| i as i32 + 1).collect()
}

fn give(shell: &Shell) -> tauri_plugin_notification::Result<()> {
    let (coming, spare) = {
        let home = shell.home();
        let coming = coming(&home, &lock(&shell.again));
        let spare = spare(&home, coming.len());
        (coming, spare)
    };
    let bell = shell.app.notification();
    bell.cancel(spare)?;
    // Hỏi quyền đúng lúc có lời nhắc đầu tiên, không hỏi ngay khi mở app. Chưa có quyền thì không thẻ nào hiện được.
    let allowed = |state| state == PermissionState::Granted;
    let seen = !coming.is_empty() && (allowed(bell.permission_state()?) || allowed(bell.request_permission()?));
    let given: Vec<&Reminder> = coming.iter().filter(|_| seen).map(|(r, ..)| r).collect();
    if let Err(e) = shell.home().store.set(GIVEN, &given) {
        eprintln!("nhớ lời nhắc đã giao: {e}");
    }
    for (i, (r, title, body)) in coming.into_iter().enumerate() {
        let Ok(date) = time::OffsetDateTime::from_unix_timestamp(r.at / 1000) else { continue };
        let when = Schedule::At { date, repeating: false, allow_while_idle: true };
        bell.builder().id(i as i32 + 1).title(title).body(body).schedule(when).show()?;
    }
    Ok(())
}

/// Lời nhắc để `Widgets.kt` giao cho Android.
#[cfg(target_os = "android")]
#[derive(Debug, serde::Serialize)]
pub struct Bells {
    /// Gỡ những số thẻ này.
    cancel: Vec<i32>,
    set: Vec<Bell>,
}

#[cfg(target_os = "android")]
#[derive(Debug, serde::Serialize)]
struct Bell {
    id: i32,
    title: String,
    body: String,
    at: blitz_core::Millis,
}

/// Lời nhắc sau khi widget chạy mà app đang tắt. `allowed` là app được hiện thông báo, `lost` là Android vừa khởi động
/// lại nên đã quên mọi giờ hẹn. `None` là không có gì phải đặt lại.
#[cfg(target_os = "android")]
pub fn cold(home: &mut Home, allowed: bool, lost: bool) -> Result<Option<Bells>, Oops> {
    let shown = shown(home)?;
    home.act(shown)?;
    let clock = home.clock();
    let given: Vec<Reminder> = home.store.get(GIVEN)?.unwrap_or_default();
    let left: Vec<Reminder> = given.into_iter().filter(|r| r.at > clock.now).collect();
    // App tắt thì danh sách "Báo lại" đã mất, nhưng lời nhắc của nó vẫn nằm trong những gì đã giao cho hôm nay.
    let waits = |r: &&Reminder| {
        let habit = home.data().habits.get(&r.id).filter(|_| r.what == What::Habit && clock.day_of(r.at) == clock.today());
        habit.is_some_and(|h| blitz_core::habits::wants_today(home.data(), h, &clock))
    };
    let again: Vec<Reminder> = left.iter().filter(waits).cloned().collect();
    let coming = if allowed { coming(home, &again) } else { Vec::new() };
    if !lost && coming.iter().map(|(r, ..)| r).eq(&left) {
        return Ok(None);
    }
    home.store.set(GIVEN, &coming.iter().map(|(r, ..)| r).collect::<Vec<_>>())?;
    let cancel = spare(home, coming.len());
    let set = coming.into_iter().enumerate().map(|(i, (r, title, body))| Bell { id: i as i32 + 1, title, body, at: r.at }).collect();
    Ok(Some(Bells { cancel, set }))
}
