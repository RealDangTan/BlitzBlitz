//! Dời một Section: cầm vào đầu cột rồi kéo, các Section khác nhường chỗ ngay dưới tay, thả ra là nó đứng ở đó.
//! Trên Android phải giữ yên một nhịp mới nhấc lên được, như khi kéo việc.
//!
//! Trong lúc kéo không khối nào bị gỡ khỏi trang: các cột chỉ đổi chỗ bằng `order` của CSS. Gỡ đúng cột đang chạm thì
//! trình duyệt cắt luôn cú chạm.
use super::pointer::{every_frame, far, nudge, point, target_in};
use crate::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::cell::RefCell;
use std::rc::Rc;
use web_sys::{Element, HtmlElement};

/// Chuột đi quá chừng này mới tính là kéo, để cú bấm run tay vẫn là bấm.
const START: f64 = 6.0;
/// Bề ngang của bóng.
const GHOST: f64 = 282.0;

struct Live {
    id: Id,
    on: bool,
    /// Con trỏ đứng ở đâu lúc cầm lên, và đang ở đâu.
    from: (f64, f64),
    at: (f64, f64),
    /// Lúc cầm lên, con trỏ cách góc trên trái của đầu cột bao xa. Tính theo đầu cột vì nó dính lại ở mép trên khi bảng
    /// cuộn, còn cột thì bắt đầu từ tít phía trên.
    hold: (f64, f64),
}

impl State {
    /// Các Section dời được, đúng thứ tự đang thấy. Nhóm do app lập ra thì đứng yên.
    fn loose_lanes(self) -> Vec<Id> {
        self.cards.with(|all| all.iter().filter(|c| !c.fixed).map(|c| c.id.clone()).collect())
    }

    /// Có từ hai Section trở lên thì mới có gì để xếp.
    pub fn can_move(self) -> bool {
        self.cards.with(|all| all.iter().filter(|c| !c.fixed).count() > 1)
    }

    /// Đang dời đúng Section này.
    pub fn moves(self, id: &str) -> bool {
        self.moving.with(|m| m.as_ref().is_some_and(|m| m.id == id))
    }

    /// `order` của một nhóm trong lúc dời. Là số âm, để những thứ khác trên bảng vẫn đứng cuối.
    pub fn lane_order(self, id: &str) -> String {
        self.moving.with(|m| {
            let Some(m) = m else { return String::new() };
            let all = arranged(self.cards.with(|all| all.iter().map(|c| c.id.clone()).collect()), &m.id, m.before.as_deref());
            all.iter().position(|x| x == id).map_or(String::new(), |i| format!("; order: {}", i as i32 - all.len() as i32))
        })
    }

    pub fn grab_section(self, id: &str, e: ev::PointerEvent) {
        // Nút gập của danh sách cũng là một phần của đầu nhóm, nên cầm vào đó vẫn kéo được.
        if e.button() != 0 || target_in(&e, "input,textarea,button:not([aria-expanded])").is_some() {
            return;
        }
        let busy = self.naming.with_untracked(Option::is_some) || self.moving.with_untracked(Option::is_some);
        if busy || !untrack(|| self.can_move()) {
            return;
        }
        let Some(head) = e.current_target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let (at, r, k) = (point(&e), head.get_bounding_client_rect(), self.scale());
        let live = Live { id: id.to_owned(), on: false, at, from: at, hold: ((at.0 - r.left()) / k, (at.1 - r.top()) / k) };
        if self.touch {
            self.hold_still(&e, move || self.carry_section(live, true));
        } else {
            self.carry_section(live, false);
        }
    }

    fn carry_section(self, live: Live, now: bool) {
        let start = live.from;
        let live = Rc::new(RefCell::new(live));
        let end = live.clone();
        if now {
            self.lift_section(&live);
        }
        Drag::start(
            move |ev| {
                live.borrow_mut().at = point(&ev);
                if !live.borrow().on {
                    if far(point(&ev), start) < START {
                        return;
                    }
                    self.lift_section(&live);
                }
                ev.prevent_default();
                self.follow_section(&live.borrow());
            },
            move |ev| {
                if !std::mem::take(&mut end.borrow_mut().on) {
                    return;
                }
                self.carrying.set_value(false);
                self.eat_click();
                if ev.type_() == "pointercancel" { self.leave_sections() } else { self.drop_section_here() }
            },
        );
    }

