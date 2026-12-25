//! Từ TabItem.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn TabItem(
    #[prop(into, default = "Tasks".into())] label: Signal<String>,
    #[prop(into, default = "square-check".into())] icon: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, optional)] icon_only: Signal<bool>,
    #[prop(into, optional)] first: Signal<bool>,
    #[prop(into, optional)] href: Signal<String>,
    #[prop(into, optional)] me: Signal<Option<Face>>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let plain = calc(move || me.with(Option::is_none));
    let face = calc(move || me.get().unwrap_or_default());

    let off = calc(move || !on.get());
    let has_label = calc(move || !icon_only.get());
    let line = calc(move || if first.get() { "0" } else { "2px" });
    view! {
        <div>
            <style>".tab-item{padding-bottom:max(20px,env(safe-area-inset-bottom,0px))!important}"</style>
            <div data-hue=at!(hue) style="width: 100%; height: 100%">
                <Show when=yes!(on)>
                    <button type="button" class="tab-item" data-rail aria-label=at!(label) aria-current="page" on:click=fire!(on_press) style=css!("box-sizing: border-box; width: 100%; height: 100%; margin: 0; padding: 0 0 20px; border: 0; border-left: {} solid var(--line); border-radius: 0; background: var(--face); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; color: var(--hink); text-decoration: none; cursor: pointer", line)>
                        <Show when=yes!(plain)>
                            <Icon icon=icon size=26.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                        </Show>
                        <Show when=yes!(me)>
                            <Avatar who=sig!(face.who) hue=sig!(face.hue) photo=sig!(face.photo) size=32.0 />
                        </Show>
                        <Show when=yes!(has_label)>
                            <span style="font: 800 13px/1 Nunito, sans-serif; letter-spacing: .03em; text-transform: uppercase">
                                <span>{txt!(label)}</span>
                            </span>
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(off)>
                    <a class="tab-item" href=at!(href) on:click=move |e| on_press.follow(e) data-rail aria-label=at!(label) style=css!("box-sizing: border-box; width: 100%; height: 100%; margin: 0; padding: 0 0 20px; border: 0; border-left: {} solid var(--line); border-radius: 0; background: transparent; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; color: var(--ink-3); text-decoration: none; cursor: pointer", line)>
                        <Show when=yes!(plain)>
                            <Icon icon=icon size=26.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </Show>
                        <Show when=yes!(me)>
                            <Avatar who=sig!(face.who) hue=sig!(face.hue) photo=sig!(face.photo) size=32.0 />
                        </Show>
                        <Show when=yes!(has_label)>
                            <span style="font: 800 13px/1 Nunito, sans-serif; letter-spacing: .03em; text-transform: uppercase">
                                <span>{txt!(label)}</span>
                            </span>
                        </Show>
                    </a>
                </Show>
            </div>
        </div>
    }
}
