//! Từ SidePanel.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn SidePanel(
    #[prop(into, default = t!("Thêm ảnh").into())] title: Signal<String>,
    #[prop(into, optional)] bare: Signal<bool>,
    #[prop(into, default = t!("Bấm hoặc kéo lên board, file trên máy vẫn ở chỗ cũ").into())] foot: Signal<String>,
    #[prop(into, optional)] link: Signal<String>,
    #[prop(into, optional)] on_link: On,
    #[prop(into, optional)] on_close: On,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] tall: Signal<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let sheet = calc(move || phone.get() && !bare.get());
    let page = calc(move || phone.get() && bare.get());
    let head = calc(move || !bare.get());
    let has_foot = calc(move || !foot.with(String::is_empty));
    let has_link = calc(move || !link.with(String::is_empty));
    let snug = calc(move || if has_link.get() { "--kb: 20px" } else { "" });
    let children = StoredValue::new(children);
    view! {
        <div>
            <Show when=yes!(sheet)>
                <Sheet title=title tall=tall on_close=on_close>
                    <div style="display: flex; flex-direction: column; gap: 14px">
                        {children.get_value()()}
                        <Show when=yes!(has_foot)>
                            <div style="padding: 2px 2px 0; font-size: 14px; line-height: 1.35; color: var(--ink-3)">
                                <span>{txt!(foot)}</span>
                            </div>
                        </Show>
                    </div>
                </Sheet>
            </Show>
            <Show when=yes!(page)>
                <Page title=title bare=true on_back=on_close>
                    <div style=css!("flex: 1; min-height: 0; {}", snug)>
                        {children.get_value()()}
                    </div>
                    <Show when=yes!(has_link)>
                        <div style="flex: none; height: 62px; box-sizing: border-box; padding: 2px 10px 14px; border-top: 2px solid var(--line); display: flex; align-items: center">
                            <a href="#" on:click=move |e| on_link.follow(e) style="height: 44px; padding: 0 12px; border-radius: 12px; display: flex; align-items: center; gap: 8px; color: var(--blue); font-size: 15px; font-weight: 800; text-decoration: none; cursor: pointer">
                                <Icon icon="maximize-2" size=18.0 fill="none" stroke="var(--blue)" w=2.6 />
                                <span>{txt!(link)}</span>
                            </a>
                        </div>
                    </Show>
                </Page>
            </Show>
            <Show when=yes!(desk)>
                <aside aria-label=at!(title) style="width: 100%; height: 100%; box-sizing: border-box; border-left: 2px solid var(--line); background: var(--paper); display: flex; flex-direction: column">
                    <Show when=yes!(head)>
                        <div style="flex: none; height: 62px; box-sizing: border-box; padding: 0 12px 0 22px; border-bottom: 2px solid var(--line); display: flex; align-items: center; gap: 8px">
                            <h2 style="margin: 0; flex: 1; min-width: 0; font-size: 21px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                <span>{txt!(title)}</span>
                            </h2>
                            <IconButton icon="x" label=t!("Đóng") kind="plain" size=42.0 glyph=22.0 w=2.8 on_press=on_close />
                        </div>
                        <div data-scroll style="flex: 1; min-height: 0; overflow: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; box-sizing: border-box; padding: 16px 22px 22px; display: flex; flex-direction: column; gap: 14px">
                            {children.get_value()()}
                        </div>
                    </Show>
                    <Show when=yes!(bare)>
                        <div style="flex: 1; min-height: 0; margin-left: -2px">
                            {children.get_value()()}
                        </div>
                    </Show>
                    <Show when=yes!(has_foot)>
                        <div style="flex: none; min-height: 46px; box-sizing: border-box; padding: 6px 22px; border-top: 2px solid var(--line); display: flex; align-items: center; font-size: 14px; line-height: 1.35; color: var(--ink-3)">
                            <span>{txt!(foot)}</span>
                        </div>
                    </Show>
                    <Show when=yes!(has_link)>
                        <div style="flex: none; height: 46px; box-sizing: border-box; padding: 0 10px; border-top: 2px solid var(--line); display: flex; align-items: center">
                            <a href="#" on:click=move |e| on_link.follow(e) style="height: 38px; padding: 0 12px; border-radius: 12px; display: flex; align-items: center; gap: 8px; color: var(--blue); font-size: 15px; font-weight: 800; text-decoration: none; cursor: pointer">
                                <Icon icon="maximize-2" size=18.0 fill="none" stroke="var(--blue)" w=2.6 />
                                <span>{txt!(link)}</span>
                            </a>
                        </div>
                    </Show>
                </aside>
            </Show>
        </div>
    }
}
