//! Canvas: nền chấm, nền mềm, bong bóng, tên section, ghi chú và ảnh.
//!
//! Mọi thứ đổi chỗ là đứng ngay vào chỗ mới, không trượt: trượt thì kéo thả bị giật, vì chỗ thả và nhịp trượt giành nhau.

use super::camera::FLY;
use super::drag::What;
use super::links::Links;
use super::scene::{Thing, hole_id};
use crate::plan::{GHOST, Xy, sheet};
use crate::prelude::*;
use kit::geo::Camera;

/// Nền chấm vẽ thẳng lên khung nhìn, nên phủ kín ở mọi mức thu phóng. Thu nhỏ thì chấm thưa bớt chứ không dày đặc.
fn dots(c: &Camera) -> String {
    let mut cell = 26.0 * c.zoom / 100.0;
    while cell < 16.0 {
        cell *= 2.0;
    }
    format!(
        "background-color: var(--page); background-image: radial-gradient(var(--dot) 1.5px, transparent 1.6px); background-size: {cell}px {cell}px; background-position: {}px {}px",
        c.pan.x, c.pan.y
    )
}

/// Nền mềm lớn lên cùng nhịp với bong bóng của nó, từ tâm ra.
const SWELL: &str = "transition: width .6s cubic-bezier(.3,1.25,.5,1), height .6s cubic-bezier(.3,1.25,.5,1)";

/// Chỗ đứng của một thứ: theo con trỏ khi nó hoặc section của nó đang được kéo, không thì theo cách xếp.
fn stand(s: State, what: &What, group: Option<&str>, (x, y): Xy, z: u8) -> String {
    let ((dx, dy), z) = s.carried(what, group).map_or(((0.0, 0.0), z), |by| (by, 6));
    format!("position: absolute; z-index: {z}; left: {}px; top: {}px", x + dx, y + dy)
}

/// Một hình tròn dưới các bong bóng: nền mềm, hoặc chỗ trống mời thêm habit. `x`, `y` là tâm.
#[derive(Clone, PartialEq)]
struct HaloRow {
    id: String,
    group: Id,
    ball: Id,
    hue: Word,
    x: f64,
    y: f64,
    d: f64,
    bg: Word,
}

#[derive(Clone, PartialEq)]
struct BallRow {
    id: Id,
    group: Id,
    x: f64,
    y: f64,
    r: f64,
    title: String,
    n: f64,
    tag: String,
    icon: String,
    hue: Word,
    today: f64,
    goal: f64,
    cued: bool,
    /// Làm thứ mấy trong Stack. Trống khi đứng một mình.
    step: String,
    say: String,
}

#[derive(Clone, Default, PartialEq)]
struct GhostRow {
    x: f64,
    y: f64,
    r: f64,
    title: String,
    icon: String,
    hue: Word,
}

