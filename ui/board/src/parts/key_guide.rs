//! Từ KeyGuide.dc.html của bản vẽ.
use crate::prelude::*;
use crate::screen::KeyGroup;

/// Tấm nhắc những phím tắt không có nút nào trên màn hình. Nơi dùng quyết định lúc nào nó hiện ra.
#[component]
pub fn KeyGuide(groups: Vec<KeyGroup>) -> impl IntoView {
    let row = |(label, keys): (&'static str, &'static str)| {
        view! {
            <div style="min-height: 31px; display: flex; align-items: center; gap: 14px; font: 800 14px/1.2 Nunito, sans-serif">
                <span style="flex: 1; min-width: 0">{label}</span>
                <span style="flex: none; display: flex; gap: 4px">
                    {keys.split(' ').map(|k| view! { <KeyCap label=k small=true /> }).collect_view()}
                </span>
            </div>
        }
    };
    let group = move |(title, rows): KeyGroup| {
        view! {
            <div style="flex: 1 1 0; min-width: 0">
                <div style="padding-bottom: 4px; font: 800 13px/1.4 Nunito, sans-serif; color: var(--ink-3)">{title}</div>
                {rows.into_iter().map(row).collect_view()}
            </div>
        }
    };
    let wide = groups.len() * 290;
    view! {
        <div>
            <div aria-hidden="true" style=format!("width: {wide}px; box-sizing: border-box; padding: 12px 18px 14px; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; color: var(--ink); display: flex; gap: 30px")>
                {groups.into_iter().map(group).collect_view()}
            </div>
        </div>
    }
}
