//! Từ MediaBar.dc.html của bản vẽ.
use crate::prelude::*;
use wasm_bindgen::JsCast;

#[component]
pub fn MediaBar(
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(into, default = 30.0.into())] part: Signal<f64>,
    #[prop(into, default = "0:14 / 0:48".into())] time: Signal<String>,
    #[prop(into, default = "pink".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] on_play: On,
    /// Phần trăm vừa bấm tới.
    #[prop(into, optional)]
    on_seek: On<f64>,
) -> impl IntoView {
    let seek = move |e: ev::MouseEvent| {
        let Some(bar) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let r = bar.get_bounding_client_rect();
        if r.width() > 0.0 {
            on_seek.call(((e.client_x() as f64 - r.left()) / r.width() * 100.0).clamp(0.0, 100.0));
        }
    };
    view! {
        <div>
            <div style="width: 100%; min-height: 66px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 0 20px 0 10px; display: flex; align-items: center; gap: 14px">
                <PlayButton on=on hue=hue on_press=on_play />
                <button type="button" data-cover aria-label=t!("Tua") on:click=seek style="flex: 1; min-width: 0; height: 40px; padding: 0; border: 0; background: transparent; cursor: pointer">
                    <span data-hue=at!(hue) style="display: block; height: 12px; border-radius: 6px; background: var(--line); overflow: hidden">
                        <span style=css!("display: block; width: {}%; height: 100%; border-radius: 6px; background: var(--edge)", part) />
                    </span>
                </button>
                <span style="flex: none; min-width: 92px; text-align: right; font-size: 15px; font-weight: 800; color: var(--ink-2); font-variant-numeric: tabular-nums">
                    <span>{txt!(time)}</span>
                </span>
            </div>
        </div>
    }
}
