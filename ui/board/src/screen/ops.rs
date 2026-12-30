//! Thao tác trên các món của board. Mỗi hàm đổi bản tạm để thấy ngay, rồi gửi đi như một bước hoàn tác.

use super::bench::{Bench, name_of};
use super::canvas::type_look;
use super::gesture::anchored;
use super::state::{Side, Tool};
use crate::dom::text_size;
use crate::prelude::*;
use crate::preset::Preset;
use crate::words;
use blitz_core::Form;
use std::collections::{HashMap, HashSet};

/// Tên từng loại món trong câu "Đã xóa ...".
fn called(w: What) -> &'static str {
    match w {
        What::Note => t!("ghi chú"),
        What::Card => t!("thẻ task"),
        What::Link => t!("mũi tên"),
        What::Pic => t!("ảnh"),
        What::Path => t!("nét vẽ"),
        What::Frame => t!("cả khung"),
        What::Box => t!("ô"),
        What::Text => t!("chữ"),
        What::Dot => t!("màu"),
        What::Stamp => "sticker",
    }
}

/// Đưa món sang lớp nào: một lớp lên hay xuống, hoặc tới tận cùng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Up,
    Down,
    Top,
    Bottom,
}

impl Bench {
    /// Món mới trên board này, nằm trên cùng.
    pub fn fresh(self, kind: ItemKind, x: f64, y: f64) -> BoardItem {
        BoardItem { id: self.new_id(), created: Some(self.app.now().now), board: self.board_id(), kind, x, y, ..BoardItem::default() }
    }

    /// Món mới mặc kiểu mà người dùng đã chọn cho công cụ này.
    pub fn styled(self, tool: Tool, item: BoardItem) -> BoardItem {
        self.options.with_untracked(|o| match o.sample(tool) {
            Some(sample) => dress(sample, item),
            None => item,
        })
    }

    fn thing(self, item: BoardItem) -> Thing {
        let bare = Thing { item, task: None };
        self.app.peek(|d| Thing::read(d, &bare.item)).unwrap_or(bare)
    }

    pub fn top(self) -> f64 {
        self.peek_all().last().map_or(0.0, |t| t.z + 1.0)
    }

    /// Đặt món mới lên board và chọn món đầu. `write` thì gõ chữ vào nó luôn.
    pub fn put(self, items: Vec<BoardItem>, write: bool) {
        self.flush();
        self.naming.set(None);
        let top = self.top();
        let ids: Vec<Id> = items.iter().map(|i| i.id.clone()).collect();
        let Some(first) = ids.first().cloned() else { return };
        self.show_all(items.into_iter().enumerate().map(|(i, item)| self.thing(BoardItem { z: top + i as f64, ..item })));
        self.rehome(|t| t.id == first);
        self.picked.set(vec![first.clone()]);
        self.adding.set(false);
        self.shut_cards();
        self.tool.set(Tool::Select);
        if write {
            // Gõ ngay sau khi đặt thì chữ và món là một bước hoàn tác.
            self.write.set(first.clone());
            self.commit_soon(ids);
        } else {
            self.write.set(Id::new());
            self.commit(ids, vec![], |_, _| {});
        }
        self.later("show", 40, move || self.show(&first));
    }

    /// Món nằm trong khung nào thì theo khung đó. Trả về những món vừa đổi khung.
    pub fn rehome(self, moved: impl Fn(&Thing) -> bool) -> Vec<Id> {
        let all = self.peek_all();
        let list: Vec<&Thing> = all.iter().map(|t| &**t).collect();
        let next: Vec<Thing> = rehome(&list, moved)
            .into_iter()
            .map(|(t, frame)| Thing { item: BoardItem { frame, ..t.item.clone() }, task: t.task.clone() })
            .collect();
        let ids = next.iter().map(|t| t.id.clone()).collect();
        if !next.is_empty() {
            self.show_all(next);
        }
        ids
    }

    /// Đổi vài món cùng một cách rồi lưu.
    pub fn alter(self, ids: &[Id], f: impl Fn(&mut BoardItem)) {
        self.flush();
        let next: Vec<Thing> = ids.iter().filter_map(|id| self.peek(id)).map(|t| changed(&t, &f)).collect();
        self.show_all(next);
        self.commit(ids.to_vec(), vec![], |_, _| {});
    }

    /// Đổi kiểu của món đang chọn, hoặc của công cụ đang cầm.
    pub fn restyle(self, f: impl Fn(&mut BoardItem)) {
        let tool = self.tool.get_untracked();
        if tool != Tool::Select {
            self.options.update(|o| {
                if let Some(i) = o.sample_mut(tool) {
                    f(i);
                }
            });
            return;
        }
        self.flush();
        let Some(t) = self.peek_sel().and_then(|id| self.peek(&id)) else { return };
        // Chữ đổi phông hay đổi cỡ thì khung của món chữ phải đo lại. Hình đang chứa trọn chữ thì sau đó vẫn chứa trọn.
        let mut now = changed(&t, f);
        if self.holds(&t) && !self.holds(&now) {
            now = self.grow(now);
        }
        self.show_as(self.fit_text(now, f64::INFINITY));
        self.commit([t.id.clone()], vec![], |_, _| {});
    }

