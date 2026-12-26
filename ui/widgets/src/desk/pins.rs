//! Widget và ghi chú đã ghim ra desktop.

use super::isle::{HouseMini, PetGame};
use super::place::{self, Tools};
use super::pomo::{Host, Panel, PomoPanel};
use super::rows::note_height;
use super::state::{State, Thing};
use super::tuck::{Seat, Tab};
use super::{Feed, widget};
use crate::prelude::*;
use blitz_core::model::Habit;
use blitz_core::wire::{Size, WidgetKind};
use blitz_core::{Task, fmt, habits};

/// Dòng cho widget Hôm nay.
pub fn today_rows(s: State, tasks: Memo<Vec<Task>>) -> Signal<Vec<Row>> {
    let row = move |t: Task| {
        let (id, open) = (t.id.clone(), t.id.clone());
        Row {
            title: t.title,
            pr: t.priority.as_str(),
            time: t.time.map(fmt::time).unwrap_or_default(),
            done: t.done_at.is_some(),
            tick: On::from(move |_| s.flip(&id)),
            open: On::from(move |_| s.open_task(open.clone())),
            id: t.id,
        }
    };
    calc(move || tasks.get().into_iter().map(row).collect())
}

/// Bong bóng cho widget Habit hôm nay.
pub fn habit_dots(s: State, list: Memo<Vec<(Habit, u32)>>) -> Signal<Vec<Dot>> {
    let dot = move |(h, times): (Habit, u32)| {
        let done = times >= h.per_day();
        let today = s.app.now().today();
        let last = |d: &Data| habits::presses(d, &h.id).filter(|c| c.day == today).max_by_key(|c| c.at).map(|c| c.id.clone());
        let burst = if done { s.app.peek(last).unwrap_or_default() } else { String::new() };
        let (hold, press) = (h.id.clone(), h.id.clone());
        Dot {
            title: h.name.clone(),
            icon: h.icon.clone(),
            hue: h.hue.as_str(),
            done,
            times: times.into(),
            goal: h.per_day().into(),
            burst,
            on_hold: On::from(move |()| s.press(&hold)),
            on_press: On::from(move |_| s.unpress(&press)),
            id: h.id,
        }
    };
    calc(move || list.get().into_iter().map(dot).collect())
}

/// Tên việc của lượt đang chạy hoặc sắp chạy.
pub fn pomo_task(s: State, f: Feed) -> Memo<String> {
    s.app.memo(move |d, _| {
        let now = f.pomo.get();
        if now.mode == "rest" {
            return t!("Nghỉ tay một chút").into();
        }
        f.tasks.track();
        s.aim.track();
        let id = if now.mode == "idle" { s.next_task() } else { now.task };
        id.and_then(|id| d.tasks.get(&id)).map_or_else(|| t!("Không gắn task").into(), |t| t.title.clone())
    })
}

/// Chữ trên cái tai: điều duy nhất cần biết khi widget đang nép.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Tag {
    pub icon: &'static str,
    pub hue: Word,
    pub text: String,
    /// Vòng tiến độ quanh chữ, phần trăm đã đi.
    pub ring: Option<f64>,
    pub say: String,
}

