//! Bảng chi tiết của một habit. Máy tính: cột bên phải. Điện thoại: một trang riêng.

use super::log::told_on;
use super::make::{hush, named, others};
use super::ops::{day_of, last_today};
use super::scene::{Scene, text_of};
use crate::parts::{CAPTION, FIELD};
use crate::prelude::*;
use blitz_core::ask::may_ask;
use blitz_core::habits;
use blitz_core::model::AskKind;
use blitz_core::time::{add_months, clamp_day};
use blitz_core::{Amount, Habit, HabitLog, fmt};
use chrono::Datelike;
use std::collections::BTreeMap;

const BLOCK: &str = "flex: none; display: flex; flex-direction: column; gap: 8px";
const TITLE: &str = "margin: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15";
const SOFT: &str = "font-size: 14px; color: var(--ink-3)";

/// Phần bảng chi tiết mà bản vẽ chưa có.
#[derive(Clone, Debug, Default, PartialEq)]
struct Extra {
    rest: bool,
    /// Có bản nhẹ và hôm nay đã ghi: đổi được mức của lần gần nhất.
    can_amount: bool,
    is_least: bool,
    /// "Chuỗi 5 ngày"
    streak: String,
    /// "Tuần này 2 trên 4 ngày"
    week: String,
    cue: CueDraft,
    least: String,
    full: String,
    fun: String,
    identity: String,
    xp: bool,
    journal: bool,
    ask: bool,
    settled: String,
}

fn panel(d: &Data, h: &Habit, scene: &Scene, today: Day, month: Day, editing: bool, typed: &BTreeMap<Field, String>) -> PanelView {
    let by_day = habits::by_day(d, h, today);
    let group = scene.bubbles.iter().find(|b| b.id == h.id).map(|b| b.group.clone()).or_else(|| h.group.clone()).unwrap_or_default();
    let place = named(scene.group(&group).or(scene.groups.first()).map_or("", |g| &g.name));
    let of_month = |m: u32| by_day.iter().filter(move |(day, _)| (day.year(), day.month()) == (month.year(), m));
    let counts: Vec<u32> = (1..=12).map(|m| of_month(m).filter(|(_, t)| t.is_full()).count() as u32).collect();
    let (n, year, total, now) = (counts[month.month0() as usize], counts.iter().sum::<u32>(), habits::days_done(d, h, today), habits::times_on(d, &h.id, today));
    let first = month.with_day(1).unwrap_or(month);
    PanelView {
        id: h.id.clone(),
        title: text_of(typed, Field::Name(h.id.clone()), &h.name),
        icon: h.icon.clone(),
        hue: h.hue.as_str(),
        place: if total > 0 { t!("{place}, tổng {total} ngày", place, total) } else { place },
        editing,
        sections: scene.groups.iter().map(|g| Choice { id: g.id.clone(), label: named(&g.name), hue: g.hue.as_str(), on: g.id == group }).collect(),
        today_text: match h.per_day() {
            1 if now == 0 => t!("Chưa ghi lần nào").into(),
            1 => t!("Đã ghi {now} lần", now),
            goal => t!("Đã ghi {now} trên {goal} lần", now, goal),
        },
        can_less: now > 0,
        add_label: if now > 0 || h.per_day() > 1 { t!("Thêm một lần") } else { t!("Đã làm") }.into(),
        add_icon: if now > 0 || h.per_day() > 1 { "plus" } else { "check" }.into(),
        today,
        month,
        month_title: fmt::month(month.year(), month.month(), today),
        month_text: if n > 0 { t!("{n} ngày", n) } else { t!("Chưa có ngày nào").into() },
        log: of_month(month.month()).map(|(day, t)| (day.day(), (t.times, t.goal))).collect(),
        told: habits::logs(d, &h.id).iter().map(|l| l.day).filter(|day| (day.year(), day.month()) == (month.year(), month.month())).map(|day| day.day()).collect(),
        rests: first.iter_days().take_while(|day| day.month() == month.month()).filter(|day| habits::is_rest(d, &h.id, *day)).map(|day| day.day()).collect(),
        year_title: if month.year() == today.year() { t!("Cả năm").into() } else { t!("Năm {}", month.year()) },
        year_text: t!("{year} ngày", year),
        counts,
        sched: Sched::from_goal(h.weekly_goal, h.daily_goal).on_days(&h.weekdays),
        note: h.note.clone(),
    }
}

