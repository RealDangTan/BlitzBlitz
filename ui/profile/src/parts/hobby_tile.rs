//! Từ HobbyTile.dc.html của bản vẽ. Một sở thích. Đã nối với Habit thì tô màu và hiện số ngày đã làm; chưa nối thì viền
//! đứt.
use crate::prelude::*;

#[component]
pub fn HobbyTile(
    #[prop(into, default = "Chụp ảnh".into())] label: Signal<String>,
    #[prop(into, default = "camera".into())] icon: Signal<String>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    /// "4 ngày". Trống là chưa nối với Habit nào.
    #[prop(into, default = "4 ngày".into())]
    note: Signal<String>,
    /// Lời đọc cho trình đọc màn hình. Trống thì đọc tên.
    #[prop(into, optional)]
    say: Signal<String>,
    #[prop(into, default = (-2.0).into())] tilt: Signal<f64>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let free = calc(move || note.with(String::is_empty));
    let tag = calc(move || if free.get() { t!("Tạo habit").to_owned() } else { note.get() });
    let aria = calc(move || Some(say.get()).filter(|s| !s.is_empty()).unwrap_or_else(|| label.get()));
    let lean = calc(move || if free.get() { 0.0 } else { tilt.get() });
    let fill = calc(move || if free.get() { "none" } else { "#ffffff" });
    let ink = calc(move || if free.get() { "var(--ink-2)" } else { "var(--hink)" });
    let bg = calc(move || if free.get() { "var(--soft)" } else { "rgba(255, 255, 255, .6)" });
    let skin = calc(move || if free.get() { "background: var(--paper); border: 3px dashed var(--dash)" } else { "background: var(--face); border: 2px solid var(--edge); border-bottom-width: 6px" });
    view! {
        <div>
            <button type="button" data-hue=at!(hue) aria-label=at!(aria) title=at!(aria) on:click=fire!(on_press) style=css!("width: 100%; height: 104px; padding: 0 2px; box-sizing: border-box; {}; border-radius: 18px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 5px; rotate: {}deg; color: {}; font: 800 14px/1.15 Nunito, sans-serif; cursor: pointer", skin, lean, ink)>
                <Icon icon=icon size=29.0 fill=fill stroke=ink w=2.0 />
                <span style="max-width: 100%; overflow-wrap: anywhere">
                    {txt!(label)}
                </span>
                <span style=css!("display: flex; align-items: center; gap: 3px; padding: 3px 6px; border-radius: 8px; background: {}; font-size: 13px; line-height: 1.15; white-space: nowrap", bg)>
                    <Show when=yes!(free)>
                        <Icon icon="plus" size=12.0 fill="none" stroke=ink w=3.6 />
                    </Show>
                    {txt!(tag)}
                </span>
            </button>
        </div>
    }
}