#[component]
pub fn Canvas() -> impl IntoView {
    let s = State::here();
    let hue_of = move |id: &str| s.scene.with(|x| x.group(id).map_or("coral", |g| g.hue.as_str()));
    let halos = Memo::new(move |_| {
        let over = s.over.get();
        let row = |h: &crate::plan::Halo| HaloRow {
            id: h.id.clone(),
            group: h.group.clone(),
            ball: h.ball.clone(),
            hue: hue_of(&h.group),
            x: h.x,
            y: h.y,
            d: h.r * 2.0,
            bg: if over.as_ref() == Some(&h.group) { "var(--light)" } else { "var(--halo)" },
        };
        s.plan.with(|p| p.halos.iter().map(row).collect::<Vec<_>>())
    });
    let holes = Memo::new(move |_| {
        let (scene, plan) = (s.scene.get(), s.plan.get());
        let hole = |g: &super::scene::GroupRow| {
            let a = plan.at.get(&hole_id(&g.id))?;
            Some(HaloRow { id: g.id.clone(), group: g.id.clone(), ball: String::new(), hue: g.hue.as_str(), x: a.x, y: a.y, d: a.r * 2.0, bg: "var(--paper)" })
        };
        scene.groups.iter().filter_map(hole).collect::<Vec<_>>()
    });
    let ghost = Memo::new(move |_| {
        let f = s.form.get()?;
        let a = s.plan.with(|p| p.at.get(GHOST).copied())?;
        let title = Some(f.title.trim().to_owned()).filter(|t| !t.is_empty()).unwrap_or_else(|| t!("Tên habit").into());
        Some(GhostRow { x: a.x, y: a.y, r: a.r, title, icon: f.icon, hue: f.hue.as_str() })
    });
    let has_ghost = calc(move || ghost.with(Option::is_some));
    let ghost = calc(move || ghost.get().unwrap_or_default());
    let balls = Memo::new(move |_| {
        s.scene.with(|scene| {
            s.plan.with(|plan| {
                let ball = |b: &super::scene::Bubble| {
                    let a = plan.at.get(&b.id)?;
                    let today = match b.today {
                        0 if b.rest => t!(", hôm nay nghỉ").into(),
                        n if b.goal > 1 => t!(", hôm nay đã làm {n} trên {} lần", b.goal, n),
                        0 => t!(", hôm nay chưa làm").into(),
                        n => t!(", hôm nay đã làm {n} lần", n),
                    };
                    let tag = match b.n {
                        0 if b.new => t!("mới").into(),
                        0 if b.rest => t!("nghỉ").into(),
                        n if b.rest && b.today == 0 => t!("{n}\u{a0}ngày, nghỉ", n),
                        _ => String::new(),
                    };
                    let (id, group, title, icon) = (b.id.clone(), b.group.clone(), b.name.clone(), b.icon.clone());
                    let after = b.after.as_ref().and_then(|id| scene.bubble(id)).map(|first| t!(", làm sau {}", first.name)).unwrap_or_default();
                    let today = today + &after;
                    let step = if b.step > 0 { b.step.to_string() } else { String::new() };
                    let how = t!(HOW);
                    let say = t!("{title}, {} ngày{today}. {how}", b.n, title, today, how);
                    Some(BallRow { id, group, x: a.x, y: a.y, r: a.r, title, n: b.n.into(), tag, icon, hue: b.hue, today: b.today.into(), goal: b.goal.into(), cued: b.cued, step, say })
                };
                scene.bubbles.iter().filter_map(ball).collect::<Vec<_>>()
            })
        })
    });
    let groups = calc(move || s.scene.with(|x| x.groups.clone()));
    let things = calc(move || s.scene.with(|x| x.things.clone()));
    let size = Memo::new(move |_| s.plan.with(|p| p.size));
    let view = move || {
        let cursor = if s.drag.with(Option::is_some) { "grabbing" } else { "grab" };
        let slide = if s.fly.get() { format!("transition: background-position {FLY}, background-size {FLY}") } else { String::new() };
        format!("flex: 1; min-height: 0; position: relative; z-index: 0; overflow: hidden; touch-action: none; user-select: none; {}; cursor: {cursor}; {slide}", dots(&s.camera.get()))
    };
    // Camera chỉ đổi khối này, nên dời và phóng không vẽ lại thứ gì bên trong.
    let land = move || {
        // Rộng tới mép phải và mép dưới của cả mặt canvas, không thì chữ của thứ đứng ngoài đó bị ép xuống dòng.
        let (all, c) = (sheet(size.get()), s.camera.get());
        let (w, h) = (all.r(), all.b());
        let slide = if s.fly.get() { format!("transition: transform {FLY}") } else { String::new() };
        format!("position: absolute; left: 0; top: 0; width: {w}px; height: {h}px; transform-origin: 0 0; transform: translate({}px, {}px) scale({}); {slide}", c.pan.x, c.pan.y, c.zoom / 100.0)
    };
    let lay = move |c: Signal<HaloRow>| {
        let c = c.get();
        let what = if c.ball.is_empty() { What::Group(c.group.clone()) } else { What::Bubble(c.ball.clone()) };
        let (dx, dy) = s.carried(&what, Some(&c.group)).unwrap_or_default();
        // Kéo tâm về đúng chỗ bằng `translate` chứ không trừ vào `left`, `top`, nên lúc đang lớn lên tâm vẫn đứng yên.
        let grow = if s.glide.get() && !c.ball.is_empty() { SWELL } else { "" };
        format!("position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; translate: -50% -50%; border-radius: 50%; background: {}; {grow}", c.x + dx, c.y + dy, c.d, c.d, c.bg)
    };
    view! {
        <div node_ref=s.view data-canvas data-dragging=move || s.drag.with(Option::is_some).then_some("") on:pointerdown:capture=move |e| s.finger(&e) on:pointerdown=move |e| s.ground(&e) style=view>
            <div node_ref=s.world inert=move || s.palm.get() style=land>
                <Each list=halos key=|_, c| c.id.clone() let:c>
                    <div aria-hidden="true" data-hue=at!(c.hue) style=move || lay(c) + "; pointer-events: none" />
                </Each>
                <Each list=holes key=|_, c| c.id.clone() let:c>
                    <button type="button" data-keep data-hue=at!(c.hue) on:pointerdown=move |e| s.grab(&e, None) on:click=move |_| s.tap(|| s.new_habit(Some(c.with_untracked(|c| c.id.clone())), None)) style=move || lay(c) + "; z-index: 1; padding: 0 12px; box-sizing: border-box; border: 3px dashed var(--edge); color: var(--tink); font: 800 14px/1.25 Nunito, sans-serif; cursor: pointer">
                        {t!("Thêm habit vào đây")}
                    </button>
                </Each>
                <Links />
                <Show when=yes!(has_ghost)>
                    <div style=css!("position: absolute; z-index: 1; left: {}px; top: {}px; pointer-events: none", ghost.x, ghost.y)>
                        <HabitBubble title=sig!(ghost.title) times=0.0 size=sig!(ghost.r) tag=t!("mới") icon=sig!(ghost.icon) hue=sig!(ghost.hue) ring=false ghost=true center=true />
                    </div>
                </Show>
                <Each list=balls key=|_, b| b.id.clone() let:b>
                    <Ball b=b />
                </Each>
                <Each list=groups key=|_, g| g.id.clone() let:g>
                    <Pill id=g.with_untracked(|g| g.id.clone()) />
                </Each>
                <Each list=things key=|_, i| i.id.clone() let:i>
                    <Pinned i=i />
                </Each>
            </div>
        </div>
    }
}

