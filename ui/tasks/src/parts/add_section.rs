//! Từ AddSection.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn AddSection(
    #[prop(into, default = t!("Thêm section").into())] label: Signal<String>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    view! {
        <div>
            <button type="button" on:click=fire!(on_press) style="width: 282px; min-height: 168px; box-sizing: border-box; padding: 0; border: 3px dashed var(--dash); border-radius: 20px; background: var(--ghost-2); display: flex; flex-direction: column; align-items: stretch; color: var(--ink-2); text-align: left; cursor: pointer">
                <span style="min-height: 43px; padding: 0 12px; display: flex; align-items: center; gap: 10px; border-bottom: 3px dashed var(--line-3); font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                    <Icon icon="plus" size=22.0 fill="none" stroke="var(--ink-2)" w=3.2 />
                    <span>{txt!(label)}</span>
                </span>
                <span aria-hidden="true" style="padding: 10px; display: flex; flex-direction: column; gap: 8px">
                    <span style="height: 40px; border-radius: 14px; background: var(--dock)" />
                    <span style="height: 40px; border-radius: 14px; background: var(--dock); opacity: .55" />
                </span>
            </button>
        </div>
    }
}
