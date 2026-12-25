//! Từ TabBar.dc.html của bản vẽ.
use super::rail::to_tab;
use crate::prelude::*;

#[component]
pub fn TabBar(
    #[prop(into, default = "tasks".into())] active: Signal<&'static str>, // ["tasks","habit","board","profile","settings"]
    #[prop(into, optional)] me: Signal<Face>,
    /// Chuyển sang màn `tasks`, `habit`, `board`, `profile` hoặc `settings`. Bấm vào màn đang mở thì không gọi.
    #[prop(into, optional)] on_go: On<&'static str>,
) -> impl IntoView {
    let on = move |tab: &'static str| calc(move || active.get() == tab);
    let go = to_tab(active, on_go);
    let me = calc(move || Some(me.get()));
    // 20px dưới cùng là chỗ của vạch vuốt về; máy có thanh điều hướng cao hơn thì chừa thêm.
    view! {
        <div>
            <style>".tab-bar{height:calc(64px + max(20px,env(safe-area-inset-bottom,0px)))!important}"</style>
            <nav class="tab-bar" data-nav aria-label=t!("Màn chính") style="position: relative; width: 100%; height: 84px; box-sizing: border-box; border-top: 2px solid var(--line); background: var(--paper); display: flex">
                <div style="flex: 1 1 0; min-width: 0">
                    <TabItem label="Tasks" icon="square-check" hue="sky" on=on("tasks") href="#tasks" on_press=go("tasks") first=true {..} style="height: 100%" />
                </div>
                <div style="flex: 1 1 0; min-width: 0">
                    <TabItem label="Habit" icon="flame" hue="coral" on=on("habit") href="#habit" on_press=go("habit") {..} style="height: 100%" />
                </div>
                <div style="flex: 1 1 0; min-width: 0">
                    <TabItem label="Board" icon="presentation" hue="mint" on=on("board") href="#board" on_press=go("board") {..} style="height: 100%" />
                </div>
                <div style="flex: 1 1 0; min-width: 0">
                    <TabItem label="Profile" me=me icon="user-round" hue="grape" on=on("profile") href="#profile" on_press=go("profile") {..} style="height: 100%" />
                </div>
                <div style="flex: none; width: 58px">
                    <TabItem label=t!("Cài đặt") icon="settings" hue="gray" on=on("settings") href="#settings" on_press=go("settings") icon_only=true {..} style="height: 100%" />
                </div>
            </nav>
        </div>
    }
}
