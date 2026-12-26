//! Khung của bản điện thoại: danh sách trang, rồi từng trang có nút quay lại.

use super::desk::EmptyBin;
use super::popups::{PhoneSheets, SaidToast};
use super::ui::{Card, Ui};
use crate::prelude::*;

#[component]
pub fn Phone(u: Ui, cards: Memo<Vec<Card>>) -> impl IntoView {
    let st = u.st;
    let page = Memo::new(move |_| u.page());
    let home = calc(move || page.get().is_none());
    let title = calc(move || page.get().map_or("", Tab::title).to_owned());
    let pages = Memo::new(move |_| u.entries());
    let is_widget = calc(move || page.get() == Some(Tab::Widget));
    let is_bin = calc(move || page.get() == Some(Tab::Bin));
    let count = Memo::new(move |_| u.bin_count());
    let bin_note = calc(move || is_bin.get() && count.get() > 0);
    let bin_empty = calc(move || is_bin.get() && count.get() == 0);
    let can_pair = calc(move || page.get() == Some(Tab::Devices));
    let tiles = Memo::new(move |_| u.tiles());
    let up = On::from(move |_: ev::MouseEvent| st.open(Way::Out, None));
    let inside = calc(move || !home.get());
    view! {
        <Show when=yes!(inside)>
            <BackHome up=up />
        </Show>
        <main aria-label=t!("Cài đặt") style="flex: 1; min-width: 0; position: relative; overflow: hidden; display: flex; flex-direction: column; background: var(--page)">
            <Show when=yes!(home)>
                <TopBar title=t!("Cài đặt") phone=true />
            </Show>
            <Show when=yes!(inside)>
                <TopBar title=title phone=true on_back=up>
                    <Show when=yes!(can_pair)>
                        <Button label=t!("Thêm máy") kind="primary" on_press=On::from(move |_| u.open_pair()) />
                    </Show>
                    <Show when=yes!(bin_note)>
                        <Button label=t!("Dọn sạch") kind="soft" icon="trash-2" on_press=On::from(move |_| u.ask_clear()) />
                    </Show>
                </TopBar>
            </Show>
            <div data-scroll style="flex: 1; min-height: 0; overflow: hidden auto; scrollbar-width: none; box-sizing: border-box; padding: 16px 12px 30px">
                <div style="display: flex; flex-direction: column; gap: 22px">
                    <Show when=yes!(home)>
                        <nav aria-label=t!("Các mục cài đặt") style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 22px; padding: 2px 14px">
                            <Each list=pages key=|i, _| i let:g>
                                <button type="button" data-hue=at!(g.hue) on:click=move |_| st.open(Way::In, Some(g.with_untracked(|g| g.tab))) style=css!("width: 100%; min-height: 70px; padding: 0; border: 0; border-top: {}; border-radius: 0; background: transparent; display: flex; align-items: center; gap: 14px; color: var(--ink); font: 800 17px/1.3 Nunito, sans-serif; text-align: left; cursor: pointer", g.rule)>
                                    <span style="flex: none; width: 46px; height: 46px; box-sizing: border-box; background: var(--tint); border: 2px solid var(--light); border-bottom: 4px solid var(--light); border-radius: 14px; display: flex; align-items: center; justify-content: center">
                                        <Icon icon=calc(move || g.with(|g| g.icon.to_owned())) size=25.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                                    </span>
                                    <span style="flex: 1; min-width: 0">
                                        <span>{txt!(g.title)}</span>
                                    </span>
                                    <Show when=yes!(g.count)>
                                        <CountBadge n=sig!(g.count) pale=true />
                                    </Show>
                                    <Icon icon="chevron-right" size=20.0 fill="none" stroke="var(--ink-3)" w=3.0 />
                                </button>
                            </Each>
                        </nav>
                    </Show>
                    <Show when=yes!(is_widget)>
                        <div style="display: flex; flex-direction: column; gap: 12px">
                            <Each list=tiles key=|i, _| i let:w>
                                <WidgetCard phone=true title=calc(move || w.with(|w| w.title.to_owned())) text=calc(move || w.with(|w| w.text.to_owned())) art=sig!(w.kind) on=sig!(w.on) places=sig!(w.places) on_toggle=sig!(w.toggle) on_tune=sig!(w.tune) />
                            </Each>
                        </div>
                    </Show>
                    <Show when=yes!(bin_note)>
                        <div style="margin: 0 4px -10px; font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink-mid)">
                            {t!("Giữ 30 ngày rồi tự xóa")}
                        </div>
                    </Show>
                    <Each list=cards key=|i, _| i let:c>
                        <SetCard title=sig!(c.title) rows=sig!(c.rows) phone=true />
                    </Each>
                    <Show when=yes!(bin_empty)>
                        <EmptyBin pad="120px 0" />
                    </Show>
                </div>
            </div>
            <SaidToast u=u />
        </main>
        <PhoneSheets u=u />
    }
}

/// Nút Back của Android đưa từ một trang về danh sách.
#[component]
fn BackHome(up: On) -> impl IntoView {
    back_presses(up);
}
