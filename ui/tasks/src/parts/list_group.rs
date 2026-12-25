//! Từ ListGroup.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ListGroup(
    #[prop(into, default = "Quan trọng".into())] title: Signal<String>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "5".into())] count: Signal<String>,
    #[prop(into, optional)] folded: Signal<bool>,
    #[prop(into, optional)] empty: Signal<bool>,
    #[prop(into, default = t!("Kéo task vào đây").into())] empty_text: Signal<String>,
    #[prop(into, optional)] over: Signal<bool>,
    /// Cầm vào đầu nhóm là dời được cả nhóm.
    #[prop(into, optional)]
    movable: Signal<bool>,
    /// Ngón tay cần nút to hơn chuột.
    #[prop(into, optional)]
    phone: Signal<bool>,
    #[prop(into, optional)] on_fold: On,
    /// Có thì hiện nút cộng, để thêm việc ngay trong nhóm.
    #[prop(into, optional)]
    on_add: On,
    #[prop(into, optional)] on_menu: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let open = calc(move || !folded.get());
    let chevron = calc(move || if open.get() { "chevron-down" } else { "chevron-right" });
    let (has_menu, has_add) = (on_menu.is_set(), on_add.is_set());
    let aria = calc(move || t!("Tùy chọn {}", title.get()));
    let add = calc(move || t!("Thêm task vào {}", title.get()));
    let move_it = calc(move || t!("Kéo để dời {}", title.get()));
    let tap = calc(move || if phone.get() { 44.0 } else { 40.0 });
    let hand = calc(move || if movable.get() { "; padding-left: 4px; cursor: grab" } else { "" });
    let press = calc(move || if movable.get() { "grab" } else { "pointer" });
    let grab = move |e: ev::PointerEvent| {
        if movable.get_untracked() {
            on_grab.call(e);
        }
    };
    let lead = calc(move || if movable.get() { 0 } else { 8 });
    let children = StoredValue::new(children);
    let inside = move || children.with_value(Clone::clone).map(|c| c());
    view! {
        <div>
            <section data-hue=at!(hue) data-over=at!(over) style="width: 100%; border-radius: 18px">
                <div on:pointerdown=grab style=css!("display: flex; align-items: center; gap: 10px; min-height: 48px; color: var(--ink-2){}", hand)>
                    <Show when=yes!(movable)>
                        <Grip label=move_it />
                    </Show>
                    <button type="button" on:click=fire!(on_fold) aria-expanded=at!(open) style=css!("min-width: 0; min-height: 44px; margin: 0; padding: 0 2px 0 {}px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 10px; color: var(--ink); font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; text-align: left; overflow-wrap: anywhere; cursor: {}", lead, press)>
                        <span style="flex: none; width: 30px; height: 30px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 4px solid var(--edge); border-radius: 10px; display: flex; align-items: center; justify-content: center">
                            <Icon icon=chevron size=16.0 fill="none" stroke="var(--hink)" w=3.6 />
                        </span>
                        <span>{txt!(title)}</span>
                    </button>
                    <CountBadge n=count />
                    <span style="flex: 1" />
                    <div style="flex: none; display: flex">
                        <Show when=move || has_add>
                            <IconButton icon="plus" label=add kind="plain" size=tap glyph=20.0 w=3.0 on_press=on_add />
                        </Show>
                        <Show when=move || has_menu>
                            <IconButton icon="ellipsis" label=aria kind="plain" size=tap glyph=22.0 on_press=on_menu />
                        </Show>
                    </div>
                </div>
                <Show when=yes!(open)>
                    <div role="list" style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 18px; padding: 6px">
                        {inside()}
                        <Show when=yes!(empty)>
                            <div style="padding: 12px 14px; color: var(--ink-3)">
                                <span>{txt!(empty_text)}</span>
                            </div>
                        </Show>
                    </div>
                </Show>
            </section>
        </div>
    }
}
