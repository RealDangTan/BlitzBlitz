//! Từ ShopArt.dc.html của bản vẽ. Bốn hình widget (`dem`, `anh`, `tuan`, `boc`) là của Shop trong Profile, chưa làm.
use crate::prelude::*;

fn picture(art: &str) -> &'static str {
    match art {
        "bui-co" => include_str!("art/shop-art-bui-co.svg"),
        "da-phang" => include_str!("art/shop-art-da-phang.svg"),
        "khom-hoa" => include_str!("art/shop-art-khom-hoa.svg"),
        "dem-rom" => include_str!("art/shop-art-dem-rom.svg"),
        "ghe-go" => include_str!("art/shop-art-ghe-go.svg"),
        "cay-tao" => include_str!("art/shop-art-cay-tao.svg"),
        "thuyen-giay" => include_str!("art/shop-art-thuyen-giay.svg"),
        "tham-da-ngoai" => include_str!("art/shop-art-tham-da-ngoai.svg"),
        _ => "",
    }
}

#[component]
pub fn ShopArt(
    /// Mã món, xem `blitz_core::isle::GOODS`.
    #[prop(into, default = "cay-tao".to_owned().into())]
    art: Signal<String>,
    #[prop(into, default = 96.0.into())] size: Signal<f64>,
) -> impl IntoView {
    view! {
        <div>
            <div aria-hidden="true" style=css!("position: relative; width: {}px; height: {}px", size, size)>
                <svg width="100%" height="100%" viewBox="0 0 96 96" style="display: block; overflow: visible" inner_html=move || art.with(|a| picture(a)) />
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_on_sale_has_a_picture() {
        assert!(blitz_core::isle::GOODS.iter().all(|g| !picture(g.code).is_empty()));
    }
}
