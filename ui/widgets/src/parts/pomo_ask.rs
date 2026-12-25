//! Từ PomoAsk.dc.html của bản vẽ.
use crate::prelude::*;

/// Hỏi việc vừa làm đã xong chưa, để tick ngay tại chỗ.
#[component]
pub fn PomoAsk(
    #[prop(into, default = "Vẽ 3 phương án màn chọn góc ngồi".into())] task: Signal<String>,
    #[prop(into, optional)] on_done: On,
    #[prop(into, optional)] on_not_yet: On,
) -> impl IntoView {
    view! {
        <div>
            <div role="group" aria-label=move || t!("Đã xong {} chưa?", task.get()) style="margin-top: 9px; box-sizing: border-box; padding: 9px 11px 10px; background: var(--paper); border: 2px solid var(--light); border-radius: 18px; animation: bz-rise .2s ease">
                <div style="font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                    {t!("Việc này xong chưa?")}
                </div>
                <div style="margin-top: 1px; font: 800 15px/1.3 Nunito, sans-serif; color: var(--ink); white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                    <span>{txt!(task)}</span>
                </div>
                <div style="margin-top: 7px; display: flex; align-items: center; gap: 4px">
                    <Button label=t!("Xong rồi") kind="color" hue="mint" icon="check" on_press=on_done />
                    <Button label=t!("Chưa") kind="plain" on_press=on_not_yet />
                </div>
            </div>
        </div>
    }
}
