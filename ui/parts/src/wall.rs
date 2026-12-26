//! Hình nền của màn Tasks: phần nằm sau các cột, danh sách, ma trận và lịch. Chưa có trên bản vẽ.
//!
//! Mỗi mẫu là một lớp màu phủ kín (`back`) và một tranh nằm trên nó. Mọi màu viết hai bản, `light-dark(ngày, đêm)`, nên
//! giao diện tối có luôn cảnh ban đêm của đúng tấm đó. Bản ngày phải sáng và bản đêm phải tối, vì chữ nằm thẳng lên nền.
//! Tranh không có `<defs>` hay id: một mẫu có thể hiện nhiều chỗ cùng lúc.
use crate::prelude::*;
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq)]
pub struct WallArt {
    /// Mã cất trong `Prefs::wall`, đã phát hành thì không đổi.
    pub id: &'static str,
    pub name: &'static str,
    /// Phần `background` của lớp dưới cùng.
    back: &'static str,
    /// 0 là một cảnh vẽ trong khung 1600 × 1000. Khác 0 là một ô vuông cạnh bấy nhiêu, lặp lại cho kín khung đó.
    step: usize,
    svg: &'static str,
}

const fn scene(id: &'static str, name: &'static str, back: &'static str, svg: &'static str) -> WallArt {
    WallArt { id, name, back, step: 0, svg }
}

const fn tile(id: &'static str, name: &'static str, back: &'static str, step: usize, svg: &'static str) -> WallArt {
    WallArt { id, name, back, step, svg }
}

/// Ba mẫu đầu ai cũng dùng được. Sau đó là mẫu tặng ở các Level (`blitz_core::rewards`), rồi mẫu bán ở Shop
/// (`blitz_core::shop::DRESS`), với đúng mã và tên ở hai nơi đó.
pub const WALLS: [WallArt; 25] = [
    tile("cham-nho", vi!("Chấm nhỏ"), "light-dark(#f8f9fe,#141729)", 200, include_str!("art/wall-cham-nho.svg")),
    scene("doi-nang", vi!("Đồi nắng"), "linear-gradient(light-dark(#dff2ff,#0e1534), light-dark(#fffae3,#22305a) 72%)", include_str!("art/wall-doi-nang.svg")),
    scene("may-troi", vi!("Mây trôi"), "linear-gradient(light-dark(#d8eeff,#0d1536), light-dark(#fdf4fd,#2a2f60) 90%)", include_str!("art/wall-may-troi.svg")),
    tile("ca-ro", vi!("Giấy ca rô"), "light-dark(#fbfcff,#141830)", 400, include_str!("art/wall-ca-ro.svg")),
    scene("rung-thong", vi!("Rừng thông"), "linear-gradient(light-dark(#dfeef4,#0c1530), light-dark(#fbfaee,#223a56) 78%)", include_str!("art/wall-rung-thong.svg")),
    scene("pho-len-den", vi!("Phố lên đèn"), "linear-gradient(light-dark(#dcedff,#0b1130), light-dark(#fff0de,#352657) 85%)", include_str!("art/wall-pho-len-den.svg")),
    scene("bien-som", vi!("Biển sớm"), "linear-gradient(light-dark(#ffe3dc,#0d1434), light-dark(#fff3d3,#3c2b58) 62%)", include_str!("art/wall-bien-som.svg")),
    tile("la-nhiet-doi", vi!("Lá nhiệt đới"), "light-dark(#f2f9ee,#12221f)", 400, include_str!("art/wall-la-nhiet-doi.svg")),
    scene("dong-hoa", vi!("Đồng hoa"), "linear-gradient(light-dark(#dff0ff,#0c1534), light-dark(#fff6e6,#2c2c5c) 68%)", include_str!("art/wall-dong-hoa.svg")),
    tile("may-bay-giay", vi!("Máy bay giấy"), "light-dark(#ebf5ff,#121a36)", 400, include_str!("art/wall-may-bay-giay.svg")),
    scene("duoi-nuoc", vi!("Dưới làn nước"), "linear-gradient(light-dark(#ecfaff,#0b2546), light-dark(#bfe6f1,#091730) 100%)", include_str!("art/wall-duoi-nuoc.svg")),
    scene("hoang-hon", vi!("Núi hoàng hôn"), "linear-gradient(light-dark(#ffe2dc,#13123a), light-dark(#fff0cc,#4a2a56) 64%)", include_str!("art/wall-hoang-hon.svg")),
    scene("tram-vu-tru", vi!("Trạm vũ trụ"), "linear-gradient(light-dark(#e9e5ff,#070a1c), light-dark(#fdeef7,#1c1846) 100%)", include_str!("art/wall-tram-vu-tru.svg")),
    scene("mua-roi", vi!("Mưa bên cửa sổ"), "linear-gradient(light-dark(#dbe7f1,#0c1328), light-dark(#eef3f0,#1d2a4a) 86%)", include_str!("art/wall-mua-roi.svg")),
    scene("den-troi", vi!("Đèn trời"), "linear-gradient(light-dark(#ffe5df,#0d1033), light-dark(#fff4d8,#40274f) 70%)", include_str!("art/wall-den-troi.svg")),
    tile("gach-bong", vi!("Gạch bông"), "light-dark(#f9f5eb,#181b2e)", 200, include_str!("art/wall-gach-bong.svg")),
    scene("rung-dom-dom", vi!("Rừng đom đóm"), "linear-gradient(light-dark(#f6fbe9,#0a1a22), light-dark(#dcefd6,#14363c) 90%)", include_str!("art/wall-rung-dom-dom.svg")),
    scene("dai-ngan-ha", vi!("Dải ngân hà"), "linear-gradient(165deg, light-dark(#e4e2ff,#060818), light-dark(#fbe6f6,#1a1546) 58%, light-dark(#fff1dc,#43285a))", include_str!("art/wall-dai-ngan-ha.svg")),
    tile("hoa-cuc", vi!("Cúc trắng"), "light-dark(#e4f4ea,#13242a)", 200, include_str!("art/wall-hoa-cuc.svg")),
    tile("trai-cay", vi!("Trái cây"), "light-dark(#fff8ee,#191a2d)", 400, include_str!("art/wall-trai-cay.svg")),
    tile("meo-ngu", vi!("Mèo ngủ"), "light-dark(#f7f3fb,#171a30)", 400, include_str!("art/wall-meo-ngu.svg")),
    tile("zet", vi!("Zét khắp nơi"), "light-dark(#f4f3ff,#15182c)", 400, include_str!("art/wall-zet.svg")),
    scene("ruong-lua", vi!("Ruộng lúa"), "linear-gradient(light-dark(#dcf0fb,#0b1432), light-dark(#fffbe4,#2a3a62) 56%)", include_str!("art/wall-ruong-lua.svg")),
    scene("vinh-dao", vi!("Vịnh đảo"), "linear-gradient(light-dark(#dcf1f5,#0a1533), light-dark(#fff3e3,#333a6c) 64%)", include_str!("art/wall-vinh-dao.svg")),
    scene("dem-tuyet", vi!("Đêm tuyết"), "linear-gradient(light-dark(#dbeafa,#0a1030), light-dark(#f6f9ff,#2a3264) 72%)", include_str!("art/wall-dem-tuyet.svg")),
];

