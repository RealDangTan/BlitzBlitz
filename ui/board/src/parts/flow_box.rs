//! Từ FlowBox.dc.html của bản vẽ. Hình lấy từ thư viện hình trong `blitz_core::shape`, còn viền, nền và phông theo `skin`.
use crate::prelude::*;
use blitz_core::shape;
use kit::parts::icons;

/// Mọi thứ cần để vẽ hình ở một cỡ: đường nét, chỗ của icon, và chỗ của chữ.
#[derive(Clone, PartialEq)]
struct Drawn {
    edge: String,
    lines: String,
    /// Viền dày bao nhiêu, và đáy dày thêm bao nhiêu.
    rim: f64,
    lip: f64,
    dash: String,
    glyph: Option<(f64, f64, f64)>,
    pad: [f64; 4],
}

fn draw(look: &str, w: f64, h: f64, skin: &Skin) -> Drawn {
    let (rim, lip) = (skin.rim, if shape::icon(look).is_some() { 0.0 } else { skin.lip() });
    let shape::Outline { edge, lines } = shape::outline(look, w - rim, h - rim - lip);
    let [top, right, bottom, left] = shape::inset(look, w, h);
    Drawn { edge, lines, rim, lip, dash: dashes(skin.line, rim), glyph: shape::icon(look).map(|_| shape::glyph(w, h)), pad: [top, right, bottom + lip, left] }
}

#[component]
pub fn FlowBox(
    #[prop(into, default = "Mở app".into())] text: Signal<String>,
    #[prop(into, optional)] hue: Signal<&'static str>, // ["","yellow","sky","coral","grape","mint","pink"]
    /// Một `look` trong thư viện hình.
    #[prop(into, default = "round".into())]
    shape: Signal<&'static str>,
    #[prop(into, default = 150.0.into())] width: Signal<f64>,
    #[prop(into, default = 64.0.into())] height: Signal<f64>,
    #[prop(into, default = Skin::default().into())] skin: Signal<Skin>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_blur: On<ev::FocusEvent>,
) -> impl IntoView {
    let edit = on_text.is_set();
    let icon = Memo::new(move |_| shape::icon(shape.get()));
    // Icon có chữ ở dưới thì tự nó đã nói đủ, nên chưa có chữ cũng không nhắc.
    let shown = calc(move || match text.with(String::is_empty) {
        true if icon.get().is_some() => String::new(),
        true => t!("Tên bước").to_owned(),
        false => text.get(),
    });
    let hollow = calc(move || skin.with(|s| s.hollow));
    let bg = calc(move || match (hollow.get(), hue.get().is_empty()) {
        (true, _) => "none",
        (_, true) => "var(--paper)",
        _ => "var(--face)",
    });
    // Không có nền thì viền và chữ nằm thẳng trên mặt vẽ, nên phải đọc được cả trên nền tối.
    let edge = calc(move || match (skin.with(|s| s.ink.clone()), hue.get().is_empty()) {
        (ink, _) if !ink.is_empty() => pen(&ink).to_owned(),
        (_, true) => "var(--ink-2)".to_owned(),
        _ if hollow.get() => "var(--edge)".to_owned(),
        _ => "var(--hink)".to_owned(),
    });
    let ink = calc(move || match hue.get().is_empty() {
        true => "var(--ink)",
        false if hollow.get() || icon.get().is_some() => "var(--tink)",
        false => "var(--hink)",
    });
    let art = Memo::new(move |_| skin.with(|s| draw(shape.get(), width.get(), height.get(), s)));
    let part = move |f: fn(&Drawn) -> String| calc(move || art.with(f));
    let shift = part(|a| format!("translate({0} {0})", a.rim / 2.0));
    let foot = calc(move || art.with(|a| a.lip > 0.0));
    let outer = move || art.with(|a| a.edge.clone());
    let stroke = move || art.with(|a| format!("stroke: {}; stroke-width: {}; stroke-dasharray: {}", edge.get(), a.rim, a.dash));
    let font = calc(move || skin.with(|s| s.font.look(s.size)));
    let pad = part(|a| a.pad.map(|v| format!("{}px", near(v))).join(" "));
    let glyph = move || {
        let (name, (x, y, side)) = (icon.get()?, art.with(|a| a.glyph)?);
        let k = side / 24.0;
        let look = art.with(|a| {
            let wide = a.rim / k;
            format!("fill: {}; stroke: {}; stroke-width: {wide}; stroke-dasharray: {}", bg.get(), edge.get(), dashes(skin.with(|s| s.line), wide))
        });
        let paths = icons::paths(name).iter().map(|(d, open)| view! { <path d=*d style=open.then_some("fill: none")></path> }).collect_view();
        Some(view! { <g transform=format!("translate({x} {y}) scale({k})") style=look>{paths}</g> })
    };
    let plain = calc(move || icon.get().is_none());
    view! {
        <div>
            <div data-hue=at!(hue) style=css!("position: relative; width: 100%; height: {}px; box-sizing: border-box; padding: {}; display: flex; align-items: center; justify-content: center; text-align: center; {}; color: {}", height, pad, font, ink)>
                <svg aria-hidden="true" width="1" height="1" style="position: absolute; left: 0; top: 0; overflow: visible; stroke-linejoin: round; stroke-linecap: round">
                    <Show when=yes!(plain)>
                        <g transform=at!(shift)>
                            <Show when=yes!(foot)>
                                <path d=outer transform=move || art.with(|a| format!("translate(0 {})", a.lip)) style=move || format!("fill: {}; {}", edge.get(), stroke())></path>
                            </Show>
                            <path d=outer style=move || format!("fill: {}; {}", bg.get(), stroke())></path>
                            <path d=move || art.with(|a| a.lines.clone()) style=move || format!("fill: none; {}", stroke())></path>
                        </g>
                    </Show>
                    {glyph}
                </svg>
                <Show when=move || !edit>
                    <span style="position: relative; min-width: 0; overflow-wrap: anywhere">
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
