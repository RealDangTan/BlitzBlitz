//! Việc đã xong, tự gom từ những lần tick, và thỉnh thoảng một việc cũ đáng nhớ.
use super::main_page::Head;
use crate::prelude::*;
use blitz_core::progress::{done_by_project, done_by_week};
use blitz_core::{Completion, fmt};

/// Mỗi nhóm hiện trước bấy nhiêu việc.
const ROWS: usize = 8;
const GROUPS: usize = 6;

#[derive(Clone, PartialEq)]
struct Group {
    title: String,
    count: String,
    open: bool,
    rows: Vec<Row>,
    /// Còn bao nhiêu việc nữa chưa hiện.
    left: String,
}

#[derive(Clone, PartialEq)]
struct Row {
    id: Id,
    of: Id,
    title: String,
    day: String,
    place: String,
}

fn row(c: Completion, today: Day) -> Row {
    let place = c.project.or(c.folder).map(|f| f.name).unwrap_or_default();
    Row { id: c.id, of: c.of, title: c.title, day: fmt::day(c.day, today), place }
}

#[component]
pub fn DoneList() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let groups = Memo::new(move |_| {
        let (clock, by_project) = (s.app.clock.get(), s.by_project.get());
        let all = s.app.with(|d| if by_project { done_by_project(d) } else { done_by_week(d, &clock, d.prefs().sunday_first) });
        let opened = s.done_open.get();
        let shown = if opened.contains("") { usize::MAX } else { GROUPS };
        let groups = all.into_iter().take(shown).enumerate().map(|(i, g)| {
            // Nhóm đầu mở sẵn, nên với nó có tên trong danh sách nghĩa là đã gập lại.
            let open = opened.contains(&g.title) != (i == 0);
            let most = if opened.contains(&format!("{} +", g.title)) { usize::MAX } else { ROWS };
            let left = g.items.len().saturating_sub(most);
            Group {
                count: t!("{} việc", g.items.len()),
                left: if open && left > 0 { t!("Xem thêm {left} việc", left) } else { String::new() },
                rows: if open { g.items.into_iter().take(most).map(|c| row(c, clock.today())).collect() } else { vec![] },
                title: g.title,
                open,
            }
        });
        groups.collect::<Vec<_>>()
    });
    let more = s.app.memo(move |d, _| if s.by_project.get() { done_by_project(d).len() } else { d.completions.len() } > GROUPS);
    let more = calc(move || more.get() && groups.with(Vec::len) == GROUPS && !s.done_open.with(|o| o.contains("")));
    let on = calc(move || groups.with(|g| !g.is_empty()));
    let flip = move |key: String| s.done_open.update(|o| if !o.remove(&key) { o.insert(key); });
    let by = move |project: bool| {
        s.by_project.set(project);
        s.done_open.update(|o| o.clear());
    };
    view! {
        <Show when=yes!(on)>
            <div style="display: flex; flex-direction: column; gap: 14px">
                <div style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 14px">
                    <Head text=t!("Việc đã xong") />
                    <div style="display: flex; gap: 6px">
                        <Chip label=t!("Theo tuần") icon="calendar" on=calc(move || !s.by_project.get()) on_press=move |_| by(false) />
                        <Chip label=t!("Theo project") icon="folder" on=s.by_project on_press=move |_| by(true) />
                    </div>
                </div>
                <div style="padding: 6px 14px; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 7px; border-radius: 22px; display: flex; flex-direction: column">
                    <Each list=groups key=|_, g| g.title.clone() let:g>
                        {
                            let icon = calc(move || if g.with(|g| g.open) { "chevron-down" } else { "chevron-right" }.to_owned());
                            let title = move || g.with_untracked(|g| g.title.clone());
                            view! {
                                <div>
                                    <button type="button" aria-expanded=move || g.with(|g| g.open.to_string()) on:click=move |_| flip(title()) style="width: 100%; min-height: 46px; padding: 0 2px; border: 0; background: transparent; display: flex; align-items: center; gap: 10px; color: var(--ink); font: 800 16px/1.3 Nunito, sans-serif; text-align: left; cursor: pointer">
                                        <Icon icon=icon size=16.0 fill="none" stroke="var(--ink-3)" w=3.0 />
                                        <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">{move || g.with(|g| g.title.clone())}</span>
                                        <span style="flex: none; color: var(--ink-2); font-size: 14px">{move || g.with(|g| g.count.clone())}</span>
                                    </button>
                                    <Each list=sig!(g.rows) key=|_, r| r.id.clone() let:r>
                                        <TaskRow phone=phone title=sig!(r.title) done=true date=sig!(r.day) where_=sig!(r.place)
                                            on_toggle=move |_| s.tick(&r.with_untracked(|r| r.of.clone()))
                                            on_open=move |_| s.open_task(&r.with_untracked(|r| r.of.clone())) />
                                    </Each>
                                    <Show when=move || g.with(|g| !g.left.is_empty())>
                                        <Button label=sig!(g.left) kind="plain" on_press=move |_| flip(format!("{} +", title())) />
                                    </Show>
                                </div>
                            }
                        }
                    </Each>
                    <Show when=yes!(more)>
                        <Button label=t!("Xem các nhóm cũ hơn") kind="plain" on_press=move |_| flip(String::new()) />
                    </Show>
                </div>
            </div>
        </Show>
    }
}

/// Việc cũ trở lại. Ba ngày mới hiện một ngày, và chỉ nằm yên ở Main.
#[component]
pub fn Memory() -> impl IntoView {
    let s = State::here();
    let old = s.app.memo(|d, clock| old_work(d, clock.today()));
    let on = calc(move || old.with(Option::is_some));
    let text = calc(move || old.get().map(|o| o.text).unwrap_or_default());
    let when = calc(move || old.get().map(|o| t!("{} bạn đã làm được việc này", o.when)).unwrap_or_default());
    view! {
        <Show when=yes!(on)>
            <div style="padding: 12px 18px 12px 12px; border-radius: 18px; background: var(--sun); display: flex; align-items: center; gap: 14px">
                <Zet size=62.0 hands=true mood="idle" />
                <div style="flex: 1; min-width: 0">
                    <div style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 19px; line-height: 1.25; overflow-wrap: anywhere">{txt!(text)}</div>
                    <div style="font-size: 15px; line-height: 1.45; color: var(--sun-ink)">{txt!(when)}</div>
                </div>
            </div>
        </Show>
    }
}
