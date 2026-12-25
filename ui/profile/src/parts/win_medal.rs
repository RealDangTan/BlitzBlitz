//! Từ WinMedal.dc.html của bản vẽ. Huy hiệu của một thành tích.
use super::sale_tag::SEAL;
use crate::prelude::*;

/// Một thành tích, sẵn để vẽ.
#[derive(Clone, Debug, PartialEq)]
pub struct MedalLook {
    pub id: Id,
    pub title: &'static str,
    pub icon: &'static str,
    pub hue: &'static str,
    /// `got` là đã có, `wait` là chưa có nên xám, `secret` là chưa ai biết là gì.
    pub kind: &'static str,
    /// Dòng nhỏ dưới tên.
    pub note: String,
}

/// Riêng hình huy hiệu, không bấm được.
#[component]
pub fn MedalArt(#[prop(into)] x: Signal<MedalLook>, #[prop(default = 78)] size: u32) -> impl IntoView {
    let got = calc(move || x.with(|x| x.kind == "got"));
    let secret = calc(move || x.with(|x| x.kind == "secret"));
    let open = calc(move || !secret.get());
    let hue = calc(move || if got.get() { x.with(|x| x.hue) } else { "gray" });
    let tone = calc(move || if got.get() { "light" } else { "inherit" });
    let dash = calc(move || if got.get() { "none" } else { "6 6" });
    let shine = calc(move || if got.get() { "0.75" } else { "0" });
    let fill = calc(move || if got.get() { "#ffffff" } else { "none" });
    let glyph = f64::from(size * 2 / 5);
    view! {
        <span data-hue=at!(hue) aria-hidden="true" style=css!("position: relative; flex: none; display: block; width: {size}px; height: {size}px; color-scheme: {}", tone)>
            <svg width="100%" height="100%" viewBox="0 0 100 106" style="display: block; overflow: visible">
                <path d={SEAL} transform="translate(0 7)" fill="var(--edge)" />
                <path d={SEAL} fill="var(--face)" />
                <circle cx={"50"} cy="50" r="34" fill="var(--light)" />
                <circle cx={"50"} cy="50" r="34" fill="none" stroke="var(--edge)" stroke-width="2.5" stroke-dasharray=at!(dash) />
                <path d={"M24 40A28 28 0 0 1 44 23"} stroke="#ffffff" stroke-width="5" stroke-linecap="round" fill="none" opacity=at!(shine) />
            </svg>
            <span style="position: absolute; left: 0; right: 0; top: 0; height: 94%; display: flex; align-items: center; justify-content: center">
                <Show when=yes!(open)>
                    <Icon icon=calc(move || x.with(|x| x.icon.to_owned())) size=glyph fill=fill stroke="var(--hink)" w=2.0 />
                </Show>
                <Show when=yes!(secret)>
                    <span style=format!("font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {}px; line-height: 1; color: var(--hink)", size * 46 / 100)>"?"</span>
                </Show>
            </span>
        </span>
    }
}

/// Huy hiệu kèm tên, bấm để xem kỹ.
#[component]
pub fn WinMedal(
    #[prop(into)] x: Signal<MedalLook>,
    #[prop(default = 78)] size: u32,
    /// Đang được xem ở khung bên cạnh.
    #[prop(into, optional)]
    on: Signal<bool>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let say = calc(move || x.with(|x| [x.title, x.note.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")));
    let bg = calc(move || if on.get() { "var(--pick)" } else { "transparent" });
    view! {
        <div>
            <button type="button" aria-label=at!(say) aria-pressed=at!(on) on:click=fire!(on_press) style=css!("width: 100%; padding: 12px 6px 11px; border: 0; border-radius: 20px; background: {}; display: flex; flex-direction: column; align-items: center; gap: 7px; color: var(--ink); text-align: center; cursor: pointer", bg)>
                <MedalArt x=x size=size />
                <span style="display: block; font: 800 15px/1.25 Nunito, sans-serif; text-wrap: balance">
                    {txt!(x.title)}
                    <Show when=yes!(x.note)>
                        <span style="display: block; margin-top: 2px; font: 700 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                            {txt!(x.note)}
                        </span>
                    </Show>
                </span>
            </button>
        </div>
    }
}
