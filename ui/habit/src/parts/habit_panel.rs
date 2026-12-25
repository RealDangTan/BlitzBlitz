//! Từ HabitPanel.dc.html của bản vẽ. `after_today`, `after_month`, `more` và `last` là chỗ cho những phần chỉ tài liệu có.
use super::{CAPTION, HEADING, Sections};
use crate::prelude::*;
use chrono::Datelike;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct PanelView {
    pub id: Id,
    pub title: String,
    pub icon: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    /// Dòng dưới tên.
    pub place: String,
    /// Đang mở phần đổi icon, màu, section.
    pub editing: bool,
    pub sections: Vec<Choice>,
    pub today_text: String,
    pub can_less: bool,
    pub add_label: String,
    pub add_icon: String,
    pub today: Day,
    /// Một ngày của tháng đang xem.
    pub month: Day,
    pub month_title: String,
    pub month_text: String,
    /// Ngày nào của tháng ghi mấy lần, và cần mấy lần mới đủ.
    pub log: BTreeMap<u32, (u32, u32)>,
    pub rests: BTreeSet<u32>,
    /// Những ngày của tháng có lời kể.
    pub told: BTreeSet<u32>,
    pub year_title: String,
    pub year_text: String,
    /// Số ngày làm đủ của mười hai tháng.
    pub counts: Vec<u32>,
    pub sched: Sched,
    pub note: String,
}

