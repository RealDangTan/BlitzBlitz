//! Lịch sử trò chuyện, nằm trong khung chat.
use crate::prelude::*;

/// Một cuộc đã cất.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PastLine {
    pub id: Id,
    pub title: String,
    pub when: String,
    /// Cuộc đang mở.
    pub open: bool,
}

#[component]
pub fn ChatPast(
    #[prop(into)] lines: Signal<Vec<PastLine>>,
    #[prop(into, optional)] on_open: On<Id>,
    #[prop(into, optional)] on_forget: On<Id>,
    #[prop(into, optional)] on_new: On<()>,
) -> impl IntoView {
    let empty = calc(move || lines.with(Vec::is_empty));
    view! {
        <div style="padding: 12px 14px; display: flex; flex-direction: column; gap: 8px">
            <Button label=t!("Cuộc trò chuyện mới") kind="soft" icon="plus" on_press=move |_| on_new.call(()) />
            <Show when=yes!(empty)>
                <div style="padding: 10px 6px; text-align: center; text-wrap: pretty; color: var(--ink-3)">{t!("Chưa có cuộc nào. Nói chuyện với Zét rồi quay lại đây nhé.")}</div>
            </Show>
            <Each list=lines key=|_, l| l.id.clone() let:l>
                {let id = move || l.with_untracked(|l| l.id.clone());
                let edge = calc(move || if l.with(|l| l.open) { "var(--blue)" } else { "var(--line-2)" });
                view! {
                <div style="display: flex; align-items: center; gap: 4px">
                    <button type="button" aria-current=move || l.with(|l| l.open.then_some("true")) on:click=move |_| on_open.call(id()) style=css!("flex: 1; min-width: 0; box-sizing: border-box; padding: 8px 12px; text-align: left; border: 2px solid {}; border-bottom-width: 5px; border-radius: 14px; background: var(--paper); color: var(--ink); font: 700 15px/1.35 Nunito, sans-serif; cursor: pointer", edge)>
                        <span style="display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span>{txt!(l.title)}</span>
                        </span>
                        <span style="display: block; font-size: 12px; font-weight: 800; color: var(--ink-3)">
                            <span>{txt!(l.when)}</span>
                        </span>
                    </button>
                    <IconButton icon="trash" label=t!("Xóa cuộc trò chuyện") kind="plain" size=40.0 glyph=18.0 on_press=move |_| on_forget.call(id()) />
                </div>
                }}
            </Each>
        </div>
    }
}
