//! Vài việc nhỏ với phần tử trên trang.
use crate::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement};

/// Đưa bàn phím vào mà không làm trang nhảy.
pub fn focus(el: &HtmlElement) {
    let calm = web_sys::FocusOptions::new();
    calm.set_prevent_scroll(true);
    let _ = el.focus_with_options(&calm);
}

/// Ô vừa hiện ra thì gõ được ngay, con trỏ ở cuối chữ đang có.
pub fn focus_input(input: NodeRef<html::Input>) {
    Effect::new(move |_| {
        let Some(el) = input.get() else { return };
        // Chờ ô được gắn vào trang rồi mới đặt con trỏ được.
        request_animation_frame(move || {
            focus(&el);
            let end = el.value().encode_utf16().count() as u32;
            let _ = el.set_selection_range(end, end);
        });
    });
}

/// Đang gõ dở một chữ có dấu (bộ gõ tiếng Việt), nên Enter và Esc là của bộ gõ.
pub fn typing(e: &ev::KeyboardEvent) -> bool {
    e.is_composing() || e.key_code() == 229
}

/// Phần tử vừa bị bấm hay chỉ vào, hoặc cha gần nhất của nó khớp `css`.
pub fn near(e: &web_sys::Event, css: &str) -> Option<Element> {
    e.target()?.dyn_into::<Element>().ok()?.closest(css).ok()?
}

/// Khối đang bị phóng to hay thu nhỏ bao nhiêu lần so với kích thước thật.
pub fn scale_of(el: &HtmlElement) -> f64 {
    Some(el.get_bounding_client_rect().width() / el.offset_width() as f64).filter(|k| k.is_finite() && *k > 0.0).unwrap_or(1.0)
}

/// Báo bề ngang của vùng chính, lúc hiện ra và mỗi lần nó đổi.
pub fn watch_width(node: NodeRef<html::Main>, w: RwSignal<f64>) {
    Effect::new(move |_| {
        let Some(main) = node.get() else { return };
        let seen = main.clone();
        let read = Closure::<dyn Fn()>::new(move || {
            let now = seen.offset_width() as f64;
            if now > 0.0 && w.try_get_untracked().is_some_and(|w| w != now) {
                w.set(now);
            }
        });
        let Ok(watch) = web_sys::ResizeObserver::new(read.as_ref().unchecked_ref()) else { return };
        watch.observe(&main);
        read.forget();
        on_cleanup(move || watch.disconnect());
    });
}

/// Điện thoại: bàn phím lên thì cuộn cho ô đang gõ nằm phía trên nó.
pub fn keep_in_sight(s: State, e: &ev::FocusEvent) {
    let Some(input) = near(e, "input, textarea").filter(|i| i.get_attribute("type").as_deref() != Some("file")) else { return };
    s.later("see", 320, move || {
        let Some(area) = input.closest("[data-scroll]").ok().flatten().and_then(|a| a.dyn_into::<HtmlElement>().ok()) else { return };
        let (r, b, k) = (input.get_bounding_client_rect(), area.get_bounding_client_rect(), scale_of(&area));
        let (low, high) = ((r.bottom() - b.bottom()) / k + 120.0, (b.top() - r.top()) / k + 16.0);
        let by = if low > 0.0 { low } else if high > 0.0 { -high } else { 0.0 };
        area.set_scroll_top(area.scroll_top() + by as i32);
    });
}

/// Đưa thứ đang chọn vào giữa một dải cuộn ngang.
pub fn center_in_strip(root: &Element) {
    let now = root.query_selector("[data-strip] [aria-current=\"true\"]").ok().flatten().and_then(|e| e.dyn_into::<HtmlElement>().ok());
    if let Some((now, strip)) = now.and_then(|n| n.closest("[data-strip]").ok().flatten().map(|s| (n, s))) {
        strip.set_scroll_left(now.offset_left() - strip.client_width() / 2 + 32);
    }
}

/// Chép chữ vào bộ nhớ tạm. Trả về `false` khi máy không cho.
pub async fn copy_text(text: &str) -> bool {
    wasm_bindgen_futures::JsFuture::from(window().navigator().clipboard().write_text(text)).await.is_ok()
}

/// Lưu chữ thành một file mới trong thư mục Tải về. Trùng tên thì trình duyệt tự thêm số, không đè lên file cũ.
pub fn save_text(name: &str, text: &str) -> bool {
    let how = web_sys::BlobPropertyBag::new();
    how.set_type("text/markdown");
    let parts = js_sys::Array::of1(&text.into());
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &how) else { return false };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return false };
    let Some(a) = document().create_element("a").ok().and_then(|a| a.dyn_into::<web_sys::HtmlAnchorElement>().ok()) else { return false };
    a.set_href(&url);
    a.set_download(name);
    a.click();
    // Bỏ địa chỉ ngay thì có lúc trình duyệt chưa kịp đọc xong.
    set_timeout(move || drop(web_sys::Url::revoke_object_url(&url)), std::time::Duration::from_secs(10));
    true
}
