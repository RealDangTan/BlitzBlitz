//! Danh sách việc trên màn Tasks: chỗ đang xem, lọc, sắp xếp và nhóm.

use crate::t;
use crate::act::{Edit, Draft};
use crate::data::{Data, INBOX, PREFS};
use crate::fmt;
use crate::model::*;
use crate::note;
use crate::time::*;
use crate::today;
use serde::{Deserialize, Serialize};
use std::cmp::{Ordering, Reverse};
use std::collections::HashMap;

/// Mục đang mở ở dock của màn Tasks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    All,
    Today,
    #[default]
    Inbox,
    Folder(Id),
    Archive,
    Someday,
    Dropped,
}

impl Place {
    pub fn of_folder(folder: Option<&str>) -> Place {
        folder.map_or(Place::Inbox, |f| Place::Folder(f.to_owned()))
    }

    /// Việc thêm mới ở đây thì vào Task folder nào.
    pub fn folder(&self) -> Option<&str> {
        match self {
            Place::Folder(id) => Some(id),
            _ => None,
        }
    }

    /// Có Section của riêng nó không.
    pub fn has_sections(&self) -> bool {
        matches!(self, Place::Inbox | Place::Folder(_))
    }

    /// Thứ tự của một nhóm việc nằm ở nơi nào. Trong All mỗi nhóm là một Task folder, và đứng đúng thứ tự của thư mục đó.
    pub fn order_home(&self, group: Group, folder: Option<&str>) -> Place {
        if *self == Place::All && group == Group::Section { Place::of_folder(folder) } else { self.clone() }
    }
}

/// Inbox và mọi Task folder, đúng thứ tự ở dock.
pub fn folder_places(data: &Data) -> Vec<Place> {
    std::iter::once(Place::Inbox).chain(data.live_folders().into_iter().map(|f| Place::Folder(f.id.clone()))).collect()
}

/// Cách sắp xếp của một nơi. Để sau, Thôi và Archive không có cách riêng.
pub fn sort_of(data: &Data, place: &Place) -> Sort {
    let prefs = data.prefs.get(PREFS);
    let found = match place {
        Place::Folder(id) => data.folders.get(id).map(|f| f.sort),
        Place::Inbox => prefs.map(|p| p.inbox_sort),
        Place::Today => prefs.map(|p| p.today_sort),
        Place::All => prefs.map(|p| p.all_sort),
        Place::Archive | Place::Someday | Place::Dropped => None,
    };
    found.unwrap_or_default()
}

/// Cách sắp xếp đang thấy trên màn. `None` khi xem All mà mỗi Task folder xếp một kiểu.
pub fn sort_here(data: &Data, place: &Place, group: Group) -> Option<Sort> {
    if *place != Place::All || group != Group::Section {
        return Some(sort_of(data, place));
    }
    let all: Vec<Sort> = folder_places(data).iter().map(|p| sort_of(data, p)).collect();
    all.iter().all(|s| *s == all[0]).then_some(all[0])
}

/// Thứ tự các việc ở một nơi, theo đúng cách nơi đó đang sắp xếp.
pub struct Order {
    sort: Sort,
    /// Chỗ của từng việc khi tự kéo ở Today và All. Trong một Task folder thì chỗ đó là `Task::order`.
    by_hand: Option<HashMap<Id, usize>>,
}

impl Order {
    pub fn of(data: &Data, place: &Place) -> Order {
        let sort = sort_of(data, place);
        let list = data.prefs.get(PREFS).filter(|_| sort == Sort::Manual).and_then(|p| match place {
            Place::Today => Some(&p.today_order),
            Place::All => Some(&p.all_order),
            _ => None,
        });
        Order { sort, by_hand: list.map(|l| l.iter().cloned().enumerate().map(|(i, id)| (id, i)).collect()) }
    }

    pub fn cmp(&self, a: &Task, b: &Task) -> Ordering {
        match &self.by_hand {
            // Việc mới vào, chưa ai xếp, thì đứng trên.
            Some(at) => at.get(&a.id).cmp(&at.get(&b.id)).then_with(|| today::by_priority(a, b)),
            None => self.sort.cmp(a, b),
        }
    }

    /// Như [`Order::cmp`] cho Today, nơi "theo mức quan trọng" là việc có giờ đứng trước.
    pub fn cmp_today(&self, a: &Task, b: &Task) -> Ordering {
        if self.is_default() { today::by_priority(a, b) } else { self.cmp(a, b) }
    }

    pub fn is_default(&self) -> bool {
        self.sort == Sort::default()
    }
}

/// Một thứ có chỗ đứng trong Inbox hoặc một Task folder: việc ở mọi dáng, hoặc ảnh và file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item<'a> {
    Task(&'a Task),
    Media(&'a Memo),
}

impl Item<'_> {
    pub fn id(&self) -> &Id {
        match self {
            Item::Task(t) => &t.id,
            Item::Media(m) => &m.id,
        }
    }

    pub fn order(&self) -> f64 {
        match self {
            Item::Task(t) => t.order,
            Item::Media(m) => m.order,
        }
    }
}

