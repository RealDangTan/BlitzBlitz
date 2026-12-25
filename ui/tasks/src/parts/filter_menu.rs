//! Từ FilterMenu.dc.html của bản vẽ.
use crate::prelude::*;

/// Một nhóm điều kiện lọc.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct FilterPart {
    pub title: String,
    pub hint: String,
    pub chips: Vec<FilterChip>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct FilterChip {
    /// Báo lại qua `on_pick`.
    pub key: String,
    pub label: String,
    pub icon: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    pub on: bool,
}

#[component]
pub fn FilterMenu(
    #[prop(into, default = "Filter".into())] title: Signal<String>,
    #[prop(into, default = "Filter".into())] label: Signal<String>,
    #[prop(into)] parts: Signal<Vec<FilterPart>>,
    /// Cao tối đa, viết kiểu CSS.
    #[prop(into, default = "none".into())]
    tall: Signal<String>,
    #[prop(into, optional)] bare: Signal<bool>,
    #[prop(into, optional)] box_ref: NodeRef<html::Div>,
    /// Đang có điều kiện nào đó để bỏ.
    #[prop(into, optional)]
    can_clear: Signal<bool>,
    #[prop(into, optional)] on_clear: On,
    #[prop(into, optional)] on_pick: On<String>,
) -> impl IntoView {
    let foot = calc(move || bare.get() && can_clear.get());
    let gap = calc(move || if bare.get() { 18 } else { 14 });
    let skin = calc(move || if bare.get() { "padding: 2px 4px 0" } else { "background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 14px" });
    view! {
        <div>
            <div role="dialog" aria-label=at!(label) tabindex="-1" node_ref=box_ref style=css!("outline: 0; width: 100%; max-height: {}; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; box-sizing: border-box; {}; display: flex; flex-direction: column; gap: {}px", tall, skin, gap)>
                <Show when=yes!(title)>
                    <div style="flex: none; height: 34px; margin-bottom: -4px; padding-left: 2px; display: flex; align-items: center; gap: 8px">
                        <span style="flex: 1; min-width: 0; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            <span>{txt!(title)}</span>
                        </span>
                        <Show when=yes!(can_clear)>
                            <button type="button" on:click=fire!(on_clear) style="height: 34px; padding: 0 8px; border: 0; border-radius: 10px; background: transparent; color: var(--blue); font: 800 15px/1 Nunito, sans-serif; cursor: pointer">
                                {t!("Bỏ lọc")}
                            </button>
                        </Show>
                    </div>
                </Show>
                <Each list=parts key=|i, _| i let:g>
                    <div role="group" aria-label=at!(g.title) style="flex: none">
                        <Show when=yes!(g.title)>
                            <div style="padding: 0 2px 7px; display: flex; align-items: baseline; gap: 10px; font-size: 13px; line-height: 1.3; color: var(--ink-3)">
                                <span style="flex: 1; font-weight: 800">
                                    <span>{txt!(g.title)}</span>
                                </span>
                                <Show when=yes!(g.hint)>
                                    <span style="font-weight: 700">
                                        <span>{txt!(g.hint)}</span>
                                    </span>
                                </Show>
                            </div>
                        </Show>
                        <div style="display: flex; flex-wrap: wrap; gap: 8px">
                            <Each list=sig!(g.chips) key=|i, _| i let:c>
                                <Chip label=sig!(c.label) icon=sig!(c.icon) hue=sig!(c.hue) on=sig!(c.on) on_press=move |_| on_pick.call(c.with_untracked(|c| c.key.clone())) />
                            </Each>
                        </div>
                    </div>
                </Each>
                <Show when=yes!(foot)>
                    <div style="display: flex">
                        <Button label=t!("Bỏ lọc") kind="soft" on_press=on_clear />
                    </div>
                </Show>
            </div>
        </div>
    }
}
