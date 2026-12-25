//! Từ WidgetBar.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn WidgetBar(
    #[prop(into, default = "Thứ tư, 23/12".into())] date: Signal<String>,
    /// Thanh nằm ở mép phải màn hình.
    #[prop(into, optional)] right: Signal<bool>,
    #[prop(into, optional)] keep: Signal<bool>,
    #[prop(into, optional)] on_keep: On,
    #[prop(into, optional)] on_settings: On,
    children: Children,
) -> impl IntoView {
    let side = calc(move || if right.get() { "right: 0" } else { "left: 0" });
    let edge = calc(move || if right.get() { "border-left" } else { "border-right" });
    let keep_kind = calc(move || if keep.get() { "box" } else { "plain" });
    let keep_label = calc(move || if keep.get() { t!("Để thanh tự đóng") } else { t!("Giữ thanh luôn mở") }.to_owned());
    view! {
        <div>
            <aside aria-label=t!("Thanh widget") style=css!("position: absolute; {}; top: 0; bottom: 0; width: 344px; box-sizing: border-box; background: var(--dock); {}: 2px solid var(--line-2); box-shadow: 0 0 40px rgba(35, 40, 74, .22); display: flex; flex-direction: column", side, edge)>
                <header style="flex: none; height: 60px; box-sizing: border-box; padding: 6px 10px 0 18px; display: flex; align-items: center; gap: 2px">
                    <h2 style="margin: 0; flex: 1; font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; color: var(--ink)">
                        <span>{txt!(date)}</span>
                    </h2>
                    <IconButton icon="lock" label=keep_label kind=keep_kind on=keep size=40.0 glyph=19.0 on_press=on_keep />
                    <IconButton icon="settings" label=t!("Cài đặt widget") kind="plain" size=40.0 glyph=20.0 on_press=on_settings />
                </header>
                <div data-scroll style="flex: 1; min-height: 0; overflow: hidden auto; scrollbar-width: none; padding: 2px 14px 16px; display: flex; flex-direction: column; gap: 10px">
                    {children()}
                </div>
            </aside>
        </div>
    }
}
