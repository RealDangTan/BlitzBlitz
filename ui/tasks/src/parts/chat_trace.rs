//! Bảng Tracing trong khung chat, cho người lập trình: AI đang dùng, tiền, token và từng lần gọi.
use crate::prelude::*;

/// Một lần gọi AI, đã viết thành chữ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraceLine {
    /// Việc, đường đi và model.
    pub head: String,
    pub when: String,
    /// Token, thời gian và tiền.
    pub numbers: String,
    pub error: String,
    pub prompt: String,
    pub reply: String,
}

const RAW: &str = "margin: 4px 0 0; max-height: 220px; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; font: 600 11px/1.45 ui-monospace, Consolas, monospace; background: var(--soft); border-radius: 8px; padding: 8px";

#[component]
pub fn ChatTrace(
    /// AI đang chọn trong Cài đặt.
    #[prop(into)]
    now: Signal<String>,
    /// Tiền API tháng này.
    #[prop(into)]
    spent: Signal<String>,
    #[prop(into)] calls: Signal<Vec<TraceLine>>,
) -> impl IntoView {
    let empty = calc(move || calls.with(Vec::is_empty));
    view! {
        <div style="padding: 12px 14px; display: flex; flex-direction: column; gap: 10px; font-size: 13px; line-height: 1.4; user-select: text; -webkit-user-select: text">
            <div style="font-weight: 800">
                <div>
                    <span>{txt!(now)}</span>
                </div>
                <div style="color: var(--ink-3)">
                    <span>{txt!(spent)}</span>
                </div>
            </div>
            <Show when=yes!(empty)>
                <div style="text-align: center; color: var(--ink-3)">{t!("Chưa có lần gọi nào từ lúc mở app.")}</div>
            </Show>
            <Each list=calls key=|i, _| i let:c>
                <div style="padding: 9px 11px; border: 2px solid var(--line-2); border-radius: 12px; overflow-wrap: anywhere">
                    <div style="font-weight: 800">
                        <span>{txt!(c.head)}</span>
                    </div>
                    <div style="color: var(--ink-3)">
                        <span>{txt!(c.when)}</span>
                    </div>
                    <div>
                        <span>{txt!(c.numbers)}</span>
                    </div>
                    <Show when=yes!(c.error)>
                        <div style="color: var(--red); white-space: pre-wrap">
                            <span>{txt!(c.error)}</span>
                        </div>
                    </Show>
                    <Show when=yes!(c.prompt)>
                        <details>
                            <summary style="cursor: pointer; color: var(--blue)">{t!("Lời nhắc đã gửi")}</summary>
                            <pre style=RAW>{txt!(c.prompt)}</pre>
                        </details>
                    </Show>
                    <Show when=yes!(c.reply)>
                        <details>
                            <summary style="cursor: pointer; color: var(--blue)">{t!("AI trả về")}</summary>
                            <pre style=RAW>{txt!(c.reply)}</pre>
                        </details>
                    </Show>
                </div>
            </Each>
        </div>
    }
}
