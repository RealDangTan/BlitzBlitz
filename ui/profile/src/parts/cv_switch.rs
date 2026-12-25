//! Từ CvSwitch.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn CvSwitch(
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, optional)] what: Signal<String>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    view! {
        <div>
            <Switch on=on label=t!("Đưa vào CV") what=what on_press=on_press />
        </div>
    }
}
