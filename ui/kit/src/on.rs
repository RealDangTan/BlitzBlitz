//! Việc cần làm khi người dùng bấm, gõ hay chọn. Để trống cũng được, nên component nào cũng dùng riêng lẻ được.

use crate::view::{Fire, Truthy};
use leptos::ev::{self, Event, MouseEvent, PointerEvent};
use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

/// Nhận một hàm, một `Callback`, hoặc không gì cả.
pub struct On<E: 'static = MouseEvent>(Option<Callback<E>>);

impl<E> Clone for On<E> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<E> Copy for On<E> {}

impl<E> Default for On<E> {
    fn default() -> Self {
        On(None)
    }
}

/// Hai nơi gọi khác nhau luôn được coi là khác nhau, để dòng trong danh sách nhận đúng hàm mới.
impl<E> PartialEq for On<E> {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}

impl<E> On<E> {
    pub fn is_set(&self) -> bool {
        self.0.is_some()
    }

    /// Trình duyệt còn bắn `blur`, `focusout` cho một ô vừa bị gỡ, lúc đó hàm đã mất theo màn của nó: bỏ qua.
    pub fn call(&self, e: E) {
        if let Some(f) = self.0 {
            let _ = f.try_run(e);
        }
    }
}

impl<E, F: Fn(E) + Send + Sync + 'static> From<F> for On<E> {
    fn from(f: F) -> Self {
        On(Some(Callback::new(f)))
    }
}

impl<E> From<Callback<E>> for On<E> {
    fn from(f: Callback<E>) -> Self {
        On(Some(f))
    }
}

impl<E: 'static> Fire<E> for On<E> {
    fn fire(&self, e: E) {
        self.call(e);
    }
}

/// Ô nhập: `on:input=fire!(on_text)` gọi với chữ đang có trong ô.
impl Fire<Event> for On<String> {
    fn fire(&self, e: Event) {
        self.call(event_target_value(&e));
    }
}

impl On<MouseEvent> {
    /// Dùng cho thẻ `<a>`: có gắn hàm thì làm việc đó thay vì đi theo link.
    pub fn follow(&self, e: MouseEvent) {
        if self.is_set() {
            e.prevent_default();
            self.call(e);
        }
    }
}

/// Danh sách đưa cho component một signal chứa hàm: gọi hàm đang có lúc bấm.
impl<E: 'static> From<Signal<On<E>>> for On<E> {
    fn from(s: Signal<On<E>>) -> Self {
        On(Some(Callback::new(move |e| s.get_untracked().call(e))))
    }
}

impl<E> Truthy for On<E> {
    fn yes(&self) -> bool {
        self.is_set()
    }
}

/// Theo ngón tay hay chuột từ lúc nhấn tới lúc thả, kể cả khi nó ra ngoài khối.
#[derive(Clone)]
pub struct Drag(Arc<Mutex<Vec<WindowListenerHandle>>>);

impl Drag {
    /// Gọi trong `on:pointerdown`. `go` chạy mỗi lần di, `end` chạy một lần khi thả hoặc bị hệ thống ngắt.
    pub fn start(go: impl Fn(PointerEvent) + 'static, end: impl FnOnce(PointerEvent) + 'static) -> Drag {
        let drag = Drag(Arc::default());
        let end = Rc::new(RefCell::new(Some(end)));
        let finish = {
            let drag = drag.clone();
            move |e| {
                drag.stop();
                if let Some(end) = end.take() {
                    end(e);
                }
            }
        };
        let live = vec![
            window_event_listener(ev::pointermove, go),
            window_event_listener(ev::pointerup, finish.clone()),
            window_event_listener(ev::pointercancel, finish),
        ];
        *drag.0.lock().unwrap_or_else(|e| e.into_inner()) = live;
        drag
    }

    /// Thôi theo dõi mà không gọi `end`, ví dụ khi component biến mất giữa chừng.
    pub fn stop(&self) {
        let live = std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()));
        live.into_iter().for_each(WindowListenerHandle::remove);
    }
}
