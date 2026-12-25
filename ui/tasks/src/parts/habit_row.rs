//! Từ HabitRow.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn HabitRow(
    #[prop(into, default = "Uống nước".into())] title: Signal<String>,
    #[prop(into, default = "glass-water".into())] icon: Signal<String>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] done: Signal<bool>,
    /// "2/5" khi habit cần làm nhiều lần một ngày.
    #[prop(into, optional)] count: Signal<String>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let open = calc(move || !done.get());
    let aria = calc(move || {
        let say = format!("{} {}", if done.get() { t!("Bỏ đánh dấu") } else { t!("Đã làm") }, title.get());
        if count.with(String::is_empty) { say } else { format!("{say}, {}", count.get()) }
    });
    let has_count = calc(move || !count.with(String::is_empty));
    let ink = calc(move || if done.get() { "var(--ink-3)" } else { "var(--ink)" });
    view! {
        <div>
            <div role="listitem" data-hue=at!(hue) style="width: 100%; box-sizing: border-box; display: flex; align-items: center; gap: 12px; padding: 6px">
                <Show when=yes!(open)>
                    <button type="button" on:click=fire!(on_press) aria-label=at!(aria) style="flex: none; width: 40px; height: 40px; padding: 0; border: 0; border-radius: 50%; background: var(--face); box-shadow: inset 0 -5px 0 var(--edge); display: flex; align-items: center; justify-content: center; cursor: pointer">
                        <Icon icon=icon size=21.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                    </button>
                </Show>
                <Show when=yes!(done)>
                    <button type="button" on:click=fire!(on_press) aria-label=at!(aria) style="flex: none; width: 40px; height: 40px; padding: 0; border: 0; border-radius: 50%; background: var(--tint); box-shadow: inset 0 0 0 3px var(--light); display: flex; align-items: center; justify-content: center; cursor: pointer; animation: bz-tick .3s ease">
                        <Icon icon="check" size=22.0 fill="none" stroke="var(--tink)" w=3.6 />
                    </button>
                </Show>
                <span style=css!("flex: 1; min-width: 0; font-size: 15px; font-weight: 700; color: {}", ink)>
                    <span>{txt!(title)}</span>
                </span>
                <Show when=yes!(has_count)>
                    <span style="flex: none; font-size: 14px; font-weight: 800; color: var(--ink-3)">
                        <span>{txt!(count)}</span>
                    </span>
                </Show>
            </div>
        </div>
    }
}
