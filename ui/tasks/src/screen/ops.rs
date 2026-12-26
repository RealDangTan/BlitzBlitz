//! Việc người dùng làm được trên màn: mở, tick, thêm, dời, xóa. Mỗi hàm là một lần gửi sang phần nền, kèm đúng câu báo
//! trên bản vẽ. Dùng chung cho cả `screen/` và `views/`.
use crate::prelude::*;
use blitz_core::list::Place;
use blitz_core::{Folder, Memo as Bit, Section, Task, fmt};

/// Màu xoay vòng cho Section mới.
const HUES: [Hue; 6] = [Hue::Yellow, Hue::Sky, Hue::Coral, Hue::Grape, Hue::Mint, Hue::Pink];

impl State {
    pub fn today(self) -> Day {
        self.app.now().today()
    }

    pub fn task(self, id: &str) -> Option<blitz_core::Task> {
        self.app.peek(|d| d.tasks.get(id).cloned())
    }

    /// Đang xem Archive, không phải đang tìm trong đó.
    pub fn in_archive(self) -> bool {
        self.place.get() == Place::Archive && !self.searching()
    }

    /// Để sau, Thôi và Archive: chỉ để đọc lại và lấy lại, không thêm việc mới vào được.
    pub fn on_shelf(self) -> bool {
        matches!(self.place.get(), Place::Archive | Place::Someday | Place::Dropped)
    }

    /// Kiểu xem đang vẽ. Đang tìm và các nơi cất việc thì luôn là danh sách; Archive có kiểu riêng nên là `None`.
    pub fn shown(self) -> Option<Look> {
        match self.place.get() {
            _ if self.searching() => Some(Look::List),
            Place::Archive => None,
            Place::Someday | Place::Dropped => Some(Look::List),
            _ => Some(self.look.get()),
        }
    }

    // ---- Xem

    /// Mở bảng chi tiết của một việc.
    pub fn open(self, id: impl Into<Id>) {
        if !self.skip.get_value() {
            self.fresh.set(None);
            self.show_panel(id.into());
        }
    }

    pub fn show_panel(self, id: Id) {
        batch(|| {
            self.sel.set(Some(id));
            self.panel_pop.set(TaskPop::Shut);
            self.menu.set(None);
            self.zet.set(false);
        });
    }

    /// Sang một nơi khác ở dock.
    pub fn go(self, to: Place) {
        if self.skip.get_value() {
            return;
        }
        let here = self.place.with_untracked(|p| *p == to) && self.q.with_untracked(String::is_empty);
        let turn = move || {
            batch(move || {
                self.nav.set(false);
                self.find.set(false);
                self.noday.set(false);
                self.held.set(None);
                self.place.set(to);
                self.q.set(String::new());
                self.sel.set(None);
                self.menu.set(None);
                self.end_naming();
                self.inline.set(None);
                self.pop.set(Pop::Shut);
                self.seat.set(None);
            });
        };
        if here { turn() } else { scene(Way::Swap, turn) }
    }

    /// Sang nơi đang chứa một việc rồi mở nó. Dùng khi widget, thẻ nhắc hay màn khác gọi tới.
    pub fn visit(self, id: &str) {
        let Some(place) = self.app.peek(|d| d.tasks.get(id).map(|t| place_of(d, t))) else { return };
        let away = self.lanes.with_untracked(|all| !all.iter().any(|l| l.tasks.iter().any(|t| t.id == id)));
        let id = id.to_owned();
        let show = move || {
            if away {
                self.go(place);
            }
            self.open(id.clone());
            self.later("show", 90, move || self.reveal(&id));
        };
        if away { scene(Way::Swap, show) } else { show() }
    }

    // ---- Tick

    /// Việc mang id này. Ghi chú và đếm ngày thì không, vì chúng không có chuyện xong, Để sau hay Thôi.
    fn todo(self, id: &str) -> Option<blitz_core::Task> {
        self.task(id).filter(blitz_core::Task::is_todo)
    }