    /// Như [`Bench::restyle`], cho thứ đổi liên tục như lúc kéo trong bảng chọn màu: thấy ngay, còn ghi thì đợi tay dừng lại,
    /// nên cả lần chọn là một bước hoàn tác.
    pub fn repaint(self, f: impl Fn(&mut BoardItem)) {
        if self.tool.get_untracked() != Tool::Select {
            self.restyle(f);
            return;
        }
        let Some(t) = self.peek_sel().and_then(|id| self.peek(&id)) else { return };
        self.show_as(changed(&t, f));
        self.commit_soon([t.id.clone()]);
    }

    /// Các món đang chọn, cùng mọi thứ nằm trong những khung đang chọn.
    pub fn with_inside(self, ids: &[Id]) -> Vec<Thing> {
        let chosen: HashSet<&Id> = ids.iter().collect();
        let mine = |t: &Thing| chosen.contains(&t.id) || t.frame.as_ref().is_some_and(|f| chosen.contains(f));
        self.peek_all().iter().filter(|t| mine(t)).map(|t| (**t).clone()).collect()
    }

    pub fn nudge(self, x: f64, y: f64) {
        let moved: Vec<Thing> = self.with_inside(&self.picked.get_untracked()).iter().map(|t| changed(t, |i| shift(i, x, y))).collect();
        let ids: Vec<Id> = moved.iter().map(|t| t.id.clone()).collect();
        self.show_all(moved);
        self.commit_soon(ids);
    }

    pub fn select_all(self) {
        self.pick(self.peek_all().iter().filter(|t| !t.is_tied() && t.frame.is_none()).map(|t| t.id.clone()).collect());
    }

    // ---- Gõ chữ

    pub fn typed(self, id: &str, text: String) {
        let Some(old) = self.peek(id) else { return };
        // Trên điện thoại thì chữ xuống dòng ở mép màn hình, để luôn thấy chỗ đang gõ.
        let room = if self.phone { (self.size.get_untracked().w - 40.0) * 100.0 / self.camera.get_untracked().zoom } else { f64::INFINITY };
        let mut now = self.fit_text(self.grow(changed(&old, |i| i.text = text.clone())), room);
        if let Some(task) = &mut now.task {
            task.title = text.trim_start().lines().next().unwrap_or_default().to_owned();
        }
        self.show_as(now);
        self.commit_soon([id.to_owned()]);
    }

    /// Món chữ rộng theo chữ, tới `room` thì xuống dòng. Người dùng đã tự kéo bề ngang thì giữ đúng bề ngang đó. Bề cao luôn
    /// theo chữ. Các món khác giữ nguyên.
    pub fn fit_text(self, t: Thing, room: f64) -> Thing {
        let Some(home) = self.root.get_untracked().filter(|_| t.what() == What::Text) else { return t };
        let words = if t.text.is_empty() { t!("Gõ chữ") } else { &t.text };
        let most = if t.fixed { t.w } else { (t.item.size * 22.0).min(room) };
        let Some((w, h)) = text_size(&home, words, &type_look(&t), most) else { return t };
        changed(&t, |i| {
            // Chừa chỗ cho con trỏ đứng sau chữ cuối.
            i.w = if i.fixed { i.w } else { w + 6.0 };
            i.h = h;
        })
    }

    /// Chữ của một hình cao bao nhiêu khi mỗi dòng rộng `room`.
    fn tall(self, t: &Thing, skin: &Skin, room: f64) -> f64 {
        let size = self.root.get_untracked().and_then(|home| text_size(&home, &t.text, &skin.font.look(skin.size), room));
        size.map_or(0.0, |(_, h)| h)
    }

    /// Hình cao lên cho vừa chữ, mép trên đứng yên. Hình không bao giờ tự thấp xuống, vì bề cao là do người dùng chọn.
    fn grow(self, t: Thing) -> Thing {
        if t.what() != What::Box {
            return t;
        }
        let ((w, h), skin) = (t.size(), Skin::read(&t));
        let high = words::grown(t.shape(), w, h, &skin, |room| self.tall(&t, &skin, room));
        if high > h { anchored(&t, &changed(&t, |i| i.h = high)) } else { t }
    }

    /// Hình đang hiện trọn chữ của nó. Món khác thì không phải lo chuyện này.
    fn holds(self, t: &Thing) -> bool {
        if t.what() != What::Box {
            return true;
        }
        let ((w, h), skin) = (t.size(), Skin::read(t));
        let [_, right, _, left] = words::pad(t.shape(), w, h, &skin);
        self.tall(t, &skin, (w - left - right).max(1.0)) <= words::rows(t.shape(), w, h, &skin) * skin.step() + 1.0
    }

    /// Con trỏ rời ô đang gõ. Chữ còn trống thì bỏ món chữ đi.
    pub fn left(self, id: &str) {
        if self.write.with_untracked(|w| w == id) {
            self.write.set(Id::new());
        }
        let empty = self.peek(id).is_some_and(|t| t.what() == What::Text && t.text.trim().is_empty());
        self.flush();
        if !empty {
            return;
        }
        self.picked.update(|p| p.retain(|x| x != id));
        if self.base.with_untracked(|b| b.get(id).is_some()) {
            self.hide([id.to_owned()]);
            self.commit([id.to_owned()], vec![], |_, _| {});
        } else {
            self.forget(id);
        }
    }

    // ---- Task

