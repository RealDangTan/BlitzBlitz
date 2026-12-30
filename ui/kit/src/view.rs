//! Cú pháp ngắn cho `view!`, để một component đọc giống hệt bản vẽ của nó.
//!
//! | Trên bản vẽ | Ở đây |
//! |---|---|
//! | `{{ label }}`, `{{ m.label }}` | `{txt!(label)}`, `{txt!(m.label)}` |
//! | `aria-pressed="{{ on }}"` | `aria-pressed=at!(on)` |
//! | `style="width: {{ w }}px"` | `style=css!("width: {}px", w)` |
//! | `<sc-if value="{{ on }}">` | `<Show when=yes!(on)>` |
//! | `onClick="{{ onPress }}"` | `on:click=fire!(on_press)` |
//! | `icon="{{ m.icon }}"` | `icon=sig!(m.icon)` |
//!
//! `label` là một signal; `m` là signal của một dòng trong [`Each`](crate::each::Each).

use blitz_core::t;
use leptos::prelude::*;
use std::sync::Arc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

/// Đọc một signal, hoặc một ô của giá trị trong signal.
#[macro_export]
macro_rules! read {
    ($v:ident) => { $v.get() };
    ($v:ident . $($f:ident).+) => { $v.with(|x| x.$($f).+.clone()) };
}

#[macro_export]
macro_rules! txt {
    ($($p:ident).+) => { move || $crate::view::Text::text(&$crate::read!($($p).+)) };
}

#[macro_export]
macro_rules! at {
    ($($p:ident).+) => { move || $crate::view::Text::attr(&$crate::read!($($p).+)) };
}

#[macro_export]
macro_rules! yes {
    ($($p:ident).+) => { move || $crate::view::Truthy::yes(&$crate::read!($($p).+)) };
}

#[macro_export]
macro_rules! css {
    ($fmt:literal $(, $($p:ident).+)* $(,)?) => {
        move || format!($fmt $(, $crate::view::Text::text(&$crate::read!($($p).+)))*)
    };
}

#[macro_export]
macro_rules! sig {
    ($($p:ident).+) => { ::leptos::prelude::Signal::derive(move || $crate::read!($($p).+)) };
}

#[macro_export]
macro_rules! fire {
    ($v:ident) => { move |e| $crate::view::Fire::fire(&$v, e) };
    ($v:ident . $($f:ident).+) => {
        move |e| $crate::view::Fire::fire(&$v.with_untracked(|x| x.$($f).+.clone()), e)
    };
}

/// Giá trị hiện được trên màn hình.
pub trait Text {
    fn text(&self) -> String;
    /// Như React: thiếu giá trị thì không có thuộc tính đó.
    fn attr(&self) -> Option<String> {
        Some(self.text())
    }
}

macro_rules! by_display {
    ($($t:ty),+) => { $(impl Text for $t { fn text(&self) -> String { self.to_string() } })+ };
}
by_display!(String, &'static str, bool, f64, i32, i64, u8, u16, u32, u64, usize, Arc<str>);

impl Text for blitz_core::Hue {
    fn text(&self) -> String {
        self.as_str().to_owned()
    }
}

impl Text for blitz_core::Priority {
    fn text(&self) -> String {
        self.as_str().to_owned()
    }
}

impl<T: Text> Text for Option<T> {
    fn text(&self) -> String {
        self.as_ref().map(Text::text).unwrap_or_default()
    }
    fn attr(&self) -> Option<String> {
        self.as_ref().map(Text::text)
    }
}

/// "Có gì đó" theo nghĩa của JavaScript: chuỗi trống, số 0 và danh sách trống là không.
/// Khác JavaScript ở một chỗ: danh sách trống cũng là không, vì bản vẽ luôn kiểm bằng `.length`.
pub trait Truthy {
    fn yes(&self) -> bool;
}

impl Truthy for bool {
    fn yes(&self) -> bool {
        *self
    }
}
impl Truthy for String {
    fn yes(&self) -> bool {
        !self.is_empty()
    }
}
impl Truthy for &'static str {
    fn yes(&self) -> bool {
        !self.is_empty()
    }
}
impl Truthy for f64 {
    fn yes(&self) -> bool {
        *self != 0.0
    }
}
impl Truthy for usize {
    fn yes(&self) -> bool {
        *self != 0
    }
}
impl<T> Truthy for Option<T> {
    fn yes(&self) -> bool {
        self.is_some()
    }
}
impl<T> Truthy for Vec<T> {
    fn yes(&self) -> bool {
        !self.is_empty()
    }
}

/// Gọi một Callback, kể cả khi nơi dùng component không đưa vào.
pub trait Fire<E> {
    fn fire(&self, e: E);
}

