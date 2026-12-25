//! Ô nhập mã ghép để nối máy này vào nhóm máy đang có. Màn chào và trang Máy cùng dùng.

use crate::prelude::*;
use js_sys::{Array, Function, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// Ô nhập một dòng.
#[component]
pub(crate) fn Field(
    label: &'static str,
    #[prop(optional)] hint: &'static str,
    value: RwSignal<String>,
    #[prop(default = 200)] most: u32,
    /// Khóa hay mã: không hiện chữ ra màn.
    #[prop(optional)]
    secret: bool,
    #[prop(into)] on_enter: On<()>,
) -> impl IntoView {
    let enter = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            e.prevent_default();
            on_enter.call(());
        }
    };
    view! {
        <input type=if secret { "password" } else { "text" } aria-label=label placeholder=hint maxlength=most autocomplete="off" autocapitalize="off" spellcheck="false" prop:value=txt!(value)
            on:input=move |e| value.set(event_target_value(&e)) on:keydown=enter
            style="width: 100%; height: 50px; box-sizing: border-box; padding: 0 16px; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 4px; border-radius: 14px; outline-color: var(--blue); color: var(--ink); font: 800 16px/1.3 Nunito, sans-serif" />
    }
}

/// Bộ đọc mã QR có sẵn của trình duyệt. Android có, Windows không.
fn reader() -> Option<Function> {
    Reflect::get(&window(), &"BarcodeDetector".into()).ok()?.dyn_into().ok()
}

/// Chữ trong mã QR của một tấm ảnh.
async fn read_qr(photo: &web_sys::File) -> Result<Option<String>, JsValue> {
    let Some(reader) = reader() else { return Ok(None) };
    let options = js_sys::Object::new();
    Reflect::set(&options, &"formats".into(), &Array::of1(&"qr_code".into()))?;
    let reader = Reflect::construct(&reader, &Array::of1(&options))?;
    let image = JsFuture::from(window().create_image_bitmap_with_blob(photo)?).await?;
    let detect: Function = Reflect::get(&reader, &"detect".into())?.dyn_into()?;
    let found: Promise = detect.call1(&reader, &image)?.dyn_into()?;
    let found: Array = JsFuture::from(found).await?.dyn_into()?;
    let first = found.iter().next();
    Ok(first.and_then(|code| Reflect::get(&code, &"rawValue".into()).ok()?.as_string()))
}

#[component]
pub(crate) fn JoinForm(
    /// Đã nối xong; dữ liệu bắt đầu về.
    #[prop(into)]
    on_join: On<()>,
    #[prop(into, optional)] on_close: On,
) -> impl IntoView {
    let code = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    // Báo ngay dưới ô nhập, vì màn chào không có chỗ hiện lời báo khác.
    let trouble = RwSignal::new(String::new());
    let join = move || {
        let text = code.with_untracked(|c| c.trim().to_owned());
        if busy.get_untracked() {
            return;
        }
        if text.is_empty() {
            trouble.set(t!("Bạn dán mã ghép của máy kia vào nhé.").into());
            return;
        }
        trouble.set(String::new());
        busy.set(true);
        spawn_local(async move {
            let done = api::pair_join(&text).await;
            busy.set(false);
            match done {
                Ok(()) => on_join.call(()),
                Err(e) => trouble.set(e.0),
            }
        });
    };
    let camera = NodeRef::<html::Input>::new();
    let shoot = move |_: ev::MouseEvent| {
        if let Some(input) = camera.get_untracked() {
            input.click();
        }
    };
    let shot = move |e: ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&e);
        let Some(photo) = input.files().and_then(|f| f.get(0)) else { return };
        // Chụp lại đúng tấm đó thì trình duyệt vẫn phải báo.
        input.set_value("");
        spawn_local(async move {
            match read_qr(&photo).await {
                Ok(Some(text)) => {
                    code.set(text);
                    join();
                }
                _ => trouble.set(t!("Chưa thấy mã trong ảnh. Bạn chụp gần và rõ hơn nhé.").into()),
            }
        });
    };
    let scan = reader().is_some();
    let act = calc(move || if busy.get() { t!("Đang nối") } else { t!("Nối máy này") }.to_owned());
    let closes = on_close.is_set();
    view! {
        <p style="margin: 0; font: 700 15px/1.5 Nunito, sans-serif; color: var(--ink-2); text-wrap: pretty">
            {if scan {
                t!("Trên máy đang có dữ liệu, mở Cài đặt, vào Máy và sao lưu rồi bấm Thêm máy. Chụp mã QR hiện ra, hoặc dán mã bằng chữ.")
            } else {
                t!("Trên máy đang có dữ liệu, mở Cài đặt, vào Máy và sao lưu rồi bấm Thêm máy. Chép mã bằng chữ ở đó và dán vào đây.")
            }}
        </p>
        <div style="margin-top: 12px">
            <Field label=t!("Mã ghép máy") hint=t!("Dán mã vào đây") value=code on_enter=move |()| join() />
        </div>
        <p aria-live="polite" style="margin: 8px 4px 0; min-height: 21px; font: 700 15px/1.4 Nunito, sans-serif; color: var(--blue-2)">
            <span>{txt!(trouble)}</span>
        </p>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 10px">
            {scan.then(|| view! {
                <Button label=t!("Chụp mã QR") kind="soft" icon="camera" on_press=shoot />
                <input type="file" accept="image/*" capture="environment" aria-label=t!("Ảnh có mã QR") tabindex="-1" node_ref=camera on:change=shot style="display: none" />
            })}
            <Button label=act kind="primary" icon="link" on_press=On::from(move |_| join()) />
            {closes.then(|| view! { <Button label=t!("Đóng") kind="soft" on_press=on_close /> })}
        </div>
    }
}
