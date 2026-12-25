//! Từ PicPick.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn PicPick(
    #[prop(into, default = "Núi sớm".into())] title: Signal<String>,
    #[prop(into, default = "mountain".into())] art: Signal<String>,
    #[prop(into, optional)] note: Signal<String>,
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let has_note = calc(move || !note.with(String::is_empty));
    let aria = calc(move || {
        let title = title.get();
        if on.get() { t!("{title}, đã có trên board", title) } else { t!("Đặt {title} lên board", title) }
    });
    let url = Memo::new(move |_| art.with(|a| picture_url(a, true)));
    let drawn = calc(move || url.with(Option::is_none));
    view! {
        <div>
            <button type="button" on:click=fire!(on_press) aria-label=at!(aria) title=at!(aria) style="position: relative; display: block; width: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 16px; padding: 0; overflow: hidden; color: var(--ink); font-family: inherit; text-align: left; cursor: pointer">
                <Show when=yes!(drawn)>
                    <Pic art=art radius=0.0 />
                </Show>
                <Show when=yes!(url)>
                    <img src=at!(url) alt="" loading="lazy" draggable="false" style="display: block; width: 100%" />
                </Show>
                <Show when=yes!(on)>
                    <span aria-hidden="true" data-hue="mint" style="position: absolute; right: 8px; top: 8px; width: 28px; height: 28px; box-sizing: border-box; border: 2px solid var(--edge); border-radius: 50%; background: var(--face); display: flex; align-items: center; justify-content: center">
                        <Icon icon="check" size=16.0 fill="none" stroke="var(--hink)" w=3.6 />
                    </span>
                </Show>
                <span style="display: block; padding: 8px 10px 9px; border-top: 2px solid var(--line)">
                    <span style="display: block; font-size: 14px; line-height: 1.3; font-weight: 800; overflow-wrap: anywhere">
                        <span>{txt!(title)}</span>
                    </span>
                    <Show when=yes!(has_note)>
                        <span style="display: block; margin-top: 1px; font-size: 13px; line-height: 1.3; font-weight: 700; color: var(--ink-3)">
                            <span>{txt!(note)}</span>
                        </span>
                    </Show>
                </span>
            </button>
        </div>
    }
}