/// Xếp ảnh và file xen vào `tasks`, vốn đã đúng thứ tự của `place`. Tự kéo thì cái nào cũng đứng đúng chỗ đã thả. Kiểu
/// xếp khác thì ảnh đứng sau mọi việc, vì nó không có ngày hay mức quan trọng để so.
pub fn with_media<'a>(data: &Data, place: &Place, tasks: impl IntoIterator<Item = &'a Task>, media: Vec<&'a Memo>) -> Vec<Item<'a>> {
    let by_hand = sort_of(data, place) == Sort::Manual;
    let mut media = media.into_iter().peekable();
    let mut out = vec![];
    for t in tasks {
        while let Some(m) = media.next_if(|m| by_hand && m.order < t.order) {
            out.push(Item::Media(m));
        }
        out.push(Item::Task(t));
    }
    out.extend(media.map(Item::Media));
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    #[default]
    Priority,
    Date,
    Effort,
    Name,
    Manual,
}

impl Sort {
    pub const ALL: [Sort; 5] = [Sort::Priority, Sort::Date, Sort::Effort, Sort::Name, Sort::Manual];

    /// Tên, chú thích và icon.
    pub fn label(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Sort::Priority => (t!("Theo mức quan trọng"), t!("High lên trước"), "flag"),
            Sort::Date => (t!("Theo ngày"), t!("Gần nhất lên trước"), "calendar"),
            Sort::Effort => (t!("Theo effort"), t!("Việc nhanh lên trước"), "clock"),
            Sort::Name => (t!("Tên A–Z"), "", "text-align-start"),
            Sort::Manual => (t!("Tự kéo"), t!("Kéo task lên xuống tùy bạn"), "mouse-pointer-2"),
        }
    }

    pub fn cmp(self, a: &Task, b: &Task) -> Ordering {
        let priority = |t: &Task| Reverse(t.priority);
        let day = |t: &Task| t.plan.map_or(Day::MAX, |p| p.start);
        let time = |t: &Task| t.time.unwrap_or(Minute::MAX);
        let main = match self {
            Sort::Priority => (priority(a), day(a), time(a)).cmp(&(priority(b), day(b), time(b))),
            Sort::Date => (day(a), time(a), priority(a)).cmp(&(day(b), time(b), priority(b))),
            Sort::Effort => (a.effort, priority(a), day(a)).cmp(&(b.effort, priority(b), day(b))),
            Sort::Name => fmt::fold(&a.title).cmp(&fmt::fold(&b.title)),
            Sort::Manual => Ordering::Equal,
        };
        main.then(a.order.total_cmp(&b.order)).then_with(|| a.id.cmp(&b.id))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    /// Section, hoặc cách chia riêng của All, Today và Archive. Bản cũ còn nhóm được theo Skill: đọc lại thì về đây.
    #[default]
    #[serde(alias = "skill")]
    Section,
    Priority,
    Day,
    Effort,
    Tag,
    None,
}

impl Group {
    pub const ALL: [Group; 6] = [Group::Section, Group::Priority, Group::Day, Group::Effort, Group::Tag, Group::None];

    /// Cách nhóm này chỉ có chỗ cho việc: ghi chú và đếm ngày không có mức quan trọng hay Effort.
    pub fn only_todo(self) -> bool {
        matches!(self, Group::Priority | Group::Effort)
    }

    /// Tên và icon.
    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            Group::Section => ("Section", "layers"),
            Group::Priority => (t!("Mức quan trọng"), "flag"),
            Group::Day => (t!("Ngày"), "calendar"),
            Group::Effort => ("Effort", "clock"),
            Group::Tag => ("Tag", "tag"),
            Group::None => (t!("Không nhóm"), "list"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum When {
    /// Từ hôm trước.
    Before,
    Today,
    Week,
    Never,
}

/// Nút Filter: chọn nhiều trong một loại là HOẶC, khác loại là VÀ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filter {
    pub priority: Vec<Priority>,
    pub when: Vec<When>,
    pub tag: Vec<Id>,
    /// Chỉ việc có ảnh hoặc file.
    pub files: bool,
}

impl Filter {
    /// Số điều kiện đang bật.
    pub fn count(&self) -> usize {
        self.priority.len() + self.when.len() + self.tag.len() + self.files as usize
    }

