//! Những icon của app: tranh để xem trong Cài đặt, Shop và trang Level. Chưa có trên bản vẽ.
//!
//! Icon thật ở Windows và Android là file do `node scripts/icons.mjs` tạo từ đúng những tranh này, nên vẽ thêm hay sửa thì chạy
//! lại lệnh đó. Tranh có hai dòng `<g>`: nền rồi tới hình, trong khung 108 × 108 mà chỉ ô 72 × 72 ở giữa chắc chắn được thấy.
use crate::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub struct IconArt {
    /// Mã cất trong `Local::icon`, đã phát hành thì không đổi. Trống là icon gốc.
    pub id: &'static str,
    pub name: &'static str,
    svg: &'static str,
}

const fn art(id: &'static str, name: &'static str, svg: &'static str) -> IconArt {
    IconArt { id, name, svg }
}

/// Ba icon đầu ai cũng dùng được. Sau đó là icon tặng ở các Level (`blitz_core::rewards`), rồi icon bán ở Shop
/// (`blitz_core::shop::DRESS`), với đúng mã và tên ở hai nơi đó.
pub const APP_ICONS: [IconArt; 20] = [
    art("", vi!("Icon gốc"), include_str!("art/icon-goc.svg")),
    art("dem", vi!("Đêm"), include_str!("art/icon-dem.svg")),
    art("giay", vi!("Giấy trắng"), include_str!("art/icon-giay.svg")),
    art("xanh", vi!("Xanh điện"), include_str!("art/icon-xanh.svg")),
    art("ech", vi!("Ếch con"), include_str!("art/icon-ech.svg")),
    art("song", vi!("Con sóng"), include_str!("art/icon-song.svg")),
    art("muc", vi!("Nét mực"), include_str!("art/icon-muc.svg")),
    art("cau-vong", vi!("Dải cầu vồng"), include_str!("art/icon-cau-vong.svg")),
    art("tuyet", vi!("Ngày tuyết"), include_str!("art/icon-tuyet.svg")),
    art("vu-tru", vi!("Phi hành gia"), include_str!("art/icon-vu-tru.svg")),
    art("neon", vi!("Biển neon"), include_str!("art/icon-neon.svg")),
    art("vang", vi!("Mạ vàng"), include_str!("art/icon-vang.svg")),
    art("kim-cuong", vi!("Kim cương"), include_str!("art/icon-kim-cuong.svg")),
    art("keo", vi!("Tiệm kẹo"), include_str!("art/icon-keo.svg")),
    art("meo", vi!("Mèo mướp"), include_str!("art/icon-meo.svg")),
    art("phu-thuy", vi!("Phù thủy"), include_str!("art/icon-phu-thuy.svg")),
    art("tra-sua", vi!("Trà sữa"), include_str!("art/icon-tra-sua.svg")),
    art("pixel", vi!("Tám bit"), include_str!("art/icon-pixel.svg")),
    art("tet", vi!("Mùng Một"), include_str!("art/icon-tet.svg")),
    art("pho", vi!("Tô phở"), include_str!("art/icon-pho.svg")),
];

/// Icon mang mã này. Mã lạ thì là icon gốc.
pub fn app_icon_of(id: &str) -> IconArt {
    APP_ICONS.into_iter().find(|i| i.id == id).unwrap_or(APP_ICONS[0])
}

/// Câu báo sau khi chọn icon. Android chỉ đổi được lúc người dùng rời app.
pub fn icon_said() -> &'static str {
    if kit::bridge::is_android() { t!("Đã chọn. Rời app là thấy icon mới.") } else { t!("Đã đổi icon app") }
}

/// Một icon, bo góc như ngoài màn hình.
#[component]
pub fn AppIcon(code: &'static str, #[prop(default = 60.0)] size: f64) -> impl IntoView {
    view! {
        <svg aria-hidden="true" width=size height=size viewBox="18 18 72 72" style="flex: none; display: block; border-radius: 28%" inner_html=app_icon_of(code).svg />
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::rewards::{self, Gift, LAST};
    use blitz_core::shop::DRESS;

    #[test]
    fn every_icon_that_is_given_or_sold_is_drawn_here_under_the_same_name() {
        let gifts = (1..=LAST).flat_map(rewards::gifts).chain(DRESS.into_iter().map(|d| d.0));
        let named: Vec<_> = gifts.filter_map(|g| if let Gift::Icon { code, name } = g { Some((code, name)) } else { None }).collect();
        let locked: Vec<_> = APP_ICONS.iter().skip(3).map(|i| (i.id, i.name)).collect();
        assert_eq!(named, locked);
    }

    #[test]
    fn an_icon_has_two_layers_and_nothing_that_needs_an_id() {
        for i in APP_ICONS {
            assert!(i.svg.lines().count() == 2 && i.svg.lines().all(|l| l.starts_with("<g>") && l.ends_with("</g>")), "{}", i.id);
            assert!(!i.svg.contains("id=") && !i.svg.contains("url("), "{}", i.id);
        }
    }
}
