//! Bảng hỏi giữa màn. Điện thoại thì là tấm kéo lên từ đáy.
use super::show::focus;
use crate::prelude::*;

#[component]
pub fn Dialog(#[prop(into)] title: String, #[prop(default = 560)] width: u32, #[prop(into)] on_close: On, children: Children) -> impl IntoView {
    if State::here().phone {
        return view! { <Sheet title=title on_close=on_close>{children()}</Sheet> }.into_any();
    }
    let (card, name) = (NodeRef::<html::Section>::new(), title.clone());
    Effect::new(move |_| {
        if let Some(el) = card.get() {
            request_animation_frame(move || focus(&el));
        }
    });
    view! {
        <div style="position: absolute; inset: 0; z-index: 45; padding: 22px; box-sizing: border-box; display: flex; align-items: center; justify-content: center">
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng") on:click=fire!(on_close) style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; background: var(--shade); cursor: default; animation: bz-fade .18s ease" />
            <section node_ref=card tabindex="-1" role="dialog" aria-label=name style=format!("position: relative; width: {width}px; max-width: 100%; max-height: 100%; box-sizing: border-box; outline: 0; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 22px; display: flex; flex-direction: column; overflow: hidden; animation: bz-rise .22s ease")>
                <div style="flex: none; min-height: 60px; box-sizing: border-box; padding: 6px 10px 4px 22px; display: flex; align-items: center; gap: 8px">
                    <h2 style="margin: 0; flex: 1; min-width: 0; font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">{title}</h2>
                    <IconButton icon="x" label=t!("Đóng") kind="plain" size=40.0 glyph=20.0 w=2.8 on_press=on_close />
                </div>
                <div data-scroll style="flex: 1; min-height: 0; overflow: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; box-sizing: border-box; padding: 2px 22px 20px">{children()}</div>
            </section>
        </div>
    }
    .into_any()
}

/// Chữ phụ trong bảng hỏi.
pub const SOFT: &str = "font-size: 15px; line-height: 1.4; font-weight: 700; color: var(--ink-2)";
/// Hàng nút ở cuối bảng hỏi, bám đáy khi phần trên dài phải cuộn.
pub const FOOT: &str = "position: sticky; bottom: -20px; z-index: 1; margin: 6px 0 -20px; padding: 10px 0 20px; background: var(--paper); box-shadow: 0 28px 0 var(--paper); display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px";
/// Một việc trong bảng hỏi.
pub const ROW: &str = "box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 16px; padding: 12px 14px; display: flex; flex-direction: column; gap: 10px";
pub const STACK: &str = "display: flex; flex-direction: column; gap: 10px";

/// Tên việc và một dòng nhỏ bên dưới.
#[component]
pub fn TaskSay(#[prop(into)] title: Signal<String>, #[prop(into)] sub: Signal<String>) -> impl IntoView {
    view! {
        <div style="min-width: 0; flex: 1">
            <div style="font-size: 16px; font-weight: 800; line-height: 1.3; overflow-wrap: anywhere">{txt!(title)}</div>
            <Show when=yes!(sub)>
                <div style="margin-top: 2px; font-size: 14px; line-height: 1.35; color: var(--ink-3)">{txt!(sub)}</div>
            </Show>
        </div>
    }
}