    pub fn hit(&self, t: &Task, clock: &Clock, sunday_first: bool) -> bool {
        fn any<T>(list: &[T], f: impl FnMut(&T) -> bool) -> bool {
            list.is_empty() || list.iter().any(f)
        }
        let today = clock.today();
        let week = week_start(today, sunday_first);
        let when = |w: &When| match (w, t.dated(today)) {
            (When::Never, plan) => plan.is_none() && t.form != Form::Count,
            (_, None) => false,
            (When::Before, Some(p)) => p.end < today,
            (When::Today, Some(p)) => p.covers(today),
            (When::Week, Some(p)) => p.start <= add_days(week, 6) && p.end >= week,
        };
        any(&self.priority, |p| t.is_todo() && t.priority == *p)
            && any(&self.when, when)
            && any(&self.tag, |g| t.tags.contains(g))
            && (!self.files || has_files(&t.note))
    }
}

/// Có ảnh hoặc file đính kèm. Board đính kèm thì không tính.
pub fn has_files(text: &str) -> bool {
    note::cover(text).is_some()
        || text.split("[[").skip(1).filter_map(|rest| rest.split_once("]]")).any(|(inside, _)| {
            inside.split('|').nth(1).is_some_and(|kind| kind != "BOARD")
        })
}

/// Nhóm việc này là gì. Thả một Task vào nhóm nào thì [`Key::edits`] nói phải sửa ô nào.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key {
    Section(Id),
    /// Việc và ảnh chưa có Section trong một Task folder hoặc Inbox.
    Loose(Option<Id>),
    /// Một Task folder, khi xem All.
    Folder(Option<Id>),
    Picks,
    Due,
    Today,
    Carried,
    Habits,
    Priority(Priority),
    Effort(Effort),
    Tag(Option<Id>),
    /// Ngày kế hoạch: nhóm này đứng cho ngày này. `None` là chưa có ngày.
    Day(Option<Day>),
    /// Việc từ hôm trước. Không thả vào được, vì app không dời việc về quá khứ.
    Before,
    Found,
    /// Ngày đã xong, trong Archive.
    Done(u8),
    Everything,
}

impl Key {
    /// Chuỗi ổn định để làm khóa vẽ và nhớ nhóm nào đang gập.
    pub fn text(&self) -> String {
        let opt = |o: &Option<Id>| o.clone().unwrap_or_default();
        match self {
            Key::Section(id) => format!("s:{id}"),
            Key::Loose(f) => format!("loose:{}", opt(f)),
            Key::Folder(f) => format!("at:{}", f.clone().unwrap_or_else(|| INBOX.into())),
            Key::Picks => "picks".into(),
            Key::Due => "due".into(),
            Key::Today => "today".into(),
            Key::Carried => "carried".into(),
            Key::Habits => "habits".into(),
            Key::Priority(p) => format!("pr:{}", p.as_str()),
            Key::Effort(e) => format!("ef:{}", e.minutes()),
            Key::Tag(t) => format!("tag:{}", opt(t)),
            Key::Day(d) => format!("day:{}", d.map(|d| d.to_string()).unwrap_or_default()),
            Key::Before => "before".into(),
            Key::Found => "found".into(),
            Key::Done(n) => format!("done:{n}"),
            Key::Everything => "all".into(),
        }
    }

    /// Sửa gì khi thả `task` vào nhóm này. `None` là không thả vào được.
    pub fn edits(&self, data: &Data, task: &Task, from: &Key) -> Option<Vec<Edit>> {
        Some(match self {
            Key::Section(id) => {
                let folder = data.sections.get(id)?.folder.clone();
                vec![Edit::Place { folder, section: Some(id.clone()) }]
            }
            Key::Loose(folder) => vec![Edit::Place { folder: folder.clone(), section: None }],
            Key::Folder(folder) => {
                let section = data.sections_of(folder.as_deref()).first().map(|s| s.id.clone());
                vec![Edit::Place { folder: folder.clone(), section }]
            }
            Key::Priority(p) => vec![Edit::Priority(*p), Edit::Spot(None)],
            Key::Effort(e) => vec![Edit::Effort(*e), Edit::Spot(None)],
            Key::Tag(tag) => {
                let old = if let Key::Tag(Some(old)) = from { Some(old) } else { None };
                let rest = task.tags.iter().filter(|t| Some(*t) != old && Some(*t) != tag.as_ref()).cloned();
                vec![Edit::Tags(tag.iter().cloned().chain(rest.filter(|_| tag.is_some())).collect())]
            }
            // Ngày của đếm ngày là một dịp có thật, không dời bằng cách kéo.
            Key::Day(_) if task.form == Form::Count => return None,
            // Ghi chú không có ngày thì cách nhóm này không có chỗ cho nó.
            Key::Day(None) if task.form == Form::Note => return None,
            Key::Day(None) => vec![Edit::Plan(None)],
            Key::Day(Some(day)) => {
                let long = task.plan.map_or(0, |p| p.days() - 1);
                vec![Edit::Plan(Some(Plan::span(*day, add_days(*day, long))))]
            }
            Key::Everything => vec![],
            _ => return None,
        })
    }

