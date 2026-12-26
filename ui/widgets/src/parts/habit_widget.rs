//! Từ HabitWidget.dc.html của bản vẽ.
use crate::prelude::*;

/// Một habit trong widget.
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Dot {
    pub id: Id,
    pub title: String,
    pub icon: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    pub done: bool,
    /// Hôm nay đã làm mấy lần, trên mấy lần.
    pub times: f64,
    pub goal: f64,
    /// Đổi giá trị thì bong bóng bắn giấy.
    pub burst: String,
    #[serde(skip)]
    pub on_hold: On<()>,
    #[serde(skip)]
    pub on_press: On,
}

/// "còn 2", hoặc "xong hết".
pub fn left_text(n: usize) -> String {
    if n > 0 { t!("còn {n}", n) } else { t!("xong hết").into() }
}

#[component]
pub fn HabitWidget(
    #[prop(into, optional)] habits: Signal<Vec<Dot>>,
    #[prop(into, optional)] float: Signal<bool>,
    #[prop(into, optional)] pinned: Signal<bool>,
    #[prop(into, optional)] on_pin: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] href: Signal<String>,
) -> impl IntoView {
    // Thẻ hẹp nhất còn 274px bên trong, vừa bốn cột 68px. Bản vẽ chỉ có bốn habit. Nhiều hơn thì xuống dòng, vẫn thẳng cột với dòng trên.
    let look = calc(move || match (habits.with(Vec::len), phone.get()) {
        (5.., _) => "display: grid; grid-template-columns: repeat(4, 68px); justify-content: space-between; row-gap: 12px",
        (_, true) => "display: flex; justify-content: space-around",
        _ => "display: flex; justify-content: space-between",
    });
    let none = calc(move || habits.with(Vec::is_empty));
    let left = calc(move || habits.with(|l| left_text(l.iter().filter(|h| !h.done).count())));
    view! {
        <div>
            <WidgetBox title=t!("Habit hôm nay") icon="flame" hue="coral" note=left float=float pinned=pinned phone=phone href=href on_pin=on_pin on_grab=on_grab>
                <div style=css!("padding-top: 4px; {}", look)>
                    <Each list=habits key=|_, h| h.id.clone() let:h>
                        <HabitDot title=sig!(h.title) icon=sig!(h.icon) hue=sig!(h.hue) done=sig!(h.done) times=sig!(h.times) goal=sig!(h.goal) burst=sig!(h.burst) on_hold=sig!(h.on_hold) on_press=sig!(h.on_press) phone=phone />
                    </Each>
                </div>
                <Show when=yes!(none)>
                    <div style="padding: 2px 0 10px; font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                        {t!("Hôm nay không có habit nào.")}
                    </div>
                </Show>
            </WidgetBox>
        </div>
    }
}
