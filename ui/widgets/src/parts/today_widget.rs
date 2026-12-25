//! Từ TodayWidget.dc.html của bản vẽ.
use crate::prelude::*;

/// Một việc của hôm nay.
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Row {
    pub id: Id,
    pub title: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub pr: Word,
    /// "14:00", trống khi chưa có giờ.
    pub time: String,
    pub done: bool,
    #[serde(skip)]
    pub tick: On,
    #[serde(skip)]
    pub open: On,
}

#[component]
pub fn TodayWidget(
    #[prop(into, optional)] tasks: Signal<Vec<Row>>,
    #[prop(into, optional)] float: Signal<bool>,
    #[prop(into, optional)] pinned: Signal<bool>,
    /// Danh sách cao nhất bấy nhiêu px rồi tự cuộn, để widget ghim không rơi khỏi màn. 0 là không giới hạn.
    #[prop(into, optional)] tall: Signal<f64>,
    #[prop(into, optional)] value: Signal<String>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_pin: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] add_href: Signal<String>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] href: Signal<String>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let most = calc(move || match tall.get() {
        0.0 => String::new(),
        h => format!("; max-height: {h}px; overflow: hidden auto; scrollbar-width: none"),
    });
    let left = calc(move || tasks.with(|l| left_text(l.iter().filter(|t| !t.done).count())));
    view! {
        <div>
            <WidgetBox title=t!("Hôm nay") icon="sun" hue="yellow" note=left float=float pinned=pinned phone=phone href=href on_pin=on_pin on_grab=on_grab>
                <div style=css!("display: flex; flex-direction: column{}", most)>
                    <Each list=tasks key=|_, t| t.id.clone() let:t>
                        {
                        let ink = calc(move || if t.with(|t| t.done) { "var(--ink-3)" } else { "var(--ink)" });
                        let line = calc(move || if t.with(|t| t.done) { "line-through" } else { "none" });
                        let tap = move |e: ev::MouseEvent| {
                            if off_button(&e) {
                                t.with_untracked(|t| t.open).call(e);
                            }
                        };
                        view! {
                        <div data-task=at!(t.id) on:click=tap style="min-height: 44px; padding: 5px 0; box-sizing: border-box; display: flex; align-items: center; gap: 11px; cursor: pointer">
                            <span style="position: relative; flex: none">
                                <TaskCheck priority=sig!(t.pr) done=sig!(t.done) size=26.0 on_press=sig!(t.tick) />
                                <Show when=yes!(phone)>
                                    <button type="button" data-cover data-hit tabindex="-1" aria-hidden="true" on:click=fire!(t.tick) style="position: absolute; left: -12px; top: -9px; width: 48px; height: 44px; padding: 0; border: 0; background: transparent; cursor: pointer" />
                                </Show>
                            </span>
                            <button type="button" on:click=fire!(t.open) title=t!("Mở trong BlitzBlitz") style=css!("flex: 1; min-width: 0; min-height: 34px; padding: 0; border: 0; background: transparent; text-align: left; font: 800 15px/1.3 Nunito, sans-serif; color: var(--ink); color: {}; text-decoration: {}; cursor: pointer", ink, line)>
                                <span>{txt!(t.title)}</span>
                            </button>
                            <Show when=yes!(t.time)>
                                <span style="flex: none; font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                                    <span>{txt!(t.time)}</span>
                                </span>
                            </Show>
                        </div>
                        }
                        }
                    </Each>
                </div>
                <Show when=yes!(phone)>
                    <a href=at!(add_href) style="margin-top: 7px; width: 100%; height: 44px; box-sizing: border-box; padding: 0 10px; border: 2px dashed var(--line-2); border-radius: 13px; background: var(--paper); display: flex; align-items: center; gap: 9px; font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink-3); text-decoration: none">
                        <Icon icon="plus" size=18.0 fill="none" stroke="var(--ink-2)" w=3.0 />
                        {t!("Thêm việc cho hôm nay")}
                    </a>
                </Show>
                <Show when=yes!(desk)>
                    <div style="margin-top: 7px">
                        <AddLine value=value input_ref=input_ref on_text=on_text on_key=on_key />
                    </div>
                </Show>
            </WidgetBox>
        </div>
    }
}
