//! Từ ColorPick.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ColorPick(
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] on_pick: On<&'static str>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let items = ["yellow", "sky", "coral", "grape", "mint", "pink"];
    let gap = calc(move || if phone.get() { 8 } else { 5 });
    view! {
        <div>
            <div role="group" aria-label=t!("Màu") style=css!("display: flex; gap: {}px", gap)>
                {items
                    .map(|h| view! { <Swatch hue=h on=calc(move || hue.get() == h) on_press=move |_| on_pick.call(h) phone=phone /> })
                    .into_view()}
            </div>
        </div>
    }
}
