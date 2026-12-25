//! Từ SubTools.dc.html của bản vẽ: thẻ giờ và hai nút ở cuối dòng của một Sub-task trong [`MarkdownDoc`].
use crate::prelude::*;
use blitz_core::{Task, remind};

/// Một Sub-task và việc nó có sắp nhắc không.
#[derive(Clone, Debug, PartialEq)]
pub struct SubRow {
    pub task: Task,
    pub rings: bool,
}

/// Các Sub-task của một việc, cho `subs` của [`TaskPanel`].
pub fn subs_of(d: &Data, clock: &Clock, task: &str) -> Vec<SubRow> {
    d.subs(task).map(|t| SubRow { task: t.clone(), rings: remind::of_task(d, clock, t).is_some() }).collect()
}

/// Thẻ giờ của một Sub-task, đã thành chữ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubAlarm {
    pub id: Id,
    pub label: String,
    pub rings: bool,
}

/// Hai nút chỉ hiện ở dòng đang được rê chuột hoặc đang có con trỏ. Chỗ của chúng luôn để sẵn nên chữ không xê dịch.
const SHOW: &str = "\
.sub-tool{opacity:0;transition:opacity .12s}\
[data-line]:hover .sub-tool,[data-line]:focus-within .sub-tool{opacity:1}\
.sub-tool button{border-radius:9px}\
.sub-tool button:hover{background:var(--soft)!important}";

#[component]
pub fn SubTools(
    /// "15:00", "Ngày mai, 15:00". Trống khi chưa đặt.
    #[prop(into, optional)]
    time: Signal<String>,
    /// Có nhắc. Không thì thẻ chỉ là ngày làm.
    #[prop(into, default = true.into())]
    rings: Signal<bool>,
    /// Đặt giờ được: dòng đã có tên và chưa xong.
    #[prop(into, default = true.into())]
    open: Signal<bool>,
    /// Máy dùng ngón tay, không rê chuột được: hai nút hiện ở dòng đang sửa, đủ to để chạm.
    #[prop(into, optional)]
    touch: Signal<bool>,
    #[prop(into, optional)] editing: Signal<bool>,
    #[prop(into, optional)] on_alarm: On,
    #[prop(into, optional)] on_remove: On,
) -> impl IntoView {
    let tag = calc(move || open.get() && !time.with(String::is_empty));
    let shown = calc(move || !touch.get() || editing.get());
    let bell = calc(move || shown.get() && open.get() && !tag.get());
    let some = calc(move || shown.get() || tag.get());
    let size = calc(move || if touch.get() { 44.0 } else { 28.0 });
    let glyph = calc(move || if touch.get() { 21.0 } else { 17.0 });
    let hide = move || if touch.get() { "" } else { "sub-tool" };
    // Cao hơn một dòng chữ mà không đẩy dòng giãn ra.
    let frame = calc(move || if touch.get() { "margin: -10px -12px -10px 0; min-height: 44px" } else { "margin: -2px -8px -2px 0; min-width: 56px" });
    let icon = calc(move || if rings.get() { "alarm-clock" } else { "calendar" }.to_owned());
    let say = calc(move || t!("Đổi giờ nhắc, {}", time.get()));
    // Giữ con trỏ ở lại trong trang cho tới khi nút làm việc của nó, vì rời trang là hai nút biến mất.
    let keep = |e: ev::MouseEvent| e.prevent_default();
    view! {
        <div>
            <Show when=yes!(some)>
                <style>{SHOW}</style>
                <div on:mousedown=keep style=css!("{}; display: flex; align-items: center; justify-content: flex-end", frame)>
                    <Show when=yes!(tag)>
                        <button type="button" data-tap on:click=fire!(on_alarm) aria-label=at!(say) title=at!(say) style="height: 26px; box-sizing: border-box; margin-right: 4px; padding: 0 8px 0 7px; border: 0; border-radius: 9px; background: var(--soft); display: flex; align-items: center; gap: 5px; color: var(--ink-2); font: 800 13px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer">
                            <Icon icon=icon size=15.0 fill="none" stroke="var(--ink-2)" w=2.5 />
                            <span>{txt!(time)}</span>
                        </button>
                    </Show>
                    <Show when=yes!(bell)>
                        <span class=hide>
                            <IconButton icon="alarm-clock" label=t!("Đặt giờ nhắc") kind="plain" size=size glyph=glyph w=2.4 on_press=on_alarm />
                        </span>
                    </Show>
                    <Show when=yes!(shown)>
                        <span class=hide>
                            <IconButton icon="trash-2" label=t!("Xóa") kind="plain" size=size glyph=glyph w=2.4 on_press=on_remove />
                        </span>
                    </Show>
                </div>
            </Show>
        </div>
    }
}
