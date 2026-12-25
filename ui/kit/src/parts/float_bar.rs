//! Từ FloatBar.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn FloatBar(
    #[prop(into, default = t!("Công cụ nhanh").into())] label: Signal<String>,
    #[prop(into, default = "none".into())] point: Signal<&'static str>, // ["none","down","up"]
    #[prop(into, default = "left: 40px".into())] tip: Signal<String>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] wide: Signal<f64>,
    children: Children,
) -> impl IntoView {
    let span = calc(move || if wide.get() > 0.0 { format!("{}px", wide.get()) } else { "max-content".to_owned() });
    let flow = calc(move || if phone.get() { "flex-direction: column; align-items: stretch" } else { "align-items: center" });
    let down = calc(move || point.get() == "down");
    let up = calc(move || point.get() == "up");
    view! {
        <div>
            <div role="toolbar" aria-label=at!(label) style=css!("position: relative; width: {}; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 5px solid var(--line-2); border-radius: 18px; padding: 5px 7px; display: flex; {}; gap: 4px; filter: drop-shadow(0 8px 10px rgba(35, 40, 74, .14))", span, flow)>
                {children()}
                <Show when=yes!(down)>
                    <span aria-hidden="true" style=css!("position: absolute; bottom: -14px; {}; width: 0; height: 0; border: 10px solid transparent; border-bottom: 0; border-top-color: var(--line-2)", tip) />
                </Show>
                <Show when=yes!(up)>
                    <span aria-hidden="true" style=css!("position: absolute; top: -11px; {}; width: 0; height: 0; border: 10px solid transparent; border-top: 0; border-bottom-color: var(--line-2)", tip) />
                </Show>
            </div>
        </div>
    }
}
