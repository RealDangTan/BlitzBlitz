//! Hoàn tác và làm lại, và hàng đợi giữ cho mọi việc tới phần nền đúng thứ tự đã làm.
//!
//! Phần nền biết hoàn tác một lần đổi, nhưng chưa trả lại số để làm lại lần đó. Nên ở đây nhớ mỗi bản ghi trước và
//! sau khi đổi; làm lại nghĩa là đặt lại đúng những ô đã khác, không đụng ô nào người dùng vừa sửa ở nơi khác.

use super::bench::Bench;
use super::scene::One;
use super::state::{Fit, Page};
use crate::prelude::*;
use blitz_core::ledger::Touched;
use serde_json::Value;
use std::collections::{HashSet, VecDeque};

/// Nhớ được chừng này bước.
const MOST: usize = 60;
/// Ngừng gõ chừng này mili giây thì ghi, và lần gõ đó thành một bước hoàn tác.
const PAUSE: u64 = 900;
/// Bút nghỉ chừng này mili giây thì các nét vừa viết mới vào mặt vẽ. Dài hơn khoảng nhấc bút giữa hai chữ.
const REST: u64 = 1500;

type Then = Box<dyn FnOnce(Bench, &Reply) + Send + Sync>;

struct Step {
    batch: Id,
    after: Vec<Touched>,
    board: Id,
}

struct Undone {
    before: Vec<Touched>,
    after: Vec<Touched>,
    board: Id,
}

enum Job {
    /// Việc cần làm, các bản tạm nó sẽ thay, và việc làm tiếp khi xong.
    Do(Box<Action>, Vec<(Id, Option<One>)>, Then),
    /// Ghi một nét bút, và bản tạm của nét đó.
    Ink(Box<Action>, One),
    Back,
    Forth,
    /// Nút Hoàn tác trên thông báo: bỏ đúng lần đổi đó.
    Take(Id),
}

#[derive(Clone, Copy)]
pub struct History {
    past: StoredValue<Vec<Step>>,
    ahead: StoredValue<Vec<Undone>>,
    jobs: StoredValue<VecDeque<Job>>,
    busy: StoredValue<bool>,
    /// Món đã đổi trong bản tạm mà chưa gửi đi, thường là đang gõ.
    unsent: StoredValue<HashSet<Id>>,
    /// Nét bút đã ghi xong mà màn hình chưa nhận, vì tay còn đang viết.
    inked: StoredValue<Vec<One>>,
}

impl History {
    pub fn new() -> History {
        History {
            past: StoredValue::new(vec![]),
            ahead: StoredValue::new(vec![]),
            jobs: StoredValue::new(VecDeque::new()),
            busy: StoredValue::new(false),
            unsent: StoredValue::new(HashSet::new()),
            inked: StoredValue::new(vec![]),
        }
    }
}

impl Bench {
    /// Gửi đi bản tạm của các món này, cùng những việc đi kèm. Tất cả là một bước hoàn tác.
    pub fn commit(self, ids: impl IntoIterator<Item = Id>, more: Vec<Action>, then: impl FnOnce(Bench, &Reply) + Send + Sync + 'static) {
        let shadow = self.shadow.with_untracked(|s| ids.into_iter().filter_map(|id| s.get(&id).map(|now| (id, now.clone()))).collect::<Vec<_>>());
        let (mut save, mut gone) = (vec![], vec![]);
        // Còn việc đang chờ thì chưa biết bản ghi sẽ ra sao, nên cứ gửi.
        let busy = self.history.busy.get_value();
        for (id, now) in &shadow {
            let had = self.base.with_untracked(|b| b.get(id).cloned());
            match now {
                Some(now) if busy || had.as_ref() != Some(now) => save.push(Record::from(now.item.clone())),
                None if busy || had.is_some() => gone.push((Kind::BoardItem, id.clone())),
                _ => {}
            }
        }
        if save.is_empty() && gone.is_empty() && more.is_empty() {
            self.settle(&shadow);
            return;
        }
        self.fit.set(Fit::Free);
        // Lưới board xếp và ghi ngày theo lần sửa cuối, nên board cũng được đánh dấu trong cùng bước.
        let touched_at = Some(self.app.now().now);
        save.extend(self.peek_board().map(|b| Record::from(Board { touched_at, ..b })));
        let mut all = vec![Action::Save(save)];
        if !gone.is_empty() {
            all.push(Action::Remove { items: gone });
        }
        all.extend(more);
        self.queue(Job::Do(Box::new(Action::Many(all)), shadow, Box::new(then)));
    }

