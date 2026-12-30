//! Ghim, kéo và ghi chú dán.

use super::place::{self, Haul, Stage};
use super::state::{Carry, Slot, Stand, State, Thing, pinned_name, point, widget};
use super::tuck::Seat;
use crate::prelude::*;
use blitz_core::Sticky;
use blitz_core::wire::{Adrift, Drift, Edge, Local, WidgetKind};
use std::cell::Cell;
use wasm_bindgen::JsCast;

type Point = (f64, f64);

/// Cầm vào đâu của thứ đang kéo.
struct Grip {
    thing: Thing,
    from: Point,
    /// Chuột cách góc trên trái của khối bao nhiêu, và khối to bao nhiêu.
    at: Point,
    size: Point,
    /// Cầm vào cái tai ở mép, chứ không phải cả khối.
    tab: bool,
    from_bar: bool,
}

impl State {
    // ---- Ghim và kéo

    /// Thứ này nằm ở lớp nào: trên hay dưới các app khác.
    fn is_low(self, thing: &Thing) -> bool {
        let kind = match thing {
            Thing::Widget(k) => *k,
            Thing::Note(_) => WidgetKind::Note,
        };
        !self.widget(kind).options.top
    }

    /// Thứ này rộng bao nhiêu. Widget đang thu nhỏ thì hẹp lại.
    pub(super) fn wide(self, thing: &Thing) -> f64 {
        match thing {
            Thing::Note(id) => self.note_size(id).map_or(place::NOTE, |(wide, _)| wide),
            Thing::Widget(kind) => place::wide_now(&self.widget(*kind)),
        }
    }

    /// Khối đang cao `tall` thì còn cao bao nhiêu khi bị kéo xuống gần đáy màn. Danh sách dài trong nó tự thu theo chỗ
    /// còn lại rồi cuộn, nên phần thu đi không tính là đã bị đẩy ra ngoài mép.
    fn least(self, thing: &Thing, tall: f64) -> f64 {
        match thing {
            Thing::Widget(WidgetKind::Today) => tall.min(place::TODAY.0 + place::TODAY.1),
            Thing::Widget(WidgetKind::Pomo) => tall.min(self.pomo_least()),
            _ => tall,
        }
    }

    /// Cỡ mà người dùng đã kéo cho ghi chú này, vừa với chỗ nó đang đứng. Chưa ai kéo thì không có: tờ giấy tự cao theo chữ.
    pub(super) fn note_size(self, id: &str) -> Option<Point> {
        let now = self.sizing.with(|s| s.as_ref().filter(|(of, _)| of == id).map(|(_, size)| *size));
        let size = now.or_else(|| self.app.local.with(|l| l.sizes.get(id).copied()))?;
        let stage = self.stage.get();
        let room = self.nook(&Thing::Note(id.into())).map_or(stage.h(), |nook| nook.room());
        Some(stage.fit(size, room))
    }

    /// Chỗ đứng của một widget nếu cửa sổ này là nơi vẽ nó. `rows` là số dòng của widget Habit.
    pub fn pin(self, kind: WidgetKind, rows: usize) -> Option<Seat> {
        let (thing, stage) = (Thing::Widget(kind), self.stage.get());
        self.carried(&thing).or_else(|| {
            let w = self.widget(kind);
            let here = w.on && w.desk && self.is_low(&thing) == stage.low && stage.owns(w.at);
            let tall = match kind {
                WidgetKind::Pomo => self.pomo_tall(),
                _ => place::tall(kind, w.fold),
            };
            here.then(|| self.seat(&thing, place::home(kind, rows), w.at, tall))
        })
    }

    /// Như [`State::pin`], cho một ghi chú cao `tall`. Ghi chú đang viết thì luôn nổi lên trên, dù cài đặt là nằm dưới
    /// các app khác.
    pub fn pin_note(self, id: &str, tall: f64) -> Option<Seat> {
        let (thing, stage) = (Thing::Note(id.into()), self.stage.get());
        self.carried(&thing).or_else(|| {
            let at = self.app.local.with(|l| l.pins.get(id).copied())?;
            let mine = self.is_low(&thing) == stage.low || self.picked.with(|p| p.as_deref() == Some(id));
            if !mine || !stage.owns(Some(at)) {
                return None;
            }
            Some(match self.nook(&thing) {
                Some(nook) => self.tucked(&thing, nook, tall),
                None => {
                    let (x, y) = stage.keep(stage.to_ui(at), self.wide(&thing));
                    self.free_at(&thing, place::Spot::Left(x, y))
                }
            })
        })
    }

