//! Từ FlowBox.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn FlowBox(
    #[prop(into, default = "Mở app".into())] text: Signal<String>,
    #[prop(into, optional)] hue: Signal<&'static str>, // ["","yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "round".into())] shape: Signal<&'static str>, // ["round","rect","oval","diamond"]
    #[prop(into, default = 64.0.into())] height: Signal<f64>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_blur: On<ev::FocusEvent>,
) -> impl IntoView {
    let edit = on_text.is_set();
    let shown = calc(move || if text.with(String::is_empty) { t!("Tên bước").to_owned() } else { text.get() });
    let colored = move |yes: &'static str, no: &'static str| calc(move || if hue.get().is_empty() { no } else { yes });
    let (bg, edge, ink) = (colored("var(--face)", "var(--paper)"), colored("var(--hink)", "var(--ink-2)"), colored("var(--hink)", "var(--ink)"));
    let rhomb = calc(move || shape.get() == "diamond");
    let pad = calc(move || match shape.get() {
        "diamond" => 34.0,
        "oval" => 18.0,
        _ => 8.0,
    });
    let skin = calc(move || {
        let round = match shape.get() {
            "diamond" => return String::new(),
            "rect" => "5px",
            "oval" => "50%",
            _ => "18px",
        };
        format!("background: {}; border: 3px solid {}; border-bottom-width: 6px; border-radius: {round}", bg.get(), edge.get())
    });
    view! {
        <div>
            <div data-hue=at!(hue) style=css!("position: relative; width: 100%; height: {}px; box-sizing: border-box; padding: 0 {}px; {}; display: flex; align-items: center; justify-content: center; text-align: center; font-size: 17px; line-height: 1.2; font-weight: 800; color: {}", height, pad, skin, ink)>
                <Show when=yes!(rhomb)>
                    <svg aria-hidden="true" viewBox="0 0 100 100" preserveAspectRatio="none" style="position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; stroke-linejoin: round">
                        <path vector-effect="non-scaling-stroke" d="M50 5L98 51 50 97 2 51Z" style=css!("fill: {}; stroke: {}; stroke-width: 4", edge, edge) />
                        <path vector-effect="non-scaling-stroke" d="M50 2L98 48 50 92 2 48Z" style=css!("fill: {}; stroke: {}; stroke-width: 3", bg, edge) />
                    </svg>
                </Show>
                <Show when=move || !edit>
                    <span style="position: relative; overflow-wrap: anywhere">
                        <span>{txt!(shown)}</span>
                    </span>
                </Show>
                <Show when=move || edit>
                    <input aria-label=t!("Tên ô") placeholder=t!("Tên bước") node_ref=input_ref prop:value=txt!(text) on:input=fire!(on_text) on:focusout=fire!(on_blur) style="position: relative; width: 100%; min-width: 0; padding: 0; border: 0; outline: 0; background: transparent; color: inherit; font: inherit; text-align: center" />
                </Show>
            </div>
        </div>
    }
}
