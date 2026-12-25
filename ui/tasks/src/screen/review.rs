//! Nhìn lại tuần: năm bước, bước nào cũng bỏ qua được.
use super::cards::up;
use super::dialog::*;
use super::panel::outcome_of;
use super::talk::{ColdButtons, Lead};
use crate::prelude::*;
use blitz_core::act::Thaw;
use blitz_core::list::Place;
use blitz_core::time::{add_days, days_between, weekday};
use blitz_core::wire::Go;
use blitz_core::{Did, Outcome, Status, Task, ask, today};
use chrono::Datelike;
use std::collections::BTreeMap;

/// Lượt đã làm gần nhất, để mỗi tuần chỉ mời một lần trên máy này.
const DONE: &str = "blitz.reviewed";
const WEEK: i64 = 7;
const MOST: usize = 3;

fn store() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn last_done() -> Option<Day> {
    store()?.get_item(DONE).ok()??.parse().ok()
}

/// Ngày bắt đầu của lượt này: ngày hẹn gần nhất đã tới. Lượt bỏ lỡ thì lượt sau thay luôn, không dồn.
fn turn(on: u8, now: Day) -> Day {
    add_days(now, -((weekday(now) as i64 - on as i64).rem_euclid(WEEK)))
}

/// Lượt cần làm, nếu có. Tuần trước chưa xong việc nào thì không có gì để nhìn lại.
fn waiting(d: &Data, now: Day, done: Option<Day>) -> bool {
    let Some(start) = d.prefs().review_day.map(|on| turn(on, now)) else { return false };
    let some = |c: &blitz_core::Completion| c.what == Did::Task && !c.sample && (1..=WEEK).contains(&days_between(c.day, start));
    done.is_none_or(|x| x < start) && d.completions.values().any(some)
}

/// Dòng "Nhìn lại tuần" ở cuối màn Hôm nay.
#[component]
pub fn ReviewLine() -> impl IntoView {
    let s = State::here();
    let done = RwSignal::new(last_done());
    Effect::new(move |_| {
        s.ask.track();
        done.set(last_done());
    });
    let on = s.app.memo(move |d, clock| s.place.with(|p| *p == Place::Today) && !s.searching() && waiting(d, clock.today(), done.get()));
    view! {
        <Show when=yes!(on)>
            <button type="button" data-review data-hue="mint" on:click=move |_| if !s.skip.get_value() { s.ask.set(Some(AskBox::Review(1))) } style="width: 100%; min-height: 56px; box-sizing: border-box; padding: 6px 12px 6px 10px; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 16px; display: flex; align-items: center; gap: 10px; color: var(--ink); font: 800 16px/1.25 Nunito, sans-serif; text-align: left; cursor: pointer">
                <span style="flex: none; width: 32px; height: 32px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom-width: 4px; border-radius: 10px; display: flex; align-items: center; justify-content: center">
                    <Icon icon="calendar-check" size=17.0 fill="none" stroke="var(--hink)" w=2.8 />
                </span>
                <span style="flex: 1; min-width: 0">{t!("Nhìn lại tuần")}</span>
                <Icon icon="chevron-right" size=18.0 fill="none" stroke="var(--ink-3)" w=3.0 />
            </button>
        </Show>
    }
}

/// Một dòng nháp gom các việc nhỏ của tuần.
#[derive(Clone, PartialEq)]
struct Note {
    text: String,
    keep: bool,
}

/// Việc lớn đứng riêng, việc nhỏ gom theo nơi thành hai dòng nháp nhiều việc nhất.
fn week(d: &Data, now: Day) -> (usize, Vec<(String, String)>, Vec<Note>) {
    let mut all: Vec<_> = d.completions.values().filter(|c| c.what == Did::Task && (0..=WEEK).contains(&days_between(c.day, now))).collect();
    all.sort_by_key(|c| std::cmp::Reverse(c.at));
    let big = all.iter().filter(|c| c.effort.is_big()).map(|c| (c.title.clone(), outcome_of(d, &c.of).map(|o| o.text.clone()).unwrap_or_default()));
    let mut small: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for c in all.iter().filter(|c| !c.effort.is_big()) {
        let place = c.project.as_ref().or(c.folder.as_ref()).map_or("Inbox", |t| &t.name);
        small.entry(place.to_owned()).or_default().push(&c.title);
    }
    let mut small: Vec<_> = small.into_iter().collect();
    small.sort_by_key(|(_, list)| std::cmp::Reverse(list.len()));
    let say = |(place, list): (String, Vec<&str>)| {
        let more = if list.len() > 3 { t!(" và {} việc khác", list.len() - 3) } else { String::new() };
        Note { text: format!("{place}: {}{more}", list[..list.len().min(3)].join(", ")), keep: true }
    };
    (all.len(), big.take(6).collect(), small.into_iter().take(2).map(say).collect())
}

