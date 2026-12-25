//! Inbox thu nhỏ mở từ Zét ngoài desktop: thêm, tick, sửa tên, đặt ngày và xóa ngay tại chỗ.
use crate::prelude::*;

/// Một việc trong Inbox.
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct InboxItem {
    pub id: Id,
    pub title: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub pr: Word,
    /// "Ngày mai, 15:00", trống khi chưa có ngày.
    pub date: String,
    pub done: bool,
    /// Đang mở để sửa: tên thành ô chữ, bên dưới có các nút nhỏ.
    pub open: bool,
    #[serde(skip)]
    pub tick: On,
    #[serde(skip)]
    pub press: On,
}

/// Các nút của việc đang mở.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InboxAct {
    Today,
    Tomorrow,
    NoDate,
    Trash,
    /// Mở trong cửa sổ chính.
    Show,
}

const BIT: &str = "height: 30px; box-sizing: border-box; padding: 0 8px; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 3px; border-radius: 9px; color: var(--ink-2); font: 800 13px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer";

#[component]
pub fn InboxPop(
    #[prop(into, optional)] tasks: Signal<Vec<InboxItem>>,
    /// Cao nhất bấy nhiêu px, danh sách dài hơn thì tự cuộn.
    #[prop(into, default = 420.0.into())]
    tall: Signal<f64>,
    /// Mũi nhọn chỉ vào Zét, như ở ReminderCard.
    #[prop(into, default = 44.0.into())]
    tail: Signal<f64>,
    #[prop(into, optional)] under: Signal<bool>,
    #[prop(into, optional)] value: Signal<String>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    /// Tên đang sửa của việc đang mở.
    #[prop(into, optional)]
    name: Signal<String>,
    #[prop(into, optional)] name_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_name: On<String>,
    #[prop(into, optional)] on_name_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_name_blur: On<ev::FocusEvent>,
    #[prop(into, optional)] on_act: On<InboxAct>,
    #[prop(into, optional)] on_close: On,
) -> impl IntoView {
    let left = calc(move || tasks.with(|l| l.iter().filter(|t| !t.done).count()));
    let note = calc(move || Some(left.get()).filter(|n| *n > 0).map(|n| t!("{n} việc", n)).unwrap_or_default());
    let empty = calc(move || tasks.with(Vec::is_empty));
    let point = calc(move || {
        let edge = if under.get() {
            "top: -12px; border-left: 3px solid var(--line-2); border-top: 3px solid var(--line-2)"
        } else {
            "bottom: -12px; border-right: 3px solid var(--line-2); border-bottom: 3px solid var(--line-2)"
        };
        format!("right: {}px; {edge}", tail.get())
    });
    view! {
        <div>
            <section role="dialog" aria-label="Inbox" style=css!("position: relative; width: 100%; max-height: {}px; box-sizing: border-box; padding: 6px 8px 10px 14px; background: var(--paper); border: 3px solid var(--line-2); border-radius: 20px; display: flex; flex-direction: column", tall)>
                <header style="flex: none; height: 38px; display: flex; align-items: center; gap: 9px">
                    <Icon icon="inbox" size=21.0 fill="var(--sky-2)" stroke="var(--sky-ink)" w=2.2 />
                    <h3 style="margin: 0; flex: 1; min-width: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; color: var(--ink)">"Inbox"</h3>
                    <span style="font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                        <span>{txt!(note)}</span>
                    </span>
                    <IconButton icon="x" label=t!("Đóng Inbox") kind="plain" size=32.0 glyph=16.0 w=3.0 on_press=on_close />
                </header>
                <div style="flex: none; margin: 2px 6px 4px 0">
                    <AddLine hint=t!("Thêm vào Inbox") value=value input_ref=input_ref on_text=on_text on_key=on_key />
                </div>
                <Show when=yes!(empty)>
                    <p style="margin: 0; padding: 14px 6px 10px 0; text-align: center; font: 700 15px/1.4 Nunito, sans-serif; color: var(--ink-3)">{t!("Inbox trống trơn. Nghĩ ra gì thì ghi vào đây nha.")}</p>
                </Show>
                <div style="flex: 1; min-height: 0; padding-right: 6px; overflow: hidden auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; display: flex; flex-direction: column">
                    <Each list=tasks key=|_, t| t.id.clone() let:t>
                        {
                        let ink = calc(move || if t.with(|t| t.done) { "var(--ink-3)" } else { "var(--ink)" });
                        let line = calc(move || if t.with(|t| t.done) { "line-through" } else { "none" });
                        let shut = calc(move || !t.with(|t| t.open));
                        // Đang sửa thì dòng này là ô chữ và các nút, nên chỉ dòng đang đóng mới bấm đâu cũng được.
                        let tap = move |e: ev::MouseEvent| {
                            if shut.get_untracked() && off_button(&e) {
                                t.with_untracked(|t| t.press).call(e);
                            }
                        };
                        let hand = calc(move || if shut.get() { "text" } else { "default" });
                        view! {
                        <div data-task=at!(t.id) on:click=tap style=css!("flex: none; padding: 3px 0; cursor: {}", hand)>
                            <div style="min-height: 38px; display: flex; align-items: center; gap: 10px">
                                <span style="flex: none">
                                    <TaskCheck priority=sig!(t.pr) done=sig!(t.done) size=24.0 on_press=sig!(t.tick) />
                                </span>
                                <Show when=yes!(shut)>
                                    <button type="button" on:click=fire!(t.press) title=t!("Bấm để sửa") style=css!("flex: 1; min-width: 0; min-height: 34px; padding: 0; border: 0; background: transparent; text-align: left; font: 800 15px/1.3 Nunito, sans-serif; color: {}; text-decoration: {}; overflow-wrap: anywhere; cursor: text", ink, line)>
                                        <span>{txt!(t.title)}</span>
                                        <Show when=yes!(t.date)>
                                            <span style="display: block; font: 700 13px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                                                <span>{txt!(t.date)}</span>
                                            </span>
                                        </Show>
                                    </button>
                                </Show>
                                <Show when=yes!(t.open)>
                                    <input aria-label=t!("Tên việc") node_ref=name_ref prop:value=txt!(name) on:input=fire!(on_name) on:keydown=fire!(on_name_key) on:blur=fire!(on_name_blur) style="flex: 1; min-width: 0; height: 34px; box-sizing: border-box; padding: 0 9px; border: 2px solid var(--blue); border-radius: 10px; outline: 0; background: var(--paper); font: 800 15px/1.3 Nunito, sans-serif; color: var(--ink)" />
                                </Show>
                            </div>
                            <Show when=yes!(t.open)>
                                <Bits date=sig!(t.date) on_act=on_act />
                            </Show>
                        </div>
                        }
                        }
                    </Each>
                </div>
                <span aria-hidden="true" style=css!("position: absolute; {}; width: 18px; height: 18px; box-sizing: border-box; background: var(--paper); rotate: 45deg", point) />
            </section>
        </div>
    }
}

/// Dòng nút nhỏ dưới việc đang mở.
#[component]
fn Bits(date: Signal<String>, on_act: On<InboxAct>) -> impl IntoView {
    let act = move |what: InboxAct| move |_: ev::MouseEvent| on_act.call(what);
    view! {
        <div style="padding: 5px 0 6px; display: flex; align-items: center; gap: 5px; animation: bz-drop .14s ease">
            <button type="button" on:click=act(InboxAct::Today) style=BIT>{t!("Hôm nay")}</button>
            <button type="button" on:click=act(InboxAct::Tomorrow) style=BIT>{t!("Ngày mai")}</button>
            <Show when=yes!(date)>
                <button type="button" on:click=act(InboxAct::NoDate) style=BIT>{t!("Bỏ ngày")}</button>
            </Show>
            <span style="flex: 1" />
            <IconButton icon="trash-2" label=t!("Xóa việc này") kind="plain" size=30.0 glyph=17.0 on_press=act(InboxAct::Trash) />
            <IconButton icon="app-window" label=t!("Mở trong BlitzBlitz") kind="plain" size=30.0 glyph=17.0 on_press=act(InboxAct::Show) />
        </div>
    }
}
