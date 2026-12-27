//! Một hình dán: các lớp màu của nó nằm trên viền giấy trắng. Hình lấy từ `blitz_core::stamp`.
use crate::prelude::*;
use blitz_core::stamp::{self, GRID, PAPER};

#[component]
pub fn StampArt(
    #[prop(into, default = "star".into())] look: Signal<&'static str>,
    #[prop(into, default = 64.0.into())] size: Signal<f64>,
) -> impl IntoView {
    let paint = |c: &'static str| if c.is_empty() { "none" } else { c };
    let layers = move || {
        let art = stamp::known(look.get()).art;
        let paper = art.iter().map(|l| view! { <path d=l.d style=format!("fill: none; stroke: #ffffff; stroke-width: {PAPER}")></path> }).collect_view();
        let ink = art.iter().map(|l| view! { <path d=l.d style=format!("fill: {}; stroke: {}; stroke-width: {}", paint(l.fill), paint(l.line), l.wide)></path> }).collect_view();
        (paper, ink)
    };
    view! {
        <div>
            <svg aria-hidden="true" width=at!(size) height=at!(size) viewBox=format!("0 0 {GRID} {GRID}") style="flex: none; display: block; overflow: visible; stroke-linecap: round; stroke-linejoin: round; filter: drop-shadow(0 1.5px 1px rgba(35, 40, 74, .28))">
                {layers}
            </svg>
        </div>
    }
}