    /// Các nhóm của Today do ngày và hạn chia ra, nên chỉ nhận việc nào thả vào rồi còn ở lại đó. Ghi chú và đếm ngày
    /// không phải việc để làm nên chỉ đứng ở nhóm "Hôm nay".
    pub fn keeps(&self, task: &Task, today: Day) -> bool {
        if !task.is_todo() {
            return *self == Key::Today;
        }
        let due = task.deadline.is_some_and(|d| d <= today);
        match self {
            Key::Picks => true,
            Key::Due => due,
            Key::Today => !due,
            _ => false,
        }
    }

    /// Việc thêm ngay trong nhóm này thì có sẵn những gì.
    pub fn draft(&self, data: &Data) -> Draft {
        let mut d = Draft::default();
        match self {
            Key::Section(id) => {
                d.folder = data.sections.get(id).and_then(|s| s.folder.clone());
                d.section = Some(id.clone());
            }
            Key::Loose(f) => d.folder = f.clone(),
            Key::Folder(f) => {
                d.section = data.sections_of(f.as_deref()).first().map(|s| s.id.clone());
                d.folder = f.clone();
            }
            Key::Priority(p) => d.priority = *p,
            Key::Effort(e) => d.effort = Some(*e),
            Key::Tag(t) => d.tags = t.iter().cloned().collect(),
            Key::Day(day) => d.plan = day.map(Plan::on),
            _ => {}
        }
        d
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub key: Key,
    pub title: String,
    pub hue: Hue,
    pub tasks: Vec<Task>,
    /// Chỉ nhóm Habit trong Today mới có.
    pub habits: Vec<Habit>,
}

impl Lane {
    fn new(key: Key, title: impl Into<String>, hue: Hue, tasks: Vec<Task>) -> Lane {
        Lane { key, title: title.into(), hue, tasks, habits: vec![] }
    }

    /// Số việc và Habit còn phải làm, cho con số ở đầu nhóm. Ghi chú và đếm ngày không tính.
    pub fn count(&self) -> usize {
        self.tasks.iter().filter(|t| t.is_todo() && t.done_at.is_none()).count() + self.habits.len()
    }
}

/// Điều người dùng đang chọn trên màn Tasks. Cách sắp xếp thì mỗi nơi tự nhớ, xem [`sort_of`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub place: Place,
    pub group: Group,
    pub filter: Filter,
    pub search: String,
    /// Những việc vừa tick hoặc vừa sửa: còn hiện thêm một nhịp cho kịp thấy.
    pub hold: Vec<Id>,
}

