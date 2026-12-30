//! Từ WidgetCard.dc.html của bản vẽ.
use crate::prelude::*;
use ::parts::CoinTag;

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

/// Một widget: hình, tên, công tắc, câu tả, rồi chỗ nó nằm và nút tùy chỉnh. Máy tính và điện thoại dùng chung, điện thoại
/// chỉ có chỗ bấm to hơn.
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
    /// Giá trong Shop, khi chưa mua: thay công tắc bằng giá và nút sang Shop.
    #[prop(into, optional)]
    price: Signal<String>,
    /// "Tặng ở Level 10", khi có một Level sẽ tặng nó.
    #[prop(into, optional)]
    gift: Signal<String>,
    #[prop(into, optional)] on_shop: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let mine = calc(move || price.with(String::is_empty));
    let off = calc(move || mine.get() && !on.get());
    // Đang bật thì cả thẻ lên màu, lướt qua là thấy.
    let bg = calc(move || if on.get() { "var(--tint)" } else { "var(--paper)" });
    let rim = calc(move || if on.get() { "var(--face)" } else { "var(--line)" });
    let hit = calc(move || if phone.get() { 44.0 } else { 40.0 });
    let tune = calc(move || t!("Tùy chỉnh {}", title.get()));
    view! {
        <div>
            <article data-widget=at!(title) data-hue="mint" style=css!("width: 100%; height: 100%; box-sizing: border-box; background: {}; border: 2px solid {}; border-bottom-width: 5px; border-radius: 20px; padding: 12px 14px 8px; display: flex; flex-direction: column; transition: background .16s ease, border-color .16s ease", bg, rim)>
                <div style="display: flex; align-items: center; gap: 12px">
                    <div style="flex: none; zoom: .6">
                        <WidgetArt art=art />
                    </div>
                    <h4 style="margin: 0; flex: 1; min-width: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.2; overflow-wrap: anywhere">
                        <span>{txt!(title)}</span>
                    </h4>
                    <Show when=yes!(mine)>
                        <Switch on=on what=title phone=phone on_press=on_toggle />
                    </Show>
                </div>
                <p style="margin: 8px 0 0; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid); text-wrap: pretty">
                    <span>{txt!(text)}</span>
                </p>
                <Show when=yes!(gift)>
                    <div style="margin-top: 6px; display: flex; align-items: center; gap: 6px; font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                        <Icon icon="gift" size=16.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                        <span>{txt!(gift)}</span>
                    </div>
                </Show>
                <div style="flex: 1; min-height: 6px" />
                <div style="min-height: 44px; display: flex; align-items: center; gap: 8px">
                    <Show when=yes!(on)>
                        <Each list=places key=|i, _| i let:s>
                            // Thẻ trên máy tính hẹp mà có tới hai chỗ, nên bỏ icon cho vừa một hàng.
                            <Chip label=sig!(s.label) icon=calc(move || if phone.get() { s.with(|s| s.icon.clone()) } else { String::new() }) hue="sky" on=sig!(s.on) on_press=sig!(s.press) />
                        </Each>
                        <span style="flex: 1" />
                        <Show when=yes!(can_tune)>
                            <IconButton icon="sliders-horizontal" label=tune kind="plain" size=hit glyph=21.0 w=2.6 on_press=on_tune />
                        </Show>
                    </Show>
                    <Show when=yes!(off)>
                        <span style="font: 700 14px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                            {t!("Đang tắt")}
                        </span>
                    </Show>
                    <Show when=yes!(price)>
                        <CoinTag text=price />
                        <span style="flex: 1" />
                        <Button label=t!("Xem trong Shop") icon="store" kind="soft" on_press=on_shop />
                    </Show>
                </div>
            </article>
        </div>
    }
}
