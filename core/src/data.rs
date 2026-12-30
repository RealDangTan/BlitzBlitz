//! [`Data`] là toàn bộ dữ liệu của người dùng trong bộ nhớ, và [`Record`] là một bản ghi bất kỳ trong đó.
//!
//! Dữ liệu chữ của một người chỉ vài MB, nên mỗi bên (backend, giao diện, widget) giữ trọn một bản và
//! mọi câu hỏi ("hôm nay có gì", "level mấy") là hàm thuần trên bản đó.

use crate::Lang;
use crate::model::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Các ô của một bản ghi, chưa giải nghĩa.
pub type Fields = Map<String, Value>;

macro_rules! records {
    ($($kind:ident => $field:ident : $name:literal),+ $(,)?) => {
        /// Loại bản ghi.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub enum Kind { $(#[serde(rename = $name)] $kind),+ }

        impl Kind {
            pub const ALL: &'static [Kind] = &[$(Kind::$kind),+];
            pub fn as_str(self) -> &'static str { match self { $(Kind::$kind => $name),+ } }
            pub fn parse(s: &str) -> Option<Kind> { match s { $($name => Some(Kind::$kind),)+ _ => None } }
            /// Giá trị mặc định của mọi ô, để biết ô nào thật sự được đặt.
            pub(crate) fn blank(self) -> Fields { match self { $(Kind::$kind => fields_of(&$kind::default())),+ } }
        }

        /// Một bản ghi thuộc loại nào đó.
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "kind", content = "body")]
        pub enum Record { $(#[serde(rename = $name)] $kind($kind)),+ }

        impl Record {
            pub fn kind(&self) -> Kind { match self { $(Record::$kind(_) => Kind::$kind),+ } }
            pub fn id(&self) -> &str { match self { $(Record::$kind(r) => &r.id),+ } }
            pub fn created(&self) -> Option<i64> { match self { $(Record::$kind(r) => r.created),+ } }
            pub fn set_created(&mut self, at: i64) { match self { $(Record::$kind(r) => r.created = Some(at)),+ } }
            pub(crate) fn set_id(&mut self, id: Id) { match self { $(Record::$kind(r) => r.id = id),+ } }
            pub(crate) fn fields(&self) -> Fields { match self { $(Record::$kind(r) => fields_of(r)),+ } }
        }

        $(impl From<$kind> for Record { fn from(r: $kind) -> Record { Record::$kind(r) } })+

        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct Data { $(pub $field: BTreeMap<Id, $kind>),+ }

        impl Data {
            /// Đặt lại một bản ghi từ các ô của nó. Bản ghi chưa có `created` thì coi như không có.
            pub fn set(&mut self, kind: Kind, id: &str, fields: &Fields) {
                match kind { $(Kind::$kind => {
                    let live = fields.get("created").is_some_and(|v| !v.is_null());
                    match live.then(|| read::<$kind>(id, fields)).flatten() {
                        Some(r) => { self.$field.insert(id.to_owned(), r); }
                        None => { self.$field.remove(id); }
                    }
                }),+ }
            }

            pub fn put(&mut self, record: Record) {
                match record { $(Record::$kind(r) => { self.$field.insert(r.id.clone(), r); }),+ }
            }

            pub fn remove(&mut self, kind: Kind, id: &str) {
                match kind { $(Kind::$kind => { self.$field.remove(id); }),+ }
            }

            pub fn get(&self, kind: Kind, id: &str) -> Option<Record> {
                match kind { $(Kind::$kind => self.$field.get(id).cloned().map(Record::$kind)),+ }
            }

            pub fn records(&self) -> Vec<Record> {
                let mut out = Vec::new();
                $(out.extend(self.$field.values().cloned().map(Record::$kind));)+
                out
            }
        }
    };
}

records! {
    Task => tasks: "task",
    Folder => folders: "folder",
    Section => sections: "section",
    Tag => tags: "tag",
    Skill => skills: "skill",
    Memo => memos: "memo",
    Postpone => postpones: "postpone",
    Pick => picks: "pick",
    Completion => completions: "completion",
    Habit => habits: "habit",
    HabitGroup => habit_groups: "habit_group",
    HabitPin => habit_pins: "habit_pin",
    RestDay => rest_days: "rest_day",
    Nudge => nudges: "nudge",
    HabitLog => habit_logs: "habit_log",
    Outcome => outcomes: "outcome",
    Asked => asked: "asked",
    Project => projects: "project",
    FileMark => file_marks: "file_mark",
    Media => media: "media",
    BoardFolder => board_folders: "board_folder",
    Board => boards: "board",
    BoardItem => board_items: "board_item",
    Me => me: "me",
    Hobby => hobbies: "hobby",
    Block => blocks: "block",
    Front => fronts: "front",
    Win => wins: "win",
    Sticky => stickies: "sticky",
    Pomo => pomos: "pomo",
    Halt => halts: "halt",
    Idea => ideas: "idea",
    LogLine => log_lines: "log_line",
    Flashcard => flashcards: "flashcard",
    Jar => jars: "jar",
    Prefs => prefs: "prefs",
    Isle => isles: "isle",
    Pet => pets: "pet",
    Meal => meals: "meal",
    Care => cares: "care",
    Trip => trips: "trip",
    Decor => decors: "decor",
    Plot => plots: "plot",
}