/// Các nhóm để vẽ danh sách và kanban.
pub fn lanes(data: &Data, clock: &Clock, view: &View) -> Vec<Lane> {
    let prefs = data.prefs();
    let held = |t: &Task| view.hold.contains(&t.id);
    let shown = |t: &Task| data.is_shown(t) || (t.trashed.is_none() && held(t));
    let sorted_in = |place: &Place, mut list: Vec<Task>| {
        let order = Order::of(data, place);
        list.sort_by(|a, b| {
            let gone = |t: &Task| t.is_done() && !held(t);
            gone(a).cmp(&gone(b)).then_with(|| order.cmp(a, b))
        });
        list
    };
    let sorted = |list| sorted_in(&view.place, list);
    let top = || data.live_tasks().filter(|t| t.parent.is_none());

    let q = fmt::fold(view.search.trim());
    if !q.is_empty() {
        let matches = |t: &&Task| fmt::fold(&format!("{} {}", t.title, note::plain_text(&t.note))).contains(&q);
        let within = |t: &&Task| if view.place == Place::Archive { t.is_done() } else { shown(t) };
        let found = sorted(top().filter(within).filter(matches).cloned().collect());
        return vec![Lane::new(Key::Found, t!("Kết quả"), Hue::Sky, found)];
    }

    let mut out = match &view.place {
        Place::Archive => return archive(data, clock),
        Place::Someday | Place::Dropped => {
            let (status, title, hue) = match view.place {
                Place::Someday => (Status::Someday, t!("Để sau"), Hue::Sky),
                _ => (Status::Dropped, t!("Thôi"), Hue::Gray),
            };
            let list = sorted(top().filter(|t| t.status == status && t.done_at.is_none()).cloned().collect());
            vec![Lane::new(Key::Everything, title, hue, list)]
        }
        Place::Today => today_lanes(data, clock, &view.hold),
        Place::All => {
            let folders = std::iter::once((None, "Inbox".to_owned(), Hue::Sky))
                .chain(data.live_folders().into_iter().map(|f| (Some(f.id.clone()), f.name.clone(), f.hue)));
            folders
                .map(|(folder, name, hue)| {
                    let mine = |t: &&Task| shown(t) && data.folder_of(t) == folder.as_deref();
                    let list = sorted_in(&Place::of_folder(folder.as_deref()), top().filter(mine).cloned().collect());
                    Lane::new(Key::Folder(folder), name, hue, list)
                })
                .collect()
        }
        Place::Inbox | Place::Folder(_) => {
            let folder = view.place.folder();
            let here: Vec<&Task> = top().filter(|t| shown(t) && data.folder_of(t) == folder).collect();
            let of = |section: Option<&str>| {
                sorted(here.iter().filter(|t| data.section_of(t) == section).map(|t| (*t).clone()).collect())
            };
            let mut out: Vec<Lane> = data
                .sections_of(folder)
                .into_iter()
                .map(|s| Lane::new(Key::Section(s.id.clone()), &s.name, s.hue, of(Some(&s.id))))
                .collect();
            let loose = of(None);
            // Đang lọc hay nhóm kiểu khác thì ảnh không nằm trong nhóm nào ở đây.
            let plain = view.group == Group::Section && view.filter.count() == 0;
            let media = plain && data.media_of(folder).into_iter().any(|m| data.section_of_memo(m).is_none());
            if !loose.is_empty() || media || out.is_empty() {
                out.insert(0, Lane::new(Key::Loose(folder.map(str::to_owned)), t!("Chưa có section"), Hue::Gray, loose));
            }
            out
        }
    };

    if view.filter.count() > 0 && out.iter().any(|l| !l.tasks.is_empty()) {
        for lane in &mut out {
            lane.tasks.retain(|t| held(t) || view.filter.hit(t, clock, prefs.sunday_first));
            lane.habits.clear();
        }
        out.retain(|l| !l.tasks.is_empty());
    }
    if view.group != Group::Section {
        out.iter_mut().for_each(|l| l.tasks.retain(|t| holds(view.group, t, clock.today())));
    }
    if view.group == Group::Section || out.iter().all(|l| l.tasks.is_empty()) {
        return out;
    }

    let habits = out.iter().position(|l| l.key == Key::Habits).map(|i| out.remove(i));
    let all = sorted(out.into_iter().flat_map(|l| l.tasks).collect());
    let mut grouped: Vec<Lane> = group_keys(data, clock, view.group, prefs.sunday_first)
        .into_iter()
        .map(|(key, title, hue)| {
            let mine = |t: &&Task| key_of(data, clock, view.group, prefs.sunday_first, t) == key;
            let tasks = all.iter().filter(mine).cloned().collect();
            Lane::new(key.clone(), title, hue, tasks)
        })
        .filter(|l| !l.tasks.is_empty())
        .collect();
    grouped.extend(habits);
    grouped
}

/// Cách nhóm này có chỗ cho việc này không. Nhóm theo ngày thì ghi chú và đếm ngày chỉ có mặt nếu chúng có ngày.
fn holds(by: Group, t: &Task, today: Day) -> bool {
    match by {
        _ if by.only_todo() => t.is_todo(),
        Group::Day => t.is_todo() || t.dated(today).is_some(),
        _ => true,
    }
}

/// Today theo thứ tự ở mục T1: Pick, tới hạn, còn lại, từ hôm trước, Habit.
fn today_lanes(data: &Data, clock: &Clock, hold: &[Id]) -> Vec<Lane> {
    let now = today::today(data, clock);
    let mut rest = now.rest;
    // Việc vừa tick còn đứng lại một nhịp ở nhóm chính.
    rest.extend(hold.iter().filter_map(|id| data.tasks.get(id)).filter(|t| t.is_done()).cloned());
    let order = Order::of(data, &Place::Today);
    // Theo mức quan trọng thì ghi chú và đếm ngày đứng cuối. Người dùng tự chọn cách xếp thì chúng xếp chung với việc.
    if order.is_default() {
        rest.sort_by(|a, b| order.cmp_today(a, b));
        rest.extend(now.notes);
    } else {
        rest.extend(now.notes);
        rest.sort_by(|a, b| order.cmp(a, b));
    }
    let mut out = vec![
        Lane::new(Key::Picks, t!("Trọng tâm hôm nay"), Hue::Yellow, now.picks),
        Lane::new(Key::Due, t!("Tới hạn"), Hue::Coral, now.due),
        Lane::new(Key::Today, t!("Hôm nay"), Hue::Sky, rest),
        Lane::new(Key::Carried, t!("Từ hôm trước"), Hue::Grape, now.carried),
    ];
    out.retain(|l| !l.tasks.is_empty() || l.key == Key::Today);
    out.push(Lane { habits: now.habits, ..Lane::new(Key::Habits, "Habit", Hue::Mint, vec![]) });
    out
}

