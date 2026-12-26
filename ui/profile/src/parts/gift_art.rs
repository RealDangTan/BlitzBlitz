//! Hình thật của một món quà lên Level: đúng quả trứng, đúng cái mũ, đúng tấm thẻ mà người dùng sẽ có. Mỗi loại dùng lại
//! component mà nơi dùng món đó đang vẽ. Chưa có trên bản vẽ.
use crate::prelude::*;
use ::parts::{AppIcon, Coin, CountFace, CountPaper, ShopArt, Wall};
use ::widgets::parts::{Pet, WearArt};
use blitz_core::rewards::Gift;
use blitz_core::{Cover, CountLook, shop};

/// Màu của tấm thẻ mẫu, để các kiểu đứng cạnh nhau không cùng một màu.
fn look_hue(look: CountLook) -> &'static str {
    match look {
        CountLook::Waves | CountLook::Snow | CountLook::Airmail | CountLook::Cloud => "sky",
        CountLook::Chalk | CountLook::Circuit | CountLook::Melon => "mint",
        CountLook::Night | CountLook::Aurora | CountLook::Holo => "grape",
        CountLook::Neon | CountLook::Wood | CountLook::Glass => "coral",
        CountLook::Gold | CountLook::Comic => "yellow",
        _ => "pink",
    }
}

#[component]
pub fn GiftArt(
    gift: Gift,
    /// Hình cao bấy nhiêu. Thẻ đếm ngày, ảnh bìa và hình nền thì rộng hết chỗ chứa.
    #[prop(default = 84.0)]
    high: f64,
) -> impl IntoView {
    let picture = match gift {
        Gift::Coins(_) => {
            let size = high * 0.66;
            view! { <Coin size=size /> }.into_any()
        }
        Gift::Widget(kind) => {
            let (code, size) = (shop::good(kind).map_or("", |g| g.code).to_owned(), high * 0.92);
            view! { <ShopArt art=code size=size /> }.into_any()
        }
        Gift::Egg(sp) => view! { <Pet sp=sp.to_owned() stage="egg" size=high /> }.into_any(),
        Gift::Wear(code) => {
            let zoom = high / 60.0;
            view! { <WearArt art={code.to_owned()} {..} style=format!("zoom: {zoom:.2}") /> }.into_any()
        }
        Gift::Look(look) => {
            let face = CountFace { parts: vec![(12, t!("ngày" @ "nhiều").to_owned())], look: look.as_str(), ..CountFace::default() };
            let zoom = high / 136.0;
            view! {
                <div style=format!("width: 100%; zoom: {zoom:.2}")>
                    <CountPaper face=face hue=look_hue(look) />
                </div>
            }
            .into_any()
        }
        Gift::Cover { code, .. } => {
            let look = Cover { art: code.into(), ..Cover::default() };
            view! {
                <div style="width: 100%; height: 100%; border-radius: 12px; overflow: hidden">
                    <Banner look={look} {..} style="display: block; height: 100%" />
                </div>
            }
            .into_any()
        }
        Gift::Wall { code, .. } => view! {
            <div style="position: relative; isolation: isolate; width: 100%; height: 100%; box-sizing: border-box; border: 2px solid var(--line-2); border-radius: 12px; overflow: hidden">
                <Wall id=code.to_owned() small=true />
            </div>
        }
        .into_any(),
        Gift::Icon { code, .. } => {
            let size = high * 0.88;
            view! { <AppIcon code=code size=size /> }.into_any()
        }
    };
    view! {
        <div>
            <div aria-hidden="true" style=format!("height: {high}px; display: flex; align-items: center; justify-content: center")>
                {picture}
            </div>
        </div>
    }
}