    /// Biến các ghi chú này thành Task, mỗi ghi chú một Task.
    pub fn make(self, ids: &[Id]) {
        self.flush();
        let ready = |t: &Thing| t.kind == ItemKind::Note && !t.text.trim().is_empty();
        let notes: Vec<Id> = ids.iter().filter(|id| self.peek(id).is_some_and(|t| ready(&t))).cloned().collect();
        if notes.is_empty() {
            // Ghi chú còn trống thì mời gõ tên việc trước.
            if let [one] = ids {
                self.write_on(one);
            }
            return;
        }
        self.write.set(Id::new());
        let (place, n) = (self.peek_dest(), notes.len());
        let one = ids.len() < 2;
        self.act(Action::NotesToTasks { items: notes }, move |b, reply| {
            b.say_undo(if one { t!("Đã thêm task vào {place}", place) } else { t!("Đã thêm {n} task vào {place}", n, place) }, reply);
        });
    }

    pub fn tick(self, id: &str) {
        let Some(task) = self.peek(id).and_then(|t| t.task.clone()).filter(|t| t.form == Form::Todo) else { return };
        let action = if task.done { Action::Undone { id: task.id } } else { Action::Done { id: task.id, on: None } };
        self.act(action, move |b, reply| {
            if !task.done {
                b.say_undo(t!("Xong rồi, trong {} cũng đã tick", task.place), reply);
            }
        });
    }

    /// Đặt một Task có sẵn lên board. Nó đã ở trên board thì chỉ chọn nó.
    pub fn place_task(self, task: &str, at: Option<Spot>) {
        let there = self.peek_all().iter().find(|t| t.item.task.as_deref() == Some(task)).map(|t| t.id.clone());
        if let Some(id) = there {
            self.write.set(Id::new());
            self.pick(vec![id.clone()]);
            self.show(&id);
            self.edit_here(&id);
            return;
        }
        let at = self.card_spot(at);
        let item = BoardItem { task: Some(task.to_owned()), ..self.fresh(ItemKind::Task, at.x, at.y) };
        let id = item.id.clone();
        self.put(vec![item], false);
        self.edit_here(&id);
    }

    /// Vừa đặt một Task xuống thì mở nó ra ngay tại chỗ để sửa. Trên điện thoại khung sửa che cả trang, nên cứ để người dùng
    /// đặt tiếp.
    fn edit_here(self, id: &str) {
        if !self.phone {
            self.open_task(id);
        }
    }

    /// Tạo một Task mới rồi đặt lên board, trong cùng một bước hoàn tác.
    pub fn new_task(self, title: &str) {
        self.flush();
        let at = self.card_spot(None);
        // Đi qua một ghi chú không màu, để phần nền tự đặt Task vào đúng nơi và nối hai bên lại.
        let item = BoardItem { z: self.top(), text: title.to_owned(), ..self.fresh(ItemKind::Note, at.x, at.y) };
        let id = item.id.clone();
        let steps = vec![Action::Save(vec![item.into()]), Action::NotesToTasks { items: vec![id.clone()] }];
        self.act(Action::Many(steps), move |b, _| {
            b.pick(vec![id.clone()]);
            b.show(&id);
            b.edit_here(&id);
        });
    }

    /// Góc của thẻ Task mới: dưới chỗ vừa thả, chỗ đã nhắm sẵn, hoặc một chỗ trống.
    fn card_spot(self, at: Option<Spot>) -> Spot {
        let aimed = self.aimed.get_untracked();
        self.aimed.set(None);
        at.map(card_corner).or(aimed).unwrap_or_else(|| self.open_spots(&[CARD])[0])
    }

    /// Chỗ trống gần giữa màn hình cho từng món, theo cỡ của nó.
    pub fn open_spots(self, sizes: &[(f64, f64)]) -> Vec<Spot> {
        let taken: Vec<Rect> = self.peek_all().iter().filter(|t| !t.is_link()).map(|t| t.bounds()).collect();
        open_spots(sizes, self.window(), taken)
    }

    pub fn open_task(self, id: &str) {
        if let Some(task) = self.peek(id).and_then(|t| t.task.clone()) {
            self.open_side(Side::Detail(task.id));
        }
    }

    // ---- Xóa

    pub fn remove(self, ids: Vec<Id>) {
        self.flush();
        let all = self.peek_all();
        let Some(first) = ids.first().and_then(|id| self.peek(id)) else { return };
        let inside = self.with_inside(&ids);
        // Xóa một hình thì mũi tên nối vào nó đi theo. Xóa một mũi tên thì mũi tên bám vào nó chỉ buông ra.
        let shapes: HashSet<&Id> = inside.iter().filter(|t| !t.is_link()).map(|t| &t.id).collect();
        let cut = |id: &Option<Id>| id.as_ref().is_some_and(|id| shapes.contains(id));
        let wires = all.iter().filter(|t| cut(&t.from) || cut(&t.to)).map(|t| &t.id);
        let gone: HashSet<Id> = inside.iter().map(|t| &t.id).chain(wires).cloned().collect();
        let what = if ids.len() > 1 { t!("{} món", ids.len()) } else { called(first.what()).to_owned() };
        let tail = if ids.len() < 2 {
            first.task.as_ref().map(|t| t!(". Task vẫn còn trong {}", t.place)).unwrap_or_default()
        } else if ids.iter().filter_map(|id| self.peek(id)).any(|t| t.task.is_some()) {
            t!(". Task vẫn còn trong Tasks").to_owned()
        } else {
            String::new()
        };
        self.let_go();
        let loose = self.let_loose(&gone);
        self.hide(gone.iter().cloned());
        self.commit(gone.into_iter().chain(loose), vec![], move |b, reply| b.say_undo(t!("Đã xóa {what}{tail}", what, tail), reply));
        self.stay();
    }

