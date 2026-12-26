//! Từ PriorityMap.dc.html của bản vẽ.
use super::dom::{focus, near as touched, on_resize, scale_of};
use super::map::{Area, DOT, Fan, MapDot, MapGroup, PACK, Pack, Px, Seats, packs, round, toward};
use crate::prelude::*;
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use wasm_bindgen::JsCast;

/// Thẻ đang giải thích một chấm, hay một nhóm chấm (nhận ra bằng chấm đầu tiên).
#[derive(Clone, PartialEq)]
enum At {
    Dot(Id),
    Pack(Id),
}

/// Một dòng trong bảng chú thích màu.
#[derive(Clone, PartialEq)]
struct Key {
    group: MapGroup,
    count: usize,
    hollow: bool,
}

/// Một dòng nhỏ trong thẻ: Tag, hoặc tên một việc của nhóm.
#[derive(Clone, PartialEq)]
struct Note {
    title: String,
    icon: String,
    hue: Word,
    ink: String,
}

#[component]
pub fn PriorityMap(
    #[prop(into, optional)] tasks: Signal<Vec<MapDot>>,
    #[prop(into, optional)] groups: Signal<Vec<MapGroup>>,
    #[prop(into, default = "section".into())] by: Signal<String>,
    /// Đang xem nơi nào. Sang nơi khác thì xếp lại chỗ cho các việc chưa được đặt.
    #[prop(into, optional)]
    scope: Signal<String>,
    #[prop(into, optional)] over: Signal<String>,
    #[prop(into, optional)] dragging: Signal<bool>,
    #[prop(into, optional)] slim: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Con trỏ đang ở chỗ nào trên bản đồ khi kéo, mỗi trục từ 0 tới 1.
    #[prop(into, optional)]
    on_aim: On<Spot>,
    #[prop(into, optional)] on_open: On<Id>,
    #[prop(into, optional)] on_grab: On<(Id, ev::PointerEvent)>,
    #[prop(into, default = t!("Chưa có chấm nào. Thêm một việc là có chấm đầu tiên.").into())] empty_text: Signal<String>,
) -> impl IntoView {
    let size = RwSignal::new((868.0, 620.0));
    let glide = RwSignal::new(false);
    let tip = RwSignal::new(None::<At>);
    let (hot, pin) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    let fan = RwSignal::new(None::<Id>);
    let aim = RwSignal::new(None::<Spot>);
    let keys_open = RwSignal::new(false);
    let last = RwSignal::new(None::<Id>);
    // Tay cầm lệch tâm chấm bao nhiêu, để chấm không nhảy khi bắt đầu kéo.
    let grip = StoredValue::new(Px::default());
    let (gone, calmly) = (StoredValue::new(None::<TimeoutHandle>), StoredValue::new(None::<TimeoutHandle>));
    let after = |slot: StoredValue<Option<TimeoutHandle>>, ms: u64, f: Option<Box<dyn Fn()>>| {
        // Bản đồ đã bị gỡ thì thôi, đừng hẹn thêm giờ.
        let Some(old) = slot.try_update_value(Option::take) else { return };
        if let Some(old) = old {
            old.clear();
        }
        if let Some(f) = f {
            slot.set_value(set_timeout_with_handle(f, Duration::from_millis(ms)).ok());
        }
    };
    on_cleanup(move || {
        after(gone, 0, None);
        after(calmly, 0, None);
    });

    let plane = NodeRef::<html::Div>::new();
    // Đổi cỡ thì chấm nhảy thẳng tới chỗ mới; chỉ lướt khi việc đổi Priority, Effort hoặc khi nhóm tách ra.
    on_resize(plane, move |el| {
        let now = (el.offset_width() as f64, el.offset_height() as f64);
        if now.0 == 0.0 || (now == size.get_untracked() && glide.get_untracked()) {
            return;
        }
        size.set(now);
        glide.set(false);
        after(calmly, 120, Some(Box::new(move || glide.set(true))));
    });

    let seats = Memo::new(move |old: Option<&Seats>| tasks.with(|t| old.unwrap_or(&Seats::default()).next(t, &scope.get())));
    let held = Memo::new(move |_| tasks.with(|t| t.iter().find(|t| t.lifted).map(|t| t.id.clone())));
    let area = calc(move || Area::of(size.get().0, size.get().1));
    let homes = Memo::new(move |_| {
        let area = area.get();
        tasks.with(|t| seats.with(|s| t.iter().map(|t| (t.id.clone(), area.px(s.home(t)))).collect::<Vec<_>>()))
    });
    let packed = Memo::new(move |_| {
        let held = held.get();
        let still: HashSet<Id> = tasks.with(|t| t.iter().filter(|t| !t.done && Some(&t.id) != held.as_ref()).map(|t| t.id.clone()).collect());
        packs(&homes.with(|h| h.iter().filter(|h| still.contains(&h.0)).cloned().collect::<Vec<_>>()))
    });
    let open = Memo::new(move |_| {
        let id = fan.get()?;
        let (w, h) = size.get();
        packed.with(|p| p.iter().find(|p| p.ids.contains(&id)).map(|p| Fan::of(p, w, h)))
    });
    let closed = Memo::new(move |_| {
        let id = fan.get();
        packed.with(|p| p.iter().filter(|p| !id.as_ref().is_some_and(|id| p.ids.contains(id))).cloned().collect::<Vec<_>>())
    });
    let in_map = calc(move || if dragging.get() && over.with(|o| o == "cell:map") { aim.get() } else { None });
    // Mỗi việc đang đứng ở đâu, và có đang nằm trong một vòng số hay không.
    let places = Memo::new(move |_| {
        let mut at: HashMap<Id, (Px, bool)> = homes.with(|h| h.iter().map(|(id, p)| (id.clone(), (*p, false))).collect());
        closed.with(|c| at.extend(c.iter().flat_map(|c| c.ids.iter().map(|id| (id.clone(), (Px { x: c.x, y: c.y }, true))))));
        open.with(|f| at.extend(f.iter().flat_map(|f| f.at.iter().map(|(id, p)| (id.clone(), (*p, false))))));
        if let Some((id, s)) = held.get().zip(in_map.get()) {
            at.insert(id, (area.get().px(s), false));
        }
        at
    });
    let shown = move || {
        let places = places.get_untracked();
        homes.with_untracked(|h| h.iter().filter_map(|(id, _)| places.get(id).filter(|p| !p.1).map(|p| (id.clone(), p.0))).collect::<Vec<_>>())
    };
    Effect::new(move || {
        if !dragging.get() {
            aim.set(None);
        }
    });

    let used = Memo::new(move |_| {
        let mut seen = HashSet::new();
        groups.with(|g| {
            g.iter()
                .map(|g| Key { count: tasks.with(|t| t.iter().filter(|t| t.group == g.id).count()), hollow: false, group: g.clone() })
                .filter(|k| k.count > 0)
                // Hai nhóm trùng màu thì nhóm sau là chấm rỗng, để nhìn là phân biệt được.
                .map(|k| Key { hollow: !seen.insert(k.group.hue), ..k })
                .collect::<Vec<_>>()
        })
    });
    let ink = move |group: &str, thick: u8| {
        if used.with(|u| u.iter().any(|k| k.hollow && k.group.id == group)) {
            format!("background: var(--paper); box-shadow: inset 0 0 0 2px var(--edge), inset 0 0 0 {thick}px var(--face)")
        } else {
            "background: var(--face); box-shadow: inset 0 0 0 2px var(--edge)".into()
        }
    };
    let has_key = calc(move || used.with(|u| u.len() > 1));
    let lit = Memo::new(move |_| {
        let known = |id: &String| used.with(|u| u.iter().any(|k| k.group.id == *id));
        if has_key.get() { [hot.get(), pin.get()].into_iter().find(known).unwrap_or_default() } else { String::new() }
    });

    let look_at = move |to: At| {
        if !phone.get_untracked() {
            after(gone, 0, None);
            if tip.with_untracked(|t| t.as_ref() != Some(&to)) {
                tip.set(Some(to));
            }
        }
    };
    let leave = move || after(gone, 90, Some(Box::new(move || tip.set(None))));
    let blank = move |e: ev::PointerEvent| {
        if phone.get_untracked() && keys_open.get_untracked() {
            keys_open.set(false);
        }
        if fan.with_untracked(Option::is_some) && touched(&e, "button,[data-fan]").is_none() {
            fan.set(None);
        }
    };
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() != "Escape" || (fan.with_untracked(Option::is_none) && !keys_open.get_untracked()) {
            return;
        }
        e.stop_propagation();
        let first = fan.get_untracked();
        fan.set(None);
        keys_open.set(false);
        tip.set(None);
        request_animation_frame(move || {
            let ring = first.zip(plane.try_get_untracked().flatten()).and_then(|(id, p)| {
                let all = p.query_selector_all("[data-pack]").ok()?;
                (0..all.length()).filter_map(|i| all.get(i)?.dyn_into::<web_sys::HtmlElement>().ok()).find(|b| b.get_attribute("data-first").as_deref() == Some(&*id))
            });
            if let Some(b) = ring {
                focus(&b);
            }
        });
    };
    // Con trỏ đang ở đâu trong bản đồ, theo px của bản đồ dù trang có bị phóng to.
    let inside = move |e: &ev::PointerEvent| {
        let el = plane.get_untracked()?;
        let (r, k) = (el.get_bounding_client_rect(), scale_of(&el));
        Some(Px { x: (e.client_x() as f64 - r.left()) / k, y: (e.client_y() as f64 - r.top()) / k })
    };
    let aim_at = move |e: ev::PointerEvent| {
        if let Some(p) = inside(&e).filter(|_| dragging.get_untracked()) {
            let off = if held.with_untracked(Option::is_some) { grip.get_value() } else { Px::default() };
            let to = area.get_untracked().spot(p.x - off.x, p.y - off.y);
            on_aim.call(to);
            aim.set(Some(to));
        }
    };

    let tip_task = Memo::new(move |_| {
        let Some(At::Dot(id)) = tip.get().filter(|_| !dragging.get()) else { return None };
        let seen = places.with(|p| p.get(&id).is_some_and(|p| !p.1));
        tasks.with(|t| t.iter().find(|t| t.id == id).filter(|_| seen).cloned())
    });
    let tip_pack = Memo::new(move |_| {
        let Some(At::Pack(id)) = tip.get().filter(|_| !dragging.get()) else { return None };
        closed.with(|c| c.iter().find(|c| c.ids.first() == Some(&id)).cloned())
    });
    let stop = Memo::new(move |_| {
        let free = |id: &Id| places.with(|p| p.get(id).is_some_and(|p| !p.1));
        last.get().filter(free).or_else(|| tasks.with(|t| t.iter().filter(|t| t.selected).chain(t.iter()).map(|t| &t.id).find(|id| free(id)).cloned()))
    });
    let rows = calc(move || {
        let row = seats.with(|s| s.row.clone());
        tasks.with(|t| row.iter().filter_map(|id| t.iter().find(|t| t.id == *id).cloned()).collect::<Vec<_>>())
    });
    let place = move |d: Signal<MapDot>| Memo::new(move |_| places.with(|p| d.with(|d| p.get(&d.id).copied()).unwrap_or_default()));
    let is_tip = move |id: &Id| tip_task.with(|t| t.as_ref().is_some_and(|t| t.id == *id));
    let is_held = move |id: &Id| held.with(|h| h.as_ref() == Some(id));
    let spot_css = move |d: MapDot, (q, packed): (Px, bool)| {
        let hit = if phone.get() { 42.0 } else { 34.0 };
        let mine = is_held(&d.id);
        let z = if mine {
            7
        } else if open.with(|f| f.as_ref().is_some_and(|f| f.at.iter().any(|a| a.0 == d.id))) {
            4
        } else if d.selected || is_tip(&d.id) {
            3
        } else {
            2
        };
        let packed = if packed { "; pointer-events: none; visibility: hidden" } else { "" };
        let move_ = if mine && in_map.get().is_some() {
            "; pointer-events: none"
        } else if glide.get() {
            "; transition: left .24s ease, top .24s ease"
        } else {
            ""
        };
        format!("left: {}px; top: {}px; width: {hit}px; height: {hit}px; z-index: {z}{packed}{move_}", q.x - hit / 2.0, q.y - hit / 2.0)
    };
    let look_css = move |d: MapDot| {
        let (mine, up, here) = (is_held(&d.id), is_tip(&d.id), in_map.get().is_some());
        let ring = if d.selected || mine { ", 0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "" };
        let far = lit.with(|l| !l.is_empty() && *l != d.group) && !up && !(phone.get() && mine);
        let fade = match (mine && !here || d.done, far) {
            (true, _) => 0.3,
            (_, true) => 0.16,
            _ => 1.0,
        };
        let big = if d.done { 0.6 } else if up || (mine && here) { 1.25 } else { 1.0 };
        format!("width: {DOT}px; height: {DOT}px; {}{ring}; opacity: {fade}; transform: scale({big})", ink(&d.group, 7))
    };
    let id = |d: Signal<MapDot>| d.with_untracked(|d| d.id.clone());
    let fan_css = move || open.with(|f| f.as_ref().map(|f| format!("left: {}px; top: {}px; width: {}px; height: {}px", f.x - f.r, f.y - f.r, f.r * 2.0, f.r * 2.0)).unwrap_or_default());
    let say = |d: MapDot| [d.title.as_str(), d.priority.label(), d.effort.label(), &d.date, &d.place].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
    let down = move |d: Signal<MapDot>, at: Memo<(Px, bool)>| move |e: ev::PointerEvent| {
        let q = at.get_untracked().0;
        grip.set_value(inside(&e).map(|p| Px { x: p.x - q.x, y: p.y - q.y }).unwrap_or_default());
        aim.set(None);
        on_grab.call((d.with_untracked(|d| d.id.clone()), e));
    };
    let press = move |d: Signal<MapDot>| move |_: ev::MouseEvent| {
        let id = d.with_untracked(|d| d.id.clone());
        after(gone, 0, None);
        tip.set(None);
        last.set(Some(id.clone()));
        on_open.call(id);
    };
    let step = move |at: Memo<(Px, bool)>| move |e: ev::KeyboardEvent| {
        let dir = match e.key().as_str() {
            "ArrowLeft" => (-1.0, 0.0),
            "ArrowRight" => (1.0, 0.0),
            "ArrowUp" => (0.0, -1.0),
            "ArrowDown" => (0.0, 1.0),
            _ => return,
        };
        e.prevent_default();
        let dots = shown();
        let next = toward(at.get_untracked().0, dir, &dots).zip(plane.get_untracked());
        let dot = next.and_then(|(id, p)| p.query_selector(&format!("[data-task=\"{id}\"]")).ok().flatten());
        if let Some(b) = dot.and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok()) {
            focus(&b);
        }
    };
    let first = |k: Signal<Pack>| k.with(|k| k.ids.first().cloned().unwrap_or_default());
    let peek_pack = move |k: Signal<Pack>| look_at(At::Pack(first(k)));
    let split = move |k: Signal<Pack>| {
        after(gone, 0, None);
        fan.set(Some(first(k)));
        tip.set(None);
        last.set(Some(first(k)));
    };
    let pack_css = move |k: Signal<Pack>| {
        let k = k.get();
        let mine = |f: &dyn Fn(&MapDot) -> bool| tasks.with(|t| t.iter().any(|t| k.ids.contains(&t.id) && f(t)));
        let far = lit.with(|l| !l.is_empty() && !mine(&|t| t.group == *l));
        let up = tip_pack.with(|p| p.as_ref().is_some_and(|p| p.ids == k.ids));
        let ring = if mine(&|t| t.selected) { "; box-shadow: 0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "" };
        format!(
            "left: {}px; top: {}px; width: {PACK}px; height: {PACK}px; z-index: {}; opacity: {}; background: transparent; transition: transform .14s ease, opacity .18s ease; transform: scale({}){ring}",
            k.x - PACK / 2.0,
            k.y - PACK / 2.0,
            if up { 4 } else { 2 },
            if far { 0.25 } else { 1.0 },
            if up { 1.1 } else { 1.0 }
        )
    };
    // Thẻ nằm dưới hay trên điểm, bên nào rộng hơn, và không tràn ra ngoài bản đồ.
    let near = move |q: Px, r: f64| {
        let (w, h) = size.get();
        let left = round((q.x - 132.0).min(w - 264.0).max(0.0));
        if q.y < h / 2.0 { format!("left: {left}px; top: {}px", round(q.y + r)) } else { format!("left: {left}px; bottom: {}px", round(h - q.y + r)) }
    };
    let tip_spot = calc(move || {
        if let Some(p) = tip_pack.get() {
            return near(Px { x: p.x, y: p.y }, PACK / 2.0 + 10.0);
        }
        let Some(id) = tip_task.with(|t| t.as_ref().map(|t| t.id.clone())) else { return String::new() };
        match open.get().filter(|f| f.at.iter().any(|a| a.0 == id)) {
            Some(f) => near(Px { x: f.x, y: f.y }, f.r + 8.0),
            None => near(places.with(|p| p.get(&id).map(|p| p.0).unwrap_or_default()), DOT / 2.0 + 12.0),
        }
    });
    let one = calc(move || tip_task.get().unwrap_or_default());
    let tip_ink = calc(move || tip_task.with(|t| t.as_ref().map(|t| ink(&t.group, 4)).unwrap_or_default()));
    let tip_tags = calc(move || one.get().tags.into_iter().map(|t| Note { title: t.name, icon: t.icon, hue: t.hue.as_str(), ink: String::new() }).collect::<Vec<_>>());
    let names = calc(move || {
        let ids = tip_pack.with(|p| p.as_ref().map(|p| p.ids.clone()).unwrap_or_default());
        tasks.with(|t| ids.iter().take(6).filter_map(|id| t.iter().find(|t| t.id == *id)).map(|t| Note { title: t.title.clone(), icon: String::new(), hue: t.hue, ink: ink(&t.group, 4) }).collect::<Vec<_>>())
    });
    let more = calc(move || {
        let rest = tip_pack.with(|p| p.as_ref().map_or(0, |p| p.ids.len().saturating_sub(6)));
        t!("{}Bấm để tách ra", if rest > 0 { t!("và {rest} việc nữa. ", rest) } else { String::new() })
    });

    let aim_px = calc(move || in_map.get().map(|s| area.get().px(s)).unwrap_or_default());
    let fresh = calc(move || held.with(Option::is_none));
    let aim_mark = calc(move || mark(in_map.get().unwrap_or_default()));
    let aim_tag = calc(move || {
        let (q, (w, h)) = (aim_px.get(), size.get());
        let side = if q.x > w - 210.0 { format!("right: {}px", w - q.x + 28.0) } else { format!("left: {}px", q.x + 28.0) };
        format!("top: {}px; {side}", (q.y - 20.0).min(h - 40.0).max(0.0))
    });
    let axis = calc(move || {
        let a = area.get();
        Px { x: round(a.l + a.w / 2.0), y: round(a.t + a.h / 2.0) }
    });
    // Mỗi góc một màu nền nhạt để chấm vẫn nổi. Đang kéo thì góc sắp thả vào đậm lên.
    let zone = move |i: usize| {
        let c = axis.get();
        let on = in_map.get().is_some_and(|s| i == usize::from(s.y >= 0.5) * 2 + usize::from(s.x >= 0.5));
        let across = if i % 2 == 1 { format!("left: {}px; right: 0", c.x + 11.0) } else { format!("left: 0; width: {}px", c.x - 11.0) };
        let along = if i > 1 { format!("top: {}px; bottom: 0", c.y + 11.0) } else { format!("top: 0; height: {}px", c.y - 11.0) };
        let (bg, line, ink) = if on { ("--halo", 4, "--light") } else { ("--tint", 2, "--halo") };
        format!("{across}; {along}; background-color: var({bg}); box-shadow: inset 0 0 0 {line}px var({ink})")
    };

    let by_text = calc(move || t!("Màu theo {}", by.get()));
    let pinned = calc(move || pin.with(|p| !p.is_empty()) && lit.with(|l| !l.is_empty()));
    let key_edge = calc(move || if pinned.get() { "#4cc3ff" } else { "var(--line)" });
    let key_face = calc(move || if pinned.get() { "var(--sky)" } else { "var(--paper)" });
    let key_word = calc(move || slim.get() && !phone.get());
    let key_tall = calc(move || if phone.get() { 42 } else { 34 });
    let lowest = calc(move || if phone.get() { 0 } else { 420 });
    let wide = calc(move || !slim.get() || phone.get());
    let key_open = calc(move || !slim.get() || keys_open.get());
    let key_box = calc(move || {
        if slim.get() {
            // Bản đồ hẹp thì nút này xuống dưới một hàng, không đè lên chữ "Quan trọng".
            let top = if key_word.get() && size.get().0 < 560.0 { 38 } else { 8 };
            format!("position: absolute; z-index: 10; right: 8px; top: {top}px; max-height: calc(100% - {}px); display: flex; flex-direction: column; align-items: flex-end; gap: 6px", top + 8)
        } else {
            "flex: none; width: 206px; min-height: 0; display: flex; flex-direction: column".to_owned()
        }
    });
    let empty = calc(move || tasks.with(Vec::is_empty));
    let key_on = move |k: Signal<Key>| calc(move || pin.with(|p| k.with(|k| *p == k.group.id)));
    let key_css = move |k: Signal<Key>| {
        if key_on(k).get() {
            "background: var(--sky); box-shadow: inset 0 0 0 2px #4cc3ff".to_owned()
        } else {
            format!("background: {}", if hot.with(|h| k.with(|k| *h == k.group.id)) { "var(--dock)" } else { "transparent" })
        }
    };
    let warm = move |k: Signal<Key>| hot.set(k.with_untracked(|k| k.group.id.clone()));
    let cool = move || hot.set(String::new());
    view! {
        <div>
            <div role="group" aria-label=t!("Bản đồ task theo Priority và Effort") on:keydown=on_key style=css!("width: 100%; height: 100%; min-height: {}px; box-sizing: border-box; display: flex; gap: 24px; position: relative", lowest)>
                <div node_ref=plane data-plane data-drop="cell:map" on:pointermove=aim_at on:pointerdown=blank style="flex: 1; min-width: 0; position: relative">
                    {["mint", "yellow", "sky", "grape"].into_iter().enumerate().map(|(i, hue)| view! {
                        <span aria-hidden="true" data-zone data-hue=hue style=move || format!("position: absolute; border-radius: 24px; pointer-events: none; transition: background-color .16s ease, box-shadow .16s ease; {}", zone(i)) />
                    }).collect_view()}
                    <span aria-hidden="true" style=css!("position: absolute; left: {}px; top: 12px; bottom: 0; width: 4px; margin-left: -2px; border-radius: 2px; background: var(--axis); pointer-events: none", axis.x) />
                    <span aria-hidden="true" style=css!("position: absolute; left: {}px; top: 2px; width: 0; height: 0; margin-left: -8px; border-left: 8px solid transparent; border-right: 8px solid transparent; border-bottom: 12px solid var(--axis); pointer-events: none", axis.x) />
                    <span aria-hidden="true" style=css!("position: absolute; left: 0; right: 10px; top: {}px; height: 4px; margin-top: -2px; border-radius: 2px; background: var(--axis); pointer-events: none", axis.y) />
                    <span aria-hidden="true" style=css!("position: absolute; right: 0; top: {}px; width: 0; height: 0; margin-top: -8px; border-top: 8px solid transparent; border-bottom: 8px solid transparent; border-left: 12px solid var(--axis); pointer-events: none", axis.y) />
                    <span style=css!("position: absolute; left: {}px; top: 11px; margin-left: 27px; font-size: 15px; line-height: 20px; font-weight: 800; color: var(--ink-2); white-space: nowrap; pointer-events: none", axis.x)>
                        {t!("Quan trọng")}
                    </span>
                    <span style=css!("position: absolute; right: 18px; top: {}px; margin-top: 21px; font-size: 15px; line-height: 20px; font-weight: 800; color: var(--ink-2); white-space: nowrap; pointer-events: none", axis.y)>
                        "Effort"
                    </span>
                    <Show when=yes!(open)>
                        <span aria-hidden="true" data-fan style=move || format!("position: absolute; z-index: 3; box-sizing: border-box; border-radius: 50%; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 5px; {}", fan_css()) />
                    </Show>
                    <Each list=closed key=|_, k| k.ids.first().cloned() let:k>
                        <button type="button" data-pack data-first=move || first(k) aria-label=move || t!("{} việc ở gần nhau. Bấm để tách ra", k.with(|k| k.ids.len())) aria-expanded="false" on:click=move |_| split(k) on:pointerenter=move |_| peek_pack(k) on:pointerleave=move |_| leave() on:focusin=move |_| peek_pack(k) on:focusout=move |_| leave() style=move || format!("position: absolute; padding: 0; border: 0; border-radius: 50%; display: flex; align-items: center; justify-content: center; cursor: pointer; {}", pack_css(k))>
                            <span style="width: 100%; height: 100%; box-sizing: border-box; border-radius: 50%; background: var(--paper); border: 2px solid var(--idle); border-bottom-width: 5px; display: flex; align-items: center; justify-content: center; font: 800 22px/1 Nunito, sans-serif; color: var(--ink)">
                                <span>{move || k.with(|k| k.ids.len())}</span>
                            </span>
                        </button>
                    </Each>
                    <Each list=rows key=|_, d| d.id.clone() let:d>
                        {let at = place(d);
                        view! {
                            <button type="button" data-grab data-task=at!(d.id) data-hue=at!(d.hue) tabindex=move || if stop.with(|s| d.with(|d| s.as_ref() == Some(&d.id))) { 0 } else { -1 } aria-hidden=move || at.get().1.then_some("true") aria-label=move || say(d.get()) on:pointerdown=down(d, at) on:click=press(d) on:pointerenter=move |_| look_at(At::Dot(id(d))) on:pointerleave=move |_| leave() on:focusin=move |_| { look_at(At::Dot(id(d))); last.set(Some(id(d))) } on:focusout=move |_| leave() on:keydown=step(at) style=move || format!("position: absolute; padding: 0; border: 0; border-radius: 50%; background: transparent; display: flex; align-items: center; justify-content: center; cursor: grab; touch-action: none; {}", spot_css(d.get(), at.get()))>
                                <span style=move || format!("box-sizing: border-box; border-radius: 50%; transition: transform .14s ease, opacity .18s ease; {}", look_css(d.get())) />
                            </button>
                        }}
                    </Each>
                    <Show when=yes!(in_map)>
                        <Show when=yes!(fresh)>
                            <span aria-hidden="true" style=css!("position: absolute; z-index: 7; width: 28px; height: 28px; margin: -14px 0 0 -14px; box-sizing: border-box; border-radius: 50%; background: var(--press); border: 3px dashed var(--blue); pointer-events: none; left: {}px; top: {}px", aim_px.x, aim_px.y) />
                        </Show>
                        <div aria-live="polite" style=css!("position: absolute; z-index: 8; height: 40px; box-sizing: border-box; padding: 0 12px; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 13px; display: flex; align-items: center; gap: 12px; white-space: nowrap; pointer-events: none; animation: bz-fade .14s ease; {}", aim_tag)>
                            <PriorityFlag priority=calc(move || aim_mark.get().0.as_str()) />
                            <EffortTag effort=calc(move || aim_mark.get().1.label()) />
                        </div>
                    </Show>
                    <Show when=yes!(empty)>
                        <span style="position: absolute; left: 8px; right: 8px; top: 50%; margin-top: -52px; text-align: center; font-size: 15px; font-weight: 700; color: var(--ink-3); pointer-events: none">
                            <span style="padding: 4px 10px; background: var(--page); border-radius: 10px">
                                <span>{txt!(empty_text)}</span>
                            </span>
                        </span>
                    </Show>
                    <Show when=move || tip_task.with(Option::is_some) || tip_pack.with(Option::is_some)>
                        <div role="tooltip" style=css!("position: absolute; z-index: 9; width: 264px; box-sizing: border-box; padding: 11px 14px 12px; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 5px solid var(--line-2); border-radius: 16px; display: flex; flex-direction: column; gap: 8px; pointer-events: none; animation: bz-fade .14s ease; {}", tip_spot)>
                            <Show when=yes!(tip_task)>
                                <span style="font-size: 16px; line-height: 1.3; font-weight: 800; color: var(--ink); text-wrap: pretty; overflow-wrap: anywhere">
                                    <span>{txt!(one.title)}</span>
                                </span>
                                <div style="display: flex; flex-wrap: wrap; gap: 6px 12px">
                                    <PriorityFlag priority=calc(move || one.with(|t| t.priority.as_str())) />
                                    <EffortTag effort=calc(move || one.with(|t| t.effort.label())) />
                                    <Show when=yes!(one.date)>
                                        <DateTag date=sig!(one.date) />
                                    </Show>
                                </div>
                                <div data-hue=at!(one.hue) style="display: flex; align-items: center; gap: 7px; font-size: 13px; line-height: 1.3; font-weight: 800; color: var(--ink-2)">
                                    <span aria-hidden="true" style=css!("flex: none; width: 14px; height: 14px; border-radius: 50%; {}", tip_ink) />
                                    <span style="min-width: 0">
                                        <span>{txt!(one.place)}</span>
                                    </span>
                                </div>
                                <Show when=yes!(tip_tags)>
                                    <div style="display: flex; flex-wrap: wrap; gap: 6px">
                                        <Each list=tip_tags key=|i, _| i let:g>
                                            <span data-hue=at!(g.hue) style="height: 26px; padding: 0 9px 0 7px; border-radius: 9px; background: var(--halo); display: flex; align-items: center; gap: 5px; font-size: 13px; line-height: 1; font-weight: 800; color: var(--tink); white-space: nowrap">
                                                <Icon icon=sig!(g.icon) size=14.0 fill="var(--fill)" stroke="var(--tink)" w=2.2 />
                                                <span>{txt!(g.title)}</span>
                                            </span>
                                        </Each>
                                    </div>
                                </Show>
                            </Show>
                            <Show when=yes!(tip_pack)>
                                <Each list=names key=|i, _| i let:n>
                                    <div data-hue=at!(n.hue) style="display: flex; align-items: center; gap: 9px; font-size: 15px; line-height: 1.3; font-weight: 800; color: var(--ink)">
                                        <span aria-hidden="true" style=css!("flex: none; width: 14px; height: 14px; border-radius: 50%; {}", n.ink) />
                                        <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                            <span>{txt!(n.title)}</span>
                                        </span>
                                    </div>
                                </Each>
                                <span style="font-size: 13px; line-height: 1.3; font-weight: 700; color: var(--ink-3)">
                                    <span>{txt!(more)}</span>
                                </span>
                            </Show>
                        </div>
                    </Show>
                </div>
                <Show when=yes!(has_key)>
                    <div style=at!(key_box)>
                        <Show when=yes!(phone)>
                            <button type="button" aria-label=at!(by_text) aria-expanded=at!(key_open) on:click=move |_| keys_open.update(|k| *k = !*k) style=css!("width: 44px; height: 44px; padding: 0; box-sizing: border-box; border: 2px solid {}; border-bottom-width: 5px; border-radius: 14px; background: {}; display: flex; align-items: center; justify-content: center; cursor: pointer", key_edge, key_face)>
                                <Icon icon="palette" size=22.0 fill="none" stroke="var(--ink-2)" w=2.3 />
                            </button>
                        </Show>
                        <Show when=yes!(key_word)>
                            <button type="button" aria-expanded=at!(key_open) on:click=move |_| keys_open.update(|k| *k = !*k) style="height: 36px; padding: 0 12px; box-sizing: border-box; border: 2px solid var(--line); border-bottom-width: 4px; border-radius: 12px; background: var(--paper); font: 800 14px/1 Nunito, sans-serif; color: var(--ink-2); white-space: nowrap; cursor: pointer">
                                <span>{txt!(by_text)}</span>
                            </button>
                        </Show>
                        <Show when=yes!(key_open)>
                            <div role="group" aria-label=at!(by_text) data-key style="width: 206px; box-sizing: border-box; padding: 12px 8px 8px; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 18px; display: flex; flex-direction: column; max-height: 100%; overflow-y: auto; overflow-x: hidden">
                                <Show when=yes!(wide)>
                                    <span style="padding: 0 10px 6px; font-size: 13px; line-height: 20px; font-weight: 700; color: var(--ink-3); white-space: nowrap">
                                        <span>{txt!(by_text)}</span>
                                    </span>
                                </Show>
                                <Each list=used key=|_, k| k.group.id.clone() let:k>
                                    {let on = key_on(k);
                                    view! {
                                    <button type="button" data-hue=at!(k.group.hue) aria-pressed=at!(on) on:click=move |_| { pin.set(if on.get_untracked() { String::new() } else { k.with_untracked(|k| k.group.id.clone()) }); cool() } on:pointerenter=move |_| warm(k) on:pointerleave=move |_| cool() on:focusin=move |_| warm(k) on:focusout=move |_| cool() style=move || format!("flex: none; width: 100%; height: 34px; padding: 0 10px; border: 0; border-radius: 11px; display: flex; align-items: center; gap: 10px; text-align: left; font: 800 15px/1.2 Nunito, sans-serif; min-height: {}px; color: var(--ink); cursor: pointer; {}", key_tall.get(), key_css(k))>
                                        <span aria-hidden="true" style=move || format!("flex: none; width: 18px; height: 18px; border-radius: 50%; {}", k.with(|k| ink(&k.group.id, 5))) />
                                        <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                            <span>{txt!(k.group.title)}</span>
                                        </span>
                                        <span style="flex: none; font-size: 13px; color: var(--ink-3)">
                                            <span>{txt!(k.count)}</span>
                                        </span>
                                    </button>
                                    }}
                                </Each>
                            </div>
                        </Show>
                    </div>
                </Show>
            </div>
        </div>
    }
}
