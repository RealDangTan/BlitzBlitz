//! Đổi màn và đổi trang con thì cảnh cũ lui ra, cảnh mới vào thay.
//!
//! Phần chạy nằm ở `app/assets/motion.js`, hình dáng của từng hướng ở `data-way` trong `app.css`. Trang mẫu không nạp
//! file đó, nên ở đấy việc đổi chạy thẳng.

use js_sys::{Function, Reflect};
use wasm_bindgen::prelude::*;

/// Cảnh mới tới từ phía nào.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Màn nằm dưới trong Rail.
    Below,
    /// Màn nằm trên trong Rail.
    Above,
    /// Đi sâu vào một trang con, hoặc sang màn bên phải trong TabBar.
    In,
    /// Quay ra, hoặc sang màn bên trái trong TabBar.
    Out,
    /// Sang một chỗ ngang hàng.
    Swap,
    /// Chỉ gập hay mở danh sách bên trái.
    Fold,
}

impl Way {
    fn name(self) -> &'static str {
        match self {
            Way::Below => "below",
            Way::Above => "above",
            Way::In => "in",
            Way::Out => "out",
            Way::Swap => "swap",
            Way::Fold => "fold",
        }
    }
}

/// Đổi cảnh. `change` luôn chạy đúng một lần, nhưng thường là ở khung hình sau, nên thứ gì cần kết quả của nó thì đặt
/// luôn vào trong. Gọi `scene` trong `change` của một `scene` khác thì chạy ngay, và chỉ có một cảnh.
pub fn scene(way: Way, change: impl FnOnce() + 'static) {
    let run = web_sys::window().and_then(|w| Reflect::get(w.as_ref(), &"blitzScene".into()).ok()).and_then(|f| f.dyn_into::<Function>().ok());
    match run {
        Some(run) => {
            let _ = run.call2(&JsValue::NULL, &way.name().into(), &Closure::once_into_js(change));
        }
        None => change(),
    }
}
