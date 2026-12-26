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

/// Tám mẫu đầu ai cũng dùng được. Sau đó là mẫu tặng ở các Level (`blitz_core::rewards`), rồi mẫu bán ở Shop
/// (`blitz_core::shop::DRESS`), với đúng mã và tên ở hai nơi đó.
pub const BANNERS: [BannerArt; 28] = [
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
    art("mua-thu", vi!("Mùa thu"), "#c2602a", include_str!("art/banner-mua-thu.svg")),
    art("sa-mac", vi!("Sa mạc"), "#b86f26", include_str!("art/banner-sa-mac.svg")),
    art("nui-tuyet", vi!("Núi tuyết"), "#8fb4e6", include_str!("art/banner-nui-tuyet.svg")),
    art("khinh-khi-cau", vi!("Khinh khí cầu"), "#1f8a56", include_str!("art/banner-khinh-khi-cau.svg")),
    art("tau-dem", vi!("Chuyến tàu đêm"), "#14183a", include_str!("art/banner-tau-dem.svg")),
    art("vuon-tre", vi!("Vườn tre"), "#2f8246", include_str!("art/banner-vuon-tre.svg")),
    art("lau-dai", vi!("Lâu đài"), "#5546a0", include_str!("art/banner-lau-dai.svg")),
    art("pho-may", vi!("Phố trên mây"), "#8fb8ee", include_str!("art/banner-pho-may.svg")),
    art("cong-vien", vi!("Công viên trò chơi"), "#2f1a60", include_str!("art/banner-cong-vien.svg")),
    art("ca-phe", vi!("Quán cà phê"), "#7a4a2a", include_str!("art/banner-ca-phe.svg")),
    art("ruong-bac-thang", vi!("Ruộng bậc thang"), "#237a45", include_str!("art/banner-ruong-bac-thang.svg")),
    art("thu-vien", vi!("Thư viện"), "#6b3c20", include_str!("art/banner-thu-vien.svg")),
    art("cho-noi", vi!("Chợ nổi"), "#257f8a", include_str!("art/banner-cho-noi.svg")),
    art("trung-thu", vi!("Đêm Trung thu"), "#100c2e", include_str!("art/banner-trung-thu.svg")),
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
    use blitz_core::shop::DRESS;

    #[test]
    fn every_cover_that_is_given_or_sold_is_drawn_here_under_the_same_name() {
        let given: Vec<_> = (1..=LAST).flat_map(rewards::gifts).chain(DRESS.into_iter().map(|d| d.0)).filter_map(|g| if let Gift::Cover { code, name } = g { Some((code, name)) } else { None }).collect();
        let locked: Vec<_> = BANNERS.iter().skip(8).map(|a| (a.id, a.name)).collect();
        assert_eq!(given, locked);
        assert!(BANNERS.iter().all(|a| !a.svg.is_empty()));
    }
}
