//! Khung của bản máy tính: danh sách trang bên trái, trang đang mở bên phải.

use super::panels::PanelBody;
use super::popups::{DeskPopups, SaidToast};
use super::ui::{Card, Ui};
use crate::prelude::*;
use blitz_core::wire::WidgetGroup;

#[component]
pub fn Desk(u: Ui, cards: Memo<Vec<Card>>) -> impl IntoView {
    let st = u.st;
    let page = Memo::new(move |_| u.page());
    let pages = Memo::new(move |_| u.entries());
    let title = calc(move || page.get().map_or(t!("Cài đặt"), Tab::title));
    let wide = calc(move || if page.get() == Some(Tab::Widget) { 1012 } else { 800 });
    let is_widget = calc(move || page.get() == Some(Tab::Widget));
    let is_keys = calc(move || page.get() == Some(Tab::Keys));
    let is_bin = calc(move || page.get() == Some(Tab::Bin));
    let ask = Memo::new(move |_| st.ask.get().unwrap_or_default());
    let asking = calc(move || st.ask.with(Option::is_some));
    let count = Memo::new(move |_| u.bin_count());
    let bin_note = calc(move || is_bin.get() && count.get() > 0 && !asking.get());
    let bin_empty = calc(move || is_bin.get() && count.get() == 0);
    let can_reset = calc(move || u.can_reset());
    let can_pair = calc(move || page.get() == Some(Tab::Devices) && st.panel.get() != Some(Panel::Pair));
    let keep = On::from(move |_| st.ask.set(None));
    let turn = move |to: Tab| if page.get_untracked() == Some(to) { st.close_all() } else { st.open(Way::Swap, Some(to)) };
    view! {
        <Dock label=t!("Cài đặt")>
            <h1 style="margin: 0; padding: 0 6px; font-size: 26px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                {t!("Cài đặt")}
            </h1>
            <div style="display: flex; flex-direction: column; gap: 4px">
                <Each list=pages key=|i, _| i let:g>
                    <DockItem icon=calc(move || g.with(|g| g.icon.to_owned())) title=calc(move || g.with(|g| g.title.to_owned())) hue=sig!(g.hue) count=sig!(g.count) selected=sig!(g.on) on_press=On::from(move |_| turn(g.with_untracked(|g| g.tab))) />
                </Each>
            </div>
        </Dock>
        <main aria-label=t!("Cài đặt") style="flex: 1; min-width: 0; position: relative; overflow: hidden; background: var(--page)">
            <div class="set-page" data-scroll style="position: absolute; inset: 0; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; box-sizing: border-box; padding: 26px 40px 90px">
                <div style=css!("width: 100%; max-width: {}px; margin: 0 auto; display: flex; flex-direction: column; gap: 24px", wide)>
                    <header style="min-height: 48px; display: flex; align-items: center; gap: 14px">
                        <h2 style="margin: 0; flex: 1; min-width: 0; font-size: 30px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            <span>{txt!(title)}</span>
                        </h2>
                        <Show when=yes!(can_reset)>
                            <Button label=t!("Về như lúc đầu") kind="soft" icon="rotate-ccw" on_press=On::from(move |_| u.reset_keys()) />
                        </Show>
                        <Show when=yes!(can_pair)>
                            <Button label=t!("Thêm máy") kind="primary" icon="plus" on_press=On::from(move |_| u.open_pair()) />
                        </Show>
                        <Show when=yes!(bin_note)>
                            <span style="font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                                {t!("Giữ 30 ngày rồi tự xóa")}
                            </span>
                            <Button label=t!("Dọn sạch") kind="soft" icon="trash-2" on_press=On::from(move |_| u.ask_clear()) />
                        </Show>
                    </header>
                    <Show when=yes!(asking)>
                        <div role="alertdialog" aria-label=at!(ask.title) data-hue="coral" style="box-sizing: border-box; background: var(--tint); border: 2px solid var(--light); border-bottom: 5px solid var(--light); border-radius: 20px; padding: 14px 16px 14px 20px; display: flex; align-items: center; gap: 12px; animation: bz-drop .2s ease">
                            <span style="flex: 1; min-width: 0; font: 800 16px/1.35 Nunito, sans-serif">
                                <span>{txt!(ask.text)}</span>
                            </span>
                            <Button label=t!("Giữ lại") kind="soft" on_press=keep />
                            <Button label=sig!(ask.yes) kind="color" hue="coral" icon=sig!(ask.icon) on_press=On::from(move |_| u.agree()) />
                        </div>
                    </Show>
                    <Show when=yes!(is_widget)>
                        <Widgets u=u />
                    </Show>
                    <Each list=cards key=|i, _| i let:c>
                        <SetCard title=sig!(c.title) rows=sig!(c.rows) follow=calc(move || c.with(|c| c.panel.is_some()))>
                            // Nhóm vẽ lại mỗi khi cài đặt đổi; bảng thì chỉ dựng lại khi sang bảng khác, để chữ đang gõ còn nguyên.
                            {let panel = Memo::new(move |_| c.with(|c| c.panel));
                            move || panel.get().map(|p| view! { <PanelBody u=u panel=p /> })}
                        </SetCard>
                    </Each>
                    <Show when=yes!(is_keys)>
                        <section>
                            <h3 style="margin: 0 0 10px; font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                {t!("Trên Board")}
                            </h3>
                            <div style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 22px; padding: 16px 20px 18px; display: flex; flex-direction: column; gap: 22px">
                                {board::key_guide().map(|(title, rows)| view! {
                                    <div>
                                        <h4 style="margin: 0 0 8px; font: 800 14px/1.4 Nunito, sans-serif; color: var(--ink-3)">{title}</h4>
                                        <div style="display: grid; grid-template-columns: repeat(auto-fill, minmax(290px, 1fr)); gap: 10px 36px">
                                            {rows.into_iter().map(|(label, keys)| view! { <KeyRow label=label keys=keys /> }).collect_view()}
                                        </div>
                                    </div>
                                }).collect_view()}
                            </div>
                        </section>
                    </Show>
                    <Show when=yes!(bin_empty)>
                        <EmptyBin pad="90px 0" />
                    </Show>
                </div>
            </div>
            <SaidToast u=u />
        </main>
        <DeskPopups u=u />
    }
}

