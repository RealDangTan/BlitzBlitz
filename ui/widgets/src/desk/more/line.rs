//! D6. Vạch thời gian: một vạch mảnh ở mép trên màn hình, ngắn dần theo lượt đang chạy. Đếm xuôi thì dài dần theo từng 10 phút.
//!
//! Vạch dài hết bề ngang nên không được chắn chuột của app bên dưới. Chỉ có một mẩu ở đầu vạch nhận chuột, để rê vào xem
//! còn bao lâu.

use super::super::Feed;
use super::super::state::State;
use crate::prelude::*;
use blitz_core::PomoKind;

/// Còn chừng này phút thì vạch đổi sang vàng.
const SOON: u16 = 2;
/// Đầu vạch dời chừng này px thì mới đo lại vùng nhận chuột.
const STRIDE: f64 = 8.0;
/// Cửa sổ này cho chuột đi xuyên, nên có khi không nghe được lúc chuột rời đi: chữ tự tắt sau chừng này mili giây.
const TIP: u64 = 2500;

#[component]
pub fn TimeLine() -> impl IntoView {
    let (s, f) = (State::here(), Feed::here());
    let p = f.pomo;
    let flow = s.app.memo(|d, _| d.pomo_now().is_some_and(|p| p.kind == PomoKind::Flow));
    let on = Memo::new(move |_| p.with(|p| p.on));
    let value = calc(move || {
        let gone = p.with(|p| p.value).clamp(0.0, 100.0);
        if flow.get() { gone } else { 100.0 - gone }
    });
    let hue = calc(move || match p.with(|p| (p.mode, p.minutes)) {
        ("rest", _) => "mint",
        (_, left) if left <= SOON && !flow.get() => "yellow",
        _ => "pink",
    });
    let say = calc(move || match p.with(|p| (p.mode, p.minutes)) {
        ("rest", left) => t!("Giờ nghỉ còn {left} phút", left),
        (_, done) if flow.get() => t!("Đang làm được {done} phút", done),
        (_, left) => t!("Lượt tập trung còn {left} phút", left),
    });
    let short = calc(move || {
        let minutes = p.with(|p| p.minutes);
        if flow.get() { t!("Được {minutes} phút", minutes) } else { t!("Còn {minutes} phút", minutes) }
    });

    let tip = RwSignal::new(false);
    let leave = move || {
        s.stop("line-tip");
        tip.set(false);
    };
    let enter = move |_: ev::PointerEvent| {
        tip.set(true);
        s.later("line-tip", TIP, move || {
            tip.try_set(false);
        });
    };
    let grip = Memo::new(move |_| {
        let far = value.get() / 100.0 * s.stage.get().w();
        on.get().then(|| (far / STRIDE).round() as i32)
    });
    Effect::new(move |_| {
        if grip.get().is_none() {
            leave();
        }
        untrack(|| s.redraw());
    });
    view! {
        <Show when=yes!(on)>
            <div style="position: absolute; left: 0; top: 0; width: 100%; height: 7px; z-index: 1; pointer-events: none; animation: bz-fade .3s ease">
                <EdgeBar value=value hue=hue say=say />
                <div class="hit" on:pointerenter=enter on:pointerleave=move |_| leave() style=css!("position: absolute; top: 0; left: clamp(0px, calc({}% - 12px), calc(100% - 24px)); width: 24px; height: 7px; pointer-events: auto", value) />
                <Show when=yes!(tip)>
                    <div style=css!("position: absolute; top: 14px; left: clamp(64px, {}%, calc(100% - 64px)); transform: translateX(-50%); padding: 6px 12px; border-radius: 11px; background: var(--slab); color: #ffffff; font: 800 14px/20px Nunito, sans-serif; white-space: nowrap", value)>
                        <span>{txt!(short)}</span>
                    </div>
                </Show>
            </div>
        </Show>
    }
}
