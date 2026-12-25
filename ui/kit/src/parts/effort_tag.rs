//! Từ EffortTag.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn EffortTag(
    #[prop(into, default = "1 tiếng".into())] effort: Signal<&'static str>, // ["15 phút","1 tiếng","nửa ngày","cả ngày"]
) -> impl IntoView {
    view! {
        <div>
            <span style="display: flex; align-items: center; gap: 4px; color: var(--ink-3); font-weight: 800; font-size: 13px; line-height: 1.2; white-space: nowrap">
                <Icon icon="clock" size=14.0 fill="none" stroke="var(--ink-3)" w=2.4 />
                <span>{txt!(effort)}</span>
            </span>
        </div>
    }
}
