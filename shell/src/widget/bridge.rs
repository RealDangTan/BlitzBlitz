//! Cửa nối với `Core` trong `Widgets.kt`: một câu hỏi JSON đi vào, một câu trả lời JSON đi ra. `Keep.kt` cũng gọi vào
//! đây để giữ đồng bộ khi app đã đóng.

use super::{Ask, House, Reply, serve};
use crate::home::Home;
use crate::night::Night;
use crate::{Shell, lock, peer, phone, window};
use blitz_core::wire::{Go, Oops};
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jboolean, jlong, jstring};
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::Duration;

/// Nơi đang giữ dữ liệu mở: app đang chạy, hoặc phần chạy nền. Nhiều nhất là một trong hai.
pub struct Holder {
    pub shell: Weak<Shell>,
    pub night: Option<Arc<Night>>,
}

/// Ai mở dữ liệu cũng phải giữ khóa này từ trước khi mở, để không bao giờ có hai nơi cùng mở. `night` chỉ được dùng trong
/// lúc giữ khóa.
pub static LIVE: Mutex<Holder> = Mutex::new(Holder { shell: Weak::new(), night: None });

/// Đếm số lần dữ liệu đổi khi app đã đóng, để `Keep.kt` biết lúc nào phải xem lại thông báo và widget.
static STIRS: Mutex<i64> = Mutex::new(0);
static STIRRED: Condvar = Condvar::new();

/// Không có gì đổi thì `Core.await` cũng trả lời sau chừng này.
const LONGEST: Duration = Duration::from_secs(600);

pub fn stir() {
    *lock(&STIRS) += 1;
    STIRRED.notify_all();
}

/// Chỗ cần tới, do một lần bấm widget hay thông báo. Tauri bỏ luôn tin gửi tới một trang chưa nghe, mà trang mất vài giây
/// mới nạp xong, nên tới sớm hơn thì `go` đợi ở đây.
struct Door {
    listening: bool,
    go: Option<Go>,
}

static DOOR: Mutex<Door> = Mutex::new(Door { listening: false, go: None });

/// Trang đã nghe được: đưa chỗ đang đợi, và từ giờ thì báo thẳng cho nó.
pub fn listening() -> Option<Go> {
    let mut door = lock(&DOOR);
    door.listening = true;
    door.go.take()
}

fn answer(dir: &str, ask: &str) -> Result<Reply, Oops> {
    blitz_core::lang::load(include_str!("../../../core/src/en.tsv"));
    let ask: Ask = serde_json::from_str(ask).map_err(|e| Oops(e.to_string()))?;
    let (allowed, lost) = (ask.allowed, ask.lost);
    if ask.fresh > 0 {
        catch_up(Duration::from_millis(ask.fresh));
    }
    let live = lock(&LIVE);
    if let Some(shell) = live.shell.upgrade() {
        drop(live);
        // App đang mở tự giao lại lời nhắc, và trả lời thẻ xong thì đưa luôn danh sách mới cho bên hỏi. Không còn màn nào
        // thì nó không tự giao được, nên bên hỏi giao thay như lúc app đã tắt.
        let answered = ask.card.as_ref().is_some_and(|c| c.tap.is_some());
        let mut reply = serve(&House::Live(shell.clone()), ask)?;
        if phone::is_closed(&shell) {
            reply.bells = phone::cold(&mut shell.home(), allowed, lost)?;
            if let Some(sync) = lock(&shell.sync).as_ref() {
                sync.nudge();
            }
        } else if answered {
            reply.bells = Some(phone::live(&shell, allowed)?);
        }
        reply.keep = peer::nonstop(&shell.home());
        return Ok(reply);
    }
    if let Some(night) = &live.night {
        let mut reply = serve(&House::Night(night.clone()), ask)?;
        reply.bells = phone::cold(&mut peer::Host::home(&**night), allowed, lost)?;
        reply.keep = peer::nonstop(&peer::Host::home(&**night));
        night.sync(|s| s.nudge());
        return Ok(reply);
    }
    let house = House::Cold(Box::new(RefCell::new(open(dir)?)));
    let mut reply = serve(&house, ask)?;
    if let House::Cold(home) = &house {
        reply.bells = phone::cold(&mut home.borrow_mut(), allowed, lost)?;
        reply.keep = peer::nonstop(&home.borrow());
    }
    Ok(reply)
}

fn open(dir: &str) -> Result<Home, Oops> {
    let dir = Path::new(dir);
    Home::open(dir, &dir.join("backups"))
}

/// Đợi nhận nốt những gì máy khác vừa làm, nhiều nhất là `most`. Không đợi khi mất mạng hay chưa ghép máy.
fn catch_up(most: Duration) {
    let live = lock(&LIVE);
    let asked = match (live.shell.upgrade(), &live.night) {
        (Some(shell), _) => lock(&shell.sync).as_ref().map(|s| s.fresh()),
        (None, Some(night)) => night.sync(|s| s.fresh()),
        (None, None) => None,
    };
    drop(live);
    if let Some(asked) = asked {
        let _ = asked.recv_timeout(most);
    }
}