const HOW: &str = vi!("Giữ để ghi hôm nay, bấm để xem chi tiết");

#[component]
fn Ball(b: Signal<BallRow>) -> impl IntoView {
    let s = State::here();
    let id = StoredValue::new(b.with_untracked(|b| b.id.clone()));
    let me = move || id.get_value();
    let selected = calc(move || s.sel.with(|x| x.as_ref() == Some(&me())));
    let burst = calc(move || s.burst.with(|x| x.get(&me()).map(u32::to_string).unwrap_or_default()));
    let look = move || {
        let z = if s.last.with(|x| x.as_ref() == Some(&me())) { 2 } else { 1 };
        b.with(|b| stand(s, &What::Bubble(b.id.clone()), Some(&b.group), (b.x, b.y), z))
    };
    let hold = move |()| {
        if !s.busy() {
            s.let_go();
            s.press(me());
        }
    };
    let grab = move |e: ev::PointerEvent| s.grab(&e, Some(What::Bubble(me())));
    view! {
        <div data-habit=at!(b.id) style=look>
            <Show when=yes!(b.cued)>
                <div aria-hidden="true" data-hue=at!(b.hue) style=move || b.with(|b| format!("position: absolute; left: {0}px; top: {0}px; width: {1}px; height: {1}px; border-radius: 50%; background: var(--light); opacity: .75; pointer-events: none; animation: bz-fade .4s ease", -b.r - 17.0, b.r * 2.0 + 34.0)) />
            </Show>
            <HabitBubble title=sig!(b.title) times=sig!(b.n) size=sig!(b.r) tag=sig!(b.tag) icon=sig!(b.icon) hue=sig!(b.hue) today=sig!(b.today) goal=sig!(b.goal) selected=selected burst=burst say=sig!(b.say) tip=t!(HOW) center=true
                on_press=On::from(move |_| s.tap(|| s.open(me()))) on_hold=On::from(hold) on_menu=On::from(move |e: ev::MouseEvent| bubble_menu(s, &e, me())) on_grab=On::from(grab) />
            <Show when=yes!(b.step)>
                <span aria-hidden="true" data-hue=at!(b.hue) style=move || format!("{STEP}; left: {0}px; top: {0}px", b.with(|b| (-b.r * 0.76).round()))>{txt!(b.step)}</span>
            </Show>
        </div>
    }
}

