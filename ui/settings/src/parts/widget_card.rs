//! Từ WidgetCard.dc.html của bản vẽ.
use crate::prelude::*;

/// Một chỗ mà widget nằm được: thanh widget, desktop hay màn hình chính của điện thoại.
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Place {
    pub label: String,
    pub icon: String,
    pub on: bool,
    #[serde(skip)]
    pub press: On,
}

#[component]
pub fn WidgetCard(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] text: Signal<String>,
    #[prop(into)] art: Signal<WidgetKind>,
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, optional)] places: Signal<Vec<Place>>,
    #[prop(into, optional)] on_toggle: On,
    #[prop(into, optional)] on_tune: On,
    /// Có gì để tùy chỉnh không. Không thì bỏ nút, để không mở ra một bảng trống.
    #[prop(into, default = true.into())]
    can_tune: Signal<bool>,
    /// Còn đang bán trong Shop: thay công tắc bằng nút sang Shop.
    #[prop(into, optional)]
    for_sale: Signal<bool>,
    #[prop(into, optional)] on_shop: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let live = on;
    let off = calc(move || !on.get() && !for_sale.get());
    let has_switch = calc(move || !for_sale.get());
    let seen = calc(move || if on.get() { 1.0 } else { 0.45 });
    let tune = calc(move || t!("Tùy chỉnh {}", title.get()));
    view! {
        <div>
            <Show when=yes!(phone)>
                <article data-widget=at!(title) style="width: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 22px; padding: 14px">
                    <div style="display: flex; gap: 14px">
                        <div style=css!("flex: none; opacity: {}; transition: opacity .16s ease", seen)>
                            <WidgetArt art=art />
                        </div>
                        <div style="flex: 1; min-width: 0">
                            <div style="display: flex; align-items: center; gap: 8px">
                                <h4 style="margin: 0; flex: 1; min-width: 0; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                    <span>{txt!(title)}</span>
                                </h4>
                                <Switch on=on what=title phone=phone on_press=on_toggle />
                            </div>
                            <p style="margin: 2px 0 0; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid); text-wrap: pretty">
                                <span>{txt!(text)}</span>
                            </p>
                        </div>
                    </div>
                    <div style="margin-top: 8px; display: flex; align-items: center; gap: 8px; min-height: 44px">
                        <Show when=yes!(live)>
                            <Each list=places key=|i, _| i let:s>
                                <Chip label=sig!(s.label) icon=sig!(s.icon) hue="sky" on=sig!(s.on) on_press=sig!(s.press) />
                            </Each>
                            <span style="flex: 1" />
                            <Show when=yes!(can_tune)>
                                <IconButton icon="sliders-horizontal" label=tune kind="plain" size=44.0 glyph=21.0 w=2.6 on_press=on_tune />
                            </Show>
                        </Show>
                        <Show when=yes!(off)>
                            <span style="font: 700 14px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                                {t!("Đang tắt")}
                            </span>
                        </Show>
                    </div>
                </article>
            </Show>
            <Show when=yes!(desk)>
                <article class="set-tile" data-widget=at!(title) style="width: 100%; height: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 22px; padding: 16px; display: flex; gap: 16px">
                    <div class="set-art" style=css!("flex: none; opacity: {}; transition: opacity .16s ease", seen)>
                        <WidgetArt art=art />
                    </div>
                    <div style="flex: 1; min-width: 0; display: flex; flex-direction: column">
                        <div style="display: flex; align-items: center; gap: 10px">
                            <h4 style="margin: 0; flex: 1; min-width: 0; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                <span>{txt!(title)}</span>
                            </h4>
                            <Show when=yes!(has_switch)>
                                <Switch on=on what=title on_press=on_toggle />
                            </Show>
                        </div>
                        <p style="margin: 0; padding-right: 4px; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid); text-wrap: pretty">
                            <span>{txt!(text)}</span>
                        </p>
                        <div style="flex: 1; min-height: 10px" />
                        <div style="display: flex; align-items: center; gap: 8px; min-height: 40px">
                            <Show when=yes!(live)>
                                <Each list=places key=|i, _| i let:s>
                                    <Chip label=sig!(s.label) icon=sig!(s.icon) hue="sky" on=sig!(s.on) on_press=sig!(s.press) />
                                </Each>
                                <span style="flex: 1" />
                                <Show when=yes!(can_tune)>
                                    <IconButton icon="sliders-horizontal" label=tune kind="plain" size=40.0 glyph=21.0 w=2.6 on_press=on_tune />
                                </Show>
                            </Show>
                            <Show when=yes!(for_sale)>
                                <Button label=t!("Xem trong Shop") icon="store" kind="soft" on_press=on_shop />
                            </Show>
                            <Show when=yes!(off)>
                                <span style="font: 700 14px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                                    {t!("Đang tắt")}
                                </span>
                            </Show>
                        </div>
                    </div>
                </article>
            </Show>
        </div>
    }
}