#[component]
pub fn Review(step: u8) -> impl IntoView {
    let s = State::here();
    let step = RwSignal::new(step);
    let now = s.today();
    let (n, big, small) = s.app.peek(|d| week(d, now));
    let notes = RwSignal::new(small);
    let chosen = RwSignal::new(Vec::<Id>::new());
    let plan = RwSignal::new(String::new());
    let monthly = last_done().is_none_or(|d| (d.year(), d.month()) != (now.year(), now.month()));
    let last = if monthly { 5 } else { 4 };
    let close = move |_: ev::MouseEvent| s.ask.set(None);
    let finish = move || {
        if let (Some(store), Some(on)) = (store(), s.app.peek(|d| d.prefs().review_day)) {
            let _ = store.set_item(DONE, &turn(on, s.today()).to_string());
        }
        s.ask.set(None);
        s.react("jump");
        s.app.say(t!("Xong buổi nhìn lại tuần"));
    };
    // Rời bước nào thì ghi bước đó, nên thoát giữa chừng vẫn giữ được phần đã làm.
    let leave = move || match step.get_untracked() {
        1 => {
            let keep = notes.get_untracked().into_iter().filter(|x| x.keep && !x.text.trim().is_empty());
            let made: Vec<Record> = keep.map(|x| Outcome { text: x.text.trim().to_owned(), question: t!("Nhìn lại tuần").into(), day: Some(now), ..Outcome::default() }.into()).collect();
            if !made.is_empty() {
                s.app.send(Action::Save(made));
            }
            notes.set(vec![]);
        }
        3 => {
            let end = add_days(now, WEEK - 1);
            let free = |id: &Id| s.task(id).is_some_and(|t| t.plan.is_none_or(|p| p.end < now || p.start > end));
            let ids: Vec<Id> = chosen.get_untracked().into_iter().filter(free).collect();
            if !ids.is_empty() {
                s.app.send(Action::Edit { ids, edits: vec![Edit::Plan(Some(Plan::span(now, end)))] });
            }
        }
        4 => {
            let text = plan.get_untracked().trim().to_owned();
            if let Some(t) = chosen.get_untracked().first().and_then(|id| s.task(id)).filter(|_| !text.is_empty()) {
                let gap = if t.note.is_empty() { "" } else { "\n" };
                s.edit(&t.id, vec![Edit::Note(t!("{}{gap}> Nếu bị cản: {text}", t.note, gap, text))]);
                plan.set(String::new());
            }
        }
        _ => {}
    };
    let next = move |_: ev::MouseEvent| {
        leave();
        let now = step.get_untracked();
        // Chưa chọn điều nào thì không có gì để hỏi ở bước 4.
        let to = if now == 3 && chosen.with_untracked(Vec::is_empty) { 5 } else { now + 1 };
        if to > last { finish() } else { step.set(to) }
    };
    let title = calc(move || match step.get() {
        1 => t!("Tuần qua"),
        2 => t!("Việc nằm lâu"),
        3 => t!("Tuần tới"),
        4 => t!("Nếu bị cản"),
        _ => t!("Nhìn quanh một vòng"),
    });
    let label = calc(move || if step.get() >= last { t!("Xong") } else { t!("Tiếp") }.to_owned());
    view! {
        <Dialog title=t!("Nhìn lại tuần") width=600 on_close=close>
            <div style="display: flex; align-items: center; gap: 10px; margin-bottom: 12px">
                <h3 style="margin: 0; flex: 1; font-size: 18px; font-weight: 800">{txt!(title)}</h3>
                <span style="color: var(--ink-3)">{move || format!("{} / {last}", step.get())}</span>
            </div>
            {move || match step.get() {
                1 => view! { <Done n=n big=big.clone() notes=notes /> }.into_any(),
                2 => view! { <Cold /> }.into_any(),
                3 => view! { <Goals chosen=chosen /> }.into_any(),
                4 => view! { <Block chosen=chosen plan=plan /> }.into_any(),
                _ => view! { <Around /> }.into_any(),
            }}
            <div style=FOOT>
                <Button label=label on_press=next />
            </div>
        </Dialog>
    }
}

