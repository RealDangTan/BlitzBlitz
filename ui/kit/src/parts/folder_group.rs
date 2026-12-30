//! Từ FolderGroup.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn FolderGroup(
    #[prop(into, default = "Your PC".into())] title: Signal<String>,
    #[prop(into, default = "monitor".into())] icon: Signal<String>,
    #[prop(into, default = "grape".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = true.into())] open: Signal<bool>,
    /// Không có gì bên trong: không có mũi tên, icon và tên vẫn thẳng cột với các nhóm khác.
    #[prop(into, optional)] leaf: Signal<bool>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] over: Signal<bool>,
    #[prop(into, optional)] menu_open: Signal<bool>,
    #[prop(into, optional)] cloud: Signal<bool>,
    #[prop(into, optional)] bare: Signal<bool>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_menu: On,
    #[prop(into, optional)] on_more: On,
    #[prop(into, optional)] on_fold: On,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let head = calc(move || !bare.get());
    let chevron = calc(move || if leaf.get() { "blank" } else if open.get() { "open" } else { "closed" });
    let children = StoredValue::new(children);
    let inside = move || children.with_value(Clone::clone).map(|c| c());
    view! {
        <div>
            <div style="width: 100%; display: flex; flex-direction: column">
                <Show when=yes!(head)>
                    <div data-dock-head>
                        <DockItem title=title icon=icon hue=hue count="" chevron=chevron selected=selected over=over menu_open=menu_open cloud=cloud on_press=on_press on_menu=on_menu on_more=on_more on_fold=on_fold phone=phone />
                    </div>
                </Show>
                <Show when=yes!(open)>
                    <div style="margin-left: 30px; display: flex; flex-direction: column">
                        {inside()}
                    </div>
                </Show>
            </div>
        </div>
    }
}