    fn lift_section(self, live: &Rc<RefCell<Live>>) {
        let id = live.borrow().id.clone();
        let Some(card) = self.cards.with_untracked(|all| all.iter().find(|c| c.id == id).cloned()) else { return };
        let Some(seat) = self.lane_box(&id) else { return };
        let (top, k) = (seat.get_bounding_client_rect().top(), self.scale());
        let before = {
            let all = untrack(|| self.loose_lanes());
            all.iter().position(|x| *x == id).and_then(|i| all.get(i + 1)).cloned()
        };
        live.borrow_mut().on = true;
        self.carrying.set_value(true);
        batch(|| {
            self.moving.set(Some(Moving { id: id.clone(), title: card.title, hue: card.hue, count: card.count.to_string(), before, lead: 0.0 }));
            self.menu.set(None);
            self.pop.set(Pop::Shut);
        });
        if self.in_list() {
            // Mọi nhóm vừa gập lại, nên dời khung cho nhóm đang cầm vẫn nằm dưới tay.
            request_animation_frame(move || {
                let (Some(area), Some(seat)) = (self.lanes_area(), self.lane_box(&id)) else { return };
                let up = (seat.get_bounding_client_rect().top() - top) / k;
                let scroll = area.scroll_top() as f64 + up;
                area.set_scroll_top(scroll.max(0.0) as i32);
                if scroll < 0.0 {
                    self.moving.update(|m| m.iter_mut().for_each(|m| m.lead = -scroll));
                }
            });
        }
        self.place_section(&live.borrow());
        // Kéo tới mép thì khung cuộn dần, cả khi tay đứng yên.
        let live = live.clone();
        every_frame(move |time| {
            let live = live.borrow();
            let on = live.on && self.moving.with_untracked(Option::is_some);
            if on && self.roll_sections(&live, time) {
                self.make_room(&live);
            }
            on
        });
    }

    /// Bóng giữ nguyên chỗ đã cầm. Trong danh sách thì bóng hẹp hơn nhóm, nên không để nó tuột khỏi tay.
    fn place_section(self, live: &Live) {
        let p = self.spot_at(live.at.0, live.at.1);
        self.ghost.set((p.0 - live.hold.0.min(GHOST - 40.0), p.1 - live.hold.1));
    }

    fn follow_section(self, live: &Live) {
        if self.moving.with_untracked(Option::is_none) {
            return;
        }
        self.place_section(live);
        self.make_room(live);
    }

    /// Các Section nhường chỗ ở đúng nơi bóng đang tới.
    fn make_room(self, live: &Live) {
        let Some(area) = self.lanes_area() else { return };
        let list = self.in_list();
        let all: Vec<(Id, HtmlElement)> = untrack(|| self.loose_lanes()).into_iter().filter_map(|id| Some((id.clone(), self.lane_box(&id)?))).collect();
        let size = |e: &HtmlElement| if list { e.offset_height() } else { e.offset_width() } as f64;
        let from = |e: &HtmlElement| if list { e.offset_top() } else { e.offset_left() } as f64;
        let Some(mine) = all.iter().find(|x| x.0 == live.id).map(|x| size(&x.1)) else { return };
        let first = all.iter().map(|x| from(&x.1)).fold(f64::MAX, f64::min);
        let (rest, sizes): (Vec<Id>, Vec<f64>) = all.iter().filter(|x| x.0 != live.id).map(|x| (x.0.clone(), size(&x.1))).unzip();
        let (b, k) = (area.get_bounding_client_rect(), self.scale());
        let (at, hold) = if list {
            ((live.at.1 - b.top()) / k + area.scroll_top() as f64, live.hold.1)
        } else {
            ((live.at.0 - b.left()) / k + area.scroll_left() as f64, live.hold.0)
        };
        let gap = match (list, self.phone) {
            (true, _) => LIST_GAP,
            (false, true) => BOARD_GAP.1,
            (false, false) => BOARD_GAP.0,
        };
        let before = rest.get(landing(&sizes, mine, gap, at - hold + mine / 2.0 - first)).cloned();
        if self.moving.with_untracked(|m| m.as_ref().is_some_and(|m| m.before != before)) {
            self.glide(|| self.moving.update(|m| m.iter_mut().for_each(|m| m.before = before.clone())));
        }
    }

