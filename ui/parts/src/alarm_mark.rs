//! Từ AlarmMark.dc.html của bản vẽ: chuông nhắc giờ trên thẻ, rồi tới số Sub-task cũng có giờ nhắc.
use crate::prelude::*;

#[component]
pub fn AlarmMark(
    /// Chính việc này có đặt giờ nhắc.
    #[prop(into, optional)]
    alarm: Signal<bool>,
    /// Số Sub-task có đặt giờ nhắc.
    #[prop(into, optional)]
    alarms: Signal<usize>,
    #[prop(into, default = "var(--ink-3)".into())] ink: Signal<&'static str>,
) -> impl IntoView {
    let more = calc(move || Some(alarms.get()).filter(|n| *n > 0).map(|n| format!("+{n}")).unwrap_or_default());
    let say = calc(move || match (alarm.get(), alarms.get()) {
        (true, 0) => t!("Có nhắc giờ").to_owned(),
        (true, n) => t!("Có nhắc giờ, và {n} Sub-task có nhắc giờ", n),
        (false, n) => t!("{n} Sub-task có nhắc giờ", n),
    });
    view! {
        <div>
            <span role="img" aria-label=at!(say) title=at!(say) style=css!("display: flex; align-items: center; gap: 2px; color: {}; font-weight: 800; font-size: 13px; line-height: 1.2; white-space: nowrap", ink)>
                <Icon icon="bell" size=14.0 fill="none" stroke=ink w=2.4 />
                <span>{txt!(more)}</span>
            </span>
        </div>
    }
}