fn extra(d: &Data, clock: &Clock, h: &Habit, typed: &BTreeMap<Field, String>) -> Extra {
    let today = clock.today();
    let read = |f: fn(Id) -> Field, saved: &str| text_of(typed, f(h.id.clone()), saved);
    let last = last_today(d, &h.id, today);
    let (least, full) = (read(Field::Least, &h.least), read(Field::Full, &h.full));
    Extra {
        rest: habits::is_rest(d, &h.id, today),
        can_amount: last.is_some() && !h.least.trim().is_empty(),
        is_least: last.is_some_and(|c| c.amount == Amount::Least),
        streak: habits::streak(d, h, today).text(),
        week: habits::week(d, h, today).map(habits::Week::text).unwrap_or_default(),
        cue: CueDraft::from(&h.cue),
        least,
        full,
        fun: read(Field::Fun, &h.fun),
        identity: read(Field::Identity, &h.identity),
        xp: h.xp,
        journal: h.journal,
        ask: habits::ready_to_settle(d, h, today) && may_ask(d, clock, AskKind::Settled),
        settled: h.settled.map(|day| fmt::date(day, today)).unwrap_or_default(),
    }
}

impl State {
    /// Lưu Cue đang sửa. Chọn dở thì giữ Cue cũ.
    pub(crate) fn keep_cue(self) {
        let (Some(draft), Some(id)) = (self.cue.get_untracked(), self.sel.get_untracked()) else { return };
        let new = draft.cue();
        self.edit(&id, move |h| {
            if new.is_some() || draft == CueDraft::None {
                h.daily_goal = habits::follow_times(h.daily_goal, h.cue.as_ref(), new.as_ref());
                h.cue = new;
            }
        });
    }
}

#[component]
pub fn Detail() -> impl IntoView {
    let s = State::here();
    let data = s.app.memo(move |d, clock| {
        let id = s.sel.get()?;
        let h = d.habits.get(&id)?;
        let (month, editing) = (s.month.get(), s.editing.get());
        s.typed.with(|t| s.scene.with(|x| Some((panel(d, h, x, clock.today(), month, editing, t), extra(d, clock, h, t)))))
    });
    // Lúc bảng đang đóng thì chữ trên nó giữ nguyên.
    let view = Memo::new(move |old: Option<&PanelView>| data.with(|x| x.as_ref().map(|x| x.0.clone())).or_else(|| old.cloned()).unwrap_or_default());
    let more = Memo::new(move |old: Option<&Extra>| data.with(|x| x.as_ref().map(|x| x.1.clone())).or_else(|| old.cloned()).unwrap_or_default());
    let on = calc(move || data.with(Option::is_some));
    let desk = calc(move || !s.phone && on.get());
    let page = calc(move || s.phone && on.get());
    let title = calc(move || view.with(|v| v.title.clone()));
    view! {
        <Show when=yes!(desk)>
            <div class="habit-panel" style="flex: none; width: 400px; height: 100%; animation: bz-slide .28s ease">
                <Panel view=view more=more />
            </div>
        </Show>
        <Show when=yes!(page)>
            <Page title=title bare=true on_back=On::from(move |_| s.close())>
                <Panel view=view more=more />
            </Page>
        </Show>
    }
}

