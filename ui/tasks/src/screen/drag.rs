//! Kéo thả: nhấc một việc, một ảnh hay một món mới từ góc Zét, rồi thả vào chỗ có `data-drop`.
//! Trên Android phải giữ yên một nhịp mới nhấc lên được, vì ngón tay di ngay là đang cuộn.
//! Thả xuống rồi thì sửa gì là việc của `dropped`.
use super::pointer::{every_frame, far, nudge, point, target_in};
use crate::prelude::*;
use blitz_core::Form;
use leptos::wasm_bindgen::JsCast;
use std::cell::RefCell;
use std::rc::Rc;
use web_sys::Element;

/// Chuột đi quá chừng này mới tính là kéo, để cú bấm run tay vẫn là bấm.
const START: f64 = 6.0;

/// Lấn vào một thẻ cao chừng này thì món đang kéo đổi chỗ với nó.
const REACH: f64 = 36.0;

struct Live {
    what: Carry,
    on: bool,
    gone: bool,
    /// Con trỏ đứng ở đâu lúc cầm lên, và đang ở đâu.
    from: (f64, f64),
    at: (f64, f64),
    over: String,
    gap: Gap,
}

fn drop_key(el: &Element) -> String {
    el.get_attribute("data-drop").unwrap_or_default()
}

impl State {
    pub fn grab(self, what: Carry, e: ev::PointerEvent) {
        if e.button() != 0 || target_in(&e, "input,textarea").is_some() {
            return;
        }
        let start = point(&e);
        if self.touch {
            self.hold_still(&e, move || self.carry(what, start, true));
        } else {
            self.carry(what, start, false);
        }
    }

    /// Nhấc một việc, một ghi chú hoặc một đếm ngày.
    pub fn grab_task(self, id: &str, e: ev::PointerEvent) {
        if let Some(what) = self.held_task(id) {
            self.grab(what, e);
        }
    }

    pub fn held_task(self, id: &str) -> Option<Carry> {
        let t = self.task(id)?;
        let (hue, icon) = match t.form {
            Form::Todo => ("mint", "square-check"),
            Form::Note => (t.paper().as_str(), "sticky-note"),
            Form::Count => (t.paper().as_str(), "hourglass"),
        };
        Some(Carry { what: What::Task, id: t.id, title: t.title, hue, icon, from: None, at: None })
    }

    /// Nhấc một dòng bất kỳ của nhóm: thứ thuộc Task, hoặc một ảnh hay file.
    pub fn grab_line(self, id: &str, e: ev::PointerEvent) {
        if let Some(what) = self.held_task(id).or_else(|| self.held_bit(id)) {
            self.grab(what, e);
        }
    }

    fn held_bit(self, id: &str) -> Option<Carry> {
        let title = self.app.peek(|d| d.memos.get(id).map(|b| b.text.clone()))?;
        Some(Carry { what: What::Media, id: id.into(), title, hue: "coral", icon: "image", from: None, at: None })
    }

    fn carry(self, what: Carry, start: (f64, f64), now: bool) {
        let live = Rc::new(RefCell::new(Live { what, on: false, gone: false, from: start, at: start, over: String::new(), gap: Gap::None }));
        let end = live.clone();
        if now {
            self.lift(&mut live.borrow_mut());
        }
        Drag::start(
            move |ev| self.carry_on(&live, &ev),
            move |ev| {
                if !std::mem::take(&mut end.borrow_mut().on) {
                    return;
                }
                let live = end.borrow();
                // Đã bấm Esc hay Back giữa chừng thì coi như chưa kéo.
                let dropped = self.drag.with_untracked(Option::is_some);
                self.let_go();
                if ev.type_() == "pointercancel" {
                    return;
                }
                self.eat_click();
                if !dropped {
                    return;
                }
                if self.touch {
                    self.held.set((live.what.what == What::Task).then(|| live.what.id.clone()));
                    if !live.over.is_empty() {
                        self.noday.set(false);
                    }
                }
                if !live.over.is_empty() {
                    self.put_down(&live.what, &live.over, &live.gap);
                }
            },
        );
    }