fn archive(data: &Data, clock: &Clock) -> Vec<Lane> {
    let today = clock.today();
    let mut done: Vec<&Task> = data.live_tasks().filter(|t| t.is_done() && t.parent.is_none()).collect();
    done.sort_by_key(|t| Reverse(t.done_at));
    let ago = |t: &Task| days_between(clock.day_of(t.done_at.unwrap_or(0)), today);
    let pack = |n: u8, title: &str, hue, f: &dyn Fn(i64) -> bool| {
        Lane::new(Key::Done(n), title, hue, done.iter().filter(|t| f(ago(t))).map(|t| (*t).clone()).collect())
    };
    let mut out = vec![
        pack(0, t!("Hôm nay"), Hue::Mint, &|n| n <= 0),
        pack(1, t!("Hôm qua"), Hue::Sky, &|n| n == 1),
        pack(2, t!("Trước đó"), Hue::Grape, &|n| n > 1),
    ];
    out.retain(|l| !l.tasks.is_empty());
    out
}

fn group_keys(data: &Data, clock: &Clock, by: Group, sunday_first: bool) -> Vec<(Key, String, Hue)> {
    let today = clock.today();
    let sunday = add_days(week_start(today, sunday_first), 6);
    let named = |k: Key, s: &str, h: Hue| (k, s.to_owned(), h);
    match by {
        Group::Section => vec![],
        Group::None => vec![named(Key::Everything, t!("Tất cả việc"), Hue::Sky)],
        Group::Priority => {
            let hue = |p| match p {
                Priority::High => Hue::Coral,
                Priority::Medium => Hue::Yellow,
                Priority::Low => Hue::Sky,
                Priority::None => Hue::Gray,
            };
            Priority::ALL.map(|p| (Key::Priority(p), p.label().to_owned(), hue(p))).into()
        }
        Group::Effort => {
            let hues = [Hue::Mint, Hue::Sky, Hue::Yellow, Hue::Coral];
            Effort::ALL.into_iter().zip(hues).map(|(e, h)| (Key::Effort(e), upper(e.label()), h)).collect()
        }
        Group::Day => {
            let mut out = vec![
                named(Key::Before, t!("Từ hôm trước"), Hue::Grape),
                named(Key::Day(Some(today)), t!("Hôm nay"), Hue::Yellow),
                named(Key::Day(Some(add_days(today, 1))), t!("Ngày mai"), Hue::Sky),
            ];
            // Hôm nay hoặc mai đã là cuối tuần thì không còn gì cho "Tuần này".
            if sunday > add_days(today, 1) {
                out.push(named(Key::Day(Some(sunday)), t!("Tuần này"), Hue::Mint));
            }
            let next = add_days(sunday.max(add_days(today, 1)), 1);
            out.push(named(Key::Day(Some(next)), t!("Tuần sau trở đi"), Hue::Pink));
            out.push(named(Key::Day(None), t!("Chưa có ngày"), Hue::Gray));
            out
        }
        Group::Tag => {
            let tags = data.live_tags().into_iter().map(|t| (Key::Tag(Some(t.id.clone())), t.name.clone(), t.hue));
            tags.chain([named(Key::Tag(None), t!("Chưa có tag"), Hue::Gray)]).collect()
        }
    }
}

/// Việc này thuộc nhóm nào. Có nhiều tag thì theo tag đầu trong danh sách tag.
pub fn key_of(data: &Data, clock: &Clock, by: Group, sunday_first: bool, t: &Task) -> Key {
    match by {
        Group::Section => data.section_of(t).map_or_else(
            || Key::Loose(data.folder_of(t).map(str::to_owned)),
            |s| Key::Section(s.to_owned()),
        ),
        Group::None => Key::Everything,
        Group::Priority => Key::Priority(t.priority),
        Group::Effort => Key::Effort(t.effort),
        Group::Tag => Key::Tag(data.live_tags().into_iter().find(|g| t.tags.contains(&g.id)).map(|g| g.id.clone())),
        Group::Day => {
            let today = clock.today();
            let tomorrow = add_days(today, 1);
            let sunday = add_days(week_start(today, sunday_first), 6);
            match t.dated(today) {
                None => Key::Day(None),
                Some(p) if p.end < today => Key::Before,
                Some(p) if p.start <= today => Key::Day(Some(today)),
                Some(p) if p.start == tomorrow => Key::Day(Some(tomorrow)),
                Some(p) if p.start <= sunday => Key::Day(Some(sunday)),
                Some(_) => Key::Day(Some(add_days(sunday.max(tomorrow), 1))),
            }
        }
    }
}

