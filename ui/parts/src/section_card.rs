//! Từ SectionCard.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn SectionCard(
    #[prop(into)] title: Signal<String>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] count: Signal<String>,
    #[prop(into, optional)] over: Signal<bool>,
    #[prop(into, optional)] editing: Signal<bool>,
    #[prop(into, optional)] empty: Signal<bool>,
    #[prop(into, default = t!("Kéo task vào đây").into())] empty_text: Signal<String>,
    /// Cầm vào đầu thẻ là dời được cả thẻ.
    #[prop(into, optional)]
    movable: Signal<bool>,
    #[prop(into, optional)] fixed: Signal<bool>,
    /// Ngón tay cần nút to hơn chuột.
    #[prop(into, optional)]
    phone: Signal<bool>,
    /// Cao bằng khung chứa, phần việc tự cuộn.
    #[prop(into, optional)]
    fill: Signal<bool>,
    /// Cao tối đa, như `calc(100vh - 200px)`; phần việc tự cuộn.
    #[prop(into, optional)]
    most: Signal<String>,
    /// Đầu thẻ dính lại cách mép trên bao nhiêu px khi cuộn.
    #[prop(into, default = 12.0.into())]
    stick: Signal<f64>,
    /// Tắt khi thẻ không nằm trong khung cuộn, như bóng của Section đang kéo.
    #[prop(into, default = true.into())]
    sticky: Signal<bool>,
    #[prop(optional)] name_ref: NodeRef<html::Input>,
    /// Có thì hiện nút cộng, để thêm việc ngay trong thẻ.
    #[prop(into, optional)]
    on_add: On,
    #[prop(into, optional)] on_menu: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_name: On<String>,
    #[prop(into, optional)] on_name_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_name_done: On,
    #[prop(into, optional)] on_hue: On<&'static str>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let aria = calc(move || t!("Tùy chọn {}", title.get()));
    let named = calc(move || !editing.get());
    let dots = calc(move || !editing.get() && !fixed.get());
    let plus = calc(move || !editing.get() && on_add.is_set());
    let tools = calc(move || dots.get() || plus.get());
    let add = calc(move || t!("Thêm task vào {}", title.get()));
    let grip = calc(move || movable.get() && !editing.get());
    let move_it = calc(move || t!("Kéo để dời {}", title.get()));
    let head_start = calc(move || if grip.get() { 10 } else { 14 });
    let (tap, high) = (calc(move || if phone.get() { 44 } else { 36 }), calc(move || if phone.get() { 44 } else { 40 }));
    let has_count = calc(move || !editing.get() && !count.get().is_empty());
    let head_end = calc(move || if tools.get() || editing.get() { 4 } else { 12 });
    let hand = calc(move || if movable.get() { "grab" } else { "default" });
    let capped = calc(move || !most.get().is_empty());
    let frame = calc(move || match (capped.get(), fill.get()) {
        (true, _) => format!("max-height: {}; display: flex; flex-direction: column", most.get()),
        (_, true) => "height: 100%; display: flex; flex-direction: column".into(),
        _ => String::new(),
    });
    let stick_look = calc(move || {
        if !sticky.get() || fill.get() || capped.get() {
            return "flex: none".to_owned();
        }
        let bg = if over.get() { "transparent" } else { "var(--page)" };
        format!("position: sticky; top: {}px; z-index: 2; background: {bg}", stick.get())
    });
    let body_look = calc(move || match (capped.get(), fill.get()) {
        // Dùng chuột thì cần thấy thanh cuộn mới biết bên dưới còn việc.
        (true, _) if !phone.get() => "min-height: 0; overflow: hidden auto; scrollbar-width: thin; scrollbar-color: var(--ink-4) transparent",
        (true, _) => "min-height: 0; overflow: hidden auto; scrollbar-width: none",
        (_, true) => "flex: 1; min-height: 0; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--ink-4) transparent",
        _ => "",
    });
    view! {
        <div>
            <section data-hue=at!(hue) data-over=at!(over) style=css!("width: 100%; border-radius: 20px; {}", frame)>
                <div style=at!(stick_look)>
                    <div on:pointerdown=fire!(on_grab) style=css!("min-height: 46px; padding: 0 {}px 0 {}px; border-radius: 18px 18px 0 0; background: var(--face); display: flex; align-items: center; gap: 8px; color: var(--hink); cursor: {}", head_end, head_start, hand)>
                        <Show when=yes!(grip)>
                            <Grip label=move_it />
                        </Show>
                        <Show when=yes!(named)>
                            <h2 style="margin: 0; padding: 6px 0; flex: 1; overflow-wrap: anywhere; min-width: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                <span>{txt!(title)}</span>
                            </h2>
                        </Show>
                        <Show when=yes!(has_count)>
                            <span style="flex: none; min-width: 26px; box-sizing: border-box; padding: 3px 7px; border-radius: 9px; background: var(--ghost-2); font-size: 14px; line-height: 1.2; font-weight: 800; text-align: center">
                                <span>{txt!(count)}</span>
                            </span>
                        </Show>
                        <Show when=yes!(editing)>
                            <input aria-label=t!("Tên section") placeholder=t!("Tên section") node_ref=name_ref prop:value=txt!(title) on:input=fire!(on_name) on:keydown=fire!(on_name_key) style="flex: 1; min-width: 0; height: 34px; box-sizing: border-box; padding: 0 10px; border: 0; border-radius: 10px; outline: 3px solid var(--blue); background: var(--paper); color: var(--ink); font-size: 17px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15" />
                        </Show>
                        <Show when=yes!(tools)>
                            <div style="flex: none; display: flex; margin-left: -4px">
                                <Show when=yes!(plus)>
                                    <button type="button" on:click=fire!(on_add) aria-label=at!(add) title=at!(add) style=css!("width: {}px; height: {}px; padding: 0; background: transparent; border: 0; display: flex; align-items: center; justify-content: center; cursor: pointer", tap, high)>
                                        <Icon icon="plus" size=20.0 fill="none" stroke="var(--hink)" w=3.0 />
                                    </button>
                                </Show>
                                <Show when=yes!(dots)>
                                    <button type="button" on:click=fire!(on_menu) aria-label=at!(aria) title=at!(aria) style=css!("width: {}px; height: {}px; padding: 0; background: transparent; border: 0; display: flex; align-items: center; justify-content: center; cursor: pointer", tap, high)>
                                        <Icon icon="ellipsis" size=22.0 fill="none" stroke="var(--hink)" w=2.4 />
                                    </button>
                                </Show>
                            </div>
                        </Show>
                        <Show when=yes!(editing)>
                            <IconButton icon="check" label=t!("Xong") kind="plain" size=40.0 glyph=22.0 w=3.4 on_press=on_name_done />
                        </Show>
                    </div>
                    <Show when=yes!(editing)>
                        <div style="padding: 12px 16px 2px; background: var(--tint); border: 2px solid var(--light); border-width: 0 2px">
                            <ColorPick hue=hue on_pick=on_hue />
                        </div>
                    </Show>
                </div>
                <div role="list" data-col style=css!("box-sizing: border-box; padding: 10px; display: flex; flex-direction: column; gap: 8px; background: var(--tint); border: 2px solid var(--light); border-top: 0; border-bottom-width: 5px; border-radius: 0 0 20px 20px; {}", body_look)>
                    {children.map(|c| c())}
                    <Show when=yes!(empty)>
                        <div style="padding: 14px 8px; border: 3px dashed var(--light); border-radius: 14px; color: var(--ink-2); text-align: center">
                            <span>{txt!(empty_text)}</span>
                        </div>
                    </Show>
                </div>
            </section>
        </div>
    }
}
