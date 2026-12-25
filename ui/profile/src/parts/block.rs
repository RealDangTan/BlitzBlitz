//! Từ Block.dc.html của bản vẽ. Một khối trên Main. Lúc xem thì phẳng. Lúc sắp khối mới mọc núm, mỗi núm là một cột, vì
//! lúc đó khối nhấc lên được.
use crate::dom::near;
use crate::prelude::*;

const SIZES: [&str; 3] = [vi!("Rộng một cột"), vi!("Rộng hai cột"), vi!("Rộng cả hàng")];

#[component]
pub fn Block(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] icon: Signal<String>,
    #[prop(into)] hue: Signal<&'static str>,
    /// Đang rộng mấy cột.
    #[prop(into, default = 2_u8.into())]
    span: Signal<u8>,
    /// Đang sắp khối.
    #[prop(into, optional)]
    edit: Signal<bool>,
    #[prop(optional)] phone: bool,
    #[prop(into, optional)] lifted: Signal<bool>,
    /// Chữ của nút bên phải tên. Trống là không có nút.
    #[prop(into, optional)]
    act: Signal<String>,
    #[prop(into, optional)] on_act: On,
    #[prop(into, optional)] on_edit: On,
    #[prop(into, optional)] on_size: On<u8>,
    #[prop(into, optional)] on_hide: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    children: Children,
) -> impl IntoView {
    let has_edit = on_edit.is_set();
    let studs = move || {
        let one = |_| view! { <span style="width: 58px; height: 14px; box-sizing: border-box; border: 2px solid var(--edge); border-bottom: 0; border-radius: 7px 7px 0 0; background: var(--light)" /> };
        (0..if phone { 1 } else { span.get() }).map(one).collect_view()
    };
    let mark = calc(move || !edit.get() || span.get() > 1);
    let has_act = calc(move || !edit.get() && !act.with(String::is_empty));
    let can_edit = calc(move || has_edit && !edit.get());
    let sizes = calc(move || edit.get() && !phone);
    let top = calc(move || if edit.get() { 9 } else { 0 });
    let fade = calc(move || if lifted.get() { "opacity: .35" } else { "" });
    let end = calc(move || if edit.get() || has_act.get() || can_edit.get() { 6 } else { 14 });
    let hold = calc(move || if edit.get() { "cursor: grab; touch-action: none; user-select: none" } else { "" });
    let pad = if phone { "14px 14px 16px" } else { "16px 18px 18px" };
    let still = calc(move || if edit.get() { "pointer-events: none; user-select: none" } else { "" });
    let edit_say = calc(move || t!("Sửa {}", title.get()));
    let size_say = calc(move || t!("Độ rộng của {}", title.get()));
    let hide_say = calc(move || t!("Cất {} xuống khay", title.get()));
    let grab = move |e: ev::PointerEvent| {
        if edit.get_untracked() && near(&e, "button").is_none() {
            on_grab.call(e);
        }
    };
    let steps = move || {
        (1..=3_u8).map(|n| {
            let on = calc(move || span.get() == n);
            let bg = calc(move || if on.get() { "var(--halo)" } else { "transparent" });
            let ink = calc(move || if on.get() { "var(--tink)" } else { "var(--ink-4)" });
            let say = t!(SIZES[usize::from(n) - 1]);
            let bars = (0..n).map(|_| view! { <span style=css!("width: 7px; height: 14px; border-radius: 3px; background: {}", ink) /> }).collect_view();
            view! {
                <button type="button" aria-label=say title=say aria-pressed=at!(on) on:click=move |_| on_size.call(n) style=css!("height: 28px; min-width: 32px; padding: 0 5px; border: 0; border-radius: 8px; background: {}; display: flex; align-items: center; justify-content: center; gap: 2px; cursor: pointer", bg)>
                    {bars}
                </button>
            }
        }).collect_view()
    };
    view! {
        <div>
            <section data-hue=at!(hue) aria-label=at!(title) style=css!("position: relative; width: 100%; box-sizing: border-box; padding-top: {}px; {}", top, fade)>
                <Show when=yes!(edit)>
                    <div aria-hidden="true" style="position: absolute; left: 26px; top: 0; display: flex; gap: 12px">
                        {studs}
                    </div>
                </Show>
                <div style="position: relative; box-sizing: border-box; border: 2px solid var(--edge); border-bottom-width: 7px; border-radius: 20px; background: var(--paper); overflow: hidden">
                    <header on:pointerdown=grab style=css!("min-height: 48px; box-sizing: border-box; padding: 0 {}px 0 14px; background: var(--face); display: flex; align-items: center; gap: 9px; color: var(--hink); {}", end, hold)>
                        <Show when=yes!(edit)>
                            <span style="flex: none; margin-right: 1px">
                                <Grip label=t!("Kéo để dời") />
                            </span>
                        </Show>
                        <Show when=yes!(mark)>
                            <Icon icon=icon size=24.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                        </Show>
                        <h2 style="flex: 1; min-width: 0; margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 21px; line-height: 1.15; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            {txt!(title)}
                        </h2>
                        <Show when=yes!(has_act)>
                            <button type="button" on:click=fire!(on_act) style="flex: none; min-height: 40px; padding: 0 8px; border: 0; border-radius: 12px; background: transparent; color: var(--hink); font: 800 15px/1.2 Nunito, sans-serif; text-decoration: underline; text-underline-offset: 3px; cursor: pointer">
                                {txt!(act)}
                            </button>
                        </Show>
                        <Show when=yes!(can_edit)>
                            <button type="button" aria-label=at!(edit_say) title=at!(edit_say) on:click=fire!(on_edit) style="flex: none; width: 40px; height: 40px; padding: 0; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                                <Icon icon="pencil" size=20.0 fill="none" stroke="var(--hink)" w=2.4 />
                            </button>
                        </Show>
                        <Show when=yes!(sizes)>
                            <div role="group" aria-label=at!(size_say) style="flex: none; height: 36px; box-sizing: border-box; padding: 0 3px; border: 2px solid var(--edge); border-radius: 12px; background: var(--paper); display: flex; align-items: center">
                                {steps}
                            </div>
                        </Show>
                        <Show when=yes!(edit)>
                            <button type="button" aria-label=at!(hide_say) title=at!(hide_say) on:click=fire!(on_hide) style="flex: none; height: 36px; padding: 0 12px; box-sizing: border-box; border: 2px solid var(--edge); border-radius: 12px; background: var(--paper); color: var(--ink-2); font: 800 15px/1 Nunito, sans-serif; cursor: pointer">
                                {t!("Cất")}
                            </button>
                        </Show>
                    </header>
                    // Đang sắp khối thì ruột khối không bấm được, kể cả bằng bàn phím.
                    <div inert=move || edit.get() style=css!("padding: {pad}; {}", still)>
                        {children()}
                    </div>
                </div>
            </section>
        </div>
    }
}
