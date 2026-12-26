//! Từ Banner.dc.html của bản vẽ. Ảnh bìa của Main: một mẫu có sẵn, hoặc ảnh của người dùng.
use crate::prelude::*;
use blitz_core::Cover;

/// Một mẫu ảnh bìa có sẵn.
#[derive(Clone, Copy, PartialEq)]
pub struct BannerArt {
    pub id: &'static str,
    pub name: &'static str,
    /// Màu của dải dưới chân.
    foot: &'static str,
    svg: &'static str,
}

const fn art(id: &'static str, name: &'static str, foot: &'static str, svg: &'static str) -> BannerArt {
    BannerArt { id, name, foot, svg }
}

/// Sáu mẫu cuối là quà lên Level: mã, tên và Level nằm ở `blitz_core::rewards`.
pub const BANNERS: [BannerArt; 14] = [
    art("nang", vi!("Nắng"), "#e0a800", include_str!("art/banner-nang.svg")),
    art("doi", vi!("Đồi xanh"), "#1f8a56", include_str!("art/banner-doi.svg")),
    art("bien", vi!("Biển"), "#1a6fb0", include_str!("art/banner-bien.svg")),
    art("dem", vi!("Đêm"), "#101238", include_str!("art/banner-dem.svg")),
    art("gach", vi!("Gạch"), "#c24a27", include_str!("art/banner-gach.svg")),
    art("pho", vi!("Phố"), "#2c1650", include_str!("art/banner-pho.svg")),
    art("giay", vi!("Giấy vẽ"), "#1e9bdb", include_str!("art/banner-giay.svg")),
    art("hoa", vi!("Hoa"), "#e0609a", include_str!("art/banner-hoa.svg")),
    art("cau-vong", vi!("Cầu vồng"), "#1f8a56", include_str!("art/banner-cau-vong.svg")),
    art("rung-nam", vi!("Rừng nấm"), "#0b4f4a", include_str!("art/banner-rung-nam.svg")),
    art("xu-keo", vi!("Xứ kẹo"), "#ff8fc0", include_str!("art/banner-xu-keo.svg")),
    art("day-bien", vi!("Đáy biển"), "#d9a441", include_str!("art/banner-day-bien.svg")),
    art("ngan-ha", vi!("Ngân hà"), "#2a1a6c", include_str!("art/banner-ngan-ha.svg")),
    art("dao-bay", vi!("Đảo bay"), "#f79ab4", include_str!("art/banner-dao-bay.svg")),
];

#[component]
pub fn Banner(#[prop(into, optional)] look: Signal<Cover>, #[prop(into, default = true.into())] edge: Signal<bool>) -> impl IntoView {
    // Ảnh không còn trên máy thì hiện mẫu có sẵn thay cho một khung trống.
    let broken = RwSignal::new(String::new());
    let url = Memo::new(move |_| look.with(|k| photo_url(&k.photo)).filter(|u| broken.with(|b| b != u)).unwrap_or_default());
    // Ảnh vẽ sẵn của dữ liệu mẫu.
    let drawn = calc(move || url.with(|u| Look::drawn(u)).map(|l| l.art).unwrap_or_default());
    let src = calc(move || if drawn.with(String::is_empty) { url.get() } else { String::new() });
    let own = calc(move || !url.with(String::is_empty));
    let art = Memo::new(move |_| look.with(|k| BANNERS.into_iter().find(|a| a.id == k.art)).unwrap_or(BANNERS[0]));
    let y = calc(move || look.with(|k| k.y));
    let foot = calc(move || if own.get() { "#23284a" } else { art.get().foot });
    view! {
        <div>
            <div style="position: relative; width: 100%; height: 100%; overflow: hidden; color-scheme: light; background: #dcf2ff">
                <Show when=move || !own.get()>
                    <svg aria-hidden="true" width="100%" height="100%" viewBox="0 0 1140 170" preserveAspectRatio="xMaxYMax slice" style="display: block" inner_html=move || art.get().svg />
                </Show>
                <Show when=yes!(drawn)>
                    <div style=css!("position: absolute; left: 0; right: 0; top: {}%; transform: translateY(-{}%)", y, y)>
                        <Pic art={drawn} {..} style="display: block" />
                    </div>
                </Show>
                <Show when=yes!(src)>
                    <img alt="" src=at!(src) draggable="false" on:error=move |_| broken.set(src.get_untracked()) style=css!("position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; object-position: 50% {}%", y) />
                </Show>
                <Show when=yes!(edge)>
                    <span aria-hidden="true" style=css!("position: absolute; left: 0; right: 0; bottom: 0; height: 7px; background: {}", foot) />
                </Show>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::rewards::{self, Gift, LAST};

    #[test]
    fn the_covers_of_the_ladder_are_drawn_here_under_the_same_names() {
        let given: Vec<_> = (1..=LAST).flat_map(rewards::gifts).filter_map(|g| if let Gift::Cover { code, name } = g { Some((code, name)) } else { None }).collect();
        let locked: Vec<_> = BANNERS.iter().filter(|a| rewards::cover_level(a.id).is_some()).map(|a| (a.id, a.name)).collect();
        assert_eq!(given, locked);
        assert!(BANNERS.iter().all(|a| !a.svg.is_empty()));
    }
}
