//! Vài việc nhỏ với phần tử trên trang.
use crate::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// Đưa con trỏ bàn phím tới một nút mà không làm trang nhảy.
pub(crate) fn focus(el: &web_sys::HtmlElement) {
    let calm = web_sys::FocusOptions::new();
    calm.set_prevent_scroll(true);
    let _ = el.focus_with_options(&calm);
}

/// Khối đang bị phóng to hay thu nhỏ bao nhiêu lần, để đổi px trên màn hình thành px của khối.
pub(crate) fn scale_of(el: &web_sys::HtmlElement) -> f64 {
    Some(el.get_bounding_client_rect().width() / el.offset_width() as f64).filter(|k| k.is_finite() && *k > 0.0).unwrap_or(1.0)
}

/// Phần tử vừa bị bấm hay chỉ vào, hoặc cha gần nhất của nó khớp với `find`.
pub(crate) fn near(e: &web_sys::Event, find: &str) -> Option<web_sys::Element> {
    e.target()?.dyn_into::<web_sys::Element>().ok()?.closest(find).ok()?
}

/// Gọi `read` ngay khi khối hiện ra và mỗi lần nó đổi cỡ. Khối mất đi thì thôi.
pub(crate) fn on_resize(node: NodeRef<html::Div>, read: impl Fn(&web_sys::HtmlElement) + Clone + 'static) {
    let watch = StoredValue::new_local(None::<(web_sys::ResizeObserver, Closure<dyn FnMut()>)>);
    let stop = move || {
        if let Some(Some((o, _))) = watch.try_update_value(Option::take) {
            o.disconnect();
        }
    };
    on_cleanup(stop);
    node.on_load(move |el| {
        stop();
        let el: web_sys::HtmlElement = el.unchecked_into();
        read(&el);
        let (seen, read) = (el.clone(), read.clone());
        let run = Closure::<dyn FnMut()>::new(move || read(&seen));
        if let Ok(o) = web_sys::ResizeObserver::new(run.as_ref().unchecked_ref()) {
            o.observe(&el);
            watch.set_value(Some((o, run)));
        }
    });
}

/// Đang gõ dở một chữ có dấu (bộ gõ tiếng Việt), nên Enter và Esc là của bộ gõ.
pub(crate) fn typing(e: &ev::KeyboardEvent) -> bool {
    e.is_composing() || e.key_code() == 229
}