impl<E: 'static> Fire<E> for Callback<E> {
    fn fire(&self, e: E) {
        let _ = self.try_run(e);
    }
}

impl<E: 'static> Fire<E> for Option<Callback<E>> {
    fn fire(&self, e: E) {
        if let Some(f) = self {
            let _ = f.try_run(e);
        }
    }
}

/// Một giá trị tính từ các signal khác. Tính lại mỗi lần đọc; phép tính nặng thì dùng `Memo::new`.
pub fn calc<T: Send + Sync + 'static>(f: impl Fn() -> T + Send + Sync + 'static) -> Signal<T> {
    Signal::derive(f)
}

/// Con trỏ bàn phím đã ra hẳn khỏi khối, không phải chỉ chuyển sang nút khác bên trong. Dùng với `on:focusout`.
pub fn focus_left(e: &leptos::ev::FocusEvent) -> bool {
    let inside = |block: web_sys::EventTarget| {
        let to = e.related_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        block.dyn_into::<web_sys::Node>().is_ok_and(|b| b.contains(to.as_ref()))
    };
    !e.current_target().is_some_and(inside)
}

/// Cú bấm rơi vào thẻ mà không trúng nút nào bên trong, để cả thẻ bấm được chứ không chỉ chữ. Tick xong thì hình trong
/// nút đã được thay, chỗ vừa bấm không còn trên trang nữa; đó vẫn là bấm nút.
pub fn off_button(e: &leptos::ev::MouseEvent) -> bool {
    let on = event_target::<web_sys::Element>(e);
    on.is_connected() && on.closest("button,a").is_ok_and(|b| b.is_none())
}

/// Phần tử của sự kiện này, hoặc cha gần nhất của nó khớp với `find`.
pub fn closest(e: &web_sys::Event, find: &str) -> Option<web_sys::Element> {
    e.target()?.dyn_into::<web_sys::Element>().ok()?.closest(find).ok()?
}

/// Đang gõ dở một chữ có dấu (bộ gõ tiếng Việt), nên Enter và Esc là của bộ gõ.
pub fn half_typed(e: &web_sys::KeyboardEvent) -> bool {
    e.is_composing() || e.key_code() == 229
}

/// Như `&'static str`, viết qua tên này để serde không đòi mượn chữ từ JSON. Đi cùng [`word`].
pub type Word = &'static str;

/// Đọc một chữ cố định (`hue`, `kind`...) từ JSON: `#[serde(deserialize_with = "kit::view::word")] hue: Word`.
/// Chữ đọc vào nằm lại trong bộ nhớ, nên chỉ dùng cho trang trưng bày.
pub fn word<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Word, D::Error> {
    <String as serde::Deserialize>::deserialize(d).map(|s| &*s.leak())
}

/// `el.animate(frames, options)` của trình duyệt, hai tham số viết bằng `json!` như trên bản vẽ.
pub fn animate(el: &web_sys::Element, frames: serde_json::Value, options: serde_json::Value) -> Option<web_sys::Animation> {
    let js = |v: serde_json::Value| js_sys::JSON::parse(&v.to_string()).ok();
    let run: js_sys::Function = js_sys::Reflect::get(el, &"animate".into()).ok()?.dyn_into().ok()?;
    run.call2(el, &js(frames)?, &js(options)?).ok()?.dyn_into().ok()
}

/// Làm một việc khi hoạt ảnh chạy tới nơi. Hoạt ảnh bị hủy giữa chừng thì không gọi.
pub fn on_finish(run: &web_sys::Animation, f: impl FnOnce() + 'static) {
    run.set_onfinish(Some(Closure::once_into_js(f).unchecked_ref()));
}

/// Người dùng đã tắt hiệu ứng chuyển động, trong máy hoặc trong Cài đặt của app.
pub fn calm_motion() -> bool {
    let ours = document().document_element().is_some_and(|e| e.has_attribute("data-calm"));
    ours || window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
}

