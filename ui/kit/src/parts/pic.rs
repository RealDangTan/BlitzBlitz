//! Từ Pic.dc.html của bản vẽ. Ảnh vẽ sẵn, dùng cho đồ mẫu.
use crate::prelude::*;

#[component]
pub fn Pic(
    #[prop(into, default = "poster".into())] art: Signal<String>,
    #[prop(into, default = "auto".into())] height: Signal<String>,
    #[prop(into, optional)] radius: Signal<f64>,
) -> impl IntoView {
    let drawn = move || {
        let (label, view, more, shapes) = picture(&art.get());
        let mut size = view.split(' ').skip(2);
        let (w, h) = (size.next().unwrap_or("1"), size.next().unwrap_or("1"));
        view! {
            <svg role="img" aria-label=label viewBox=view preserveAspectRatio="xMidYMid slice" style=move || format!("display: block; width: 100%; height: {}; aspect-ratio: {w} / {h}; border-radius: {}px{more}", height.get(), radius.get()) inner_html=shapes />
        }
    };
    view! { <div>{drawn}</div> }
}

/// Lời tả, khung nhìn, kiểu nét và nét vẽ của một ảnh.
fn picture(art: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    match art {
        "demo" => (t!("Video demo prototype trên điện thoại"), "0 0 240 146", "", include_str!("art/pic-demo.svg")),
        "wire" => (t!("Ba khung điện thoại của app đặt bàn"), "0 0 240 176", "", include_str!("art/pic-wire.svg")),
        "tile" => (t!("Hoa văn gạch gốm hình học xanh vàng"), "0 0 240 300", "", include_str!("art/pic-tile.svg")),
        "mountain" => (t!("Tranh núi buổi sớm"), "0 0 240 170", "", include_str!("art/pic-mountain.svg")),
        "logo" => (t!("Bốn phương án logo gốm"), "0 0 240 220", "", include_str!("art/pic-logo.svg")),
        "sea" => (t!("Tranh thuyền buồm trên biển"), "0 0 240 190", "", include_str!("art/pic-sea.svg")),
        "brain" => (t!("Bảng brainstorm với giấy nhớ"), "0 0 240 178", "", include_str!("art/pic-brain.svg")),
        "plant" => (t!("Tranh chậu cây trong góc phòng"), "0 0 240 300", "", include_str!("art/pic-plant.svg")),
        "window" => (t!("Cửa sổ vòm trong quán"), "0 0 116 150", "", include_str!("art/pic-window.svg")),
        "cup" => (t!("Tách cà phê nhìn từ trên"), "0 0 116 96", "", include_str!("art/pic-cup.svg")),
        "pot" => (t!("Chậu cây trong góc"), "0 0 116 140", "", include_str!("art/pic-pot.svg")),
        "lamp" => (t!("Đèn thả ban đêm"), "0 0 116 86", "", include_str!("art/pic-lamp.svg")),
        "desk" => (t!("Góc vẽ có đèn bàn và khung tranh"), "0 0 150 112", "", include_str!("art/pic-desk.svg")),
        "sketch" => (t!("Phác tay màn chọn góc ngồi"), "0 0 190 330", "; fill: none; stroke: #23284a; stroke-width: 3.5; stroke-linecap: round; stroke-linejoin: round", include_str!("art/pic-sketch.svg")),
        _ => (t!("Poster minh họa một tách cà phê trước mặt trời"), "0 0 240 310", "", include_str!("art/pic-poster.svg")),
    }
}
