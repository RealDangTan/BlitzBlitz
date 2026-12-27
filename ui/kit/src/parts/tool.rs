//! Từ Tool.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Tool(
    #[prop(into, default = "Ghi chú".into())] label: Signal<String>,
    #[prop(into, default = "note".into())] art: Signal<&'static str>, // ["select","pen","note","shape","text","arrow","stamp","image","task","habit","section"]
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(into, default = 78.0.into())] width: Signal<f64>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, default = 0.7.into())] scale: Signal<f64>,
    /// Kéo ra mặt vẽ được: con trỏ là bàn tay, và món nhô lên khi rê chuột tới. Kiểu của nó nằm ở `ToolTray`.
    #[prop(into, optional)] pull: Signal<bool>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let color = calc(move || if on.get() { "var(--blue)" } else { "var(--ink-2)" });
    let lift = calc(move || {
        let up = if on.get() { -14.0 } else if art.get() == "pen" { -9.0 } else { 0.0 };
        up * if phone.get() { scale.get() } else { 1.0 }
    });
    view! {
        <div>
            <Show when=yes!(phone)>
                <button type="button" data-tug=at!(pull) aria-pressed=at!(on) on:click=fire!(on_press) style=css!("width: {}px; max-width: 100%; height: 72px; margin: 0 auto; padding: 0 0 2px; box-sizing: border-box; background: transparent; border: 0; display: flex; flex-direction: column; align-items: center; justify-content: flex-end; gap: 5px; cursor: pointer; font: 800 13px/1 Nunito, sans-serif; color: {}", width, color)>
                    <span style=css!("width: 100%; height: 44px; display: flex; align-items: flex-end; justify-content: center; transform: translateY({}px); transition: transform .16s ease", lift)>
                        <span style=css!("flex: none; display: block; height: 62px; transform: scale({}); transform-origin: 50% 100%", scale)>
                            <ToolArt art=art />
                        </span>
                    </span>
                    <span style="white-space: nowrap">
                        <span>{txt!(label)}</span>
                    </span>
                </button>
            </Show>
            <Show when=yes!(desk)>
                <button type="button" data-tug=at!(pull) aria-pressed=at!(on) on:click=fire!(on_press) style=css!("width: {}px; height: 92px; padding: 0; background: transparent; border: 0; display: flex; flex-direction: column; align-items: center; justify-content: flex-end; gap: 6px; cursor: pointer; font: 800 13px/1 Nunito, sans-serif; color: {}", width, color)>
                    <span style=css!("display: block; height: 62px; transform: translateY({}px); transition: transform .16s ease", lift)>
                        <ToolArt art=art />
                    </span>
                    <span>
                        <span>{txt!(label)}</span>
                    </span>
                </button>
            </Show>
        </div>
    }
}