/// Rung điện thoại: rung, nghỉ, rung…, mỗi số là số mili giây. Để trống là thôi rung. Máy không rung được thì không làm gì.
pub fn buzz(beats: &[u32]) {
    let Ok(nav) = js_sys::Reflect::get(&window(), &"navigator".into()) else { return };
    let vibrate = js_sys::Reflect::get(&nav, &"vibrate".into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    if let Some(f) = vibrate {
        let beats: js_sys::Array = beats.iter().map(|ms| wasm_bindgen::JsValue::from(*ms)).collect();
        let _ = f.call1(&nav, &beats);
    }
}

/// Chép chữ vào bộ nhớ tạm của máy. Trả về `false` khi máy không cho. Gọi ngay trong cú bấm, vì trình duyệt chỉ cho chép khi
/// người dùng vừa bấm.
pub fn to_clipboard(text: &str) -> impl Future<Output = bool> + use<> {
    let (work, text) = (window().navigator().clipboard().write_text(text), text.to_owned());
    async move { wasm_bindgen_futures::JsFuture::from(work).await.is_ok() || copy_hidden(&text).unwrap_or(false) }
}

/// Khung web của Android luôn từ chối cách trên. Cách cũ thì nó cho: chọn một dòng chữ không ai thấy rồi ra lệnh chép.
fn copy_hidden(text: &str) -> Option<bool> {
    let page = document();
    let line = page.create_element("span").ok()?;
    line.set_text_content(Some(text));
    line.set_attribute("style", "all: unset; position: fixed; top: 0; clip: rect(0, 0, 0, 0); white-space: pre; -webkit-user-select: text; user-select: text").ok()?;
    // Chỉ đưa chữ trơn, và không để màn Board tưởng người dùng đang chép món trên board.
    let words = text.to_owned();
    let give = Closure::<dyn Fn(web_sys::ClipboardEvent)>::new(move |e: web_sys::ClipboardEvent| {
        e.stop_propagation();
        if let Some(data) = e.clipboard_data() {
            let _ = data.set_data("text/plain", &words);
            e.prevent_default();
        }
    });
    line.add_event_listener_with_callback("copy", give.as_ref().unchecked_ref()).ok()?;
    let picked = page.get_selection().ok()??;
    page.body()?.append_child(&line).ok()?;
    let _ = picked.select_all_children(&line);
    let done = page.unchecked_ref::<web_sys::HtmlDocument>().exec_command("copy").unwrap_or(false);
    let _ = picked.remove_all_ranges();
    line.remove();
    Some(done)
}

/// Lưu một file vào thư mục Tải về. Khung web của Android không tự lưu được, ở đó dùng
/// [`picture_save`](crate::bridge::api::picture_save). Trùng tên thì trình duyệt tự thêm số, không đè lên file cũ.
pub fn to_downloads(name: &str, file: &web_sys::Blob) -> bool {
    let Ok(url) = web_sys::Url::create_object_url_with_blob(file) else { return false };
    let Some(a) = document().create_element("a").ok().and_then(|a| a.dyn_into::<web_sys::HtmlElement>().ok()) else { return false };
    let ready = a.set_attribute("href", &url).is_ok() && a.set_attribute("download", name).is_ok();
    if ready {
        a.click();
    }
    // Bỏ địa chỉ ngay thì có lúc trình duyệt chưa kịp đọc xong.
    set_timeout(move || drop(web_sys::Url::revoke_object_url(&url)), std::time::Duration::from_secs(30));
    ready
}

/// Đồng hồ để đo khoảng cách giữa hai lần bấm, tính bằng mili giây từ lúc mở trang.
pub fn clock_ms() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

/// Bắt một sự kiện trước khi nó tới màn hình. Bỏ đi thì thôi bắt.
pub struct Catch(&'static str, Closure<dyn FnMut(web_sys::Event)>);

impl Catch {
    pub fn new(name: &'static str, f: impl FnMut(web_sys::Event) + 'static) -> Catch {
        let run = Closure::<dyn FnMut(web_sys::Event)>::new(f);
        let _ = window().add_event_listener_with_callback_and_bool(name, run.as_ref().unchecked_ref(), true);
        Catch(name, run)
    }
}

impl Drop for Catch {
    fn drop(&mut self) {
        let _ = window().remove_event_listener_with_callback_and_bool(self.0, self.1.as_ref().unchecked_ref(), true);
    }
}

/// Bánh lăn vừa lăn bao xa, tính bằng điểm ảnh. Có chuột báo theo dòng hoặc theo trang.
pub fn wheel_step(e: &web_sys::WheelEvent) -> (f64, f64) {
    let unit = match e.delta_mode() {
        web_sys::WheelEvent::DOM_DELTA_LINE => 33.0,
        web_sys::WheelEvent::DOM_DELTA_PAGE => 400.0,
        _ => 1.0,
    };
    (e.delta_x() * unit, e.delta_y() * unit)
}

/// Tên tiếng Việt của một màu.
pub fn hue_name(hue: &str) -> &'static str {
    match hue {
        "yellow" => t!("Vàng"),
        "sky" => t!("Xanh trời"),
        "coral" => t!("Cam"),
        "grape" => t!("Tím"),
        "mint" => t!("Xanh lá"),
        "pink" => t!("Hồng"),
        _ => t!("Xám"),
    }
}
