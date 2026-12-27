//! Lịch ngày, tháng, năm. Từ `calendarVals` và `viewsPhone` của bản vẽ; phần tính nằm ở `cal_data`, kéo cạnh ở `pull`.
use super::cal_data::*;
use super::pull::pull;
use crate::prelude::*;
use crate::screen::board::{SCROLLER, fade, room};
use crate::screen::{cards, fit};
use crate::screen::Anchor;
use blitz_core::{Form, fmt};
use blitz_core::list::Place;
use blitz_core::time::{add_days, days_between};
use chrono::Datelike;

const EMPTY: &str = vi!("Việc nào cũng có ngày rồi");

fn showing(s: State) -> bool {
    s.shown() == Some(Look::Calendar)
}

fn today(s: State) -> Memo<Day> {
    Memo::new(move |_| s.app.clock.with(|c| c.today()))
}

/// Ngày đang xem.
fn at(s: State) -> Memo<Day> {
    Memo::new(move |_| s.day.get().unwrap_or_else(|| s.app.clock.with(|c| c.today())))
}

fn picked(s: State) -> Memo<Pick> {
    Memo::new(move |_| Pick { place: s.place.get(), sort: s.sort.get(), filter: s.filter.get(), hold: s.hold.get() })
}

/// Thanh trên đủ chỗ cho cả tên nơi đang mở và bộ nút của lịch. Không đủ thì bộ nút xuống một hàng riêng.
fn in_top(s: State) -> bool {
    let letters = match s.place.get() {
        Place::All => 3,
        Place::Today => 7,
        place => s.app.with(|d| d.folder_name(place.folder()).chars().count()),
    };
    fit::top_room(s) >= (880 + 14 * letters) as f64
}

/// Điền ngày, giờ vào thanh Add task rồi đặt con trỏ ở đó.
fn write_on(s: State, day: Day, time: Option<Option<Minute>>) {
    s.draft.update(|d| {
        d.aim(day);
        // Giờ của đếm ngày là giờ nhắc, không phải chỗ trên lịch.
        if let Some(time) = time.filter(|_| d.form != Form::Count) {
            (d.time, d.until) = (time, None);
        }
    });
    s.focus_bar();
}

/// Xem riêng một ngày.
fn see_day(s: State, day: Day) {
    if !s.skip.get_value() {
        scene(Way::In, move || {
            s.day.set(Some(day).filter(|d| *d != s.today()));
            s.span.set(Span::Day);
        });
    }
}

#[component]
pub fn CalendarView() -> impl IntoView {
    let s = State::here();
    let (desk, phone) = (calc(move || !s.phone && showing(s)), calc(move || s.phone && showing(s)));
    view! {
        <Show when=yes!(desk)>
            <Desk />
        </Show>
        <Show when=yes!(phone)>
            <Phone />
        </Show>
    }
}

#[component]
pub fn CalendarTop() -> impl IntoView {
    let s = State::here();
    let on = calc(move || showing(s) && in_top(s));
    view! {
        <Show when=yes!(on)>
            <Nav />
        </Show>
    }
}

#[component]
fn Nav() -> impl IntoView {
    let s = State::here();
    let (now, at) = (today(s), at(s));
    let toward = |later: bool| if later { Way::In } else { Way::Out };
    let go = move |k: i32| move |_| scene(toward(k > 0), move || s.day.set(step(s.span.get_untracked(), at.get_untracked(), now.get_untracked(), k)));
    let home = move |_| scene(toward(now.get_untracked() > at.get_untracked()), move || s.day.set(None));
    let span = move |k: Span| {
        if s.span.get_untracked() != k {
            scene(Way::Swap, move || s.span.set(k));
        }
    };
    view! {
        <CalendarNav span=s.span title=calc(move || title(s.span.get(), at.get(), now.get(), fit::short_nav(s))) off=calc(move || is_off(s.span.get(), at.get(), now.get())) phone=calc(move || fit::short_nav(s))
            on_span=span on_prev=go(-1) on_next=go(1) on_today=home />
    }
}