/// Khung của một thứ đang ghim. Khối bên trong luôn là một khối DOM duy nhất dù đứng tự do, đang nép hay đang được kéo,
/// để chữ đang gõ và chỗ đang cuộn không mất.
#[component]
pub(super) fn Holder(thing: Thing, #[prop(into)] seat: Signal<Option<Seat>>, #[prop(into)] tag: Signal<Tag>, children: Children) -> impl IntoView {
    let s = State::here();
    let key = match &thing {
        Thing::Widget(kind) => kind.as_str().to_owned(),
        Thing::Note(id) => id.clone(),
    };
    let pin = matches!(thing, Thing::Widget(_)).then(|| key.clone());
    let thing = StoredValue::new(thing);
    let with = move |f: fn(State, &Thing)| {
        thing.try_with_value(|t| f(s, t));
    };
    let of = move |f: fn(&Seat) -> bool| calc(move || seat.with(|s| s.as_ref().is_some_and(f)));
    let (live, out) = (of(|s| s.live), of(|s| s.out));
    let frame = calc(move || seat.with(|s| s.as_ref().map(|s| s.frame.clone()).unwrap_or_default()));
    let body = calc(move || seat.with(|s| s.as_ref().map(|s| format!("transform: {}; {}", s.hide, s.body)).unwrap_or_default()));
    let tab = Memo::new(move |_| seat.with(|s| s.as_ref().and_then(|s| s.tab.clone())));
    let has_tab = calc(move || tab.with(Option::is_some));
    let of_tab = move |f: fn(&Tab) -> String| calc(move || tab.with(|t| t.as_ref().map(f).unwrap_or_default()));
    let (tab_frame, tab_body) = (of_tab(|t| t.frame.clone()), of_tab(|t| t.body.clone()));
    let edge = calc(move || tab.with(|t| t.as_ref().map_or("right", |t| t.edge)));
    let (lit, tab_live) = (calc(move || tab.with(|t| t.as_ref().is_some_and(|t| t.lit))), calc(move || tab.with(|t| t.as_ref().is_some_and(|t| t.live))));
    let ring = calc(move || tag.with(|t| t.ring.is_some()));
    let value = calc(move || tag.with(|t| t.ring.unwrap_or_default()));
    view! {
        <div class:hit=live data-pin=pin data-out=move || out.get().then_some("") style=frame>
            <div style=body>
                {children()}
            </div>
        </div>
        <Show when=yes!(has_tab)>
            <div class:hit=tab_live data-tab=key.clone() style=tab_frame>
                <div style=tab_body>
                    <EdgeTab edge=edge hue=sig!(tag.hue) icon=calc(move || tag.with(|t| t.icon.to_owned())) text=sig!(tag.text) ring=ring value=value lit=lit say=sig!(tag.say)
                        on_press=move |_| with(State::press_tab) on_hover=On::from(move |_: ev::PointerEvent| with(State::hover_tab))
                        on_leave=On::from(move |_: ev::PointerEvent| s.stop("hover"))
                        on_grab=On::from(move |e: ev::PointerEvent| { thing.try_with_value(|t| s.lift_tab(t.clone(), e)); }) />
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn Pins() -> impl IntoView {
    let (s, f) = (State::here(), Feed::here());
    let today = Memo::new(move |_| s.pin(WidgetKind::Today, 1));
    let habit = Memo::new(move |_| s.pin(WidgetKind::Habit, 1));
    let rows = Memo::new(move |_| {
        let w = s.widget(WidgetKind::Habit);
        if w.on && w.desk && w.at.is_none() { f.habits.with(Vec::len).div_ceil(4) } else { 1 }
    });
    let pomo = Memo::new(move |_| s.pin(WidgetKind::Pomo, rows.get()));
    let isle = Memo::new(move |_| s.pin(WidgetKind::Isle, 1));
    let grab = move |kind: WidgetKind| move |e: ev::PointerEvent| s.lift(Thing::Widget(kind), false, e);
    let off = move |kind: WidgetKind| move |_: ev::MouseEvent| s.unpin(kind);
    // Mỗi việc cao ít nhất 44 px, tên dài thì hai dòng.
    let tall = calc(move || {
        let room = today.with(|t| t.as_ref().map_or(s.stage.get().h() - 28.0, |t| t.room)) - place::TODAY.0;
        if f.tasks.with(Vec::len) as f64 * 64.0 > room { room.max(place::TODAY.1) } else { 0.0 }
    });
    let p = f.pomo;
    let (mode, on) = (sig!(p.mode), sig!(p.on));
    let name = pomo_task(s, f);
    let opened = move |panel: Panel| calc(move || s.panel.get() == Some((Host::Pin, panel)));
    let (picking, more) = (opened(Panel::Tasks), opened(Panel::More));
    let room = calc(move || pomo.with(|t| t.as_ref().map_or(0.0, |t| t.room)));

    let today_tag = calc(move || match f.tasks.with(|l| l.iter().filter(|t| t.done_at.is_none()).count()) {
        0 => Tag { icon: "check", hue: "yellow", say: t!("Hôm nay, xong hết rồi").into(), ..Tag::default() },
        n => Tag { icon: "sun", hue: "yellow", text: n.to_string(), say: t!("Hôm nay, còn {n} việc", n), ring: None },
    });
    let habit_tag = calc(move || match f.habits.with(|l| (l.iter().filter(|(h, times)| *times >= h.per_day()).count(), l.len())) {
        (_, 0) => Tag { icon: "flame", hue: "coral", say: t!("Habit hôm nay").into(), ..Tag::default() },
        (done, all) => Tag { icon: "flame", hue: "coral", text: format!("{done}/{all}"), say: t!("Habit hôm nay, đã làm {done} trên {all}", done, all), ring: None },
    });
    let pomo_tag = calc(move || {
        let p = p.get();
        let (icon, hue, what) = if p.mode == "rest" { ("coffee", "mint", t!("đang nghỉ")) } else { ("timer", "pink", t!("đang làm")) };
        match (p.mode, p.on) {
            ("idle", _) => Tag { icon, hue, say: "Pomodoro".into(), ..Tag::default() },
            (_, on) => Tag {
                icon: if on { icon } else { "pause" },
                hue,
                text: p.minutes.to_string(),
                ring: Some(p.value),
                say: t!("Pomodoro, {}, còn {} phút", if on { what } else { t!("tạm dừng") }, p.minutes),
            },
        }
    });
    let (has_today, has_habit, has_pomo) =
        (calc(move || today.with(Option::is_some)), calc(move || habit.with(Option::is_some)), calc(move || pomo.with(Option::is_some)));
    let has_isle = calc(move || isle.with(Option::is_some));
    let isle_small = Memo::new(move |_| s.widget(WidgetKind::Isle).fold);
    let isle_big = calc(move || !isle_small.get());
    // Thu nhỏ hay mở ra thì vùng nhận chuột phải đo lại.
    Effect::new(move |_| {
        isle_small.track();
        untrack(|| s.redraw());
    });
    let isle_tag = calc(|| Tag { icon: "tree-palm", hue: "mint", say: t!("Đảo nhỏ").into(), ..Tag::default() });
    view! {
        <Show when=yes!(has_today)>
            <Holder thing=Thing::Widget(WidgetKind::Today) seat=today tag=today_tag>
                <TodayWidget tasks=today_rows(s, f.tasks) float=true tall=tall value=s.text2 on_text=On::from(move |t| s.text2.set(t))
                    on_key=move |e| s.add(s.text2, e) on_pin=off(WidgetKind::Today) on_grab=grab(WidgetKind::Today) />
            </Holder>
        </Show>
        <Show when=yes!(has_habit)>
            <Holder thing=Thing::Widget(WidgetKind::Habit) seat=habit tag=habit_tag>
                <HabitWidget habits=habit_dots(s, f.habits) float=true on_pin=off(WidgetKind::Habit) on_grab=grab(WidgetKind::Habit) />
            </Holder>
        </Show>
        <Show when=yes!(has_pomo)>
            <Holder thing=Thing::Widget(WidgetKind::Pomo) seat=pomo tag=pomo_tag>
                <PomoMini mode=mode on=on clock=sig!(p.clock) value=sig!(p.value) task=name picking=picking more=more
                    on_play=move |_| s.play() on_task=move |_| s.toggle_panel(Host::Pin, Panel::Tasks) on_more=move |_| s.toggle_panel(Host::Pin, Panel::More)
                    on_pin=off(WidgetKind::Pomo) on_grab=grab(WidgetKind::Pomo)>
                    <PomoPanel host=Host::Pin room=room />
                </PomoMini>
            </Holder>
        </Show>
        <Show when=yes!(has_isle)>
            <Holder thing=Thing::Widget(WidgetKind::Isle) seat=isle tag=isle_tag>
                <Show when=yes!(isle_small)>
                    <HouseMini on_press=move |_: ev::MouseEvent| s.fold(WidgetKind::Isle, false) on_grab=grab(WidgetKind::Isle) />
                </Show>
                <Show when=yes!(isle_big)>
                    <PetGame wide=true on_pin=off(WidgetKind::Isle) on_fold=move |_: ev::MouseEvent| s.fold(WidgetKind::Isle, true) on_grab=grab(WidgetKind::Isle) />
                </Show>
            </Holder>
        </Show>
    }
}

#[derive(Clone, PartialEq)]
struct Note {
    id: Id,
    text: String,
    hue: Word,
    tilt: f64,
    font: f64,
    width: f64,
    height: f64,
    /// Đã được kéo đổi cỡ.
    fixed: bool,
    /// Task mà ghi chú này đã thành, và nơi task đó nằm.
    task: Option<Id>,
    place: String,
    done: bool,
    picked: bool,
    tools: Tools,
    /// Đang nép vào mép thì không đổi cỡ được: góc của nó còn chạy theo cái tai.
    can_size: bool,
    seat: Seat,
    tag: Tag,
}

#[component]
pub fn Notes() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.widget(WidgetKind::Note).on);
    let list = Memo::new(move |_| {
        let font = match s.widget(WidgetKind::Note).options.size {
            Size::Small => 15.0,
            Size::Medium => 18.0,
            Size::Large => 22.0,
        };
        let typing = s.typing.get();
        let one = |d: &Data, n: &blitz_core::Sticky| {
            let task = n.task.as_ref().and_then(|t| d.tasks.get(t)).filter(|t| t.trashed.is_none());
            let text = typing.as_ref().filter(|(of, _)| *of == n.id).map_or(&n.text, |(_, text)| text).clone();
            let dragged = s.carry.with(|c| c.as_ref().is_some_and(|c| c.thing == Thing::Note(n.id.clone())));
            let size = s.note_size(&n.id);
            let (width, height) = size.unwrap_or_else(|| (place::NOTE, note_height(&text, task.is_some(), font)));
            let seat = s.pin_note(&n.id, height)?;
            let what = if text.trim().is_empty() { t!("trống") } else { text.trim() };
            Some(Note {
                hue: n.hue.as_str(),
                tilt: n.tilt,
                font,
                width,
                height,
                fixed: size.is_some(),
                place: task.map(|t| d.place_name(t)).unwrap_or_default(),
                done: task.is_some_and(|t| t.done_at.is_some()),
                task: task.map(|t| t.id.clone()),
                picked: !dragged && s.picked.with(|p| p.as_ref() == Some(&n.id)),
                tools: s.stage.get().tools(seat.corner, width),
                can_size: seat.tab.is_none(),
                seat,
                tag: Tag { icon: "sticky-note", hue: n.hue.as_str(), say: t!("Ghi chú: {what}", what), ..Tag::default() },
                text,
                id: n.id.clone(),
            })
        };
        if !on.get() {
            return Vec::new();
        }
        s.app.with(|d| d.live_stickies().into_iter().filter_map(|n| one(d, n)).collect::<Vec<_>>())
    });
    view! {
        <Each list=list key=|_, n| n.id.clone() let:n>
            {
                let id = StoredValue::new(n.with_untracked(|n| n.id.clone()));
                let with = move |f: fn(State, &str)| move |_: ev::MouseEvent| {
                    id.try_with_value(|id| f(s, id));
                };
                let input = NodeRef::<html::Textarea>::new();
                Effect::new(move |_| {
                    if let Some(el) = input.get().filter(|_| s.fresh.get_value() == Some(id.get_value())) {
                        s.fresh.set_value(None);
                        super::focus(&el);
                    }
                });
                let tick = move |_: ev::MouseEvent| {
                    if let Some(task) = n.with_untracked(|n| n.task.clone()) {
                        s.flip(&task);
                    }
                };
                view! {
                    <Holder thing=Thing::Note(id.get_value()) seat=calc(move || n.with(|n| Some(n.seat.clone()))) tag=sig!(n.tag)>
                        <NotePin id=sig!(n.id) text=sig!(n.text) hue=sig!(n.hue) width=sig!(n.width) height=sig!(n.height) fixed=sig!(n.fixed) tilt=sig!(n.tilt) font=sig!(n.font)
                            place=sig!(n.place) done=sig!(n.done) picked=sig!(n.picked) under=sig!(n.tools.under) back=sig!(n.tools.back) low=sig!(n.tools.low)
                            can_size=sig!(n.can_size) input_ref=input
                            on_pick=move |_| { id.try_with_value(|id| s.pick_note(id)); }
                            on_hue=On::from(move |hue| { id.try_with_value(|id| s.paint(id, hue)); })
                            on_text=On::from(move |text| { id.try_with_value(|id| s.write(id, text)); })
                            on_grab=move |e| { id.try_with_value(|id| s.lift(Thing::Note(id.clone()), false, e)); }
                            on_size=move |e| { id.try_with_value(|id| s.stretch(id, e)); }
                            on_make=with(State::make_task) on_stow=with(State::stow_note) on_remove=with(State::drop_note) on_tick=tick />
                    </Holder>
                }
            }
        </Each>
    }
}