    /// Bỏ khung nhưng giữ mọi thứ bên trong.
    pub fn unframe(self, id: &str) {
        self.flush();
        let kids: Vec<Thing> = self.peek_all().iter().filter(|t| t.frame.as_deref() == Some(id)).map(|t| changed(t, |i| i.frame = None)).collect();
        let ids: Vec<Id> = kids.iter().map(|t| t.id.clone()).collect();
        self.show_all(kids);
        let loose = self.let_loose(&HashSet::from([id.to_owned()]));
        self.hide([id.to_owned()]);
        self.pick(ids.clone());
        self.commit(ids.into_iter().chain(loose).chain([id.to_owned()]), vec![], |b, reply| b.say_undo(t!("Đã bỏ khung, đồ bên trong vẫn còn"), reply));
    }

    // ---- Nhân đôi, copy, dán

    /// Những món này, đồ trong khung của chúng, và mũi tên nối giữa chúng.
    pub fn bundle(self, ids: &[Id]) -> Vec<Thing> {
        bundled(&self.peek_all().iter().map(|t| &**t).collect::<Vec<_>>(), &self.with_inside(ids))
    }

    pub fn copy(self) {
        self.flush();
        let list = self.bundle(&self.picked.get_untracked());
        if !list.is_empty() {
            self.clip.set_value((list, 0));
        }
    }

    pub fn has_clip(self) -> bool {
        self.clip.with_value(|c| !c.0.is_empty())
    }

    pub fn paste(self) {
        let (list, times) = self.clip.get_value();
        if list.is_empty() {
            return;
        }
        self.clip.update_value(|c| c.1 = times + 1);
        self.place_copy(&list, 28.0 * (times + 1) as f64);
    }

    pub fn double(self) {
        let list = self.bundle(&self.picked.get_untracked());
        if !list.is_empty() {
            self.place_copy(&list, 28.0);
        }
    }

    fn place_copy(self, list: &[Thing], by: f64) {
        self.flush();
        let made = self.twins(list, by);
        self.show_all(made.iter().cloned());
        self.keep_twins(&made);
    }

    /// Bản chép của các món này, lệch đi `by` và nằm trên cùng. Chưa hiện ra và chưa lưu.
    pub fn twins(self, list: &[Thing], by: f64) -> Vec<Thing> {
        copies(list, by, &self.board_id(), self.top(), || self.new_id()).into_iter().map(|i| self.thing(i)).collect()
    }

    /// Các bản chép đã đứng đúng chỗ trên mặt vẽ: tìm khung cho chúng, chọn chúng, rồi lưu thành một bước.
    pub fn keep_twins(self, made: &[Thing]) {
        let ids: Vec<Id> = made.iter().map(|t| t.id.clone()).collect();
        // Đồ trong khung được chép theo, và mũi tên nối giữa các bản chép, thì đi cùng chứ không được chọn riêng.
        let outer: Vec<Id> = made.iter().filter(|t| !t.is_tied() && !t.frame.as_ref().is_some_and(|f| ids.contains(f))).map(|t| t.id.clone()).collect();
        self.rehome(|t| outer.contains(&t.id));
        self.pick(outer);
        self.commit(ids, vec![], |_, _| {});
    }

    // ---- Xếp lớp, gom, xếp ngay ngắn

    /// Đưa các món này, cùng đồ trong khung của chúng, sang lớp khác.
    pub fn order(self, ids: &[Id], to: Layer) {
        self.flush();
        let all = self.peek_all();
        let moving: HashSet<Id> = self.with_inside(ids).into_iter().map(|t| t.id.clone()).collect();
        let seen: Vec<(&Thing, Option<Rect>)> = all.iter().map(|t| (&**t, untrack(|| self.area(t)))).collect();
        let next = restack(&seen, &moving, to);
        if next.is_empty() {
            return;
        }
        self.show_all(next.iter().map(|(i, z)| changed(seen[*i].0, |item| item.z = *z)));
        self.commit(next.iter().map(|(i, _)| all[*i].id.clone()).collect::<Vec<_>>(), vec![], |_, _| {});
    }

    /// Gom các món đang chọn vào một khung mới, nằm dưới cùng.
    pub fn gather(self) {
        self.flush();
        let list: Vec<Thing> = self.picked.get_untracked().iter().filter_map(|id| self.peek(id)).map(|t| (*t).clone()).collect();
        let Some(r) = bound(list.iter().filter(|t| !t.is_tied()).filter_map(|t| untrack(|| self.area(t)))) else { return };
        let low = self.peek_all().first().map_or(0.0, |t| t.z) - 1.0;
        let frame = BoardItem { w: r.w + 48.0, h: r.h + 64.0, z: low, hue: Some(Hue::Mint), ..self.fresh(ItemKind::Frame, r.x - 24.0, r.y - 38.0) };
        let id = frame.id.clone();
        // Khung nằm trong khung thì không: khung cũ giữ nguyên chỗ, chỉ đồ rời mới vào khung mới.
        let kids: Vec<Thing> = list.iter().filter(|t| t.what() != What::Frame && !t.is_tied()).map(|t| changed(t, |i| i.frame = Some(id.clone()))).collect();
        let ids: Vec<Id> = kids.iter().map(|t| t.id.clone()).chain([id.clone()]).collect();
        self.show_all(kids);
        self.show_as(self.thing(frame));
        self.write_on(&id);
        self.commit_soon(ids);
    }

