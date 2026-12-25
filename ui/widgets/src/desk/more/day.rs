//! D8. Vạch của ngày: hôm nay đã đi tới đâu, và việc có giờ nằm ở đoạn nào.

use super::super::pins::{Holder, Tag};
use super::soon::Tools;
use crate::desk::{State, Thing};
use crate::prelude::*;
use blitz_core::fmt;
use blitz_core::glance::{self, bed_on_bar, on_day_bar};
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Day;

/// Bề ngang của vạch, px: 520 trừ lề và viền. Chỉ để tính tên nào còn chỗ đứng.
const ROOM: f64 = 476.0;
/// Trong thanh thì cả widget chỉ rộng 314.
const ROOM_IN_BAR: f64 = 270.0;
/// Một chữ cái của tên rộng chừng này, tên dài nhất chừng này, và hai tên cách nhau ít nhất chừng này.
const LETTER: f64 = 7.4;
const NAME: f64 = 150.0;
const GAP: f64 = 10.0;
/// Việc không rõ dài bao lâu thì dấu của nó vẫn đủ to để thấy, phần trăm.
const SLIM: f64 = 2.4;
/// Zét đứng gần đầu vạch hơn chừng này px thì che mất chữ ở đó, nên chữ nhường chỗ.
const NEAR_END: f64 = 110.0;
/// Đi qua rồi thì mờ bớt, vẫn đọc được.
const PAST: f64 = 0.45;

#[derive(Clone, Debug, Default, PartialEq)]
struct Mark {
    id: Id,
    title: String,
    /// "Gọi quán An, 18:00"
    say: String,
    hue: Word,
    left: f64,
    wide: f64,
    past: bool,
    /// Tên đứng cách đầu vạch bao nhiêu px. `None` khi không còn chỗ.
    name_at: Option<f64>,
}

#[derive(Clone, Default, PartialEq)]
struct Bar {
    now: f64,
    bed: f64,
    start: String,
    time: String,
    hour: String,
    marks: Vec<Mark>,
}

/// "4 giờ sáng". Ngày mới bắt đầu muộn nhất là 12 giờ trưa.
fn start_text(hour: u8) -> String {
    match hour {
        0 => t!("Nửa đêm").into(),
        12 => t!("12 giờ trưa").into(),
        hour => t!("{hour} giờ sáng", hour),
    }
}

/// `room` là bề ngang của vạch, px.
fn bar(d: &Data, clock: &Clock, room: f64) -> Bar {
    let mark = |t: glance::Timed| {
        let left = on_day_bar(clock, t.at).min(100.0 - SLIM);
        let time = fmt::time(Clock { now: t.at, ..*clock }.minute());
        let past = t.done || t.until < clock.now;
        Mark {
            say: format!("{}, {time}", t.title),
            id: t.id,
            title: t.title,
            hue: t.hue.as_str(),
            left,
            wide: (on_day_bar(clock, t.until) - left).max(SLIM),
            past,
            name_at: None,
        }
    };
    let mut marks: Vec<Mark> = glance::timed(d, clock).into_iter().map(mark).collect();
    name(&mut marks, room);
    Bar {
        now: on_day_bar(clock, clock.now),
        bed: bed_on_bar(d, clock),
        start: start_text(clock.day_start),
        time: fmt::time(clock.minute()),
        hour: (clock.minute() / 60).to_string(),
        marks,
    }
}

/// Chọn tên nào được hiện dưới vạch cho khỏi đè nhau: việc sắp tới trước, rồi tới việc vừa qua.
fn name(marks: &mut [Mark], room: f64) {
    let (mut order, past): (Vec<usize>, Vec<usize>) = (0..marks.len()).partition(|i| !marks[*i].past);
    order.extend(past.into_iter().rev());
    let mut taken: Vec<(f64, f64)> = Vec::new();
    for i in order {
        let wide = (marks[i].title.chars().count() as f64 * LETTER).min(NAME);
        let from = (marks[i].left / 100.0 * room).min(room - wide);
        if taken.iter().all(|(a, b)| from + wide + GAP <= *a || *b + GAP <= from) {
            taken.push((from, from + wide));
            marks[i].name_at = Some(from);
        }
    }
}