    pub fn toggle(self, id: &str) {
        let Some(t) = self.todo(id) else { return };
        if t.done_at.is_none() {
            self.finish(id, None);
            return;
        }
        let said = if self.place.get_untracked() == Place::Archive {
            t!("“{}” đã về {}", t.title, self.app.peek(|d| d.place_name(&t)))
        } else {
            String::new()
        };
        let mine = blitz_core::today::completion_id(id);
        if self.talk.with_untracked(|t| *t == Some(Talk::Result(mine.clone()))) {
            self.talk.set(None);
        }
        self.app.send_undoable(Action::Undone { id: id.into() }, move |_| said);
    }

    /// Tick một việc. `on` là ngày đã làm, khi ghi muộn.
    pub fn finish(self, id: &str, on: Option<Day>) {
        let Some(t) = self.todo(id) else { return };
        let today = self.today();
        self.keep(id);
        if self.sel.with_untracked(|s| s.as_deref() == Some(id)) {
            self.sel.set(None);
        }
        self.react("jump");
        spawn_local(async move {
            match self.app.act(Action::Done { id: t.id.clone(), on }).await {
                Ok(reply) => {
                    self.app.say_undo(done_text(&reply, today), reply.batch);
                    // Effort còn là mặc định thì câu báo có thêm nút chọn lại cho đúng.
                    self.just.set((!t.effort_chosen).then_some(t.id));
                    self.wait_to_ask();
                }
                Err(e) => self.app.say(e.0),
            }
        });
    }

    pub fn press_habit(self, id: &str) {
        let today = self.today();
        let app = self.app;
        let seen = app.peek(|d| d.habits.get(id).map(|h| (h.name.clone(), blitz_core::habits::times_on(d, id, today), h.per_day())));
        let Some((name, done, goal)) = seen else { return };
        if done >= goal {
            app.send(Action::Unpress { habit: id.into(), day: today });
            return;
        }
        let part = (done + 1 < goal).then(|| t!("{name}, {}/{goal} hôm nay", done + 1, name, goal));
        // Chưa đủ lần thì dòng này vẫn ở lại Today, nên không cần giữ nó đứng yên.
        if part.is_none() {
            self.keep(id);
        }
        self.react("jump");
        let press = Action::Press { habit: id.into(), amount: Default::default(), on: None };
        app.send_undoable(press, move |r| part.unwrap_or_else(|| t!("Xong “{name}” hôm nay", name)) + &gains_text(r));
    }

    // ---- Dời và xóa

    pub fn edit(self, id: &str, edits: Vec<Edit>) {
        self.app.send(Action::Edit { ids: vec![id.into()], edits });
    }

    /// Sửa, làm sáng việc đó và báo kèm nút Hoàn tác.
    pub fn edit_said(self, id: &str, edits: Vec<Edit>, said: impl Into<String>) {
        self.light(id);
        let said = said.into();
        self.ask_if_cold(Action::Edit { ids: vec![id.into()], edits }, move |_| said);
    }

    /// Như `App::send_undoable`, và hỏi về Cold task khi đây là lần dời thứ ba.
    pub fn ask_if_cold(self, action: Action, text: impl FnOnce(&Reply) -> String + 'static) {
        spawn_local(async move {
            match self.app.act(action).await {
                Ok(reply) => {
                    let text = text(&reply);
                    if !text.is_empty() {
                        self.app.say_undo(text, reply.batch);
                    }
                    if let Some(id) = reply.cold {
                        self.talk.set(Some(Talk::Cold(id)));
                    }
                }
                Err(e) => self.app.say(e.0),
            }
        });
    }

    pub fn trash(self, id: &str) {
        let Some(t) = self.task(id) else { return };
        if self.sel.with_untracked(|s| s.as_deref() == Some(id)) {
            self.sel.set(None);
        }
        self.app.send_undoable(Action::Trash { kind: Kind::Task, id: id.into() }, move |_| t!("Đã xóa “{}”", t.title));
    }

