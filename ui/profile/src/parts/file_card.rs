//! Từ FileCard.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn FileCard(
    #[prop(into, default = "Poster cà phê".into())] title: Signal<String>,
    #[prop(into, default = "JPG".into())] kind: Signal<String>, // ["JPG","PNG","FIG","MD","MP4","M4A","PDF","SVG","BOARD"]
    #[prop(into, optional)] outside: Signal<String>,
    #[prop(into, optional)] fresh: Signal<bool>,
    #[prop(into, optional)] playing: Signal<bool>,
    /// Hình của file. Không đưa thì vẽ `children`.
    #[prop(into, optional)]
    f: Option<Signal<Look>>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_menu: On,
    #[prop(into, optional)] on_play: On,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let over = RwSignal::new(false);
    let foot = calc(move || if phone.get() { "9px 11px 10px; flex-wrap: wrap; gap: 5px 8px" } else { "11px 14px 12px; gap: 8px" });
    let can_open = on_open.is_set();
    let hot = calc(move || !phone.get() && over.get() && can_open);
    let aria = calc(move || t!("Mở {}", title.get()));
    let rise = calc(move || if hot.get() { -3 } else { 0 });
    let line = calc(move || if hot.get() { "var(--line-2)" } else { "var(--line)" });
    let tip = calc(move || hot.get() && !outside.get().is_empty());
    let flashing = calc(move || if fresh.get() { "animation: bz-drop .3s ease" } else { "" });
    view! {
        <div>
            <article data-file=at!(title) on:mouseenter=move |_| over.set(true) on:mouseleave=move |_| over.set(false) style=css!("position: relative; width: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid {}; border-bottom: 6px solid {}; border-radius: 20px; overflow: hidden; transform: translateY({}px); transition: transform .14s ease; {}", line, line, rise, flashing)>
                <div style="position: relative">
                    {children.map(|c| c())}
                    {f.map(|f| view! { <FileArt f=f playing=playing on_play=on_play /> })}
                    <Show when=yes!(tip)>
                        <span style="position: absolute; left: 10px; bottom: 10px; padding: 7px 11px; border-radius: 11px; background: var(--slab); color: #ffffff; font-size: 14px; line-height: 1.2; font-weight: 800">
                            <span>{txt!(outside)}</span>
                        </span>
                    </Show>
                </div>
                <div style=css!("padding: {}; display: flex; align-items: center; justify-content: space-between; border-top: 2px solid var(--line)", foot)>
                    <h2 style="margin: 0; font: 800 15px/1.3 Nunito, sans-serif; min-width: 0; overflow-wrap: anywhere">
                        <span>{txt!(title)}</span>
                    </h2>
                    <FileTag kind=kind />
                </div>
                <Show when=move || can_open>
                    <button type="button" data-cover aria-label=at!(aria) on:click=fire!(on_open) on:contextmenu=fire!(on_menu) style="position: absolute; inset: 0; z-index: 1; width: 100%; padding: 0; border: 0; border-radius: 17px; outline-offset: -5px; background: transparent; cursor: pointer" />
                </Show>
            </article>
        </div>
    }
}
