//! Từ InlineTask.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn InlineTask(
    #[prop(into, optional)] value: Signal<String>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_blur: On<ev::FocusEvent>,
) -> impl IntoView {
    view! {
        <div>
            <div style="width: 100%; box-sizing: border-box; display: flex; align-items: center; gap: 10px; padding: 7px 6px">
                <span aria-hidden="true" style="flex: none; width: 24px; height: 24px; box-sizing: border-box; border: 3px dashed var(--ink-4); border-radius: 8px" />
                <input aria-label=t!("Tên task mới") placeholder=t!("Tên task, rồi Enter") node_ref=input_ref prop:value=txt!(value) on:input=fire!(on_text) on:keydown=fire!(on_key) on:focusout=fire!(on_blur) style="flex: 1; min-width: 0; height: 34px; padding: 0; border: 0; border-bottom: 3px solid var(--blue); outline: 0; background: transparent; color: var(--ink); font: 700 15px Nunito, sans-serif" />
            </div>
        </div>
    }
}
