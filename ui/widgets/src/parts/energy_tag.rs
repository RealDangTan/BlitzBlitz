//! Từ EnergyTag.dc.html của bản vẽ. Cùng cỡ với [`CoinTag`] kiểu `price`.
use crate::prelude::*;

#[component]
pub fn EnergyTag(
    #[prop(into)] n: Signal<i64>,
    /// Chữ trần, để đặt cạnh nút.
    #[prop(into, optional)]
    bare: Signal<bool>,
) -> impl IntoView {
    let say = calc(move || t!("{} năng lượng", n.get()));
    let pill = calc(move || {
        if bare.get() { "" } else { "; height: 32px; padding: 0 10px 0 7px; border: 2px solid var(--edge); border-bottom-width: 4px; border-radius: 10px; background: var(--paper)" }
    });
    view! {
        <div>
            <span data-hue="sky" role="img" aria-label=at!(say) style=css!("width: max-content; box-sizing: border-box; display: inline-flex; align-items: center; gap: 4px; color: var(--tink); font: 800 15px/1 Nunito, sans-serif; font-variant-numeric: tabular-nums; white-space: nowrap{}", pill)>
                <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24" style="flex: none; display: block; overflow: visible">
                    <path d={"M14.500 1.500L4 14.500h7l-2 9L20 10h-7.200Z"} fill="#4cc3ff" stroke="#0b6fa3" stroke-width="2.200" stroke-linejoin="round" />
                </svg>
                <span>{txt!(n)}</span>
            </span>
        </div>
    }
}
