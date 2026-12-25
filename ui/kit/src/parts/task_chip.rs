//! Từ TaskChip.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn TaskChip(
    #[prop(into, default = "Gửi báo giá Company A".into())] title: Signal<String>,
    #[prop(into, default = "high".into())] priority: Signal<&'static str>, // ["none","low","medium","high"]
    #[prop(into, optional)] date: Signal<String>,
    #[prop(into, optional)] done: Signal<bool>,
    #[prop(into, optional)] lifted: Signal<bool>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] on_toggle: On,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let has_date = calc(move || !date.with(String::is_empty) && !done.get());
    let ink = calc(move || if done.get() { "var(--ink-3)" } else { "var(--ink)" });
    let strike = calc(move || if done.get() { "line-through" } else { "none" });
    let look = calc(move || if selected.get() { "background: var(--sky); border-color: #4cc3ff" } else { "" });
    let tap = move |e: ev::MouseEvent| {
        if off_button(&e) {
            on_open.call(e);
        }
    };
    view! {
        <div>
            <div data-grab data-lift=at!(lifted) on:pointerdown=fire!(on_grab) on:click=tap style=css!("width: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 4px solid var(--line); border-radius: 12px; {}; padding: 7px 8px; display: flex; align-items: flex-start; gap: 8px; cursor: pointer", look)>
                <TaskCheck priority=priority done=done size=20.0 on_press=on_toggle />
                <button type="button" on:click=fire!(on_open) style=css!("flex: 1; min-width: 0; padding: 0; border: 0; background: transparent; color: {}; font: 700 14px/1.35 Nunito, sans-serif; text-decoration: {}; text-align: left; text-wrap: pretty; cursor: pointer", ink, strike)>
                    <span>{txt!(title)}</span>
                    <Show when=yes!(has_date)>
                        <span style="display: block; margin-top: 2px; font-size: 13px; font-weight: 800; color: var(--ink-3)">
                            <span>{txt!(date)}</span>
                        </span>
                    </Show>
                </button>
            </div>
        </div>
    }
}
