//! Từ ZetBubble.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ZetBubble(
    #[prop(into, default = "Kết quả là gì?".into())] title: Signal<String>,
    #[prop(into, default = "Bạn vừa xong “Viết study case đặt bàn”.".into())] text: Signal<String>,
    #[prop(into, default = true.into())] ask: Signal<bool>,
    #[prop(into, default = t!("Một dòng là đủ").into())] hint: Signal<String>,
    #[prop(into, default = t!("Bỏ qua").into())] no: Signal<String>,
    #[prop(into, default = t!("Lưu").into())] yes_label: Signal<String>,
    #[prop(into, default = 44.0.into())] tail: Signal<f64>,
    #[prop(into, optional)] value: Signal<String>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_focus: On<ev::FocusEvent>,
    #[prop(into, optional)] on_no: On,
    #[prop(into, optional)] on_yes: On,
    /// Thêm lựa chọn, nằm giữa câu hỏi và ô chữ.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let has_text = calc(move || !text.with(String::is_empty));
    let has_yes = calc(move || !yes_label.with(String::is_empty));
    view! {
        <div>
            <div role="group" aria-label=t!("Zét") style="position: relative; width: 100%; box-sizing: border-box; background: var(--paper); border: 3px solid #ffd21f; border-radius: 22px; padding: 18px 20px 18px; display: flex; flex-direction: column; gap: 12px">
                <div>
                    <div style="font-size: 21px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                        <span>{txt!(title)}</span>
                    </div>
                    <Show when=yes!(has_text)>
                        <div style="margin-top: 3px; font-size: 15px; line-height: 1.4; font-weight: 700; color: var(--ink-2)">
                            <span>{txt!(text)}</span>
                        </div>
                    </Show>
                </div>
                {children.map(|c| c())}
                <Show when=yes!(ask)>
                    <input aria-label=t!("Kết quả") placeholder=at!(hint) node_ref=input_ref prop:value=txt!(value) on:input=fire!(on_text) on:focusin=fire!(on_focus) on:keydown=fire!(on_key) style="width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px Nunito, sans-serif" />
                </Show>
                <div style="display: flex; justify-content: flex-end; gap: 6px">
                    <Button label=no kind="plain" on_press=on_no />
                    <Show when=yes!(has_yes)>
                        <Button label=yes_label kind="color" hue="yellow" on_press=on_yes />
                    </Show>
                </div>
                <span aria-hidden="true" style=css!("position: absolute; right: {}px; bottom: -13px; width: 20px; height: 20px; box-sizing: border-box; background: var(--paper); border-right: 3px solid #ffd21f; border-bottom: 3px solid #ffd21f; rotate: 45deg", tail) />
            </div>
        </div>
    }
}
