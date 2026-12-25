//! Một dòng trong danh sách việc: thẻ việc, giấy ghi chú, thẻ đếm ngày, hoặc ảnh và file, tùy dáng của nó. Mọi nơi vẽ [`TaskLine`] đều
//! đi qua đây, nên thêm một dáng mới chỉ phải sửa ở file này.
use crate::prelude::*;

#[component]
pub fn TaskItem(
    #[prop(into)] t: Signal<TaskLine>,
    #[prop(into, optional)] on_toggle: On,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    /// Nút bỏ, chỉ ảnh và file có.
    #[prop(into, optional)]
    on_remove: On,
    #[prop(into, optional)] wide: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Hiện cả Effort, cho dòng dài của danh sách.
    #[prop(into, optional)]
    effort: Signal<bool>,
) -> impl IntoView {
    let form = Memo::new(move |_| t.with(|t| t.form));
    let size = calc(move || if effort.get() { t.with(|t| t.effort) } else { "" });
    let tilt = calc(move || t.with(|t| paper_tilt(&t.id)));
    let face = calc(move || t.with(|t| t.count.clone().unwrap_or_default()));
    move || match form.get() {
        "note" => view! {
            <NoteCard title=sig!(t.title) body=sig!(t.body) hue=sig!(t.hue) tags=sig!(t.tags) date=sig!(t.date) alarm=sig!(t.alarm) alarms=sig!(t.alarms) art=sig!(t.art) where_=sig!(t.where_)
                tilt=tilt wide=wide phone=phone selected=sig!(t.selected) lifted=sig!(t.lifted) on_open=on_open on_grab=on_grab />
        }
        .into_any(),
        "count" => view! {
            <CountCard title=sig!(t.title) face=face hue=sig!(t.hue) alarm=sig!(t.alarm) where_=sig!(t.where_)
                wide=wide phone=phone selected=sig!(t.selected) lifted=sig!(t.lifted) on_open=on_open on_grab=on_grab />
        }
        .into_any(),
        "media" => {
            let tall = calc(move || if wide.get() { "70px" } else { "104px" });
            let room = move || if wide.get() { "width: 216px; box-sizing: border-box; padding: 6px 8px" } else { "" };
            view! {
                <div style=room>
                    <MediaCard art=sig!(t.art) label=sig!(t.title) kind=sig!(t.kind) tall=tall lifted=sig!(t.lifted) on_open=on_open on_grab=on_grab on_remove=on_remove />
                </div>
            }
            .into_any()
        }
        _ => view! {
            <TaskRow title=sig!(t.title) priority=sig!(t.pr) date=sig!(t.date) note=sig!(t.note) tags=sig!(t.tags) done=sig!(t.done) alarm=sig!(t.alarm) alarms=sig!(t.alarms) selected=sig!(t.selected)
                lifted=sig!(t.lifted) where_=sig!(t.where_) art=sig!(t.art) on_toggle=on_toggle on_open=on_open on_grab=on_grab wide=wide phone=phone effort=size />
        }
        .into_any(),
    }
}