/// Số thứ tự trong Stack, nằm trên viền phía trên bên trái của bong bóng.
const STEP: &str = "position: absolute; translate: -50% -50%; width: 28px; height: 28px; box-sizing: border-box; border: 3px solid var(--edge); border-radius: 50%; background: var(--paper); color: var(--tink); display: flex; align-items: center; justify-content: center; font: 800 14px/1 Nunito, sans-serif; pointer-events: none; transition: left .55s cubic-bezier(.3,1.3,.5,1), top .55s cubic-bezier(.3,1.3,.5,1)";

/// Bấm chuột phải vào bong bóng.
fn bubble_menu(s: State, e: &ev::MouseEvent, id: Id) {
    let Some(b) = s.bubble(&id).filter(|_| !s.skip.get_value()) else { return };
    let item = |label: &str, icon: &str, f: fn(State, Id)| {
        let id = id.clone();
        MenuItem::new(label, icon, On::from(move |_| f(s, id.clone())))
    };
    let mut items = vec![item(t!("Xem chi tiết"), "calendar", State::open)];
    if b.today < b.goal {
        items.push(item(if b.goal > 1 { t!("Ghi một lần") } else { t!("Hôm nay đã làm") }, "check", State::press));
    }
    if b.today > 0 {
        items.push(item(t!("Bớt một lần hôm nay"), "undo-2", State::undo_one));
    }
    if b.rest {
        items.push(item(t!("Hôm nay không nghỉ nữa"), "moon", |s, id| s.rest(id, false)));
    } else if b.today == 0 {
        items.push(item(t!("Hôm nay nghỉ"), "moon", |s, id| s.rest(id, true)));
    }
    items.push(item(t!("Thêm habit nối sau"), "link", State::new_after));
    if b.after.is_some() {
        items.push(item(t!("Tách khỏi habit trước"), "ungroup", State::unlink));
    }
    items.push(item(t!("Cất đi"), "archive", State::stow));
    super::top::open_menu(s, e, b.name, items, 240.0);
}

