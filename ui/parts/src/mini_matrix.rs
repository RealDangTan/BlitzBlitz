//! Từ MiniMatrix.dc.html của bản vẽ.
use crate::prelude::*;
use blitz_core::Spot;
use wasm_bindgen::JsCast;

const RISING: [Priority; 4] = [Priority::None, Priority::Low, Priority::Medium, Priority::High];

/// Chỗ đứng trên priority matrix thành Priority và Effort. Mỗi trục có 4 mốc bằng nhau; lên cao là quan trọng hơn,
/// sang phải là tốn effort hơn.
pub fn mark(s: Spot) -> (Priority, Effort) {
    let step = |v: f64| (v * 4.0).floor().clamp(0.0, 3.0) as usize;
    (RISING[3 - step(s.y)], Effort::ALL[step(s.x)])
}

/// Chính giữa ô của một cặp Priority và Effort.
pub fn middle(p: Priority, e: Effort) -> Spot {
    Spot { x: (e as usize as f64 + 0.5) / 4.0, y: (3.5 - p as usize as f64) / 4.0 }
}

#[component]
pub fn MiniMatrix(
    #[prop(into)] priority: Signal<Priority>,
    #[prop(into)] effort: Signal<Effort>,
    /// Chỗ hình tròn đang đứng. Không khớp với Priority và Effort nữa thì bỏ qua.
    #[prop(into, optional)]
    spot: Signal<Option<Spot>>,
    /// Rộng theo khung chứa, thay vì 412 px.
    #[prop(into, optional)]
    fluid: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] on_pick: On<(Priority, Effort, Spot)>,
) -> impl IntoView {
    let moving = RwSignal::new(None::<Spot>);
    let kept = RwSignal::new(None::<Spot>);
    let q = calc(move || {
        let set = (priority.get(), effort.get());
        let fits = |s: &Spot| mark(*s) == set;
        moving
            .get()
            .or_else(|| kept.get().filter(|_| !on_pick.is_set()))
            .or_else(|| spot.get().filter(fits))
            .or_else(|| kept.get().filter(fits))
            .unwrap_or_else(|| middle(set.0, set.1))
    });
    let now = calc(move || mark(q.get()));
    let pick = move |z: Spot| {
        moving.set(None);
        kept.set(Some(z));
        let (p, e) = mark(z);
        on_pick.call((p, e, z));
    };
    let level = calc(move || now.get().0);
    let summary = calc(move || format!("{}, {}", now.get().0.label(), now.get().1.label()));
    let x = calc(move || format!("{}%", 9.0 + q.get().x * 82.0));
    let y = calc(move || format!("{}%", 13.5 + q.get().y * 70.5));
    let glide = calc(move || if moving.get().is_none() { "transition: left .16s ease, top .16s ease" } else { "" });
    let aria = calc(move || t!("Gạt để chọn: {}", summary.get()));
    let shell = calc(move || if phone.get() { "" } else { "background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 14px 16px 14px" });
    let tall = calc(move || if phone.get() { 264 } else { 196 });
    let width = calc(move || if fluid.get() { "100%" } else { "412px" });

    let hold = StoredValue::new(Vec::<WindowListenerHandle>::new());
    let let_go = move || {
        for h in hold.try_update_value(std::mem::take).unwrap_or_default() {
            h.remove();
        }
    };
    on_cleanup(let_go);
    let grab = move |e: ev::PointerEvent| {
        let Some(pad) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).filter(|_| e.button() == 0) else { return };
        let r = pad.get_bounding_client_rect();
        let at = move |e: &ev::PointerEvent| {
            let a = ((e.client_x() as f64 - r.left()) / r.width() * 100.0).clamp(9.0, 91.0);
            let b = ((e.client_y() as f64 - r.top()) / r.height() * 100.0).clamp(13.5, 84.0);
            Spot { x: ((a - 9.0) / 82.0).min(0.9999), y: ((b - 13.5) / 70.5).min(0.9999) }
        };
        let_go();
        moving.set(Some(at(&e)));
        let drag = window_event_listener(ev::pointermove, move |e| {
            e.prevent_default();
            moving.set(Some(at(&e)));
        });
        let drop = window_event_listener(ev::pointerup, move |_| {
            let_go();
            if let Some(z) = moving.get_untracked() {
                pick(z);
            }
        });
        let cancel = window_event_listener(ev::pointercancel, move |_| {
            let_go();
            moving.set(None);
        });
        hold.set_value(vec![drag, drop, cancel]);
    };
    let on_key = move |e: ev::KeyboardEvent| {
        let (dx, dy) = match e.key().as_str() {
            "ArrowLeft" => (-1, 0),
            "ArrowRight" => (1, 0),
            "ArrowUp" => (0, 1),
            "ArrowDown" => (0, -1),
            _ => return,
        };
        e.prevent_default();
        let (p, ef) = now.get_untracked();
        let step = |i: usize, d: i32| (i as i32 + d).clamp(0, 3) as usize;
        pick(middle(RISING[step(p as usize, dy)], Effort::ALL[step(ef as usize, dx)]));
    };
    view! {
        <div>
            <div role="group" aria-label=t!("Mức quan trọng và effort") style=css!("width: {}; box-sizing: border-box; {}; display: flex; flex-direction: column; gap: 8px", width, shell)>
                <div style="display: grid; grid-template-columns: 1fr auto 1fr; align-items: baseline; gap: 10px">
                    <span />
                    <span style="font-size: 13px; line-height: 1.2; font-weight: 800; color: var(--ink-3)">
                        {t!("Quan trọng")}
                    </span>
                    <span aria-live="polite" data-priority=at!(level) style="text-align: right; white-space: nowrap; font-size: 15px; font-weight: 800; color: var(--pr-ink)">
                        <span>{txt!(summary)}</span>
                    </span>
                </div>
                <button type="button" data-cover data-pad data-priority=at!(level) aria-label=at!(aria) on:pointerdown=grab on:keydown=on_key style=css!("position: relative; display: block; width: 100%; height: {}px; padding: 0; box-sizing: border-box; border: 2px solid var(--line); border-radius: 16px; background: var(--soft); overflow: hidden; cursor: grab; touch-action: none", tall)>
                    <span style="position: absolute; background: var(--line-2); border-radius: 2px; pointer-events: none; left: 50%; top: 14px; bottom: 10px; width: 4px; margin-left: -2px" />
                    <span style="position: absolute; background: var(--line-2); border-radius: 2px; pointer-events: none; top: 50%; left: 10px; right: 14px; height: 4px; margin-top: -2px" />
                    <span style="position: absolute; width: 0; height: 0; pointer-events: none; left: 50%; top: 6px; margin-left: -8px; border-left: 8px solid transparent; border-right: 8px solid transparent; border-bottom: 11px solid var(--line-2)" />
                    <span style="position: absolute; width: 0; height: 0; pointer-events: none; top: 50%; right: 6px; margin-top: -8px; border-top: 8px solid transparent; border-bottom: 8px solid transparent; border-left: 11px solid var(--line-2)" />
                    <span data-knob style=css!("position: absolute; left: {}; top: {}; width: 46px; height: 46px; margin: -23px 0 0 -23px; box-sizing: border-box; border-radius: 50%; background: var(--pr); border: 3px solid var(--paper); box-shadow: 0 4px 0 var(--pr-ink), 0 0 0 12px color-mix(in srgb, var(--pr) 18%, transparent); pointer-events: none; {}", x, y, glide) />
                </button>
                <div style="display: flex; justify-content: flex-end">
                    <span style="font-size: 13px; line-height: 1.2; font-weight: 800; color: var(--ink-3)">
                        "Effort"
                    </span>
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_of_a_cell_reads_back_as_that_cell() {
        for p in Priority::ALL {
            for e in Effort::ALL {
                assert_eq!(mark(middle(p, e)), (p, e));
            }
        }
    }

    #[test]
    fn up_is_more_important_and_right_is_more_work() {
        assert_eq!(mark(Spot { x: 0.0, y: 0.0 }), (Priority::High, Effort::Quarter));
        assert_eq!(mark(Spot { x: 1.0, y: 1.0 }), (Priority::None, Effort::FullDay));
    }
}