/// Mẫu mang mã này. `None` là nền trơn, hoặc mẫu mà bản app này chưa có.
pub fn wall_of(id: &str) -> Option<WallArt> {
    WALLS.into_iter().find(|w| w.id == id)
}

impl WallArt {
    /// Ruột của thẻ `<svg>` có khung rộng `wide`, cao `high`.
    fn drawing(&self, wide: usize, high: usize) -> String {
        if self.step == 0 {
            return self.svg.to_owned();
        }
        let mut out = String::new();
        for y in (0..high).step_by(self.step) {
            for x in (0..wide).step_by(self.step) {
                _ = write!(out, r#"<g transform="translate({x} {y})">{}</g>"#, self.svg);
            }
        }
        out
    }
}

/// Lớp nền, phủ kín khung chứa nó và nằm dưới mọi thứ khác trong khung. Khung đó cần `position: relative; isolation: isolate`.
/// Trống hoặc mã lạ thì không vẽ gì.
#[component]
pub fn Wall(
    #[prop(into)] id: Signal<String>,
    /// Phủ thêm một lớp mờ, cho những kiểu xem có chữ nằm thẳng trên nền.
    #[prop(into, optional)]
    soft: Signal<bool>,
    /// Hình mẫu nhỏ: họa tiết lặp thì phóng to lên cho dễ thấy.
    #[prop(optional)]
    small: bool,
) -> impl IntoView {
    let art = Memo::new(move |_| id.with(|id| wall_of(id)));
    let veil = calc(move || if soft.get() { ".5" } else { "0" });
    move || {
        art.get().map(|a| {
            let (wide, high) = if small && a.step > 0 { (800, 500) } else { (1600, 1000) };
            view! {
                <div aria-hidden="true" data-wall style=format!("position: absolute; inset: 0; z-index: -1; overflow: hidden; pointer-events: none; background: {}", a.back)>
                    <svg width="100%" height="100%" viewBox=format!("0 0 {wide} {high}") preserveAspectRatio="xMidYMax slice" style="display: block" inner_html=a.drawing(wide, high) />
                    <div style=css!("position: absolute; inset: 0; background: var(--paper); opacity: {}; transition: opacity .2s ease", veil) />
                </div>
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::rewards::{self, Gift, LAST};
    use blitz_core::shop::DRESS;

    #[test]
    fn every_wall_that_is_given_or_sold_is_drawn_here_under_the_same_name() {
        let gifts = (1..=LAST).flat_map(rewards::gifts).chain(DRESS.into_iter().map(|d| d.0));
        let named: Vec<_> = gifts.filter_map(|g| if let Gift::Wall { code, name } = g { Some((code, name)) } else { None }).collect();
        let locked: Vec<_> = WALLS.iter().skip(3).map(|w| (w.id, w.name)).collect();
        assert_eq!(named, locked);
    }

    #[test]
    fn a_wall_has_a_night_side_and_nothing_that_needs_an_id() {
        for w in WALLS {
            assert!(w.back.contains("light-dark(") && w.svg.contains("light-dark("), "{}", w.id);
            assert!(!w.svg.contains("id=") && !w.svg.contains("url("), "{}", w.id);
        }
    }
}
