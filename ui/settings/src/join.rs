//! Nối máy này vào nhóm máy đang có, bằng cách quét mã hay dán mã. Màn chào và trang Máy cùng dùng.

use crate::prelude::*;
use crate::scan::Scanner;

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
    // PC thì hiện mã cho máy khác quét, nên chỉ máy cầm tay mới cần camera.
    let touch = Frame::here().touch;
    let scanning = RwSignal::new(false);
    let scan = On::from(move |_| {
        trouble.set(String::new());
        scanning.set(true);
    });
    let found = move |text: String| {
        scanning.set(false);
        code.set(text);
        join();
    };
    let shut = move |why: String| {
        scanning.set(false);
        trouble.set(why);
    };
    let form = calc(move || if scanning.get() { "none" } else { "block" });
    let act = calc(move || if busy.get() { t!("Đang nối") } else { t!("Nối máy này") }.to_owned());
    let closes = on_close.is_set();
    view! {
        <Show when=yes!(scanning)>
            <Scanner on_found=found on_close=shut />
        </Show>
        <div style=css!("display: {}", form)>
            <p style="margin: 0; font: 700 15px/1.5 Nunito, sans-serif; color: var(--ink-2); text-wrap: pretty">
                {if touch {
                    t!("Trên máy đang có dữ liệu, mở Cài đặt, vào Máy và sao lưu rồi bấm Thêm máy. Quét mã QR hiện ra, hoặc dán mã bằng chữ.")
                } else {
                    t!("Trên máy đang có dữ liệu, mở Cài đặt, vào Máy và sao lưu rồi bấm Thêm máy. Chép mã bằng chữ ở đó và dán vào đây.")
                }}
            </p>
            {touch.then(|| view! {
                <div style="margin-top: 14px">
                    <Button label=t!("Quét mã QR") kind="primary" icon="camera" on_press=scan />
                </div>
            })}
            <div style="margin-top: 12px">
                <Field label=t!("Mã ghép máy") hint=t!("Dán mã vào đây") value=code on_enter=move |()| join() />
            </div>
            <p aria-live="polite" style="margin: 8px 4px 0; min-height: 21px; font: 700 15px/1.4 Nunito, sans-serif; color: var(--blue-2)">
                <span>{txt!(trouble)}</span>
            </p>
            <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 10px">
                <Button label=act kind=if touch { "soft" } else { "primary" } icon="link" on_press=On::from(move |_| join()) />
                {closes.then(|| view! { <Button label=t!("Đóng") kind="soft" on_press=on_close /> })}
            </div>
        </div>
    }
}