/// Các dòng của lịch, kèm những gì đang diễn ra trên từng dòng: đang chọn, đang bị kéo, đang đổi cạnh.
fn live(s: State) -> Signal<Vec<CalLine>> {
    let pick = picked(s);
    let past = Memo::new(move |_| s.span.get() != Span::Month);
    let base = s.app.memo(move |d, clock| pick.with(|p| p.lines(d, clock, past.get())));
    calc(move || {
        let (sel, flash, held) = (s.sel.get(), s.flash.get(), s.held.get().filter(|_| s.touch));
        let lifted = s.drag.with(|d| d.as_ref().map(|d| d.id.clone()));
        let pull = s.pull.get();
        let mut list = base.get();
        for t in &mut list {
            let is = |id: &Option<Id>| id.as_ref() == Some(&t.id);
            t.selected = is(&sel) || is(&flash);
            t.lifted = is(&lifted);
            let pulled = pull.as_ref().filter(|p| p.id == t.id && t.movable());
            if pulled.is_some() || (is(&held) && t.movable()) {
                (t.pulled, t.selected) = (true, true);
            }
            if let Some(p) = pulled {
                (t.plan, t.time, t.until) = (p.plan.unwrap_or(t.plan), p.time, p.until);
            }
        }
        list
    })
}

/// Chỗ sắp rơi vào trên lịch ngày: việc đang kéo, hoặc việc đang gõ ở thanh Add task.
fn slot(s: State, at: Memo<Day>, now: Memo<Day>) -> Option<DaySlot> {
    let fresh = |title: String| if title.trim().is_empty() { t!("Task mới").to_owned() } else { title };
    let hour = s.over.with(|o| {
        let mut parts = o.strip_prefix("hour:")?.split(':');
        Some((parts.next()?.parse::<i64>().ok()?, parts.next()?.parse::<i64>().ok()?))
    });
    if let Some(((n, minute), what)) = hour.zip(s.drag.get()) {
        let t = s.task(&what.id);
        let old = t.as_ref().filter(|t| t.plan.is_some_and(|p| p.start == add_days(now.get(), n))).and_then(|t| t.time);
        let effort = t.as_ref().map_or(Effort::Quarter, |t| t.effort);
        let long = t.as_ref().and_then(|t| Some(t.until? - t.time?)).unwrap_or(effort.minutes());
        return Some(DaySlot { from: hour_at(old, what.at, minute), long, title: fresh(t.map(|t| t.title).unwrap_or_default()), top: effort > Effort::Quarter });
    }
    s.draft.with(|d| {
        let from = d.time.filter(|_| s.bar.get() && d.form != Form::Count && d.plan == Some(Plan::on(at.get())))?;
        let effort = d.known_effort().unwrap_or_default();
        let long = d.until.map_or(effort.minutes(), |to| to.saturating_sub(from));
        Some(DaySlot { from, long, title: fresh(d.title.clone()), top: effort > Effort::Quarter })
    })
}

/// Lịch tháng.
#[component]
fn Month(lines: Signal<Vec<CalLine>>) -> impl IntoView {
    let s = State::here();
    let (now, at) = (today(s), at(s));
    let press = move |day: Day| {
        if s.skip.get_value() {
        } else if s.phone {
            s.day.set(Some(day).filter(|d| *d != s.today()));
        } else {
            write_on(s, day, None);
        }
    };
    let more = move |(day, e): (Day, ev::MouseEvent)| {
        let text = format!("{} {}", weekday_name(day), dm(day));
        let rows = lines.with_untracked(|l| {
            let mine = l.iter().filter(|t| t.plan.covers(day)).cloned();
            mine.map(|t| MenuItem { label: if t.due { t.tip } else { t.title }, dot: t.icon.is_empty(), icon: t.icon, hue: t.hue, press: On::from(move |_| s.open(t.id.clone())), ..MenuItem::default() }).collect::<Vec<_>>()
        });
        let items = std::iter::once(MenuItem::head(text.clone())).chain(rows).collect();
        s.menu_at(Anchor::button(&e, false), text, 270.0, items);
    };
    view! {
        <MonthGrid month=at today=now tasks=lines over=s.over phone=s.phone picked=calc(move || s.phone.then(|| at.get()))
            on_day=press
            on_date=move |day: Day| see_day(s, day)
            on_more=more
            on_open=move |id: Id| s.open(id)
            on_grab=move |(id, e): (Id, ev::PointerEvent)| s.grab_task(&id, e)
            on_pull=move |(id, edge, e): (Id, Edge, ev::PointerEvent)| pull(s, &id, edge, e)
            {..} style=if s.phone { "" } else { "height: 100%" } />
    }
}

