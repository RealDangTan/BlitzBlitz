//! Kanban và danh sách.
use super::show::{focus, focus_when_shown};
use super::review::ReviewLine;
use super::section_drag::{BOARD_GAP, LIST_GAP};
use super::today::CarriedLine;
use super::fit::{head_below, narrow};
use super::top::TodayHead;
use crate::prelude::*;
use blitz_core::list::{Group, Place};

pub const SCROLLER: &str = "position: absolute; inset: 0; z-index: 0; overflow: auto; container-type: inline-size; scrollbar-width: thin; scrollbar-color: var(--dash) transparent";
/// Bề ngang của góc Zét ở cỡ đầy đủ. Bảng hẹp và điện thoại thì góc này nhỏ, và chỗ chừa ở đáy đã đủ cho nó.
const ZET: f64 = 250.0;
const FADE: &str = "position: sticky; bottom: 0; left: 0; z-index: 3; flex: none; width: 100cqw; height: 104px; margin-top: -104px; background: linear-gradient(transparent, var(--page) 42%); pointer-events: none";

/// Dải mờ dưới đáy khung cuộn, để chữ không cắm thẳng vào thanh Add. Đang ẩn thanh công cụ thì không cần.
pub fn fade(s: State) -> &'static str {
    if s.bare.get() { "display: none" } else { FADE }
}

/// Chỗ chừa ở đáy cho thanh Add task và góc Zét. `wide` là chừa thêm cho cả chiều cao của góc Zét.
pub fn room(s: State, wide: f64) -> f64 {
    match () {
        _ if s.bare.get() => 24.0,
        _ if s.phone => 96.0,
        _ if narrow(s) => 146.0,
        _ => wide,
    }
}

fn empty_text(key: &Key) -> &'static str {
    match key {
        Key::Found => t!("Không thấy việc nào"),
        Key::Today => t!("Hôm nay trống"),
        Key::Habits => t!("Xong hết habit hôm nay"),
        _ => t!("Kéo task vào đây"),
    }
}

/// Một nhóm với mọi thứ đang diễn ra trên nó: việc nào đang chọn, đang sáng, đang bị kéo, chỗ hở đang chừa.
fn live(s: State, id: &str) -> ColumnLine {
    let Some(card) = s.cards.with(|all| all.iter().find(|c| c.id == id).cloned()) else { return ColumnLine::default() };
    let sel = s.sel.get();
    let flash = s.flash.get();
    let lifted = s.drag.with(|d| d.as_ref().map(|d| d.id.clone()));
    let over = s.over.with(|o| o.strip_prefix("section:") == Some(id));
    let hold = s.hold.get();
    let mut tasks = with_slot(s, &card, over);
    for t in tasks.iter_mut().filter(|t| !t.slot) {
        t.selected = sel.as_ref() == Some(&t.id) || flash.as_ref() == Some(&t.id);
        t.lifted = lifted.as_ref() == Some(&t.id);
    }
    let mut habits = card.habits;
    for h in &mut habits {
        h.done = hold.contains(&h.id);
    }
    let inline = s.inline.with(|k| k.as_ref() == Some(&card.key));
    let name = s.naming.with(|n| n.clone().filter(|n| n.id == id));
    ColumnLine {
        title: name.as_ref().map_or(card.title, |n| n.title.clone()),
        hue: name.as_ref().map_or(card.hue, |n| n.hue.as_str()),
        count: card.count.to_string(),
        over,
        empty: tasks.is_empty() && habits.is_empty() && !inline,
        empty_text: match (s.place.get(), &card.key) {
            (Place::Someday, Key::Everything) => t!("Chưa để sau việc nào"),
            (Place::Dropped, Key::Everything) => t!("Chưa thôi việc nào"),
            (_, key) => empty_text(key),
        }
        .into(),
        editing: name.is_some(),
        fixed: card.fixed,
        inline,
        inline_text: if inline { s.inline_text.get() } else { String::new() },
        tasks,
        habits,
    }
}

/// Đang kéo một món tới nhóm này: chừa sẵn một chỗ đúng nơi nó sẽ nằm.
fn with_slot(s: State, card: &Card, over: bool) -> Vec<TaskLine> {
    let mut lines = card.tasks.clone();
    if !over {
        return lines;
    }
    let at = match s.gap.get() {
        Gap::None => return lines,
        Gap::Before(id) => lines.iter().position(|t| t.id == id),
        Gap::End => None,
    };
    lines.insert(at.unwrap_or(lines.len()), TaskLine { id: "slot".into(), slot: true, ..TaskLine::default() });
    lines
}

