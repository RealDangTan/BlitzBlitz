//! Đi tới đâu, mở gì, và những việc gửi sang phần nền.
use super::arrange::fit_blocks;
use crate::dom::center_in_strip;
use crate::prelude::*;
use blitz_core::wire::Go;
use blitz_core::{FileMark, Project};
use web_sys::{Element, File};

impl State {
    // ---- Đi lại

    pub(super) fn scroller(self) -> Option<Element> {
        self.main.get_untracked()?.query_selector("[data-scroll]").ok().flatten()
    }

    pub fn go(self, view: Area, place: Option<Place>) {
        if self.skip.get_value() {
            return;
        }
        let place = place.unwrap_or_else(|| self.place.get_untracked());
        let moved = self.moves(view, &place);
        let back = if moved { vec![] } else { self.back.get_untracked() };
        self.turn_to(Way::Swap, view, place, back, 0);
    }

    pub fn go_place(self, place: Place) {
        self.go(Area::Files, Some(place));
    }

    /// Mở sâu vào từ một thẻ. Điện thoại nhớ chỗ đang đứng để quay lại.
    pub fn go_into(self, view: Area, place: Option<Place>) {
        if self.skip.get_value() {
            return;
        }
        let place = place.unwrap_or_else(|| self.place.get_untracked());
        let mut back = self.back.get_untracked();
        if self.phone && self.moves(view, &place) {
            let scroll = self.scroller().map_or(0, |b| b.scroll_top());
            back.push(Back { view: self.view.get_untracked(), place: self.place.get_untracked(), scroll });
        }
        self.turn_to(Way::In, view, place, back, 0);
    }

    pub fn go_back(self) {
        let mut back = self.back.get_untracked();
        if let Some(b) = back.pop() {
            self.turn_to(Way::Out, b.view, b.place, back, b.scroll);
        }
    }

    fn moves(self, view: Area, place: &Place) -> bool {
        self.view.get_untracked() != view || self.place.with_untracked(|p| p != place)
    }

    /// Làm `change`, và khi nó đưa sang chỗ khác thì làm trong một cảnh chuyển. Mở thêm thứ gì ở chỗ mới thì gọi hàm
    /// này bọc cả hai, để thứ đó không hiện ra khi còn ở chỗ cũ.
    pub(super) fn turn(self, way: Way, view: Area, place: &Place, change: impl FnOnce() + 'static) {
        if self.moves(view, place) { scene(way, change) } else { change() }
    }

    /// Những gì đang mở dở đóng lại ngay; chỉ việc đổi chỗ nằm trong cảnh chuyển.
    fn turn_to(self, way: Way, view: Area, place: Place, back: Vec<Back>, scroll: i32) {
        let moved = self.moves(view, &place);
        self.leave();
        let to = place.clone();
        self.turn(way, view, &to, move || {
            batch(|| {
                self.view.set(view);
                self.place.set(place);
                self.back.set(back);
                self.nav.set(false);
                if moved {
                    self.shown.set(STEP);
                    self.told.set(false);
                }
            });
            if self.phone && moved {
                request_animation_frame(move || {
                    if let Some(b) = self.scroller() {
                        fit_blocks(&b);
                        b.set_scroll_top(scroll);
                    }
                });
            }
        });
    }

    /// Đóng mọi thứ đang mở dở trên chỗ này. Chữ đang gõ thì cất lại chứ không bỏ.
    pub(crate) fn leave(self) {
        self.close_result();
        self.save_closing();
        self.stop_tape();
        self.stop_adding();
        self.never("hold");
        batch(|| {
            self.file.set(None);
            self.menu.set(None);
            self.stop_arrange();
            self.cover_open.set(false);
            self.win.set(None);
            self.win_swap.set(None);
            self.shop_got.set(None);
            self.zoom.set(100.0);
            self.fresh.set(vec![]);
            self.dropping.set(false);
        });
    }