    pub fn z(self, thing: &Thing) -> u8 {
        let picked = |p: &Option<Id>| matches!(thing, Thing::Note(id) if p.as_ref() == Some(id));
        if self.picked.with(picked) {
            20
        } else if self.top.with(|t| t.as_ref() == Some(thing)) {
            12
        } else {
            11
        }
    }

    pub fn toggle_pin(self, kind: WidgetKind) {
        if self.app.local.with_untracked(|l| widget(l, kind).desk) {
            self.unpin(kind);
            return;
        }
        let at = self.stage.get_untracked().home_at(place::home(kind, 1), untrack(|| self.wide(&Thing::Widget(kind))));
        self.tune(kind, |w| (w.desk, w.at, w.edge) = (true, at, None));
        self.top.set(Some(Thing::Widget(kind)));
    }

    pub fn unpin(self, kind: WidgetKind) {
        let was = self.app.local.with_untracked(|l| widget(l, kind));
        // Không nằm trong thanh thì bỏ khỏi đây là tắt hẳn. Chỗ đứng vẫn được nhớ cho lần bật sau.
        if !was.bar {
            self.tune(kind, |w| w.on = false);
            self.offer_undo(t!("Đã tắt “{}”. Bật lại trong Cài đặt, mục Widget", kind.label()), move || self.tune(kind, |w| w.on = true));
            return;
        }
        self.tune(kind, |w| (w.desk, w.at, w.edge, w.fold) = (false, None, None, false));
        self.offer_undo(t!("Đã bỏ ghim {}", pinned_name(kind)), move || {
            self.tune(kind, |w| (w.desk, w.at, w.edge, w.fold) = (was.desk, was.at, was.edge, was.fold));
        });
    }

    /// Thu nhỏ thành thẻ con, hoặc mở ra lại. Đang trượt ra từ mép thì chỉ cất vào mép: cái tai đã là dạng nhỏ nhất.
    pub fn fold(self, kind: WidgetKind, on: bool) {
        if self.moved.get_value() {
            return;
        }
        if untrack(|| self.widget(kind)).edge.is_some() {
            self.slide_in();
            return;
        }
        let stage = self.stage.get_untracked();
        self.tune(kind, |w| {
            w.fold = on;
            if !on {
                let wide = place::wide_now(w);
                w.at = w.at.map(|at| stage.whole(at, wide));
            }
        });
        self.top.set(Some(Thing::Widget(kind)));
    }

    /// Nhấc một thứ lên để kéo. `from_bar` là nhấc từ thanh ra, không thì là dời chỗ thứ đã ghim.
    pub fn lift(self, thing: Thing, from_bar: bool, e: ev::PointerEvent) {
        let el = |t: Option<web_sys::EventTarget>| t.and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let target = el(e.target());
        let on = |what: &str| target.as_ref().and_then(|t| t.closest(what).ok().flatten()).is_some();
        // Ghi chú trong thanh và thẻ con (`data-grab`) vốn là một nút, bấm hay kéo đều được. Còn lại thì nút là để bấm.
        let on_button = on("button") && !on("[data-grab]");
        if e.button() != 0 || (on_button && !(from_bar && matches!(thing, Thing::Note(_)))) {
            return;
        }
        let from = point(&e);
        let wide = untrack(|| self.wide(&thing));
        let held = el(e.current_target()).filter(|_| !from_bar).and_then(|t| t.closest("[data-pin],[data-note]").ok().flatten());
        let (at, size) = held.map_or((((wide - 40.0).min(120.0), 24.0), (wide, wide / 2.0)), |b| {
            let r = b.get_bounding_client_rect();
            ((from.0 - r.left(), from.1 - r.top()), (wide, untrack(|| self.least(&thing, r.height()))))
        });
        self.carry_off(Grip { thing, from, at, size, tab: false, from_bar });
    }

    /// Nhấc cái tai ở mép: kéo dọc theo mép là dời chỗ nó, kéo ra xa là lấy cả khối ra.
    pub fn lift_tab(self, thing: Thing, e: ev::PointerEvent) {
        let Some(nook) = untrack(|| self.nook(&thing)).filter(|_| e.button() == 0) else { return };
        let wide = untrack(|| self.wide(&thing));
        self.stop("hover");
        self.carry_off(Grip { thing, from: point(&e), at: nook.grip(wide), size: (wide, wide / 2.0), tab: true, from_bar: false });
    }

