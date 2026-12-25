//! Từ Rail.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Rail(
    #[prop(into, default = "tasks".into())] active: Signal<&'static str>, // ["tasks","habit","board","profile","settings"]
    #[prop(into, optional)] me: Signal<Face>,
    /// Chuyển sang màn `tasks`, `habit`, `board`, `profile` hoặc `settings`. Bấm vào màn đang mở thì không gọi.
    #[prop(into, optional)] on_go: On<&'static str>,
) -> impl IntoView {
    let on = move |tab: &'static str| calc(move || active.get() == tab);
    let go = to_tab(active, on_go);
    let me = calc(move || Some(me.get()));
    view! {
        <div>
            <nav data-nav aria-label=t!("Màn chính") style="width: max-content; height: 100%; min-height: 720px; box-sizing: border-box; border-right: 2px solid var(--line); background: var(--paper); display: flex; flex-direction: column">
                <div style="flex: 1 1 0; min-height: 132px">
                    <RailItem label="Tasks" icon="square-check" hue="sky" on=on("tasks") href="#tasks" on_press=go("tasks") {..} style="height: 100%" />
                </div>
                <div style="flex: 1 1 0; min-height: 132px">
                    <RailItem label="Habit" icon="flame" hue="coral" on=on("habit") href="#habit" on_press=go("habit") {..} style="height: 100%" />
                </div>
                <div style="flex: 1 1 0; min-height: 132px">
                    <RailItem label="Board" icon="presentation" hue="mint" on=on("board") href="#board" on_press=go("board") {..} style="height: 100%" />
                </div>
                <div style="flex: 1 1 0; min-height: 132px">
                    <RailItem label="Profile" me=me icon="user-round" hue="grape" on=on("profile") href="#profile" on_press=go("profile") {..} style="height: 100%" />
                </div>
                <div style="flex: none">
                    <RailItem label=t!("Cài đặt") icon="settings" hue="gray" on=on("settings") icon_only=true href="#settings" on_press=go("settings") />
                </div>
            </nav>
        </div>
    }
}

/// Việc khi bấm một mục của Rail hay TabBar. Chưa gắn `on_go` thì để trống, thẻ `<a>` tự đi theo link.
pub(super) fn to_tab(active: Signal<&'static str>, on_go: On<&'static str>) -> impl Fn(&'static str) -> On + Copy {
    move |tab| {
        if !on_go.is_set() {
            return On::default();
        }
        On::from(move |_: ev::MouseEvent| {
            if active.get_untracked() != tab {
                on_go.call(tab);
            }
        })
    }
}