#[component]
fn Panel(view: Memo<PanelView>, more: Memo<Extra>) -> impl IntoView {
    let s = State::here();
    let me = move || view.with_untracked(|v| v.id.clone());
    let edit = move |f: fn(&mut Habit, String)| On::from(move |t: String| s.edit(&me(), move |h| f(h, t)));
    let day = move |day: u32| {
        let month = s.month.get_untracked();
        s.turn_day(me(), clamp_day(month.year(), month.month(), day));
    };
    let month = move |m: u32| s.month.update(|at| *at = clamp_day(at.year(), m, 1));
    let year = move |by: i32| {
        let today = s.app.now().today();
        s.month.update(|at| *at = add_months(*at, by * 12).min(today));
    };
    let after_today = ViewFn::from(move || view! { <Today view=view more=more /> });
    let after_month = ViewFn::from(move || view! { <OneDay view=view /> });
    let middle = ViewFn::from(move || view! { <Ways view=view more=more /> });
    let last = ViewFn::from(move || view! { <Why more=more me=calc(me) /> });
    view! {
        <HabitPanel d=view phone=s.phone goal=true delete_label=t!("Đưa vào Thùng rác") after_today=after_today after_month=after_month more=middle last=last
            on_title=On::from(move |t| s.type_in(Field::Name(me()), t)) on_edit=On::from(move |_| s.editing.update(|e| *e = !*e)) on_close=On::from(move |_| s.close())
            on_group=On::from(move |to: Id| s.move_to(&me(), &to, false)) on_icon=edit(|h, i| h.icon = i) on_hue=On::from(move |c| s.edit(&me(), move |h| h.hue = to_hue(c)))
            on_less=On::from(move |_| s.undo_one(me())) on_add=On::from(move |_| s.press(me())) on_day=On::from(day) on_month=On::from(month) on_year=On::from(year)
            on_sched=On::from(move |v: Sched| s.edit(&me(), move |h| (h.weekly_goal, h.weekdays, h.daily_goal) = (v.goal(), v.weekdays(), v.daily))) on_note=On::from(move |(id, t): (Id, String)| s.edit(&id, move |h| h.note = t))
            on_stow=On::from(move |_| s.stow(me())) on_delete=On::from(move |_| s.trash(me())) {..} style="display: block; height: 100%" />
    }
}

/// Dưới lịch: ngày vừa bấm đã được mấy lần, và thêm bớt từng lần. Chỉ habit nhiều lần một ngày mới cần.
#[component]
fn OneDay(view: Memo<PanelView>) -> impl IntoView {
    let s = State::here();
    let now = s.app.memo(move |d, clock| {
        let (id, day, today) = (s.sel.get()?, s.day.get()?, clock.today());
        let month = s.month.get();
        let (_, now) = day_of(d, &id, day, today).filter(|_| (day.year(), day.month()) == (month.year(), month.month()))?;
        (now.goal > 1 || now.times > 1).then(|| (t!("{}: {} trên {} lần", fmt::date(day, today), now.times, now.goal), now.times > 0, !now.is_full()))
    });
    let on = calc(move || now.with(Option::is_some));
    let text = calc(move || now.with(|x| x.as_ref().map(|x| x.0.clone()).unwrap_or_default()));
    let (can_less, can_more) = (calc(move || now.with(|x| x.as_ref().is_some_and(|x| x.1))), calc(move || now.with(|x| x.as_ref().is_some_and(|x| x.2))));
    let turn = move |f: fn(State, Id, Day)| {
        if let Some(day) = s.day.get_untracked() {
            f(s, view.with_untracked(|v| v.id.clone()), day);
        }
    };
    view! {
        <Show when=yes!(on)>
            <div role="group" aria-label=t!("Ngày đang chọn") style="min-height: 40px; display: flex; align-items: center; gap: 8px">
                <span role="status" style="flex: 1; min-width: 0; font-size: 15px; font-weight: 800">{txt!(text)}</span>
                <Show when=yes!(can_less)>
                    <IconButton icon="minus" label=t!("Bớt một lần ngày này") size=40.0 glyph=18.0 w=3.2 on_press=On::from(move |_| turn(State::less_day)) />
                </Show>
                <Show when=yes!(can_more)>
                    <IconButton icon="plus" label=t!("Thêm một lần ngày này") size=40.0 glyph=18.0 w=3.2 on_press=On::from(move |_| turn(State::turn_day)) />
                </Show>
            </div>
        </Show>
    }
}