    /// Chuyển việc sang một nơi khác. Chỉ báo khi nó rời khỏi nơi đang xem.
    pub fn move_to(self, id: &str, to: Seat) {
        let Some(t) = self.task(id) else { return };
        let (same, folder, full) = self.app.peek(|d| {
            let same = d.folder_of(&t) == to.folder.as_deref() && d.section_of(&t) == to.section.as_deref();
            (same, d.folder_name(to.folder.as_deref()), seat_name(d, &to))
        });
        if same {
            return;
        }
        let here = self.place.get_untracked();
        let said = match here {
            Place::All => t!("Đã chuyển sang {full}", full),
            _ if here.folder() == to.folder.as_deref() && here.has_sections() => String::new(),
            _ => t!("Đã chuyển sang {folder}", folder),
        };
        self.edit_said(id, vec![Edit::Place { folder: to.folder, section: to.section }], said);
    }

    // ---- Để sau và Thôi

    /// Có Deadline thì hỏi trước, vì để sau là bỏ luôn hạn.
    pub fn someday(self, id: &str) {
        match self.todo(id) {
            Some(t) if t.deadline.is_some() => self.ask.set(Some(AskBox::Someday(t.id))),
            Some(t) => self.shelve(&t.id, true),
            None => {}
        }
    }

    /// Cất một việc vào Để sau, hoặc vào Thôi.
    pub fn shelve(self, id: &str, someday: bool) {
        let Some(t) = self.todo(id) else { return };
        if self.sel.with_untracked(|s| s.as_deref() == Some(id)) {
            self.sel.set(None);
        }
        let ids = vec![t.id.clone()];
        let (action, said) = if someday {
            (Action::Someday { ids }, t!("Đã để “{}” sang Để sau", t.title))
        } else {
            (Action::Drop { ids }, t!("Thôi không làm “{}”", t.title))
        };
        self.app.send_undoable(action, move |_| said);
    }

    pub fn reopen(self, id: &str) {
        let Some(t) = self.task(id) else { return };
        let place = self.app.peek(|d| d.place_name(&t));
        self.app.send_undoable(Action::Reopen { id: id.into() }, move |_| t!("“{}” đã về {place}", t.title, place));
    }

    // ---- Pick

    /// Chọn hoặc bỏ chọn làm trọng tâm hôm nay. Đủ ba việc rồi thì hỏi đổi với việc nào.
    pub fn pick(self, id: &str) {
        let day = self.today();
        let Some(t) = self.todo(id) else { return };
        let picked = |d: &Data| blitz_core::today::picks_on(d, day).iter().any(|p| p.task == id);
        if self.app.peek(picked) {
            self.app.send_undoable(Action::Unpick { task: t.id, day }, move |_| t!("Đã bỏ “{}” khỏi trọng tâm hôm nay", t.title));
            return;
        }
        let app = self.app;
        spawn_local(async move {
            match app.act(Action::Pick { task: t.id.clone(), day }).await {
                Ok(r) => app.say_undo(t!("“{}” là trọng tâm hôm nay", t.title), r.batch),
                Err(e) if e.0 == blitz_core::act::Refused::PicksFull.to_string() => self.ask.set(Some(AskBox::Swap { task: t.id, day })),
                Err(e) => app.say(e.0),
            }
        });
    }

    // ---- Thêm việc

    /// Nơi để việc mới: nơi đã chọn, hoặc thư mục đang mở và chưa vào Section nào. All, Hôm nay thì về Inbox.
    pub fn home(self) -> Seat {
        let (seat, place) = (self.seat.get(), self.place.get());
        self.app.with(|d| seat.filter(|s| seat_lives(d, s))).unwrap_or_else(|| Seat { folder: place.folder().map(Id::from), section: None })
    }

    /// Nơi để và ngày mà chỗ đang mở cho sẵn một việc mới.
    pub fn home_draft(self) -> Draft {
        let Seat { folder, section } = untrack(|| self.home());
        let plan = (self.place.get_untracked() == Place::Today).then(|| Plan::on(self.today()));
        Draft { folder, section, plan, ..Draft::default() }
    }

