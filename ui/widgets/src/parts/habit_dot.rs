//! Từ HabitDot.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn HabitDot(
    #[prop(into, default = "Uống nước".into())] title: Signal<String>,
    #[prop(into, default = "glass-water".into())] icon: Signal<String>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] done: Signal<bool>,
    /// Hôm nay đã làm mấy lần, trên mấy lần.
    #[prop(into, optional)] times: Signal<f64>,
    #[prop(into, default = 1.0.into())] goal: Signal<f64>,
    #[prop(into, optional)] burst: Signal<String>,
    #[prop(into, optional)] on_hold: On<()>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let today = calc(move || if done.get() { goal.get().max(1.0) } else { times.get() });
    let part = calc(move || if goal.get() > 1.0 { format!("\u{a0}{}/{}", times.get(), goal.get()) } else { String::new() });
    let has_part = calc(move || goal.get() > 1.0);
    let tip = calc(move || if phone.get() { String::new() } else { t!("Nhấn giữ là đã làm").to_owned() });
    let say = calc(move || {
        let how = match (done.get(), phone.get()) {
            (true, true) => t!(", hôm nay đã làm, bấm để bỏ"),
            (true, false) => t!(", hôm nay đã làm"),
            (false, true) => t!(", bấm là đã làm"),
            (false, false) => t!(", nhấn giữ là đã làm"),
        };
        title.get() + &part.get() + how
    });
    view! {
        <div>
            <div style="width: 68px; display: flex; flex-direction: column; align-items: center; gap: 7px">
                <div style="position: relative; width: 64px; height: 64px">
                    <div style="position: absolute; left: 32px; top: 32px">
                        <HabitBubble title="" times=0.0 size=21.0 icon=icon hue=hue today=today goal=goal say=say tip=tip burst=burst center=true on_hold=on_hold on_press=on_press />
                    </div>
                </div>
                <span style="max-width: 100%; font: 800 13px/1.2 Nunito, sans-serif; color: var(--ink); text-align: center; text-wrap: balance; overflow-wrap: break-word">
                    <span>{txt!(title)}</span>
                    <Show when=yes!(has_part)>
                        <span style="color: var(--ink-3)">
                            <span>{txt!(part)}</span>
                        </span>
                    </Show>
                </span>
            </div>
        </div>
    }
}
