//! Từ BarButton.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn BarButton(
    #[prop(into, default = "funnel".into())] icon: Signal<String>,
    #[prop(into, default = "Filter".into())] text: Signal<String>,
    #[prop(into, default = "Filter".into())] label: Signal<String>,
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, optional)] open: Signal<bool>,
    #[prop(into, optional)] count: Signal<String>,
    /// Mũi tên nhỏ báo là bấm vào có menu.
    #[prop(into, optional)]
    more: Signal<bool>,
    #[prop(into, default = t!("Bỏ lọc").into())] clear_label: Signal<String>,
    #[prop(into, optional)] on_press: On,
    /// Có nó thì nút có thêm dấu x bên cạnh.
    #[prop(into, optional)]
    on_clear: On,
) -> impl IntoView {
    let can_clear = on_clear.is_set();
    let solo = !can_clear;
    let bg = calc(move || if on.get() { "var(--sky)" } else { "var(--paper)" });
    let rim = calc(move || if on.get() { "#4cc3ff" } else { "var(--line)" });
    let ink = calc(move || if on.get() { "var(--sky-ink)" } else { "var(--ink-2)" });
    let pad = calc(move || if text.get().is_empty() { 11 } else { 13 });
    let gap = calc(move || if text.get().is_empty() { 6 } else { 8 });
    view! {
        <div>
            <div data-box style="width: max-content">
                <Show when=move || solo>
                    <button type="button" on:click=fire!(on_press) aria-label=at!(label) aria-expanded=at!(open) title=at!(label) style=css!("box-sizing: border-box; min-width: 46px; height: 46px; padding: 0 {}px; border: 2px solid {}; border-bottom-width: 5px; border-radius: 14px; background: {}; display: flex; align-items: center; justify-content: center; gap: {}px; color: {}; font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer", pad, rim, bg, gap, ink)>
                        <Icon icon=icon size=20.0 fill="none" stroke=ink w=2.4 />
                        <Show when=yes!(text)>
                            <span>
                                <span>{txt!(text)}</span>
                            </span>
                        </Show>
                        <Show when=yes!(count)>
                            <span aria-hidden="true" style="min-width: 22px; height: 22px; box-sizing: border-box; padding: 0 6px; border-radius: 8px; background: #4cc3ff; font-size: 14px; line-height: 22px; text-align: center">
                                <span>{txt!(count)}</span>
                            </span>
                        </Show>
                        <Show when=yes!(more)>
                            <Icon icon="chevron-down" size=15.0 fill="none" stroke=ink w=3.2 />
                        </Show>
                    </button>
                </Show>
                <Show when=move || can_clear>
                    <div style=css!("box-sizing: border-box; height: 46px; border: 2px solid {}; border-bottom-width: 5px; border-radius: 14px; background: {}; display: flex; align-items: center", rim, bg)>
                        <button type="button" on:click=fire!(on_press) aria-label=at!(label) aria-expanded=at!(open) title=at!(label) style=css!("height: 39px; padding: 0 0 0 {}px; border: 0; border-radius: 11px; background: transparent; display: flex; align-items: center; justify-content: center; gap: {}px; color: {}; font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer", pad, gap, ink)>
                            <Icon icon=icon size=20.0 fill="none" stroke=ink w=2.4 />
                            <Show when=yes!(text)>
                                <span>
                                    <span>{txt!(text)}</span>
                                </span>
                            </Show>
                            <Show when=yes!(count)>
                                <span aria-hidden="true" style="min-width: 22px; height: 22px; box-sizing: border-box; padding: 0 6px; border-radius: 8px; background: #4cc3ff; font-size: 14px; line-height: 22px; text-align: center">
                                    <span>{txt!(count)}</span>
                                </span>
                            </Show>
                        </button>
                        <button type="button" on:click=fire!(on_clear) aria-label=at!(clear_label) title=at!(clear_label) style="width: 34px; height: 39px; padding: 0; border: 0; border-radius: 11px; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                            <Icon icon="x" size=17.0 fill="none" stroke=ink w=3.0 />
                        </button>
                    </div>
                </Show>
            </div>
        </div>
    }
}
