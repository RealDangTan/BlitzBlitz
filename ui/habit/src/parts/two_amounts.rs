//! Việc của ngày thường, và bản nhẹ cho ngày bận. Bản vẽ chưa có phần này.
use super::{CAPTION, FIELD};
use crate::prelude::*;

/// Chip bật tắt, và hai ô chữ khi đang bật.
#[component]
pub fn TwoAmounts(
    /// Đang mở hai ô chữ.
    #[prop(into)]
    on: Signal<bool>,
    #[prop(into)] hue: Signal<&'static str>,
    #[prop(into)] least: Signal<String>,
    #[prop(into)] full: Signal<String>,
    #[prop(into)] on_turn: On,
    #[prop(into)] on_least: On<String>,
    #[prop(into)] on_full: On<String>,
) -> impl IntoView {
    view! {
        <div>
            <div style="display: flex; flex-direction: column; gap: 7px">
                <div style="display: flex">
                    <Chip label=t!("Có bản nhẹ cho ngày bận") icon="" hue=hue on=on on_press=on_turn />
                </div>
                <Show when=yes!(on)>
                    <Amounts least=least full=full on_least=on_least on_full=on_full />
                </Show>
            </div>
        </div>
    }
}

/// Hai ô chữ: ngày thường làm gì, ngày bận làm gì.
#[component]
pub(crate) fn Amounts(least: Signal<String>, full: Signal<String>, on_least: On<String>, on_full: On<String>) -> impl IntoView {
    let look = "flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 5px";
    view! {
        <div role="group" aria-label=t!("Ngày thường và ngày bận") style="display: flex; gap: 8px">
            <label data-caption style=look>
                <span style=CAPTION>{t!("Ngày thường làm gì")}</span>
                <input placeholder=t!("đọc 20 phút") autocomplete="off" prop:value=txt!(full) on:input=fire!(on_full) style=FIELD />
            </label>
            <label data-caption style=look>
                <span style=CAPTION>{t!("Ngày bận làm gì")}</span>
                <input placeholder=t!("đọc 1 trang") autocomplete="off" prop:value=txt!(least) on:input=fire!(on_least) style=FIELD />
            </label>
        </div>
        <div style="margin-top: 7px; font-size: 14px; line-height: 19px; color: var(--ink-3)">{t!("Làm bản nhẹ vẫn tính là đã làm, chuỗi vẫn giữ.")}</div>
    }
}
