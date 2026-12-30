//! Từ DockItem.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn DockItem(
    #[prop(into, default = "Personal".into())] title: Signal<String>,
    #[prop(into, default = "folder".into())] icon: Signal<String>,
    #[prop(into, default = "pink".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "50".into())] count: Signal<String>,
    /// `blank` là để trống chỗ của mũi tên, cho thẳng cột với các dòng gập được.
    #[prop(into, default = "none".into())] chevron: Signal<&'static str>, // ["none","open","closed","blank"]
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] pinned: Signal<bool>,
    #[prop(into, optional)] over: Signal<bool>,
    #[prop(into, optional)] menu_open: Signal<bool>,
    /// Đang ở trên cloud, để máy khác cũng thấy.
    #[prop(into, optional)] cloud: Signal<bool>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_menu: On,
    #[prop(into, optional)] on_more: On,
    #[prop(into, optional)] on_fold: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let hot = RwSignal::new(false);
    let enter = move || hot.set(true);
    let leave = move || hot.set(false);
    let aria = calc(move || t!("Tùy chọn {}", title.get()));
    let more_bg = calc(move || if menu_open.get() { "var(--paper)" } else { "transparent" });
    let more = calc(move || on_more.is_set() && (phone.get() || hot.get() || selected.get() || menu_open.get()));
    let end = calc(move || if more.get() { 44 } else { 8 });
    let more_at = calc(move || if phone.get() { 3 } else { 5 });
    let more_big = calc(move || if phone.get() { 40 } else { 34 });
    let rest = calc(move || if hot.get() && !phone.get() { "var(--hover)" } else { "transparent" });
    let has_count = calc(move || !count.get().is_empty());
    let has_chevron = calc(move || chevron.get() != "none");
    let unfolded = calc(move || chevron.get() == "open");
    let chevron_icon = calc(move || if unfolded.get() { "chevron-down" } else { "chevron-right" });
    let blank = calc(move || chevron.get() == "blank");
    let chevron_show = calc(move || if blank.get() { "hidden" } else { "visible" });
    let can_fold = calc(move || has_chevron.get() && !blank.get() && on_fold.is_set());
    let fold_aria = calc(move || format!("{} {}", if unfolded.get() { t!("Gập") } else { t!("Mở ra") }, title.get()));
    let font = calc(move || if pinned.get() { 17 } else { 16 });
    let normal = calc(move || !selected.get() && !pinned.get());
    let on = calc(move || selected.get() && !pinned.get());
    let special = calc(move || !selected.get() && pinned.get());
    let special_on = calc(move || selected.get() && pinned.get());
    view! {
        <div>
            <div data-hue=at!(hue) data-over=at!(over) on:pointerenter=move |_| enter() on:pointerleave=move |_| leave() on:focusin=move |_| enter() on:focusout=move |e| if focus_left(&e) { leave() } style="position: relative; width: 100%; border-radius: 14px">
                <Show when=yes!(normal)>
                    <button type="button" on:click=fire!(on_press) on:contextmenu=fire!(on_menu) style=css!("box-sizing: border-box; background: {}; border: 2px solid transparent; border-bottom: 4px solid transparent; border-radius: 14px; width: 100%; height: 48px; padding: 0 {}px 0 8px; display: flex; align-items: center; gap: 10px; font: 800 {}px Nunito, sans-serif; color: var(--ink); text-align: left; cursor: pointer", rest, end, font)>
                        <Show when=yes!(has_chevron)>
                            <span style=css!("flex: none; margin-right: -2px; visibility: {}", chevron_show)>
                                <Icon icon=chevron_icon size=18.0 fill="none" stroke="var(--ink-3)" w=3.0 />
                            </span>
                        </Show>
                        <Icon icon=icon size=25.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span data-label>
                                <span>{txt!(title)}</span>
                            </span>
                        </span>
                        <Show when=yes!(has_count)>
                            <CountBadge n=count pale=true />
                        </Show>
                        <Show when=yes!(cloud)>
                            <CloudMark />
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(on)>
                    <button type="button" aria-current="true" on:click=fire!(on_press) on:contextmenu=fire!(on_menu) style=css!("box-sizing: border-box; background: var(--tint); border: 2px solid var(--face); border-bottom: 4px solid var(--face); border-radius: 14px; width: 100%; height: 48px; padding: 0 {}px 0 8px; display: flex; align-items: center; gap: 10px; font: 800 {}px Nunito, sans-serif; color: var(--ink); text-align: left; cursor: pointer", end, font)>
                        <Show when=yes!(has_chevron)>
                            <span style=css!("flex: none; margin-right: -2px; visibility: {}", chevron_show)>
                                <Icon icon=chevron_icon size=18.0 fill="none" stroke="var(--ink-3)" w=3.0 />
                            </span>
                        </Show>
                        <Icon icon=icon size=25.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span data-label>
                                <span>{txt!(title)}</span>
                            </span>
                        </span>
                        <Show when=yes!(has_count)>
                            <CountBadge n=count on=true hue=hue />
                        </Show>
                        <Show when=yes!(cloud)>
                            <CloudMark />
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(special)>
                    <button type="button" on:click=fire!(on_press) on:contextmenu=fire!(on_menu) style=css!("box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 16px; width: 100%; height: 52px; padding: 0 {}px 0 8px; display: flex; align-items: center; gap: 10px; font: 800 {}px Nunito, sans-serif; color: var(--ink); text-align: left; cursor: pointer", end, font)>
                        <Show when=yes!(has_chevron)>
                            <span style=css!("flex: none; margin-right: -2px; visibility: {}", chevron_show)>
                                <Icon icon=chevron_icon size=18.0 fill="none" stroke="var(--ink-3)" w=3.0 />
                            </span>
                        </Show>
                        <Icon icon=icon size=25.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span data-label>
                                <span>{txt!(title)}</span>
                            </span>
                        </span>
                        <Show when=yes!(has_count)>
                            <CountBadge n=count />
                        </Show>
                        <Show when=yes!(cloud)>
                            <CloudMark />
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(special_on)>
                    <button type="button" aria-current="true" on:click=fire!(on_press) on:contextmenu=fire!(on_menu) style=css!("box-sizing: border-box; background: var(--tint); border: 2px solid var(--face); border-bottom: 5px solid var(--face); border-radius: 16px; width: 100%; height: 52px; padding: 0 {}px 0 8px; display: flex; align-items: center; gap: 10px; font: 800 {}px Nunito, sans-serif; color: var(--ink); text-align: left; cursor: pointer", end, font)>
                        <Show when=yes!(has_chevron)>
                            <span style=css!("flex: none; margin-right: -2px; visibility: {}", chevron_show)>
                                <Icon icon=chevron_icon size=18.0 fill="none" stroke="var(--ink-3)" w=3.0 />
                            </span>
                        </Show>
                        <Icon icon=icon size=25.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span data-label>
                                <span>{txt!(title)}</span>
                            </span>
                        </span>
                        <Show when=yes!(has_count)>
                            <CountBadge n=count on=true hue=hue />
                        </Show>
                        <Show when=yes!(cloud)>
                            <CloudMark />
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(can_fold)>
                    <button type="button" on:click=fire!(on_fold) on:contextmenu=fire!(on_menu) data-fold aria-label=at!(fold_aria) title=at!(fold_aria) aria-expanded=at!(unfolded) style="position: absolute; left: 2px; top: 5px; width: 33px; height: 36px; padding: 0; border: 0; border-radius: 10px; background: transparent; cursor: pointer" />
                </Show>
                <Show when=yes!(more)>
                    <button type="button" on:click=fire!(on_more) on:contextmenu=fire!(on_menu) aria-label=at!(aria) title=at!(aria) aria-haspopup="menu" style=css!("position: absolute; right: {}px; top: {}px; width: {}px; height: {}px; padding: 0; border: 0; border-radius: 10px; background: {}; display: flex; align-items: center; justify-content: center; cursor: pointer", more_at, more_at, more_big, more_big, more_bg)>
                        <Icon icon="ellipsis" size=21.0 fill="none" stroke="var(--ink-2)" w=2.6 />
                    </button>
                </Show>
            </div>
        </div>
    }
}
