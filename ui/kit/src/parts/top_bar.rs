//! Từ TopBar.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn TopBar(
    #[prop(into, default = "Inbox".into())] title: Signal<String>,
    #[prop(into, optional)] compact: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] flush: Signal<bool>,
    #[prop(into, optional)] on_menu: On,
    #[prop(into, optional)] on_back: On,
    /// Nút "Thu gọn danh sách" của thanh `compact`.
    #[prop(into, optional)] on_fold: On,
    /// Có thì tên là một nút, với mũi tên nhỏ ở cuối.
    #[prop(into, optional)] on_title: On,
    /// Thứ mà nút tên mở ra đang mở.
    #[prop(into, optional)] title_on: Signal<bool>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let small = calc(move || !phone.get() && compact.get());
    let large = calc(move || !phone.get() && !compact.get());
    let back = on_back.is_set();
    let on_lead = if back { on_back } else { on_menu };
    let has_lead = on_lead.is_set();
    let lead_icon = if back { "chevron-left" } else { "menu" };
    let lead_say = if back { t!("Quay lại") } else { t!("Mở danh sách") };
    let inset = calc(move || if has_lead { 4 } else { 16 });
    // Tên dài thì cắt bằng dấu ba chấm, nhưng luôn còn đủ chỗ để nhận ra.
    let least = calc(move || if title.with(String::is_empty) { 0 } else { 96 });
    let rule = calc(move || if flush.get() { "" } else { "border-bottom: 2px solid var(--line)" });
    let pressable = calc(move || on_title.is_set() && !title.with(String::is_empty));
    let hold = calc(move || if pressable.get() { "display: flex" } else { "overflow: hidden; text-overflow: ellipsis; white-space: nowrap" });
    let tint = calc(move || if title_on.get() { "var(--press)" } else { "transparent" });
    let name = move || {
        view! {
            <Show when=move || !pressable.get()>
                <span>{txt!(title)}</span>
            </Show>
            <Show when=yes!(pressable)>
                <button type="button" on:click=fire!(on_title) aria-expanded=at!(title_on) style=css!("min-width: 0; min-height: 44px; margin-left: -8px; padding: 0 6px 0 8px; border: 0; border-radius: 12px; background: {}; color: inherit; font: inherit; text-align: left; display: flex; align-items: center; gap: 4px; cursor: pointer", tint)>
                    <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                        <span>{txt!(title)}</span>
                    </span>
                    <Icon icon="chevron-down" size=18.0 fill="none" stroke="var(--ink-3)" w=3.2 />
                </button>
            </Show>
        }
    };
    let children = StoredValue::new(children);
    let inside = move || children.with_value(Clone::clone).map(|c| c());
    view! {
        <div>
            <div style="width: 100%">
                <Show when=yes!(phone)>
                    <header style=css!("height: 56px; box-sizing: border-box; padding: 0 12px 0 {}px; {}; background: var(--paper); display: flex; align-items: center; gap: 8px", inset, rule)>
                        <Show when=move || has_lead>
                            <IconButton icon=lead_icon label=lead_say kind="plain" size=44.0 glyph=25.0 w=2.6 on_press=on_lead />
                        </Show>
                        <h1 style=css!("margin: 0; flex: 1; min-width: 0; {}; font-size: 23px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.3", hold)>
                            {name()}
                        </h1>
                        {inside()}
                    </header>
                </Show>
                <Show when=yes!(large)>
                    <header style="height: 70px; box-sizing: border-box; padding: 0 16px 0 24px; border-bottom: 2px solid var(--line); display: flex; align-items: center; gap: 12px">
                        <span title=at!(title) style=css!("flex: 1; min-width: {}px; {}; font-size: 26px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.3", least, hold)>
                            {name()}
                        </span>
                        {inside()}
                    </header>
                </Show>
                <Show when=yes!(small)>
                    <header style="height: 62px; box-sizing: border-box; padding: 0 16px; border-bottom: 2px solid var(--line); display: flex; align-items: center; gap: 10px">
                        <IconButton icon="panel-left-close" label=t!("Thu gọn danh sách") kind="plain" size=44.0 glyph=24.0 w=2.6 on_press=on_fold />
                        <span title=at!(title) style=css!("flex: 1; min-width: {}px; {}; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.3", least, hold)>
                            {name()}
                        </span>
                        {inside()}
                    </header>
                </Show>
            </div>
        </div>
    }
}
