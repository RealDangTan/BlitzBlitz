//! Từ AddLine.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn AddLine(
    #[prop(into, default = t!("Thêm việc cho hôm nay").into())] hint: Signal<String>,
    #[prop(into, optional)] value: Signal<String>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
) -> impl IntoView {
    view! {
        <div>
            <label style="width: 100%; min-height: 44px; box-sizing: border-box; padding: 0 10px; border: 2px dashed var(--line-2); border-radius: 13px; background: var(--paper); display: flex; align-items: center; gap: 9px; cursor: text">
                <Icon icon="plus" size=18.0 fill="none" stroke="var(--ink-2)" w=3.0 />
                <input aria-label=at!(hint) placeholder=at!(hint) node_ref=input_ref prop:value=txt!(value) on:input=fire!(on_text) on:keydown=fire!(on_key) style="flex: 1; min-width: 0; width: 100%; height: 40px; padding: 0; border: 0; outline: 0; background: transparent; font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink)" />
            </label>
        </div>
    }
}
