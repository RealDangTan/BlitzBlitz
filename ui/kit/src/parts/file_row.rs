//! Từ FileRow.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn FileRow(
    #[prop(into, default = "Poster cà phê".into())] title: Signal<String>,
    #[prop(into, default = "JPG".into())] ext: Signal<String>,
    #[prop(into, optional)] sub: Signal<String>,
    /// Trống là không có icon.
    #[prop(into, optional)] icon: Signal<String>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] menu_open: Signal<bool>,
    /// Đang ở trên cloud, để máy khác cũng thấy.
    #[prop(into, optional)] cloud: Signal<bool>,
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_menu: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let hot = RwSignal::new(false);
    let enter = move || hot.set(true);
    let leave = move || hot.set(false);
    let aria = calc(move || t!("Tùy chọn {}", title.get()));
    let more_bg = calc(move || if menu_open.get() { "var(--paper)" } else { "transparent" });
    let on_more = move |e: ev::MouseEvent| {
        e.stop_propagation();
        on_menu.call(e);
    };
    let off = calc(move || !selected.get());
    let has_ext = calc(move || !ext.with(String::is_empty));
    let has_sub = calc(move || !sub.with(String::is_empty));
    let more_at = calc(move || if phone.get() { 2 } else { 3 });
    let more_big = calc(move || if phone.get() { 40 } else { 32 });
    let tall = calc(move || match (has_sub.get(), phone.get()) {
        (true, _) => 56,
        (_, true) => 44,
        _ => 40,
    });
    let more = calc(move || on_menu.is_set() && (phone.get() || hot.get() || selected.get() || menu_open.get()));
    // Trên máy tính nút "…" hiện ra ngay trên đuôi file, và chỗ đó luôn để sẵn, nên rê chuột qua thì không gì nhảy chỗ.
    let swaps = calc(move || on_menu.is_set() && !phone.get());
    let end = calc(move || if on_menu.is_set() && phone.get() { 44 } else { 12 });
    let has_tail = calc(move || has_ext.get() || swaps.get());
    let tail_wide = calc(move || if swaps.get() { 18 } else { 0 });
    let ext_seen = calc(move || if swaps.get() && more.get() { "0" } else { "1" });
    let rest = calc(move || if on_menu.is_set() && hot.get() && !phone.get() { "var(--hover)" } else { "transparent" });
    view! {
        <div>
            <div data-hue=at!(hue) on:pointerenter=move |_| enter() on:pointerleave=move |_| leave() on:focusin=move |_| enter() on:focusout=move |e| if focus_left(&e) { leave() } on:contextmenu=fire!(on_menu) style="position: relative; width: 100%">
                <Show when=yes!(off)>
                    <button type="button" on:click=fire!(on_press) style=css!("box-sizing: border-box; background: {}; border: 2px solid transparent; border-bottom: 4px solid transparent; border-radius: 14px; width: 100%; height: {}px; padding: 0 {}px 0 12px; display: flex; align-items: center; gap: 8px; color: var(--ink-2); font: 700 15px/1.35 Nunito, sans-serif; text-align: left; cursor: pointer", rest, tall, end)>
                        <Show when=yes!(icon)>
                            <Icon icon=icon size=20.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </Show>
                        <span style="flex: 1; min-width: 0">
                            <span style="display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                <span>{txt!(title)}</span>
                            </span>
                            <Show when=yes!(has_sub)>
                                <span style="display: block; font: 700 13px/1.3 Nunito, sans-serif; color: var(--ink-mid); white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                    <span>{txt!(sub)}</span>
                                </span>
                            </Show>
                        </span>
                        <Show when=yes!(cloud)>
                            <CloudMark />
                        </Show>
                        <Show when=yes!(has_tail)>
                            <span style=css!("flex: none; min-width: {}px; text-align: right; opacity: {}; font-size: 12px; font-weight: 800; color: var(--ink-3)", tail_wide, ext_seen)>
                                <span>{txt!(ext)}</span>
                            </span>
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(selected)>
                    <button type="button" on:click=fire!(on_press) aria-current="true" style=css!("box-sizing: border-box; background: var(--tint); border: 2px solid var(--face); border-bottom: 4px solid var(--face); border-radius: 14px; width: 100%; height: {}px; padding: 0 {}px 0 12px; display: flex; align-items: center; gap: 8px; color: var(--ink); font: 800 15px/1.35 Nunito, sans-serif; text-align: left; cursor: pointer", tall, end)>
                        <Show when=yes!(icon)>
                            <Icon icon=icon size=20.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </Show>
                        <span style="flex: 1; min-width: 0">
                            <span style="display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                <span>{txt!(title)}</span>
                            </span>
                            <Show when=yes!(has_sub)>
                                <span style="display: block; font: 700 13px/1.3 Nunito, sans-serif; color: var(--ink-mid); white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                    <span>{txt!(sub)}</span>
                                </span>
                            </Show>
                        </span>
                        <Show when=yes!(cloud)>
                            <CloudMark />
                        </Show>
                        <Show when=yes!(has_tail)>
                            <span style=css!("flex: none; min-width: {}px; text-align: right; opacity: {}; font-size: 12px; font-weight: 800; color: var(--ink-3)", tail_wide, ext_seen)>
                                <span>{txt!(ext)}</span>
                            </span>
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(more)>
                    <button type="button" on:click=on_more aria-label=at!(aria) title=at!(aria) aria-haspopup="menu" style=css!("position: absolute; right: {}px; top: {}px; width: {}px; height: {}px; padding: 0; border: 0; border-radius: 10px; background: {}; display: flex; align-items: center; justify-content: center; cursor: pointer", more_at, more_at, more_big, more_big, more_bg)>
                        <Icon icon="ellipsis" size=19.0 fill="none" stroke="var(--ink-2)" w=2.6 />
                    </button>
                </Show>
            </div>
        </div>
    }
}
