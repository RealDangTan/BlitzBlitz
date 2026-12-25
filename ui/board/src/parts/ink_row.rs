//! Từ InkRow.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn InkRow(
    #[prop(into, default = "#23284a".into())] ink: Signal<String>,
    #[prop(into, optional)] on_pick: On<&'static str>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let fill = calc(move || if phone.get() { "width: 100%; justify-content: space-between" } else { "" });
    view! {
        <div>
            <span role="group" aria-label=t!("Màu mực") style=css!("display: flex; {}", fill)>
                {INKS.map(|(c, _)| view! { <InkDot ink=c on=calc(move || ink.with(|i| i == c)) on_press=move |_| on_pick.call(c) phone=phone /> })}
            </span>
        </div>
    }
}
