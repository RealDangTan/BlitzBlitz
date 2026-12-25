//! Từ BarLine.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn BarLine() -> impl IntoView {
    view! {
        <div>
            <span aria-hidden="true" style="flex: none; display: block; width: 2px; height: 28px; margin: 0 4px; border-radius: 1px; background: var(--line-2)" />
        </div>
    }
}