/// Widget này không dùng `Pinned`, vì thu nhỏ rồi nó vẫn là một cái vạch chứ không thành thẻ chữ.
#[component]
pub fn DayPin() -> impl IntoView {
    let s = State::here();
    let head = s.head(KIND);
    let grab = head.grab;
    let room = if head.float { ROOM } else { ROOM_IN_BAR };
    let day = s.app.memo(move |d, clock| bar(d, clock, room));
    let (now, bed, marks) = (sig!(day.now), sig!(day.bed), sig!(day.marks));
    let say = calc(move || {
        day.with(|b| {
            let (time, start) = (&b.time, &b.start);
            t!("Bây giờ là {time}, ngày bắt đầu lúc {start}", time, start)
        })
    });
    let near = NEAR_END / room * 100.0;
    let (left_free, right_free) = (calc(move || now.get() > near), calc(move || now.get() < 100.0 - near));
    let open = move |m: Signal<Mark>| move |_: ev::MouseEvent| s.open_task(m.with_untracked(|m| m.id.clone()));
    // Tên thì không phải nút, nên nhấn vào đó cũng là cầm cả widget: kéo xong mà thả trên tên thì không mở việc.
    let tap = move |m: Signal<Mark>| {
        move |_: ev::MouseEvent| {
            if !s.moved.get_value() {
                s.open_task(m.with_untracked(|m| m.id.clone()));
            }
        }
    };
    let fade = move |m: Signal<Mark>| calc(move || if m.with(|m| m.past) { PAST } else { 1.0 });
    let full = move || {
        view! {
            <section data-widget=KIND.label() on:pointerdown=fire!(grab) style="position: relative; width: 100%; box-sizing: border-box; padding: 10px 20px 13px; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 22px; cursor: grab; touch-action: none">
                <Tools kind=KIND />
                <div style="position: relative; height: 52px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">
                    <Show when=yes!(left_free)>
                        <span style="position: absolute; left: 0; bottom: 6px">
                            <span>{txt!(day.start)}</span>
                        </span>
                    </Show>
                    <Show when=yes!(right_free)>
                        <span style="position: absolute; right: 0; bottom: 6px">
                            <span>{t!("Ngủ thôi")}</span>
                        </span>
                    </Show>
                    <span style=css!("position: absolute; left: clamp(23px, {}%, calc(100% - 23px)); bottom: -5px; margin-left: -23px; pointer-events: none; transition: left 1s ease", now)>
                        <Zet size=46.0 hands=false />
                    </span>
                </div>
                <div style="position: relative; height: 26px">
                    <div role="img" aria-label=at!(say) style="position: relative; height: 26px; box-sizing: border-box; border: 2px solid var(--line-2); border-radius: 13px; background: var(--paper); overflow: hidden">
                        <span data-hue="yellow" style=css!("position: absolute; left: 0; top: 0; bottom: 0; width: {}%; background: var(--light); border-right: 4px solid var(--edge); box-sizing: border-box; transition: width 1s ease", now) />
                        <span data-hue="grape" style=css!("position: absolute; left: {}%; right: 0; top: 0; bottom: 0; background: var(--light)", bed) />
                    </div>
                    <Each list=marks key=|_, m| m.id.clone() let:m>
                        {
                        let fade = fade(m);
                        view! {
                        <button type="button" data-hue=at!(m.hue) on:click=open(m) aria-label=at!(m.say) title=at!(m.say) style=css!("position: absolute; left: {}%; top: -5px; width: {}%; min-width: 14px; height: 36px; padding: 11px 0; border: 0; background: transparent; cursor: pointer; opacity: {}; transition: opacity .6s ease", m.left, m.wide, fade)>
                            <span style="display: block; height: 14px; border-radius: 5px; background: var(--edge)" />
                        </button>
                        }
                        }
                    </Each>
                </div>
                // Tên chỉ để đọc và bấm cho dễ. Trình đọc màn hình đã nghe tên ở dấu bên trên.
                <div aria-hidden="true" style="position: relative; height: 24px; margin-top: 6px; overflow: hidden">
                    <Each list=marks key=|_, m| m.id.clone() let:m>
                        {
                        let (fade, named) = (fade(m), calc(move || m.with(|m| m.name_at.is_some())));
                        view! {
                        <Show when=yes!(named)>
                            <span on:click=tap(m) style=css!("position: absolute; left: {}px; top: 0; max-width: 150px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font: 800 14px/20px Nunito, sans-serif; color: var(--ink); cursor: pointer; opacity: {}; transition: opacity .6s ease", m.name_at, fade)>
                                <span>{txt!(m.title)}</span>
                            </span>
                        </Show>
                        }
                        }
                    </Each>
                </div>
            </section>
        }
    };
    if !head.float {
        return full().into_any();
    }

    let seat = Memo::new(move |_| s.pin(KIND, 1));
    let here = calc(move || seat.with(Option::is_some));
    let small = Memo::new(move |_| s.widget(KIND).fold);
    let big = calc(move || !small.get());
    Effect::new(move |_| {
        here.track();
        small.track();
        untrack(|| s.redraw());
    });
    let tag = calc(move || {
        let (icon, hue) = KIND.look();
        Tag { icon, hue: hue.as_str(), text: day.with(|b| b.hour.clone()), ring: Some(now.get()), say: say.get() }
    });
    let open_label = calc(move || t!("{}, bấm để mở ra", say.get()));
    view! {
        <Show when=yes!(here)>
            <Holder thing=Thing::Widget(KIND) seat=seat tag=tag>
                <Show when=yes!(small)>
                    <button type="button" data-grab on:click=move |_| s.fold(KIND, false) on:pointerdown=fire!(grab) aria-label=at!(open_label) title=at!(say) style="width: 100%; padding: 8px 0; border: 0; background: transparent; display: block; cursor: pointer; touch-action: none">
                        <span style="position: relative; display: block; height: 16px; box-sizing: border-box; border: 2px solid var(--line-2); border-radius: 8px; background: var(--paper); overflow: hidden">
                            <span data-hue="yellow" style=css!("position: absolute; left: 0; top: 0; bottom: 0; width: {}%; background: var(--face); border-right: 4px solid var(--edge); box-sizing: border-box; transition: width 1s ease", now) />
                            <span data-hue="grape" style=css!("position: absolute; left: {}%; right: 0; top: 0; bottom: 0; background: var(--light)", bed) />
                        </span>
                    </button>
                </Show>
                <Show when=yes!(big)>
                    {full()}
                </Show>
            </Holder>
        </Show>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(title: &str, left: f64, past: bool) -> Mark {
        Mark { title: title.into(), left, past, ..Mark::default() }
    }

    fn named_in(room: f64, mut marks: Vec<Mark>) -> Vec<bool> {
        name(&mut marks, room);
        marks.iter().map(|m| m.name_at.is_some()).collect()
    }

    fn named(marks: Vec<Mark>) -> Vec<bool> {
        named_in(ROOM, marks)
    }

    #[test]
    fn names_never_cover_each_other() {
        assert_eq!(named(vec![mark("Gọi quán An", 51.0, false), mark("Tập gym", 71.0, false)]), [true, true]);
        assert_eq!(named(vec![mark("Gọi quán An", 51.0, false), mark("Tập gym", 60.0, false)]), [true, false]);
        // Trong thanh vạch ngắn hơn nên ít tên có chỗ hơn.
        assert_eq!(named_in(ROOM_IN_BAR, vec![mark("Gọi quán An", 51.0, false), mark("Tập gym", 71.0, false)]), [true, false]);
    }

    #[test]
    fn what_is_ahead_is_named_before_what_is_past() {
        assert_eq!(named(vec![mark("Họp sáng", 40.0, true), mark("Gọi quán An", 45.0, false)]), [false, true]);
    }

    #[test]
    fn a_name_near_the_end_stays_on_the_bar() {
        let mut marks = [mark("Uống thuốc trước khi ngủ", 97.0, false)];
        name(&mut marks, ROOM);
        assert_eq!(marks[0].name_at, Some(ROOM - NAME));
    }
}
