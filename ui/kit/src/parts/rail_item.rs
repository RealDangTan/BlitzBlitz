//! Từ RailItem.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn RailItem(
    #[prop(into, default = "Tasks".into())] label: Signal<String>,
    #[prop(into, default = "square-check".into())] icon: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink","gray"]
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, optional)] icon_only: Signal<bool>,
    #[prop(into, optional)] href: Signal<String>,
    #[prop(into, optional)] me: Signal<Option<Face>>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let plain = calc(move || me.with(Option::is_none));
    let face = calc(move || me.get().unwrap_or_default());

    let go = calc(move || !on.get() && !href.with(String::is_empty));
    let off = calc(move || !on.get() && !go.get());
    let has_label = calc(move || !icon_only.get());
    view! {
        <div>
            <div data-hue=at!(hue) style="width: 74px; height: 100%">
                <Show when=yes!(on)>
                    <button type="button" on:click=fire!(on_press) data-rail aria-label=at!(label) title=at!(label) aria-current="page" style="box-sizing: border-box; width: 100%; height: 100%; margin: 0; padding: 14px 0; border: 0; border-bottom: 2px solid var(--line); border-radius: 0; background: var(--face); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px; color: var(--hink); font: 800 15px/1 Nunito, sans-serif; letter-spacing: .08em; text-transform: uppercase; text-decoration: none; cursor: pointer">
                        <Show when=yes!(plain)>
                            <Icon icon=icon size=28.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                        </Show>
                        <Show when=yes!(me)>
                            <Avatar who=sig!(face.who) hue=sig!(face.hue) photo=sig!(face.photo) size=46.0 />
                        </Show>
                        <Show when=yes!(has_label)>
                            <span style="writing-mode: vertical-rl; transform: rotate(180deg)">
                                <span>{txt!(label)}</span>
                            </span>
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(go)>
                    <a href=at!(href) on:click=move |e| on_press.follow(e) data-rail aria-label=at!(label) title=at!(label) style="box-sizing: border-box; width: 100%; height: 100%; margin: 0; padding: 14px 0; border: 0; border-bottom: 2px solid var(--line); border-radius: 0; background: transparent; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px; color: var(--ink-3); font: 800 15px/1 Nunito, sans-serif; letter-spacing: .08em; text-transform: uppercase; text-decoration: none; cursor: pointer">
                        <Show when=yes!(plain)>
                            <Icon icon=icon size=28.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </Show>
                        <Show when=yes!(me)>
                            <Avatar who=sig!(face.who) hue=sig!(face.hue) photo=sig!(face.photo) size=46.0 />
                        </Show>
                        <Show when=yes!(has_label)>
                            <span style="writing-mode: vertical-rl; transform: rotate(180deg)">
                                <span>{txt!(label)}</span>
                            </span>
                        </Show>
                    </a>
                </Show>
                <Show when=yes!(off)>
                    <button type="button" on:click=fire!(on_press) data-rail aria-label=at!(label) title=at!(label) style="box-sizing: border-box; width: 100%; height: 100%; margin: 0; padding: 14px 0; border: 0; border-bottom: 2px solid var(--line); border-radius: 0; background: transparent; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px; color: var(--ink-3); font: 800 15px/1 Nunito, sans-serif; letter-spacing: .08em; text-transform: uppercase; text-decoration: none; cursor: pointer">
                        <Show when=yes!(plain)>
                            <Icon icon=icon size=28.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </Show>
                        <Show when=yes!(me)>
                            <Avatar who=sig!(face.who) hue=sig!(face.hue) photo=sig!(face.photo) size=46.0 />
                        </Show>
                        <Show when=yes!(has_label)>
                            <span style="writing-mode: vertical-rl; transform: rotate(180deg)">
                                <span>{txt!(label)}</span>
                            </span>
                        </Show>
                    </button>
                </Show>
            </div>
        </div>
    }
}
