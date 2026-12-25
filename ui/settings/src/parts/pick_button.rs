//! Từ PickButton.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn PickButton(
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] what: Signal<String>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let aria = calc(move || if what.with(String::is_empty) { label.get() } else { format!("{}: {}", what.get(), label.get()) });
    view! {
        <div>
            <button type="button" on:click=fire!(on_press) aria-haspopup="menu" aria-label=at!(aria) style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 14px; min-height: 44px; padding: 0 10px 0 14px; display: flex; align-items: center; gap: 8px; color: var(--ink); font: 800 15px/1.2 Nunito, sans-serif; white-space: nowrap; cursor: pointer">
                <span>{txt!(label)}</span>
                <Icon icon="chevron-down" size=18.0 fill="none" stroke="var(--ink-2)" w=3.0 />
            </button>
        </div>
    }
}
