//! Vài việc nhỏ với trang web mà board cần.

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Blob, DragEvent, Element, EventTarget, File, FileList, FocusOptions, HtmlElement};

pub fn files_in(list: Option<FileList>) -> Vec<File> {
    list.map(|l| (0..l.length()).filter_map(|i| l.item(i)).collect()).unwrap_or_default()
}

/// Các file vừa được thả vào.
pub fn dropped_files(e: &DragEvent) -> Vec<File> {
    files_in(e.data_transfer().and_then(|d| d.files()))
}

/// Đưa bàn phím vào mà không làm trang cuộn theo.
pub fn focus(el: &HtmlElement) {
    let how = FocusOptions::new();
    how.set_prevent_scroll(true);
    let _ = el.focus_with_options(&how);
}

/// Báo cỡ của một khối mỗi khi nó đổi, tính bằng điểm ảnh của trang.
pub fn on_resize(node: NodeRef<html::Div>, f: impl Fn(f64, f64) + Copy + 'static) {
    Effect::new(move |_| {
        let Some(el) = node.get() else { return };
        let seen = el.clone();
        let read = Closure::<dyn Fn()>::new(move || f(seen.offset_width() as f64, seen.offset_height() as f64));
        let Ok(watch) = web_sys::ResizeObserver::new(read.as_ref().unchecked_ref()) else { return };
        watch.observe(&el);
        read.forget();
        on_cleanup(move || watch.disconnect());
    });
}

/// Cỡ của một đoạn chữ viết theo kiểu `look`, xuống dòng khi rộng quá `most`. Đo thử ở trong `home` để ăn đúng phông.
pub fn text_size(home: &HtmlElement, text: &str, look: &str, most: f64) -> Option<(f64, f64)> {
    let el: HtmlElement = document().create_element("div").ok()?.dyn_into().ok()?;
    let place = "position: absolute; left: 0; top: 0; visibility: hidden; pointer-events: none; width: max-content; white-space: pre-wrap; overflow-wrap: anywhere";
    el.set_attribute("style", &format!("{place}; max-width: {most}px; {look}")).ok()?;
    // Dòng cuối còn trống thì trình duyệt bỏ qua, nên thêm một ký tự không bề ngang.
    el.set_text_content(Some(&if text.ends_with('\n') { format!("{text}\u{200b}") } else { text.to_owned() }));
    home.append_child(&el).ok()?;
    let size = (f64::from(el.offset_width()), f64::from(el.offset_height()));
    el.remove();
    (size.1 > 0.0).then_some(size)
}

/// Lưu một file vào thư mục Tải về. Trùng tên thì trình duyệt tự thêm số, không đè lên file cũ.
pub fn save(name: &str, file: &Blob) -> bool {
    let Ok(url) = web_sys::Url::create_object_url_with_blob(file) else { return false };
    let Some(a) = document().create_element("a").ok().and_then(|a| a.dyn_into::<HtmlElement>().ok()) else { return false };
    let ready = a.set_attribute("href", &url).is_ok() && a.set_attribute("download", name).is_ok();
    if ready {
        a.click();
    }
    // Bỏ địa chỉ ngay thì có lúc trình duyệt chưa kịp đọc xong.
    set_timeout(move || drop(web_sys::Url::revoke_object_url(&url)), std::time::Duration::from_secs(30));
    ready
}

pub fn element(t: Option<EventTarget>) -> Option<Element> {
    t?.dyn_into().ok()
}