    /// Một việc không đụng tới món nào của mặt vẽ, như đổi tên board.
    pub fn act(self, action: Action, then: impl FnOnce(Bench, &Reply) + Send + Sync + 'static) {
        self.flush();
        self.queue(Job::Do(Box::new(action), vec![], Box::new(then)));
    }

    /// Gửi sau, khi người dùng ngừng gõ.
    pub fn commit_soon(self, ids: impl IntoIterator<Item = Id>) {
        self.history.unsent.update_value(|u| u.extend(ids));
        self.fit.set(Fit::Free);
        self.saved.set(t!("Đang lưu"));
        self.later("unsent", PAUSE, move || self.flush());
    }

    /// Gửi ngay những gì còn chờ, và đưa các nét vừa viết vào mặt vẽ. Mọi thao tác khác gọi hàm này trước, để thứ tự các
    /// bước luôn đúng. Riêng nét bút tiếp theo chỉ gọi [`Bench::send_unsent`].
    pub fn flush(self) {
        self.dry();
        self.send_unsent();
    }

    pub fn send_unsent(self) {
        self.never_mind("unsent");
        let ids = self.history.unsent.try_update_value(std::mem::take).unwrap_or_default();
        if ids.is_empty() {
            return;
        }
        // Món chữ còn trống thì chưa đáng lưu.
        let blank = |id: &Id| self.peek(id).is_some_and(|t| t.what() == What::Text && t.text.trim().is_empty());
        let new = |id: &Id| self.base.with_untracked(|b| b.get(id).is_none());
        let ids: Vec<Id> = ids.into_iter().filter(|id| !(blank(id) && new(id))).collect();
        let titles = ids.iter().filter_map(|id| self.retitled(id)).collect();
        self.commit(ids, titles, |_, _| {});
    }

    // ---- Nét bút

    /// Bút vừa chạm: màn hình chỉ còn lo nét đang vẽ, cho tới khi [`Bench::dry`].
    pub fn start_ink(self) {
        self.send_unsent();
        self.app.hold();
        self.dry_soon();
    }

    /// Ghi một nét vừa vẽ xong. Nó được ghi ngay, là một bước hoàn tác riêng, nhưng chỉ nằm ở lớp nét ướt: đưa vào danh sách
    /// món thì mọi món của board phải xem lại mình, board càng nhiều nét càng lâu, và nét kế tiếp bị khựng.
    pub fn commit_ink(self, item: BoardItem) {
        let mut new = Thing { item, task: None };
        // Nét mới nằm trên cùng, và vẽ trong khung nào thì theo khung đó.
        let all = self.peek_all();
        let high = |list: &[One]| list.last().map_or(0.0, |t| t.z + 1.0);
        new.item.z = high(&all).max(self.wet.with_untracked(|w| high(w)));
        let around: Vec<&Thing> = all.iter().map(|t| &**t).chain([&new]).collect();
        let frame = rehome(&around, |t| t.id == new.id).pop().and_then(|(_, frame)| frame);
        new.item.frame = frame;
        let mut save = vec![Record::from(new.item.clone())];
        // Như `commit`, board cũng được đánh dấu là vừa sửa. Mỗi lượt viết một lần là đủ, vì trong lượt đó bản ghi của board ở
        // đây có thể đã cũ hơn phần nền.
        if self.wet.with_untracked(Vec::is_empty) {
            let touched_at = Some(self.app.now().now);
            save.extend(self.peek_board().map(|b| Record::from(Board { touched_at, ..b })));
        }
        let one = One::from(new);
        // Một việc khác vừa ghi xong giữa lúc đang vẽ thì màn hình đã thôi chờ.
        self.app.hold();
        self.fit.set(Fit::Free);
        self.wet.update(|w| w.push(one.clone()));
        self.queue(Job::Ink(Box::new(Action::Save(save)), one));
    }