    pub fn tidy(self) {
        self.flush();
        let list: Vec<(Id, Rect)> =
            self.picked.get_untracked().iter().filter_map(|id| self.peek(id)).filter(|t| !t.is_link()).map(|t| (t.id.clone(), t.rect())).collect();
        let placed: HashMap<Id, Spot> = tidy(&list).into_iter().collect();
        let from: HashMap<Id, Rect> = list.into_iter().collect();
        // Khung dời đi thì đồ bên trong dời theo.
        let next: Vec<Thing> = self
            .with_inside(&self.picked.get_untracked())
            .iter()
            .filter_map(|t| {
                if let Some(p) = placed.get(&t.id) {
                    return Some(changed(t, |i| (i.x, i.y, i.tilt) = (p.x, p.y, 0.0)));
                }
                let frame = t.frame.as_ref()?;
                let (p, r) = (placed.get(frame)?, from.get(frame)?);
                Some(changed(t, |i| shift(i, p.x - r.x, p.y - r.y)))
            })
            .collect();
        let ids: Vec<Id> = next.iter().map(|t| t.id.clone()).collect();
        self.show_all(next);
        self.commit(ids, vec![], |_, _| {});
    }

    // ---- Món mới

    /// Bấm một chấm quanh món: thêm ô kế tiếp và nối lại.
    pub fn next(self, id: &str, side: char) {
        let Some(t) = self.peek(id) else { return };
        let (r, note) = (t.bounds(), t.what() == What::Note);
        let (w, h) = if note { NOTE } else { BOX };
        let (x, y) = match side {
            'r' => (r.r() + 62.0, near(r.cy() - h / 2.0)),
            'l' => (r.x - 62.0 - w, near(r.cy() - h / 2.0)),
            _ => (near(r.cx() - w / 2.0), r.b() + 62.0),
        };
        let kind = if note { ItemKind::Note } else { ItemKind::Shape };
        let paint = if note { t.paint.clone() } else { String::new() };
        let new = BoardItem { w, hue: t.hue.filter(|_| note), paint, raw: t.raw, ..self.fresh(kind, x, y) };
        let link = self.styled(Tool::Arrow, BoardItem { from: Some(id.to_owned()), to: Some(new.id.clone()), ..self.fresh(ItemKind::Arrow, 0.0, 0.0) });
        self.put(vec![new, link], true);
    }

    /// Đọc cỡ thật của những ảnh chưa biết cỡ (`w` và `h` còn là 0) rồi mới làm tiếp, để khung đúng tỉ lệ ngay từ đầu.
    fn with_sizes(self, mut pics: Vec<BoardItem>, then: impl FnOnce(Bench, Vec<BoardItem>) + 'static) {
        let blind = |i: &BoardItem| (i.w == 0.0).then(|| picture_url(&Thing { item: i.clone(), task: None }.art(), true)).flatten();
        if pics.iter().all(|i| blind(i).is_none()) {
            then(self, pics);
            return;
        }
        spawn_local(async move {
            for i in &mut pics {
                if let Some(url) = blind(i) {
                    (i.w, i.h) = ::parts::real_size(&url).await.unwrap_or_default();
                }
            }
            then(self, pics);
        });
    }

    /// Đặt một ảnh: vào ô ảnh `slot` nếu có, không thì thành món mới có tâm ở `p`. `w` và `h` của `pic` là cỡ thật của ảnh.
    pub fn picture(self, pic: BoardItem, p: Spot, slot: Option<Id>) {
        self.with_sizes(vec![pic], move |b, pics| pics.into_iter().for_each(|pic| b.lay(pic, p, slot.clone())));
    }

    fn lay(self, pic: BoardItem, p: Spot, slot: Option<Id>) {
        let holder = slot.and_then(|id| self.peek(&id)).filter(|t| t.kind == ItemKind::Image && t.look != "sketch");
        if let Some(t) = holder {
            let (id, r) = (t.id.clone(), t.rect());
            // Ô của mood board giữ nguyên khung và ảnh lấp đầy nó. Ô hay ảnh đứng riêng thì khung theo tỉ lệ của ảnh mới.
            let alone = t.frame.is_none();
            let (w, h) = pic_size((pic.w, pic.h), r.w.max(r.h));
            self.end_crop();
            self.alter(std::slice::from_ref(&id), |i| {
                (i.look, i.media, i.file, i.crop) = (pic.look.clone(), pic.media.clone(), pic.file.clone(), None);
                if alone {
                    (i.x, i.y, i.w, i.h) = (near(r.cx() - w / 2.0), near(r.cy() - h / 2.0), w, h);
                }
            });
            self.tool.set(Tool::Select);
            self.picked.set(vec![id]);
            return;
        }
        let (w, h) = pic_size((pic.w, pic.h), PIC);
        let blank = self.fresh(ItemKind::Image, near(p.x - w / 2.0), near(p.y - h / 2.0));
        self.put(vec![BoardItem { w, h, look: pic.look, media: pic.media, file: pic.file, ..blank }], false);
    }

