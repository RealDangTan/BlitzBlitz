//! Từ Dock.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Dock(
    #[prop(into, default = "Thư mục".into())] label: Signal<String>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] open: Signal<bool>,
    #[prop(into, optional)] on_close: On,
    children: ChildrenFn,
) -> impl IntoView {
    let drawer = calc(move || phone.get() && open.get());
    let here = calc(move || !phone.get() || drawer.get());
    let place = calc(move || {
        if phone.get() {
            "position: absolute; left: 0; top: 0; bottom: var(--kb, 0px); z-index: 43; width: 320px; padding: 46px 14px 24px; animation: bz-nav .2s ease"
        } else {
            "width: 272px; height: 100%; padding: 20px 14px"
        }
    });
    let children = StoredValue::new(children);
    // Bản vẽ chừa sẵn 34px cho thanh trạng thái; máy thật thì chừa đúng phần máy báo.
    let safe = calc(move || if drawer.get() { "dock-drawer" } else { "" });
    let list = NodeRef::<html::Aside>::new();
    Effect::new(move |_| {
        if let Some(el) = list.get() {
            crate::sort::still_while_sorting(&el);
        }
    });
    view! {
        <div>
            <style>".dock-drawer{padding-top:calc(12px + var(--safe-top,env(safe-area-inset-top,0px)))!important;padding-bottom:max(24px,env(safe-area-inset-bottom,0px))!important}"</style>
            <Show when=yes!(drawer)>
                {
                    back_presses(on_close);
                    view! {
                        <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng danh sách") on:click=fire!(on_close) style="position: absolute; inset: 0; z-index: 42; width: 100%; padding: 0; border: 0; background: var(--shade); cursor: default; animation: bz-fade .18s ease" />
                    }
                }
            </Show>
            <Show when=yes!(here)>
                <aside data-dock node_ref=list class=at!(safe) aria-label=at!(label) style=css!("{}; box-sizing: border-box; border-right: 2px solid var(--line); background: var(--dock); display: flex; flex-direction: column; gap: 14px; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent", place)>
                    {children.get_value()()}
                </aside>
            </Show>
        </div>
    }
}
