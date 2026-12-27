//! Sticker: vòng chọn trên khay, sticker đang cầm đi theo chuột, và cú dán xuống. Nhấn là dán, giữ lâu thì sticker to
//! dần tới khi thả tay, và cầm tiếp để dán cái nữa.

use super::bench::{Bench, on_ui};
use super::gesture::{Finger, buzz};
use super::ops::changed;
use super::state::{Tool, Wheel};
use crate::prelude::*;
use blitz_core::stamp;
use std::cell::Cell;
use std::collections::HashSet;
use std::f64::consts::TAU;
use std::rc::Rc;

/// Giữ quá chừng này mili giây thì sticker bắt đầu to lên, rồi to hết cỡ sau chừng `GROWS`.
const WAIT: f64 = 220.0;
const GROWS: f64 = 1300.0;
/// Sticker to nhất gấp mấy lần cỡ thường.
const MOST: f64 = 3.0;

/// Cạnh của sticker khi đã giữ tay `held` mili giây.
fn swollen(held: f64) -> f64 {
    near(STAMP * (1.0 + (MOST - 1.0) * ((held - WAIT) / GROWS).clamp(0.0, 1.0)))
}

impl Bench {
    /// Dán sticker đang cầm xuống chỗ này. Còn giữ tay thì nó đi theo tay và to dần.
    pub fn dab(self, f: Finger) {
        self.flush();
        self.wheel.set(Wheel::Shut);
        let at = Rc::new(Cell::new(self.spot(f.x, f.y)));
        let Some(base) = self.made(Tool::Stamp, at.get()) else { return };
        let (id, since) = (base.id.clone(), clock_ms());
        let spot = at.clone();
        let put: Rc<dyn Fn()> = Rc::new(move || {
            let (p, side) = (spot.get(), swollen(clock_ms() - since));
            self.hold(changed(&base, |i| (i.x, i.y, i.w, i.h) = (p.x - side / 2.0, p.y - side / 2.0, side, side)));
        });
        self.aim.set(None);
        self.dabbed.set(id.clone());
        put();
        self.swell(put.clone());
        let go = move |e: &ev::PointerEvent| {
            at.set(self.spot_of(e));
            put();
        };
        self.follow(f, go, move |e, _| {
            self.never_mind("swell");
            self.held.set_value(HashSet::new());
            // Xong cú nảy thì bỏ dấu, để mở lại board không thấy nó nảy lần nữa.
            self.later("dabbed", 700, move || self.dabbed.set(Id::new()));
            if e.type_() == "pointercancel" {
                self.forget(&id);
                return;
            }
            if self.touch {
                buzz();
            }
            self.rehome(|t| t.id == id);
            self.commit([id], vec![], |_, _| {});
        });
    }

    fn swell(self, put: Rc<dyn Fn()>) {
        self.later("swell", 30, move || {
            put();
            self.swell(put);
        });
    }

    /// Chuột đưa qua mặt vẽ khi đang cầm sticker.
    pub fn aim_stamp(self, e: &ev::PointerEvent) {
        let off = e.pointer_type() == "touch" || self.hand.get_untracked() || self.drag.with_value(Option::is_some) || on_ui(e, "");
        let at = (!off).then(|| self.in_view(e.client_x() as f64, e.client_y() as f64));
        if self.aim.get_untracked() != at {
            self.aim.set(at);
        }
    }
}

/// Sticker đang cầm, đi theo chuột và to đúng bằng lúc dán xuống. Ngón tay thì không có gì để theo.
#[component]
pub fn HeldStamp() -> impl IntoView {
    let b = Bench::here();
    let shown = calc(move || b.tool.get() == Tool::Stamp && b.aim.with(Option::is_some));
    let look = calc(move || b.options.with(|o| o.stamp));
    let size = calc(move || STAMP * b.camera.get().zoom / 100.0);
    let place = move || {
        let p = b.aim.get().unwrap_or_default();
        format!("position: absolute; left: {}px; top: {}px; z-index: 4; pointer-events: none; transform: translate(-50%, -50%) rotate(-6deg)", p.x, p.y)
    };
    view! {
        <Show when=yes!(shown)>
            <div aria-hidden="true" style=place>
                <StampArt look=look size=size />
            </div>
        </Show>
    }
}

/// Một sticker trên board. Vừa dán xuống thì nảy lên và bắn ra vài tia.
#[component]
pub fn Placed(#[prop(into)] look: Signal<&'static str>, #[prop(into)] size: Signal<f64>, #[prop(into)] fresh: Signal<bool>) -> impl IntoView {
    let ray = |i: usize| {
        let (sin, cos) = (i as f64 / 10.0 * TAU).sin_cos();
        let ink = ["var(--red)", "#ffd21f", "var(--blue)", "var(--green)", "var(--violet)"][i % 5];
        view! { <path d=format!("M{:.1} {:.1}L{:.1} {:.1}", sin * 32.0, cos * 32.0, sin * 42.0, cos * 42.0) style=format!("stroke: {ink}")></path> }
    };
    view! {
        <div role="img" aria-label=move || t!(stamp::known(look.get()).name) style=move || if fresh.get() { "animation: bz-dab .4s ease" } else { "" }>
            <StampArt look=look size=size />
        </div>
        <Show when=yes!(fresh)>
            <svg aria-hidden="true" viewBox="-50 -50 100 100" style="position: absolute; left: -40%; top: -40%; width: 180%; height: 180%; opacity: 0; pointer-events: none; fill: none; stroke-width: 3.6; stroke-linecap: round; animation: bz-burst .55s ease-out">
                {(0..10).map(ray).collect_view()}
            </svg>
        </Show>
    }
}