    /// Đặt nhiều ảnh từ bảng Ảnh: ảnh đầu vào ô đang chọn, các ảnh sau vào chỗ trống gần giữa màn hình.
    pub fn pictures(self, list: Vec<BoardItem>) {
        let slot = self.slot();
        self.with_sizes(list, move |b, list| b.lay_all(list, slot));
    }

    fn lay_all(self, list: Vec<BoardItem>, slot: Option<Thing>) {
        let sizes: Vec<(f64, f64)> = list.iter().map(|pic| pic_size((pic.w, pic.h), PIC)).collect();
        let (spots, one) = (self.open_spots(&sizes), list.len() == 1);
        for (i, ((pic, at), (w, h))) in list.into_iter().zip(spots).zip(sizes).enumerate() {
            let into = slot.as_ref().filter(|_| i == 0).map(|t| t.id.clone());
            self.lay(pic, Spot { x: at.x + w / 2.0, y: at.y + h / 2.0 }, into);
        }
        let Some(slot) = slot.filter(|_| one) else { return };
        let next = self.peek_all().iter().find(|t| t.is_slot() && t.frame.is_some() && t.frame == slot.frame && t.id != slot.id).map(|t| t.id.clone());
        if let Some(id) = next {
            self.picked.set(vec![id]);
        }
    }

    /// Ô ảnh trống đang được chọn.
    pub fn slot(self) -> Option<Thing> {
        let id = self.picked.with(|p| (p.len() == 1).then(|| p[0].clone()))?;
        self.see(&id).filter(|t| t.is_slot()).map(|t| (*t).clone())
    }

    /// Cất các file ảnh người dùng đưa vào rồi đặt lên board. File gốc vẫn ở chỗ cũ.
    pub fn take_files(self, files: Vec<web_sys::File>, then: impl FnOnce(Bench, Vec<BoardItem>) + 'static) {
        let blank = vec![pic_size((0.0, 0.0), PIC); files.len()];
        let (own, top, spots) = (self.board_id(), self.top(), self.open_spots(&blank));
        spawn_local(async move {
            let kept = ::parts::keep_photos(self.app, files).await;
            let media = |a: &::parts::Attach| BoardItem { media: a.src.strip_prefix("media:").map(Id::from), ..BoardItem::default() };
            let pics: Vec<BoardItem> = kept.all.iter().map(media).collect();
            if !pics.is_empty() && self.board_id() != own {
                // Đã mở board khác trong lúc đợi: ảnh vẫn về board lúc chọn.
                self.with_sizes(pics, move |b, pics| {
                    let place = |(i, (pic, at)): (usize, (BoardItem, Spot))| {
                        let (w, h) = pic_size((pic.w, pic.h), PIC);
                        BoardItem { board: own.clone(), media: pic.media, w, h, z: top + i as f64, ..b.fresh(ItemKind::Image, at.x, at.y) }.into()
                    };
                    let all = pics.into_iter().zip(spots).enumerate().map(place).collect();
                    let name = b.app.peek(|d| d.boards.get(&own).map(name_of)).unwrap_or_default();
                    b.app.send_undoable(Action::Save(all), move |_| t!("Đã thêm ảnh vào board “{name}”", name));
                });
            } else if !pics.is_empty() {
                then(self, pics);
            }
            if let Some(why) = kept.trouble {
                self.app.say(why);
            }
        });
    }

    // ---- Mẫu

    pub fn open_presets(self) {
        self.end_naming();
        self.end_writing();
        // Bảng ảnh trên máy tính nằm cạnh mặt vẽ nên cứ để đó; các bảng khác che mất chỗ mẫu sắp nằm.
        if self.side.with_untracked(Option::is_some) && (self.phone || self.has_card()) {
            self.close_side();
        }
        self.presets.set(true);
    }

    /// Đặt một mẫu lên board, thành một bước hoàn tác. Board trống thì mẫu nằm ở góc trên trái, còn không thì nằm bên
    /// phải mọi thứ đang có.
    pub fn use_preset(self, preset: &Preset) {
        self.presets.set(false);
        self.end_naming();
        self.end_writing();
        self.flush();
        if self.peek_board().is_none() {
            return;
        }
        let had = bound(self.solid());
        let (x, y) = had.map_or((48.0, 48.0), |r| (r.r() + 160.0, r.y));
        let list: Vec<Thing> = preset.items.iter().map(|t| self.fit_text(changed(t, |i| shift(i, x, y)), t.w)).collect();
        let made = copies(&list, 0.0, &self.board_id(), self.top(), || self.new_id());
        let ids: Vec<Id> = made.iter().map(|i| i.id.clone()).collect();
        self.let_go();
        self.tool.set(Tool::Select);
        self.show_all(made.into_iter().map(|i| self.thing(i)));
        let name = preset.name.clone();
        self.commit(ids, vec![], move |b, reply| b.say_undo(t!("Đã đặt mẫu “{name}”", name), reply));
        if had.is_none() {
            self.fit_all();
            return;
        }
        // Board đã có đồ thì chỉ nhìn vào mẫu vừa đặt, để chữ còn đọc được. Điện thoại chừa thêm chỗ cho cụm thu phóng.
        let low = if self.phone { 50.0 } else { 0.0 };
        let Window { w, h, .. } = self.window();
        self.camera.set(seat(list.iter().filter(|t| !t.is_link()).map(|t| t.rect()), 26.0, w, h - low));
    }
}