    fn carry_off(self, grip: Grip) {
        let Grip { thing, from, at, size, tab, from_bar } = grip;
        let stage = self.stage.get_untracked();
        // Đang nép ở mép nào thì phải kéo ra khỏi mép đó một đoạn mới gỡ, và cái tai không giật về dưới con chuột.
        let nook = untrack(|| self.nook(&thing)).filter(|_| !from_bar);
        let slip = nook.map(|n| (n.edge, n.slip(from)));
        let held = Cell::new(nook.map(|n| (n.edge, stage.loose(n.edge, from))));
        let last = std::rc::Rc::new(Cell::new(from));
        self.moved.set_value(false);
        self.held.set(true);
        let over_bar = move |stage: &Stage, p: Point| self.open.get_untracked() && stage.over_bar(self.corner(), p);
        // Trò Zét nhảy và khay ghi chú không ghim ra desktop được, nên kéo đi đâu cũng chỉ là xếp lại chỗ trong thanh.
        let stays = from_bar && matches!(thing, Thing::Widget(WidgetKind::Game | WidgetKind::Note));
        let slot = {
            let thing = thing.clone();
            move |p: Point| match thing {
                Thing::Widget(kind) if kind.places().0 && (stays || over_bar(&self.stage.get_untracked(), p)) => Some(self.slot(kind, p)),
                _ => None,
            }
        };
        // Thả ra ở `p` thì nó đứng ở màn hình nào, chỗ nào trên đó, có nép không, và đó có phải màn khác không. Dùng chung
        // cho lúc kéo và lúc thả, nên thả ra đúng như hình đang báo.
        let aim = std::rc::Rc::new(move |p: Point| {
            let here = self.stage.get_untracked();
            let bar = over_bar(&here, p);
            let (stage, p, away) = if bar { (here, p, false) } else { here.under(p) };
            let corner = (p.0 - at.0, p.1 - at.1);
            let edge = stage.catch(&Haul { cursor: p, corner, size, held: held.get() }).filter(|_| !bar);
            held.set(edge.map(|e| held.get().filter(|(old, _)| *old == e).unwrap_or(Stage::hold(e))));
            let nook = edge.map(|e| stage.nook_by(e, p, slip.filter(|(old, _)| *old == e).map_or(0.0, |(_, by)| by)));
            let at = stage.keep(corner, size.0);
            (stage, at, nook, away)
        });
        let go = {
            let (thing, aim, slot) = (thing.clone(), aim.clone(), slot.clone());
            let last = last.clone();
            move |v: ev::PointerEvent| {
                if self.gone() {
                    return;
                }
                let p = point(&v);
                last.set(p);
                if !self.moved.get_value() && (p.0 - from.0).hypot(p.1 - from.1) < 6.0 {
                    return;
                }
                if !self.moved.get_value() {
                    self.moved.set_value(true);
                    self.roll_bar(from.1);
                }
                // Nhấn vào thứ nằm ngoài thanh thì thanh sắp đóng, mà đang kéo thì có thể là kéo về thanh.
                self.stop("leave");
                let (slot, (stage, at, nook, away)) = (slot(p), aim(p));
                let away = away && slot.is_none();
                let tuck = nook.map(|n| (n.edge, stage.tuck_at(&n)));
                self.carry.set(Some(Carry { thing: thing.clone(), at, nook: nook.filter(|_| !away), tab, from_bar, slot }));
                self.drift(away.then(|| Drift { what: thing.adrift(), at: stage.to_real(at), tuck, tab }));
            }
        };
        Drag::start(go, move |v| {
            if self.gone() {
                return;
            }
            self.held.set(false);
            if !self.moved.get_value() {
                return;
            }
            // Bị hệ thống ngắt giữa chừng thì trình duyệt báo chuột ở (0, 0).
            let p = if v.type_() == "pointercancel" { last.get() } else { point(&v) };
            let slot = slot(p);
            if slot.is_some() || over_bar(&self.stage.get_untracked(), p) {
                // Thả trên thanh: thứ đang ghim thì cất vào, widget thì đứng đúng chỗ cái vạch đang chỉ.
                if !from_bar {
                    self.stow(&thing, slot);
                } else if let (Thing::Widget(kind), Some(Slot { next, line: Some(_), .. })) = (&thing, slot) {
                    self.arrange(*kind, next);
                }
            } else {
                let (stage, at, nook, _) = aim(p);
                let edge = nook.map(|n| n.edge);
                let at = nook.map_or_else(|| stage.to_real(at), |n| stage.tuck_at(&n));
                self.put(&thing, at, edge);
                self.top.set(Some(thing));
                if edge.is_some() {
                    self.just_tucked();
                }
            }
            self.stop("tuck");
            self.out.set(None);
            self.carry.set(None);
            // Chỗ mới đã được ghi ở trên, nên màn hình kia vẽ tiếp đúng chỗ đó, không chớp.
            self.drift(None);
            self.rest_hand();
        });
    }