/// Ghi việc đang gõ trong ô thêm nhanh của một nhóm. `more` là giữ ô mở để gõ tiếp.
pub fn save_inline(s: State, more: bool) {
    let Some(key) = s.inline.get_untracked() else { return };
    let title = s.inline_text.get_untracked().trim().to_owned();
    s.inline_text.set(String::new());
    if title.is_empty() || !more {
        s.inline.set(None);
    }
    if !title.is_empty() {
        s.add(Draft { title, ..s.app.peek(|d| key.draft(d)) }, |_| {});
    }
}

fn inline_key(s: State, e: ev::KeyboardEvent) {
    if e.key() == "Enter" && !e.is_composing() {
        e.prevent_default();
        save_inline(s, true);
    }
}

/// Một nhóm việc dạng cột, đã nối đủ mọi nút. `on_grab` là cầm vào đầu cột để dời nó.
#[component]
pub fn Column(
    #[prop(into)] id: String,
    #[prop(into, optional)] movable: Signal<bool>,
    #[prop(into, optional)] most: Signal<String>,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let s = State::here();
    let key = id.clone();
    let c = Memo::new(move |_| live(s, &key));
    let add = if s.can_write_in(&id) { On::from({ let id = id.clone(); move |_: ev::MouseEvent| s.write_in_lane(&id) }) } else { On::default() };
    let (name_in, inline_in) = (NodeRef::<html::Input>::new(), NodeRef::<html::Input>::new());
    focus_when_shown(name_in);
    focus_when_shown(inline_in);
    let change = move |f: Box<dyn FnOnce(&mut NameEdit)>| {
        s.naming.update(|now| {
            if let Some(now) = now {
                f(now);
            }
        })
    };
    let name_key = move |e: ev::KeyboardEvent| {
        if matches!(e.key().as_str(), "Enter" | "Escape") && !e.is_composing() {
            e.stop_propagation();
            s.end_naming();
        }
    };
    view! {
        <SectionColumn c=c movable=movable phone=s.phone most=most name_ref=name_in inline_ref=inline_in
            on_add=add
            on_menu=move |e| s.section_menu(&id, e)
            on_grab=on_grab
            on_name=move |t: String| change(Box::new(move |n| n.title = t))
            on_name_key=name_key
            on_name_done=move |_| s.end_naming()
            on_hue=move |h: &'static str| change(Box::new(move |n| n.hue = Hue::parse(h).unwrap_or(n.hue)))
            on_inline=move |t| s.inline_text.set(t)
            on_inline_key=move |e| inline_key(s, e)
            on_inline_blur=move |_| save_inline(s, false)
            on_toggle=move |id: Id| s.toggle(&id)
            on_open=move |id: Id| s.open_line(id)
            on_task_grab=move |(id, e): (Id, ev::PointerEvent)| s.grab_line(&id, e)
            on_remove=move |id: Id| s.drop_bit(&id)
            on_habit=move |id: Id| s.press_habit(&id) />
    }
}

fn card_ids(s: State) -> Memo<Vec<String>> {
    Memo::new(move |_| s.cards.with(|all| all.iter().map(|c| c.id.clone()).collect()))
}

/// Vẻ của nhóm đang được dời: mờ đi và có viền đứt, vì đây là chỗ nó sẽ nằm khi thả ra.
fn landing_look(s: State, id: &str, round: f64) -> String {
    match s.moves(id) {
        true => format!("cursor: grabbing; opacity: .38; border-radius: {round}px; outline: 3px dashed var(--blue-3); outline-offset: 2px"),
        false => String::new(),
    }
}

