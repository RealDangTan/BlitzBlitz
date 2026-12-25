//! Từ DateTag.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn DateTag(
    #[prop(into, default = t!("Hôm nay").into())] date: Signal<String>,
) -> impl IntoView {
    view! {
        <div>
            <span style="display: flex; align-items: center; gap: 4px; color: var(--ink-3); font-weight: 800; font-size: 13px; line-height: 1.2">
                <Icon icon="calendar" size=14.0 fill="none" stroke="var(--ink-3)" w=2.4 />
                <span>{txt!(date)}</span>
            </span>
        </div>
    }
}
