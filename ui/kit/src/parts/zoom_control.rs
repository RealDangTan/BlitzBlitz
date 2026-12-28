//! Từ ZoomControl.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ZoomControl(
    #[prop(into, default = 100.0.into())] zoom: Signal<f64>,
    #[prop(into, optional)] on_in: On,
    #[prop(into, optional)] on_out: On,
    #[prop(into, optional)] on_zoom: On,
    /// Phím tắt của ba nút, từ trái sang, hiện ra khi giữ Alt. Trống khi màn này không có.
    #[prop(optional)] keys: [&'static str; 3],
) -> impl IntoView {
    let pick = on_zoom.is_set();
    view! {
        <div>
            <div style="width: max-content; height: 44px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 14px; display: flex; align-items: center">
                <IconButton icon="minus" label=t!("Thu nhỏ") kind="plain" size=42.0 glyph=18.0 w=3.0 on_press={on_out} {..} data-keys=keys[0] />
                <Show when=move || !pick>
                    <span style="width: 48px; text-align: center; font-weight: 800; font-size: 14px">
                        <span>{txt!(zoom)}</span>
                        "%"
                    </span>
                </Show>
                <Show when=move || pick>
                    <button type="button" data-keys=keys[1] on:click=fire!(on_zoom) aria-label=t!("Chọn mức thu phóng") title=t!("Chọn mức thu phóng") style="width: 52px; height: 36px; padding: 0; border: 0; border-radius: 9px; background: transparent; color: var(--ink); font: 800 14px Nunito, sans-serif; cursor: pointer">
                        <span>{txt!(zoom)}</span>
                        "%"
                    </button>
                </Show>
                <IconButton icon="plus" label=t!("Phóng to") kind="plain" size=42.0 glyph=18.0 w=3.0 on_press={on_in} {..} data-keys=keys[2] />
            </div>
        </div>
    }
}
