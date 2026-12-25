//! Từ NoteChip.dc.html của bản vẽ: ghi chú hoặc đếm ngày ở chỗ hẹp, nơi việc thường là một `TaskChip`. Không có ô tick.
use crate::prelude::*;

#[component]
pub fn NoteChip(
    #[prop(into)] title: Signal<String>,
    #[prop(into, default = "yellow".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "sticky-note".into())] icon: Signal<String>,
    #[prop(into, optional)] date: Signal<String>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] lifted: Signal<bool>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let has_date = calc(move || !date.with(String::is_empty));
    let rim = calc(move || if selected.get() { "#4cc3ff" } else { "var(--edge)" });
    let tap = move |e: ev::MouseEvent| {
        if off_button(&e) {
            on_open.call(e);
        }
    };
    view! {
        <div>
            <div data-grab data-hue=at!(hue) data-lift=at!(lifted) on:pointerdown=fire!(on_grab) on:click=tap style=css!("width: 100%; box-sizing: border-box; padding: 7px 9px; border-radius: 7px; color-scheme: light; background: linear-gradient(172deg, var(--light), var(--halo)); box-shadow: 0 3px 0 {}; display: flex; align-items: flex-start; gap: 8px; color: var(--hink); cursor: pointer", rim)>
                <Icon icon=icon size=19.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                <button type="button" on:click=fire!(on_open) style="flex: 1; min-width: 0; padding: 0; border: 0; background: transparent; color: inherit; font: 800 14px/1.35 Nunito, sans-serif; text-align: left; text-wrap: pretty; overflow-wrap: anywhere; cursor: pointer">
                    <span>{txt!(title)}</span>
                    <Show when=yes!(has_date)>
                        <span style="display: block; margin-top: 2px; font-size: 13px">
                            <span>{txt!(date)}</span>
                        </span>
                    </Show>
                </button>
            </div>
        </div>
    }
}
