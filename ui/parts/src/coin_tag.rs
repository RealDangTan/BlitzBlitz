//! Từ CoinTag.dc.html của bản vẽ. Kiểu `own` không có ở đây: Shop viết chữ "Đã có" ngay trên thẻ của nó.
use crate::prelude::*;

/// Đồng Xu.
#[component]
pub fn Coin(#[prop(into, default = 18.0.into())] size: Signal<f64>) -> impl IntoView {
    view! {
        <svg aria-hidden="true" width=at!(size) height=at!(size) viewBox="0 0 24 24" style="flex: none; display: block">
            <circle cx={"12"} cy="13" r="10" fill="#b98500" />
            <circle cx={"12"} cy="11" r="10" fill="#ffd21f" />
            <circle cx={"12"} cy="11" r="6.6" fill="#ffe98f" />
            <path d={"M13.6 5.8 8.9 12h3l-1.4 4.4L15.300 10h-3.100Z"} fill="#b98500" />
        </svg>
    }
}

#[component]
pub fn CoinTag(
    /// Số xu, hoặc "+17".
    #[prop(into)]
    text: Signal<String>,
    #[prop(into, default = "price".into())] kind: Signal<&'static str>, // ["price","purse"]
) -> impl IntoView {
    let big = calc(move || kind.get() == "purse");
    let say = calc(move || t!("{} xu", text.get()));
    let coin = calc(move || if big.get() { 28.0 } else { 18.0 });
    let shape = calc(move || {
        if big.get() {
            "height: 46px; padding: 0 14px 0 8px; border-bottom-width: 5px; border-radius: 16px; font: 800 19px/1 Nunito, sans-serif"
        } else {
            "height: 32px; padding: 0 9px 0 6px; border-bottom-width: 4px; border-radius: 10px; font: 800 15px/1 Nunito, sans-serif"
        }
    });
    view! {
        <div>
            <span data-hue="yellow" role="img" aria-label=at!(say) style=css!("width: max-content; box-sizing: border-box; border: 2px solid var(--edge); {}; background: var(--paper); display: flex; align-items: center; gap: 5px; color: var(--tink); font-variant-numeric: tabular-nums; white-space: nowrap", shape)>
                <Coin size=coin />
                <span>{txt!(text)}</span>
            </span>
        </div>
    }
}
