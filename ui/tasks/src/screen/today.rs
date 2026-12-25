//! Màn Hôm nay: việc từ hôm trước, việc trọng tâm, và các bảng hỏi về ngày.
use super::cards::up;
use super::dialog::*;
use super::due::again_text;
use crate::prelude::*;
use blitz_core::act::Later;
use blitz_core::rules::PICKS_A_DAY;
use blitz_core::time::{DAY_MS, add_days};
use blitz_core::{Task, fmt, today};

/// Một dòng thay cho cả nhóm việc từ hôm trước. Bấm thì xử lý từng việc.
#[component]
pub fn CarriedLine() -> impl IntoView {
    let s = State::here();
    let n = Memo::new(move |_| s.lanes.with(|all| all.iter().filter(|l| l.key == Key::Carried).map(|l| l.tasks.len()).sum::<usize>()));
    view! {
        <button type="button" data-carried data-hue="grape" on:click=move |_| if !s.skip.get_value() { s.ask.set(Some(AskBox::Carried)) } style="width: 100%; min-height: 56px; box-sizing: border-box; padding: 6px 12px 6px 10px; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 16px; display: flex; align-items: center; gap: 10px; color: var(--ink); font: 800 16px/1.25 Nunito, sans-serif; text-align: left; cursor: pointer">
            <span style="flex: none; width: 32px; height: 32px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom-width: 4px; border-radius: 10px; display: flex; align-items: center; justify-content: center">
                <Icon icon="rotate-ccw" size=17.0 fill="none" stroke="var(--hink)" w=3.0 />
            </span>
            <span style="flex: 1; min-width: 0">{move || t!("{} việc từ hôm trước", n.get())}</span>
            <Icon icon="chevron-right" size=18.0 fill="none" stroke="var(--ink-3)" w=3.0 />
        </button>
    }
}

#[component]
pub fn AskDialog() -> impl IntoView {
    let s = State::here();
    let close = move |_: ev::MouseEvent| s.ask.set(None);
    let tomorrow = move || add_days(s.today(), 1);
    move || {
        Some(match s.ask.get()? {
            AskBox::Someday(id) => view! { <AskSomeday id=id /> }.into_any(),
            AskBox::Swap { task, day } => {
                let title = if day == tomorrow() { t!("Ngày mai đã đủ ba việc") } else { t!("Hôm nay đã đủ ba việc") };
                view! { <Dialog title=title width=480 on_close=close><Swap task=task day=day /></Dialog> }.into_any()
            }
            AskBox::Carried => view! { <Dialog title=t!("Việc từ hôm trước") width=620 on_close=close><CarriedList /></Dialog> }.into_any(),
            AskBox::DoneOn(id) => view! { <Dialog title=t!("Xong hôm nào?") width=480 on_close=close><DoneDays id=id /></Dialog> }.into_any(),
            AskBox::Picks => view! { <Dialog title=t!("Chọn trọng tâm") width=560 on_close=close><Picks /></Dialog> }.into_any(),
            AskBox::Review(step) => view! { <super::review::Review step=step /> }.into_any(),
        })
    }
}