/// Bấm chuột phải, hoặc giữ yên ngón tay, lên ghi chú hay ảnh.
fn item_menu(s: State, e: &ev::MouseEvent, id: Id) {
    // Ô đang gõ giữ menu cắt, dán của máy.
    if s.skip.get_value() || s.busy() || closest(e, "input,textarea").is_some() {
        return;
    }
    let Some(t) = s.scene.with_untracked(|x| x.thing(&id).cloned()) else { return };
    // Ngón tay còn đặt trên màn: thôi chờ kéo, để nhích nhẹ không làm menu đóng lại.
    s.let_go();
    let item = |label: &str, icon: &str, f: fn(State, Id)| {
        let id = id.clone();
        MenuItem::new(label, icon, On::from(move |_| f(s, id.clone())))
    };
    let (name, items) = if t.note {
        let me = id.clone();
        let colors = MenuItem::colors(t!("Đổi màu"), t.hue, move |h: &'static str| s.paint_note(me.clone(), to_hue(h)));
        let bin = item(t!("Xóa ghi chú"), "trash-2", |s, id| s.drop_item(id, true)).danger();
        (t!("Ghi chú"), vec![item(t!("Sửa chữ"), "pencil", State::write_item), colors, item(t!("Nhân đôi"), "copy", State::double_note), bin])
    } else {
        let bin = item(t!("Xóa ảnh"), "trash-2", |s, id| s.drop_item(id, false)).danger();
        (t!("Ảnh"), vec![item(t!("Sửa chú thích"), "pencil", State::write_item), bin])
    };
    super::top::open_menu(s, e, name.into(), items, 260.0);
}

/// Tên section. Bấm để đổi tên và màu, kéo để đổi chỗ.
#[component]
fn Pill(id: Id) -> impl IntoView {
    let s = State::here();
    let id = StoredValue::new(id);
    let me = move || id.get_value();
    let g = Memo::new(move |old: Option<&Option<super::scene::GroupRow>>| s.scene.with(|x| x.group(&me()).cloned()).or_else(|| old.cloned().flatten()));
    let title = calc(move || g.with(|g| g.as_ref().map(|g| g.name.clone()).unwrap_or_default()));
    let hue = calc(move || g.with(|g| g.as_ref().map_or("coral", |g| g.hue.as_str())));
    let editing = calc(move || s.edit_sec.with(|x| x.as_ref() == Some(&me())));
    let at = Memo::new(move |_| s.plan.with(|p| p.pills.get(&me()).map(|r| (r.cx(), r.cy()))).unwrap_or_default());
    // Tên đứng sát mép thì bảng màu lệch vào trong mặt canvas.
    let nudge = calc(move || {
        let (x, all, arm) = (at.get().0, sheet(s.plan.with(|p| p.size)), if s.phone { 180.0 } else { 168.0 });
        (all.r() - arm - x).min(0.0) + (all.x + arm - x).max(0.0)
    });
    let can_drop = calc(move || g.with(|g| g.as_ref().is_some_and(|g| g.empty)) && s.scene.with(|x| x.groups.len() > 1));
    let look = move || stand(s, &What::Group(me()), None, at.get(), if editing.get() { 5 } else { 2 });
    let grab = move |e: ev::PointerEvent| {
        if !editing.get_untracked() || e.button() == 1 {
            s.grab(&e, Some(What::Group(me())));
        }
    };
    let key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !half_typed(&e) {
            s.end_section();
        }
    };
    view! {
        <div data-keep on:pointerdown=grab style=look>
            <div style="position: absolute; transform: translate(-50%, -50%)">
                <SectionPill title=title hue=hue editing=editing nudge=nudge can_drop=can_drop phone=s.phone
                    on_press=On::from(move |_| s.tap(|| s.edit_section(me()))) on_text=On::from(move |t| s.type_in(Field::Group(me()), t)) on_key=On::from(key)
                    on_hue=On::from(move |h| s.paint_section(me(), to_hue(h))) on_done=On::from(move |_| s.end_section()) on_drop=On::from(move |_| s.drop_section(me())) />
            </div>
        </div>
    }
}