/// Lịch ngày.
#[component]
fn DayView(lines: Signal<Vec<CalLine>>) -> impl IntoView {
    let s = State::here();
    let (now, at) = (today(s), at(s));
    let press = move |(day, time): (Day, Option<Minute>)| {
        if s.skip.get_value() {
        } else if s.held.get_untracked().is_some() {
            s.held.set(None);
        } else {
            write_on(s, day, Some(time));
        }
    };
    // Sau nửa đêm mà chưa sang ngày mới của người dùng thì giờ trên tường không thuộc trang "hôm nay" nữa.
    let minute = calc(move || s.app.clock.with(|c| (c.wall_day() == c.today()).then(|| c.minute())));
    view! {
        <DayGrid day=at today=now tasks=lines now=minute over=s.over aim=calc(move || slot(s, at, now)) phone=s.phone
            on_hour=press
            on_open=move |id: Id| s.open(id)
            on_toggle=move |id: Id| s.toggle(&id)
            on_grab=move |(id, e): (Id, ev::PointerEvent)| s.grab_task(&id, e)
            on_pull=move |(id, edge, e): (Id, Edge, ev::PointerEvent)| pull(s, &id, edge, e)
            {..} style="height: 100%" />
    }
}

/// Lịch năm.
#[component]
fn Year(lines: Signal<Vec<CalLine>>) -> impl IntoView {
    let s = State::here();
    let (now, at) = (today(s), at(s));
    let year = Memo::new(move |_| at.get().year());
    let log = Memo::new(move |_| lines.with(|l| year_log(year.get(), l)));
    let side = calc(move || !s.phone && fit::calendar_side(s.w.get()));
    let fit = Memo::new(move |_| if s.phone { (2, 0.0) } else { year_fit(s.w.get()) });
    let see_month = move |month: Day| {
        scene(Way::In, move || {
            s.day.set(month_at(month, s.today()));
            s.span.set(Span::Month);
        });
    };
    view! {
        <YearHeat year=year today=now log=log side=side cols=calc(move || fit.get().0) least=calc(move || fit.get().1) phone=s.phone
            on_month=see_month on_day=move |day: Day| see_day(s, day)
            {..} style=if s.phone { "" } else { "height: 100%" } />
    }
}

#[component]
fn Desk() -> impl IntoView {
    let s = State::here();
    let at = at(s);
    let lines = live(s);
    let row = calc(move || !in_top(s));
    let side = calc(move || fit::calendar_side(s.w.get()));
    let is = move |span: Span| calc(move || s.span.get() == span);
    let (day, month, year) = (is(Span::Day), is(Span::Month), is(Span::Year));
    let low = calc(move || match (s.bare.get(), side.get()) {
        (true, _) => 22.0,
        (_, true) => 100.0,
        _ => 146.0,
    });
    let least = calc(move || {
        let first = at.get().with_day(1).unwrap_or(at.get());
        let weeks = match s.span.get() {
            Span::Day => 3.0,
            Span::Year => (year_fit(s.w.get()).1 - 33.0) / 120.0,
            Span::Month => (blitz_core::time::weekday(first) as u32 + blitz_core::time::days_in_month(first.year(), first.month())).div_ceil(7) as f64,
        };
        14.0 + 33.0 + weeks * 120.0 + low.get()
    });
    let wide = calc(move || if side.get() { format!("flex: none; width: {}px", s.w.get() - 284.0) } else { "flex: 1; min-width: 640px".into() });
    let has_side = calc(move || side.get() && !year.get());
    view! {
        <Show when=yes!(row)>
            <div style=move || format!("position: absolute; left: {0}px; right: {0}px; top: 12px; z-index: 1", if fit::short_nav(s) { 10 } else { 22 })>
                <Nav />
            </div>
        </Show>
        <div data-scroll style=move || format!("{SCROLLER}; {}", if row.get() { "top: 66px" } else { "" })>
            <div style=css!("height: 100%; min-height: {}px; box-sizing: border-box; padding: 14px 22px {}px; display: flex; gap: 16px", least, low)>
                <Show when=yes!(month)>
                    <div style=css!("{}; min-width: 600px", wide)>
                        <Month lines=lines />
                    </div>
                </Show>
                <Show when=yes!(day)>
                    <div style=css!("{}; min-width: 0px", wide)>
                        <DayView lines=lines />
                    </div>
                </Show>
                <Show when=yes!(year)>
                    <div style="flex: 1; min-width: 0">
                        <Year lines=lines />
                    </div>
                </Show>
                <Show when=yes!(has_side)>
                    <Noday />
                </Show>
            </div>
        </div>
    }
}

/// Những việc chưa có ngày, để kéo lên lịch.
fn noday(s: State) -> Memo<Vec<TaskLine>> {
    let pick = picked(s);
    s.app.memo(move |d, clock| {
        let today = clock.today();
        pick.with(|p| p.open(d, clock).iter().filter(|t| t.is_todo() && t.plan.is_none()).map(|t| cards::line(d, today, t, &where_of(d, &p.place, t), &p.place)).collect())
    })
}

