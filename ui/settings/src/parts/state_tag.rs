//! Từ StateTag.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn StateTag(
    #[prop(into)] label: Signal<String>,
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink","gray"]
) -> impl IntoView {
    let ink = calc(move || if hue.get() == "gray" { "var(--ink-3)" } else { "var(--ink)" });
    view! {
        <div>
            <span data-hue=at!(hue) style=css!("display: flex; align-items: center; gap: 8px; width: max-content; font: 800 15px/1.2 Nunito, sans-serif; color: {}", ink)>
                <span aria-hidden="true" style="flex: none; width: 14px; height: 14px; box-sizing: border-box; border-radius: 50%; background: var(--face); border: 2px solid var(--edge)" />
                <span>{txt!(label)}</span>
            </span>
        </div>
    }
}
