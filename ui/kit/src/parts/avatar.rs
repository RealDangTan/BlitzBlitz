//! Từ Avatar.dc.html của bản vẽ.
use crate::prelude::*;
use crate::view::{Word, word};

#[component]
pub fn Avatar(
    #[prop(into, default = "meo".into())] who: Signal<String>, // ["meo","cun","gau-truc","ech","tho","canh-cut","nguoi-may","ma"]
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = 96.0.into())] size: Signal<f64>,
    #[prop(into, optional)] photo: Signal<String>,
    #[prop(into, optional)] bare: Signal<bool>,
) -> impl IntoView {
    let has_photo = calc(move || !photo.get().is_empty());
    let frame = calc(move || {
        if bare.get() && !has_photo.get() {
            return String::new();
        }
        let size = size.get();
        let (rim, low) = if size > 200.0 { (6.0, 16.0) } else { (2.0, (size * 0.085).round().max(4.0)) };
        format!(
            "overflow: hidden; background: var(--face); border: {rim}px solid var(--edge); border-bottom-width: {low}px; border-radius: {}px",
            (size * 0.33).round()
        )
    });
    view! {
        <div>
            <span data-avatar data-hue=at!(hue) style=css!("position: relative; flex: none; box-sizing: border-box; width: {}px; height: {}px; {}; display: block", size, size, frame)>
                <Show when=yes!(has_photo)>
                    <img alt="" src=at!(photo) draggable="false" style="position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; display: block" />
                </Show>
                <Show when=move || !has_photo.get()>
                    <svg aria-hidden="true" width="100%" height="100%" viewBox="0 0 100 100" preserveAspectRatio="xMidYMax slice" style="display: block; overflow: visible" inner_html=move || face(&who.get()) />
                </Show>
            </span>
        </div>
    }
}

/// Avatar của người dùng, đủ để vẽ bằng [`Avatar`].
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Face {
    /// Nhân vật có sẵn, xem [`FACES`].
    pub who: String,
    #[serde(deserialize_with = "word")]
    pub hue: Word,
    /// Đường dẫn ảnh của người dùng. Có thì dùng thay nhân vật.
    pub photo: String,
}

impl Default for Face {
    fn default() -> Self {
        Face { who: "meo".into(), hue: "sky", photo: String::new() }
    }
}

/// Hình một khuôn mặt. Tên lạ (từ bản app mới hơn trên máy khác) thì vẽ con mèo.
fn face(who: &str) -> &'static str {
    match who {
        "cun" => include_str!("art/avatar-cun.svg"),
        "gau-truc" => include_str!("art/avatar-gautruc.svg"),
        "ech" => include_str!("art/avatar-ech.svg"),
        "tho" => include_str!("art/avatar-tho.svg"),
        "canh-cut" => include_str!("art/avatar-canhcut.svg"),
        "nguoi-may" => include_str!("art/avatar-nguoimay.svg"),
        "ma" => include_str!("art/avatar-ma.svg"),
        _ => include_str!("art/avatar-meo.svg"),
    }
}
