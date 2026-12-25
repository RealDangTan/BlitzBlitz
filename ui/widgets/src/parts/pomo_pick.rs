//! Từ PomoPick.dc.html của bản vẽ.
use crate::prelude::*;

/// Một việc để chọn, hoặc tên của một nhóm việc.
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PickRow {
    pub id: Id,
    pub title: String,
    pub head: bool,
    pub on: bool,
    #[serde(skip)]
    pub press: On,
}

/// Bảng chọn việc cho một lượt Pomodoro.
#[component]
pub fn PomoPick(
    #[prop(into, optional)] rows: Signal<Vec<PickRow>>,
    /// Danh sách cao nhất bấy nhiêu px rồi tự cuộn.
    #[prop(into, default = 232.0.into())] tall: Signal<f64>,
    /// Đang không gắn task nào.
    #[prop(into, optional)] free: Signal<bool>,
    #[prop(into, optional)] can_find: Signal<bool>,
    #[prop(into, optional)] find: Signal<String>,
    #[prop(into, optional)] on_find: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_free: On,
) -> impl IntoView {
    let none = calc(move || rows.with(Vec::is_empty));
    let empty = calc(move || if find.with(|f| f.trim().is_empty()) { t!("Chưa có task nào để chọn.") } else { t!("Không thấy task nào.") });
    // Đang tìm thì chỉ hiện thứ tìm thấy.
    let can_free = calc(move || find.with(|f| f.trim().is_empty()));
    view! {
        <div>
            <div role="group" aria-label=t!("Chọn task để làm") on:keydown=fire!(on_key) style="margin-top: 9px; box-sizing: border-box; padding: 6px; background: var(--paper); border: 2px solid var(--light); border-radius: 18px; animation: bz-drop .16s ease">
                <Show when=yes!(can_find)>
                    <div style="margin-bottom: 5px">
                        <SearchField hint=t!("Tìm task") value=find on_text=on_find />
                    </div>
                </Show>
                <div style=css!("max-height: {}px; overflow: hidden auto; scrollbar-width: thin", tall)>
                    <Show when=yes!(can_free)>
                        <PickLine icon="ban" title=t!("Không gắn task") on=free on_press=on_free />
                    </Show>
                    <Each list=rows key=|_, r| r.id.clone() let:r>
                        {
                        let task = calc(move || r.with(|r| !r.head));
                        view! {
                        <Show when=yes!(r.head)>
                            <div style="padding: 7px 9px 2px; font: 800 13px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                                <span>{txt!(r.title)}</span>
                            </div>
                        </Show>
                        <Show when=yes!(task)>
                            <PickLine icon="square-check" title=sig!(r.title) on=sig!(r.on) on_press=sig!(r.press) />
                        </Show>
                        }
                        }
                    </Each>
                    <Show when=yes!(none)>
                        <div style="padding: 9px 9px 10px; font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                            <span>{txt!(empty)}</span>
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}

#[component]
fn PickLine(icon: &'static str, #[prop(into)] title: Signal<String>, #[prop(into)] on: Signal<bool>, #[prop(into)] on_press: On) -> impl IntoView {
    let bg = calc(move || if on.get() { "var(--tint)" } else { "transparent" });
    view! {
        <button type="button" aria-pressed=at!(on) on:click=fire!(on_press) style=css!("width: 100%; min-height: 38px; padding: 5px 9px; border: 0; border-radius: 12px; background: {}; display: flex; align-items: center; gap: 9px; text-align: left; font: 800 15px/1.25 Nunito, sans-serif; color: var(--ink); cursor: pointer", bg)>
            <Icon icon=icon size=18.0 fill="none" stroke="var(--ink-2)" w=2.4 />
            <span style="flex: 1; min-width: 0; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden">
                <span>{txt!(title)}</span>
            </span>
            <Show when=yes!(on)>
                <Icon icon="check" size=17.0 fill="none" stroke="var(--blue)" w=3.6 />
            </Show>
        </button>
    }
}
