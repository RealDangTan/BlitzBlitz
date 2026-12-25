//! Nút Back của điện thoại đóng thứ đang mở trên cùng, thay vì thoát app.

use crate::on::On;
use crate::screen::Frame;
use leptos::{html, prelude::*};
use std::cell::{Cell, RefCell};
use std::time::Duration;
use wasm_bindgen::JsValue;

thread_local! {
    static OPEN: RefCell<Vec<(u32, On<()>)>> = const { RefCell::new(Vec::new()) };
    /// Số trang đã thêm vào lịch sử của trình duyệt. Android chỉ gọi Back vào trang khi còn trang để lùi.
    static DEPTH: Cell<i32> = const { Cell::new(0) };
    static OURS: Cell<u32> = const { Cell::new(0) };
    static NEXT: Cell<u32> = const { Cell::new(0) };
}

/// Gọi khi dựng một tấm trượt, một trang riêng hay một ngăn kéo: Back sẽ gọi `close`. Tự gỡ khi nó biến mất.
/// Trên PC thì không làm gì.
pub fn back_closes(close: impl Into<On<()>>) {
    let frame = Frame::here();
    if !frame.touch || frame.fake_keys > 0.0 {
        return;
    }
    let id = NEXT.get();
    NEXT.set(id + 1);
    if id == 0 {
        window_event_listener_untyped("popstate", |_| popped());
    }
    OPEN.with_borrow_mut(|o| o.push((id, close.into())));
    settle();
    on_cleanup(move || {
        OPEN.with_borrow_mut(|o| o.retain(|(i, _)| *i != id));
        settle();
    });
}

/// Như [`back_closes`], cho component nhận việc đóng dưới dạng một lần bấm.
pub fn back_presses(close: On) {
    back_closes(move |()| {
        if let Ok(e) = web_sys::MouseEvent::new("click") {
            close.call(e);
        }
    });
}

/// Tablet nằm ngang dùng bố cục máy tính, nơi mọi thứ mở ra đều đóng bằng phím Esc. Khi `open` thì Back làm thay phím đó,
/// mỗi lần đóng một thứ. Ở bố cục điện thoại thì không làm gì, vì từng tấm và từng trang tự lo.
pub fn back_escapes(root: NodeRef<html::Div>, open: impl Fn() -> bool + Send + Sync + 'static) -> impl IntoView {
    let frame = Frame::here();
    let on = Memo::new(move |_| frame.touch && !frame.phone && open());
    let escape = move |()| {
        let Some(root) = root.try_get_untracked().flatten() else { return };
        let how = web_sys::KeyboardEventInit::new();
        how.set_key("Escape");
        how.set_bubbles(true);
        how.set_cancelable(true);
        if let Ok(e) = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &how) {
            let _ = root.dispatch_event(&e);
        }
    };
    move || on.get().then(|| back_closes(escape))
}

fn popped() {
    if OURS.get() > 0 {
        OURS.set(OURS.get() - 1);
        return;
    }
    DEPTH.set(DEPTH.get() - 1);
    // Chưa gỡ khỏi danh sách: nơi nào từ chối đóng thì lần Back sau vẫn hỏi lại nó, không thoát app.
    if let Some(close) = OPEN.with_borrow(|o| o.last().map(|(_, close)| *close)) {
        close.call(());
    }
    settle();
}

/// Cho số trang trong lịch sử khớp với số thứ đang mở. Đợi một nhịp, vì đóng tấm này rồi mở tấm kia ngay thì
/// không cần đụng tới lịch sử.
fn settle() {
    set_timeout(
        || {
            let want = OPEN.with_borrow(Vec::len) as i32;
            let extra = DEPTH.get() - want;
            let Ok(history) = window().history() else { return };
            DEPTH.set(want);
            if extra > 0 {
                OURS.set(OURS.get() + 1);
                let _ = history.go_with_delta(-extra);
            }
            for _ in extra..0 {
                let _ = history.push_state(&JsValue::NULL, "");
            }
        },
        Duration::from_millis(30),
    );
}
