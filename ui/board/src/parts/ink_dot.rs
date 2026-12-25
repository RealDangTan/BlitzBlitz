//! Từ InkDot.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn InkDot(
    #[prop(into, default = "#c2331f".into())] ink: Signal<String>,
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let paint = calc(move || crate::thing::pen(&ink.get()).to_owned());
    let label = calc(move || ink.with(|i| ink_name(i)));
    let ring = calc(move || {
        let edge = if ink.with(|i| i == "#ffffff") { "border: 2px solid #8a90b0; " } else { "" };
        let mark = if on.get() { "box-shadow: 0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "" };
        format!("{edge}{mark}")
    });
    let wide = calc(move || if phone.get() { 40.0 } else { 34.0 });
    let high = calc(move || if phone.get() { 44.0 } else { 38.0 });
    view! {
        <div>
            <button type="button" on:click=fire!(on_press) aria-label=at!(label) title=at!(label) aria-pressed=at!(on) style=css!("flex: none; width: {}px; height: {}px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer", wide, high)>
                <span style=css!("width: 24px; height: 24px; box-sizing: border-box; border-radius: 50%; background: {}; {}", paint, ring) />
            </button>
        </div>
    }
}

/// Màu mực để chọn, và tên của chúng.
pub const INKS: [(&str, &str); 6] =
    [("#23284a", vi!("Mực đen")), ("#c2331f", vi!("Đỏ")), ("#2560f0", vi!("Xanh dương")), ("#1f8a56", vi!("Xanh lá")), ("#7a3fd1", vi!("Tím")), ("#d97400", vi!("Cam"))];

fn ink_name(ink: &str) -> &'static str {
    INKS.into_iter().chain([("#ffffff", vi!("Trắng"))]).find(|(c, _)| *c == ink).map_or(t!("Màu"), |(_, name)| t!(name))
}