/// Bảng Kanban: mỗi nhóm một cột. Cột nào dài thì tự cuộn dọc, còn khung ngoài chỉ cuộn ngang, nên các cột khác và đầu
/// cột luôn ở yên trên màn.
#[component]
pub fn BoardView() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let ids = card_ids(s);
    let has_loose = calc(move || s.loose.with(|l| !l.is_empty()));
    let can_section = calc(move || s.place.with(Place::has_sections) && s.group.get() == Group::Section && s.filter.with(|f| f.count() == 0));
    let snap = calc(move || match (phone, s.drag.with(Option::is_some) || s.moving.with(Option::is_some)) {
        (false, _) => "",
        (true, true) => "; scroll-padding: 0 12px; overscroll-behavior-x: contain",
        (true, false) => "; scroll-padding: 0 12px; overscroll-behavior-x: contain; scroll-snap-type: x mandatory",
    });
    let (pad_top, pad_x, gap) = if phone { (12, 12, BOARD_GAP.1) } else { (20, 22, BOARD_GAP.0) };
    let low = calc(move || room(s, 110.0));
    // Cột cuối phải cuộn ra khỏi góc Zét được. Có ô "Thêm section" đứng sau thì nó đã đủ rộng cho việc đó.
    let side = calc(move || if phone || s.bare.get() || narrow(s) || can_section.get() { pad_x as f64 } else { ZET });
    let (wide, stop) = if phone { (300, "scroll-snap-align: start; ") } else { (282, "") };
    let end_stop = if phone { "scroll-snap-align: end; " } else { "" };
    let in_today = calc(move || s.place.with(|p| *p == Place::Today));
    let today = calc(move || head_below(s) && in_today.get() && !s.searching());
    let new_section = move |_| {
        if !s.skip.get_value() {
            s.add_section();
        }
    };
    view! {
        <div data-scroll on:pointerdown=move |e| s.board_pan(e) style=move || format!("{SCROLLER}; overflow: auto hidden{}", snap.get())>
            <div style="width: max-content; min-width: 100%; height: 100%; display: flex; flex-direction: column; cursor: grab">
                <Show when=yes!(today)>
                    <div style=format!("flex: none; position: sticky; left: 0; width: 100cqw; box-sizing: border-box; padding: {pad_top}px {pad_x}px 0; display: flex; align-items: center; justify-content: space-between; gap: 10px")>
                        <TodayHead text=t!("Trọng tâm") />
                    </div>
                </Show>
                <div style=move || format!("flex: 1; min-height: 0; box-sizing: border-box; padding: {pad_top}px {}px {}px {pad_x}px; display: flex; gap: {gap}px", side.get(), low.get())>
                    <Each list=ids key=|_, id| id.clone() let:id>
                        {
                            let id = id.get_untracked();
                            let (drop, sec) = (format!("section:{id}"), id.clone());
                            let (mine, held, seat, own) = (id.clone(), id.clone(), id.clone(), id.clone());
                            let movable = calc(move || s.can_move() && s.cards.with(|all| all.iter().any(|c| c.id == mine && !c.fixed)));
                            let grab = On::from(move |e: ev::PointerEvent| s.grab_section(&held, e));
                            if id == "v:old" {
                                view! { <div style=format!("flex: none; width: {wide}px; {stop}")><CarriedLine /></div> }.into_any()
                            } else {
                                // Khung này cao đúng bằng phần còn trống của bảng, và là thước cho `cqh` của thẻ bên trong.
                                view! {
                                    <div data-drop=drop style=move || format!("flex: none; width: {wide}px; container-type: size; {stop}{}", s.lane_order(&seat))>
                                        <div data-sec=sec style=move || format!("cursor: default; {}", landing_look(s, &own, 20.0))>
                                            <Column id=id movable=movable most="100cqh" on_grab=grab />
                                        </div>
                                    </div>
                                }
                                .into_any()
                            }
                        }
                    </Each>
                    <Show when=yes!(in_today)>
                        <div style=format!("flex: none; width: {wide}px; {stop}")>
                            <ReviewLine />
                        </div>
                    </Show>
                    <Show when=yes!(has_loose)>
                        <div style=format!("flex: none; width: 240px; {end_stop}padding-top: 4px; box-sizing: border-box; overflow: hidden auto; scrollbar-width: thin; scrollbar-color: var(--dash) transparent; display: flex; flex-direction: column; gap: 16px")>
                            <Each list=s.loose key=|_, t| t.id.clone() let:t>
                                <div data-note=at!(t.id) style="flex: none; cursor: default">
                                    <LooseBit t=t tall="104px" />
                                </div>
                            </Each>
                        </div>
                    </Show>
                    <Show when=yes!(can_section)>
                        <div data-add-section style=format!("flex: none; {end_stop}")>
                            <AddSection on_press=new_section />
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}