/// Ghi chú còn trong thanh: chưa được dán ở đâu cả.
pub fn stowed(s: State) -> Signal<Vec<Stowed>> {
    let list = Memo::new(move |_| {
        let pins = s.app.local.with(|l| l.pins.clone());
        let carried = s.carry.with(|c| c.as_ref().map(|c| c.thing.clone()));
        s.app.with(|d| {
            let inside = |n: &&blitz_core::Sticky| !pins.contains_key(&n.id) && carried != Some(Thing::Note(n.id.clone()));
            d.live_stickies().into_iter().filter(inside).cloned().collect::<Vec<_>>()
        })
    });
    calc(move || {
        let one = |n: blitz_core::Sticky| {
            let (press, grab) = (n.id.clone(), n.id.clone());
            Stowed {
                hue: n.hue.as_str(),
                text: if n.text.trim().is_empty() { t!("Ghi chú trống").into() } else { n.text },
                tilt: n.tilt,
                press: On::from(move |_| s.stick(&press)),
                grab: On::from(move |e| s.lift(Thing::Note(grab.clone()), true, e)),
                id: n.id,
            }
        };
        list.get().into_iter().map(one).collect()
    })
}

/// Widget này đang ghim ngoài desktop không. Vừa nhấc khỏi thanh thì coi như đã ghim, để nút ghim sáng lên ngay trong lúc
/// kéo.
pub fn is_pinned(s: State, kind: WidgetKind) -> Signal<bool> {
    calc(move || s.widget(kind).desk || s.carry.with(|c| c.as_ref().is_some_and(|c| c.thing == Thing::Widget(kind))))
}

/// Widget này có mặt trong thanh không.
pub fn in_bar(s: State, kind: WidgetKind) -> Signal<bool> {
    calc(move || s.app.local.with(|l| widget(l, kind)).on && s.widget(kind).bar)
}