    /// Đợi bút nghỉ rồi mới [`Bench::dry`]. Tay còn đang vẽ hay dời mặt vẽ thì đợi tiếp.
    pub fn dry_soon(self) {
        self.later("dry", REST, move || {
            if self.drag.with_value(Option::is_some) { self.dry_soon() } else { self.dry() }
        });
    }

    /// Đưa các nét của lượt viết vào mặt vẽ như mọi món khác, cùng những gì đã đổi trong lúc đó. Cả lượt chỉ tính lại một
    /// lần, vào lúc bút đã nghỉ hoặc khi có thao tác khác cần tới chúng.
    pub fn dry(self) {
        self.never_mind("dry");
        let own = |all: Vec<One>| all.into_iter().map(|t| (t.id.clone(), Some(t)));
        let wet = self.wet.get_untracked();
        if !wet.is_empty() {
            self.shadow.update(|s| s.extend(own(wet)));
            self.wet.set(vec![]);
        }
        self.app.release();
        // Nét nào đã ghi xong thì bản ghi của nó vừa về tới, bỏ bản tạm được rồi.
        let inked = self.history.inked.try_update_value(std::mem::take).unwrap_or_default();
        self.settle(&own(inked).collect::<Vec<_>>());
        if self.saved.get_untracked() == t!("Đang lưu") {
            self.all_saved();
        }
    }

    /// Dòng đầu của ghi chú đã thành Task là tên Task.
    fn retitled(self, id: &str) -> Option<Action> {
        let now = self.peek(id)?.task.clone()?;
        let title = now.title.trim().to_owned();
        let had = self.app.peek(|d| d.tasks.get(&now.id).map(|t| t.title.clone()))?;
        (!title.is_empty() && title != had).then(|| Action::Edit { ids: vec![now.id], edits: vec![Edit::Title(title)] })
    }

    pub fn back(self) {
        self.flush();
        self.queue(Job::Back);
    }

    pub fn forth(self) {
        self.flush();
        self.queue(Job::Forth);
    }

    /// Báo một câu, kèm nút Hoàn tác cho lần đổi vừa xong.
    pub fn say_undo(self, text: impl Into<String>, reply: &Reply) {
        let batch = reply.batch.clone();
        if batch.is_empty() {
            self.app.say(text);
            return;
        }
        self.app.say_button(text, t!("Hoàn tác"), move |()| {
            self.app.said.set(None);
            self.flush();
            self.queue(Job::Take(batch.clone()));
        });
    }

    fn queue(self, job: Job) {
        let h = self.history;
        h.jobs.update_value(|j| j.push_back(job));
        if h.busy.get_value() {
            return;
        }
        h.busy.set_value(true);
        spawn_local(async move {
            while let Some(job) = h.jobs.try_update_value(VecDeque::pop_front).flatten() {
                self.run(job).await;
            }
            h.busy.try_update_value(|b| *b = false);
        });
    }

