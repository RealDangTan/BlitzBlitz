//! Ảnh và file nằm trên bảng. Ghi chú là Task, nằm ở `notes`.
use super::dropped::Drop;
use crate::prelude::*;
use blitz_core::Memo as Bit;
use blitz_core::list::Place;
use leptos::wasm_bindgen::JsCast;

impl State {
    /// Dán ảnh hay file lúc không gõ ở đâu cả thì nó lên bảng, như khi bấm ô "Media".
    pub fn catch_paste(self) {
        let paste = move |e: ev::ClipboardEvent| {
            let field = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.closest("input, textarea, [data-md]").is_ok_and(|f| f.is_some()));
            let files = pasted(&e);
            if field || files.is_empty() || e.default_prevented() {
                return;
            }
            e.prevent_default();
            self.take_files(files, self.bit_seat(Drop::First));
        };
        let live = window_event_listener(ev::paste, paste);
        on_cleanup(move || live.remove());
    }

    /// Mở hộp chọn file rồi thêm từng file đã chọn.
    pub fn add_media(self, to: Drop) {
        let seat = self.bit_seat(to);
        browse(false, move |files| self.take_files(files, seat));
    }

    /// Cất các file rồi đặt lên bảng, mỗi file một thẻ.
    fn take_files(self, files: Vec<web_sys::File>, seat: Seat) {
        spawn_local(async move {
            let kept = keep_files(self.app, files).await;
            let new: Vec<Bit> = kept.all.into_iter().map(|a| Bit { text: a.label, label: a.kind, src: a.src, ..Bit::default() }).collect();
            if !new.is_empty() {
                self.save_bits(new, seat, kept.trouble);
            } else if let Some(why) = kept.trouble {
                self.app.say(why);
            }
        });
    }

    /// Đang kéo file từ ngoài vào trên màn. Sáng chỗ sẽ nhận, giống khi kéo ô Media.
    pub fn file_over(self, e: &ev::DragEvent) {
        let key = self.file_key(e);
        if !key.is_empty() {
            e.prevent_default();
            if let Some(d) = e.data_transfer() {
                d.set_drop_effect("copy");
            }
        }
        self.show_over(key);
    }

    /// Thả file xuống: mỗi file thành một ảnh hoặc thẻ nằm đúng chỗ thả.
    pub fn file_drop(self, e: &ev::DragEvent) {
        let key = self.file_key(e);
        self.show_over(String::new());
        let files = files_in(e.data_transfer().and_then(|d| d.files()));
        if key.is_empty() || files.is_empty() {
            return;
        }
        e.prevent_default();
        self.take_files(files, self.bit_seat(self.bit_drop(&key)));
    }

    /// Chuột ra khỏi màn thì không còn chỗ nào nhận.
    pub fn file_out(self, e: &ev::DragEvent) {
        let to = e.related_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        let main = e.current_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        if !main.is_some_and(|m| m.contains(to.as_ref())) {
            self.show_over(String::new());
        }
    }

    /// Chỗ sẽ nhận file. Trang mô tả tự nhận file của nó.
    fn file_key(self, e: &ev::DragEvent) -> String {
        let files = !e.default_prevented() && e.data_transfer().is_some_and(|d| d.types().includes(&"Files".into(), 0));
        if files { self.file_spot((e.client_x() as f64, e.client_y() as f64)) } else { String::new() }
    }

    fn show_over(self, key: String) {
        if self.over.with_untracked(|o| *o != key) {
            self.over.set(key);
        }
    }

    /// Bấm vào một dòng của nhóm: ảnh và file thì mở chính nó, còn lại mở bảng chi tiết.
    pub fn open_line(self, id: Id) {
        if self.app.peek(|d| d.memos.contains_key(&id)) { self.open_bit(&id) } else { self.open(id) }
    }

    /// Bấm vào ảnh hay file trên bảng thì mở nó bằng app của máy. Android chưa làm được việc đó, mà ảnh thì đang hiện sẵn.
    pub fn open_bit(self, id: &str) {
        let Some(b) = self.app.peek(|d| d.memos.get(id).cloned()) else { return };
        let photo = Attach { kind: b.label, ..Attach::default() }.is_image();
        if let Some(media) = b.src.strip_prefix("media:").filter(|_| !(self.touch && photo)) {
            open_kept(self.app, media);
        }
    }

    pub fn bit_seat(self, to: Drop) -> Seat {
        let place = self.place.get_untracked();
        let here = place.folder().map(str::to_owned);
        let home = untrack(|| self.home());
        self.app.peek(|d| match to {
            Drop::In(id) => Seat { folder: d.sections.get(&id).and_then(|s| s.folder.clone()), section: Some(id) },
            Drop::Loose(folder) => Seat { folder, section: None },
            Drop::Folder(folder) => first_seat(d, folder.as_deref()),
            Drop::Last if place.has_sections() => {
                let last = d.sections_of(here.as_deref()).last().map(|s| s.id.clone());
                Seat { folder: here, section: last }
            }
            _ => home,
        })
    }

    /// `trouble` là câu nói về những file không cất được, thay cho câu báo thường.
    fn save_bits(self, new: Vec<Bit>, seat: Seat, trouble: Option<String>) {
        // Ảnh đứng chung một dãy với việc, nên xuống cuối là sau cả hai.
        let order = self.app.peek(|d| {
            let folder = seat.folder.as_deref();
            let tasks = d.live_tasks().filter(|t| d.folder_of(t) == folder).map(|t| t.order);
            tasks.chain(d.memos_of(folder).into_iter().map(|b| b.order)).fold(0.0, f64::max) + 1.0
        });
        let what = name_all(&new.iter().map(|b| b.label.as_str()).collect::<Vec<_>>());
        let ready = |(i, b): (usize, Bit)| {
            let (folder, section) = (seat.folder.clone(), seat.section.clone());
            Bit { folder, section, order: order + i as f64, ..b }.into()
        };
        let records: Vec<Record> = new.into_iter().enumerate().map(ready).collect();
        let lit = self.filter.with_untracked(|f| f.count() > 0);
        let place = self.place.get_untracked();
        let elsewhere = place != Place::of_folder(seat.folder.as_deref());
        let name = self.app.peek(|d| match &seat.section {
            Some(s) if !elsewhere => d.sections.get(s).map(|s| s.name.clone()),
            None if !elsewhere => None,
            _ => Some(seat_name(d, &seat)),
        });
        self.show_all();
        spawn_local(async move {
            let reply = match self.app.act(Action::Save(records)).await {
                Ok(reply) => reply,
                Err(e) => return self.app.say(e.0),
            };
            if let Some(why) = trouble {
                self.app.say_undo(why, reply.batch);
            } else {
                let at = name.map(|n| t!(" vào {n}", n)).unwrap_or_default();
                let also = if lit { t!(", đã bỏ lọc") } else { "" };
                self.app.say_undo(t!("Đã thêm {what}{at}{also}", what, at, also), reply.batch);
            }
            let Some(id) = reply.made.into_iter().next() else { return };
            self.later("show", 90, move || {
                self.show(self.find_in_board(&format!("[data-note=\"{id}\"],[data-sec=\"{id}\"]")));
            });
        });
    }

    /// Bỏ lọc và rời kiểu xem không có chỗ cho ghi chú và ảnh, để món vừa thêm hiện ra.
    pub fn show_all(self) {
        batch(|| {
            self.filter.set(Default::default());
            if matches!(self.look.get_untracked(), Look::Matrix | Look::Calendar) {
                self.look.set(Look::Board);
            }
        });
    }

    pub fn drop_bit(self, id: &str) {
        let Some(b) = self.app.peek(|d| d.memos.get(id).cloned()) else { return };
        self.app.send_undoable(Action::Remove { items: vec![(Kind::Memo, b.id)] }, move |_| t!("Đã bỏ “{}” khỏi board", b.text));
    }
}
