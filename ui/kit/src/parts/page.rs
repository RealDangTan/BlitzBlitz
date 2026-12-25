//! Từ Page.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Page(
    #[prop(into, default = t!("Chi tiết").into())] title: Signal<String>,
    #[prop(into, optional)] bare: Signal<bool>,
    #[prop(into, default = 45.0.into())] z: Signal<f64>,
    #[prop(into, default = "ellipsis".into())] act_icon: Signal<String>,
    #[prop(into, default = t!("Tùy chọn").into())] act_label: Signal<String>,
    #[prop(into, optional)] on_back: On,
    #[prop(into, optional)] on_act: On,
    children: Children,
) -> impl IntoView {
    back_presses(on_back);
    let head = calc(move || !bare.get());
    let has_act = on_act.is_set();
    // Bản vẽ chừa sẵn 34px cho thanh trạng thái; máy thật thì chừa đúng phần máy báo.
    view! {
        <div>
            <style>".page{top:var(--safe-top,env(safe-area-inset-top,0px))!important}"</style>
            <section class="page" role="dialog" aria-label=at!(title) style=css!("position: absolute; left: 0; right: 0; top: 34px; bottom: var(--kb, 0px); z-index: {}; box-sizing: border-box; background: var(--paper); display: flex; flex-direction: column; animation: bz-page .22s ease", z)>
                <Show when=yes!(head)>
                    <header style="flex: none; height: 56px; box-sizing: border-box; padding: 0 8px 0 4px; border-bottom: 2px solid var(--line); display: flex; align-items: center; gap: 4px">
                        <IconButton icon="chevron-left" label=t!("Quay lại") kind="plain" size=44.0 glyph=26.0 w=2.8 on_press=on_back />
                        <h2 style="margin: 0; flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 21px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.3">
                            <span>{txt!(title)}</span>
                        </h2>
                        <Show when=move || has_act>
                            <IconButton icon=act_icon label=act_label kind="plain" size=44.0 glyph=22.0 on_press=on_act />
                        </Show>
                    </header>
                </Show>
                <div style="flex: 1; min-height: 0; position: relative; display: flex; flex-direction: column">
                    {children()}
                </div>
            </section>
        </div>
    }
}
