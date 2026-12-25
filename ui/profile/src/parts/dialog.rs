//! Từ Dialog.dc.html của bản vẽ. Hộp nổi giữa màn trên desktop. Điện thoại dùng `Page` hoặc `Sheet`.
use crate::prelude::*;

#[component]
pub fn Dialog(
    #[prop(into)] title: Signal<String>,
    #[prop(default = 640)] w: u32,
    /// Chiều cao cố định, cho hộp có ruột đổi liên tục. Không có thì cao theo ruột.
    #[prop(optional)]
    h: Option<u32>,
    #[prop(into, optional)] on_close: On,
    children: Children,
) -> impl IntoView {
    let card = NodeRef::<html::Section>::new();
    Effect::new(move |_| {
        let Some(el) = card.get() else { return };
        // Ô nhập bên trong có thể đã tự nhận bàn phím.
        request_animation_frame(move || {
            if !document().active_element().is_some_and(|a| el.contains(Some(&a))) {
                crate::dom::focus(&el);
            }
        });
    });
    let high = h.map_or(String::new(), |h| format!("height: {h}px; "));
    view! {
        <div>
            <div style="position: absolute; inset: 0; z-index: 38; box-sizing: border-box; padding: 26px; display: flex; align-items: center; justify-content: center">
                <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng") on:click=fire!(on_close) style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; background: var(--shade); cursor: default; animation: bz-fade .18s ease" />
                <section node_ref=card tabindex="-1" role="dialog" aria-modal="true" aria-label=at!(title) style=format!("position: relative; width: {w}px; {high}max-width: 100%; max-height: 100%; box-sizing: border-box; outline: 0; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 7px; border-radius: 26px; display: flex; flex-direction: column; overflow: hidden; color: var(--ink); animation: bz-rise .24s ease")>
                    <header style="flex: none; min-height: 66px; box-sizing: border-box; padding: 10px 12px 6px 26px; display: flex; align-items: center; gap: 10px">
                        <h2 style="margin: 0; flex: 1; min-width: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 26px; line-height: 1.2">
                            {txt!(title)}
                        </h2>
                        <IconButton icon="x" label=t!("Đóng") kind="plain" size=44.0 glyph=22.0 w=2.8 on_press=on_close />
                    </header>
                    <div style="flex: 1; min-height: 0; display: flex; flex-direction: column">
                        {children()}
                    </div>
                </section>
            </div>
        </div>
    }
}
