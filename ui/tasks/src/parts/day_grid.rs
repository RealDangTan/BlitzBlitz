//! Từ DayGrid.dc.html của bản vẽ.
use super::cal::{Block, sides, whole_day};
use crate::prelude::*;
use blitz_core::fmt::time;
use blitz_core::time::days_between;
use wasm_bindgen::JsCast;

/// Một giờ cao bao nhiêu px.
const SIZE: f64 = 64.0;

/// Các số đo khác nhau giữa máy tính và điện thoại.
#[derive(Clone, Copy)]
struct Look {
    gut: i32,
    gap: i32,
    rim: i32,
    lane: i32,
    hour_w: i32,
    now_x: i32,
    now_w: i32,
    all_min: i32,
    lowest: i32,
    all_most: i32,
    bar_h: f64,
    bar_gap: i32,
}

const PHONE: Look = Look { gut: 54, gap: 2, rim: 8, lane: 58, hour_w: 47, now_x: 3, now_w: 48, all_min: 126, lowest: 0, all_most: 136, bar_h: 36.0, bar_gap: 4 };
const DESK: Look = Look { gut: 66, gap: 8, rim: 12, lane: 70, hour_w: 58, now_x: 8, now_w: 54, all_min: 186, lowest: 380, all_most: 100, bar_h: 25.0, bar_gap: 5 };

/// Khung chỗ sắp rơi vào: việc đang kéo, hoặc việc đang gõ trên thanh Add task.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DaySlot {
    pub from: Minute,
    pub long: Minute,
    pub title: String,
    /// Chữ nằm ở đầu khung thay vì chính giữa, khi khung cao.
    pub top: bool,
}

/// Hình của một việc trên khung giờ.
#[derive(Clone, PartialEq)]
struct Shape {
    line: CalLine,
    meta: String,
    say: String,
    tick: f64,
    place: String,
    look: String,
    flow: &'static str,
    clip: String,
}

impl Shape {
    fn of(b: &Block, phone: bool) -> Shape {
        let t = &b.line;
        let h = (y(b.long.min(1440 - b.from)) - 2.0).max(26.0);
        let big = h > 50.0;
        let from = time(b.from as Minute);
        let when = match t.until {
            Some(to) => format!("{from} – {}", time(to)),
            None => format!("{from}, {}", t.effort.label()),
        };
        let (col, of) = (b.col as f64, b.of as f64);
        let shift = if b.col > 0 { 3 } else { 0 };
        let cut = match b.of {
            1 => 0,
            of if b.col > 0 && b.col < of - 1 => 6,
            _ => 3,
        };
        let ring = if t.selected { "; outline: 3px solid var(--blue); outline-offset: -2px" } else { "" };
        Shape {
            say: format!("{}, {when}", t.title),
            meta: if b.of > 1 && (!big || phone) { from } else { when },
            tick: if big { 20.0 } else { 18.0 },
            place: format!("left: calc({}% + {shift}px); width: calc({}% - {cut}px); top: {}px; height: {h}px", 100.0 * col / of, 100.0 / of, y(b.from) + 1.0),
            look: format!("{}{ring}", if big { "align-items: flex-start; padding: 8px 10px" } else { "align-items: center; padding: 0 9px" }),
            flow: if big { "flex-direction: column; gap: 1px" } else { "align-items: center; gap: 10px" },
            clip: if big {
                let lines = if h > 90.0 { 3 } else { 1 };
                format!("font-size: 15px; line-height: 20px; overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: {lines}")
            } else {
                "font-size: 14px; line-height: 18px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap".into()
            },
            line: b.line.clone(),
        }
    }
}

fn y(minute: i64) -> f64 {
    minute as f64 / 60.0 * SIZE
}

fn target(e: &web_sys::Event) -> Option<web_sys::Element> {
    e.target()?.dyn_into().ok()
}

/// Nửa tiếng nằm dưới con trỏ, tính bằng phút trong ngày.
fn half(e: &web_sys::Event) -> Option<i64> {
    let drop = target(e)?.closest("[data-drop]").ok()??.get_attribute("data-drop")?;
    let m: i64 = drop.split(':').nth(2)?.parse().ok()?;
    Some(m - m % 30)
}

