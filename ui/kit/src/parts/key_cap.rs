//! Từ KeyCap.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn KeyCap(
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    view! {
        <div>
            <kbd style="display: block; min-width: 36px; height: 36px; box-sizing: border-box; padding: 0 10px; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 10px; background: var(--paper); color: var(--ink); font: 800 14px/29px Nunito, sans-serif; text-align: center; white-space: nowrap">
                <span>{txt!(label)}</span>
            </kbd>
        </div>
    }
}
