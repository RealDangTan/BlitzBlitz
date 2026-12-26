//! Từ ShopCard.dc.html của bản vẽ. Một món trong tiệm. Giá nền trắng là đủ Xu; nền nhạt là để dành thêm, không nhắc thiếu
//! ngay trên thẻ.
use crate::prelude::*;
use ::parts::{Coin, ShopArt};
use blitz_core::rules::SALE_OFF;
use blitz_core::shop::Ware;

/// Cỡ của thẻ trên máy tính và trên điện thoại.
struct Fit {
    /// Tâm của vầng sáng, và đường kính của nó.
    cy: u32,
    glow: u32,
    top: u32,
    art: f64,
    shadow: u32,
    name: u32,
    bar: u32,
    price: u32,
    sale: u32,
}

const DESK: Fit = Fit { cy: 84, glow: 168, top: 138, art: 112.0, shadow: 92, name: 21, bar: 42, price: 21, sale: 60 };
const PHONE: Fit = Fit { cy: 66, glow: 128, top: 108, art: 86.0, shadow: 70, name: 18, bar: 36, price: 18, sale: 52 };

#[component]
pub fn ShopCard(
    #[prop(into)] w: Signal<Ware>,
    /// Đủ Xu để mua món này.
    #[prop(into)]
    rich: Signal<bool>,
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(optional)] phone: bool,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let f = if phone { PHONE } else { DESK };
    let (bar, price) = (f.bar, f.price);
    let title = calc(move || t!(w.with(|w| w.good.name)));
    let art = calc(move || w.with(|w| w.good.code).to_owned());
    let hue = calc(move || w.with(|w| w.hue.as_str()));
    let mine = calc(move || w.with(Ware::is_mine));
    let sell = calc(move || !mine.get());
    let tag = calc(move || if mine.get() { t!("Đã có").to_owned() } else { w.with(|w| w.price).to_string() });
    let was = calc(move || w.with(|w| w.sale.then(|| w.good.price.to_string())));
    let count = calc(move || w.with(|w| if w.widget.is_none() && w.have > 0 { t!("Có {}", w.have) } else { String::new() }));
    // Widget mà một Level phía trước sẽ tặng: nói ra để người dùng tự chọn mua luôn hay đợi.
    let gift = calc(move || w.with(|w| w.gift.filter(|_| !w.is_mine())).map(|n| t!("Tặng ở Level {n}", n)).unwrap_or_default());
    let kept = calc(move || w.with(|w| w.kept));
    let say = calc(move || match (mine.get(), gift.get()) {
        (true, _) => t!("{}, đã có", title.get()),
        (_, gift) if gift.is_empty() => t!("{}, {} xu", title.get(), tag.get()),
        (_, gift) => t!("{}, {} xu. {gift}", title.get(), tag.get(), gift),
    });
    let (bg, ink) = (
        calc(move || match (mine.get(), rich.get()) {
            (true, _) => "#d6f7e6",
            (_, true) => "#ffffff",
            _ => "rgba(255, 255, 255, .5)",
        }),
        calc(move || if mine.get() { "#07402a" } else { "#4a3500" }),
    );
    let ring = calc(move || if on.get() { "4px solid #ffd21f" } else { "0" });
    let lift = calc(move || if on.get() { -5 } else { 0 });
    view! {
        <div>
            <button type="button" data-hue=at!(hue) aria-pressed=at!(on) aria-label=at!(say) on:click=fire!(on_press)
                style=css!("position: relative; width: 100%; padding: 0; box-sizing: border-box; border: 3px solid #ffffff; border-bottom: 9px solid var(--edge); border-radius: 24px; color-scheme: light; background: var(--face); display: flex; flex-direction: column; align-items: stretch; color: var(--hink); text-align: center; outline: {}; outline-offset: 3px; transform: translateY({}px); transition: transform .16s ease; cursor: pointer", ring, lift)>
                <span aria-hidden="true" style="position: absolute; inset: 0; border-radius: 20px 20px 14px 14px; overflow: hidden">
                    <span style=format!("position: absolute; left: 50%; top: {}px; width: 420px; height: 420px; margin: -210px 0 0 -210px; background: repeating-conic-gradient(rgba(255, 255, 255, .3) 0 10deg, transparent 10deg 30deg); -webkit-mask-image: radial-gradient(closest-side, #000 20%, transparent 78%); mask-image: radial-gradient(closest-side, #000 20%, transparent 78%)", f.cy) />
                    <span style=format!("position: absolute; left: 50%; top: {}px; width: {glow}px; height: {glow}px; margin: -{half}px 0 0 -{half}px; border-radius: 50%; background: radial-gradient(closest-side, #ffffff 0, rgba(255, 255, 255, .75) 45%, transparent 100%)", f.cy, glow = f.glow, half = f.glow / 2) />
                    <Show when=yes!(on)>
                        <span style="position: absolute; left: 0; top: -40px; width: 42px; height: 380px; background: rgba(255, 255, 255, .45); animation: shop-shine 3.2s ease-in-out infinite" />
                    </Show>
                </span>
                <span style=format!("position: relative; height: {}px; display: flex; align-items: flex-end; justify-content: center", f.top)>
                    <span aria-hidden="true" style=format!("position: absolute; bottom: -4px; width: {}px; height: 13px; border-radius: 50%; background: rgba(35, 40, 74, .2)", f.shadow) />
                    <span style="position: relative">
                        <ShopArt art=art size=f.art />
                    </span>
                </span>
                <span style=format!("position: relative; margin: 12px 8px 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {}px; line-height: 1.15; white-space: nowrap; overflow: hidden; text-overflow: ellipsis", f.name)>
                    {txt!(title)}
                </span>
                <span style=css!("position: relative; margin: 7px 9px 9px; height: {bar}px; border-radius: 13px; background: {}; display: flex; align-items: center; justify-content: center; gap: 7px; color: {}; font: 800 {price}px/1 'Baloo 2', Nunito, sans-serif; font-variant-numeric: tabular-nums", bg, ink)>
                    <Show when=yes!(mine)>
                        <Icon icon="check" size=20.0 fill="none" stroke="#07402a" w=3.8 />
                    </Show>
                    <Show when=yes!(sell)>
                        <Coin size=21.0 />
                    </Show>
                    {txt!(tag)}
                    <Show when=yes!(was)>
                        <s style="font: 800 15px/1 Nunito, sans-serif; opacity: .6">{txt!(was)}</s>
                    </Show>
                </span>
                <Show when=yes!(count)>
                    <span style="position: absolute; left: 8px; top: 8px; height: 28px; padding: 0 10px; border-radius: 9px; background: #23284a; display: flex; align-items: center; color: #ffffff; font: 800 14px/1 Nunito, sans-serif">
                        {txt!(count)}
                    </span>
                </Show>
                <Show when=yes!(gift)>
                    // Vắt ngang mép trên của thẻ, để không che hình.
                    <span style="position: absolute; left: 50%; top: -15px; transform: translateX(-50%); height: 26px; padding: 0 10px 0 8px; border-radius: 999px; background: #23284a; display: flex; align-items: center; gap: 5px; color: #ffffff; font: 800 13px/1 Nunito, sans-serif; white-space: nowrap">
                        <Icon icon="gift" size=15.0 fill="none" stroke="#ffd21f" w=2.6 />
                        {txt!(gift)}
                    </span>
                </Show>
                <Show when=yes!(kept)>
                    <span aria-hidden="true" style="position: absolute; left: 8px; top: 8px; width: 32px; height: 32px; border-radius: 10px; background: #23284a; display: flex; align-items: center; justify-content: center">
                        <Icon icon="pin" size=18.0 fill="#ffd21f" stroke="#ffffff" w=2.0 />
                    </span>
                </Show>
                <Show when=yes!(was)>
                    <span aria-hidden="true" style="position: absolute; right: -11px; top: -13px; rotate: 8deg">
                        <SaleTag text=format!("-{SALE_OFF}%") size=f.sale />
                    </span>
                </Show>
            </button>
        </div>
    }
}