    /// Đổi chỗ bằng `change`, rồi cho các cột trượt từ chỗ cũ sang chỗ mới.
    fn glide(self, change: impl FnOnce()) {
        let boxes: Vec<HtmlElement> = if calm_motion() { vec![] } else { untrack(|| self.loose_lanes()).iter().filter_map(|id| self.lane_box(id)).collect() };
        let place = |e: &HtmlElement| {
            let r = e.get_bounding_client_rect();
            (r.left(), r.top())
        };
        let old: Vec<_> = boxes.iter().map(place).collect();
        change();
        let k = self.scale();
        request_animation_frame(move || {
            let look = |e: &HtmlElement, by: &str, to: &str| {
                let _ = HtmlElement::style(e).set_property("transition", by);
                let _ = HtmlElement::style(e).set_property("transform", to);
            };
            boxes.iter().for_each(|e| look(e, "none", "none"));
            let moved: Vec<_> = boxes.iter().map(place).zip(&old).map(|(new, old)| ((old.0 - new.0) / k, (old.1 - new.1) / k)).collect();
            for (e, (x, y)) in boxes.iter().zip(&moved) {
                look(e, "none", &format!("translate({x}px, {y}px)"));
            }
            for (e, (x, y)) in boxes.iter().zip(moved) {
                // Đọc một số đo để trình duyệt nhận chỗ cũ trước khi trượt.
                let _ = e.offset_width();
                look(e, if x.hypot(y) < 1.0 { "none" } else { "transform .18s ease-out" }, "none");
            }
        });
    }

    /// Cuộn khung khi con trỏ ở sát mép. `time` là số giây vừa trôi qua.
    fn roll_sections(self, live: &Live, time: f64) -> bool {
        let Some(area) = self.lanes_area() else { return false };
        let b = area.get_bounding_client_rect();
        let (x, y) = live.at;
        let (right, down) = (x - live.from.0, y - live.from.1);
        if self.in_list() {
            // Đáy khung có thanh Add nằm đè lên.
            let low = b.bottom() - 150.0;
            let end = untrack(|| self.loose_lanes()).iter().filter_map(|id| self.lane_box(id)).map(|e| e.get_bounding_client_rect().bottom()).fold(0.0, f64::max);
            let on = if end > low { self.edge_speed(down, y - low, 60.0) } else { 0.0 };
            return nudge(&area, 0.0, (on - self.edge_speed(-down, b.top() + 60.0 - y, 60.0)) * time);
        }
        let wide = if self.phone { 48.0 } else { 80.0 };
        let by = self.edge_speed(right, x - (b.right() - wide), wide) - self.edge_speed(-right, b.left() + wide - x, wide);
        nudge(&area, by * time, 0.0)
    }

    fn drop_section_here(self) {
        // Đã bấm Esc hay Back giữa chừng.
        let Some(m) = self.moving.get_untracked() else { return };
        let all = untrack(|| self.loose_lanes());
        if arranged(all.clone(), &m.id, m.before.as_deref()) == all {
            self.leave_sections();
            return;
        }
        spawn_local(async move {
            let id = m.id.clone();
            let done = self.app.act(Action::ReorderSection { id: m.id, before: m.before }).await;
            // Dữ liệu đã theo thứ tự mới, nên bỏ `order` đi thì không cột nào nhúc nhích.
            self.unfold_sections();
            if self.phone && !self.in_list() {
                // Khung dừng ở cột gần nhất, chưa chắc là cột vừa thả.
                self.later("show", 60, move || self.show(self.find_in_board(&format!("[data-sec=\"{id}\"]"))));
            }
            match done {
                Ok(reply) => self.app.say_undo(t!("Đã dời “{}”", m.title), reply.batch),
                Err(e) => self.app.say(e.0),
            }
        });
    }

    /// Thôi không dời nữa, mọi Section về chỗ cũ.
    pub fn leave_sections(self) {
        if self.in_list() { self.unfold_sections() } else { self.glide(|| self.moving.set(None)) }
    }