#[component]
fn Done(n: usize, big: Vec<(String, String)>, notes: RwSignal<Vec<Note>>) -> impl IntoView {
    let lead = if n > 0 { t!("Bạn đã xong {n} việc.", n) } else { t!("Tuần qua chưa có việc nào xong. Không sao, tuần này làm tiếp.").to_owned() };
    let has = !notes.with_untracked(Vec::is_empty);
    view! {
        <Lead text=lead />
        <div style=STACK>
            {big.into_iter().map(|(title, result)| view! { <div style=ROW><TaskSay title=title sub=result /></div> }).collect_view()}
        </div>
        {has.then(|| view! {
            <div style=format!("{SOFT}; margin: 16px 0 10px")>{t!("Việc nhỏ gom lại thành vài dòng. Giữ dòng nào thì để dấu tick.")}</div>
            <div style=STACK>
                {(0..notes.with_untracked(Vec::len)).map(|i| {
                    let keep = calc(move || notes.with(|n| n.get(i).is_some_and(|n| n.keep)));
                    let text = calc(move || notes.with(|n| n.get(i).map(|n| n.text.clone())).unwrap_or_default());
                    let flip = move |_: ev::MouseEvent| notes.update(|n| if let Some(n) = n.get_mut(i) { n.keep = !n.keep });
                    let write = move |e| notes.update(|n| if let Some(n) = n.get_mut(i) { n.text = event_target_value(&e) });
                    view! {
                        <div style="display: flex; align-items: center; gap: 10px">
                            <input aria-label=t!("Dòng ghi lại") prop:value=txt!(text) on:input=write style="flex: 1; min-width: 0; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 15px Nunito, sans-serif" />
                            <IconButton icon="check" label=t!("Giữ dòng này") on=keep on_press=flip />
                        </div>
                    }
                }).collect_view()}
            </div>
        })}
    }
}

#[component]
fn Cold() -> impl IntoView {
    let s = State::here();
    let list = s.app.memo(ask::cold);
    let first = Memo::new(move |_| list.with(|l| l.first().map(|t| (t.id.clone(), t.title.clone(), l.len()))));
    move || match first.get() {
        None => view! { <Lead text=t!("Không có việc nào bị bỏ quên.") /> }.into_any(),
        Some((id, title, n)) => {
            let task = id.clone();
            let skip = move |_: ev::MouseEvent| s.app.send(Action::Thaw { task: task.clone(), how: Thaw::Skip });
            view! {
                <Lead text=t!("Còn {n} việc lâu rồi chưa đụng tới. Còn muốn làm không?", n) />
                <div style=ROW>
                    <TaskSay title=title sub="" />
                    <ColdButtons id=id done=On::default() />
                    <div style="display: flex"><Chip label=t!("Cứ để đó") icon="arrow-right" hue="gray" on_press=skip /></div>
                </div>
            }
            .into_any()
        }
    }
}

#[component]
fn Goals(chosen: RwSignal<Vec<Id>>) -> impl IntoView {
    let s = State::here();
    let list = s.app.peek(|d| {
        let mut all: Vec<&Task> = d.open_tasks().filter(|t| t.parent.is_none()).collect();
        all.sort_by(|a, b| today::by_priority(a, b));
        all.into_iter().take(20).map(|t| (t.id.clone(), t.title.clone(), up(&d.place_name(t)))).collect::<Vec<_>>()
    });
    view! {
        <Lead text=t!("Chọn tối đa ba điều muốn xong trong bảy ngày tới.") />
        <div style=STACK>
            {list.into_iter().map(|(id, title, sub)| {
                let id = StoredValue::new(id);
                let on = Memo::new(move |_| chosen.with(|c| id.with_value(|id| c.contains(id))));
                let press = move |_| chosen.update(|c| {
                    let id = id.get_value();
                    match c.iter().position(|x| *x == id) {
                        Some(i) => drop(c.remove(i)),
                        None if c.len() < MOST => c.push(id),
                        None => {}
                    }
                });
                let look = move || {
                    let (bg, rim) = if on.get() { ("var(--sun)", "#ffd21f") } else { ("var(--paper)", "var(--line)") };
                    format!("width: 100%; box-sizing: border-box; background: {bg}; border: 2px solid {rim}; border-bottom: 5px solid {rim}; border-radius: 16px; padding: 9px 14px; display: flex; color: var(--ink); font: inherit; text-align: left; cursor: pointer")
                };
                view! { <button type="button" aria-pressed=at!(on) on:click=press style=look><TaskSay title=title sub=sub /></button> }
            }).collect_view()}
        </div>
    }
}

