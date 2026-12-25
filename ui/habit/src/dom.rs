//! Vài việc nhỏ với ô nhập và chỗ cuộn.

use kit::view::calm_motion;
use leptos::ev::FocusEvent;
use leptos::html;
use leptos::prelude::*;
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, HtmlInputElement, HtmlTextAreaElement, ResizeObserver, ScrollBehavior, ScrollToOptions};

/// Đưa con trỏ vào ô nhập, ở cuối chữ đang có, và không làm trang nhảy.
pub fn focus_end(el: &Element) {
    let Some(html) = el.dyn_ref::<HtmlElement>() else { return };
    focus_still(html);
    if let Some(i) = el.dyn_ref::<HtmlInputElement>() {
        let end = i.value().encode_utf16().count() as u32;
        let _ = i.set_selection_range(end, end);
    } else if let Some(t) = el.dyn_ref::<HtmlTextAreaElement>() {
        let end = t.value().encode_utf16().count() as u32;
        let _ = t.set_selection_range(end, end);
    }
}

pub fn focus_still(el: &HtmlElement) {
    let how = web_sys::FocusOptions::new();
    how.set_prevent_scroll(true);
    let _ = el.focus_with_options(&how);
}

/// Chọn cả màn đang chứa `el`, để phím tắt của màn ăn ngay.
pub fn focus_screen(el: &HtmlElement) {
    if let Some(root) = el.closest("[data-screen]").ok().flatten().and_then(|r| r.dyn_into::<HtmlElement>().ok()) {
        focus_still(&root);
    }
}

/// Điện thoại: bàn phím vừa lên thì cuộn cho thấy ô đang gõ. Lưới icon có ô tìm nên kéo cả lưới vào tầm mắt.
pub fn keep_near(e: FocusEvent) {
    let Some(el) = e.target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) else { return };
    if !matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA") {
        return;
    }
    let look = move || {
        let Some(area) = el.closest("[data-scroll]").ok().flatten().and_then(|b| b.dyn_into::<HtmlElement>().ok()) else { return };
        let book = el.closest("[role=\"group\"][aria-label=\"Icon\"]").ok().flatten();
        let (b, r) = (area.get_bounding_client_rect(), book.as_ref().unwrap_or(&el).get_bounding_client_rect());
        let zoom = zoom_of(&area);
        let (top, bottom) = ((r.top() - b.top()) / zoom, (r.bottom() - b.top()) / zoom);
        let (seen, now) = (f64::from(area.client_height()), area.scroll_top());
        if book.is_some() || top < 10.0 {
            area.set_scroll_top(now + (top - 12.0) as i32);
        } else if bottom > seen - 80.0 {
            area.set_scroll_top(now + (bottom - seen + 100.0) as i32);
        }
    };
    set_timeout(look, Duration::from_millis(240));
}

/// Một phần vừa mở ra mà còn khuất thì cuộn vừa đủ để thấy nó, không để nó nằm dưới hàng nút ở chân form. Nó cao hơn chỗ
/// trống thì cho thấy từ đầu của nó.
pub fn show_opened(block: NodeRef<html::Div>) {
    request_animation_frame(move || {
        let Some(el) = block.try_get_untracked().flatten() else { return };
        let Some(area) = el.closest("[data-scroll], .habit-form form").ok().flatten().and_then(|a| a.dyn_into::<HtmlElement>().ok()) else { return };
        let (a, r) = (area.get_bounding_client_rect(), el.get_bounding_client_rect());
        let foot = area.query_selector("[data-next]").ok().flatten();
        let end = foot.map_or(a.bottom(), |f| f.get_bounding_client_rect().top()) - 20.0;
        let zoom = zoom_of(&area);
        let by = ((r.bottom() - end).max(0.0) / zoom).min((r.top() - a.top()) / zoom - 12.0);
        if by.abs() < 1.0 {
            return;
        }
        let to = ScrollToOptions::new();
        to.set_top(f64::from(area.scroll_top()) + by);
        to.set_behavior(if calm_motion() { ScrollBehavior::Instant } else { ScrollBehavior::Smooth });
        area.scroll_to_with_scroll_to_options(&to);
    });
}

/// Khối đang bị phóng to hay thu nhỏ bao nhiêu lần, để đổi px trên màn hình thành px của khối.
pub fn zoom_of(el: &HtmlElement) -> f64 {
    Some(el.get_bounding_client_rect().width() / f64::from(el.offset_width())).filter(|k| k.is_finite() && *k > 0.0).unwrap_or(1.0)
}

/// Phần tử của sự kiện này, hoặc cha gần nhất của nó khớp với `find`.
pub fn closest(e: &web_sys::Event, find: &str) -> Option<Element> {
    e.target()?.dyn_into::<Element>().ok()?.closest(find).ok()?
}

/// Đang gõ dở một chữ có dấu (bộ gõ tiếng Việt), nên Enter và Esc là của bộ gõ.
pub fn half_typed(e: &web_sys::KeyboardEvent) -> bool {
    e.is_composing() || e.key_code() == 229
}

/// Gọi `f` mỗi lần khối đổi cỡ, tới khi nơi gọi biến mất. Trình duyệt tự gọi lần đầu ngay sau khi khối hiện ra.
pub fn on_resize(el: &Element, f: impl Fn() + 'static) {
    let run = Closure::<dyn FnMut()>::new(f);
    let Ok(watch) = ResizeObserver::new(run.as_ref().unchecked_ref()) else { return };
    watch.observe(el);
    let live = StoredValue::new_local((watch, run));
    on_cleanup(move || {
        live.try_with_value(|(watch, _)| watch.disconnect());
    });
}

/// Màu vừa chọn trên bảng màu.
pub fn to_hue(name: &str) -> blitz_core::Hue {
    blitz_core::Hue::parse(name).unwrap_or(blitz_core::Hue::Coral)
}
