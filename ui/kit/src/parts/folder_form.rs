//! Từ FolderForm.dc.html của bản vẽ.
use crate::prelude::*;

/// Nút mang icon của một thư mục. Bấm là mở bảng icon.
#[component]
pub fn IconFold(
    #[prop(into)] icon: Signal<String>,
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] open: Signal<bool>,
    #[prop(into, default = 46.0.into())] tall: Signal<f64>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let turn = calc(move || if open.get() { "rotate(180deg)" } else { "none" });
    view! {
        <button type="button" data-hue=at!(hue) aria-label=t!("Đổi icon") title=t!("Đổi icon") aria-expanded=at!(open) on:click=fire!(on_press) style=css!("flex: none; width: 60px; height: {}px; box-sizing: border-box; padding: 0 0 0 2px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; background: var(--paper); display: flex; align-items: center; justify-content: center; gap: 3px; cursor: pointer", tall)>
            <Icon icon=icon size=24.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
            <span style=css!("transform: {}", turn)>
                <Icon icon="chevron-down" size=14.0 fill="none" stroke="var(--ink-2)" w=3.4 />
            </span>
        </button>
    }
}

#[component]
pub fn FolderForm(
    #[prop(into, optional)] title: Signal<String>,
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = t!("Thêm").into())] save: Signal<String>,
    #[prop(into, default = t!("Tên thư mục").into())] hint: Signal<String>,
    #[prop(into, optional)] bare: Signal<bool>,
    /// Icon đang chọn. Trống thì form này không có phần chọn icon.
    #[prop(into, optional)]
    icon: Signal<String>,
    /// Bảng icon đang mở, ngay dưới ô tên.
    #[prop(into, optional)]
    icons: Signal<bool>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_hue: On<&'static str>,
    #[prop(into, optional)] on_cancel: On,
    #[prop(into, optional)] on_save: On,
    #[prop(into, optional)] on_icon: On,
    /// Bảng icon. Nó nằm ở crate `parts`, nên nơi dùng đưa vào.
    #[prop(optional, into)]
    picker: Option<ViewFn>,
) -> impl IntoView {
    let picker = StoredValue::new(picker);
    let gap = calc(move || if bare.get() { 16 } else { 10 });
    let skin = calc(move || {
        if bare.get() {
            "padding: 0 4px"
        } else {
            "border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 16px; padding: 12px"
        }
    });
    view! {
        <div>
            <div style=css!("width: 100%; box-sizing: border-box; background: var(--paper); {}; display: flex; flex-direction: column; gap: {}px", skin, gap)>
                <div style="display: flex; gap: 8px">
                    <Show when=yes!(icon)>
                        <IconFold icon=icon hue=hue open=icons on_press=on_icon />
                    </Show>
                    <input aria-label=at!(hint) placeholder=at!(hint) node_ref=input_ref prop:value=txt!(title) on:input=fire!(on_text) on:keydown=fire!(on_key) style="flex: 1; min-width: 0; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px Nunito, sans-serif" />
                </div>
                <Show when=yes!(icons)>
                    {picker.get_value().map(|p| p.run())}
                </Show>
                <ColorPick hue=hue on_pick=on_hue />
                <div style="display: flex; justify-content: flex-end; gap: 6px">
                    <Button label=t!("Hủy") kind="plain" on_press=on_cancel />
                    <Button label=save on_press=on_save />
                </div>
            </div>
        </div>
    }
}
