//! Từ Icon.dc.html của bản vẽ.
use super::icons;
use crate::prelude::*;

#[component]
pub fn Icon(
    #[prop(into)] icon: Signal<String>,
    #[prop(into, default = 24.0.into())] size: Signal<f64>,
    /// Màu nền của những hình khép kín.
    #[prop(into, default = "none".into())] fill: Signal<&'static str>,
    #[prop(into, default = "var(--ink)".into())] stroke: Signal<&'static str>,
    /// Độ dày nét.
    #[prop(into, default = 2.4.into())] w: Signal<f64>,
) -> impl IntoView {
    view! {
        <div>
            <svg
                aria-hidden="true"
                data-i=at!(icon)
                width=at!(size)
                height=at!(size)
                viewBox="0 0 24 24"
                style=css!("flex: none; display: block; fill: {}; stroke: {}; stroke-width: {}; stroke-linecap: round; stroke-linejoin: round", fill, stroke, w)
            >
                {move || {
                    let name = icon.get();
                    icons::paths(&name)
                        .iter()
                        .enumerate()
                        .map(|(i, (d, open))| {
                            let look = match (name.as_str(), i) {
                                ("settings", 1) => Some("fill: #ffffff"),
                                ("ellipsis", _) => Some("fill: none; stroke-width: 3"),
                                _ => open.then_some("fill: none"),
                            };
                            view! { <path d=*d pathLength="1" style=look /> }
                        })
                        .collect_view()
                }}
            </svg>
        </div>
    }
}
