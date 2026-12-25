//! Từ ShopItem.dc.html của bản vẽ, cỡ nhỏ, cho cửa hàng trên đảo. Shop trong Profile dùng `ShopCard`.
use crate::prelude::*;

#[component]
pub fn ShopItem(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] art: Signal<String>,
    #[prop(into)] price: Signal<i64>,
    /// Đang được chọn: món đồ nhấc khỏi kệ.
    #[prop(into, optional)]
    on: Signal<bool>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let say = calc(move || t!("{}, {} xu", title.get(), price.get()));
    let lift = calc(move || if on.get() { -12.0 } else { 0.0 });
    view! {
        <div>
            <button type="button" aria-pressed=at!(on) aria-label=at!(say) on:click=fire!(on_press) style="position: relative; width: 100%; padding: 0; border: 0; background: transparent; display: flex; flex-direction: column; align-items: center; color: var(--ink); font: 800 13px/1.2 Nunito, sans-serif; cursor: pointer">
                <span style=css!("height: 88px; display: flex; align-items: flex-end; justify-content: center; transform: translateY({}px); transition: transform .16s ease", lift)>
                    <ShopArt art=art size=72.0 />
                </span>
                <span aria-hidden="true" style="width: 72px; height: 12px" />
                <span style="margin-top: 5px; min-height: 20px; white-space: nowrap">
                    <span>{txt!(title)}</span>
                </span>
                <span style="margin-top: 5px; display: block">
                    <CoinTag text=calc(move || price.get().to_string()) />
                </span>
                <Show when=yes!(on)>
                    <span aria-hidden="true" style="position: absolute; left: 50%; bottom: -13px; width: 34px; height: 5px; margin-left: -17px; border-radius: 3px; background: var(--blue)" />
                </Show>
            </button>
        </div>
    }
}