/// Dưới "Hôm nay": chuỗi, nghỉ hôm nay, mức vừa làm, và câu hỏi đã thành nếp chưa.
#[component]
fn Today(view: Memo<PanelView>, more: Memo<Extra>) -> impl IntoView {
    let s = State::here();
    let me = move || view.with_untracked(|v| v.id.clone());
    let hue = calc(move || view.with(|v| v.hue));
    let rest = move |_| s.rest(me(), !more.with_untracked(|m| m.rest));
    let amount = move |_| {
        let to = if more.with_untracked(|m| m.is_least) { Amount::Full } else { Amount::Least };
        s.set_amount(me(), to, false);
    };
    let settle = move |yes: bool| {
        let (id, name) = (me(), view.with_untracked(|v| v.title.clone()));
        let said = if yes { t!("{name} đã thành nếp", name) } else { String::new() };
        s.change(move |_| Some(Action::Settle { habit: id, yes }), move |_| said);
    };
    let run = calc(move || more.with(|m| !m.streak.is_empty() || !m.week.is_empty()));
    view! {
        <Show when=yes!(run)>
            <div style="flex: none; display: flex; align-items: center; gap: 8px; margin-top: -8px">
                <Show when=yes!(more.streak)>
                    <span data-hue=at!(hue) style="display: flex; align-items: center; gap: 6px; font-size: 16px; font-weight: 800">
                        <Icon icon="flame" size=22.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <span>{txt!(more.streak)}</span>
                    </span>
                </Show>
                <span style=SOFT>{txt!(more.week)}</span>
            </div>
        </Show>
        <div style="flex: none; display: flex; flex-wrap: wrap; gap: 6px; margin-top: -8px">
            <Chip label=t!("Hôm nay nghỉ") icon="moon" hue=hue on=sig!(more.rest) on_press=On::from(rest) />
            <Show when=yes!(more.can_amount)>
                <Chip label=t!("Bản nhẹ") icon="" hue=hue on=sig!(more.is_least) on_press=On::from(amount) />
            </Show>
        </div>
        <Show when=yes!(more.ask)>
            <div style="flex: none; padding: 14px; box-sizing: border-box; background: var(--soft); border: 2px solid var(--line); border-radius: 16px; display: flex; flex-direction: column; gap: 10px">
                <div style="font-weight: 800">{t!("Bạn có làm việc này mà không cần nghĩ không?")}</div>
                <div style="display: flex; gap: 8px">
                    <Button label=t!("Có") kind="color" hue=hue on_press=On::from(move |_| settle(true)) />
                    <Button label=t!("Chưa") kind="soft" on_press=On::from(move |_| settle(false)) />
                </div>
            </div>
        </Show>
    }
}