/// Ghi chú hoặc ảnh ghim trên canvas.
#[component]
fn Pinned(i: Signal<Thing>) -> impl IntoView {
    let s = State::here();
    let id = StoredValue::new(i.with_untracked(|i| i.id.clone()));
    let me = move || id.get_value();
    let note = i.with_untracked(|i| i.note);
    let finger = s.phone || s.touch;
    let editing = calc(move || s.edit_item.with(|x| x.as_ref() == Some(&me())));
    let at = Memo::new(move |_| s.plan.with(|p| p.items.get(&me()).map(|r| (r.x, r.y))).unwrap_or_default());
    let look = move || {
        let z = if editing.get() { 4 } else { 2 };
        let place = i.with(|i| stand(s, &What::Item(i.id.clone()), i.near.as_deref(), at.get(), z));
        format!("{place}; cursor: grab")
    };
    // Đang kéo tay nắm thì theo bản tạm.
    let pulled = Memo::new(move |_| s.size.with(|x| x.as_ref().filter(|x| x.0 == me()).map(|x| (x.1, x.2))));
    let fixed = calc(move || pulled.with(Option::is_some) || i.with(|i| i.fixed));
    let width = calc(move || pulled.get().map_or(i.with(|i| i.w), |x| x.0));
    let height = calc(move || pulled.get().map_or(i.with(|i| i.h), |x| x.1));
    let still = calc(move || note && !editing.get());
    let write = calc(move || note && editing.get());
    // Trên máy tính, tờ đang gõ có sẵn dải nắm và nút xóa của nó.
    let has_cross = calc(move || !note || (s.phone && editing.get()));
    let near = calc(move || editing.get() || (!finger && s.hover_item.with(|x| x.as_ref() == Some(&me())) && s.drag.with(|d| matches!(d, None | Some(What::Size(_))))));
    let shown = calc(move || i.with(|i| if i.text.is_empty() { t!("Viết ghi chú").to_owned() } else { i.text.clone() }));
    let tall = calc(move || height.get() + if fixed.get() { 0.0 } else { 14.0 });
    let enter = move |_| {
        if !finger {
            s.hover_item.set(Some(me()));
        }
    };
    let leave = move |_| {
        if !finger {
            s.hover_item.set(None);
        }
    };
    let press = move |_| s.tap(|| s.write_item(me()));
    // Tờ giấy và dải màu của nó, theo mặt canvas.
    let paints = Memo::new(move |_| s.plan.with(|p| p.items.get(&me()).map(|r| (*r, p.paints(r)))).unwrap_or_default());
    let above = move || paints.with(|(r, bar)| bar.y < r.y);
    let beside = move || {
        let (r, bar) = paints.get();
        // Tờ giấy tự dài theo chữ, nên đứng dưới thì tính từ mép dưới thật của nó.
        let y = if above() { format!("top: {}px", bar.y - r.y) } else { format!("top: calc(100% + {}px)", bar.y - r.b()) };
        format!("position: absolute; left: {}px; {y}; width: {}px; display: flex; justify-content: center; cursor: default", bar.x - r.x, bar.w)
    };
    let point = calc(move || if above() { "down" } else { "up" });
    let tip = calc(move || paints.with(|(r, bar)| format!("left: calc(50% + {}px)", r.cx() - bar.cx() - 10.0)));
    let on_size = On::from(move |(w, h): (f64, f64)| {
        let art = i.with_untracked(|i| i.art.clone());
        if w > 0.0 && s.ratios.with_untracked(|r| r.get(&art) != Some(&(h / w))) {
            s.ratios.update(|r| {
                r.insert(art, h / w);
            });
        }
    });
    let on_text = On::from(move |t| s.type_in(Field::Pin(me()), t));
    let wipe = if s.phone { On::default() } else { On::from(move |_| s.drop_item(me(), true)) };
    let hit = if finger { 44.0 } else { 34.0 };
    let remove = if note { t!("Xóa ghi chú") } else { t!("Xóa ảnh") };
    let tools = move |place: String| {
        calc(move || {
            let near = near.get();
            format!("position: absolute; {place}; opacity: {}; pointer-events: {}; transition: opacity .15s ease", u8::from(near), if near { "auto" } else { "none" })
        })
    };
    let cross = tools("right: -14px; top: -14px".into());
    let corner = tools(format!("right: -{0}px; bottom: -{0}px; width: {hit}px; height: {hit}px; display: flex; align-items: center; justify-content: center; cursor: nwse-resize; touch-action: none", hit / 2.0 - 2.0));
    let stretch = move |e: ev::PointerEvent| {
        e.stop_propagation();
        s.grab(&e, Some(What::Size(me())));
    };
    view! {
        <div data-move data-thing=at!(i.id) on:pointerdown=move |e| s.grab(&e, Some(What::Item(me()))) on:contextmenu=move |e| item_menu(s, &e, me()) on:mouseenter=enter on:mouseleave=leave style=look>
            <Show when=yes!(still)>
                <div on:click=press>
                    <Sticky text=shown hue=sig!(i.hue) width=width height=height fixed=fixed tilt=sig!(i.tilt) font=16.0 />
                </div>
            </Show>
            <Show when=yes!(write)>
                <Sticky text=sig!(i.text) hue=sig!(i.hue) width=width height=tall fixed=fixed font=16.0 on_text=on_text on_remove=wipe />
                // Chọn màu mà con trỏ vẫn ở trong tờ giấy, nên gõ tiếp được ngay và bàn phím không cụp xuống.
                <div data-fixed on:mousedown=|e: ev::MouseEvent| e.prevent_default() style=beside>
                    <div style="animation: bz-fade .16s ease">
                        <FloatBar label=t!("Màu ghi chú") point=point tip=tip>
                            <ColorPick hue=sig!(i.hue) on_pick=On::from(move |h| s.paint_note(me(), to_hue(h))) phone=finger />
                        </FloatBar>
                    </div>
                </div>
            </Show>
            <Show when=move || !note>
                <div on:click=press>
                    <HabitPhoto art=sig!(i.art) title=sig!(i.text) width=width tilt=sig!(i.tilt) editing=editing on_size=on_size on_text=on_text />
                </div>
            </Show>
            <Show when=yes!(has_cross)>
                <div data-fixed style=move || cross.get()>
                    <IconButton icon="x" label=remove size=hit glyph=16.0 w=3.0 on_press=On::from(move |_| s.drop_item(me(), note)) />
                </div>
            </Show>
            <div data-grip title=t!("Kéo để đổi cỡ") on:pointerdown=stretch style=move || corner.get()>
                <span style="width: 16px; height: 16px; box-sizing: border-box; background: var(--paper); border: 3px solid var(--blue); border-radius: 5px" />
            </div>
        </div>
    }
}