    /// Project đầu tiên còn lại, hoặc Main khi không còn Project nào.
    pub(super) fn go_first(self) {
        let first = self.app.peek(|d| top_projects(d, &self.app.paths.get_untracked()).into_iter().next().map(|p| p.id));
        match first {
            Some(id) => self.go_place(Place::root(id)),
            None => self.go(Area::Main, Some(Place::default())),
        }
    }

    pub fn unfold(self, key: &str, on: bool) {
        self.opened.update(|o| {
            if on {
                o.insert(key.to_owned());
            } else {
                o.remove(key);
            }
        });
    }

    // ---- File

    /// Xem ngay trong app nếu được, không thì mở bằng phần mềm gốc.
    pub fn open_item(self, i: &Item) {
        if self.skip.get_value() {
            return;
        }
        if !i.in_app() {
            return self.open_out(i);
        }
        let dir = i.path().map(|p| dir_of(p).to_owned()).unwrap_or_default();
        let (place, key) = (Place { project: i.project.clone(), sub: dir }, i.key.clone());
        let to = place.clone();
        self.turn(Way::In, Area::Files, &to, move || {
            self.go_place(place);
            self.show_file(key);
        });
    }

    /// Đổi file đang xem.
    pub fn show_file(self, key: String) {
        self.stop_tape();
        self.zoom.set(100.0);
        self.file.set(Some(key));
        self.later("strip", 40, move || {
            let Some(root) = self.root.get_untracked() else { return };
            center_in_strip(&root);
        });
    }

    /// Sang file kế, hết thì vòng lại từ đầu.
    pub fn step(self, by: i32) {
        let all = untrack(|| self.items(&self.place.get()));
        let now = self.file.get_untracked().and_then(|k| all.iter().position(|i| i.key == k)).unwrap_or_default();
        if !all.is_empty() {
            let to = (now as i32 + by).rem_euclid(all.len() as i32) as usize;
            self.show_file(all[to].key.clone());
        }
    }

    pub fn open_out(self, i: &Item) {
        let name = app_of(&i.ext, self.touch);
        match &i.from {
            Source::Board(_) => self.to_tab.call("board"),
            Source::Disk(path) => {
                let (project, path, text) = (i.project.clone(), path.clone(), t!("Đang mở “{}” bằng {name}", i.title, name));
                self.tell(async move { api::open_file(&project, &path).await }, text);
            }
            Source::Copy(_, media) => {
                let (media, text) = (media.clone(), t!("Đang mở “{}” bằng {name}", i.title, name));
                self.tell(async move { api::open_media(&media).await }, text);
            }
        }
    }

    /// Mở File Explorer: chọn sẵn một file, hoặc mở hẳn một thư mục.
    pub fn reveal(self, i: &Item) {
        if let (Some(path), project) = (i.path().map(str::to_owned), i.project.clone()) {
            let folder = self.folder_of(&Place { project: project.clone(), sub: dir_of(&path).to_owned() });
            self.tell(async move { api::reveal_file(&project, &path).await }, t!("Đang mở {folder}", folder));
        }
    }

    pub fn open_folder(self, place: Place) {
        let folder = self.folder_of(&place);
        self.tell(async move { api::open_file(&place.project, &place.sub).await }, t!("Đang mở {folder}", folder));
    }

    /// Đường dẫn đầy đủ trên máy này.
    pub fn folder_of(self, place: &Place) -> String {
        self.app.paths.with_untracked(|p| p.get(&place.project).map(|base| join(base, &place.sub)).unwrap_or_default())
    }

    fn tell(self, work: impl Future<Output = Result<(), bridge::api::Oops>> + 'static, text: String) {
        spawn_local(async move {
            match work.await {
                Ok(()) => self.app.say(text),
                Err(e) => self.app.say(e.0),
            }
        });
    }

