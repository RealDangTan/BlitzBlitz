//! Từ WidgetMini.dc.html của bản vẽ.
use crate::prelude::*;

/// Widget đang thu nhỏ: một icon, một con số và vài chữ. Bấm thì mở ra, kéo thì dời chỗ.
#[component]
pub fn WidgetMini(
    #[prop(into, optional)] icon: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] value: Signal<String>,
    #[prop(into, optional)] text: Signal<String>,
    #[prop(into, default = "white".into())] tone: Signal<&'static str>, // ["white","color"]
    #[prop(into, optional)] say: Signal<String>,
    #[prop(into, default = t!("Bấm để mở ra, kéo để dời chỗ").into())] hint: Signal<String>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    /// Nằm giữa icon và con số.
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let color = calc(move || tone.get() == "color");
    let bg = calc(move || if color.get() { "var(--halo)" } else { "var(--paper)" });
    let rim = calc(move || if color.get() { "var(--light)" } else { "var(--line-2)" });
    let label = calc(move || match say.get() {
        said if !said.is_empty() => t!("{}, bấm để mở ra", said),
        _ => t!("{}, bấm để mở ra", [value.get(), text.get()].join(" ").trim().to_owned()),
    });
    view! {
        <div>
            <button type="button" data-grab data-hue=at!(hue) aria-label=at!(label) title=at!(hint) on:click=fire!(on_press) on:pointerdown=fire!(on_grab) style=css!("margin: 0; width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px 0 11px; background: {}; border: 2px solid {}; border-bottom: 5px solid {}; border-radius: 16px; display: flex; align-items: center; gap: 8px; color: var(--ink); text-align: left; cursor: pointer; touch-action: none", bg, rim, rim)>
                <Show when=yes!(icon)>
                    <Icon icon=icon size=21.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                </Show>
                {children.map(|c| c())}
                <Show when=yes!(value)>
                    <span style="flex: none; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 18px; line-height: 1.15; font-variant-numeric: tabular-nums">
                        <span>{txt!(value)}</span>
                    </span>
                </Show>
                <Show when=yes!(text)>
                    <span style="min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 15px/20px Nunito, sans-serif; color: var(--ink-2)">
                        <span>{txt!(text)}</span>
                    </span>
                </Show>
            </button>
        </div>
    }
}
