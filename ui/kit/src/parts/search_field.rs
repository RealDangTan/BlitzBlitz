//! Từ SearchField.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn SearchField(
    #[prop(into, default = t!("Tìm").into())] hint: Signal<String>,
    #[prop(into, optional)] keys: Signal<String>,
    #[prop(into, optional)] value: Signal<String>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
) -> impl IntoView {
    // Phím tắt chỉ nhắc khi ô còn trống và chưa bấm vào.
    let on = RwSignal::new(false);
    let caps = calc(move || keys.with(|k| k.split(' ').filter(|c| !c.is_empty()).map(str::to_owned).collect::<Vec<_>>()));
    let has_keys = calc(move || !caps.get().is_empty() && value.with(String::is_empty) && !on.get());
    let aria = calc(move || Some(caps.get().join("+").replace("Ctrl", "Control")).filter(|a| !a.is_empty()));
    view! {
        <div>
            <label style="width: 100%; height: 46px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 2px solid var(--line); border-radius: 14px; display: flex; align-items: center; gap: 8px; padding: 0 12px">
                <Icon icon="search" size=20.0 fill="none" stroke="var(--ink-3)" w=2.4 />
                <input aria-label=t!("Tìm") prop:value=txt!(value) on:input=fire!(on_text) on:keydown=fire!(on_key) node_ref=input_ref on:focusin=move |_| on.set(true) on:focusout=move |_| on.set(false) aria-keyshortcuts=at!(aria) placeholder=at!(hint) style="flex: 1; min-width: 0; width: 100%; border: 0; outline: 0; background: transparent; font: 700 15px Nunito, sans-serif; color: var(--ink)" />
                <Show when=yes!(has_keys)>
                    <span aria-hidden="true" style="flex: none; margin-right: -3px; display: flex; gap: 4px">
                        <Each list=caps key=|i, _| i let:k>
                            <kbd style="box-sizing: border-box; min-width: 24px; height: 25px; padding: 0 6px; border: 2px solid var(--line); border-bottom: 4px solid var(--line); border-radius: 8px; background: var(--page); display: flex; align-items: center; justify-content: center; color: var(--ink-3); font: 800 13px Nunito, sans-serif; line-height: 1">
                                <span>{txt!(k)}</span>
                            </kbd>
                        </Each>
                    </span>
                </Show>
            </label>
        </div>
    }
}
