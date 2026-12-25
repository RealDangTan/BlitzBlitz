//! Từ Chip.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Chip(
    #[prop(into, default = "Ngày mai, 15:00".into())] label: Signal<String>,
    #[prop(into, default = "calendar".into())] icon: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(into, optional)] href: Signal<String>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_clear: On,
) -> impl IntoView {
    let link = calc(move || !href.get().is_empty());
    let plain = calc(move || !link.get());
    let can_clear = on_clear.is_set();
    let solo = calc(move || plain.get() && !can_clear);
    let solo_link = calc(move || link.get() && !can_clear);
    let lit = calc(move || link.get() || on.get());
    let look = move |yes: &'static str, no: &'static str| calc(move || if lit.get() { yes } else { no });
    let (ink, bg) = (look("var(--tink)", "var(--ink-2)"), look("var(--tint)", "var(--paper)"));
    let (rim, dot) = (look("var(--face)", "var(--line)"), look("var(--light)", "var(--line)"));
    let has_icon = calc(move || !icon.get().is_empty());
    let pad = calc(move || if has_icon.get() { "0 0 0 10px" } else { "0 0 0 12px" });
    let clear_label = calc(move || t!("Bỏ {}", label.get()));
    view! {
        <div>
            <div data-hue=at!(hue) style="max-width: 100%">
                <Show when=yes!(solo)>
                    <button type="button" on:click=fire!(on_press) aria-pressed=at!(on) style=css!("box-sizing: border-box; width: max-content; max-width: 100%; height: 38px; border: 2px solid {}; border-bottom-width: 4px; border-radius: 12px; background: {}; padding: 0 12px; display: flex; align-items: center; gap: 7px; color: {}; font: 800 14px/1.2 Nunito, sans-serif; cursor: pointer", rim, bg, ink)>
                        <Show when=yes!(has_icon)>
                            <Icon icon=icon size=17.0 fill="none" stroke=ink w=2.4 />
                        </Show>
                        <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span>{txt!(label)}</span>
                        </span>
                    </button>
                </Show>
                <Show when=yes!(solo_link)>
                    <a href=at!(href) style=css!("box-sizing: border-box; width: max-content; max-width: 100%; height: 38px; border: 2px solid {}; border-bottom-width: 4px; border-radius: 12px; background: {}; padding: 0 12px; display: flex; align-items: center; gap: 7px; color: {}; font: 800 14px/1.2 Nunito, sans-serif; text-decoration: none; cursor: pointer", rim, bg, ink)>
                        <Show when=yes!(has_icon)>
                            <Icon icon=icon size=17.0 fill="none" stroke=ink w=2.4 />
                        </Show>
                        <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span>{txt!(label)}</span>
                        </span>
                    </a>
                </Show>
                <Show when=move || can_clear>
                    <div style=css!("box-sizing: border-box; width: max-content; max-width: 100%; height: 38px; border: 2px solid {}; border-bottom-width: 4px; border-radius: 12px; background: {}; display: flex; align-items: center", rim, bg)>
                        <Show when=yes!(plain)>
                            <button type="button" on:click=fire!(on_press) aria-pressed=at!(on) style=css!("flex: 0 1 auto; min-width: 0; height: 32px; box-sizing: border-box; padding: {}; border: 0; border-radius: 9px; background: transparent; display: flex; align-items: center; gap: 7px; color: {}; font: 800 14px/1.2 Nunito, sans-serif; text-decoration: none; cursor: pointer", pad, ink)>
                                <Show when=yes!(has_icon)>
                                    <Icon icon=icon size=17.0 fill="none" stroke=ink w=2.4 />
                                </Show>
                                <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                    <span>{txt!(label)}</span>
                                </span>
                            </button>
                        </Show>
                        <Show when=yes!(link)>
                            <a href=at!(href) style=css!("flex: 0 1 auto; min-width: 0; height: 32px; box-sizing: border-box; padding: {}; border: 0; border-radius: 9px; background: transparent; display: flex; align-items: center; gap: 7px; color: {}; font: 800 14px/1.2 Nunito, sans-serif; text-decoration: none; cursor: pointer", pad, ink)>
                                <Show when=yes!(has_icon)>
                                    <Icon icon=icon size=17.0 fill="none" stroke=ink w=2.4 />
                                </Show>
                                <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                    <span>{txt!(label)}</span>
                                </span>
                            </a>
                        </Show>
                        <button type="button" on:click=fire!(on_clear) data-clear aria-label=at!(clear_label) title=at!(clear_label) style="flex: none; width: 32px; height: 32px; padding: 0; border: 0; border-radius: 9px; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                            <span style=css!("width: 20px; height: 20px; border-radius: 50%; background: {}; display: flex; align-items: center; justify-content: center", dot)>
                                <Icon icon="x" size=12.0 fill="none" stroke=ink w=3.6 />
                            </span>
                        </button>
                    </div>
                </Show>
            </div>
        </div>
    }
}