    /// Thứ đang kéo đã sang màn hình khác: nhờ cửa sổ bên đó vẽ, và ẩn nó ở đây. `None` là nó đã về, hoặc đã được thả.
    pub(super) fn drift(self, now: Option<Drift>) {
        let what = now.as_ref().map(|d| d.what.clone());
        if self.away.with_untracked(|was| *was != what) {
            self.away.set(what);
        } else if what.is_none() {
            return;
        }
        self.ferry.update_value(|(next, _)| *next = Some(now));
        self.ship();
    }

    /// Mỗi lúc chỉ có một tin trên đường, tới nơi rồi mới gửi bản mới nhất. Nhờ vậy tin cũ không bao giờ tới sau tin mới, và
    /// thả ra rồi thì không còn bóng nào ở lại bên kia.
    fn ship(self) {
        let take = |(next, busy): &mut (Option<Option<Drift>>, bool)| {
            let now = if *busy { None } else { next.take() };
            *busy |= now.is_some();
            now
        };
        let Some(now) = self.ferry.try_update_value(take).flatten() else { return };
        spawn_local(async move {
            let drawn = api::drift(now.as_ref()).await;
            // Bên đó còn đang dựng cửa sổ thì lát nữa gửi lại, kể cả khi tay đứng yên.
            let early = now.is_some() && matches!(drawn, Ok(false));
            let again = self.ferry.try_update_value(|(next, busy)| {
                *busy = false;
                let again = early && next.is_none();
                if again {
                    *next = Some(now);
                }
                again
            });
            match again {
                Some(true) => self.later("drift", 60, move || self.ship()),
                Some(false) => self.ship(),
                // Lớp này đã bị gỡ.
                None => {}
            }
        });
    }

    /// Thứ đang được kéo ở màn hình khác đã sang đây: vẽ nó ngay chỗ nó sẽ đứng. `None` là nó đã đi, hoặc đã được thả.
    pub(super) fn welcome(self, was: Option<Drift>, now: Option<Drift>) {
        let Some(Drift { what, at, tuck, tab }) = now else {
            match was.map(|d| d.what) {
                Some(Adrift::Widget(WidgetKind::Zet)) => {
                    self.zet.set(None);
                    if !self.has_zet() {
                        self.stand.set(None);
                    }
                }
                Some(Adrift::Widget(_) | Adrift::Note(_)) => {
                    self.carry.set(None);
                    self.just_tucked();
                }
                Some(Adrift::Card) | None => {}
            }
            return;
        };
        let stage = self.stage.get_untracked();
        let thing = match what {
            // Thẻ nhắc tự đọc tin này, xem `due.rs`.
            Adrift::Card => return,
            Adrift::Widget(WidgetKind::Zet) => {
                self.zet.set(Some(stage.zet(Some(at), self.zet_size())));
                self.stand.set(Some(Stand::Here));
                return;
            }
            Adrift::Widget(kind) => Thing::Widget(kind),
            Adrift::Note(id) => Thing::Note(id),
        };
        let at = stage.keep(stage.to_ui(at), self.wide(&thing));
        let nook = tuck.map(|(edge, at)| stage.nook_of(edge, at));
        self.top.set(Some(thing.clone()));
        self.carry.set(Some(Carry { thing, at, nook, tab, from_bar: false, slot: None }));
    }

    /// Cú bấm mà trình duyệt gửi ngay sau khi thả thì không tính.
    pub(super) fn rest_hand(self) {
        self.later("moved", 60, move || self.moved.set_value(false));
    }

