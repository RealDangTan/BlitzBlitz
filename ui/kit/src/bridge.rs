//! Cầu nối với phần nền.
//!
//! Trong app, lệnh đi tới phần nền bằng Rust qua Tauri. Mở trong trình duyệt thường (để thử và chụp màn hình) thì
//! [`web`] làm thay, dữ liệu nằm trong localStorage.

use blitz_core::t;
use blitz_core::wire::{Event, Oops};
use js_sys::{Function, Promise, Reflect};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

pub mod api;
pub mod photo;
pub mod web;

/// Có phần nền thật phía sau không.
pub fn is_native() -> bool {
    tauri().is_some()
}

/// Đang chạy trên điện thoại hoặc tablet thật.
pub fn is_android() -> bool {
    on("Android")
}

/// App trên macOS. Trang web mở trong trình duyệt thì không tính.
pub fn is_mac() -> bool {
    is_native() && on("Macintosh")
}

/// App trên Linux: chưa có lớp widget trên desktop.
pub fn is_linux() -> bool {
    is_native() && on("Linux") && !is_android()
}

fn on(system: &str) -> bool {
    web_sys::window().and_then(|w| w.navigator().user_agent().ok()).is_some_and(|a| a.contains(system))
}

fn tauri() -> Option<JsValue> {
    let t = Reflect::get(web_sys::window()?.as_ref(), &"__TAURI__".into()).ok()?;
    (!t.is_undefined()).then_some(t)
}

fn dig(from: &JsValue, path: &[&str]) -> Option<JsValue> {
    path.iter().try_fold(from.clone(), |at, key| Reflect::get(&at, &(*key).into()).ok()).filter(|v| !v.is_undefined())
}

fn broken(e: impl std::fmt::Debug) -> Oops {
    leptos::logging::error!("cầu nối: {e:?}");
    Oops(t!("App vừa gặp lỗi. Thử lại nhé.").into())
}

/// Gọi một lệnh của phần nền. `args` là một object, tên ô viết kiểu Rust.
pub async fn call<T: DeserializeOwned>(command: &'static str, args: impl Serialize) -> Result<T, Oops> {
    let args = serde_json::to_value(args).map_err(broken)?;
    let out = match tauri() {
        Some(t) => native(&t, command, &args).await?,
        None => web::call(command, args).await?,
    };
    serde_json::from_value(out).map_err(broken)
}

async fn native(tauri: &JsValue, command: &str, args: &Value) -> Result<Value, Oops> {
    let invoke: Function = dig(tauri, &["core", "invoke"]).and_then(|f| f.dyn_into().ok()).ok_or_else(|| broken("invoke"))?;
    let args = js_sys::JSON::parse(&args.to_string()).map_err(broken)?;
    let promise: Promise = invoke.call2(&JsValue::NULL, &command.into(), &args).map_err(broken)?.into();
    match JsFuture::from(promise).await {
        Ok(v) if v.is_undefined() || v.is_null() => Ok(Value::Null),
        Ok(v) => {
            let text: String = js_sys::JSON::stringify(&v).map_err(broken)?.into();
            serde_json::from_str(&text).map_err(broken)
        }
        // Phần nền trả lỗi bằng câu nói được cho người dùng.
        Err(e) => Err(e.as_string().map(Oops).unwrap_or_else(|| broken(e))),
    }
}