fn fields_of<T: Serialize>(r: &T) -> Fields {
    let Ok(Value::Object(mut map)) = serde_json::to_value(r) else {
        unreachable!("mọi bản ghi đều là một object")
    };
    map.remove("id");
    map
}

/// Đọc từng ô một: một ô hỏng hoặc do bản app mới hơn ghi thì về mặc định, không làm mất cả bản ghi.
fn read<T: for<'a> Deserialize<'a>>(id: &str, fields: &Fields) -> Option<T> {
    let mut whole = fields.clone();
    whole.insert("id".into(), Value::String(id.to_owned()));
    if let Ok(r) = serde_json::from_value(Value::Object(whole.clone())) {
        return Some(r);
    }
    for key in fields.keys() {
        let mut one = Fields::new();
        one.insert(key.clone(), fields[key].clone());
        if serde_json::from_value::<T>(Value::Object(one)).is_err() {
            whole.remove(key);
        }
    }
    serde_json::from_value(Value::Object(whole)).ok()
}

/// Id của Inbox trong các ô `folder` là `None`; ở những chỗ cần một chuỗi thì dùng chữ này.
pub const INBOX: &str = "inbox";
pub const ME: &str = "me";
pub const PREFS: &str = "prefs";
pub const FRONT: &str = "front";

impl Data {
    pub fn prefs(&self) -> Prefs {
        self.prefs.get(PREFS).cloned().unwrap_or_default()
    }

    /// Ngôn ngữ của app. Chưa ai qua màn chào thì là `first`, tức [`crate::wire::Local::first_lang`]. Qua rồi thì theo
    /// [`Prefs::lang`]. Ô đó trống nghĩa là tiếng Việt và phải giữ như vậy: người dùng từ trước 1.5.2 không có ô này.
    pub fn lang(&self, first: Lang) -> Lang {
        if self.me().onboarded.is_some() { self.prefs().lang } else { first }
    }

    pub fn me(&self) -> Me {
        self.me.get(ME).cloned().unwrap_or_else(|| Me { id: ME.into(), face: "meo".into(), ..Me::default() })
    }

    pub fn front(&self) -> Front {
        self.fronts.get(FRONT).cloned().unwrap_or_else(|| Front { id: FRONT.into(), ..Front::default() })
    }

    /// Mọi Task không nằm trong Thùng rác, kể cả Sub-task, việc đã xong, Someday và Dropped.
    pub fn live_tasks(&self) -> impl Iterator<Item = &Task> {
        self.tasks.values().filter(|t| t.trashed.is_none())
    }

    /// Mọi Task đang cần làm, không gồm Sub-task.
    pub fn open_tasks(&self) -> impl Iterator<Item = &Task> {
        self.tasks.values().filter(|t| t.is_open() && t.parent.is_none())
    }

    pub fn subs<'a>(&'a self, parent: &'a str) -> impl Iterator<Item = &'a Task> {
        self.live_tasks().filter(move |t| t.parent.as_deref() == Some(parent))
    }

    pub fn live_folders(&self) -> Vec<&Folder> {
        sorted(self.folders.values().filter(|f| f.trashed.is_none()), |f| f.order)
    }

    /// Các Section của một Task folder, hoặc của Inbox khi `folder` là `None`.
    pub fn sections_of(&self, folder: Option<&str>) -> Vec<&Section> {
        sorted(
            self.sections.values().filter(|s| s.trashed.is_none() && s.folder.as_deref() == folder),
            |s| s.order,
        )
    }

    pub fn live_tags(&self) -> Vec<&Tag> {
        sorted(self.tags.values(), |t| t.order)
    }

    pub fn live_skills(&self) -> Vec<&Skill> {
        sorted(self.skills.values().filter(|s| s.trashed.is_none()), |s| s.order)
    }

    /// Ghi chú và ảnh trong một Task folder, hoặc trong Inbox khi `folder` là `None`. Thư mục bị xóa thì chúng về Inbox
    /// cùng với các việc.
    pub fn memos_of(&self, folder: Option<&str>) -> Vec<&Memo> {
        sorted(self.memos.values().filter(|m| self.live_folder(m.folder.as_deref()) == folder), |m| m.order)
    }