/// Câu nói trọn habit, Cue, Stack, bản nhẹ, có tính XP không, và nhật ký.
#[component]
fn Ways(view: Memo<PanelView>, more: Memo<Extra>) -> impl IntoView {
    let s = State::here();
    let me = move || view.with_untracked(|v| v.id.clone());
    let hue = calc(move || view.with(|v| v.hue));
    let id = Memo::new(move |_| view.with(|v| v.id.clone()));
    let all = others(s, calc(move || Some(id.get())));
    let cue = calc(move || s.cue.get().unwrap_or_else(|| more.with(|m| m.cue.clone())));
    let when = calc(move || all.with(|all| cue.with(|c| c.phrase(all))));
    let turn_cue = move |c: CueDraft| {
        s.cue.set(Some(c));
        s.later("cue", 400, move || s.keep_cue());
    };
    let has = calc(move || more.with(|m| !m.least.is_empty() || !m.full.is_empty()));
    let two = calc(move || has.get() || s.amounts.get());
    let turn_two = move |_| {
        if has.get_untracked() {
            // Tắt bản nhẹ là xóa cả hai dòng chữ.
            s.typed.update(|t| t.retain(|f, _| !matches!(f, Field::Least(_) | Field::Full(_))));
            s.edit(&me(), |h| (h.least, h.full) = (String::new(), String::new()));
            s.amounts.set(false);
        } else {
            s.amounts.update(|a| *a = !*a);
        }
    };
    let xp = move |_| {
        let on = !more.with_untracked(|m| m.xp);
        s.edit(&me(), move |h| h.xp = on);
    };
    view! {
        <div style=BLOCK>
            <h3 style=TITLE>{t!("Khi nào làm")}</h3>
            <HabitSentence what=sig!(view.title) when=when who=sig!(more.identity) hue=hue />
            // Mở habit khác thì dựng lại, để những gì vừa chọn dở cho habit này không lạc sang habit kia.
            {move || {
                id.track();
                view! { <CuePick cue=cue others=all hue=hue hush=hush(s) phone=s.phone on_change=On::from(turn_cue) /> }
            }}
            <Stack me=id />
            <TwoAmounts on=two hue=hue least=sig!(more.least) full=sig!(more.full) on_turn=On::from(turn_two) on_least=On::from(move |t| s.type_in(Field::Least(me()), t)) on_full=On::from(move |t| s.type_in(Field::Full(me()), t)) />
        </div>
        <div style="flex: none; display: flex; align-items: center; gap: 12px">
            <div style="flex: 1; min-width: 0">
                <div style=TITLE>{t!("Tính XP")}</div>
                <div style=SOFT>{t!("Mỗi ngày cộng một lần, lúc ghi lượt đầu")}</div>
            </div>
            <Switch on=sig!(more.xp) what=t!("Tính XP") phone=s.phone on_press=On::from(xp) />
        </div>
        <Journal more=more me=id />
    }
}

#[derive(Clone, PartialEq)]
struct Linked {
    id: Id,
    label: String,
    icon: String,
    hue: Word,
}

/// Stack của habit này theo thứ tự làm, bấm vào một habit để mở nó, và nút nối thêm một habit mới.
#[component]
fn Stack(me: Memo<Id>) -> impl IntoView {
    let s = State::here();
    let all = s.app.memo(move |d, _| {
        let link = |h: &Habit| Linked { id: h.id.clone(), label: format!("{}. {}", habits::step(d, h), h.name), icon: h.icon.clone(), hue: h.hue.as_str() };
        let stack = me.with(|id| d.habits.get(id).map(|h| habits::stack(d, h)));
        stack.unwrap_or_default().into_iter().map(link).collect::<Vec<_>>()
    });
    let linked = calc(move || all.with(|a| !a.is_empty()));
    view! {
        <Show when=yes!(linked)>
            <div style=CAPTION>{t!("Làm nối nhau")}</div>
            <div role="group" aria-label=t!("Làm nối nhau") style="display: flex; flex-wrap: wrap; gap: 6px">
                <Each list=all key=|_, h| h.id.clone() let:h>
                    <Chip label=sig!(h.label) icon=sig!(h.icon) hue=sig!(h.hue) on=calc(move || h.with(|h| me.with(|me| *me == h.id))) on_press=On::from(move |_| s.open(h.with_untracked(|h| h.id.clone()))) />
                </Each>
            </div>
        </Show>
        <div style="display: flex">
            <Chip label=t!("Thêm habit nối sau") icon="link" on_press=On::from(move |_| s.new_after(me.get_untracked())) />
        </div>
    }
}

