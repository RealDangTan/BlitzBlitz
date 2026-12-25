//! Từ Swatch.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Swatch(
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let hold = calc(move || if phone.get() { "position: relative" } else { "" });
    let label = calc(move || hue_name(hue.get()));
    view! {
        <div>
            <button type="button" data-hue=at!(hue) on:click=fire!(on_press) aria-label=at!(label) title=at!(label) aria-pressed=at!(on) style=css!("width: 30px; height: 32px; padding: 0; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 4px solid var(--edge); border-radius: 10px; display: flex; align-items: center; justify-content: center; cursor: pointer; {}", hold)>
                <Show when=yes!(phone)>
                    <span aria-hidden="true" style="position: absolute; inset: -7px" />
                </Show>
                <Show when=yes!(on)>
                    <Icon icon="check" size=17.0 fill="none" stroke="var(--hink)" w=3.8 />
                </Show>
            </button>
        </div>
    }
}
