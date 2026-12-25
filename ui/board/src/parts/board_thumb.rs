//! Từ BoardThumb.dc.html của bản vẽ.
use crate::prelude::*;
use crate::thumb::mini;

#[component]
pub fn BoardThumb(
    #[prop(into, optional)] items: Signal<Vec<Thing>>,
) -> impl IntoView {
    let shown = Memo::new(move |_| items.with(|l| mini(l)));
    let empty = calc(move || shown.with(|m| m.empty));
    let view_box = calc(move || shown.with(|m| m.view.clone()));
    let under = calc(move || shown.with(|m| m.under.clone()));
    let over = calc(move || shown.with(|m| m.over.clone()));
    let words = calc(move || shown.with(|m| m.words.clone()));
    let pics = calc(move || shown.with(|m| m.pics.clone()));
    view! {
        <div>
            <div data-thumb aria-hidden="true" style="position: relative; width: 100%; aspect-ratio: 16 / 10; overflow: hidden; background: var(--page) radial-gradient(var(--line-3) 1px, transparent 1.1px) 0 0 / 13px 13px">
                <Show when=yes!(empty)>
                    <svg viewBox="0 0 320 200" style="position: absolute; left: 0; top: 0; width: 100%; height: 100%; display: block; fill: var(--paper); stroke: var(--line-2); stroke-width: 2.5; stroke-dasharray: 7 7; stroke-linecap: round">
                        <rect x={"84"} y="62" width="62" height="62" rx="6" transform="rotate(-5 115 93)" />
                        <rect x={"166"} y="76" width="74" height="38" rx="12" />
                    </svg>
                </Show>
                <svg aria-hidden="true" viewBox=at!(view_box) style="position: absolute; left: 0; top: 0; width: 100%; height: 100%; display: block; stroke-linecap: round; stroke-linejoin: round">
                    <Each list=under key=|i, _| i let:s>
                        <path data-hue=at!(s.hue) transform=at!(s.turn) d=at!(s.d) style=at!(s.look) />
                    </Each>
                </svg>
                <Each list=pics key=|i, _| i let:m>
                    <div style=css!("position: absolute; {}", m.at)>
                        <Show when=yes!(m.drawn)>
                            <Pic art=sig!(m.art) height="100%" radius=sig!(m.round) {..} style="height: 100%" />
                        </Show>
                        <Show when=yes!(m.url)>
                            <div style=css!("width: 100%; height: 100%; border-radius: 5px; background: var(--line) url({}) center / cover", m.url) />
                        </Show>
                        <Show when=yes!(m.slot)>
                            <div style="width: 100%; height: 100%; box-sizing: border-box; border: 1.5px dashed #5fdd9d; border-radius: 5px; background: var(--paper)" />
                        </Show>
                    </div>
                </Each>
                <svg aria-hidden="true" viewBox=at!(view_box) style="position: absolute; left: 0; top: 0; width: 100%; height: 100%; display: block; stroke-linecap: round; stroke-linejoin: round">
                    <Each list=over key=|i, _| i let:s>
                        <path data-hue=at!(s.hue) transform=at!(s.turn) d=at!(s.d) style=at!(s.look) />
                    </Each>
                    <Each list=words key=|i, _| i let:t>
                        <text x=at!(t.x) y=at!(t.y) style=at!(t.look)>
                            <tspan>{txt!(t.text)}</tspan>
                        </text>
                    </Each>
                </svg>
            </div>
        </div>
    }
}