/// Góc trên trái của thẻ Task vừa thả ở `p`.
pub fn card_corner(p: Spot) -> Spot {
    Spot { x: p.x - CARD.0 / 2.0, y: p.y - 60.0 }
}

/// Bản sao của một món sau khi đổi.
pub fn changed(t: &Thing, f: impl Fn(&mut BoardItem)) -> Thing {
    let mut now = t.clone();
    f(&mut now.item);
    now
}

/// Dời một món. Đầu mũi tên đã bám vào thứ khác thì đi theo thứ đó, nên không tự dời.
pub fn shift(i: &mut BoardItem, x: f64, y: f64) {
    let by = |p: Option<Spot>| p.map(|p| Spot { x: p.x + x, y: p.y + y });
    if i.kind != ItemKind::Arrow {
        (i.x, i.y) = (i.x + x, i.y + y);
    }
    if i.from.is_none() {
        i.a = by(i.a);
    }
    if i.to.is_none() {
        i.b = by(i.b);
    }
}

/// Lớp mới của những món đang dời, theo chỗ đứng của chúng trong `all`, vốn xếp từ dưới lên. Trống là không có gì đổi.
///
/// Lên hay xuống một lớp là bước qua món gần nhất đang chồng lên. Bước qua một món nằm ở xa thì mắt không thấy gì đổi, nên
/// người dùng phải bấm mãi mới tới.
fn restack(all: &[(&Thing, Option<Rect>)], moving: &HashSet<Id>, to: Layer) -> Vec<(usize, f64)> {
    // Mặt vẽ luôn để khung dưới cùng, rồi tới mũi tên, rồi các món khác, nên chỉ so những món cùng loại với nhau.
    let rank = |i: usize| match all[i].0.what() {
        What::Frame => 0,
        What::Link => 1,
        _ => 2,
    };
    let meet = |a: usize, b: usize| rank(a) == rank(b) && all[a].1.zip(all[b].1).is_some_and(|(a, b)| a.touches(&b));
    let z = |i: usize| all[i].0.z;
    let (mine, rest): (Vec<usize>, Vec<usize>) = (0..all.len()).partition(|&i| moving.contains(&all[i].0.id));
    let (Some(&low), Some(&high)) = (mine.first(), mine.last()) else { return vec![] };
    let (n, last) = (mine.len(), all.len() - 1);
    let room = n as f64 + 1.0;
    // Những món phải dời, và khoảng lớp chúng chia nhau.
    let (go, from, until): (Vec<usize>, f64, f64) = match to {
        Layer::Top if low + n > last => return vec![],
        Layer::Bottom if high + 1 == n => return vec![],
        Layer::Top => (mine, z(last), z(last) + room),
        Layer::Bottom => (mine, z(0) - room, z(0)),
        Layer::Up => {
            let Some(over) = rest.into_iter().find(|&o| mine.iter().any(|&m| m < o && meet(m, o))) else { return vec![] };
            (mine.into_iter().filter(|&m| m < over).collect(), z(over), if over < last { z(over + 1) } else { z(over) + room })
        }
        Layer::Down => {
            let Some(under) = rest.into_iter().rev().find(|&o| mine.iter().any(|&m| m > o && meet(m, o))) else { return vec![] };
            (mine.into_iter().filter(|&m| m > under).collect(), if under > 0 { z(under - 1) } else { z(under) - room }, z(under))
        }
    };
    let step = (until - from) / (go.len() as f64 + 1.0);
    go.into_iter().enumerate().map(|(k, i)| (i, from + step * (k as f64 + 1.0))).collect()
}

/// Những món đã chọn, và mọi mũi tên chỉ nối giữa chúng, kể cả mũi tên bám vào mũi tên.
fn bundled(all: &[&Thing], chosen: &[Thing]) -> Vec<Thing> {
    let own: HashSet<&Id> = chosen.iter().map(|t| &t.id).collect();
    let mut out: Vec<Thing> = chosen.iter().filter(|t| !t.is_link()).cloned().collect();
    let mut have: HashSet<&Id> = chosen.iter().filter(|t| !t.is_link()).map(|t| &t.id).collect();
    let mut links: Vec<&Thing> = all.iter().copied().filter(|t| t.is_link()).collect();
    loop {
        let fits = |t: &&Thing| {
            let mut ends = [&t.from, &t.to].into_iter().flatten().peekable();
            (ends.peek().is_some() || own.contains(&t.id)) && ends.all(|id| have.contains(id))
        };
        let (fit, rest): (Vec<&Thing>, Vec<&Thing>) = links.into_iter().partition(fits);
        if fit.is_empty() {
            return out;
        }
        have.extend(fit.iter().map(|t| &t.id));
        out.extend(fit.into_iter().cloned());
        links = rest;
    }
}

