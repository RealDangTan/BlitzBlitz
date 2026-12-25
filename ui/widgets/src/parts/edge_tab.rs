//! Từ EdgeTab.dc.html của bản vẽ.
use crate::prelude::*;

/// Cái tai của một widget hay ghi chú đang nép vào mép màn hình.
#[component]
pub fn EdgeTab(
    #[prop(into, default = "right".into())] edge: Signal<&'static str>, // ["left","right","top","bottom"]
    #[prop(into, default = "yellow".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "sun".into())] icon: Signal<String>,
    #[prop(into, optional)] text: Signal<String>,
    /// Chữ nằm trong một vòng, vòng đầy dần theo `value`.
    #[prop(into, optional)] ring: Signal<bool>,
    #[prop(into, optional)] value: Signal<f64>,
    /// Đang kéo tới đây: thả ra là nép vào.
    #[prop(into, optional)] lit: Signal<bool>,
    #[prop(into, default = "Hôm nay, còn 3 việc".into())] say: Signal<String>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_hover: On<ev::PointerEvent>,
    #[prop(into, optional)] on_leave: On<ev::PointerEvent>,
) -> impl IntoView {
    let side = calc(move || matches!(edge.get(), "left" | "right"));
    // Bo tròn phía trong màn, phía dính vào mép thì phẳng và không có viền.
    let shape = calc(move || match edge.get() {
        "left" => "border-left: 0; border-radius: 0 16px 16px 0",
        "right" => "border-right: 0; border-radius: 16px 0 0 16px",
        "top" => "border-top: 0; border-radius: 0 0 16px 16px",
        _ => "border-bottom: 0; border-radius: 16px 16px 0 0",
    });
    let size = calc(move || if side.get() { "width: 42px; height: 72px; flex-direction: column; gap: 2px" } else { "width: 86px; height: 42px; flex-direction: row; gap: 6px" });
    let has_text = calc(move || text.with(|t| !t.is_empty()));
    let plain = calc(move || has_text.get() && !ring.get());
    let round = calc(move || has_text.get() && ring.get());
    // "12/12" vẫn phải lọt bề ngang của cái tai.
    let font = calc(move || match text.with(|t| t.chars().count()) {
        ..=2 => 19,
        3 => 16,
        _ => 13,
    });
    let inner = calc(move || if text.with(|t| t.len() > 2) { 12 } else { 15 });
    let glyph = calc(move || match (has_text.get(), ring.get()) {
        (false, _) => 22.0,
        (_, true) => 17.0,
        _ => 20.0,
    });
    view! {
        <div>
            <button type="button" data-hue=at!(hue) data-over=at!(lit) aria-label=at!(say) title=at!(say) on:click=fire!(on_press) on:pointerdown=fire!(on_grab) on:pointermove=fire!(on_hover) on:pointerleave=fire!(on_leave) style=css!("box-sizing: border-box; {}; padding: 0; background: var(--face); border: 2px solid var(--edge); border-bottom-width: 5px; {}; display: flex; align-items: center; justify-content: center; color: var(--hink); filter: drop-shadow(0 4px 7px rgba(35, 40, 74, .18)); cursor: pointer; touch-action: none", size, shape)>
                <Icon icon=icon size=glyph fill="#ffffff" stroke="var(--hink)" w=2.2 />
                <Show when=yes!(plain)>
                    <span style=css!("font: 800 {}px/1 'Baloo 2', Nunito, sans-serif; font-variant-numeric: tabular-nums; white-space: nowrap", font)>
                        <span>{txt!(text)}</span>
                    </span>
                </Show>
                <Show when=yes!(round)>
                    <Ring value=value size=36.0 w=13.0 hue=hue say=say>
                        <span style=css!("font: 800 {}px/1 'Baloo 2', Nunito, sans-serif; color: var(--hink); font-variant-numeric: tabular-nums", inner)>
                            <span>{txt!(text)}</span>
                        </span>
                    </Ring>
                </Show>
            </button>
        </div>
    }
}