/// Bóng của món đang kéo từ khay ra.
#[component]
pub fn Lifted() -> impl IntoView {
    let s = State::here();
    let is = move |what: What| calc(move || s.drag.with(|d| d.as_ref() == Some(&what)));
    let (habit, section, note, photo) = (is(What::Habit), is(What::Section), is(What::Note), is(What::Photo));
    let lifting = calc(move || habit.get() || section.get() || note.get() || photo.get());
    let hue = calc(move || s.over.with(|o| o.as_ref().and_then(|id| s.scene.with(|x| x.group(id).map(|g| g.hue.as_str())))).unwrap_or("coral"));
    let look = move || {
        let (x, y) = s.pull.get();
        // To đúng bằng lúc đã nằm trên canvas.
        format!("position: absolute; z-index: 8; left: 0; top: 0; transform: translate({x}px, {y}px) scale({}); pointer-events: none", s.camera.get().zoom / 100.0)
    };
    view! {
        <Show when=yes!(lifting)>
            <div style=look>
                <div style="position: absolute; transform: translate(-50%, -50%)">
                    <Show when=yes!(habit)>
                        <div style="position: relative; width: 104px; height: 104px">
                            <div style="position: absolute; left: 52px; top: 52px">
                                <HabitBubble title=t!("Habit mới") times=0.0 size=52.0 icon="leaf" hue=hue ring=false ghost=true center=true />
                            </div>
                        </div>
                    </Show>
                    <Show when=yes!(section)>
                        <SectionPill title=t!("Section mới") hue="mint" />
                    </Show>
                    <Show when=yes!(note)>
                        <Sticky text=t!("Ghi chú") hue="yellow" width=178.0 height=110.0 tilt=-4.0 font=16.0 />
                    </Show>
                    <Show when=yes!(photo)>
                        <HabitPhoto art="plant" title=t!("Ảnh") />
                    </Show>
                </div>
            </div>
        </Show>
    }
}
