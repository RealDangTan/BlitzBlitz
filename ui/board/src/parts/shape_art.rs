//! Hình nhỏ của một mục trong thư viện hình, đúng tỉ lệ của hình thật.
use crate::prelude::*;
use blitz_core::shape;
use kit::parts::icons;

/// Chừa quanh hình cho nửa bề dày của nét.
const ROOM: f64 = 4.0;

#[component]
pub fn ShapeArt(
    #[prop(into, default = "round".into())] look: Signal<&'static str>,
    #[prop(into, default = 56.0.into())] width: Signal<f64>,
    #[prop(into, default = 44.0.into())] height: Signal<f64>,
) -> impl IntoView {
    let shown = move || {
        let look = look.get();
        let (w, h) = (width.get(), height.get());
        let svg = |view_box: String, body: AnyView| view! { <svg aria-hidden="true" width=w height=h viewBox=view_box style="flex: none; display: block; overflow: visible; fill: var(--paper); stroke: var(--ink-2); stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round">{body}</svg> };
        if let Some(icon) = shape::icon(look) {
            let paths = icons::paths(icon).iter().map(|(d, open)| view! { <path d=*d style=open.then_some("fill: none")></path> }).collect_view();
            return svg("-3 -3 30 30".into(), paths.into_any());
        }
        let (full_w, full_h) = shape::size(look);
        let k = ((w - ROOM) / full_w).min((h - ROOM) / full_h);
        let (w, h) = (full_w * k, full_h * k);
        let art = shape::outline(look, w, h, false);
        let half = ROOM / 2.0;
        svg(format!("-{half} -{half} {} {}", w + ROOM, h + ROOM), view! { <path d=art.edge></path><path d=art.lines style="fill: none"></path> }.into_any())
    };
    view! { <div>{shown}</div> }
}
