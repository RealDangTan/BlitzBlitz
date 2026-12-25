//! Cửa nối với `Core` trong `Widgets.kt`: một câu hỏi JSON đi vào, một câu trả lời JSON đi ra.

use super::{Ask, House, Reply, serve};
use crate::home::Home;
use crate::{Shell, lock, phone, window};
use blitz_core::wire::{Go, Oops};
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jboolean, jstring};
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::{Mutex, Weak};

/// App đang chạy, nếu có. Ai mở dữ liệu cũng phải giữ khóa này từ trước khi mở, để không bao giờ có hai nơi cùng mở.
pub static LIVE: Mutex<Weak<Shell>> = Mutex::new(Weak::new());

/// Chỗ cần tới khi trang nạp xong, do một lần bấm widget lúc app đang tắt.
static GO: Mutex<Option<Go>> = Mutex::new(None);

pub fn go() -> Option<Go> {
    lock(&GO).take()
}

fn answer(dir: &str, ask: &str) -> Result<Reply, Oops> {
    blitz_core::lang::load(include_str!("../../../core/src/en.tsv"));
    let ask: Ask = serde_json::from_str(ask).map_err(|e| Oops(e.to_string()))?;
    let (allowed, lost) = (ask.allowed, ask.lost);
    let live = lock(&LIVE);
    if let Some(shell) = live.upgrade() {
        drop(live);
        // App đang mở vẫn tự giao lại lời nhắc, nhưng cửa sổ chính có thể đã bị Android hủy. Nên trả lời thẻ xong thì
        // đưa luôn danh sách mới cho bên hỏi.
        let answered = ask.card.as_ref().is_some_and(|c| c.tap.is_some());
        let mut reply = serve(&House::Live(shell.clone()), ask)?;
        if answered {
            reply.bells = Some(phone::live(&shell, allowed)?);
        }
        return Ok(reply);
    }
    let dir = Path::new(dir);
    let house = House::Cold(Box::new(RefCell::new(Home::open(dir, &dir.join("backups"))?)));
    let mut reply = serve(&house, ask)?;
    if let House::Cold(home) = &house {
        reply.bells = phone::cold(&mut home.borrow_mut(), allowed, lost)?;
    }
    Ok(reply)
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

/// Mở app ở đúng chỗ vừa bấm. `ready` là trang đang mở sẵn; chưa thì đợi nó nạp xong rồi tự lấy.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_blitzblitz_Core_go<'a>(mut env: JNIEnv<'a>, _: JObject<'a>, to: JString<'a>, ready: jboolean) {
    let Ok(to) = serde_json::from_str::<Go>(&text(&mut env, &to)) else { return };
    let shell = lock(&LIVE).upgrade().filter(|_| ready != 0);
    match shell {
        Some(shell) => {
            if let Err(e) = window::open(&shell, Some(to)) {
                eprintln!("mở từ widget: {e}");
            }
        }
        None => *lock(&GO) = Some(to),
    }
}