/// Một ảnh hoặc file nằm tự do.
#[component]
fn LooseBit(t: Signal<TaskLine>, tall: &'static str) -> impl IntoView {
    let s = State::here();
    let lifted = calc(move || s.drag.with(|d| d.as_ref().is_some_and(|d| t.with(|t| t.id == d.id))));
    let id = move || t.with_untracked(|t| t.id.clone());
    let grab = On::from(move |e: ev::PointerEvent| s.grab_line(&id(), e));
    let remove = On::from(move |_: ev::MouseEvent| s.drop_bit(&id()));
    view! {
        <MediaCard art=sig!(t.art) label=sig!(t.title) kind=sig!(t.kind) tall=tall lifted=lifted on_grab=grab on_remove=remove on_open=move |_| s.open_bit(&id()) />
    }
}

/// Danh sách dọc, mỗi nhóm gập lại được.
#[component]
pub fn ListView() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let ids = card_ids(s);
    let has_loose = calc(move || s.loose.with(|l| !l.is_empty()));
    let wide = calc(move || {
        let (w, bare) = (s.w.get(), s.bare.get());
        match () {
            _ if phone => w - 24.0,
            _ if narrow(s) => w - 44.0,
            _ => (w - if bare { 44.0 } else { 284.0 }).min(860.0),
        }
    });
    let (pad_top, pad_x) = if phone { (12, 12) } else { (20, 22) };
    let low = calc(move || room(s, 110.0));
    let foot = calc(move || fade(s));
    let today = calc(move || head_below(s) && !s.searching() && s.place.with(|p| *p == Place::Today));
    // Đang dời một Section thì mọi nhóm gập lại, nên chừa thêm hai đầu để khung vẫn đủ dài mà cuộn.
    let (lead, tail) = (calc(move || s.moving.with(|m| m.as_ref().map_or(0.0, |m| m.lead))), calc(move || if s.moving.with(Option::is_some) { " + 100cqh" } else { "" }));
    view! {
        <div data-scroll style=SCROLLER>
            <div style="min-height: 100%; display: flex; flex-direction: column">
                <div style=move || format!("flex: 1; box-sizing: border-box; width: {}px; padding: {}px 0 calc({}px{}); margin-left: {pad_x}px; display: flex; flex-direction: column; gap: {LIST_GAP}px", wide.get(), pad_top as f64 + lead.get(), low.get(), tail.get())>
                    <Show when=yes!(today)>
                        <div style="display: flex; align-items: center; justify-content: space-between; gap: 10px">
                            <TodayHead text=t!("Trọng tâm") />
                        </div>
                    </Show>
                    <Each list=ids key=|_, id| id.clone() let:id>
                        {
                            let id = id.get_untracked();
                            if id == "v:old" { view! { <CarriedLine /> }.into_any() } else { view! { <GroupRows id=id /> }.into_any() }
                        }
                    </Each>
                    <ReviewLine />
                    <Show when=yes!(has_loose)>
                        <div style="display: flex; flex-wrap: wrap; gap: 14px; padding: 6px 4px">
                            <Each list=s.loose key=|_, t| t.id.clone() let:t>
                                <div data-note=at!(t.id) style="width: 200px">
                                    <LooseBit t=t tall="86px" />
                                </div>
                            </Each>
                        </div>
                    </Show>
                </div>
                <div aria-hidden="true" style=at!(foot) />
            </div>
        </div>
    }
}