#[component]
pub fn HabitPanel(
    #[prop(into)] d: Signal<PanelView>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Phần lịch đặt Weekly goal. Xem [`HabitSchedule`].
    #[prop(optional)] goal: bool,
    #[prop(into, default = t!("Xóa hẳn").into())] delete_label: Signal<String>,
    #[prop(into, optional)] on_title: On<String>,
    #[prop(into, optional)] on_edit: On,
    #[prop(into, optional)] on_close: On,
    #[prop(into, optional)] on_group: On<Id>,
    #[prop(into, optional)] on_icon: On<String>,
    #[prop(into, optional)] on_hue: On<&'static str>,
    #[prop(into, optional)] on_less: On,
    #[prop(into, optional)] on_add: On,
    #[prop(into, optional)] on_day: On<u32>,
    #[prop(into, optional)] on_month: On<u32>,
    /// Lùi (-1) hoặc tới (1) một năm. Để trống thì không có hai nút đó.
    #[prop(into, optional)] on_year: On<i32>,
    #[prop(into, optional)] on_sched: On<Sched>,
    /// Ghi chú của habit nào, và chữ mới.
    #[prop(into, optional)] on_note: On<(Id, String)>,
    #[prop(into, optional)] on_stow: On,
    #[prop(into, optional)] on_delete: On,
    #[prop(optional, into)] after_today: Option<ViewFn>,
    #[prop(optional, into)] after_month: Option<ViewFn>,
    #[prop(optional, into)] more: Option<ViewFn>,
    #[prop(optional, into)] last: Option<ViewFn>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let pick = move |on_phone: &'static str, on_desk: &'static str| calc(move || if phone.get() { on_phone } else { on_desk });
    let low = pick("0px", "700px");
    let side = pick("0", "2px solid var(--line)");
    let top = pick("68", "76");
    let inset = pick("0 10px 0 4px", "0 12px 0 20px");
    let gap = pick("8", "12");
    let hit = calc(move || if phone.get() { 44.0 } else { 40.0 });
    let pad = pick("16px 16px 24px", "16px 20px 20px");
    let foot = pick("12px 10px calc(24px - min(var(--kb, 0px), 12px)) 16px", "12px 14px 12px 20px");
    let pen = calc(move || if d.with(|d| d.editing) { "box" } else { "plain" });
    let has_years = on_year.is_set();
    let has_next = calc(move || d.with(|d| d.month.year() < d.today.year()));
    let month = calc(move || d.with(|d| d.month.month()));
    let near = move |e| {
        if phone.get_untracked() {
            keep_near(e);
        }
    };

    // Trang ghi chú giữ chữ đang gõ, nên mỗi habit có một trang riêng, và trang cũ lưu vào đúng habit của nó.
    let who = Memo::new(move |_| d.with(|d| d.id.clone()));
    let note = move || {
        let id = who.get();
        let mine = id.clone();
        let text = Memo::new(move |old: Option<&String>| {
            d.with(|d| if d.id == mine { d.note.clone() } else { old.cloned().unwrap_or_default() })
        });
        view! { <HabitNote id=id text=text on_note=on_note /> }
    };
    view! {
        <div>
            <aside aria-label=t!("Chi tiết habit") data-hue=at!(d.hue) style=css!("width: 100%; height: 100%; min-height: {}; box-sizing: border-box; border-left: {}; background: var(--paper); display: flex; flex-direction: column", low, side)>
                <div style=css!("height: {}px; flex: none; box-sizing: border-box; padding: {}; border-bottom: 2px solid var(--line); display: flex; align-items: center; gap: {}px", top, inset, gap)>
                    <Show when=yes!(phone)>
                        <IconButton icon="chevron-left" label=t!("Quay lại") kind="plain" size=44.0 glyph=26.0 w=2.8 on_press=on_close />
                    </Show>
                    <span aria-hidden="true" style="flex: none; width: 46px; height: 46px; border-radius: 50%; background: var(--face); box-shadow: inset 0 -5px 0 var(--edge); padding-bottom: 3px; box-sizing: border-box; display: flex; align-items: center; justify-content: center">
                        <Icon icon=sig!(d.icon) size=25.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                    </span>
                    <div style="flex: 1; min-width: 0">
                        <input aria-label=t!("Tên habit") prop:value=txt!(d.title) on:input=fire!(on_title) style="display: block; width: 100%; height: 30px; box-sizing: border-box; padding: 0; border: 0; border-radius: 6px; outline-offset: 3px; background: transparent; color: var(--ink); font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15" />
                        <div style="font-size: 14px; line-height: 1.3; font-weight: 800; color: var(--tink)">
                            <span>{txt!(d.place)}</span>
                        </div>
                    </div>
                    <IconButton icon="pencil" label=t!("Đổi icon, màu, section") kind=pen on=sig!(d.editing) size=hit glyph=20.0 on_press=on_edit />
                    <Show when=yes!(desk)>
                        <IconButton icon="x" label=t!("Đóng") kind="plain" size=40.0 glyph=22.0 w=2.8 on_press=on_close />
                    </Show>
                </div>
                <div data-scroll on:focusin=near style=css!("flex: 1; min-height: 0; overflow: auto; padding: {}; box-sizing: border-box; display: flex; flex-direction: column; gap: 18px", pad)>
                    <Show when=yes!(d.editing)>
                        <div style="flex: none; padding: 14px; box-sizing: border-box; background: var(--soft); border: 2px solid var(--line); border-bottom: 2px solid var(--line); border-radius: 16px; display: flex; flex-direction: column; gap: 12px">
                            <div style="display: flex; flex-direction: column; gap: 7px">
                                <div style=CAPTION>
                                    "Section"
                                </div>
                                <Sections list=sig!(d.sections) on_pick=on_group />
                            </div>
                            <div style="display: flex; flex-direction: column; gap: 7px">
                                <div style=CAPTION>
                                    "Icon"
                                </div>
                                <IconPick phone=phone icon=sig!(d.icon) hue=sig!(d.hue) on_pick=on_icon />
                            </div>
                            <div style="display: flex; flex-direction: column; gap: 7px">
                                <div style=CAPTION>
                                    {t!("Màu")}
                                </div>
                                <ColorPick phone=phone hue=sig!(d.hue) on_pick=on_hue />
                            </div>
                        </div>
                    </Show>
                    <div style="flex: none; min-height: 46px; display: flex; align-items: center; gap: 8px">
                        <div style="flex: 1; min-width: 0">
                            <div style="font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                {t!("Hôm nay")}
                            </div>
                            <div style="font-size: 14px; color: var(--ink-3)">
                                <span>{txt!(d.today_text)}</span>
                            </div>
                        </div>
                        <Show when=yes!(d.can_less)>
                            <IconButton icon="minus" label=t!("Bớt một lần hôm nay") size=44.0 glyph=19.0 w=3.2 on_press=on_less />
                        </Show>
                        <Button label=sig!(d.add_label) kind="color" hue=sig!(d.hue) icon=sig!(d.add_icon) on_press=on_add />
                    </div>
                    {after_today.map(|v| v.run())}
                    <div style="flex: none; display: flex; flex-direction: column; gap: 10px">
                        <div style="display: flex; align-items: baseline; gap: 8px">
                            <h3 style=HEADING>
                                <span>{txt!(d.month_title)}</span>
                            </h3>
                            <span style="font-size: 14px; font-weight: 800; color: var(--ink-3)">
                                <span>{txt!(d.month_text)}</span>
                            </span>
                        </div>
                        <MonthDots phone=phone month=sig!(d.month) today=sig!(d.today) log=sig!(d.log) rests=sig!(d.rests) told=sig!(d.told) hue=sig!(d.hue) on_day=on_day />
                        {after_month.map(|v| v.run())}
                    </div>
                    <div style="flex: none; display: flex; flex-direction: column; gap: 4px">
                        <div style="display: flex; align-items: baseline; gap: 8px">
                            <h3 style=HEADING>
                                {txt!(d.year_title)}
                            </h3>
                            <span style="font-size: 14px; font-weight: 800; color: var(--ink-3)">
                                <span>{txt!(d.year_text)}</span>
                            </span>
                            <Show when=move || has_years>
                                <span style="align-self: center; display: flex; margin: -6px 0">
                                    <IconButton icon="chevron-left" label=t!("Năm trước") kind="plain" size=34.0 glyph=19.0 w=3.0 on_press=On::from(move |_| on_year.call(-1)) />
                                    <Show when=yes!(has_next)>
                                        <IconButton icon="chevron-right" label=t!("Năm sau") kind="plain" size=34.0 glyph=19.0 w=3.0 on_press=On::from(move |_| on_year.call(1)) />
                                    </Show>
                                </span>
                            </Show>
                        </div>
                        <YearDots phone=phone counts=sig!(d.counts) month=month hue=sig!(d.hue) on_month=on_month />
                    </div>
                    <div style="flex: none; display: flex; flex-direction: column; gap: 8px">
                        <h3 style="margin: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            {if goal { t!("Mục tiêu") } else { t!("Lịch" @ "habit") }}
                        </h3>
                        <HabitSchedule phone=phone value=sig!(d.sched) hue=sig!(d.hue) goal=goal on_change=on_sched />
                    </div>
                    {more.map(|v| v.run())}
                    <div style="flex: none; display: flex; flex-direction: column; gap: 6px">
                        <h3 style="margin: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            {t!("Ghi chú")}
                        </h3>
                        {note}
                    </div>
                    {last.map(|v| v.run())}
                </div>
                <div style=css!("flex: none; padding: {}; border-top: 2px solid var(--line); display: flex; align-items: center; gap: 12px", foot)>
                    <Button label=t!("Cất đi") kind="soft" icon="archive" on_press=on_stow />
                    <span style="flex: 1; min-width: 0; font-size: 14px; line-height: 1.3; color: var(--ink-3)">
                        {t!("Giữ nguyên lịch sử, lấy ra lúc nào cũng được")}
                    </span>
                    <IconButton icon="trash-2" label=delete_label kind="plain" size=hit glyph=20.0 on_press=on_delete />
                </div>
            </aside>
        </div>
    }
}

