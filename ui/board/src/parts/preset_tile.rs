//! Từ PresetTile.dc.html của bản vẽ.
use crate::prelude::*;

/// Thẻ của một mẫu board: hình thu nhỏ của chính mẫu đó, tên, và một câu nói nó giúp việc gì.
#[component]
pub fn PresetTile(
    #[prop(into, default = "Persona".into())] label: Signal<String>,
    /// Trống thì chỉ còn hình và tên.
    #[prop(into, optional)] hint: Signal<String>,
    #[prop(into, default = "pink".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] items: Signal<Vec<Thing>>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let on_phone = move |yes: &'static str, no: &'static str| calc(move || if phone.get() { yes } else { no });
    let (pad, edge) = (on_phone("6px 6px 10px", "8px 8px 14px"), on_phone("4px", "6px"));
    let (pad_a, pad_b) = (on_phone("8px 4px 0", "12px 8px 0"), on_phone("2px 4px 0", "2px 8px 0"));
    let (big, small) = (on_phone("17", "19"), on_phone("13", "14"));
    let says = calc(move || !hint.with(String::is_empty));
    view! {
        <div>
            <button type="button" data-hue=at!(hue) on:click=fire!(on_press) style=css!("width: 100%; height: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 6px solid var(--line); border-radius: 22px; padding: {}; display: flex; flex-direction: column; align-items: stretch; color: var(--ink); font: 700 15px/1.35 Nunito, sans-serif; text-align: left; cursor: pointer", pad)>
                <span style=css!("flex: none; display: block; border-radius: 14px; padding: {}; background: var(--tint)", edge)>
                    <span style="display: block; border-radius: 9px; overflow: hidden">
                        <BoardThumb items=items />
                    </span>
                </span>
                <span style=css!("padding: {}; font-size: {}px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; overflow-wrap: anywhere", pad_a, big)>
                    <span>{txt!(label)}</span>
                </span>
                <Show when=yes!(says)>
                    <span style=css!("padding: {}; font-size: {}px; line-height: 1.3; color: var(--ink-3)", pad_b, small)>
                        <span>{txt!(hint)}</span>
                    </span>
                </Show>
            </button>
        </div>
    }
}