/// "hôm qua, Inbox, 1 tiếng": đủ để nhớ ra việc này là việc nào.
fn about(d: &Data, t: &Task, day: Day) -> String {
    let when = t.plan.map(|p| fmt::plan(p, day)).unwrap_or_default();
    let due = t.deadline.map(|x| t!("hạn {}", fmt::date(x, day))).unwrap_or_default();
    [when, due, d.folder_name(d.folder_of(t)), t.effort.label().to_owned()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ")
}

#[component]
fn AskSomeday(id: Id) -> impl IntoView {
    let s = State::here();
    let close = move |_: ev::MouseEvent| s.ask.set(None);
    let task = s.task(&id);
    let due = task.as_ref().and_then(|t| t.deadline).map(|d| fmt::date(d, s.today())).unwrap_or_default();
    let title = task.map(|t| t.title).unwrap_or_default();
    let go = move |_: ev::MouseEvent| {
        s.ask.set(None);
        s.shelve(&id, true);
    };
    view! {
        <Dialog title=title width=460 on_close=close>
            <div style=SOFT>{t!("Việc này có hạn {due}. Bỏ hạn và để sau?", due)}</div>
            <div style=FOOT>
                <Button label=t!("Giữ lại") kind="plain" on_press=close />
                <Button label=t!("Bỏ hạn, để sau") on_press=go />
            </div>
        </Dialog>
    }
}

/// Đủ ba Pick rồi: chọn việc nào nhường chỗ.
#[component]
fn Swap(task: Id, day: Day) -> impl IntoView {
    let s = State::here();
    let new = s.task(&task).map(|t| t.title).unwrap_or_default();
    let now = s.app.peek(|d| {
        let here = |t: &Task| (t.id.clone(), t.title.clone(), about(d, t, s.today()));
        today::picks_on(d, day).iter().filter_map(|p| d.tasks.get(&p.task)).map(here).collect::<Vec<_>>()
    });
    let (name, task) = (StoredValue::new(new.clone()), StoredValue::new(task));
    let rows = now
        .into_iter()
        .map(|(id, title, sub)| {
            let swap = move |_: ev::MouseEvent| {
                let steps = vec![Action::Unpick { task: id.clone(), day }, Action::Pick { task: task.get_value(), day }];
                // Câu báo tới sau khi bảng đã đóng, nên chép tên ra trước.
                let said = t!("“{}” là việc trọng tâm", name.get_value());
                s.ask.set(None);
                s.app.send_undoable(Action::Many(steps), move |_| said);
            };
            view! {
                <div style=format!("{ROW}; flex-direction: row; align-items: center")>
                    <TaskSay title=title sub=sub />
                    <Button label=t!("Đổi việc này") kind="soft" on_press=swap />
                </div>
            }
        })
        .collect_view();
    view! {
        <div style=format!("{SOFT}; margin-bottom: 14px")>{t!("Muốn thêm “{new}” thì đổi với việc nào?", new)}</div>
        <div style=STACK>{rows}</div>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum More {
    Date,
    Done,
}

#[derive(Clone, PartialEq)]
struct Old {
    id: Id,
    title: String,
    sub: String,
    plan: Option<Plan>,
}

/// Từng việc từ hôm trước với năm cách xử lý. Đóng giữa chừng thì phần còn lại giữ nguyên.
#[component]
fn CarriedList() -> impl IntoView {
    let s = State::here();
    let list = s.app.memo(|d, clock| {
        let day = clock.today();
        let old = |t: Task| Old { sub: up(&about(d, &t, day)), plan: t.plan, id: t.id, title: t.title };
        today::today(d, clock).carried.into_iter().map(old).collect::<Vec<_>>()
    });
    Effect::new(move |_| {
        if list.with(Vec::is_empty) {
            s.ask.set(None);
        }
    });
    let more = RwSignal::new(None::<(Id, More)>);
    let all = move |_: ev::MouseEvent| {
        let n = list.with_untracked(Vec::len);
        s.app.send_undoable(Action::CarryAll, move |_| t!("{n} việc sang hôm nay", n));
    };
    view! {
        <div style=STACK>
            <Each list=list key=|_, t| t.id.clone() let:t>
                {
                    let id = move || t.with_untracked(|t| t.id.clone());
                    let open = move |what: More| calc(move || more.with(|m| m.as_ref().is_some_and(|m| m.1 == what && t.with(|t| t.id == m.0))));
                    let (date, done) = (open(More::Date), open(More::Done));
                    let flip = move |what: More| {
                        let now = more.get_untracked().is_some_and(|m| m == (id(), what));
                        more.set((!now).then(|| (id(), what)));
                    };
                    let move_to = move |plan: Option<Plan>| {
                        let title = t.with_untracked(|t| t.title.clone());
                        let when = plan.map(|p| fmt::plan(p, s.today())).unwrap_or_else(|| t!("chưa có ngày").into());
                        s.ask_if_cold(Action::Edit { ids: vec![id()], edits: vec![Edit::Plan(plan)] }, move |_| format!("“{title}”: {when}"));
                    };
                    let today = calc(move || s.app.clock.get().today());
                    view! {
                        <div style=ROW>
                            <TaskSay title=sig!(t.title) sub=sig!(t.sub) />
                            <div style="display: flex; flex-wrap: wrap; gap: 8px">
                                <Chip label=t!("Hôm nay") icon="sun" hue="yellow" on_press=move |_| move_to(Some(Plan::on(s.today()))) />
                                <Chip label=t!("Ngày khác") icon="calendar" hue="sky" on=date on_press=move |_| flip(More::Date) />
                                <Chip label=t!("Để sau") icon="hourglass" hue="sky" on_press=move |_| s.shelve(&id(), true) />
                                <Chip label=t!("Thôi" @ "làm") icon="ban" hue="gray" on_press=move |_| s.shelve(&id(), false) />
                                <Chip label=t!("Xong rồi") icon="check" hue="mint" on=done on_press=move |_| flip(More::Done) />
                            </div>
                            <Show when=yes!(date)>
                                <DatePicker today=today plan=sig!(t.plan) phone=true on_plan=move |p| move_to(p) />
                            </Show>
                            <Show when=yes!(done)>
                                <DayChips pick=On::from(move |day| s.finish(&id(), Some(day))) />
                            </Show>
                        </div>
                    }
                }
            </Each>
        </div>
        <div style=FOOT>
            <Button label=t!("Tất cả sang hôm nay") icon="sun" on_press=all />
        </div>
    }
}

/// Bảy ngày gần đây, để ghi một việc đã xong từ trước.
#[component]
fn DayChips(#[prop(into)] pick: On<Day>) -> impl IntoView {
    let s = State::here();
    let now = s.today();
    view! {
        <div style="display: flex; flex-wrap: wrap; gap: 8px">
            {(0..7).map(|n| {
                let day = add_days(now, -n);
                view! { <Chip label=fmt::day(day, now) icon="" hue="mint" on_press=move |_| pick.call(day) /> }
            }).collect_view()}
        </div>
    }
}

#[component]
fn DoneDays(id: Id) -> impl IntoView {
    let s = State::here();
    let done = move |day: Day| {
        s.ask.set(None);
        s.finish(&id, Some(day));
    };
    view! { <DayChips pick=On::from(done) /> }
}

#[derive(Clone, PartialEq)]
struct Idea {
    id: Id,
    title: String,
    sub: String,
    on: bool,
    /// Đứng đầu danh sách rồi thì không lên được nữa.
    up: bool,
}

/// Chọn tối đa ba việc trọng tâm cho hôm nay hoặc ngày mai, và xếp thứ tự.
#[component]
fn Picks() -> impl IntoView {
    let s = State::here();
    let next = RwSignal::new(false);
    let clock = move || {
        let now = s.app.clock.get();
        Clock { now: now.now + if next.get() { DAY_MS } else { 0 }, ..now }
    };
    let rows = s.app.memo(move |d, real| {
        let (now, day) = (clock(), real.today());
        let picked: Vec<Id> = today::picks_on(d, now.today()).iter().map(|p| p.task.clone()).collect();
        let idea = |t: &Task, on: bool| Idea {
            id: t.id.clone(),
            title: t.title.clone(),
            sub: up(&about(d, t, day)),
            on,
            up: on && picked.first() != Some(&t.id),
        };
        let mine = picked.iter().filter_map(|id| d.tasks.get(id)).filter(|t| t.is_open()).map(|t| idea(t, true));
        let rest = today::pick_ideas(d, &now);
        let far = d.open_tasks().filter(|t| t.parent.is_none() && !picked.contains(&t.id) && !rest.iter().any(|x| x.id == t.id));
        let mut far: Vec<&Task> = far.collect();
        far.sort_by(|a, b| today::by_priority(a, b));
        mine.chain(rest.iter().map(|t| idea(t, false))).chain(far.into_iter().map(|t| idea(t, false))).take(30).collect::<Vec<_>>()
    });
    let left = calc(move || PICKS_A_DAY.saturating_sub(rows.with(|r| r.iter().filter(|x| x.on).count())));
    let say = calc(move || match left.get() {
        0 => t!("Đủ ba việc rồi.").to_owned(),
        n => t!("Còn chọn được {n} việc. Chọn ít thì dễ xong hơn.", n),
    });
    let day = move || add_days(s.today(), next.get_untracked() as i64);
    let press = move |i: Idea| {
        let day = day();
        if i.on {
            s.app.send(Action::Unpick { task: i.id, day });
        } else if left.get_untracked() == 0 {
            s.ask.set(Some(AskBox::Swap { task: i.id, day }));
        } else {
            s.app.send(Action::Pick { task: i.id, day });
        }
    };
    let raise = move |id: Id| {
        let mut order: Vec<Id> = rows.with_untracked(|r| r.iter().filter(|x| x.on).map(|x| x.id.clone()).collect());
        if let Some(at) = order.iter().position(|x| *x == id).filter(|at| *at > 0) {
            order.swap(at, at - 1);
            s.app.send(Action::OrderPicks { day: day(), tasks: order });
        }
    };
    let look = |i: Signal<Idea>| {
        move || {
            let (bg, rim) = if i.with(|i| i.on) { ("var(--sun)", "#ffd21f") } else { ("var(--paper)", "var(--line)") };
            format!("box-sizing: border-box; background: {bg}; border: 2px solid {rim}; border-bottom: 5px solid {rim}; border-radius: 16px; display: flex; align-items: center; gap: 4px; padding-right: 6px")
        }
    };
    view! {
        <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-bottom: 14px">
            <div style="flex: 1; min-width: 180px">
                <div style=SOFT>{txt!(say)}</div>
            </div>
            <Segmented label=t!("Cho ngày nào")>
                <SegItem label=t!("Hôm nay") icon="" hue="yellow" on=calc(move || !next.get()) on_press=move |_| next.set(false) />
                <SegItem label=t!("Ngày mai") icon="" hue="yellow" on=next on_press=move |_| next.set(true) />
            </Segmented>
        </div>
        <div style=STACK>
            <Each list=rows key=|_, i| i.id.clone() let:i>
                <div style=look(i)>
                    <button type="button" aria-pressed=at!(i.on) on:click=move |_| press(i.get_untracked()) style="flex: 1; min-width: 0; border: 0; background: transparent; padding: 10px 6px 9px 12px; display: flex; align-items: center; gap: 12px; color: var(--ink); font: inherit; text-align: left; cursor: pointer">
                        <Icon icon="target" size=24.0 fill=calc(move || if i.with(|i| i.on) { "#ffd21f" } else { "none" }) stroke=calc(move || if i.with(|i| i.on) { "var(--ink)" } else { "var(--ink-4)" }) w=2.4 />
                        <TaskSay title=sig!(i.title) sub=sig!(i.sub) />
                    </button>
                    <Show when=yes!(i.up)>
                        <IconButton icon="arrow-up" label=t!("Đưa lên trước") kind="plain" size=40.0 glyph=19.0 on_press=move |_| raise(i.with_untracked(|i| i.id.clone())) />
                    </Show>
                </div>
            </Each>
        </div>
    }
}

impl State {
    /// Báo lại một việc và nói rõ lúc nào nhắc.
    pub fn snooze(self, id: &str, to: Later) {
        let id = id.to_owned();
        let app = self.app;
        spawn_local(async move {
            match app.act(Action::Snooze { id: id.clone(), to }).await {
                Ok(reply) => {
                    let said = app.peek(|d| d.tasks.get(&id).map(|t| match t.snoozed {
                        Some(at) if to != Later::Tomorrow => again_text(at, &app.now()),
                        _ => t!("Dời tới {}", fmt::when(t, self.today())),
                    }));
                    app.say_undo(said.unwrap_or_default(), reply.batch);
                    if let Some(id) = reply.cold {
                        self.talk.set(Some(Talk::Cold(id)));
                    }
                }
                Err(e) => app.say(e.0),
            }
        });
    }
}
