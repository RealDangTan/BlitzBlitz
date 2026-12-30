//! Những việc phần nền thật tự làm mà không ai gọi, giả cho trang mẫu trong trình duyệt: đồng hồ chạy, Pomodoro hết giờ thì
//! sang lượt, các màn hình đang cắm, và cài đặt của máy còn nguyên sau khi nạp lại trang. Không có trong bản phát hành.
//!
//! Đặt trên địa chỉ: `&screens=x,y,rộng,cao;...` là các màn hình khác, `&second` và `&low` là cửa sổ này không phải của màn
//! chính, hoặc nằm dưới các app khác, `&keep` là nhớ cài đặt của máy.

use super::{Fake, clock, json_of, say, search, with};
use blitz_core::act::{self, pomo_over};
use blitz_core::data::Record;
use blitz_core::wire::{DeskInfo, DeskScreen, Event, Local, Oops};
use leptos::prelude::set_interval;
use serde_json::Value;
use std::time::Duration;

const LOCAL: &str = "blitz-local";

fn session() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok()?
}

fn asks(what: &str) -> bool {
    search().split(['?', '&']).any(|part| part == what)
}

/// Bản ghi mà bài thử gieo thêm, như một hòn đảo đã nuôi nhiều ngày:
/// `sessionStorage['blitz-more'] = '[{"kind":"isle","body":{"id":"isle"}}]'`.
pub fn more() -> Vec<Record> {
    let saved = session().and_then(|s| s.get_item("blitz-more").ok()?);
    saved.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

/// Từ đây đồng hồ của phần nền giả theo giờ thật. Gọi một lần, ngay sau khi nạp dữ liệu mẫu.
pub fn run() {
    with(|f| {
        f.live = true;
        let saved = session().filter(|_| asks("keep")).and_then(|s| s.get_item(LOCAL).ok()?);
        if let Some(local) = saved.and_then(|text| serde_json::from_str::<Local>(&text).ok()) {
            f.local = local;
        }
    });
    set_interval(beat, Duration::from_millis(500));
}

/// Một nhịp, như `shell/src/tick.rs`.
fn beat() {
    let over = with(|f| {
        f.ctx.clock = clock().starting_at(f.ledger.data().prefs().day_start);
        let (kind, next) = pomo_over(f.ledger.data(), f.ctx.clock.now)?;
        let (commit, _) = act::run(&mut f.ledger, &mut f.ctx, next).ok()?;
        f.rev += 1;
        Some((kind, Event::Changed { rev: f.rev, touched: commit.touched }))
    });
    if let Some((kind, changed)) = over {
        say(changed);
        say(Event::Pomo(kind));
    }
}

/// Lệnh mà bộ giả thường không có. `None` là không phải việc ở đây.
pub(super) fn call(f: &Fake, command: &str, args: &Value) -> Option<Result<Value, Oops>> {
    match command {
        "set_local" if asks("keep") => {
            if let Some(s) = session() {
                let _ = s.set_item(LOCAL, &args["local"].to_string());
            }
            None
        }
        "desk" if f.live => Some(json_of(desk())),
        _ => None,
    }
}

/// Cả trang là vùng làm việc của một màn hình đặt ở gốc tọa độ.
fn desk() -> DeskInfo {
    let side = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or_default() as i32;
    let (w, h) = web_sys::window().map(|w| (side(w.inner_width()), side(w.inner_height()))).unwrap_or_default();
    let rect = |text: &str| {
        let sides: Vec<i32> = text.split(',').filter_map(|n| n.parse().ok()).collect();
        <[i32; 4]>::try_from(sides).ok().map(DeskScreen::from)
    };
    let query = search();
    let others = query.split(['?', '&']).find_map(|part| part.strip_prefix("screens=")).unwrap_or_default().split(';').filter_map(rect).collect();
    DeskInfo { here: DeskScreen { primary: !asks("second"), ..[0, 0, w, h].into() }, low: asks("low"), others }
}
