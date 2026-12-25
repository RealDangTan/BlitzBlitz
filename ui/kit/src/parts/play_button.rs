//! Từ PlayButton.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn PlayButton(
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = 46.0.into())] size: Signal<f64>,
    #[prop(into, default = 20.0.into())] glyph: Signal<f64>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let still = calc(move || !on.get());
    let label = calc(move || if on.get() { t!("Dừng") } else { t!("Phát") });
    view! {
        <div>
            <button type="button" data-hue=at!(hue) on:click=fire!(on_press) aria-label=at!(label) style=css!("position: relative; z-index: 2; width: {}px; height: {}px; padding: 0; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 5px solid var(--edge); border-radius: 40px; display: flex; align-items: center; justify-content: center; cursor: pointer", size, size)>
                <Show when=yes!(still)>
                    <Icon icon="play" size=glyph fill="var(--hink)" stroke="var(--hink)" w=2.4 />
                </Show>
                <Show when=yes!(on)>
                    <Icon icon="pause" size=glyph fill="var(--hink)" stroke="var(--hink)" w=2.4 />
                </Show>
            </button>
        </div>
    }
}