/// Một phím tắt không đổi được: tên việc, rồi từng phím.
#[component]
fn KeyRow(label: &'static str, keys: &'static str) -> impl IntoView {
    view! {
        <div style="min-height: 36px; display: flex; align-items: center; gap: 10px">
            <span style="flex: 1; min-width: 0; font: 800 16px/1.3 Nunito, sans-serif">{label}</span>
            <span style="flex: none; display: flex; gap: 5px">
                {keys.split(' ').map(|k| view! { <KeyCap label=k /> }).collect_view()}
            </span>
        </div>
    }
}

#[component]
pub fn EmptyBin(pad: &'static str) -> impl IntoView {
    view! {
        <div style=format!("padding: {pad}; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center")>
            <Zet size=96.0 />
            <p style="margin: 0; font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                {t!("Thùng rác trống")}
            </p>
        </div>
    }
}

#[component]
fn Widgets(u: Ui) -> impl IntoView {
    let bar = calc(move || u.app.local.with(|l| l.bar.clone()));
    let corner = sig!(bar.corner);
    let corner_text = calc(move || u.corner_text());
    let rows = Memo::new(move |_| u.bar_rows());
    let tiles = Memo::new(move |_| u.tiles());
    let pick = move |c: Corner| {
        u.app.set_local(|l| {
            l.bar.corner = c;
            l.bar.on = true;
        });
    };
    let group = |group: WidgetGroup| {
        let mine = calc(move || tiles.with(|all| all.iter().filter(|w| w.kind.group() == group).cloned().collect::<Vec<_>>()));
        view! {
            <section>
                <h3 style="margin: 0 0 12px; font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                    {group.label()}
                </h3>
                <div class="set-tiles" style="display: grid; grid-template-columns: repeat(auto-fill, minmax(400px, 1fr)); gap: 14px">
                    <Each list=mine key=|_, w| w.kind let:w>
                        <WidgetCard title=calc(move || w.with(|w| w.title.to_owned())) text=calc(move || w.with(|w| w.text.to_owned())) art=sig!(w.kind) on=sig!(w.on) places=sig!(w.places) can_tune=sig!(w.can_tune) for_sale=sig!(w.for_sale) on_shop=sig!(w.shop) on_toggle=sig!(w.toggle) on_tune=sig!(w.tune) />
                    </Each>
                </div>
            </section>
        }
    };
    view! {
        <section style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 24px; padding: 14px 22px 12px">
            <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 6px 32px">
                <div style="flex: none; width: 402px">
                    <div style="display: flex; align-items: center; gap: 12px; margin-bottom: 12px">
                        <h3 style="margin: 0; flex: 1; font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            {t!("Thanh widget")}
                        </h3>
                        <Switch on=sig!(bar.on) what=t!("Thanh widget") on_press=u.on_local(|l| l.bar.on = !l.bar.on) />
                    </div>
                    <CornerPick corner=corner all=sig!(bar.all_screens) on=sig!(bar.on) on_pick=pick />
                    <div aria-live="polite" style="margin-top: 8px; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid)">
                        <span>{txt!(corner_text)}</span>
                    </div>
                </div>
                <div style="flex: 1 1 500px; min-width: 0">
                    <Each list=rows key=|i, _| i let:r>
                        <SetRow row=r />
                    </Each>
                </div>
            </div>
        </section>
        {WidgetGroup::ALL.into_iter().map(group).collect_view()}
    }
}
