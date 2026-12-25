//! Từ Segmented.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Segmented(
    #[prop(into, default = t!("Kiểu xem").into())] label: Signal<String>,
    #[prop(into, optional)] raised: Signal<bool>,
    #[prop(into, optional)] fill: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let wide = calc(move || if fill.get() { "100%" } else { "max-content" });
    let high = calc(move || if fill.get() { 48 } else { 54 });
    let soft = calc(move || !raised.get());
    let children = StoredValue::new(children);
    view! {
        <div>
            <div>
                <Show when=yes!(soft)>
                    <div role="group" aria-label=at!(label) style=css!("box-sizing: border-box; background: var(--soft); border: 2px solid var(--line); border-bottom: 2px solid var(--line); border-radius: 16px; width: {}; min-height: {}px; padding: 3px; display: flex; align-items: center; gap: 2px", wide, high)>
                        {children.get_value()()}
                    </div>
                </Show>
                <Show when=yes!(raised)>
                    <div role="group" aria-label=at!(label) style=css!("box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 16px; width: {}; min-height: {}px; padding: 3px; display: flex; align-items: center; gap: 2px", wide, high)>
                        {children.get_value()()}
                    </div>
                </Show>
            </div>
        </div>
    }
}