    fn put(self, thing: &Thing, at: place::Real, edge: Option<Edge>) {
        match thing {
            Thing::Widget(kind) => self.tune(*kind, |w| {
                (w.desk, w.at, w.edge) = (true, Some(at), edge);
                // Nép vào mép rồi thì trượt ra là thấy cả khối.
                w.fold = w.fold && edge.is_none();
            }),
            Thing::Note(id) => self.app.set_local(|l| place_note(l, id, Some((at, edge)))),
        }
    }

    fn stow(self, thing: &Thing, slot: Option<Slot>) {
        match (thing, slot) {
            (Thing::Widget(kind), Some(slot)) => self.app.set_local(|l| {
                l.change(*kind, |w| (w.bar, w.desk, w.at, w.edge, w.fold) = (true, false, None, None, false));
                l.bar.arrange(*kind, slot.next);
            }),
            // Thanh không có chỗ cho widget này: nó về lại chỗ cũ.
            (Thing::Widget(_), None) => {}
            (Thing::Note(id), _) => self.stow_note(id),
        }
    }

    // ---- Ghi chú dán

    /// Dán một ghi chú trong thanh ra chỗ trống bên cạnh.
    pub fn stick(self, id: &str) {
        if !self.moved.get_value() {
            let thing = Thing::Note(id.into());
            self.put(&thing, self.free(untrack(|| self.wide(&thing))), None);
            self.top.set(Some(thing));
        }
    }

    fn free(self, wide: f64) -> place::Real {
        let stage = self.stage.get_untracked();
        let here = self.app.local.with_untracked(|l| l.pins.values().filter(|at| stage.owns(Some(**at))).count());
        stage.to_real(stage.free(here, self.corner(), wide))
    }

    pub fn new_note(self) {
        self.wake();
        self.save_note();
        let at = self.free(place::NOTE);
        let hue = self.app.local.with_untracked(|l| widget(l, WidgetKind::Note).options.hue);
        let order = self.app.peek(|d| d.live_stickies().last().map_or(0.0, |s| s.order) + 1.0);
        let app = self.app;
        spawn_local(async move {
            match app.act(Action::Save(vec![Sticky { hue, order, ..Sticky::default() }.into()])).await {
                Ok(reply) => {
                    let Some(id) = reply.made.into_iter().next() else { return };
                    self.fresh.set_value(Some(id.clone()));
                    self.picked.set(Some(id.clone()));
                    self.top.set(Some(Thing::Note(id.clone())));
                    self.put(&Thing::Note(id), at, None);
                }
                Err(e) => app.say(e.0),
            }
        });
    }

    pub fn pick_note(self, id: &str) {
        if self.picked.with_untracked(|p| p.as_deref() != Some(id)) {
            self.unpick();
            self.picked.set(Some(id.into()));
        }
        self.top.set(Some(Thing::Note(id.into())));
    }

    /// Thôi chọn ghi chú, lưu nốt chữ đang gõ.
    pub fn unpick(self) {
        self.save_note();
        if self.picked.with_untracked(Option::is_some) {
            self.picked.set(None);
        }
    }

    pub fn write(self, id: &str, text: String) {
        if self.typing.with_untracked(|t| t.as_ref().is_some_and(|(of, _)| of != id)) {
            self.save_note();
        }
        self.typing.set(Some((id.into(), text)));
        self.later("write", 400, move || self.save_note());
    }

    /// Lưu chữ đang gõ. Chữ vẫn nằm trong `typing` cho tới khi máy ghi xong, để ô không nhảy về chữ cũ.
    pub fn save_note(self) {
        self.stop("write");
        let Some((id, text)) = self.typing.get_untracked() else { return };
        let app = self.app;
        spawn_local(async move {
            if let Err(e) = app.act(Action::Save(self.note_with(&id, |s| s.text = text.clone()))).await {
                app.say(e.0);
                return;
            }
            if self.typing.try_with_untracked(|t| t.as_ref().is_some_and(|(of, now)| *of == id && *now == text)) == Some(true) {
                self.typing.set(None);
            }
        });
    }

    fn note_with(self, id: &str, f: impl FnOnce(&mut Sticky)) -> Vec<Record> {
        let note = self.app.peek(|d| d.stickies.get(id).cloned());
        let edit = note.map(|mut s| {
            f(&mut s);
            s.into()
        });
        edit.into_iter().collect()
    }

