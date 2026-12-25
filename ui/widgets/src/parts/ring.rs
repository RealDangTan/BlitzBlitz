//! Từ Ring.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Ring(
    #[prop(into, default = 38.0.into())] value: Signal<f64>,
    #[prop(into, default = 104.0.into())] size: Signal<f64>,
    #[prop(into, default = 12.0.into())] w: Signal<f64>,
    #[prop(into, default = "pink".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "Đã làm 38%".into())] say: Signal<String>,
    children: Children,
) -> impl IntoView {
    let seen = calc(move || if value.get() > 0.0 { 1 } else { 0 });
    view! {
        <div>
            <div role="img" aria-label=at!(say) data-hue=at!(hue) style=css!("position: relative; flex: none; width: {}px; height: {}px", size, size)>
                <svg aria-hidden="true" width="100%" height="100%" viewBox="0 0 100 100" style="display: block; transform: rotate(-90deg)">
                    <circle cx="50" cy="50" r="42" fill="var(--paper)" stroke="var(--light)" stroke-width=at!(w) />
                    <circle cx="50" cy="50" r="42" pathLength="100" fill="none" stroke="var(--edge)" stroke-width=at!(w) stroke-linecap="round" stroke-dasharray=css!("{} 200", value) opacity=at!(seen) style="transition: stroke-dasharray .4s linear" />
                </svg>
                <div style="position: absolute; inset: 0; display: flex; align-items: center; justify-content: center">
                    {children()}
                </div>
            </div>
        </div>
    }
}