    /// Chép file vào Project đang mở. Máy này có thư mục thì chép vào đó, không thì cất một bản sao trong app.
    /// File gốc giữ nguyên, và thư mục chỉ có thêm chứ không mất gì.
    pub fn copy_in(self, files: Vec<File>) {
        let place = self.place.get_untracked();
        let Some(project) = self.app.peek(|d| d.projects.get(&place.project).cloned()) else { return };
        let linked = self.app.paths.with_untracked(|p| p.contains_key(&project.id));
        self.dropping.set(false);
        if files.is_empty() {
            return;
        }
        self.file.set(None);
        self.stop_tape();
        spawn_local(async move {
            let (mut done, mut trouble) = (vec![], None);
            for f in &files {
                let got = if linked { api::import(&project.id, f).await } else { self.keep_copy(&project, f).await };
                match got {
                    Ok(key) => done.push(key),
                    Err(e) => trouble = Some(e.0),
                }
            }
            if !done.is_empty() {
                self.go_place(Place::root(project.id.clone()));
                self.app.folder_rev.update(|r| *r.entry(project.id.clone()).or_default() += 1);
                self.fresh.set(done.clone());
            }
            match trouble {
                Some(why) if done.is_empty() => self.app.say(why),
                Some(why) => self.app.say(t!("Đã chép {} trong {} file. {why}", done.len(), files.len(), why)),
                None => self.app.say(t!("Đã chép {} file vào {}", done.len(), project.name)),
            }
        });
    }

    async fn keep_copy(self, project: &Project, f: &File) -> Result<String, bridge::api::Oops> {
        let media = api::media_add(f, &f.name()).await?;
        let id = mark_id(&project.id, &format!("{}/{media}", f.name()));
        let mark = FileMark { id: id.clone(), project: project.id.clone(), path: f.name(), media: Some(media), ..FileMark::default() };
        self.app.act(Action::Save(vec![mark.into()])).await?;
        Ok(format!("mark:{id}"))
    }

    pub fn is_pinned(self, i: &Item) -> bool {
        i.path().is_some_and(|p| self.app.peek(|d| d.file_marks.get(&mark_id(&i.project, p)).is_some_and(|m| m.pinned)))
    }

    /// Ghim một file để nó đứng sẵn dưới tên Project ở dock.
    pub fn toggle_pin(self, i: &Item) {
        let Some(path) = i.path() else { return };
        let id = mark_id(&i.project, path);
        let old = self.app.peek(|d| d.file_marks.get(&id).cloned());
        let mark = old.unwrap_or(FileMark { id, project: i.project.clone(), path: path.to_owned(), ..FileMark::default() });
        self.unfold(&i.project, true);
        self.app.send(Action::Save(vec![FileMark { pinned: !mark.pinned, ..mark }.into()]));
    }

    // ---- Project

    /// Gỡ khỏi Profile. Chỉ bản ghi trong app vào Thùng rác; thư mục và file trên máy không bị đụng tới.
    pub fn drop_project(self, id: &str) {
        let Some(p) = self.app.peek(|d| d.projects.get(id).cloned()) else { return };
        let here = self.place.with_untracked(|x| x.project == id);
        let text = t!("Đã gỡ {}. File trên máy còn nguyên", p.name);
        spawn_local(async move {
            match self.app.act(Action::Trash { kind: Kind::Project, id: p.id }).await {
                Ok(r) => {
                    if here {
                        self.go_first();
                    }
                    self.app.say_undo(text, r.batch);
                }
                Err(e) => self.app.say(e.0),
            }
        });
    }

    // ---- Task

    pub fn open_task(self, id: &str) {
        self.app.go.set(Some(Go::Task(id.to_owned())));
    }
}

/// ". +40 XP, vì 1 tiếng. Lên Level 9". Trống khi không có XP.
pub fn gains_text(reply: &Reply) -> String {
    let gains = reply.gains.iter().map(|(xp, why)| format!("+{xp} XP, {why}")).collect::<Vec<_>>().join(", ");
    let gains = if gains.is_empty() { gains } else { format!(". {gains}") };
    gains + &reply.news()
}