    /// Mở lại các nhóm của danh sách mà nhóm vừa dời vẫn nằm yên trên màn.
    fn unfold_sections(self) {
        let id = self.moving.with_untracked(|m| m.as_ref().map(|m| m.id.clone()));
        let top = move |id: &Id| self.lane_box(id).map(|e| e.get_bounding_client_rect().top());
        let was = id.as_ref().filter(|_| self.in_list()).and_then(top);
        self.moving.set(None);
        request_animation_frame(move || {
            if let (Some(id), Some(was), Some(area)) = (id, was, self.lanes_area())
                && let Some(now) = top(&id)
            {
                area.set_scroll_top(area.scroll_top() + ((now - was) / self.scale()).round() as i32);
            }
        });
    }

    fn in_list(self) -> bool {
        untrack(|| self.shown()) == Some(Look::List)
    }

    fn lanes_area(self) -> Option<Element> {
        self.find_in_board("[data-scroll]")
    }

    fn lane_box(self, id: &str) -> Option<HtmlElement> {
        self.find_in_board(&format!("[data-drop=\"section:{id}\"]"))?.dyn_into().ok()
    }
}

/// Khoảng hở giữa hai cột trên máy tính và trên điện thoại, và giữa hai nhóm trong danh sách.
pub const BOARD_GAP: (f64, f64) = (16.0, 12.0);
pub const LIST_GAP: f64 = 14.0;

/// Đưa `id` tới ngay trước `before`, hoặc xuống cuối.
fn arranged(mut all: Vec<Id>, id: &str, before: Option<&str>) -> Vec<Id> {
    all.retain(|x| x != id);
    let at = all.iter().position(|x| Some(x.as_str()) == before).unwrap_or(all.len());
    all.insert(at, id.to_owned());
    all
}

/// Tâm của khối đang kéo ở `at` thì nó đứng trước khối thứ mấy trong số còn lại. `sizes` là cỡ của các khối đó, tính từ
/// khối đầu tiên. Không nhìn vào chỗ các khối đang đứng, nên chúng trượt qua lại mà kết quả không nhấp nháy.
fn landing(sizes: &[f64], mine: f64, gap: f64, at: f64) -> usize {
    let mut from = 0.0;
    for (i, size) in sizes.iter().enumerate() {
        if at < from + mine + gap / 2.0 {
            return i;
        }
        from += size + gap;
    }
    sizes.len()
}

/// Bóng của Section đang dời, đi theo con trỏ.
#[component]
pub fn SectionGhost() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.moving.with(Option::is_some));
    let say = move |f: fn(&Moving) -> String| calc(move || s.moving.with(|m| m.as_ref().map(f).unwrap_or_default()));
    let (title, count) = (say(|m| m.title.clone()), say(|m| m.count.clone()));
    let hue = calc(move || s.moving.with(|m| m.as_ref().map_or("sky", |m| m.hue)));
    let look = move || {
        let (x, y) = s.ghost.get();
        let turn = if calm_motion() { 0 } else { -2 };
        format!("position: absolute; left: 0; top: 0; z-index: 60; width: {GHOST}px; pointer-events: none; transform: translate({x}px, {y}px) rotate({turn}deg); filter: drop-shadow(0 12px 14px rgba(35, 40, 74, .26))")
    };
    view! {
        <Show when=yes!(on)>
            <div aria-hidden="true" data-section-ghost style=look>
                <SectionCard title=title hue=hue count=count movable=true fixed=true sticky=false />
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_takes_the_next_seat_once_it_is_halfway_over() {
        // Ba cột 282 px cách nhau 16 px, đang kéo cột đầu: tâm của nó ở 141.
        let at = |dx: f64| landing(&[282.0, 282.0], 282.0, 16.0, 141.0 + dx);
        assert_eq!([at(-500.0), at(0.0), at(148.0), at(150.0), at(440.0), at(450.0), at(5000.0)], [0, 0, 0, 1, 1, 2, 2]);
        assert_eq!(landing(&[], 282.0, 16.0, 900.0), 0);
    }

    #[test]
    fn the_group_goes_before_the_one_named_or_to_the_end() {
        let all = || ["v:loose:", "a", "b", "c"].map(Id::from).to_vec();
        assert_eq!(arranged(all(), "c", Some("a")), ["v:loose:", "c", "a", "b"]);
        assert_eq!(arranged(all(), "a", None), ["v:loose:", "b", "c", "a"]);
        assert_eq!(arranged(all(), "a", Some("b")), all());
    }
}
