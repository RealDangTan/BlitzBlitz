//! Từ NoteTray.dc.html của bản vẽ.
use crate::prelude::*;

/// Một ghi chú còn nằm trong thanh, chưa dán ra desktop.
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Stowed {
    pub id: Id,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    pub text: String,
    pub tilt: f64,
    #[serde(skip)]
    pub press: On,
    #[serde(skip)]
    pub grab: On<ev::PointerEvent>,
}

#[component]
pub fn NoteTray(
    #[prop(into, optional)] notes: Signal<Vec<Stowed>>,
    #[prop(into, optional)] on_add: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let none = calc(move || notes.with(Vec::is_empty));
    view! {
        <div>
            <WidgetBox title=t!("Ghi chú dán") icon="sticky-note" hue="yellow" float=false can_pin=false add_label=t!("Ghi chú mới") on_add=on_add on_grab=on_grab>
                <div style="padding: 3px 2px 5px; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px">
                    <Each list=notes key=|_, n| n.id.clone() let:n>
                        <button type="button" data-hue=at!(n.hue) aria-label=move || t!("Dán ra desktop: {}", n.with(|n| n.text.clone())) title=t!("Bấm hoặc kéo ra desktop để dán") on:pointerdown=fire!(n.grab) on:click=fire!(n.press) style=css!("height: 88px; padding: 11px 12px; border: 0; border-radius: 6px; background: var(--face); box-shadow: 0 5px 0 var(--edge); transform: rotate({}deg); display: flex; font: 800 15px/1.3 Nunito, sans-serif; color: var(--hink); text-align: left; cursor: grab; touch-action: none", n.tilt)>
                            <div style="flex: 1; min-width: 0; height: 66px; overflow: hidden; --md-link: var(--hink); --md-code: rgba(255, 255, 255, .45); --md-quote: rgba(255, 255, 255, .35); --md-bold: .04em">
                                <MarkdownText text=sig!(n.text) room=Some(66.0) quiet=true />
                            </div>
                        </button>
                    </Each>
                </div>
                <Show when=yes!(none)>
                    <div style="padding: 6px 0 10px; font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                        {t!("Bấm + để viết ghi chú.")}
                    </div>
                </Show>
            </WidgetBox>
        </div>
    }
}
