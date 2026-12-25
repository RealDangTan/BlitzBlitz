//! Từ DragTile.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn DragTile(
    #[prop(into, default = "Task".into())] label: Signal<String>,
    #[prop(into, default = "square-check".into())] icon: Signal<String>,
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let aria = calc(move || t!("Kéo {} vào bảng", label.get()));
    view! {
        <div>
            <button type="button" on:pointerdown=fire!(on_grab) on:click=fire!(on_press) data-hue=at!(hue) aria-label=at!(aria) style="width: 74px; height: 78px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 6px solid var(--edge); border-radius: 18px; padding: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 3px; color: var(--hink); font: 800 13px/1.1 Nunito, sans-serif; cursor: grab; touch-action: none">
                <Icon icon=icon size=28.0 fill="#ffffff" stroke="var(--hink)" w=2.2 />
                <span>
                    <span>{txt!(label)}</span>
                </span>
            </button>
        </div>
    }
}
