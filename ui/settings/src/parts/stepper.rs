//! Từ Stepper.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Stepper(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] what: Signal<String>,
    #[prop(into, optional)] on_minus: On,
    #[prop(into, optional)] on_plus: On,
) -> impl IntoView {
    view! {
        <div>
            <div role="group" aria-label=at!(what) style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 14px; min-height: 46px; display: flex; align-items: center">
                <IconButton icon="minus" label=t!("Bớt") kind="plain" size=40.0 glyph=17.0 w=3.4 on_press=on_minus />
                <span aria-live="polite" style="min-width: 68px; text-align: center; font: 800 15px/1.2 Nunito, sans-serif; white-space: nowrap">
                    <span>{txt!(label)}</span>
                </span>
                <IconButton icon="plus" label=t!("Thêm") kind="plain" size=40.0 glyph=17.0 w=3.4 on_press=on_plus />
            </div>
        </div>
    }
}
