//! Từ SectionColumn.dc.html của bản vẽ.
use crate::prelude::*;

/// Đầu cột và thân cột của một nhóm việc.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct ColumnLine {
    pub title: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    pub count: String,
    /// Đang có thứ được kéo ở trên.
    pub over: bool,
    pub empty: bool,
    pub empty_text: String,
    /// Đang sửa tên và màu.
    pub editing: bool,
    /// Nhóm do app lập ra: không đổi tên, không xóa được.
    pub fixed: bool,
    /// Đang mở ô thêm việc ngay trong cột.
    pub inline: bool,
    pub inline_text: String,
    pub tasks: Vec<TaskLine>,
    pub habits: Vec<HabitLine>,
}

#[component]
pub fn SectionColumn(
    #[prop(into)] c: Signal<ColumnLine>,
    #[prop(into, optional)] movable: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] most: Signal<String>,
    /// Ô tên Section đang sửa, và ô thêm việc ngay trong cột.
    #[prop(into, optional)]
    name_ref: NodeRef<html::Input>,
    #[prop(into, optional)] inline_ref: NodeRef<html::Input>,
    /// Có thì đầu cột hiện nút cộng, trừ những nhóm do app lập ra.
    #[prop(into, optional)]
    on_add: On,
    #[prop(into, optional)] on_menu: On,
    /// Cầm vào đầu cột, chỉ khi `movable`.
    #[prop(into, optional)]
    on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_name: On<String>,
    #[prop(into, optional)] on_name_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_name_done: On,
    #[prop(into, optional)] on_hue: On<&'static str>,
    #[prop(into, optional)] on_inline: On<String>,
    #[prop(into, optional)] on_inline_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_inline_blur: On<ev::FocusEvent>,
    #[prop(into, optional)] on_toggle: On<Id>,
    #[prop(into, optional)] on_open: On<Id>,
    #[prop(into, optional)] on_task_grab: On<(Id, ev::PointerEvent)>,
    /// Bỏ một ảnh hay file.
    #[prop(into, optional)]
    on_remove: On<Id>,
    #[prop(into, optional)] on_habit: On<Id>,
) -> impl IntoView {
    let grab = On::from(move |e| if movable.get_untracked() { on_grab.call(e) });
    view! {
        <div>
            <SectionCard title=sig!(c.title) hue=sig!(c.hue) count=sig!(c.count) over=sig!(c.over) empty=sig!(c.empty) empty_text=sig!(c.empty_text) editing=sig!(c.editing) fixed=sig!(c.fixed) name_ref=name_ref movable=movable phone=phone most=most on_grab=grab on_add=on_add on_menu=on_menu on_name=on_name on_name_key=on_name_key on_name_done=on_name_done on_hue=on_hue>
                <Show when=yes!(c.inline)>
                    <div style="box-sizing: border-box; background: var(--paper); border: 2px solid #4cc3ff; border-bottom: 4px solid #4cc3ff; border-radius: 14px">
                        <InlineTask value=sig!(c.inline_text) input_ref=inline_ref on_text=on_inline on_key=on_inline_key on_blur=on_inline_blur />
                    </div>
                </Show>
                <Each list=sig!(c.tasks) key=|_, t| t.id.clone() let:t>
                    <Show when=yes!(t.slot)>
                        <div aria-hidden="true" data-slot style="flex: none; height: 52px; box-sizing: border-box; border: 3px dashed var(--edge); border-radius: 14px; background: var(--ghost)" />
                    </Show>
                    <Show when=move || t.with(|t| !t.slot)>
                        <div data-task=move || task_id(t) data-note=move || media_id(t)>
                            <TaskItem t=t on_toggle=row_on(on_toggle, t, |t| &t.id) on_open=row_on(on_open, t, |t| &t.id) on_grab=row_with(on_task_grab, t, |t| &t.id) on_remove=row_on(on_remove, t, |t| &t.id) phone=phone />
                        </div>
                    </Show>
                </Each>
                <Each list=sig!(c.habits) key=|_, h| h.id.clone() let:h>
                    <div style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 4px solid var(--line); border-radius: 14px">
                        <HabitRow title=sig!(h.title) icon=sig!(h.icon) hue=sig!(h.hue) done=sig!(h.done) count=sig!(h.count) on_press=row_on(on_habit, h, |h| &h.id) />
                    </div>
                </Each>
            </SectionCard>
        </div>
    }
}
