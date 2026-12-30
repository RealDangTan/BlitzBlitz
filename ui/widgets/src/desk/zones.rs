//! Báo cho phần nền biết chỗ nào là đồ thật. Ngoài những chỗ này, chuột đi xuyên qua xuống app bên dưới.
//!
//! Vùng nào nhận chuột thì mang `class="hit"`; thanh widget thì tính thẳng từ trạng thái, vì lúc đang trượt nó chưa
//! tới chỗ của mình.

use super::state::State;
use crate::prelude::*;
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use web_sys::{Element, ResizeObserver};

type Zones = (Vec<[f64; 4]>, bool);

/// Bắt đầu theo dõi. Trả về hàm nhờ đo lại, cho những lúc hình đổi chỗ mà dữ liệu không đổi.
pub fn watch(s: State) -> impl Fn() + Copy + Send + Sync + 'static {
    let told = StoredValue::new(None::<Zones>);
    let waiting = StoredValue::new(false);
    let watched = StoredValue::new_local(Vec::<Element>::new());
    let eye = StoredValue::new_local(None::<ResizeObserver>);

    let send = move || {
        let Some(root) = s.root.try_get_untracked().flatten() else { return };
        let found = all(&root);
        follow(eye, watched, &found);
        let bar = s.open.get_untracked().then(|| s.bar_zone());
        let zones: Zones = (bar.into_iter().chain(found.iter().filter_map(zone)).collect(), s.held.get_untracked());
        if told.with_value(|t| t.as_ref() == Some(&zones)) {
            return;
        }
        told.set_value(Some(zones.clone()));
        if bridge::is_native() {
            spawn_local(async move {
                let _ = api::hit(&zones.0, zones.1).await;
            });
        }
    };
    // Một khung hình đo một lần. Cửa sổ đang ẩn thì trình duyệt có thể không vẽ khung nào, nên có thêm đồng hồ dự phòng.
    let poke = move || {
        if waiting.try_get_value() != Some(false) {
            return;
        }
        waiting.set_value(true);
        let run = move || {
            if waiting.try_get_value() == Some(true) {
                waiting.set_value(false);
                send();
            }
        };
        request_animation_frame(run);
        set_timeout(run, Duration::from_millis(60));
    };
    let heard = Closure::<dyn Fn()>::new(poke).into_js_value();
    eye.set_value(ResizeObserver::new(heard.unchecked_ref()).ok());
    on_cleanup(move || {
        if let Some(eye) = eye.try_update_value(Option::take).flatten() {
            eye.disconnect();
        }
    });

    Effect::new(move |_| {
        s.stage.track();
        s.open.track();
        s.carry.track();
        s.away.track();
        s.app.drift.track();
        s.held.track();
        s.picked.track();
        s.card.track();
        s.stand.track();
        s.pop.track();
        s.zet.track();
        s.out.track();
        s.nooks.track();
        s.loud.track();
        s.quick.track();
        s.drawn.track();
        s.app.said.track();
        s.app.local.track();
        s.app.with(|_| ());
        poke();
    });
    // Zét đang đi thì vùng của nó đi theo.
    Effect::new(move |_| {
        if s.walk.with(Option::is_some) {
            let beat = set_interval_with_handle(poke, Duration::from_millis(120));
            on_cleanup(move || beat.iter().for_each(IntervalHandle::clear));
        }
        poke();
    });
    poke
}

fn all(root: &Element) -> Vec<Element> {
    let Ok(list) = root.query_selector_all(".hit") else { return Vec::new() };
    (0..list.length()).filter_map(|i| list.get(i)?.dyn_into().ok()).collect()
}

fn zone(el: &Element) -> Option<[f64; 4]> {
    let r = el.get_bounding_client_rect();
    let round = |v: f64| (v * 2.0).round() / 2.0;
    (r.width() > 0.0 && r.height() > 0.0).then(|| [round(r.left()), round(r.top()), round(r.width()), round(r.height())])
}

/// Để mắt tới cỡ của từng khối. Chỉ thêm khối mới, vì theo dõi lại một khối cũ sẽ gọi lại ngay và lặp mãi.
fn follow(eye: StoredValue<Option<ResizeObserver>, LocalStorage>, watched: StoredValue<Vec<Element>, LocalStorage>, now: &[Element]) {
    eye.with_value(|eye| {
        let Some(eye) = eye else { return };
        watched.update_value(|old| {
            old.iter().filter(|e| !now.contains(e)).for_each(|e| eye.unobserve(e));
            now.iter().filter(|e| !old.contains(e)).for_each(|e| eye.observe(e));
            *old = now.to_vec();
        });
    });
}
