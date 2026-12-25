//! Từ BoardCard.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn BoardCard(
    #[prop(into, default = "App đặt bàn cà phê".into())] title: Signal<String>,
    #[prop(into, default = "Còn 1 task".into())] note: Signal<String>,
    #[prop(into, default = "Bộ nhận diện gốm".into())] place: Signal<String>,
    #[prop(into, default = "link".into())] place_icon: Signal<String>, // ["link","folder"]
    #[prop(into, optional)] items: Signal<Vec<Thing>>,
    #[prop(into, optional)] fresh: Signal<bool>,
    #[prop(into, optional)] lifted: Signal<bool>,
    #[prop(into, optional)] menu_open: Signal<bool>,
    /// Đang ở trên cloud, để máy khác cũng thấy.
    #[prop(into, optional)] cloud: Signal<bool>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_menu: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let hover = RwSignal::new(false);
    let hot = calc(move || hover.get() && !lifted.get() && !phone.get());
    let on_phone = move |yes: &'static str, no: &'static str| calc(move || if phone.get() { yes } else { no });
    let size = move |yes: f64, no: f64| calc(move || if phone.get() { yes } else { no });
    let lines = on_phone("display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; overflow-wrap: anywhere", "white-space: nowrap");
    let full = on_phone("height: 100%; ", "");
    let flow = on_phone("flex-direction: column; align-items: flex-start; gap: 2px;", "align-items: center; gap: 12px;");
    let (more_x, more_y, more_big) = (size(0.0, 5.0), size(-2.0, 3.0), size(44.0, 34.0));
    let gap = size(28.0, 30.0);
    let gap_r = calc(move || gap.get() + if cloud.get() { 24.0 } else { 0.0 });
    let cloud_x = size(38.0, 39.0);
    let aria = calc(move || t!("Mở board {}", title.get()));
    let more_aria = calc(move || t!("Tùy chọn {}", title.get()));
    let has_place = calc(move || !place.with(String::is_empty));
    let has_note = calc(move || !note.with(String::is_empty));
    let rise = calc(move || if hot.get() { -3.0 } else { 0.0 });
    let line = calc(move || if hot.get() || menu_open.get() { "var(--line-2)" } else { "var(--line)" });
    let more_bg = calc(move || if menu_open.get() { "var(--press)" } else { "transparent" });
    let entry = calc(move || if fresh.get() { "animation: bz-drop .3s ease" } else { "" });
    let on_more = On::from(move |e: ev::MouseEvent| {
        e.stop_propagation();
        on_menu.call(e);
    });
    view! {
        <div>
            <article data-lift=at!(lifted) on:mouseenter=move |_| hover.set(true) on:mouseleave=move |_| hover.set(false) on:contextmenu=fire!(on_menu) style=css!("width: 100%; {}box-sizing: border-box; background: var(--paper); border: 2px solid {}; border-bottom: 6px solid {}; border-radius: 20px; overflow: hidden; transform: translateY({}px); transition: transform .14s ease; {}", full, line, line, rise, entry)>
                <button type="button" aria-label=at!(aria) on:click=fire!(on_open) style="display: block; width: 100%; padding: 0; border: 0; border-radius: 17px 17px 0 0; outline-offset: -5px; background: transparent; cursor: pointer">
                    <BoardThumb items=items />
                </button>
                <div on:click=fire!(on_open) style="position: relative; padding: 9px 12px 10px 14px; border-top: 2px solid var(--line); cursor: pointer">
                    <h2 title=at!(title) style=css!("margin: 0 {}px 0 0; font: 800 16px/1.35 Nunito, sans-serif; color: var(--ink); {}; overflow: hidden; text-overflow: ellipsis", gap_r, lines)>
                        <span>{txt!(title)}</span>
                    </h2>
                    <div style=css!("margin-top: 2px; min-height: 19px; display: flex; {} font-size: 14px; line-height: 1.35; font-weight: 700; color: var(--ink-3)", flow)>
                        <Show when=yes!(has_note)>
                            <span style="flex: none; display: flex; align-items: center; gap: 4px">
                                <Icon icon="square-check" size=16.0 fill="none" stroke="var(--ink-3)" w=2.4 />
                                <span style="min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                    <span>{txt!(note)}</span>
                                </span>
                            </span>
                        </Show>
                        <Show when=yes!(has_place)>
                            <span style="flex: 0 1 auto; min-width: 0; display: flex; align-items: center; gap: 4px">
                                <Icon icon=place_icon size=16.0 fill="none" stroke="var(--ink-3)" w=2.4 />
                                <span style="min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                    <span>{txt!(place)}</span>
                                </span>
                            </span>
                        </Show>
                    </div>
                    <Show when=yes!(cloud)>
                        <span style=css!("position: absolute; right: {}px; top: 11px", cloud_x)>
                            <CloudMark />
                        </span>
                    </Show>
                    <button type="button" on:click=fire!(on_more) aria-label=at!(more_aria) title=at!(more_aria) aria-haspopup="menu" style=css!("position: absolute; right: {}px; top: {}px; width: {}px; height: {}px; padding: 0; border: 0; border-radius: 10px; background: {}; display: flex; align-items: center; justify-content: center; cursor: pointer", more_x, more_y, more_big, more_big, more_bg)>
                        <Icon icon="ellipsis" size=22.0 fill="none" stroke="var(--ink-2)" w=2.6 />
                    </button>
                </div>
            </article>
        </div>
    }
}