    /// Buông món đang kéo mà không sửa gì.
    pub fn let_go(self) {
        batch(|| {
            self.drag.set(None);
            self.over.set(String::new());
            self.gap.set(Gap::None);
        });
    }

    fn lift(self, live: &mut Live) {
        live.on = true;
        let at = live.at;
        let from = under(live.from).map(|h| drop_key(&h)).unwrap_or_default();
        let mut parts = from.split(':');
        match parts.next() {
            Some("day") => live.what.from = parts.next().and_then(|n| n.parse().ok()),
            Some("hour") => live.what.at = parts.nth(1).and_then(|n| n.parse().ok()),
            _ => {}
        }
        batch(|| {
            self.drag.set(Some(live.what.clone()));
            self.gap.set(Gap::None);
            self.menu.set(None);
            self.pop.set(Pop::Shut);
        });
        self.place_ghost(at);
        // Bóng chỉ có mặt sau khi trang vẽ xong, nên đặt lại chỗ thêm một lần.
        request_animation_frame(move || self.place_ghost(at));
    }

    fn place_ghost(self, at: (f64, f64)) {
        let p = self.spot_at(at.0, at.1);
        let x = if self.touch { (p.0 - 120.0).min(self.rw.get_untracked() - 220.0).max(-20.0) } else { p.0 - 24.0 };
        let y = p.1 - if self.touch { 62.0 } else { 20.0 };
        self.ghost.set((x, y));
    }

    fn carry_on(self, all: &Rc<RefCell<Live>>, ev: &ev::PointerEvent) {
        let live = &mut *all.borrow_mut();
        live.at = point(ev);
        if !live.gone && far(live.at, live.from) < START {
            return;
        }
        if !live.on {
            self.lift(live);
        }
        if self.drag.with_untracked(Option::is_none) {
            return;
        }
        ev.prevent_default();
        self.place_ghost(live.at);
        self.seek(live);
        if !live.gone {
            live.gone = true;
            // Kéo tới mép thì khung cuộn dần, cả khi tay đứng yên, và chỗ hở theo kịp.
            let all = all.clone();
            every_frame(move |time| {
                let live = &mut *all.borrow_mut();
                let on = live.on && self.drag.with_untracked(Option::is_some);
                if on && self.roll(live, time) {
                    self.seek(live);
                }
                on
            });
        }
    }

    /// Dưới con trỏ là chỗ nào, và chỗ hở nằm ở đâu.
    fn seek(self, live: &mut Live) {
        let at = live.at;
        let mut hit = under(at);
        // Thanh Add và góc Zét nằm đè lên bảng: món kéo qua đó vẫn là đang ở trên nhóm bên dưới.
        if live.what.what.is_line() && hit.as_ref().is_some_and(|h| drop_key(h) == "board") {
            hit = self.lane_under(at).or(hit);
        }
        (live.over, live.gap) = self.aim_at(&live.what, hit, at.1);
    }

    /// Thả vào phần tử này, ở độ cao này, thì chỗ nào nhận và món đó nằm đâu trong nhóm. Chỗ đó sáng lên luôn.
    fn aim_at(self, what: &Carry, hit: Option<Element>, y: f64) -> (String, Gap) {
        let key = self.accept(what, hit.as_ref().map(drop_key).unwrap_or_default());
        let gap = match hit {
            Some(lane) if what.what.is_line() && key.starts_with("section:") && !untrack(|| self.on_shelf()) => gap_in(&lane, &what.id, y),
            _ => Gap::None,
        };
        if self.over.with_untracked(|o| *o != key) {
            self.over.set(key.clone());
        }
        if self.gap.with_untracked(|g| *g != gap) {
            self.gap.set(gap.clone());
        }
        (key, gap)
    }

