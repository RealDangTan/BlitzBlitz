//! Vài việc nhỏ với trang web mà nhiều component ở đây cùng cần.

use wasm_bindgen::JsCast;
use web_sys::{Element, FocusOptions, HtmlElement, ScrollIntoViewOptions, ScrollLogicalPosition};

/// Người dùng muốn ít chuyển động.
pub fn calm() -> bool {
    leptos::prelude::window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

pub fn all(root: &Element, selector: &str) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(selector) else { return vec![] };
    (0..list.length()).filter_map(|i| list.item(i)?.dyn_into().ok()).collect()
}

/// Đưa bàn phím vào mà không làm trang cuộn theo.
pub fn focus(el: &HtmlElement) {
    let how = FocusOptions::new();
    how.set_prevent_scroll(true);
    let _ = el.focus_with_options(&how);
}

/// Cuộn vừa đủ để thấy.
pub fn show(el: &Element) {
    let how = ScrollIntoViewOptions::new();
    how.set_block(ScrollLogicalPosition::Nearest);
    how.set_inline(ScrollLogicalPosition::Nearest);
    el.scroll_into_view_with_scroll_into_view_options(&how);
}

/// Gộp chữ và dấu gõ rời thành một, để so được với chữ có sẵn.
pub fn nfc(s: &str) -> String {
    js_sys::JsString::from(s).normalize("NFC").into()
}

/// Hai đầu vùng đang chọn trong ô, tính bằng đơn vị UTF-16.
pub fn caret(el: &web_sys::HtmlTextAreaElement) -> (usize, usize) {
    let one = |v: Result<Option<u32>, _>| v.ok().flatten().unwrap_or(0) as usize;
    (one(el.selection_start()), one(el.selection_end()))
}