    /// Như [`Data::memos_of`], bỏ những ghi chú chữ của bản cũ đang chờ đổi thành Task.
    pub fn media_of(&self, folder: Option<&str>) -> Vec<&Memo> {
        self.memos_of(folder).into_iter().filter(|m| !m.src.is_empty()).collect()
    }

    /// Section mà ghi chú hay ảnh này đang nằm. `None` là chưa có Section.
    pub fn section_of_memo<'a>(&self, memo: &'a Memo) -> Option<&'a str> {
        let id = memo.section.as_deref()?;
        let s = self.sections.get(id).filter(|s| s.trashed.is_none())?;
        (s.folder.as_deref() == self.live_folder(memo.folder.as_deref())).then_some(id)
    }

    /// Task folder mà ghi chú hay ảnh này đang nằm. `None` là Inbox.
    pub fn folder_of_memo<'a>(&self, memo: &'a Memo) -> Option<&'a str> {
        self.live_folder(memo.folder.as_deref())
    }

    fn live_folder<'a>(&self, id: Option<&'a str>) -> Option<&'a str> {
        id.filter(|id| self.folders.get(*id).is_some_and(|f| f.trashed.is_none()))
    }

    pub fn live_projects(&self) -> Vec<&Project> {
        sorted(self.projects.values().filter(|p| p.trashed.is_none()), |p| p.order)
    }

    pub fn live_habits(&self) -> Vec<&Habit> {
        sorted(self.habits.values().filter(|h| h.is_live()), |h| h.order)
    }

    pub fn live_habit_groups(&self) -> Vec<&HabitGroup> {
        sorted(self.habit_groups.values().filter(|g| g.trashed.is_none()), |g| g.order)
    }

    pub fn live_board_folders(&self) -> Vec<&BoardFolder> {
        sorted(self.board_folders.values().filter(|f| f.trashed.is_none()), |f| f.order)
    }

    pub fn boards_in(&self, folder: &str) -> Vec<&Board> {
        sorted(self.boards.values().filter(|b| b.trashed.is_none() && b.folder == folder), |b| b.order)
    }

    /// Task folder mà ghi chú trên Board này sẽ vào khi thành Task: thư mục của Project mà Board gắn với.
    /// `None` là Inbox.
    pub fn folder_for(&self, board: &Board) -> Option<&Folder> {
        let project = board.project.as_ref()?;
        self.live_folders().into_iter().find(|f| f.project.as_ref() == Some(project))
    }

    /// Các món trên một Board, từ dưới lên trên.
    pub fn items_of(&self, board: &str) -> Vec<&BoardItem> {
        sorted(self.board_items.values().filter(|i| i.board == board), |i| i.z)
    }

    pub fn live_stickies(&self) -> Vec<&Sticky> {
        sorted(self.stickies.values().filter(|s| s.trashed.is_none()), |s| s.order)
    }

    /// Task folder mà việc này đang nằm. `None` là Inbox, kể cả khi thư mục cũ đã bị xóa.
    pub fn folder_of<'a>(&self, task: &'a Task) -> Option<&'a str> {
        self.live_folder(task.folder.as_deref())
    }

    /// Section mà việc này đang nằm, nếu Section đó còn và vẫn thuộc đúng Task folder.
    pub fn section_of<'a>(&self, task: &'a Task) -> Option<&'a str> {
        let id = task.section.as_deref()?;
        let s = self.sections.get(id).filter(|s| s.trashed.is_none())?;
        (s.folder.as_deref() == self.folder_of(task)).then_some(id)
    }

    /// Đang cần làm, và nếu là Sub-task thì việc mẹ cũng đang có mặt.
    pub fn is_active(&self, task: &Task) -> bool {
        task.is_open() && self.is_shown(task)
    }

    /// Đang có mặt trong danh sách, và nếu là Sub-task thì việc mẹ cũng vậy. Gồm cả ghi chú và đếm ngày.
    pub fn is_shown(&self, task: &Task) -> bool {
        task.is_listed() && task.parent.as_ref().is_none_or(|p| self.tasks.get(p).is_some_and(Task::is_listed))
    }

    /// Project mà việc này thuộc về, qua Task folder của nó.
    pub fn project_of(&self, task: &Task) -> Option<&Project> {
        let folder = self.folders.get(self.folder_of(task)?)?;
        self.projects.get(folder.project.as_ref()?).filter(|p| p.trashed.is_none())
    }

    pub fn folder_name(&self, folder: Option<&str>) -> String {
        match folder {
            None => "Inbox".into(),
            Some(id) => self.folders.get(id).map(|f| f.name.clone()).unwrap_or_else(|| "Inbox".into()),
        }
    }

    /// Icon và màu của một Task folder, hoặc của Inbox khi `folder` là `None`.
    pub fn folder_look(&self, folder: Option<&str>) -> (&str, Hue) {
        folder.and_then(|id| self.folders.get(id)).map_or(("inbox", Hue::Sky), |f| (f.icon(), f.hue))
    }

    /// "Inbox, Tuần này". Chỉ tên Task folder khi việc chưa có Section.
    pub fn place_name(&self, task: &Task) -> String {
        let folder = self.folder_name(self.folder_of(task));
        match self.section_of(task).and_then(|s| self.sections.get(s)) {
            Some(s) => format!("{folder}, {}", s.name),
            None => folder,
        }
    }

    /// Lượt Pomodoro đang mở, chạy hoặc dừng.
    pub fn pomo_now(&self) -> Option<&Pomo> {
        self.pomos.values().filter(|p| p.ended.is_none()).max_by_key(|p| p.created)
    }
}

