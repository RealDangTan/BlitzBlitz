//! Từ WinDetail.dc.html của bản vẽ. Kể về một thành tích: cần làm gì, đạt ngày nào, và có khoe trên Main không.
use crate::prelude::*;

/// Chữ của khung này.
#[derive(Clone, Debug, PartialEq)]
pub struct WinTold {
    pub look: MedalLook,
    /// Cần làm gì để đạt, hoặc lời gợi của một bí mật.
    pub need: String,
    pub day: String,
    pub gift: String,
    /// Có đang khoe trên Main không. `None` là chưa đạt nên chưa khoe được.
    pub pinned: Option<bool>,
}

#[component]
pub fn WinDetail(#[prop(into)] x: Signal<WinTold>, #[prop(into, optional)] on_pin: On) -> impl IntoView {
    let can_pin = calc(move || x.with(|x| x.pinned.is_some()));
    let pinned = calc(move || x.with(|x| x.pinned == Some(true)));
    let gift_fill = calc(move || if x.with(|x| x.look.kind == "got") { "#ffd21f" } else { "none" });
    let pin = calc(move || if pinned.get() { t!("Thôi khoe") } else { t!("Khoe trên Main") }.to_owned());
    view! {
        <div>
            <div style="width: 100%; box-sizing: border-box; display: flex; flex-direction: column; align-items: center; color: var(--ink); font: 700 16px/1.45 Nunito, sans-serif; text-align: center">
                <MedalArt x=sig!(x.look) size=116 />
                <h2 style="margin: 12px 0 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 26px; line-height: 1.15">
                    {txt!(x.look.title)}
                </h2>
                <p style="margin: 4px 0 0; color: var(--ink-2); text-wrap: balance">{txt!(x.need)}</p>
                <Show when=yes!(x.day)>
                    <p style="margin: 2px 0 0; color: var(--ink-2)">{txt!(x.day)}</p>
                </Show>
                <Show when=yes!(x.gift)>
                    <div style="margin-top: 14px; padding: 9px 15px 10px; border-radius: 14px; background: var(--soft); display: flex; align-items: center; gap: 9px; text-align: left">
                        <Icon icon="gift" size=22.0 fill=gift_fill stroke="var(--ink-2)" w=2.0 />
                        <span>{txt!(x.gift)}</span>
                    </div>
                </Show>
                <Show when=yes!(can_pin)>
                    <div style="margin-top: 16px">
                        <Button label=pin icon=calc(move || if pinned.get() { "x" } else { "star" }.to_owned()) kind=calc(move || if pinned.get() { "soft" } else { "primary" }) on_press=on_pin />
                    </div>
                </Show>
            </div>
        </div>
    }
}