/// Giữ đồng bộ chạy tiếp nếu app không còn tự làm. Trả về có cần giữ nữa không.
fn keep(dir: &str) -> Result<bool, Oops> {
    blitz_core::lang::load(include_str!("../../../core/src/en.tsv"));
    let mut live = lock(&LIVE);
    if let Some(shell) = live.shell.upgrade() {
        return Ok(peer::nonstop(&shell.home()));
    }
    if let Some(night) = &live.night {
        if peer::nonstop(&peer::Host::home(&**night)) {
            return Ok(true);
        }
        if let Some(night) = live.night.take() {
            night.stop();
        }
        return Ok(false);
    }
    let home = open(dir)?;
    if peer::nonstop(&home) {
        live.night = Night::start(home);
    }
    Ok(live.night.is_some())
}

fn text(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(String::from).unwrap_or_default()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_blitzblitz_Core_ask<'a>(mut env: JNIEnv<'a>, _: JObject<'a>, dir: JString<'a>, ask: JString<'a>) -> jstring {
    let (dir, ask) = (text(&mut env, &dir), text(&mut env, &ask));
    // Lỗi lọt ra khỏi đây sẽ làm sập cả app.
    let reply = catch_unwind(AssertUnwindSafe(|| answer(&dir, &ask))).unwrap_or_else(|_| Err(Oops("panic".into())));
    let json = match &reply {
        Ok(reply) => serde_json::to_string(reply).unwrap_or_default(),
        Err(e) => serde_json::json!({ "error": e.0 }).to_string(),
    };
    env.new_string(json).map_or(std::ptr::null_mut(), JString::into_raw)
}

/// Android vừa dựng một màn mới, trang của nó chưa nạp.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_blitzblitz_Core_renew<'a>(_: JNIEnv<'a>, _: JObject<'a>) {
    lock(&DOOR).listening = false;
}

/// Mở app ở đúng chỗ vừa bấm.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_blitzblitz_Core_go<'a>(mut env: JNIEnv<'a>, _: JObject<'a>, to: JString<'a>) {
    let Ok(to) = serde_json::from_str::<Go>(&text(&mut env, &to)) else { return };
    let mut door = lock(&DOOR);
    if !door.listening {
        door.go = Some(to);
        return;
    }
    drop(door);
    let Some(shell) = lock(&LIVE).shell.upgrade() else { return };
    if let Err(e) = window::open(&shell, Some(to)) {
        eprintln!("mở từ widget: {e}");
    }
}

/// Xem [`keep`]. Không mở được dữ liệu thì thôi giữ, lần sau có việc sẽ thử lại.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_blitzblitz_Core_keep<'a>(mut env: JNIEnv<'a>, _: JObject<'a>, dir: JString<'a>) -> jboolean {
    let dir = text(&mut env, &dir);
    let kept = catch_unwind(AssertUnwindSafe(|| keep(&dir))).unwrap_or_else(|_| Err(Oops("panic".into())));
    kept.unwrap_or_else(|e| {
        eprintln!("giữ đồng bộ: {}", e.0);
        false
    }) as jboolean
}

/// Đợi tới khi có gì đổi so với lần `seen`. Chỉ gọi từ một luồng riêng.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_blitzblitz_Core_await<'a>(_: JNIEnv<'a>, _: JObject<'a>, seen: jlong) -> jlong {
    let now = STIRRED.wait_timeout_while(lock(&STIRS), LONGEST, |now| *now == seen);
    *now.unwrap_or_else(|e| e.into_inner()).0
}

/// Đánh thức `await`, để nó thấy là đã tới lúc dừng.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_blitzblitz_Core_stir<'a>(_: JNIEnv<'a>, _: JObject<'a>) {
    stir();
}

/// Thôi giữ đồng bộ. Chờ luồng đồng bộ dừng hẳn, nên không gọi từ luồng giao diện.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_blitzblitz_Core_rest<'a>(_: JNIEnv<'a>, _: JObject<'a>) {
    // Giữ khóa tới khi dừng hẳn: app mở lên đúng lúc này phải đợi dữ liệu đóng xong.
    let mut live = lock(&LIVE);
    if let Some(night) = live.night.take() {
        night.stop();
    }
    drop(live);
    // Có thể vừa có một lượt giữ mới bắt đầu: để nó thấy và mở lại.
    stir();
}

/// Máy vừa có mạng hoặc vừa sáng màn hình: xem kết nối còn sống không.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_blitzblitz_Core_retry<'a>(_: JNIEnv<'a>, _: JObject<'a>) {
    let live = lock(&LIVE);
    if let Some(shell) = live.shell.upgrade() {
        if let Some(sync) = lock(&shell.sync).as_ref() {
            sync.retry();
        }
    } else if let Some(night) = &live.night {
        night.sync(|s| s.retry());
    }
}
