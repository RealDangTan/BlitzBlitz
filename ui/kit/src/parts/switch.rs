//! Từ Switch.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Switch(
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, optional)] label: Signal<String>,
    #[prop(into, default = "Mở cùng Windows".into())] what: Signal<String>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let high = calc(move || if phone.get() { 44 } else { 36 });
    let edge = calc(move || if on.get() { "#2fb873" } else { "var(--ink-4)" });
    let bg = calc(move || if on.get() { "#5fdd9d" } else { "var(--line)" });
    let x = calc(move || if on.get() { 23 } else { 2 });
    let end = calc(move || if label.with(String::is_empty) { 0 } else { 6 });
    let aria = calc(move || [label.get(), what.get()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(": "));
    view! {
        <div>
            <button type="button" role="switch" aria-checked=at!(on) aria-label=at!(aria) on:click=fire!(on_press) style=css!("min-height: {}px; padding: 0 {}px 0 0; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 10px; color: var(--ink); font: 800 15px/1.2 Nunito, sans-serif; cursor: pointer", high, end)>
                <span style=css!("flex: none; display: block; width: 54px; height: 32px; padding: 2px; box-sizing: border-box; border-radius: 16px; border: 2px solid {}; border-bottom-width: 5px; background: {}; transition: background .16s ease", edge, bg)>
                    <span style=css!("display: block; width: 21px; height: 21px; border-radius: 50%; background: var(--paper); box-shadow: 0 0 0 2px {}; transform: translateX({}px); transition: transform .16s ease", edge, x) />
                </span>
                <Show when=yes!(label)>
                    <span>
                        <span>{txt!(label)}</span>
                    </span>
                </Show>
            </button>
        </div>
    }
}