/// Gửi một mảng byte (ảnh dán vào, đoạn ghi âm) kèm tên. Trả về JSON.
pub async fn send_bytes<T: DeserializeOwned>(command: &'static str, name: &str, bytes: &[u8]) -> Result<T, Oops> {
    let Some(t) = tauri() else {
        return serde_json::from_value(web::bytes(command, name, bytes).await?).map_err(broken);
    };
    let invoke: Function = dig(&t, &["core", "invoke"]).and_then(|f| f.dyn_into().ok()).ok_or_else(|| broken("invoke"))?;
    let options = js_sys::Object::new();
    let headers = js_sys::Object::new();
    // Header chỉ chở được ASCII, tên file tiếng Việt thì không.
    Reflect::set(&headers, &"x-name".into(), &js_sys::encode_uri_component(name)).map_err(broken)?;
    Reflect::set(&options, &"headers".into(), &headers).map_err(broken)?;
    let body: JsValue = if is_android() {
        // Android chỉ chở được JSON. Gửi thẳng các byte thì Tauri đổi mỗi byte thành một số, nặng gấp bốn và phần nền không nhận.
        let text = photo::data_url(&photo::blob(bytes, "")?).await?;
        let pack = js_sys::Object::new();
        Reflect::set(&pack, &"base64".into(), &text.split_once(',').map_or("", |(_, b)| b).into()).map_err(broken)?;
        pack.into()
    } else {
        js_sys::Uint8Array::from(bytes).into()
    };
    let promise: Promise = invoke.call3(&JsValue::NULL, &command.into(), &body, &options).map_err(broken)?.into();
    match JsFuture::from(promise).await {
        Ok(v) => {
            let text: String = js_sys::JSON::stringify(&v).map_err(broken)?.into();
            serde_json::from_str(&text).map_err(broken)
        }
        Err(e) => Err(e.as_string().map(Oops).unwrap_or_else(|| broken(e))),
    }
}

/// Địa chỉ của một ảnh hay file để đưa vào `src`. `path` như `media/<id>` hoặc `file/<project>/<đường dẫn>`.
pub fn url(path: &str) -> String {
    if !is_native() {
        return web::url(path);
    }
    let safe: Vec<String> = path.split('/').map(|p| js_sys::encode_uri_component(p).into()).collect();
    // WebView2 và WebView Android chỉ nhận giao thức riêng dưới dạng một địa chỉ http.
    let base = if is_mac() || is_linux() { "blitz://localhost" } else { "http://blitz.localhost" };
    format!("{base}/{}", safe.join("/"))
}

/// Nghe phần nền báo tin, suốt đời cửa sổ. Xong thì chắc chắn không sót tin nào nữa.
pub async fn listen(f: impl Fn(Event) + 'static) {
    let Some(t) = tauri() else {
        web::listen(Box::new(f));
        return;
    };
    let Some(on) = dig(&t, &["event", "listen"]).and_then(|f| f.dyn_into::<Function>().ok()) else { return };
    let heard = Closure::<dyn Fn(JsValue)>::new(move |e: JsValue| {
        let event = dig(&e, &["payload"])
            .and_then(|p| js_sys::JSON::stringify(&p).ok())
            .and_then(|s| serde_json::from_str(&String::from(s)).ok());
        match event {
            Some(event) => f(event),
            None => leptos::logging::error!("không hiểu tin từ phần nền"),
        }
    });
    // Không ghi rõ cửa sổ thì Tauri đưa luôn cả tin gửi riêng cho cửa sổ khác.
    let options = js_sys::Object::new();
    let _ = Reflect::set(&options, &"target".into(), &window_name().into());
    if let Ok(p) = on.call3(&JsValue::NULL, &"blitz".into(), heard.as_ref(), &options) {
        let _ = JsFuture::from(Promise::from(p)).await;
    }
    heard.forget();
}

/// Tên cửa sổ này: `main`, hoặc `desk-0`, `desk-1`... cho từng màn hình. Trong trình duyệt thì lấy từ `?desk`.
pub fn window_name() -> String {
    let native = web_sys::window()
        .and_then(|w| Reflect::get(w.as_ref(), &"__TAURI_INTERNALS__".into()).ok())
        .and_then(|t| dig(&t, &["metadata", "currentWebview", "label"]))
        .and_then(|l| l.as_string());
    native.unwrap_or_else(|| if web::search().contains("desk") { "desk-0".into() } else { "main".into() })
}
