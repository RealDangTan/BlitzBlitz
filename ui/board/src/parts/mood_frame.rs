//! Từ MoodFrame.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn MoodFrame(
    #[prop(into, default = "Mood board".into())] title: Signal<String>,
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = 220.0.into())] height: Signal<f64>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_blur: On<ev::FocusEvent>,
) -> impl IntoView {
    let edit = on_text.is_set();
    let shown = calc(move || if title.with(String::is_empty) { t!("Khung mới").to_owned() } else { title.get() });
    let wide = calc(move || (title.with(|t| width_of(t)) * 10.0 + 50.0).max(140.0));
    view! {
        <div>
            <div data-hue=at!(hue) style=css!("position: relative; width: 100%; height: {}px; box-sizing: border-box; background: var(--tint); border: 3px solid var(--face); border-radius: 22px", height)>
                <Show when=move || !edit>
                    <div style="position: absolute; left: 15px; top: -22px; height: 38px; padding: 0 20px; box-sizing: border-box; background: var(--face); border: 0; border-bottom: 4px solid var(--edge); border-radius: 12px; color: var(--hink); font: 800 16px/1.2 Nunito, sans-serif; white-space: nowrap; max-width: 88%; display: flex; align-items: center; justify-content: center">
                        <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis">{txt!(shown)}</span>
                    </div>
                </Show>
                <Show when=move || edit>
                    <input aria-label=t!("Tên khung") placeholder=t!("Tên khung") node_ref=input_ref prop:value=txt!(title) on:input=fire!(on_text) on:focusout=fire!(on_blur) style=css!("position: absolute; left: 15px; top: -22px; height: 38px; padding: 0 20px; box-sizing: border-box; background: var(--face); border: 0; border-bottom: 4px solid var(--edge); border-radius: 12px; color: var(--hink); font: 800 16px/1.2 Nunito, sans-serif; white-space: nowrap; width: {}px; max-width: 88%; outline: 3px solid var(--blue)", wide) />
                </Show>
            </div>
        </div>
    }
}