    /// Đặt một bản nháp vào chỗ `home`. Đã nói rõ nơi nào hay ngày nào thì theo lời nói.
    pub fn housed(self, draft: Draft, home: &Draft) -> Draft {
        let seat = |d: &Draft| Seat { folder: d.folder.clone(), section: d.section.clone() };
        let told = Some(seat(&draft)).filter(|x| *x != Seat::default() && self.app.peek(|d| seat_lives(d, x)));
        let Seat { folder, section } = told.unwrap_or_else(|| seat(home));
        Draft { folder, section, plan: draft.plan.or(home.plan), ..draft }
    }

    /// Thêm một việc. `then` nhận id của việc mới.
    pub fn add(self, draft: Draft, then: impl FnOnce(Id) + 'static) {
        self.add_all(vec![draft], move |all| {
            if let Some(t) = all.into_iter().next() {
                then(t.id);
            }
        });
    }

    /// Thêm một lượt nhiều việc, và hoàn tác cũng một lượt. `then` nhận các việc mới, theo đúng thứ tự.
    pub fn add_all(self, mut drafts: Vec<Draft>, then: impl FnOnce(Vec<Task>) + 'static) {
        let place = self.place.get_untracked();
        if place == Place::Today {
            drafts.iter_mut().for_each(|d| d.plan = d.plan.or_else(|| Some(Plan::on(self.today()))));
        }
        let Some(first) = drafts.first() else { return };
        let to = Seat { folder: first.folder.clone(), section: first.section.clone() };
        let n = drafts.len();
        let action = if n == 1 { Action::Add(drafts.remove(0)) } else { Action::Many(drafts.into_iter().map(Action::Add).collect()) };
        spawn_local(async move {
            let reply = match self.app.act(action).await {
                Ok(reply) => reply,
                Err(e) => return self.app.say(e.0),
            };
            let Some(id) = reply.made.first().cloned() else { return };
            // Mô tả có dòng cần tick thì kèm cả Sub-task, không tính.
            let new = |d: &Data| reply.made.iter().filter_map(|id| d.tasks.get(id)).filter(|t| t.parent.is_none()).cloned().collect();
            let new: Vec<Task> = self.app.peek(new);
            let elsewhere = place.has_sections() && place.folder() != to.folder.as_deref();
            let hidden = self.filter.with_untracked(|f| {
                let clock = self.app.now();
                f.count() > 0 && self.app.peek(|d| d.tasks.get(&id).is_some_and(|t| !f.hit(t, &clock, d.prefs().sunday_first)))
            });
            // Đếm ngày chỉ có mặt ở Hôm nay vào đúng ngày của nó, nên thêm từ đó thì phải nói nó đã vào đâu.
            let waits = place == Place::Today && {
                let today = self.today();
                self.app.peek(|d| d.tasks.get(&id).and_then(|t| t.counting()).is_some_and(|c| !c.falls_on(today)))
            };
            if n > 1 {
                self.app.say_undo(t!("Đã thêm {n} task", n), reply.batch);
            } else if elsewhere || waits {
                self.app.say_undo(t!("Đã thêm vào {}", self.app.peek(|d| seat_name(d, &to))), reply.batch);
            } else if hidden {
                let title = self.app.peek(|d| d.tasks.get(&id).map(|t| t.title.clone())).unwrap_or_default();
                self.app.say_undo(t!("Đã thêm “{title}”, đang ẩn vì không khớp Filter", title), reply.batch);
            }
            self.light(id.clone());
            let shown = id.clone();
            self.later("show", 60, move || self.reveal(&shown));
            then(new);
        });
    }

    // ---- Section và Task folder

    pub fn add_section(self) {
        let place = self.place.get_untracked();
        if !place.has_sections() || self.q.with_untracked(|q| !q.trim().is_empty()) {
            self.app.say(t!("Section nằm trong Inbox hoặc thư mục"));
            return;
        }
        let folder = place.folder().map(str::to_owned);
        let (order, count) = self.app.peek(|d| {
            let all = d.sections_of(folder.as_deref());
            (all.last().map_or(0.0, |s| s.order + 1.0), all.len())
        });
        let hue = HUES[count % HUES.len()];
        let new = Section { name: t!("Section mới").into(), hue, folder, order, ..Section::default() };
        self.menu.set(None);
        spawn_local(async move {
            match self.app.act(Action::Save(vec![new.into()])).await {
                Ok(reply) => {
                    let Some(id) = reply.made.into_iter().next() else { return };
                    self.naming.set(Some(NameEdit { id: id.clone(), title: String::new(), hue, fresh: true }));
                    self.later("show", 80, move || self.show(self.find_in_board(&format!("[data-sec=\"{id}\"]"))));
                }
                Err(e) => self.app.say(e.0),
            }
        });
    }