fn sorted<'a, T: 'a>(it: impl Iterator<Item = &'a T>, key: impl Fn(&T) -> f64) -> Vec<&'a T> {
    let mut v: Vec<&T> = it.collect();
    v.sort_by(|a, b| key(a).total_cmp(&key(b)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_broken_field_does_not_lose_the_record() {
        let mut data = Data::default();
        let fields = json!({"created": 1, "title": "Gọi mẹ", "priority": "siêu gấp", "của_bản_mới": 7});
        data.set(Kind::Task, "t", fields.as_object().unwrap());
        assert_eq!(data.tasks["t"].title, "Gọi mẹ");
        assert_eq!(data.tasks["t"].priority, Priority::None);
    }

    #[test]
    fn a_record_without_created_is_absent() {
        let mut data = Data::default();
        data.set(Kind::Tag, "g", json!({"created": 1, "name": "Khách"}).as_object().unwrap());
        assert!(data.tags.contains_key("g"));
        data.set(Kind::Tag, "g", json!({"created": null, "name": "Khách"}).as_object().unwrap());
        assert!(data.tags.is_empty());
    }

    #[test]
    fn memos_come_back_in_order_and_only_from_their_folder() {
        let mut data = Data::default();
        let memo = |id: &str, folder: Option<&str>, order| Memo {
            id: id.into(),
            created: Some(1),
            folder: folder.map(Into::into),
            order,
            ..Memo::default()
        };
        for m in [memo("b", None, 2.0), memo("a", None, 1.0), memo("c", Some("f"), 0.0)] {
            data.put(m.into());
        }
        data.put(Folder { id: "f".into(), created: Some(1), ..Folder::default() }.into());
        let ids = |data: &Data, f| data.memos_of(f).into_iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&data, None), ["a", "b"]);
        assert_eq!(ids(&data, Some("f")), ["c"]);
        data.put(Folder { id: "f".into(), created: Some(1), trashed: Some(2), ..Folder::default() }.into());
        assert_eq!(ids(&data, None), ["c", "a", "b"]);
    }

    #[test]
    fn a_folder_without_an_icon_looks_like_a_folder() {
        let mut data = Data::default();
        // Bản ghi từ trước khi có icon.
        data.set(Kind::Folder, "cũ", json!({"created": 1, "name": "Nhà", "hue": "mint"}).as_object().unwrap());
        let plane = Folder { id: "f".into(), created: Some(1), icon: "plane".into(), hue: Hue::Pink, ..Folder::default() };
        data.put(plane.into());
        assert_eq!(data.folder_look(Some("cũ")), ("folder", Hue::Mint));
        assert_eq!(data.folder_look(Some("f")), ("plane", Hue::Pink));
        assert_eq!(data.folder_look(None), ("inbox", Hue::Sky));
        assert_eq!(data.folder_look(Some("không có")), ("inbox", Hue::Sky));
    }

    #[test]
    fn notes_on_a_board_go_to_the_folder_of_its_project() {
        let mut data = Data::default();
        let folder = Folder { id: "f".into(), created: Some(1), project: Some("p".into()), ..Folder::default() };
        data.put(folder.clone().into());
        let board = |project: Option<&str>| Board { project: project.map(Into::into), ..Board::default() };
        let place = |data: &Data, b: &Board| data.folder_for(b).map(|f| f.id.clone());
        assert_eq!(place(&data, &board(Some("p"))).as_deref(), Some("f"));
        assert_eq!(place(&data, &board(Some("khác"))), None);
        assert_eq!(place(&data, &board(None)), None);
        data.put(Folder { trashed: Some(2), ..folder }.into());
        assert_eq!(place(&data, &board(Some("p"))), None);
    }

    #[test]
    fn every_kind_has_a_name_that_reads_back() {
        for k in Kind::ALL {
            assert_eq!(Kind::parse(k.as_str()), Some(*k));
        }
    }
}
