//! Từ DoneCard.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn DoneCard(
    #[prop(into, default = "Poster khai trương quán".into())] title: Signal<String>,
    #[prop(into, default = "In 40 tờ, dán ở 3 quán quen.".into())] result: Signal<String>,
    #[prop(into, optional)] art: Signal<String>,
    #[prop(into, default = "Side Hustle, Blog".into())] place: Signal<String>,
    #[prop(into, default = "20/12".into())] day: Signal<String>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] big: Signal<bool>,
    #[prop(into, optional)] on_toggle: On,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_ask: On,
) -> impl IntoView {
    let has_art = calc(move || !art.get().is_empty());
    let has_result = calc(move || !result.get().is_empty());
    let can_ask = calc(move || !has_result.get() && big.get() && on_ask.is_set());
    let tap = move |e: ev::MouseEvent| {
        if off_button(&e) {
            on_open.call(e);
        }
    };
    view! {
        <div>
            <article data-hue=at!(hue) on:click=tap style="cursor: pointer; width: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 18px; overflow: hidden">
                <Show when=yes!(has_art)>
                    <button type="button" tabindex="-1" aria-hidden="true" on:click=fire!(on_open) style="display: block; width: 100%; padding: 0; border: 0; background: transparent; cursor: pointer">
                        <Photo src=art height="156px" radius=0.0 />
                    </button>
                </Show>
                <div style="padding: 12px 14px 0; display: flex; align-items: flex-start; gap: 10px">
                    <TaskCheck done=true size=24.0 on_press=on_toggle />
                    <button type="button" data-tap on:click=fire!(on_open) style="flex: 1; min-width: 0; padding: 1px 0 0; border: 0; background: transparent; color: var(--ink); font: 800 16px/1.35 Nunito, sans-serif; text-align: left; text-wrap: pretty; cursor: pointer">
                        <span>{txt!(title)}</span>
                    </button>
                </div>
                <Show when=yes!(has_result)>
                    <div style="margin: 10px 12px 0; padding: 9px 12px 10px; border-radius: 12px; background: var(--halo); color: var(--ink); font-size: 15px; line-height: 1.42; font-weight: 700; text-wrap: pretty">
                        <span>{txt!(result)}</span>
                    </div>
                </Show>
                <Show when=yes!(can_ask)>
                    <div style="padding: 10px 12px 0">
                        <button type="button" on:click=fire!(on_ask) style="width: 100%; min-height: 40px; box-sizing: border-box; padding: 0 12px; border: 2px dashed var(--light); border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 8px; color: var(--blue); font: 800 15px/1.2 Nunito, sans-serif; cursor: pointer">
                            <Icon icon="plus" size=16.0 fill="none" stroke="var(--blue)" w=3.4 />
                            {t!("Thêm kết quả")}
                        </button>
                    </div>
                </Show>
                <div style="padding: 9px 14px 11px; display: flex; align-items: center; gap: 7px; font-size: 13px; line-height: 1.3; font-weight: 800; color: var(--ink-3)">
                    <span aria-hidden="true" style="flex: none; width: 12px; height: 12px; box-sizing: border-box; border-radius: 4px; background: var(--face); border-bottom: 3px solid var(--edge)" />
                    <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                        <span>{txt!(place)}</span>
                    </span>
                    <span style="flex: none">
                        <span>{txt!(day)}</span>
                    </span>
                </div>
            </article>
        </div>
    }
}