#[component]
fn Block(chosen: RwSignal<Vec<Id>>, plan: RwSignal<String>) -> impl IntoView {
    let s = State::here();
    let title = chosen.with_untracked(|c| c.first().and_then(|id| s.task(id))).map(|t| t.title).unwrap_or_default();
    view! {
        <Lead text=t!("“{title}”: cái gì có thể cản bạn, và khi đó bạn làm gì?", title) />
        <input aria-label=t!("Cách xử lý khi bị cản") placeholder=t!("Nếu họp kéo dài thì làm sau bữa tối") prop:value=txt!(plan) on:input=move |e| plan.set(event_target_value(&e)) style="width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px Nunito, sans-serif" />
    }
}

/// Mỗi tháng một lần: nhìn qua Habit và năm việc Để sau cũ nhất.
#[component]
fn Around() -> impl IntoView {
    let s = State::here();
    let habits = s.app.peek(|d| d.live_habits().into_iter().map(|h| (h.id.clone(), h.name.clone())).collect::<Vec<_>>());
    let later = s.app.memo(|d, _| {
        let mut all: Vec<&Task> = d.live_tasks().filter(|t| t.status == Status::Someday && t.done_at.is_none()).collect();
        all.sort_by_key(|t| t.touched_at.or(t.created));
        all.into_iter().take(5).map(|t| (t.id.clone(), t.title.clone())).collect::<Vec<_>>()
    });
    let go = Frame::here().go;
    let open = move |id: Id| {
        s.ask.set(None);
        s.app.go.set(Some(Go::Habit(id)));
        go.call("habit");
    };
    let row = format!("{ROW}; flex-direction: row; align-items: center; flex-wrap: wrap");
    let line = StoredValue::new(row.clone());
    view! {
        <Lead text=t!("Habit nào nên giữ, làm nhỏ lại, đổi giờ hay kết thúc?") />
        <div style=STACK>
            {habits.into_iter().map(|(id, name)| {
                view! { <div style=row.clone()><TaskSay title=name sub="" /><Button label=t!("Sửa") kind="soft" on_press=move |_| open(id.clone()) /></div> }
            }).collect_view()}
        </div>
        <Show when=yes!(later)>
            <div style=format!("{SOFT}; margin: 16px 0 10px")>{t!("Việc để sau lâu nhất")}</div>
            <div style=STACK>
                <Each list=later key=|_, t| t.0.clone() let:t>
                    {
                        let id = move || t.with_untracked(|t| t.0.clone());
                        view! {
                            <div style=line.get_value()>
                                <TaskSay title=calc(move || t.with(|t| t.1.clone())) sub="" />
                                <Chip label=t!("Làm thôi") icon="undo-2" hue="mint" on_press=move |_| s.reopen(&id()) />
                                <Chip label=t!("Thôi" @ "làm") icon="ban" hue="gray" on_press=move |_| s.shelve(&id(), false) />
                            </div>
                        }
                    }
                </Each>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::Completion;

    fn d(day: u32) -> Day {
        Day::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn a_missed_week_is_replaced_by_the_next_one() {
        // 21/12/2026 là thứ Hai.
        assert_eq!(turn(0, d(21)), d(21));
        assert_eq!(turn(0, d(27)), d(21));
        assert_eq!(turn(0, d(28)), d(28));
    }

    #[test]
    fn there_is_nothing_to_look_back_on_until_a_week_has_something_done() {
        let mut data = Data::default();
        assert!(!waiting(&data, d(23), None));
        data.put(Completion { id: "c-1".into(), day: d(18), ..Completion::default() }.into());
        assert!(waiting(&data, d(23), None));
        assert!(!waiting(&data, d(23), Some(d(21))));
        assert!(waiting(&data, d(23), Some(d(14))));
    }
}