    async fn run(self, job: Job) {
        let h = self.history;
        match job {
            Job::Do(action, shadow, then) => {
                self.saved.set(t!("Đang lưu"));
                match self.app.act_seen(*action).await {
                    Ok((reply, after)) => {
                        self.dry();
                        self.settle(&shadow);
                        if !reply.batch.is_empty() {
                            let board = self.board_id();
                            self.remember(Step { batch: reply.batch.clone(), after, board });
                            h.ahead.update_value(Vec::clear);
                        }
                        then(self, &reply);
                        self.all_saved();
                    }
                    Err(e) => {
                        self.settle(&shadow);
                        self.saved.set("");
                        self.app.say(e.0);
                    }
                }
            }
            Job::Ink(action, one) => {
                if self.saved.get_untracked() != t!("Đang lưu") {
                    self.saved.set(t!("Đang lưu"));
                }
                match self.app.act_quiet(*action).await {
                    Ok((reply, after)) => {
                        if !reply.batch.is_empty() {
                            self.remember(Step { batch: reply.batch, after, board: one.board.clone() });
                            h.ahead.update_value(Vec::clear);
                        }
                        h.inked.update_value(|i| i.push(one));
                        if !self.app.is_held() {
                            self.dry();
                        }
                    }
                    Err(e) => {
                        self.saved.set("");
                        self.dry();
                        self.settle(&[(one.id.clone(), Some(one))]);
                        self.app.say(e.0);
                    }
                }
            }
            Job::Back => {
                if let Some(step) = h.past.try_update_value(Vec::pop).flatten() {
                    self.take_back(step, true, true).await;
                }
            }
            Job::Take(batch) => {
                let top = h.past.with_value(|p| p.last().is_some_and(|s| s.batch == batch));
                let step = h.past.try_update_value(|p| p.iter().position(|s| s.batch == batch).map(|i| p.remove(i))).flatten();
                if let Some(step) = step {
                    self.take_back(step, top, false).await;
                }
            }
            Job::Forth => {
                let Some(step) = h.ahead.try_update_value(Vec::pop).flatten() else { return };
                match self.app.act_seen(self.app.peek(|d| again(d, &step.before, &step.after))).await {
                    Ok((reply, after)) => {
                        self.show_board(&step.board);
                        if !reply.batch.is_empty() {
                            self.remember(Step { batch: reply.batch, after, board: step.board });
                        }
                        self.all_saved();
                    }
                    Err(e) => self.app.say(e.0),
                }
            }
        }
        let can = (!h.past.with_value(Vec::is_empty), !h.ahead.with_value(Vec::is_empty));
        if self.can.get_untracked() != can {
            self.can.set(can);
        }
    }

    /// `top` là bước mới nhất. `show` là mở board của bước đó ra; nút trên thông báo thì để người dùng ở nguyên chỗ.
    async fn take_back(self, step: Step, top: bool, show: bool) {
        match self.app.undo_seen(&step.batch).await {
            Ok(before) => {
                self.app.said.set(None);
                if show {
                    self.show_board(&step.board);
                } else {
                    self.stay();
                }
                // Bỏ một bước ở giữa thì các bước sau vẫn còn, nên không có gì để "làm lại" theo thứ tự.
                if top {
                    self.history.ahead.update_value(|a| a.push(Undone { before, after: step.after, board: step.board }));
                }
                self.all_saved();
            }
            Err(e) => self.app.say(e.0),
        }
    }

    fn remember(self, step: Step) {
        self.history.past.update_value(|p| {
            p.push(step);
            let extra = p.len().saturating_sub(MOST);
            p.drain(..extra);
        });
    }

    /// Bước vừa đổi nằm ở board nào thì mở board đó ra cho thấy.
    fn show_board(self, id: &str) {
        self.let_go();
        let there = self.app.peek(|d| d.boards.get(id).is_some_and(|b| b.trashed.is_none()));
        if self.board_id() != id && there {
            self.go(id);
        } else {
            self.page.set(Page::Canvas);
        }
        self.stay();
    }