    pub fn name_section(self, id: &str) {
        let found = self.app.peek(|d| d.sections.get(id).map(|s| NameEdit { id: s.id.clone(), title: s.name.clone(), hue: s.hue, fresh: false }));
        self.naming.set(found);
        if !self.phone && self.look.get_untracked() == Look::List {
            self.look.set(Look::Board);
        }
    }

    /// Ghi tên và màu đang sửa. Tên trống thì giữ tên cũ.
    pub fn end_naming(self) {
        let Some(edit) = self.naming.get_untracked() else { return };
        self.naming.set(None);
        let Some(mut s) = self.app.peek(|d| d.sections.get(&edit.id).cloned()) else { return };
        let name = edit.title.trim();
        if !name.is_empty() {
            s.name = name.to_owned();
        }
        s.hue = edit.hue;
        if self.app.peek(|d| d.sections.get(&s.id) != Some(&s)) {
            self.app.send(Action::Save(vec![s.into()]));
        }
    }

    /// Xóa một Section. Việc trong đó sang Section đầu còn lại; không còn Section nào thì nằm ngoài Section.
    pub fn drop_section(self, id: &str) {
        self.menu.set(None);
        let built = self.app.peek(|d| {
            let s = d.sections.get(id)?;
            let to = d.sections_of(s.folder.as_deref()).into_iter().find(|x| x.id != id);
            let mine: Vec<_> = d.live_tasks().filter(|t| t.parent.is_none() && d.section_of(t) == Some(id)).collect();
            let open = mine.iter().filter(|t| t.is_open()).count();
            let place = Edit::Place { folder: s.folder.clone(), section: to.map(|x| x.id.clone()) };
            let memos: Vec<Record> = d
                .memos
                .values()
                .filter(|m| d.section_of_memo(m) == Some(id))
                .map(|m| Bit { section: to.map(|x| x.id.clone()), ..m.clone() }.into())
                .collect();
            let rest = match (open, to) {
                (0, _) => String::new(),
                (n, Some(to)) => t!(", {n} việc sang {}", to.name, n),
                (n, None) => t!(", {n} việc vẫn còn", n),
            };
            let steps = vec![
                Action::Edit { ids: mine.iter().map(|t| t.id.clone()).collect(), edits: vec![place] },
                Action::Save(memos),
                Action::Trash { kind: Kind::Section, id: id.into() },
            ];
            Some((steps, t!("Đã xóa section {}{rest}", s.name, rest)))
        });
        if let Some((steps, said)) = built {
            self.app.send_undoable(Action::Many(steps), move |_| said);
        }
    }

    /// Xóa Task folder: việc bên trong tự về Inbox, và khôi phục thư mục thì chúng về lại chỗ cũ.
    pub fn drop_folder(self, id: &str) {
        let found = self.app.peek(|d| {
            let open = d.open_tasks().filter(|t| d.folder_of(t) == Some(id)).count();
            d.folders.get(id).map(|f| (f.name.clone(), open))
        });
        let Some((name, open)) = found else { return };
        if self.place.with_untracked(|p| p.folder() == Some(id)) {
            self.place.set(Place::Inbox);
        }
        self.menu.set(None);
        self.form.set(None);
        self.sel.set(None);
        let rest = if open > 0 { t!(", {open} việc về Inbox", open) } else { String::new() };
        self.app.send_undoable(Action::Trash { kind: Kind::Folder, id: id.into() }, move |_| t!("Đã xóa {name}{rest}", name, rest));
    }