/// Công tắc "Nhật ký" và những ngày đã kể. Tắt rồi thì lời đã viết vẫn đọc được ở đây.
#[component]
fn Journal(more: Memo<Extra>, me: Memo<Id>) -> impl IntoView {
    const FEW: usize = 5;
    let s = State::here();
    // Đã bấm "Xem thêm" tới bao nhiêu ngày. Sang habit khác thì lại từ đầu.
    let wide = RwSignal::new((Id::new(), FEW));
    let count = calc(move || wide.with(|(id, n)| if me.with(|me| me == id) { *n } else { FEW }));
    let logs = s.app.memo(move |d, clock| {
        let (n, today) = (count.get(), clock.today());
        let all = me.with(|id| habits::logs(d, id));
        let row = |l: &&HabitLog| LogRow { day: l.day, date: told_on(l.day, today), feel: l.feel, text: l.text.clone() };
        (all.iter().take(n).map(row).collect::<Vec<_>>(), all.len() > n)
    });
    let rows = calc(move || logs.with(|l| l.0.clone()));
    let older = calc(move || logs.with(|l| l.1));
    let some = calc(move || logs.with(|l| !l.0.is_empty()));
    // Hôm nay làm rồi mà chưa kể.
    let owed = s.app.memo(move |d, clock| me.with(|id| habits::times_on(d, id, clock.today()) > 0 && habits::log_on(d, id, clock.today()).is_none()));
    let write = calc(move || owed.get() && more.with(|m| m.journal));
    let turn = move |_| {
        let on = !more.with_untracked(|m| m.journal);
        s.edit(&me.get_untracked(), move |h| h.journal = on);
    };
    view! {
        <div style="flex: none; display: flex; align-items: center; gap: 12px">
            <div style="flex: 1; min-width: 0">
                <h3 style=TITLE>{t!("Nhật ký")}</h3>
                <div style=SOFT>{t!("Làm xong thì hỏi hôm nay thế nào")}</div>
            </div>
            <Switch on=sig!(more.journal) what=t!("Nhật ký") phone=s.phone on_press=On::from(turn) />
        </div>
        <Show when=yes!(write)>
            <div style="flex: none; display: flex; margin-top: -6px">
                <Button label=t!("Viết cho hôm nay") kind="soft" icon="notebook-pen" on_press=On::from(move |_| s.open_log(me.get_untracked(), s.app.now().today())) />
            </div>
        </Show>
        <Show when=yes!(some)>
            <HabitLogs rows=rows more=older on_open=On::from(move |day| s.open_log(me.get_untracked(), day)) on_more=On::from(move |_| wide.set((me.get_untracked(), count.get_untracked() + 10)))
                {..} style="flex: none; margin-top: -6px" />
        </Show>
    }
}

/// Hai dòng người dùng tự viết cho mình, và trạng thái đã thành nếp.
#[component]
fn Why(more: Memo<Extra>, me: Signal<Id>) -> impl IntoView {
    let s = State::here();
    let fun = On::from(move |t| s.type_in(Field::Fun(me.get_untracked()), t));
    let identity = On::from(move |t| s.type_in(Field::Identity(me.get_untracked()), t));
    let back = move |_| {
        let id = me.get_untracked();
        s.change(move |_| Some(Action::Unsettle { habit: id }), |_| t!("Đã đưa về Today").into());
    };
    let settled = calc(move || more.with(|m| t!("Đã thành nếp từ {}. App thôi nhắc, bong bóng và số ngày vẫn giữ.", m.settled)));
    view! {
        <div style=BLOCK>
            <h3 style=TITLE>{t!("Của riêng mình")}</h3>
            <input aria-label=t!("Làm kiểu nào thì bạn thấy vui?") placeholder=t!("Làm kiểu nào thì bạn thấy vui?") autocomplete="off" prop:value=txt!(more.fun) on:input=fire!(fun) style=FIELD />
            <input aria-label=t!("Mình là người...") placeholder=t!("Mình là người...") autocomplete="off" prop:value=txt!(more.identity) on:input=fire!(identity) style=FIELD />
        </div>
        <Show when=yes!(more.settled)>
            <div style="flex: none; display: flex; align-items: center; gap: 12px">
                <div style=format!("{SOFT}; flex: 1; min-width: 0")>{txt!(settled)}</div>
                <Button label=t!("Đưa về Today") kind="soft" on_press=On::from(back) />
            </div>
        </Show>
    }
}
