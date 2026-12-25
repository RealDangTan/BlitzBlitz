//! Từ HobbyTile.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn HobbyTile(
    #[prop(into, default = "Chụp ảnh".into())] label: Signal<String>,
    #[prop(into, default = "camera".into())] icon: Signal<String>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = (-2.0).into())] tilt: Signal<f64>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    view! {
        <div>
            <button type="button" data-hue=at!(hue) on:click=fire!(on_press) style=css!("width: 100%; height: 86px; padding: 0 4px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 6px solid var(--edge); border-radius: 18px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 5px; rotate: {}deg; color: var(--hink); font: 800 14px/1.15 Nunito, sans-serif; cursor: pointer", tilt)>
                <Icon icon=icon size=29.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                <span>
                    <span>{txt!(label)}</span>
                </span>
            </button>
        </div>
    }
}
