//! Từ AddButton.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn AddButton(
    #[prop(into, default = "Add".into())] label: Signal<String>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    view! {
        <div>
            <button type="button" on:click=fire!(on_press) style="width: 100%; height: 46px; padding: 0 12px; background: var(--pick-2); border: 0; border-radius: 14px; display: flex; align-items: center; gap: 12px; font: 800 16px Nunito, sans-serif; color: var(--blue-2); text-align: left; cursor: pointer">
                <Icon icon="plus" size=22.0 fill="none" stroke="var(--blue-2)" w=3.0 />
                <span>{txt!(label)}</span>
            </button>
        </div>
    }
}