/// Danh sách gồm nhiều nơi thì mỗi dòng nói việc đó nằm ở đâu.
fn where_of(d: &Data, place: &Place, t: &blitz_core::Task) -> String {
    if place.has_sections() { String::new() } else { d.folder_name(d.folder_of(t)) }
}

fn marked(s: State, rows: Memo<Vec<TaskLine>>) -> Signal<Vec<TaskLine>> {
    calc(move || {
        let (sel, flash) = (s.sel.get(), s.flash.get());
        let lifted = s.drag.with(|d| d.as_ref().map(|d| d.id.clone()));
        let mut rows = rows.get();
        for t in &mut rows {
            let is = |id: &Option<Id>| id.as_ref() == Some(&t.id);
            (t.selected, t.lifted) = (is(&sel) || is(&flash), is(&lifted));
        }
        rows
    })
}

fn empty_text(s: State) -> Signal<String> {
    calc(move || if s.filter.with(|f| f.count() > 0) { t!("Chưa có việc nào khớp") } else { t!(EMPTY) }.to_owned())
}

/// Cột "Chưa có ngày" bên phải lịch.
#[component]
fn Noday() -> impl IntoView {
    let s = State::here();
    let base = noday(s);
    let rows = marked(s, base);
    let count = calc(move || base.with(|l| l.len().to_string()));
    let none = calc(move || base.with(Vec::is_empty));
    let over = calc(move || s.over.with(|o| o == "noday"));
    let high = calc(move || if s.bare.get() { "100%" } else { "calc(100% - 138px)" });
    let open = On::from(move |id: Id| s.open(id));
    let tick = On::from(move |id: Id| s.toggle(&id));
    let grab = On::from(move |(id, e): (Id, ev::PointerEvent)| s.grab_task(&id, e));
    view! {
        <div data-drop="noday" style=css!("flex: 1; min-width: 0; height: {}", high)>
            <SectionCard title=t!("Chưa có ngày") hue="gray" count=count fixed=true fill=true over=over empty=none empty_text=empty_text(s) {..} style="height: 100%">
                <Each list=rows key=|_, t: &TaskLine| t.id.clone() let:t>
                    <div data-task=at!(t.id) style="flex: none">
                        <TaskChip title=sig!(t.title) priority=sig!(t.pr) done=sig!(t.done) selected=sig!(t.selected) lifted=sig!(t.lifted)
                            on_toggle=row_on(tick, t, |t| &t.id) on_open=row_on(open, t, |t| &t.id) on_grab=row_with(grab, t, |t| &t.id) />
                    </div>
                </Each>
            </SectionCard>
        </div>
    }
}

#[component]
fn Phone() -> impl IntoView {
    let s = State::here();
    let lines = live(s);
    let is = move |span: Span| calc(move || s.span.get() == span);
    let (day, month, year) = (is(Span::Day), is(Span::Month), is(Span::Year));
    let low = calc(move || room(s, 110.0));
    let foot = calc(move || fade(s));
    let page = format!("{SCROLLER}; top: 66px");
    let page = StoredValue::new(page);
    view! {
        <div style="position: absolute; left: 12px; right: 12px; top: 10px; z-index: 1">
            <Nav />
        </div>
        <Show when=yes!(month)>
            <div data-scroll style=page.get_value()>
                <div style="min-height: 100%; display: flex; flex-direction: column">
                    <div style=css!("flex: 1; box-sizing: border-box; padding: 0 12px {}px", low)>
                        <Month lines=lines />
                        <DayList lines=lines />
                    </div>
                    <div aria-hidden="true" style=at!(foot) />
                </div>
            </div>
        </Show>
        <Show when=yes!(day)>
            <div style="position: absolute; left: 12px; right: 12px; top: 66px; bottom: 92px">
                <DayView lines=lines />
            </div>
        </Show>
        <Show when=yes!(year)>
            <div data-scroll style=page.get_value()>
                <div style="min-height: 100%; display: flex; flex-direction: column">
                    <div style=css!("flex: 1; box-sizing: border-box; padding: 0 12px {}px", low)>
                        <Year lines=lines />
                    </div>
                    <div aria-hidden="true" style=at!(foot) />
                </div>
            </div>
        </Show>
    }
}

