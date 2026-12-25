//! Từ PriorityFlag.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn PriorityFlag(
    #[prop(into, default = "high".into())] priority: Signal<&'static str>, // ["none","low","medium","high"]
) -> impl IntoView {
    let label = calc(move || match priority.get() {
        "high" => "High",
        "medium" => "Medium",
        "low" => "Low",
        "none" => "None",
        _ => "",
    });
    view! {
        <div>
            <span data-priority=at!(priority) style="display: flex; align-items: center; gap: 4px; color: var(--pr-ink); font-weight: 800; font-size: 13px; line-height: 1.2">
                <Icon icon="flag" size=14.0 fill="var(--pr)" stroke="var(--pr-ink)" w=2.0 />
                <span>{txt!(label)}</span>
            </span>
        </div>
    }
}
