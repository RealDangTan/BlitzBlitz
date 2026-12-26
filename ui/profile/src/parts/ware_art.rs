//! Hình của một món trong Shop, trong một ô vuông. Đồ làm đẹp thì là đúng thứ người dùng sẽ có, còn widget và đồ cho đảo thì
//! là hình vẽ riêng cho tiệm. Chưa có trên bản vẽ.
use crate::prelude::*;
use ::parts::ShopArt;
use blitz_core::rewards::Gift;
use blitz_core::shop;

#[component]
pub fn WareArt(
    /// Mã món.
    #[prop(into)]
    art: Signal<String>,
    size: f64,
) -> impl IntoView {
    move || {
        let (gift, wide, high) = match art.with(|code| shop::thing_of(code)) {
            None | Some(Gift::Widget(_) | Gift::Coins(_)) => return view! { <ShopArt art=art size=size /> }.into_any(),
            Some(gift @ Gift::Look(_)) => (gift, size * 1.14, size * 0.66),
            Some(gift @ (Gift::Wall { .. } | Gift::Cover { .. })) => (gift, size * 1.3, size * 0.8),
            Some(gift) => (gift, size, size * 0.96),
        };
        // Tranh nằm ngang thì rộng hơn ô một chút, tràn đều ra hai bên.
        view! {
            <div style=format!("width: {size}px; height: {size}px; display: flex; align-items: center; justify-content: center")>
                <div style=format!("flex: none; width: {wide}px")>
                    <GiftArt gift=gift high=high />
                </div>
            </div>
        }
        .into_any()
    }
}