fn upper(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act::{Action, run};
    use crate::id::Ctx;
    use crate::ledger::Ledger;

    /// Thứ Tư 23/12/2026, giữa trưa.
    fn clock() -> Clock {
        let day = Day::from_ymd_opt(2026, 12, 23).unwrap();
        Clock::new(Clock::new(0, 420).at(day, 12 * 60), 420)
    }

    fn task(id: &str) -> Task {
        Task { id: id.into(), created: Some(1), title: id.into(), ..Task::default() }
    }

    fn day(n: i64) -> Option<Plan> {
        Some(Plan::on(add_days(clock().today(), n)))
    }

    fn data(tasks: Vec<Task>) -> Data {
        let mut d = Data::default();
        tasks.into_iter().for_each(|t| d.put(t.into()));
        d
    }

    fn shape(lanes: &[Lane]) -> Vec<(String, Vec<String>)> {
        lanes.iter().map(|l| (l.title.clone(), l.tasks.iter().map(|t| t.id.clone()).collect())).collect()
    }

    fn note(id: &str) -> Task {
        Task { form: Form::Note, ..task(id) }
    }

    fn count(id: &str, day: &str) -> Task {
        let count = Some(Count { again: Again::Year, ..Count::on(day.parse().unwrap()) });
        Task { form: Form::Count, count, ..task(id) }
    }

    #[test]
    fn notes_sit_among_the_tasks_and_leave_when_they_have_no_place() {
        let mut d = data(vec![
            Task { order: 1.0, ..task("việc") },
            Task { order: 2.0, ..note("ghi chú") },
            Task { order: 3.0, plan: day(0), ..note("có ngày") },
            Task { order: 4.0, ..count("sinh nhật", "2000-12-24") },
        ]);
        d.put(Prefs { inbox_sort: Sort::Manual, ..d.prefs() }.into());
        let seen = |group| {
            let lanes = lanes(&d, &clock(), &View { group, ..View::default() });
            lanes.iter().map(|l| format!("{}: {}", l.title, shape(std::slice::from_ref(l))[0].1.join(", "))).collect::<Vec<_>>()
        };
        assert_eq!(seen(Group::Section), ["Chưa có section: việc, ghi chú, có ngày, sinh nhật"]);
        assert_eq!(seen(Group::Tag), ["Chưa có tag: việc, ghi chú, có ngày, sinh nhật"]);
        assert_eq!(seen(Group::None), ["Tất cả việc: việc, ghi chú, có ngày, sinh nhật"]);
        assert_eq!(seen(Group::Day), ["Hôm nay: có ngày", "Ngày mai: sinh nhật", "Chưa có ngày: việc"]);
        assert_eq!(seen(Group::Priority), ["None: việc"]);
        assert_eq!(seen(Group::Effort).len(), 1);
        let lanes = lanes(&d, &clock(), &View::default());
        assert_eq!((lanes[0].tasks.len(), lanes[0].count()), (4, 1));
    }

    #[test]
    fn notes_are_found_filtered_and_never_archived() {
        let d = data(vec![
            Task { tags: vec!["nhà".into()], note: "Mật khẩu wifi".into(), ..note("a") },
            Task { done_at: Some(1), ..note("b") },
            Task { plan: day(0), priority: Priority::High, ..note("c") },
            count("d", "2000-12-23"),
        ]);
        let ids = |view: View| lanes(&d, &clock(), &view).iter().flat_map(|l| l.tasks.iter().map(|t| t.id.clone())).collect::<String>();
        let filter = |filter| ids(View { filter, ..View::default() });
        assert_eq!(ids(View { search: "WIFI".into(), ..View::default() }), "a");
        assert_eq!(ids(View { place: Place::Archive, ..View::default() }), "");
        assert_eq!(filter(Filter { tag: vec!["nhà".into()], ..Filter::default() }), "a");
        assert_eq!(filter(Filter { when: vec![When::Today], ..Filter::default() }), "cd");
        assert_eq!(filter(Filter { when: vec![When::Never], ..Filter::default() }), "ab");
        assert_eq!(filter(Filter { priority: vec![Priority::High, Priority::None], ..Filter::default() }), "");
        let today = lanes(&d, &clock(), &View { place: Place::Today, ..View::default() });
        assert_eq!((today[0].key.clone(), today[0].tasks.len(), today[0].count()), (Key::Today, 2, 0));
    }

    #[test]
    fn a_countdown_cannot_be_dragged_to_another_day() {
        let d = data(vec![]);
        let to = Key::Day(Some(clock().today()));
        assert_eq!(to.edits(&d, &count("d", "2000-12-23"), &Key::Everything), None);
        assert!(to.edits(&d, &note("a"), &Key::Everything).is_some());
        assert!(Key::Loose(None).edits(&d, &count("d", "2000-12-23"), &Key::Everything).is_some());
    }

    #[test]
    fn grouping_by_day_covers_every_task_once() {
        let d = data(vec![
            Task { plan: day(-3), ..task("cũ") },
            Task { plan: day(0), ..task("nay") },
            Task { plan: day(1), ..task("mai") },
            Task { plan: day(3), ..task("thứ bảy") },
            Task { plan: day(9), ..task("tuần sau") },
            task("không ngày"),
        ]);
        let lanes = lanes(&d, &clock(), &View { group: Group::Day, ..View::default() });
        let want = ["Từ hôm trước", "Hôm nay", "Ngày mai", "Tuần này", "Tuần sau trở đi", "Chưa có ngày"];
        assert_eq!(lanes.iter().map(|l| l.title.as_str()).collect::<Vec<_>>(), want);
        assert!(lanes.iter().all(|l| l.tasks.len() == 1));
    }

    #[test]
    fn grouping_by_day_still_works_at_the_end_of_the_week() {
        for shift in 0..7 {
            let c = Clock { now: clock().now + shift * DAY_MS, ..clock() };
            let d = data((-2..12).map(|n| Task { plan: day(n), ..task(&format!("t{n}")) }).collect());
            let found = lanes(&d, &c, &View { group: Group::Day, ..View::default() });
            assert_eq!(found.iter().map(|l| l.tasks.len()).sum::<usize>(), 14, "lệch {shift} ngày");
        }
    }

    #[test]
    fn dropping_into_a_group_puts_the_task_there() {
        let mut ledger = Ledger::new("máy");
        let mut ctx = Ctx::new(clock(), 1);
        let seed = vec![
            Tag { id: "g1".into(), name: "Khách".into(), order: 1.0, ..Tag::default() }.into(),
            Tag { id: "g2".into(), name: "Nhà".into(), order: 2.0, ..Tag::default() }.into(),
            Task { tags: vec!["g1".into()], ..task("t") }.into(),
        ];
        run(&mut ledger, &mut ctx, Action::Save(seed)).unwrap();
        for by in [Group::Priority, Group::Effort, Group::Day, Group::Tag] {
            for (key, title, _) in group_keys(ledger.data(), &clock(), by, false) {
                let t = ledger.data().tasks["t"].clone();
                let from = key_of(ledger.data(), &clock(), by, false, &t);
                let Some(edits) = key.edits(ledger.data(), &t, &from) else {
                    assert_eq!(key, Key::Before);
                    continue;
                };
                run(&mut ledger, &mut ctx, Action::Edit { ids: vec!["t".into()], edits }).unwrap();
                assert_eq!(key_of(ledger.data(), &clock(), by, false, &ledger.data().tasks["t"]), key, "{title}");
            }
        }
    }

    #[test]
    fn a_view_saved_with_skill_still_opens() {
        assert_eq!(serde_json::from_str::<Group>("\"skill\"").unwrap(), Group::Section);
        let old: Filter = serde_json::from_str(r#"{"priority": ["high"], "skill": ["k"]}"#).unwrap();
        assert_eq!(old, Filter { priority: vec![Priority::High], ..Filter::default() });
    }

    #[test]
    fn filters_combine_or_inside_and_across() {
        let d = data(vec![
            Task { priority: Priority::High, plan: day(0), ..task("a") },
            Task { priority: Priority::Low, plan: day(0), ..task("b") },
            Task { priority: Priority::High, ..task("c") },
            Task { plan: day(0), ..task("d") },
        ]);
        let filter = Filter { priority: vec![Priority::High, Priority::Low], when: vec![When::Today], ..Filter::default() };
        let found = lanes(&d, &clock(), &View { filter, ..View::default() });
        assert_eq!(shape(&found), [("Chưa có section".to_owned(), vec!["a".to_owned(), "b".to_owned()])]);
    }

    #[test]
    fn search_ignores_accents_and_reads_the_note() {
        let d = data(vec![Task { note: "Chốt với **quán**".into(), ..task("Họp") }, task("Khác")]);
        let found = lanes(&d, &clock(), &View { search: "quan".into(), ..View::default() });
        assert_eq!(shape(&found), [("Kết quả".to_owned(), vec!["Họp".to_owned()])]);
    }

    #[test]
    fn a_task_in_a_deleted_section_is_never_lost() {
        let mut d = data(vec![Task { section: Some("s".into()), ..task("a") }]);
        d.put(Section { id: "s".into(), created: Some(1), trashed: Some(2), ..Section::default() }.into());
        assert_eq!(shape(&lanes(&d, &clock(), &View::default()))[0].1, ["a"]);
    }

    #[test]
    fn someday_and_dropped_have_their_own_place() {
        let d = data(vec![Task { status: Status::Someday, ..task("sau") }, Task { status: Status::Dropped, ..task("thôi") }]);
        assert!(lanes(&d, &clock(), &View::default()).iter().all(|l| l.tasks.is_empty()));
        let at = |place| shape(&lanes(&d, &clock(), &View { place, ..View::default() }))[0].1.clone();
        assert_eq!((at(Place::Someday), at(Place::Dropped)), (vec!["sau".to_owned()], vec!["thôi".to_owned()]));
    }

    #[test]
    fn a_board_link_is_not_a_file() {
        assert!(!has_files("[[App đặt bàn|BOARD|b1]]"));
        assert!(has_files("[[Báo giá|PDF|file:p/a.pdf]]"));
        assert!(has_files("![Góc bàn](media:x)"));
    }
}
