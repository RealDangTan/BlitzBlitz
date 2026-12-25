//! Từ Meter.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Meter(
    #[prop(into)] value: Signal<f64>,
    #[prop(into)] label: Signal<String>,
    #[prop(into, default = 200.0.into())] width: Signal<f64>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] fill: Signal<bool>,
) -> impl IntoView {
    let size = calc(move || if fill.get() { "100%".to_owned() } else { format!("{}px", width.get()) });
    view! {
        <div>
            <div role="progressbar" aria-label=at!(label) aria-valuenow=at!(value) aria-valuemin="0" aria-valuemax="100" data-hue=at!(hue) style=css!("width: {}", size)>
                <div style="height: 16px; box-sizing: border-box; border-radius: 9px; background: var(--line); overflow: hidden">
                    <div style=css!("width: {}%; min-width: 16px; height: 100%; box-sizing: border-box; border-radius: 9px; background: var(--face); border-bottom: 4px solid var(--edge); transition: width .3s ease", value) />
                </div>
            </div>
        </div>
    }
}