    /// Nhóm việc ở một điểm, dù có thứ khác đang nằm đè lên nó. Trong Kanban thì khoảng trống dưới một cột cũng là cột đó.
    fn lane_under(self, at: (f64, f64)) -> Option<Element> {
        const LANE: &str = r#"[data-drop^="section:"]"#;
        if untrack(|| self.shown()) != Some(Look::Board) {
            return stack(at).iter().find_map(|e| near(LANE, e));
        }
        let all = self.board.get_untracked()?.query_selector_all(LANE).ok()?;
        let mut all = (0..all.length()).filter_map(|i| all.item(i)?.dyn_into::<Element>().ok());
        all.find(|e| {
            let r = e.get_bounding_client_rect();
            r.left() <= at.0 && at.0 < r.right()
        })
    }

    /// Chỗ này nhận thứ đang kéo không. Trả về khóa của chỗ sẽ nhận, trống là không nhận.
    fn accept(self, what: &Carry, key: String) -> String {
        let (kind, value) = key.split_once(':').unwrap_or((key.as_str(), ""));
        let lane = (kind == "section").then(|| self.lane_at(value)).flatten();
        match what.what {
            What::Task => {
                let Some(t) = self.task(&what.id) else { return String::new() };
                let takes = match kind {
                    "section" => lane.is_some_and(|k| match k {
                        Key::Picks | Key::Due | Key::Today => k.keeps(&t, self.today()),
                        // Không dời việc về quá khứ, nhưng vẫn xếp lại được trong nhóm.
                        Key::Before => self.lanes.with_untracked(|all| all.iter().any(|l| l.key == k && l.tasks.iter().any(|x| x.id == t.id))),
                        k => self.app.peek(|d| k.edits(d, &t, &k)).is_some(),
                    }),
                    // Ngày của đếm ngày là một dịp có thật, không dời bằng cách kéo.
                    "hour" => t.form != Form::Count && t.plan.is_none_or(|p| p.start == p.end),
                    "day" => t.form != Form::Count,
                    // Khay "Chưa có ngày" chỉ chứa việc.
                    "noday" => t.is_todo(),
                    "folder" => t.form != Form::Count || value != "today",
                    "cell" => t.is_todo(),
                    _ => false,
                };
                if takes { key } else { String::new() }
            }
            What::Media => {
                let takes = match kind {
                    "section" => matches!(lane, Some(Key::Section(_) | Key::Loose(_) | Key::Folder(_))),
                    // Ảnh không có ngày, nên không vào được Hôm nay.
                    "folder" => value != "today",
                    _ => false,
                };
                if takes { key } else { String::new() }
            }
            What::NewTask => match kind {
                "" | "folder" => String::new(),
                "noday" => "board".into(),
                "section" => {
                    let takes = !matches!(lane, None | Some(Key::Picks | Key::Due | Key::Carried | Key::Habits | Key::Before | Key::Found | Key::Done(_)));
                    if takes { key } else { "board".into() }
                }
                _ => key,
            },
            What::NewNote | What::NewMedia => match kind {
                "" | "folder" => String::new(),
                "section" if matches!(lane, Some(Key::Section(_) | Key::Loose(_) | Key::Folder(_))) => key,
                _ => "board".into(),
            },
        }
    }

    /// Chỗ sẽ nhận một file kéo từ ngoài vào, ở điểm này. Trống là không nhận.
    pub fn file_spot(self, at: (f64, f64)) -> String {
        let key = under(at).map(|h| drop_key(&h)).unwrap_or_default();
        self.accept(&Carry { what: What::NewMedia, id: Id::new(), title: String::new(), hue: "coral", icon: "image", from: None, at: None }, key)
    }

    /// Nhóm mang khóa này trên màn.
    pub fn lane_at(self, id: &str) -> Option<Key> {
        let today = self.today();
        self.lanes.with_untracked(|all| all.iter().map(|l| l.key.clone()).find(|k| lane_id(k, today) == id))
    }