/// Chép các món với id mới, lệch đi `by`. Khung và mũi tên trỏ theo bản chép.
pub fn copies(list: &[Thing], by: f64, board: &str, z: f64, mut new_id: impl FnMut() -> Id) -> Vec<BoardItem> {
    let ids: HashMap<Id, Id> = list.iter().map(|t| (t.id.clone(), new_id())).collect();
    let mapped = |id: &Option<Id>| id.as_ref().map(|id| ids.get(id).unwrap_or(id).clone());
    let copy = |(i, t): (usize, &Thing)| {
        let mut item = BoardItem {
            id: ids[&t.id].clone(),
            board: board.to_owned(),
            created: None,
            z: z + i as f64,
            from: mapped(&t.from),
            to: mapped(&t.to),
            // Khung không được chép theo thì ở board khác nó không còn nghĩa; `rehome` sẽ tìm khung mới.
            frame: t.frame.as_ref().and_then(|f| ids.get(f)).cloned(),
            ..t.item.clone()
        };
        shift(&mut item, by, by);
        item
    };
    list.iter().enumerate().map(copy).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_up_passes_only_the_nearest_item_in_the_way() {
        let item = |id: &str, kind: ItemKind, x: f64, z: f64| {
            let t = Thing { item: BoardItem { id: id.into(), kind, x, z, w: 100.0, h: 100.0, ..BoardItem::default() }, task: None };
            let r = t.bounds();
            (t, r)
        };
        let all = [
            item("khung", ItemKind::Frame, 0.0, 0.0),
            item("a", ItemKind::Shape, 0.0, 1.0),
            item("xa", ItemKind::Shape, 900.0, 2.0),
            item("b", ItemKind::Shape, 50.0, 3.0),
            item("c", ItemKind::Shape, 60.0, 4.0),
        ];
        let seen: Vec<(&Thing, Option<Rect>)> = all.iter().map(|(t, r)| (t, Some(*r))).collect();
        let go = |ids: &[&str], to: Layer| restack(&seen, &ids.iter().map(|id| Id::from(*id)).collect(), to);
        // Bước qua "b", không dừng ở món nằm xa.
        assert_eq!(go(&["a"], Layer::Up), [(1, 3.5)]);
        assert_eq!(go(&["c"], Layer::Down), [(4, 2.5)]);
        // Khung bên dưới không tính là vật cản, và món không chồng lên ai thì đứng yên.
        assert_eq!((go(&["a"], Layer::Down), go(&["xa"], Layer::Up)), (vec![], vec![]));
        // Cả nhóm giữ thứ tự với nhau. Món đã ở trên vật cản thì đứng yên.
        assert_eq!(go(&["a", "b"], Layer::Up), [(1, 5.0), (3, 6.0)]);
        assert_eq!(go(&["a", "c"], Layer::Up), [(1, 3.5)]);
        assert_eq!(go(&["a", "b"], Layer::Top), [(1, 5.0), (3, 6.0)]);
        assert_eq!(go(&["b", "c"], Layer::Bottom), [(3, -2.0), (4, -1.0)]);
        // Đã ở tận cùng rồi thì không có gì để lưu.
        assert_eq!((go(&["b", "c"], Layer::Top), go(&["khung"], Layer::Bottom)), (vec![], vec![]));
    }

    #[test]
    fn copies_point_at_each_other_and_not_at_the_originals() {
        let one = |id: &str, f: fn(&mut BoardItem)| changed(&Thing { item: BoardItem { id: id.into(), ..BoardItem::default() }, task: None }, f);
        let list = [
            one("frame", |i| i.kind = ItemKind::Frame),
            one("a", |i| i.frame = Some("frame".into())),
            one("b", |i| i.frame = Some("khung khác".into())),
            one("link", |i| {
                i.kind = ItemKind::Arrow;
                (i.from, i.to) = (Some("a".into()), Some("b".into()));
            }),
        ];
        let mut n = 0;
        let made = copies(&list, 28.0, "board", 10.0, || {
            n += 1;
            format!("new{n}")
        });
        let id = |i: usize| Some(made[i].id.clone());
        assert_eq!((made[1].frame.clone(), made[2].frame.clone()), (id(0), None));
        assert_eq!((made[3].from.clone(), made[3].to.clone()), (id(1), id(2)));
        assert_eq!((made[1].x, made[1].z, made[1].board.as_str()), (28.0, 11.0, "board"));
        assert!(made.iter().all(|i| i.id.starts_with("new")));
    }

    #[test]
    fn a_copy_takes_the_arrows_between_the_items_and_moves_only_their_loose_ends() {
        let p = |x: f64, y: f64| Some(Spot { x, y });
        let item = |id: &str| Thing { item: BoardItem { id: id.into(), ..BoardItem::default() }, task: None };
        let link = |id: &str, from: Option<&str>, to: Option<&str>, a: Option<Spot>, b: Option<Spot>| {
            changed(&item(id), |i| (i.kind, i.from, i.to, i.a, i.b) = (ItemKind::Arrow, from.map(Id::from), to.map(Id::from), a, b))
        };
        let all = [
            item("a"),
            item("b"),
            link("half", Some("a"), None, p(1.0, 0.5), p(50.0, 60.0)),
            link("on-arrow", Some("half"), Some("a"), p(0.5, 0.0), None),
            link("out", Some("a"), Some("b"), None, None),
            link("free", None, None, p(0.0, 0.0), p(9.0, 9.0)),
        ];
        let list = bundled(&all.iter().collect::<Vec<_>>(), &all[..1]);
        assert_eq!(list.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["a", "half", "on-arrow"]);
        assert_eq!(bundled(&all.iter().collect::<Vec<_>>(), &all[5..]).len(), 1);
        let mut n = 0;
        let made = copies(&list, 10.0, "board", 0.0, || {
            n += 1;
            format!("new{n}")
        });
        assert_eq!((made[1].a, made[1].b), (p(1.0, 0.5), p(60.0, 70.0)));
        assert_eq!(made[2].from.as_ref(), Some(&made[1].id));
    }
}
