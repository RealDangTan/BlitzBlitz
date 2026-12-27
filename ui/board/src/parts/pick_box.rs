//! Nút bật tắt trong các thanh và bảng của Board: đang chọn thì có nền xanh. Bên trong vẽ gì cũng được, màu nét là
//! `currentColor`.
use crate::prelude::*;

#[component]
pub fn PickBox(
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] on: Signal<bool>,
    /// Bề ngang bằng CSS.
    #[prop(into, default = "44px".into())]
    wide: Signal<String>,
    #[prop(into, optional)] on_press: On,
    children: Children,
) -> impl IntoView {
    let skin = calc(move || {
        if on.get() {
            "box-sizing: border-box; background: var(--sky); border: 2px solid #4cc3ff; border-bottom: 4px solid #4cc3ff; border-radius: 13px"
        } else {
            "background: transparent; border: 0; border-radius: 13px"
        }
    });
    let ink = calc(move || if on.get() { "var(--blue-2)" } else { "var(--ink-2)" });
    view! {
        <div>
            <button type="button" on:click=fire!(on_press) aria-label=at!(label) title=at!(label) aria-pressed=at!(on) style=css!("flex: none; width: {}; height: 44px; padding: 0; {}; display: flex; align-items: center; justify-content: center; color: {}; cursor: pointer", wide, skin, ink)>
                {children()}
            </button>
        </div>
    }
}