    /// Cuộn khung khi con trỏ ở sát mép. `time` là số giây vừa trôi qua.
    fn roll(self, live: &Live, time: f64) -> bool {
        let Some(board) = self.board.get_untracked() else { return false };
        let find = |css: &str| board.query_selector(css).ok().flatten();
        let ((x, y), right, down) = (live.at, live.at.0 - live.from.0, live.at.1 - live.from.1);
        // Cuộn về phía `low` hay `high` khi `at` vào dải mép rộng `wide` của khoảng đó.
        let edge = |at: f64, gone: f64, (low, high): (f64, f64), wide: f64| (self.edge_speed(gone, at - high + wide, wide) - self.edge_speed(-gone, low + wide - at, wide)) * time;
        // Kanban: cột dưới con trỏ tự cuộn dọc, khung ngoài chỉ cuộn ngang.
        if untrack(|| self.shown()) == Some(Look::Board) {
            let Some(area) = find("[data-scroll]") else { return false };
            let b = area.get_bounding_client_rect();
            // Trên máy tính, ra khỏi bảng là đang kéo tới dock hay bảng chi tiết.
            if !self.phone && (x <= b.left() || x >= b.right()) {
                return false;
            }
            let col = self.lane_under(live.at).and_then(|c| c.query_selector("[data-col]").ok()?);
            let moved = col.is_some_and(|col| {
                let c = col.get_bounding_client_rect();
                nudge(&col, 0.0, edge(y, down, (c.top(), c.bottom()), 40.0))
            });
            return nudge(&area, edge(x, right, (b.left(), b.right()), 48.0), 0.0) || moved;
        }
        let hours = find("[data-hours]");
        // Phía trên lưới giờ là dải cả ngày, cũng là một chỗ thả. Còn đáy của bảng thì có thanh Add nằm đè lên.
        let (strip, low) = if hours.is_some() { (true, 0.0) } else { (false, 50.0) };
        let Some(area) = hours.or_else(|| find("[data-scroll]")) else { return false };
        let b = area.get_bounding_client_rect();
        if x <= b.left() || x >= b.right() || strip && y <= b.top() {
            return false;
        }
        let (top, end) = (b.top(), b.bottom() - low);
        let up = edge(y, down, (top, end), 60.0);
        let side = if y > top && y < end - 60.0 { edge(x, right, (b.left(), b.right()), 60.0) } else { 0.0 };
        nudge(&area, side, up)
    }
}

/// Món `id` thả ở độ cao `y` thì nằm đâu trong nhóm này.
fn gap_in(lane: &Element, id: &str, y: f64) -> Gap {
    let Ok(all) = lane.query_selector_all("[data-task],[data-note],[data-slot]") else { return Gap::End };
    // Chỗ hở đang chừa đẩy các dòng dưới nó xuống. Trừ phần đó đi, không thì chỗ hở cứ nhảy qua nhảy lại.
    let (mut slot, mut pushed) = (None, 0.0);
    let mut rows = vec![];
    for row in (0..all.length()).filter_map(|i| all.item(i)?.dyn_into::<Element>().ok()) {
        let r = row.get_bounding_client_rect();
        if row.has_attribute("data-slot") {
            slot = Some(r.top());
            continue;
        }
        if let Some(top) = slot.take() {
            pushed = r.top() - top;
        }
        let id = row.get_attribute("data-task").or_else(|| row.get_attribute("data-note")).unwrap_or_default();
        rows.push(Row { id, top: r.top() - pushed, tall: r.height() });
    }
    gap_among(&rows, id, y)
}

/// Một dòng trong nhóm: mép trên và chiều cao.
struct Row {
    id: Id,
    top: f64,
    tall: f64,
}