/// Điện thoại: việc của ngày đang chọn, nằm dưới lịch tháng.
#[component]
fn DayList(lines: Signal<Vec<CalLine>>) -> impl IntoView {
    let s = State::here();
    let (now, at) = (today(s), at(s));
    let mine = Memo::new(move |_| lines.with(|l| day_order(l, at.get())));
    let base = s.app.memo(move |d, clock| {
        let today = clock.today();
        let place = s.place.get();
        let time = |t: &CalLine| match (t.time, t.until) {
            _ if t.due => t!("Hạn chót").into(),
            _ if t.long() => fmt::plan(t.plan, today),
            (Some(a), Some(b)) => format!("{} – {}", fmt::time(a), fmt::time(b)),
            (Some(a), None) => fmt::time(a),
            _ => String::new(),
        };
        mine.with(|list| {
            let mut out: Vec<TaskLine> = vec![];
            for t in list {
                let Some(task) = d.tasks.get(&t.id) else { continue };
                // Vừa định làm hôm nay vừa tới hạn hôm nay thì chỉ một dòng.
                if let Some(twin) = out.iter_mut().find(|x| x.id == t.id) {
                    twin.date = if twin.date.is_empty() { time(t) } else { t!("{}, hạn chót", twin.date) };
                    continue;
                }
                out.push(TaskLine { date: time(t), ..cards::line(d, today, task, &where_of(d, &place, task), &place) });
            }
            out
        })
    });
    let rows = marked(s, base);
    let name = calc(move || day_title(at.get(), now.get()));
    let count = calc(move || base.with(|l| l.iter().filter(|t| !t.done && !t.paper()).count().to_string()));
    let none = calc(move || base.with(Vec::is_empty));
    let drop = move || format!("day:{}", days_between(now.get(), at.get()));
    view! {
        <section data-day-list data-drop=drop aria-label=at!(name) style="margin-top: 6px">
            <div style="height: 48px; padding-left: 8px; display: flex; align-items: center; gap: 10px">
                <h2 style="margin: 0; min-width: 0; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                    <span>{txt!(name)}</span>
                </h2>
                <CountBadge n=count />
                <span style="flex: 1" />
                <IconButton icon="plus" label=calc(move || t!("Thêm task {}", name.get())) kind="plain" size=44.0 glyph=24.0 w=3.0 on_press=move |_| write_on(s, at.get_untracked(), None) />
            </div>
            <div role="list" style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 18px; padding: 6px">
                <Rows rows=rows />
                <Show when=yes!(none)>
                    <div style="padding: 12px 10px; color: var(--ink-3)">{t!("Chưa có việc nào")}</div>
                </Show>
            </div>
        </section>
    }
}

#[component]
fn Rows(rows: Signal<Vec<TaskLine>>) -> impl IntoView {
    let s = State::here();
    let open = On::from(move |id: Id| s.open(id));
    let tick = On::from(move |id: Id| s.toggle(&id));
    let grab = On::from(move |(id, e): (Id, ev::PointerEvent)| s.grab_task(&id, e));
    view! {
        <Each list=rows key=|_, t: &TaskLine| t.id.clone() let:t>
            <div data-task=at!(t.id)>
                <TaskItem t=t on_toggle=row_on(tick, t, |t| &t.id) on_open=row_on(open, t, |t| &t.id) on_grab=row_with(grab, t, |t| &t.id) wide=true phone=true effort=true />
            </div>
        </Each>
    }
}

/// Điện thoại: tấm "Chưa có ngày". Đang kéo một việc ra thì tấm này ẩn đi để thấy lịch ở dưới.
#[component]
pub fn NodaySheet() -> impl IntoView {
    let s = State::here();
    let up = calc(move || s.phone && s.noday.get() && s.sel.with(Option::is_none) && showing(s));
    let look = calc(move || if s.drag.with(Option::is_some) { "opacity: 0; pointer-events: none" } else { "" });
    view! {
        <Show when=yes!(up)>
            <div style=at!(look)>
                <Sheet title=t!("Chưa có ngày") pad="0 10px 28px" on_close=move |_| s.noday.set(false)>
                    <NodayRows />
                </Sheet>
            </div>
        </Show>
    }
}

#[component]
fn NodayRows() -> impl IntoView {
    let s = State::here();
    let base = noday(s);
    let none = calc(move || base.with(Vec::is_empty));
    let text = empty_text(s);
    view! {
        <div role="list">
            <Rows rows=marked(s, base) />
            <Show when=yes!(none)>
                <div style="padding: 8px 10px 12px; color: var(--ink-3)">
                    <span>{txt!(text)}</span>
                </div>
            </Show>
        </div>
    }
}