    pub fn paint(self, id: &str, hue: &str) {
        let Some(hue) = Hue::parse(hue) else { return };
        self.app.send(Action::Save(self.note_with(id, |s| s.hue = hue)));
    }

    /// Kéo góc dưới phải của một ghi chú để đổi cỡ. Từ đó tờ giấy giữ đúng cỡ ấy, không tự dài ra theo chữ nữa.
    pub fn stretch(self, id: &str, e: ev::PointerEvent) {
        let grip = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let note = grip.and_then(|t| t.closest("[data-note]").ok().flatten());
        let Some(note) = note.filter(|_| e.button() == 0) else { return };
        let (r, from) = (note.get_bounding_client_rect(), point(&e));
        let (corner, was) = ((r.left(), r.top()), (r.width(), r.height()));
        self.held.set(true);
        self.top.set(Some(Thing::Note(id.into())));
        let id = Id::from(id);
        let go = move |v: ev::PointerEvent| {
            if self.gone() {
                return;
            }
            let p = point(&v);
            let by = (p.0 - from.0, p.1 - from.1);
            // Bấm vào núm mà tay rung một chút thì chưa phải là kéo.
            if self.sizing.with_untracked(Option::is_none) && by.0.hypot(by.1) < 4.0 {
                return;
            }
            let size = self.stage.get_untracked().stretch(corner, (was.0 + by.0, was.1 + by.1));
            self.sizing.set(Some((id.clone(), size)));
        };
        Drag::start(go, move |_| {
            if self.gone() {
                return;
            }
            self.held.set(false);
            if let Some((id, size)) = self.sizing.get_untracked() {
                self.app.set_local(|l| {
                    l.sizes.insert(id, size);
                });
                self.sizing.set(None);
            }
        });
    }

    pub fn stow_note(self, id: &str) {
        self.unpick();
        self.app.set_local(|l| place_note(l, id, None));
    }

    pub fn drop_note(self, id: &str) {
        self.unpick();
        let (app, id) = (self.app, id.to_owned());
        let was = app.local.with_untracked(|l| Some((*l.pins.get(&id)?, l.edges.get(&id).copied())));
        let size = app.local.with_untracked(|l| l.sizes.get(&id).copied());
        spawn_local(async move {
            match app.act(Action::Trash { kind: Kind::Sticky, id: id.clone() }).await {
                Ok(reply) => {
                    // Bỏ luôn chỗ đứng, không thì phần nền vẫn giữ một cửa sổ cho ghi chú không còn nữa.
                    app.set_local(|l| {
                        place_note(l, &id, None);
                        l.sizes.remove(&id);
                    });
                    self.offer_undo(t!("Đã xóa ghi chú"), move || {
                        app.undo(reply.batch.clone());
                        app.set_local(|l| {
                            place_note(l, &id, was);
                            l.sizes.extend(size.map(|size| (id.clone(), size)));
                        });
                    });
                }
                Err(e) => app.say(e.0),
            }
        });
    }

    /// Biến ghi chú thành một task trong Inbox.
    pub fn make_task(self, id: &str) {
        let typed = self.typing.with_untracked(|t| t.clone().filter(|(of, _)| of == id).map(|(_, text)| text));
        let note = self.app.peek(|d| d.stickies.get(id).map(|s| s.text.clone())).unwrap_or_default();
        let text = typed.unwrap_or(note);
        if text.trim().is_empty() {
            self.tell(t!("Viết gì đó trước đã nha."));
            return;
        }
        self.stop("write");
        self.typing.set(None);
        self.picked.set(None);
        let save = Action::Save(self.note_with(id, |s| s.text = text));
        let app = self.app;
        let make = Action::Many(vec![save, Action::StickyToTask { id: id.into() }]);
        spawn_local(async move {
            match app.act(make).await {
                Ok(_) if self.gone() => {}
                Ok(_) => self.hop(t!("Đã thêm vào Inbox.")),
                Err(e) => app.say(e.0),
            }
        });
    }
}

/// Dán một ghi chú vào chỗ này của desktop, hoặc gỡ nó ra.
fn place_note(l: &mut Local, id: &str, to: Option<(place::Real, Option<Edge>)>) {
    l.pins.remove(id);
    l.edges.remove(id);
    if let Some((at, edge)) = to {
        l.pins.insert(id.into(), at);
        l.edges.extend(edge.map(|e| (Id::from(id), e)));
    }
}
