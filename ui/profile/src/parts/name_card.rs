//! Từ NameCard.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn NameCard(
    #[prop(into, default = t!("Tên của bạn").into())] title: Signal<String>,
    #[prop(into, optional)] me: Signal<Face>,
    #[prop(into, optional)] on_avatar: On,
) -> impl IntoView {
    view! {
        <div>
            <div style="display: flex; align-items: center; gap: 12px; padding: 0 4px">
                <button type="button" aria-label=t!("Đổi avatar") title=t!("Đổi avatar") aria-haspopup="dialog" on:click=fire!(on_avatar) style="flex: none; padding: 0; border: 0; border-radius: 18px; background: transparent; cursor: pointer">
                    <Avatar who=sig!(me.who) hue=sig!(me.hue) photo=sig!(me.photo) size=52.0 />
                </button>
                <h1 style="margin: 0; min-width: 0; font-size: 24px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                    <span>{txt!(title)}</span>
                </h1>
            </div>
        </div>
    }
}
