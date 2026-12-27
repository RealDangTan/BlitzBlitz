//! Từ FolderPick.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn FolderPick(
    #[prop(into)] title: Signal<String>,
    #[prop(into, optional)] note: Signal<String>,
    #[prop(into, default = "yellow".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "folder".into())] icon: Signal<String>,
    #[prop(into, optional)] on: Signal<bool>,
    /// Có thư mục con để vào xem.
    #[prop(into, optional)]
    deep: Signal<bool>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_enter: On,
) -> impl IntoView {
    let look = calc(move || {
        if on.get() {
            "background: var(--tint); border: 2px solid var(--face); border-bottom-width: 4px"
        } else {
            "background: transparent; border: 2px solid transparent; border-bottom-width: 4px"
        }
    });
    // Vừa chọn vừa có thư mục con thì dấu tích đứng trước mũi tên, không chồng lên nó.
    let room = calc(move || if on.get() && deep.get() { 72 } else { 48 });
    let tick = calc(move || if deep.get() { 46 } else { 16 });
    let into = calc(move || t!("Vào trong {}", title.get()));
    view! {
        <div>
            <div data-hue=at!(hue) style="position: relative; width: 100%">
                <button type="button" on:click=fire!(on_press) aria-pressed=at!(on) style=css!("{}; width: 100%; min-height: 58px; box-sizing: border-box; border-radius: 14px; padding: 6px {}px 6px 10px; display: flex; align-items: center; gap: 12px; text-align: left; cursor: pointer", look, room)>
                    <Icon icon=icon size=28.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                    <span style="flex: 1; min-width: 0">
                        <span style="display: block; font: 800 16px/1.3 Nunito, sans-serif; color: var(--ink); white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                            <span>{txt!(title)}</span>
                        </span>
                        <span style="display: block; font: 700 14px/1.3 Nunito, sans-serif; color: var(--ink-mid)">
                            <span>{txt!(note)}</span>
                        </span>
                    </span>
                </button>
                <Show when=yes!(deep)>
                    <span style="position: absolute; right: 6px; top: 8px">
                        <IconButton icon="chevron-right" label=into kind="plain" size=40.0 glyph=18.0 w=3.2 on_press=on_enter />
                    </span>
                </Show>
                <Show when=yes!(on)>
                    <span aria-hidden="true" style=css!("position: absolute; right: {}px; top: 18px; pointer-events: none", tick)>
                        <Icon icon="check" size=20.0 fill="none" stroke="var(--tink)" w=3.8 />
                    </span>
                </Show>
            </div>
        </div>
    }
}
