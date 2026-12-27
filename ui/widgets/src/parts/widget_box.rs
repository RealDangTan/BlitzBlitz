//! Từ WidgetBox.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn WidgetBox(
    #[prop(into, default = t!("Hôm nay").into())] title: Signal<String>,
    #[prop(into, default = "square-check".into())] icon: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] note: Signal<String>,
    #[prop(into, default = "white".into())] tone: Signal<&'static str>, // ["white","color"]
    #[prop(into, optional)] float: Signal<bool>,
    #[prop(into, optional)] pinned: Signal<bool>,
    #[prop(into, default = true.into())] can_pin: Signal<bool>,
    #[prop(into, optional)] add_label: Signal<String>,
    #[prop(into, optional)] on_add: On,
    #[prop(into, optional)] on_pin: On,
    /// Có thì thêm nút thu nhỏ thành thẻ con.
    #[prop(into, optional)] on_fold: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] href: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let sample = children.is_none();
    let color = calc(move || tone.get() == "color");
    let bg = calc(move || if color.get() { "var(--halo)" } else { "var(--paper)" });
    let rim = calc(move || match (color.get(), float.get() || phone.get()) {
        (true, _) => "var(--light)",
        (_, true) => "var(--line-2)",
        _ => "var(--line)",
    });
    let desk = calc(move || !phone.get());
    let link = calc(move || phone.get() && href.with(|h| !h.is_empty()));
    let opens = calc(move || phone.get() && !link.get());
    let has_note = calc(move || note.with(|n| !n.is_empty()));
    let can_add = calc(move || add_label.with(|l| !l.is_empty()));
    let go_label = calc(move || match note.get() {
        n if n.is_empty() => t!("{}, mở trong BlitzBlitz", title.get()),
        n => t!("{}, {n}, mở trong BlitzBlitz", title.get(), n),
    });
    let act = calc(move || if float.get() { "x" } else { "pin" }.to_owned());
    let act_kind = calc(move || if pinned.get() && !float.get() { "box" } else { "plain" });
    let act_label = calc(move || match float.get() || pinned.get() {
        true => t!("Bỏ ghim {}", title.get()),
        false => t!("Ghim {} ra desktop", title.get()),
    });
    let can_fold = on_fold.is_set();
    let fold_label = calc(move || t!("Thu nhỏ {}", title.get()));
    let how = calc(move || match (float.get(), can_pin.get()) {
        (true, _) => t!("Kéo để dời chỗ"),
        (_, true) => t!("Kéo lên xuống để xếp chỗ, kéo ra desktop để ghim"),
        _ => t!("Kéo để xếp chỗ"),
    });
    view! {
        <div>
            <section data-widget=at!(title) data-hue=at!(hue) style=css!("width: 100%; box-sizing: border-box; padding: 4px 12px 13px 14px; background: {}; border: 2px solid {}; border-bottom: 6px solid {}; border-radius: 22px", bg, rim, rim)>
                <Show when=yes!(link)>
                    <a href=at!(href) aria-label=at!(go_label) style="width: 100%; height: 44px; box-sizing: border-box; margin: 0 0 2px; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; gap: 9px; color: var(--ink); text-align: left; text-decoration: none; cursor: pointer">
                        <Icon icon=icon size=22.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <span style="flex: 1; min-width: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                            <span>{txt!(title)}</span>
                        </span>
                        <Show when=yes!(has_note)>
                            <span style="font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                                <span>{txt!(note)}</span>
                            </span>
                        </Show>
                    </a>
                </Show>
                <Show when=yes!(opens)>
                    <button type="button" on:click=fire!(on_open) aria-label=at!(go_label) style="width: 100%; height: 44px; box-sizing: border-box; margin: 0 0 2px; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; gap: 9px; color: var(--ink); text-align: left; text-decoration: none; cursor: pointer">
                        <Icon icon=icon size=22.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <span style="flex: 1; min-width: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                            <span>{txt!(title)}</span>
                        </span>
                        <Show when=yes!(has_note)>
                            <span style="font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                                <span>{txt!(note)}</span>
                            </span>
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(desk)>
                    <header on:pointerdown=fire!(on_grab) title=at!(how) style="height: 44px; margin-bottom: 2px; display: flex; align-items: center; gap: 9px; cursor: grab; touch-action: none">
                        <Icon icon=icon size=22.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <h3 style="margin: 0; flex: 1; min-width: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; color: var(--ink); white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                            <span>{txt!(title)}</span>
                        </h3>
                        <Show when=yes!(has_note)>
                            <span style="font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                                <span>{txt!(note)}</span>
                            </span>
                        </Show>
                        <Show when=yes!(can_add)>
                            <IconButton icon="plus" label=add_label kind="plain" size=36.0 glyph=19.0 w=3.0 on_press=on_add />
                        </Show>
                        <Show when=move || can_fold>
                            <IconButton icon="minus" label=fold_label kind="plain" size=36.0 glyph=18.0 w=3.0 on_press=on_fold />
                        </Show>
                        <Show when=yes!(can_pin)>
                            <IconButton icon=act label=act_label kind=act_kind on=pinned size=36.0 glyph=18.0 w=2.4 on_press=on_pin />
                        </Show>
                    </header>
                </Show>
                {children.map(|c| c())}
                <Show when=move || sample>
                    <div style="padding: 18px 0; font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                        {t!("Nội dung widget")}
                    </div>
                </Show>
            </section>
        </div>
    }
}
