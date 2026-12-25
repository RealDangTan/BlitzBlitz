//! Từ Button.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Button(
    #[prop(into)] label: Signal<String>,
    /// `primary`, `soft`, `color` hoặc `plain`.
    #[prop(into, default = "primary".into())] kind: Signal<&'static str>,
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>,
    #[prop(into, optional)] icon: Signal<String>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let look = move || {
        let (bg, edge, ink) = match kind.get() {
            "primary" => ("#2560f0", "#1a3fa8", "#ffffff"),
            "soft" => ("var(--paper)", "var(--line)", "var(--ink-2)"),
            "color" => ("var(--face)", "var(--edge)", "var(--hink)"),
            _ => {
                return "background: transparent; border: 0; border-radius: 12px; height: 44px; padding: 0 10px; display: flex; align-items: center; justify-content: center; gap: 8px; color: var(--blue); font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer".to_owned();
            }
        };
        format!(
            "box-sizing: border-box; background: {bg}; border: 2px solid {edge}; border-bottom: 5px solid {edge}; border-radius: 14px; height: 44px; padding: 0 18px; display: flex; align-items: center; justify-content: center; gap: 8px; color: {ink}; font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer"
        )
    };
    let stroke = Signal::derive(move || match kind.get() {
        "primary" => "#ffffff",
        "soft" => "var(--ink-2)",
        "color" => "var(--hink)",
        _ => "var(--blue)",
    });
    view! {
        <div>
            <div data-hue=at!(hue) style="width: max-content">
                <button type="button" on:click=fire!(on_press) style=look>
                    <Show when=yes!(icon)>
                        <Icon icon=icon size=19.0 fill="none" stroke=stroke w=2.6 />
                    </Show>
                    <span>{txt!(label)}</span>
                </button>
            </div>
        </div>
    }
}