/// Một nhóm trong danh sách.
#[component]
fn GroupRows(id: String) -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let key = id.clone();
    let c = Memo::new(move |_| live(s, &key));
    let key = StoredValue::new(id.clone());
    let folded = calc(move || s.moving.with(Option::is_some) || s.folded.with(|f| key.with_value(|k| f.contains(k))));
    let fold = move |_| {
        s.folded.update(|f| {
            let k = key.get_value();
            if !f.remove(&k) {
                f.insert(k);
            }
        })
    };
    let fixed = s.cards.with_untracked(|all| all.iter().any(|c| c.id == id && c.fixed));
    let menu = if fixed { On::default() } else { On::from(move |e| key.with_value(|k| s.section_menu(k, e))) };
    let add = if s.can_write_in(&id) { On::from(move |_: ev::MouseEvent| key.with_value(|k| s.write_in_lane(k))) } else { On::default() };
    let grab = On::from(move |e: ev::PointerEvent| key.with_value(|k| s.grab_section(k, e)));
    let movable = calc(move || !fixed && s.can_move());
    let look = move || key.with_value(|k| format!("{}{}", landing_look(s, k, 14.0), s.lane_order(k)));
    let inline_in = NodeRef::<html::Input>::new();
    focus_when_shown(inline_in);
    view! {
        <div data-drop=format!("section:{id}") data-sec=id style=look>
            <ListGroup movable=movable phone=phone on_grab=grab on_add=add title=sig!(c.title) hue=sig!(c.hue) count=sig!(c.count) folded=folded empty=sig!(c.empty) empty_text=sig!(c.empty_text) over=sig!(c.over) on_fold=fold on_menu=menu>
                <Show when=yes!(c.inline)>
                    <InlineTask value=sig!(c.inline_text) input_ref=inline_in on_text=On::from(move |t| s.inline_text.set(t)) on_key=move |e| inline_key(s, e) on_blur=move |_| save_inline(s, false) />
                </Show>
                <Each list=sig!(c.tasks) key=|_, t| t.id.clone() let:t>
                    <Show when=yes!(t.slot)>
                        <div aria-hidden="true" data-slot style="height: 42px; margin: 2px 4px; box-sizing: border-box; border: 3px dashed var(--edge); border-radius: 12px; background: var(--tint)" />
                    </Show>
                    <Show when=move || t.with(|t| !t.slot)>
                        <div data-task=move || task_id(t) data-note=move || media_id(t)>
                            <WideRow t=t phone=phone />
                        </div>
                    </Show>
                </Each>
                <Each list=sig!(c.habits) key=|_, h| h.id.clone() let:h>
                    <div style="padding: 0 6px">
                        <HabitRow title=sig!(h.title) icon=sig!(h.icon) hue=sig!(h.hue) done=sig!(h.done) count=sig!(h.count) on_press=move |_| s.press_habit(&h.with_untracked(|h| h.id.clone())) />
                    </div>
                </Each>
            </ListGroup>
        </div>
    }
}

/// Một dòng trên cả bề ngang của danh sách, đã nối tick, mở, kéo và bỏ.
#[component]
pub fn WideRow(#[prop(into)] t: Signal<TaskLine>, phone: bool) -> impl IntoView {
    let s = State::here();
    let id = move || t.with_untracked(|t| t.id.clone());
    view! {
        <TaskItem t=t on_toggle=move |_| s.toggle(&id()) on_open=move |_| s.open_line(id()) on_grab=move |e| s.grab_line(&id(), e) on_remove=move |_| s.drop_bit(&id()) wide=true phone=phone effort=true />
    }
}

/// Đổi tên và màu Section trong danh sách trên điện thoại, nơi không có chỗ sửa ngay trên nhóm.
#[component]
pub fn NameSheet() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.phone && s.naming.with(Option::is_some) && s.shown() == Some(Look::List) && !s.searching());
    let title = calc(move || s.naming.with(|n| n.as_ref().map(|n| n.title.clone()).unwrap_or_default()));
    let hue = calc(move || s.naming.with(|n| n.as_ref().map_or("sky", |n| n.hue.as_str())));
    let change = move |f: Box<dyn FnOnce(&mut NameEdit)>| {
        s.naming.update(|now| {
            if let Some(now) = now {
                f(now);
            }
        })
    };
    let input = NodeRef::<html::Input>::new();
    Effect::new(move |_| {
        if let Some(el) = input.get() {
            request_animation_frame(move || focus(&el));
        }
    });
    let key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            s.end_naming();
        }
    };
    view! {
        <Show when=yes!(on)>
            <Sheet title=t!("Đổi tên, đổi màu") on_close=move |_| s.end_naming()>
                <FolderForm bare=true hint=t!("Tên section") title=title hue=hue save=t!("Lưu") input_ref=input
                    on_text=move |t: String| change(Box::new(move |n| n.title = t))
                    on_key=key
                    on_hue=move |h: &'static str| change(Box::new(move |n| n.hue = Hue::parse(h).unwrap_or(n.hue)))
                    on_save=move |_| s.end_naming()
                    on_cancel=move |_| s.naming.set(None) />
            </Sheet>
        </Show>
    }
}
