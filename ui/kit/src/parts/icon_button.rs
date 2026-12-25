//! Từ IconButton.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn IconButton(
    #[prop(into, default = "arrow-down-up".into())] icon: Signal<String>,
    #[prop(into, default = t!("Sắp xếp").into())] label: Signal<String>,
    #[prop(into, default = "box".into())] kind: Signal<&'static str>, // ["box","primary","plain"]
    #[prop(into, default = 46.0.into())] size: Signal<f64>,
    #[prop(into, default = 20.0.into())] glyph: Signal<f64>,
    #[prop(into, default = 2.4.into())] w: Signal<f64>,
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let plain_box = calc(move || kind.get() == "box" && !on.get());
    let box_on = calc(move || kind.get() == "box" && on.get());
    let primary = calc(move || kind.get() == "primary");
    let plain = calc(move || kind.get() == "plain");
    view! {
        <div>
            <Show when=yes!(plain_box)>
                <button type="button" on:click=fire!(on_press) aria-label=at!(label) title=at!(label) style=css!("box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 14px; width: {}px; height: {}px; padding: 0; display: flex; align-items: center; justify-content: center; cursor: pointer", size, size)>
                    <Icon icon=icon size=glyph fill="none" stroke="var(--ink-2)" w=w />
                </button>
            </Show>
            <Show when=yes!(box_on)>
                <button type="button" on:click=fire!(on_press) aria-pressed="true" aria-label=at!(label) title=at!(label) style=css!("box-sizing: border-box; background: var(--sky); border: 2px solid #4cc3ff; border-bottom: 5px solid #4cc3ff; border-radius: 14px; width: {}px; height: {}px; padding: 0; display: flex; align-items: center; justify-content: center; cursor: pointer", size, size)>
                    <Icon icon=icon size=glyph fill="none" stroke="var(--sky-ink)" w=w />
                </button>
            </Show>
            <Show when=yes!(primary)>
                <button type="button" on:click=fire!(on_press) aria-label=at!(label) title=at!(label) style=css!("box-sizing: border-box; background: #2560f0; border: 2px solid #1a3fa8; border-bottom: 5px solid #1a3fa8; border-radius: 24px; width: {}px; height: {}px; padding: 0; display: flex; align-items: center; justify-content: center; cursor: pointer", size, size)>
                    <Icon icon=icon size=glyph fill="none" stroke="#ffffff" w=3.2 />
                </button>
            </Show>
            <Show when=yes!(plain)>
                <button type="button" on:click=fire!(on_press) aria-label=at!(label) title=at!(label) style=css!("background: transparent; border: 0; width: {}px; height: {}px; padding: 0; display: flex; align-items: center; justify-content: center; cursor: pointer", size, size)>
                    <Icon icon=icon size=glyph fill="none" stroke="var(--ink-2)" w=w />
                </button>
            </Show>
        </div>
    }
}