/// Trang ghi chú. Dán hay thả ảnh, file vào thì app cất một bản và thêm vào trang.
#[component]
fn HabitNote(id: Id, #[prop(into)] text: Signal<String>, on_note: On<(Id, String)>) -> impl IntoView {
    let page = StoredValue::new(None::<DocHandle>);
    let app = use_context::<App>();
    let mine = id.clone();
    let keep = On::from(move |files: Vec<web_sys::File>| {
        // Trang ghi chú xem riêng, chưa nối vào app, thì không có nơi để cất.
        let Some(app) = app else { return };
        let put = move |all: Vec<Attach>| {
            if let Some(Some(page)) = page.try_get_value() {
                all.iter().for_each(|a| page.insert.call(a.line()));
            }
        };
        let id = mine.clone();
        let late = move |d: &Data, all: &[Attach]| {
            let h = d.habits.get(&id)?;
            Some((Action::Save(vec![blitz_core::Habit { note: with_lines(&h.note, all), ..h.clone() }.into()]), h.name.clone()))
        };
        clip(app, files, move || page.try_get_value().is_some(), put, late);
    });
    view! {
        <MarkdownDoc text=text on_ready=On::from(move |h| page.set_value(Some(h))) on_files=keep on_text=On::from(move |t| on_note.call((id.clone(), t))) />
    }
}