// ---- Vòng chọn

/// Bề ngang của vòng chọn ở mỗi dáng.
pub fn wheel_wide(w: Wheel) -> f64 {
    match w {
        Wheel::Shut => 72.0,
        Wheel::Ring => RING,
        Wheel::All => 328.0,
    }
}

const RING: f64 = 240.0;
/// Từ tâm vòng tới tâm mỗi sticker, và cạnh nút của nó.
const REACH: f64 = 82.0;
const SPOT: f64 = 56.0;

const TOUCH: &str = "[data-stamp]{transition:transform .18s cubic-bezier(.3,1.6,.5,1)}[data-stamp]:hover{transform:scale(1.28) rotate(-6deg);z-index:1}[data-stamp]:active{transform:scale(.86)}";
const CARD_LOOK: &str = "box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 6px; box-shadow: 0 14px 34px rgba(35, 40, 74, .18)";
const BARE: &str = "padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer";

/// Vòng chọn đứng ngay trên khay. Chọn xong thì nó thu lại thành một nút có sticker đang cầm.
#[component]
pub fn StampWheel() -> impl IntoView {
    let b = Bench::here();
    view! {
        <style>{TOUCH}</style>
        {move || match b.wheel.get() {
            Wheel::Shut => chip(b).into_any(),
            Wheel::Ring => ring(b).into_any(),
            Wheel::All => sheet(b).into_any(),
        }}
    }
}

fn choice(b: Bench, s: &'static stamp::Stamp, size: f64, place: String) -> impl IntoView {
    let on = calc(move || b.options.with(|o| o.stamp == s.look));
    let press = move |_| {
        b.options.update(|o| o.stamp = s.look);
        b.wheel.set(Wheel::Shut);
        b.stay();
    };
    let halo = move || if on.get() { "var(--sky)" } else { "transparent" };
    view! {
        <button type="button" data-stamp="" aria-label=t!(s.name) title=t!(s.name) aria-pressed=at!(on) on:click=press style=move || format!("{BARE}; width: {SPOT}px; height: {SPOT}px; border-radius: 50%; background: {}; {place}", halo())>
            <StampArt look=s.look size=size />
        </button>
    }
}

fn chip(b: Bench) -> impl IntoView {
    let look = calc(move || b.options.with(|o| o.stamp));
    view! {
        <button type="button" data-stamp="" aria-label=t!("Đổi sticker") title=t!("Đổi sticker") on:click=move |_| b.wheel.set(Wheel::Ring) style="width: 72px; height: 72px; padding: 0; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 50%; display: flex; align-items: center; justify-content: center; cursor: pointer; animation: bz-rise .16s ease">
            <StampArt look=look size=40.0 />
        </button>
    }
}

fn ring(b: Bench) -> impl IntoView {
    let turn = |i: f64| (i / 8.0 * TAU).sin_cos();
    let seams = (0..8).map(|i| {
        let (sin, cos) = turn(i as f64 + 0.5);
        format!("M{:.1} {:.1}L{:.1} {:.1}", sin * 44.0, cos * 44.0, sin * 112.0, cos * 112.0)
    });
    let seams: String = seams.collect();
    let picks = stamp::ALL.iter().take(8).enumerate().map(|(i, s)| {
        let (sin, cos) = turn(i as f64);
        let at = |v: f64| near(RING / 2.0 - 2.0 + v * REACH - SPOT / 2.0);
        choice(b, s, 38.0, format!("position: absolute; left: {}px; top: {}px", at(sin), at(-cos)))
    });
    view! {
        <div role="group" aria-label=t!("Chọn sticker") style=format!("position: relative; width: {RING}px; height: {RING}px; border-radius: 50%; {CARD_LOOK}; animation: bz-wheel .3s cubic-bezier(.3,1.5,.5,1)")>
            <svg aria-hidden="true" viewBox="-118 -118 236 236" style="position: absolute; inset: 0; width: 236px; height: 236px; stroke: var(--line); stroke-width: 2; stroke-linecap: round">
                <path d=seams></path>
            </svg>
            {picks.collect_view()}
            <button type="button" data-stamp="" aria-label=t!("Xem tất cả sticker") title=t!("Xem tất cả sticker") on:click=move |_| b.wheel.set(Wheel::All) style=format!("{BARE}; position: absolute; left: {0}px; top: {0}px; width: 60px; height: 60px; border-radius: 50%; background: var(--sky)", RING / 2.0 - 32.0)>
                <Icon icon="plus" size=26.0 fill="none" stroke="var(--sky-ink)" w=3.2 />
            </button>
        </div>
    }
}

fn sheet(b: Bench) -> impl IntoView {
    let all = stamp::ALL.iter().map(|s| choice(b, s, 36.0, "width: 50px; height: 50px".into())).collect_view();
    view! {
        <div role="group" aria-label=t!("Chọn sticker") style=format!("width: {}px; {CARD_LOOK}; border-radius: 26px; padding: 12px; display: grid; grid-template-columns: repeat(6, 50px); animation: bz-rise .18s ease", wheel_wide(Wheel::All))>
            {all}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_stamp_grows_and_then_stops() {
        assert_eq!((swollen(0.0), swollen(WAIT)), (STAMP, STAMP));
        assert_eq!(swollen(WAIT + GROWS / 2.0), 2.0 * STAMP);
        assert_eq!(swollen(60_000.0), MOST * STAMP);
    }
}