    /// Phần nền đã ghi xong: bỏ bản tạm, trừ món người dùng vừa đổi tiếp trong lúc chờ.
    fn settle(self, sent: &[(Id, Option<One>)]) {
        let still = |id: &Id, was: &Option<One>, now: &Option<One>| {
            let same = match (was, now) {
                (Some(a), Some(b)) => a.same(b),
                (None, None) => true,
                _ => false,
            };
            same && !self.history.unsent.with_value(|u| u.contains(id))
        };
        let done: Vec<&Id> = self.shadow.with_untracked(|s| {
            sent.iter().filter(|(id, was)| s.get(id).is_some_and(|now| still(id, was, now))).map(|(id, _)| id).collect()
        });
        if !done.is_empty() {
            self.shadow.update(|s| done.iter().for_each(|id| drop(s.remove(*id))));
        }
    }

    fn all_saved(self) {
        self.later("saved", 500, move || {
            let quiet = !self.history.busy.get_value() && self.history.unsent.with_value(HashSet::is_empty) && !self.app.is_held();
            if quiet {
                self.saved.set(t!("Đã lưu"));
            }
        });
    }
}

/// Việc làm lại một bước: ô nào khác giữa trước và sau thì đặt lại, trên bản ghi đang có bây giờ.
fn again(d: &Data, before: &[Touched], after: &[Touched]) -> Action {
    let (mut save, mut gone) = (vec![], vec![]);
    for a in after {
        let was = before.iter().find(|b| b.kind == a.kind && b.id == a.id);
        match (&a.now, was.and_then(|b| b.now.as_ref())) {
            (None, _) => gone.push((a.kind, a.id.clone())),
            (Some(then), None) => save.push(then.clone()),
            (Some(then), Some(was)) => save.extend(merged(d.get(a.kind, &a.id).as_ref().unwrap_or(was), was, then)),
        }
    }
    Action::Many(vec![Action::Save(save), Action::Remove { items: gone }])
}

fn merged(now: &Record, was: &Record, then: &Record) -> Option<Record> {
    let json = |r: &Record| serde_json::to_value(r).ok();
    let (mut out, was, then) = (json(now)?, json(was)?, json(then)?);
    let Value::Object(cells) = out.get_mut("body")? else { return None };
    for (name, value) in then.get("body")?.as_object()? {
        if was["body"].get(name) != Some(value) {
            cells.insert(name.clone(), value.clone());
        }
    }
    serde_json::from_value(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(x: f64, text: &str) -> BoardItem {
        BoardItem { id: "n".into(), created: Some(1), x, text: text.into(), ..BoardItem::default() }
    }

    fn seen(now: Option<BoardItem>) -> Touched {
        Touched { kind: Kind::BoardItem, id: "n".into(), now: now.map(Record::from) }
    }

    fn parts(action: Action) -> (Vec<Record>, Vec<(Kind, Id)>) {
        let Action::Many(all) = action else { panic!() };
        let mut all = all.into_iter();
        let (Some(Action::Save(save)), Some(Action::Remove { items })) = (all.next(), all.next()) else { panic!() };
        (save, items)
    }

    #[test]
    fn redo_moves_the_note_without_losing_words_typed_since() {
        let mut d = Data::default();
        d.put(note(0.0, "sửa ở máy khác").into());
        let (save, gone) = parts(again(&d, &[seen(Some(note(0.0, "cũ")))], &[seen(Some(note(40.0, "cũ")))]));
        assert_eq!(save, [Record::from(note(40.0, "sửa ở máy khác"))]);
        assert!(gone.is_empty());
    }

    #[test]
    fn redo_brings_back_what_was_added_and_drops_what_was_removed() {
        let d = Data::default();
        let (save, _) = parts(again(&d, &[seen(None)], &[seen(Some(note(1.0, "mới")))]));
        assert_eq!(save, [Record::from(note(1.0, "mới"))]);
        let (_, gone) = parts(again(&d, &[seen(Some(note(1.0, "mới")))], &[seen(None)]));
        assert_eq!(gone, [(Kind::BoardItem, Id::from("n"))]);
    }
}
