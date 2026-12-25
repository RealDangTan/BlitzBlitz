//! Từ ProjectCard.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ProjectCard(
    #[prop(into, default = "App đặt bàn cà phê".into())] title: Signal<String>,
    #[prop(into, default = "6 file".into())] note: Signal<String>,
    #[prop(into, default = "folder".into())] icon: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    /// Ba file đầu, xem [`Look`].
    #[prop(into, optional)]
    cover: Signal<Vec<Look>>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let nth = move |i: usize| calc(move || cover.with(|c| c.get(i).cloned().unwrap_or_default()));
    let (a, b, c) = (nth(0), nth(1), nth(2));
    let high = calc(move || if phone.get() { 112 } else { 128 });
    let foot = calc(move || if phone.get() { "9px 10px 10px; gap: 8px" } else { "10px 12px 12px; gap: 9px" });
    let name = calc(move || if phone.get() { "text-wrap: pretty; overflow-wrap: anywhere" } else { "white-space: nowrap; overflow: hidden; text-overflow: ellipsis" });
    let aria = calc(move || t!("Mở project {}", title.get()));
    view! {
        <div>
            <button type="button" data-hue=at!(hue) aria-label=at!(aria) on:click=fire!(on_press) style="width: 100%; padding: 0; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 6px solid var(--line); border-radius: 20px; overflow: hidden; display: block; color: var(--ink); font: 800 15px/1.3 Nunito, sans-serif; text-align: left; cursor: pointer">
                <div style=css!("height: {}px; display: grid; grid-template-columns: 1.7fr 1fr; grid-template-rows: 1fr 1fr; gap: 3px; background: var(--paper)", high)>
                    <div style="grid-row: 1 / 3; min-width: 0; min-height: 0">
                        <FileThumb f={a} {..} style="height: 100%" />
                    </div>
                    <div style="; min-width: 0; min-height: 0">
                        <FileThumb f={b} {..} style="height: 100%" />
                    </div>
                    <div style="; min-width: 0; min-height: 0">
                        <FileThumb f={c} {..} style="height: 100%" />
                    </div>
                </div>
                <div style=css!("padding: {}; border-top: 2px solid var(--line); display: flex; align-items: center", foot)>
                    <Icon icon=icon size=24.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                    <span style="flex: 1; min-width: 0">
                        <span style=css!("display: block; {}", name)>
                            <span>{txt!(title)}</span>
                        </span>
                        <span style="display: block; font-size: 14px; color: var(--ink-3)">
                            <span>{txt!(note)}</span>
                        </span>
                    </span>
                </div>
            </button>
        </div>
    }
}
