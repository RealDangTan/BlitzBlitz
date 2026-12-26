//! Từ Pet.dc.html của bản vẽ, kiểu A. Nét vẽ ở `pet/draw.rs`, nét mặt ở `pet/face.rs`.
//!
//! Con thú nhìn theo con trỏ nếu khung chứa nó đặt hai biến CSS `--gx` và `--gy`, từ -1 tới 1.
//! Màu lạ, hoa văn và chỏm đã vẽ sẵn trong Pet.dc.html, bản nào có ghép đôi thì chép sang.
mod draw;

use crate::prelude::*;
use blitz_core::isle;
use draw::{FRAME, Look, draw};
pub(super) use draw::wear_shape;
pub use draw::{crown, grown};
use std::sync::atomic::{AtomicU32, Ordering};

#[component]
pub fn Pet(
    /// Mã loài, xem `blitz_core::isle::SPECIES`.
    #[prop(into, default = "rua-reu".to_owned().into())]
    sp: Signal<String>,
    #[prop(into, default = "adult".into())] stage: Signal<&'static str>, // ["adult","teen","baby","egg"]
    /// Nét mặt, xem `pet/face.rs`.
    #[prop(into, default = "idle".into())]
    mood: Signal<&'static str>, // ["idle","happy","vui","mung","cuoi","them-an","them-choi","buon-ngu","lam","ngap","ngu","ha-mieng","nhai","no-cang","che","le","lim-dim","suong","doi","liec","quay-lung","ngac-nhien","tron-mat","bi-nhac","giu-nuoc","nhan","phong","lech","nua","nham","lam-viec","mua","lan","vay","chay","bay","hat"]
    /// Dạng lúc lớn: trống, `u`, `lanh`, `em`.
    #[prop(into, optional)]
    form: Signal<String>,
    /// Mã đồ đang đeo.
    #[prop(into, optional)]
    wear: Signal<Vec<String>>,
    /// Đang lấm gì: `vun`, `bun`, `la`, cách nhau bằng dấu cách.
    #[prop(into, optional)]
    mess: Signal<String>,
    /// Chỉ vẽ hai con mắt, cho lúc phòng tối mà nó còn tỉnh.
    #[prop(into, optional)]
    dark: Signal<bool>,
    #[prop(into, optional)] flip: Signal<bool>,
    #[prop(into, default = 160.0.into())] size: Signal<f64>,
) -> impl IntoView {
    // Hai con thú trên cùng một trang phải có hai khung cắt khác tên.
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let frame = FRAME.map(|n| n.to_string()).join(" ");
    let clip = format!("pet{}", COUNT.fetch_add(1, Ordering::Relaxed));
    // Vẽ lại thì hoạt ảnh chạy lại từ đầu, nên chỉ vẽ lại khi con thú thật sự đổi khác.
    let look = Memo::new(move |_| Look { sp: sp.get(), stage: stage.get(), mood: mood.get(), form: form.get(), wear: wear.get(), mess: mess.get(), dark: dark.get() });
    let art = Memo::new(move |_| look.with(|l| draw(l, &clip)));
    let say = calc(move || {
        let name = sp.with(|sp| isle::species(sp).map_or("", |s| t!(s.name)));
        match stage.get() {
            "egg" => t!("Trứng {name}", name),
            "baby" => t!("Con non {name}", name),
            _ => name.to_owned(),
        }
    });
    let turned = calc(move || if flip.get() { "; transform: scaleX(-1)" } else { "" });
    view! {
        <div>
            <svg role="img" aria-label=at!(say) width=at!(size) height=at!(size) viewBox=frame style=css!("display: block; flex: none; overflow: visible{}", turned) inner_html=move || art.get() />
        </div>
    }
}
