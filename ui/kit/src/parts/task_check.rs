//! Từ TaskCheck.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn TaskCheck(
    #[prop(into, default = "high".into())] priority: Signal<&'static str>, // ["none","low","medium","high"]
    #[prop(into, optional)] done: Signal<bool>,
    #[prop(into, default = 24.0.into())] size: Signal<f64>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let open = calc(move || !done.get());
    view! {
        <div>
            <span data-priority=at!(priority) style="display: block">
                <Show when=yes!(open)>
                    <button type="button" on:click=fire!(on_press) data-check aria-label=t!("Đánh dấu xong") style=css!("display: block; width: {}px; height: {}px; box-sizing: border-box; background: var(--paper); border: 3px solid var(--pr); border-radius: 8px; padding: 0; cursor: pointer", size, size) />
                </Show>
                <Show when=yes!(done)>
                    <button type="button" on:click=fire!(on_press) data-hue="mint" data-check aria-label=t!("Bỏ đánh dấu xong") style=css!("width: {}px; height: {}px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-radius: 8px; padding: 0; display: flex; align-items: center; justify-content: center; cursor: pointer; animation: bz-tick .3s ease", size, size)>
                        <Icon icon="check" size=16.0 fill="none" stroke="var(--hink)" w=3.6 />
                    </button>
                </Show>
            </span>
        </div>
    }
}