/// Trước dòng đầu tiên có ngưỡng nằm dưới `y`. Vẫn đúng chỗ cũ thì là `Gap::None`.
///
/// Ngưỡng của một dòng thấp là tâm của nó. Thẻ cao như đếm ngày hay ảnh mà cũng đợi tới tâm thì kéo cả một quãng dài vẫn
/// không thấy gì đổi, nên chỉ cần lấn vào nó [`REACH`] px, tính từ phía món đang kéo đi tới.
fn gap_among(rows: &[Row], id: &str, y: f64) -> Gap {
    let old = rows.iter().position(|r| r.id == id);
    let turn = |i: usize, r: &Row| match old {
        Some(old) if i > old => r.top + REACH.min(r.tall / 2.0),
        Some(_) => r.top + r.tall - REACH.min(r.tall / 2.0),
        None => r.top + r.tall / 2.0,
    };
    let mut rest = rows.iter().enumerate().filter(|(_, r)| r.id != id).map(|(i, r)| (turn(i, r), r)).enumerate();
    match rest.find(|(_, (at, _))| y < *at) {
        Some((i, _)) if old == Some(i) => Gap::None,
        Some((_, (_, r))) => Gap::Before(r.id.clone()),
        None if old.is_some_and(|i| i + 1 == rows.len()) => Gap::None,
        None => Gap::End,
    }
}

/// Mọi phần tử dưới một điểm, trên cùng đứng trước.
fn stack((x, y): (f64, f64)) -> Vec<Element> {
    document().elements_from_point(x as f32, y as f32).iter().filter_map(|e| e.dyn_into().ok()).collect()
}

fn near(css: &str, e: &Element) -> Option<Element> {
    e.closest(css).ok().flatten()
}

/// Chỗ thả ở một điểm. Trên lịch, thẻ việc nằm đè lên ô ngày nên phải nhìn xuyên xuống.
fn under(at: (f64, f64)) -> Option<Element> {
    let list = stack(at);
    let day = list.iter().find_map(|e| near(r#"[data-drop^="day:"],[data-drop^="hour:"]"#, e));
    day.or_else(|| near("[data-drop]", list.first()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gap_follows_the_pointer_and_closes_over_the_old_place() {
        let rows = [("a", 0.0), ("b", 20.0), ("c", 40.0)].map(|(id, top)| Row { id: id.into(), top, tall: 20.0 });
        let before = |id: &str| Gap::Before(id.into());
        // Kéo "b": quanh chỗ cũ của nó thì không chừa gì.
        assert_eq!([5.0, 12.0, 49.0, 51.0].map(|y| gap_among(&rows, "b", y)), [before("a"), Gap::None, Gap::None, Gap::End]);
        assert_eq!([5.0, 29.0, 31.0, 90.0].map(|y| gap_among(&rows, "a", y)), [Gap::None, Gap::None, before("c"), Gap::End]);
        assert_eq!([12.0, 45.0, 90.0].map(|y| gap_among(&rows, "c", y)), [before("b"), Gap::None, Gap::None]);
        // Việc từ nhóm khác tới, và nhóm còn trống.
        assert_eq!([5.0, 40.0, 90.0].map(|y| gap_among(&rows, "x", y)), [before("a"), before("c"), Gap::End]);
        assert_eq!(gap_among(&[], "x", 5.0), Gap::End);
    }

    #[test]
    fn a_tall_card_gives_way_soon_after_the_pointer_enters_it() {
        let rows = [("a", 0.0), ("b", 180.0), ("c", 360.0)].map(|(id, top)| Row { id: id.into(), top, tall: 170.0 });
        let before = |id: &str| Gap::Before(id.into());
        // Kéo "a" xuống, rồi kéo "c" lên: lấn vào "b" 36 px là đổi chỗ, không phải đợi tới giữa thẻ.
        assert_eq!([215.0, 217.0, 395.0, 397.0].map(|y| gap_among(&rows, "a", y)), [Gap::None, before("c"), before("c"), Gap::End]);
        assert_eq!([315.0, 313.0, 135.0, 133.0].map(|y| gap_among(&rows, "c", y)), [Gap::None, before("b"), before("b"), before("a")]);
        // Món từ nhóm khác tới thì không có phía nào, nên vẫn theo tâm.
        assert_eq!([264.0, 266.0].map(|y| gap_among(&rows, "x", y)), [before("b"), before("c")]);
    }
}