    pub fn save_form(self) {
        let Some(form) = self.form.get_untracked() else { return };
        let name = form.title.trim().to_owned();
        if name.is_empty() {
            return;
        }
        self.form.set(None);
        if let Some(old) = form.id.and_then(|id| self.app.peek(|d| d.folders.get(&id).cloned())) {
            self.app.send(Action::Save(vec![Folder { name, icon: form.icon, hue: form.hue, ..old }.into()]));
            return;
        }
        let order = self.app.peek(|d| d.live_folders().last().map_or(0.0, |f| f.order + 1.0));
        spawn_local(async move {
            let made = self.app.act(Action::Save(vec![Folder { name, icon: form.icon, hue: form.hue, order, ..Folder::default() }.into()])).await;
            let id = match made.map(|r| r.made.into_iter().next()) {
                Ok(Some(id)) => id,
                Ok(None) => return,
                Err(e) => return self.app.say(e.0),
            };
            let first = Section { name: t!("Chung").into(), hue: form.hue, folder: Some(id.clone()), ..Section::default() };
            self.app.send(Action::Save(vec![first.into()]));
            self.go(Place::Folder(id));
            self.react("jump");
        });
    }
}

/// "Xong rồi, đã cất vào Archive. +40 XP, vì 1 tiếng. Lần tới: 25/1".
fn done_text(reply: &Reply, today: Day) -> String {
    let next = reply.next.map(|d| t!(". Lần tới: {}", fmt::day(d, today))).unwrap_or_default();
    t!("Xong rồi, đã cất vào Archive{}{next}", gains_text(reply), next)
}

/// ". +40 XP, vì 1 tiếng. Lên Level 9". Trống khi không có XP.
pub fn gains_text(reply: &Reply) -> String {
    let gains = reply.gains.iter().map(|(xp, why)| format!("+{xp} XP, {why}")).collect::<Vec<_>>().join(", ");
    let gains = if gains.is_empty() { gains } else { format!(". {gains}") };
    gains + &reply.news()
}

/// Mục ở dock đang chứa một việc.
pub fn place_of(d: &Data, t: &blitz_core::Task) -> Place {
    match t.status {
        _ if t.is_done() => Place::Archive,
        blitz_core::Status::Someday => Place::Someday,
        blitz_core::Status::Dropped => Place::Dropped,
        blitz_core::Status::Open => Place::of_folder(d.folder_of(t)),
    }
}

/// "Inbox, Tuần này". Chỉ tên thư mục khi chưa có Section.
pub fn seat_name(d: &Data, seat: &Seat) -> String {
    let folder = d.folder_name(seat.folder.as_deref());
    match seat.section.as_ref().and_then(|s| d.sections.get(s)) {
        Some(s) => format!("{folder}, {}", s.name),
        None => folder,
    }
}

pub fn seat_lives(d: &Data, seat: &Seat) -> bool {
    let folder = seat.folder.as_ref().is_none_or(|f| d.folders.get(f).is_some_and(|f| f.trashed.is_none()));
    let section = seat.section.as_ref().is_none_or(|s| d.sections.get(s).is_some_and(|s| s.trashed.is_none() && s.folder == seat.folder));
    folder && section
}

/// Nơi để một việc đã có khi nó được chuyển sang thư mục khác. Việc mới thì theo [`State::home`].
pub fn first_seat(d: &Data, folder: Option<&str>) -> Seat {
    Seat { folder: folder.map(str::to_owned), section: d.sections_of(folder).first().map(|s| s.id.clone()) }
}

/// Mọi nơi để được việc, đúng như ở dock.
pub fn places(d: &Data) -> Vec<PlaceFolder> {
    let of = |id: Option<&str>, title: &str, icon: &str, hue| PlaceFolder {
        id: id.unwrap_or(blitz_core::INBOX).into(),
        title: title.into(),
        icon: icon.into(),
        hue,
        sections: d.sections_of(id).into_iter().map(|s| PlaceSection { id: s.id.clone(), title: s.name.clone(), hue: s.hue }).collect(),
    };
    let inbox = of(None, "Inbox", "inbox", Hue::Sky);
    std::iter::once(inbox).chain(d.live_folders().into_iter().map(|f| of(Some(&f.id), &f.name, f.icon(), f.hue))).collect()
}
