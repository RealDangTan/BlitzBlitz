//! Từ ShopArt.dc.html của bản vẽ. Hình của mọi món trong Shop, theo mã món.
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
        "widget-week" => include_str!("art/shop-art-widget-week.svg"),
        "widget-dice" => include_str!("art/shop-art-widget-dice.svg"),
        _ => "",
    }
}

/// Khung của một hình widget: một tấm bo góc có viền dưới dày.
#[component]
fn Tile(hue: &'static str, children: Children) -> impl IntoView {
    view! {
        <div data-hue=hue style="position: absolute; inset: 4% 4% 0; box-sizing: border-box; border: 2px solid var(--edge); border-bottom-width: 6px; border-radius: 22%; background: var(--face); overflow: hidden">
            {children()}
        </div>
    }
}

fn drawn(art: &str, size: Signal<f64>) -> AnyView {
    let shapes = picture(art);
    match art {
        "widget-days" => view! {
            <Tile hue="pink">
                <div style="height: 27%; background: var(--edge)" />
                <div style="height: 73%; display: flex; flex-direction: column; align-items: center; justify-content: center; color: #5c0a34">
                    <svg width="74%" height="100%" viewBox="0 0 60 50">
                        <text x="30" y="31" text-anchor="middle" font-family="Baloo 2, Nunito, sans-serif" font-weight="800" font-size="33" fill="#5c0a34">
                            "45"
                        </text>
                        <text x="30" y="45" text-anchor="middle" font-family="Nunito, sans-serif" font-weight="800" font-size="13" fill="#5c0a34">
                            {t!("ngày")}
                        </text>
                    </svg>
                </div>
            </Tile>
        }
        .into_any(),
        "widget-photo" => view! {
            <div style="position: absolute; inset: 2% 9% 0; box-sizing: border-box; padding: 8% 8% 22%; border: 2px solid #c9cfe6; border-bottom-width: 6px; border-radius: 10%; background: #ffffff; rotate: -3deg">
                <div style="height: 100%; border-radius: 7%; overflow: hidden">
                    <Pic art="mountain" height="100%" {..} style="display: block; height: 100%" />
                </div>
            </div>
        }
        .into_any(),
        "widget-week" | "widget-dice" => view! {
            <Tile hue=if art == "widget-week" { "sky" } else { "grape" }>
                <svg width="100%" height="100%" viewBox="0 0 84 84" inner_html=shapes />
            </Tile>
        }
        .into_any(),
        // Widget không có tranh riêng thì dùng chính icon của nó.
        _ if shapes.is_empty() => {
            let kind = blitz_core::shop::WIDGETS.iter().find(|w| w.1.code == art).map(|w| w.0);
            let (icon, hue) = kind.map_or(("package", "sky"), |kind| (kind.look().0, kind.look().1.as_str()));
            view! {
                <Tile hue=hue>
                    <div style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <Icon icon=icon size=calc(move || size.get() * 0.56) fill="#ffffff" stroke="var(--hink)" w=1.8 />
                    </div>
                </Tile>
            }
            .into_any()
        }
        _ => view! { <svg width="100%" height="100%" viewBox="0 0 96 96" style="display: block; overflow: visible" inner_html=shapes /> }.into_any(),
    }
}

#[component]
pub fn ShopArt(
    /// Mã món, xem `blitz_core::shop::wares`.
    #[prop(into, default = "cay-tao".to_owned().into())]
    art: Signal<String>,
    #[prop(into, default = 96.0.into())] size: Signal<f64>,
) -> impl IntoView {
    view! {
        <div>
            <div aria-hidden="true" style=css!("position: relative; width: {}px; height: {}px", size, size)>
                {move || art.with(|a| drawn(a, size))}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_isle_good_has_a_picture() {
        assert!(blitz_core::isle::GOODS.iter().all(|g| !picture(g.code).is_empty()));
    }
}
