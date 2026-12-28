//! Từ PairCard.dc.html của bản vẽ.
use crate::prelude::*;
use ::parts::QrSheet;

#[component]
pub fn PairCard(
    /// Mã của phần nền. Trống thì khung QR để trắng.
    #[prop(into, optional)] code: Signal<PairCode>,
    #[prop(into, default = t!("Mã QR để nối máy").into())] say: Signal<String>,
    #[prop(into, optional)] on_copy: On,
    #[prop(into, optional)] on_close: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let size = calc(move || if phone.get() { 220 } else { 168 });
    let lay = calc(move || if phone.get() { "display: flex; flex-direction: column; align-items: center; gap: 18px; padding: 6px 0 0" } else { "display: flex; align-items: center; gap: 28px; padding: 18px 0" });
    let text = sig!(code.text);
    let has_text = calc(move || !text.with(String::is_empty));
    view! {
        <div>
            <div style=at!(lay)>
                <QrSheet svg=sig!(code.svg) size=size say=say />
                <Show when=yes!(phone)>
                    <ol style="align-self: stretch; margin: 0; padding-left: 26px; font: 700 16px/1.6 Nunito, sans-serif; color: var(--ink-2)">
                        <li>
                            {t!("Mở BlitzBlitz trên máy kia.")}
                        </li>
                        <li>
                            {t!("Chọn nối máy rồi quét mã này.")}
                        </li>
                    </ol>
                    <Show when=yes!(has_text)>
                        <div style="align-self: stretch">
                            <CodeText text=text on_copy=on_copy />
                        </div>
                    </Show>
                </Show>
                <Show when=yes!(desk)>
                    <div style="flex: 1; min-width: 0">
                        <h4 style="margin: 0; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            {t!("Nối thêm một máy")}
                        </h4>
                        <ol style="margin: 8px 0 14px; padding-left: 22px; font: 700 15px/1.6 Nunito, sans-serif; color: var(--ink-2)">
                            <li>
                                {t!("Mở BlitzBlitz trên máy kia.")}
                            </li>
                            <li>
                                {t!("Bấm “Nối với PC”.")}
                            </li>
                            <li>
                                {t!("Quét mã này.")}
                            </li>
                        </ol>
                        <Show when=yes!(has_text)>
                            <div style="margin-bottom: 14px">
                                <CodeText text=text on_copy=on_copy />
                            </div>
                        </Show>
                        <Button label=t!("Đóng") kind="soft" on_press=on_close />
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// Mã bằng chữ, cho máy không có máy ảnh.
#[component]
fn CodeText(text: Signal<String>, on_copy: On) -> impl IntoView {
    view! {
        <p style="margin: 0; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid); text-wrap: pretty">
            {t!("Không quét được thì chép mã này sang máy kia. Ai có mã cũng đọc được dữ liệu của bạn, nên chỉ đưa cho máy của bạn.")}
        </p>
        <div style="margin: 8px 0 10px; box-sizing: border-box; padding: 9px 12px; background: var(--soft); border-radius: 12px; font: 800 13px/1.5 Nunito, sans-serif; color: var(--ink); overflow-wrap: anywhere; user-select: text; -webkit-user-select: text">
            <span>{txt!(text)}</span>
        </div>
        <Button label=t!("Chép mã") kind="soft" icon="copy" on_press=on_copy />
    }
}