#[component]
pub fn DayGrid(
    #[prop(into)] day: Signal<Day>,
    #[prop(into)] today: Signal<Day>,
    /// Việc của mọi ngày, kể cả việc đã xong.
    #[prop(into)]
    tasks: Signal<Vec<CalLine>>,
    /// Vạch giờ hiện tại, chỉ hiện khi đang xem hôm nay.
    #[prop(into, optional)]
    now: Signal<Option<Minute>>,
    #[prop(into, default = "100%".into())] high: Signal<String>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Chỗ thả đang ở dưới tay, đúng chữ trong `data-drop`.
    #[prop(into, optional)]
    over: Signal<String>,
    #[prop(into, optional)] aim: Signal<Option<DaySlot>>,
    /// Bấm vào khung giờ. Không có giờ là bấm hàng "Cả ngày".
    #[prop(into, optional)]
    on_hour: On<(Day, Option<Minute>)>,
    #[prop(into, optional)] on_open: On<Id>,
    #[prop(into, optional)] on_toggle: On<Id>,
    #[prop(into, optional)] on_grab: On<(Id, ev::PointerEvent)>,
    #[prop(into, optional)] on_pull: On<(Id, Edge, ev::PointerEvent)>,
) -> impl IntoView {
    let look = calc(move || if phone.get() { PHONE } else { DESK });
    let edge = move |b: Signal<Shape>, edge: Edge| move |e: ev::PointerEvent| on_pull.call((b.with_untracked(|b| b.line.id.clone()), edge, e));
    let tall = Signal::stored(24.0 * SIZE + 12.0);
    let n = Memo::new(move |_| days_between(today.get(), day.get()));
    let bars = Memo::new(move |_| tasks.with(|t| whole_day(t, day.get())));
    let set = Memo::new(move |_| tasks.with(|t| sides(t, day.get(), 26.0 / SIZE * 60.0)));
    let blocks = Memo::new(move |_| set.with(|set| set.iter().map(|b| Shape::of(b, phone.get())).collect::<Vec<_>>()));
    let hours = calc(move || (0..24_i64).map(|h| (h, n.get())).collect::<Vec<_>>());
    let hot = RwSignal::new(None::<i64>);
    let press = move |h: i64| {
        move |e: ev::MouseEvent| {
            let m = if e.detail() > 0 { half(&e) } else { None };
            hot.set(None);
            on_hour.call((day.get_untracked(), Some(m.unwrap_or(h * 60) as Minute)));
        }
    };
    let track = move |e: ev::PointerEvent| {
        if phone.get_untracked() {
            return;
        }
        let on_task = target(&e).is_some_and(|t| t.closest("[data-task]").ok().flatten().is_some());
        let now = if !over.with_untracked(String::is_empty) || on_task { None } else { half(&e) };
        if now != hot.get_untracked() {
            hot.set(now);
        }
    };
    let leave = move |_: ev::PointerEvent| hot.set(None);
    let hint = calc(move || hot.get().filter(|_| aim.with(Option::is_none) && over.with(String::is_empty)));
    let hint_y = calc(move || y(hint.get().unwrap_or_default()) + 3.0);
    let hint_h = Signal::stored(SIZE / 2.0 - 4.0);
    let hint_text = calc(move || time(hint.get().unwrap_or_default() as Minute));
    let slot_y = calc(move || aim.with(|s| s.as_ref().map_or(0.0, |s| y(s.from as i64) + 1.0)));
    let slot_h = calc(move || aim.with(|s| s.as_ref().map_or(0.0, |s| (y((s.long as i64).min(1440 - s.from as i64)) - 2.0).max(26.0))));
    let slot_lay = calc(move || if aim.with(|s| s.as_ref().is_some_and(|s| s.top)) { "flex-start" } else { "center" });
    let slot_time = calc(move || aim.with(|s| s.as_ref().map(|s| time(s.from))));
    let slot_title = calc(move || aim.with(|s| s.as_ref().map(|s| s.title.clone())));
    let line = calc(move || now.get().filter(|_| n.get() == 0));
    let line_y = calc(move || y(line.get().unwrap_or_default() as i64));
    let line_text = calc(move || line.get().map(time));
    let drop_all = calc(move || format!("hour:{}:all", n.get()));
    let all_look = calc(move || if over.get() == drop_all.get() { "background: var(--pick); box-shadow: inset 0 0 0 4px var(--blue); border-radius: 18px 18px 0 0" } else { "" });
    let all_say = t!("Thêm task cả ngày");
    let add_all = move |_| on_hour.call((day.get_untracked(), None));
    let open = move |b: Signal<Shape>| move |_: ev::MouseEvent| on_open.call(b.with_untracked(|b| b.line.id.clone()));
    // Việc đã xong và mốc hạn thì đứng yên.
    let grab_on = move |t: Signal<CalLine>| move |e: ev::PointerEvent| {
        if let Some(id) = t.with_untracked(|t| t.movable().then(|| t.id.clone())) {
            on_grab.call((id, e));
        }
    };

    // Mở ra là thấy ngay giờ làm việc; có việc sớm hơn thì lùi lên chỗ việc đó.
    let box_ = NodeRef::<html::Div>::new();
    box_.on_load(move |el| {
        let early = set.with_untracked(|s| s.first().map_or(480, |b| b.from.min(480)));
        request_animation_frame(move || el.set_scroll_top((y(early) - 14.0) as i32));
    });
    view! {
        <div>
            <div style=css!("width: 100%; height: {}; min-height: {}px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 20px; overflow: hidden; display: flex; flex-direction: column", high, look.lowest)>
                <div data-drop=at!(drop_all) style=css!("position: relative; flex: none; min-height: 43px; border-bottom: 2px solid var(--line); display: flex; {}", all_look)>
                    <button type="button" data-cover aria-label=all_say on:click=add_all style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; background: transparent; cursor: pointer" />
                    <span style=css!("flex: none; width: {}px; padding: 12px {}px 0 0; box-sizing: border-box; text-align: right; font-size: 13px; line-height: 18px; font-weight: 800; color: var(--ink-3); pointer-events: none", look.gut, look.gap)>
                        {t!("Cả ngày")}
                    </span>
                    <div style=css!("position: relative; flex: 1; min-width: 0; max-height: {}px; box-sizing: border-box; padding: 7px {}px 7px 4px; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--dash) transparent; display: grid; grid-template-columns: repeat(auto-fill, minmax({}px, 1fr)); grid-auto-rows: {}px; gap: {}px 6px; pointer-events: none", look.all_most, look.rim, look.all_min, look.bar_h, look.bar_gap)>
                        <Each list=bars key=|_, b| b.key() let:b>
                            <div data-task=at!(b.id) style="min-width: 0; pointer-events: auto">
                                <CalendarBar high=sig!(look.bar_h) title=sig!(b.title) tip=sig!(b.tip) hue=sig!(b.hue) long=calc(move || b.with(CalLine::long)) before=calc(move || b.with(|b| b.plan.start < day.get())) after=calc(move || b.with(|b| b.plan.end > day.get()))
                                    due=sig!(b.due) icon=sig!(b.icon) done=sig!(b.done) selected=sig!(b.selected) lifted=sig!(b.lifted) on_open=row_on(on_open, b, |b| &b.id) on_grab=grab_on(b) />
                            </div>
                        </Each>
                    </div>
                </div>
                <div node_ref=box_ data-scroll data-hours on:pointermove=track on:pointerleave=leave style="position: relative; flex: 1; min-height: 0; overflow: hidden auto; scrollbar-width: thin; scrollbar-color: var(--dash) transparent">
                    <div style=css!("position: relative; height: {}px; margin-top: 12px", tall)>
                        <Each list=hours key=|i, _| i let:h>
                            <span style=move || format!("position: absolute; left: 0; top: {}px; width: {}px; margin-top: -9px; text-align: right; font-size: 13px; line-height: 18px; font-weight: 800; color: var(--ink-3)", y(h.get().0 * 60), look.get().hour_w)>
                                <span>{move || format!("{}:00", h.get().0)}</span>
                            </span>
                            <button type="button" data-cover aria-label=move || t!("Thêm task lúc {}:00", h.get().0) on:click=press(h.get_untracked().0)
                                style=move || format!("position: absolute; left: {}px; right: 0; top: {}px; height: {SIZE}px; padding: 0; box-sizing: border-box; border: 0; border-top: 2px solid var(--line); background: linear-gradient(var(--dock), var(--dock)) 0 calc(50% - 1px) / 100% 2px no-repeat; display: flex; flex-direction: column; cursor: pointer", look.get().gut, y(h.get().0 * 60))>
                                {[0, 15, 30, 45].map(|m| view! { <span data-drop=move || h.with(|(h, n)| format!("hour:{n}:{}", h * 60 + m)) style="flex: 1; width: 100%" /> })}
                            </button>
                        </Each>
                        <Show when=yes!(hint)>
                            <span aria-hidden="true" style=css!("position: absolute; left: {}px; right: {}px; top: {}px; height: {}px; box-sizing: border-box; padding-left: 10px; border-radius: 10px; background: var(--pick); display: flex; align-items: center; gap: 6px; font-size: 13px; font-weight: 800; color: var(--blue); pointer-events: none", look.lane, look.rim, hint_y, hint_h)>
                                <Icon icon="plus" size=15.0 fill="none" stroke="var(--blue)" w=3.4 />
                                <span>{txt!(hint_text)}</span>
                            </span>
                        </Show>
                        <div style=css!("position: absolute; left: {}px; right: {}px; top: 0; height: 0", look.lane, look.rim)>
                            <Each list=blocks key=|_, b| b.line.id.clone() let:b>
                                <div data-task=at!(b.line.id) data-pull=at!(b.line.pulled) data-hue=at!(b.line.hue) style=css!("position: absolute; {}", b.place)>
                                    <div data-grab data-lift=at!(b.line.lifted) on:pointerdown=move |e| on_grab.call((b.with_untracked(|b| b.line.id.clone()), e)) style=css!("position: relative; width: 100%; height: 100%; box-sizing: border-box; background: var(--tint); border: 2px solid var(--light); border-bottom-width: 4px; border-radius: 11px; overflow: hidden; display: flex; gap: 8px; color: var(--tink); cursor: grab; {}", b.look)>
                                        <button type="button" data-cover aria-label=at!(b.say) title=at!(b.say) on:click=open(b) style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; border-radius: 9px; background: transparent; cursor: pointer" />
                                        <span style="position: relative; flex: none">
                                            <Show when=move || b.with(|b| b.line.icon.is_empty())>
                                                <TaskCheck priority=sig!(b.line.pr) done=sig!(b.line.done) size=sig!(b.tick) on_press=row_on(on_toggle, b, |b| &b.line.id) />
                                            </Show>
                                            <Show when=yes!(b.line.icon)>
                                                <Icon icon=sig!(b.line.icon) size=sig!(b.tick) fill="var(--fill)" stroke="var(--tink)" w=2.2 />
                                            </Show>
                                        </span>
                                        <span style=css!("position: relative; flex: 1; min-width: 0; display: flex; pointer-events: none; {}", b.flow)>
                                            <span style=css!("min-width: 0; font-weight: 800; text-decoration: none; {}", b.clip)>
                                                <span>{txt!(b.line.title)}</span>
                                            </span>
                                            <span style="flex: none; font-size: 13px; line-height: 18px; font-weight: 700">
                                                <span>{txt!(b.meta)}</span>
                                            </span>
                                        </span>
                                    </div>
                                    <Show when=move || on_pull.is_set()>
                                        <div data-edge="top" aria-hidden="true" on:pointerdown=edge(b, Edge::Top) on:click=open(b) />
                                        <div data-edge="bottom" aria-hidden="true" on:pointerdown=edge(b, Edge::Bottom) on:click=open(b) />
                                    </Show>
                                </div>
                            </Each>
                            <Show when=yes!(aim)>
                                <div aria-hidden="true" data-slot style=css!("position: absolute; left: 0; right: 0; top: {}px; height: {}px; z-index: 3; box-sizing: border-box; padding: 0 9px; border: 3px dashed var(--blue); border-radius: 11px; background: var(--drop-2); display: flex; align-items: {}; gap: 8px; overflow: hidden; font-size: 14px; line-height: 19px; font-weight: 800; color: var(--blue-3); pointer-events: none", slot_y, slot_h, slot_lay)>
                                    <span style="flex: none">
                                        <span>{txt!(slot_time)}</span>
                                    </span>
                                    <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                        <span>{txt!(slot_title)}</span>
                                    </span>
                                </div>
                            </Show>
                        </div>
                        <Show when=yes!(line)>
                            <div style=css!("position: absolute; left: 0; right: 0; top: {}px; height: 0; z-index: 2; pointer-events: none", line_y)>
                                <span style=css!("position: absolute; left: {}px; right: 0; top: -1px; height: 3px; background: #2560f0", look.gut) />
                                <span style=css!("position: absolute; left: {}px; top: -10px; width: {}px; height: 21px; border-radius: 8px; background: #2560f0; color: #ffffff; text-align: center; font-size: 13px; line-height: 21px; font-weight: 800", look.now_x, look.now_w)>
                                    <span>{txt!(line_text)}</span>
                                </span>
                            </div>
                        </Show>
                    </div>
                </div>
            </div>
        </div>
    }
}
