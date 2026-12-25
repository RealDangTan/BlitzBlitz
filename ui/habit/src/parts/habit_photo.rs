//! Từ HabitPhoto.dc.html của bản vẽ.
use crate::prelude::*;
use wasm_bindgen::JsCast;

/// Phần của khung không phải ảnh, theo bề ngang.
const RIM: f64 = 22.0;

#[component]
pub fn HabitPhoto(
    /// `media:<id>` là ảnh của người dùng, cao theo đúng tỉ lệ của nó. Tên khác là ảnh vẽ sẵn, khung luôn 4/3.
    #[prop(into, default = "desk".into())] art: Signal<String>,
    #[prop(into, default = "Góc vẽ mới".into())] title: Signal<String>,
    /// Bề ngang của cả khung.
    #[prop(into, default = 168.0.into())] width: Signal<f64>,
    #[prop(into, default = 4.0.into())] tilt: Signal<f64>,
    #[prop(into, optional)] editing: Signal<bool>,
    /// Bề ngang và bề cao thật của ảnh người dùng, gọi khi ảnh tải xong.
    #[prop(into, optional)] on_size: On<(f64, f64)>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(optional)] input_ref: NodeRef<html::Input>,
) -> impl IntoView {
    let still = calc(move || !editing.get());
    let frame = NodeRef::<html::Figure>::new();
    // Đổi sang ảnh khác thì lại giữ chỗ 4/3 tới khi ảnh đó tải xong.
    let art = Memo::new(move |_| art.get());
    let ready = RwSignal::new(false);
    Effect::new(move |_| {
        art.track();
        ready.set(false);
    });
    let tall = calc(move || if ready.get() { "auto".to_owned() } else { format!("{}px", ((width.get() - RIM) * 109.0 / 146.0).round()) });
    let loaded = move |_| {
        // Ảnh vẽ sẵn là svg, không có cỡ thật.
        let img = frame.get_untracked().and_then(|f| f.query_selector("img").ok().flatten()).and_then(|i| i.dyn_into::<web_sys::HtmlImageElement>().ok());
        if let Some(img) = img {
            ready.set(true);
            on_size.call((f64::from(img.natural_width()), f64::from(img.natural_height())));
        }
    };
    view! {
        <div>
            <figure node_ref=frame style=css!("width: {}px; box-sizing: border-box; margin: 0; padding: 9px 9px 10px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 5px solid var(--line-2); border-radius: 10px; transform: rotate({}deg); text-align: center; font-size: 15px; font-weight: 800", width, tilt)>
                <Photo src=art label=title radius=5.0 height=tall on_ratio=loaded />
                <Show when=yes!(still)>
                    <figcaption style="margin-top: 7px; min-height: 20px; overflow-wrap: anywhere">
                        <span>{txt!(title)}</span>
                    </figcaption>
                </Show>
                <Show when=yes!(editing)>
                    <input aria-label=t!("Chú thích ảnh") placeholder=t!("Chú thích" @ "ảnh") node_ref=input_ref prop:value=txt!(title) on:input=fire!(on_text) style="display: block; width: 100%; height: 26px; margin-top: 4px; padding: 0; box-sizing: border-box; border: 0; border-bottom: 3px solid var(--blue); outline: 0; background: transparent; text-align: center; color: var(--ink); font: 800 15px Nunito, sans-serif" />
                </Show>
            </figure>
        </div>
    }
}
