//! Đổi dữ liệu thành từng dòng để vẽ. Toàn phép tính thuần, không biết gì về màn hình.
use crate::prelude::*;
use blitz_core::list::{Group, Item, Lane, Place, with_media};
use blitz_core::remind::has_alarm;
use blitz_core::{Form, Memo as Bit, fmt, note};

/// Một nhóm việc trên bảng, chưa tính những gì đổi theo tay người dùng (chọn, kéo, gõ).
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub key: Key,
    /// Đúng chữ trong `data-sec`.
    pub id: String,
    pub title: String,
    pub hue: &'static str,
    /// Nhóm do app lập ra, không phải Section.
    pub fixed: bool,
    pub count: usize,
    /// Việc, ghi chú, đếm ngày, ảnh và file, đứng xen nhau theo đúng thứ tự.
    pub tasks: Vec<TaskLine>,
    pub habits: Vec<HabitLine>,
}

/// Đang xem gì, đủ để biết mỗi dòng cần kể thêm điều gì.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub place: Place,
    pub searching: bool,
    pub group: Group,
    /// Đang lọc: ảnh tạm ẩn, vì điều kiện lọc chỉ nói về việc.
    pub lit: bool,
}

pub fn cards(d: &Data, today: Day, lanes: &[Lane], seen: &Seen) -> Vec<Card> {
    let bits = bits_here(d, seen);
    lanes
        .iter()
        .map(|l| {
            // Trong All mỗi nhóm là một Task folder, nên giữ mọi ảnh của thư mục đó.
            let mine = |b: &&Bit| match &l.key {
                _ if seen.group != Group::Section => false,
                Key::Section(id) => d.section_of_memo(b) == Some(id),
                Key::Loose(_) => d.section_of_memo(b).is_none(),
                Key::Folder(id) => d.folder_of_memo(b) == id.as_deref(),
                _ => false,
            };
            let folder = if let Key::Folder(f) = &l.key { f.as_deref() } else { None };
            let home = seen.place.order_home(seen.group, folder);
            let rows = with_media(d, &home, &l.tasks, bits.iter().copied().filter(mine).collect());
            let row = |x: Item| match x {
                Item::Task(t) => line(d, today, t, &where_of(d, &l.key, seen, t), &seen.place),
                Item::Media(b) => media(b),
            };
            Card {
                id: lane_id(&l.key, today),
                title: l.title.clone(),
                hue: l.hue.as_str(),
                fixed: !matches!(l.key, Key::Section(_)),
                count: l.count(),
                tasks: rows.into_iter().map(row).collect(),
                habits: l.habits.iter().map(|h| habit(d, today, h)).collect(),
                key: l.key.clone(),
            }
        })
        .collect()
}

/// Ảnh nằm tự do: khi nhóm theo Priority, ngày, Effort hay tag thì ảnh không thuộc nhóm nào.
pub fn loose(d: &Data, seen: &Seen) -> Vec<TaskLine> {
    if seen.group == Group::Section { vec![] } else { bits_here(d, seen).into_iter().map(media).collect() }
}

fn bits_here<'a>(d: &'a Data, seen: &Seen) -> Vec<&'a Bit> {
    let mut all = match &seen.place {
        _ if seen.searching || seen.lit => vec![],
        Place::All => {
            let folders = d.live_folders().into_iter().map(|f| Some(f.id.as_str()));
            std::iter::once(None).chain(folders).flat_map(|f| d.memos_of(f)).collect()
        }
        place if place.has_sections() => d.memos_of(place.folder()),
        _ => vec![],
    };
    // Ghi chú chữ của bản cũ đang chờ phần nền đổi thành Task.
    all.retain(|b| !b.src.is_empty());
    all
}

/// Danh sách gồm nhiều nơi thì mỗi dòng nói việc đó nằm ở đâu.
fn where_of(d: &Data, key: &Key, seen: &Seen, t: &blitz_core::Task) -> String {
    if matches!(key, Key::Folder(_)) {
        return d.section_of(t).and_then(|s| d.sections.get(s)).map(|s| s.name.clone()).unwrap_or_default();
    }
    if seen.place.has_sections() && !seen.searching { String::new() } else { d.folder_name(d.folder_of(t)) }
}

pub fn line(d: &Data, today: Day, t: &blitz_core::Task, where_: &str, place: &Place) -> TaskLine {
    TaskLine {
        id: t.id.clone(),
        title: t.title.clone(),
        pr: t.priority.as_str(),
        date: date_of(t, today, *place == Place::Today),
        effort: t.effort.label(),
        where_: where_.to_owned(),
        art: note::cover(&t.note).unwrap_or_default(),
        note: !t.note.trim().is_empty(),
        done: t.is_done(),
        tags: tags_of(d, t),
        form: t.form.as_str(),
        hue: t.paper().as_str(),
        alarm: has_alarm(d, t),
        alarms: d.sub_alarms(t),
        body: if t.form == Form::Note { note::peek(&t.note, 6) } else { vec![] },
        count: CountFace::of(t, today),
        ..TaskLine::default()
    }
}

/// Ngày và giờ trên một dòng. Màn Hôm nay không nhắc lại chữ "Hôm nay". Deadline chỉ nói ra khi nó khác ngày định làm,
/// vì đó mới là điều người dùng có thể quên.
pub fn date_of(t: &blitz_core::Task, today: Day, in_today: bool) -> String {
    let time = t.time.map(|a| match t.until {
        Some(b) => format!("{} – {}", fmt::time(a), fmt::time(b)),
        None => fmt::time(a),
    });
    let plan = t.plan.filter(|p| !(in_today && p.start == today && p.end == today)).map(|p| fmt::plan(p, today));
    let due = t.deadline.filter(|d| t.plan.is_none_or(|p| p.end != *d)).map(|d| t!("hạn {}", low(&fmt::day(d, today))));
    let all = [plan, time.filter(|_| t.plan.is_some()), due].into_iter().flatten().collect::<Vec<_>>().join(", ");
    if t.plan.is_none() { up(&all) } else { all }
}

fn low(s: &str) -> String {
    case(s, char::to_lowercase)
}

pub fn up(s: &str) -> String {
    case(s, char::to_uppercase)
}

/// Đổi chữ cái đầu.
fn case<I: Iterator<Item = char>>(s: &str, f: fn(char) -> I) -> String {
    let mut rest = s.chars();
    rest.next().map(|c| f(c).chain(rest).collect()).unwrap_or_default()
}

pub fn tags_of(d: &Data, t: &blitz_core::Task) -> Vec<Tag> {
    t.tags.iter().filter_map(|id| d.tags.get(id)).cloned().collect()
}

pub fn habit(d: &Data, today: Day, h: &blitz_core::Habit) -> HabitLine {
    let count = match h.per_day() {
        1 => String::new(),
        goal => format!("{}/{goal}", blitz_core::habits::times_on(d, &h.id, today)),
    };
    HabitLine { id: h.id.clone(), title: h.name.clone(), icon: h.icon.clone(), hue: h.hue.as_str(), done: false, count }
}

/// Một ảnh hay file, vẽ thành một dòng như việc.
pub fn media(b: &Bit) -> TaskLine {
    let a = Attach { kind: b.label.clone(), ..Attach::default() };
    TaskLine {
        id: b.id.clone(),
        form: "media",
        art: if a.is_image() || a.is_video() { b.src.clone() } else { String::new() },
        title: b.text.clone(),
        kind: b.label.clone(),
        ..TaskLine::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::Task;

    fn d(day: u32) -> Day {
        Day::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn all_shows_the_pictures_of_every_folder() {
        use blitz_core::{Folder, Section};
        let mut data = Data::default();
        data.folders.insert("f".into(), Folder { id: "f".into(), ..Folder::default() });
        data.sections.insert("s".into(), Section { id: "s".into(), folder: Some("f".into()), ..Section::default() });
        let bit = |id: &str, folder: Option<&str>, section: Option<&str>| Bit { id: id.into(), src: "media:m".into(), label: "JPG".into(), folder: folder.map(Id::from), section: section.map(Id::from), ..Bit::default() };
        for b in [bit("a", Some("f"), Some("s")), bit("b", Some("f"), None), bit("c", None, None)] {
            data.memos.insert(b.id.clone(), b);
        }
        let seen = |place: Place, group: Group| Seen { place, group, searching: false, lit: false };
        let lane = |key: Key| Lane { key, title: String::new(), hue: Hue::Sky, tasks: vec![], habits: vec![] };
        let ids = |all: &[TaskLine]| all.iter().map(|b| b.id.clone()).collect::<Vec<_>>();

        let all = seen(Place::All, Group::Section);
        let got = cards(&data, d(24), &[lane(Key::Folder(None)), lane(Key::Folder(Some("f".into())))], &all);
        assert_eq!([ids(&got[0].tasks), ids(&got[1].tasks)], [vec!["c"], vec!["a", "b"]]);
        assert!(loose(&data, &all).is_empty());

        let folder = seen(Place::Folder("f".into()), Group::Section);
        let got = cards(&data, d(24), &[lane(Key::Loose(Some("f".into()))), lane(Key::Section("s".into()))], &folder);
        assert_eq!([ids(&got[0].tasks), ids(&got[1].tasks)], [vec!["b"], vec!["a"]]);
        assert!(loose(&data, &folder).is_empty());
        assert_eq!(loose(&data, &seen(Place::All, Group::Priority)).len(), 3);
        assert!(loose(&data, &seen(Place::Today, Group::Section)).is_empty());
    }

    #[test]
    fn a_picture_stands_among_the_tasks_once_the_place_is_ordered_by_hand() {
        use blitz_core::{Folder, list::Sort};
        let tasks = [("t1", 0.0), ("t2", 2.0)].map(|(id, order)| Task { id: id.into(), order, folder: Some("f".into()), ..Task::default() });
        let photo = Bit { id: "m".into(), src: "media:m".into(), label: "JPG".into(), folder: Some("f".into()), order: 1.0, ..Bit::default() };
        let seen = Seen { place: Place::Folder("f".into()), group: Group::Section, searching: false, lit: false };
        let lane = Lane { key: Key::Loose(Some("f".into())), title: String::new(), hue: Hue::Gray, tasks: tasks.to_vec(), habits: vec![] };
        let ids = |sort: Sort| {
            let mut data = Data::default();
            data.folders.insert("f".into(), Folder { id: "f".into(), sort, ..Folder::default() });
            data.memos.insert("m".into(), photo.clone());
            cards(&data, d(24), std::slice::from_ref(&lane), &seen)[0].tasks.iter().map(|t| t.id.clone()).collect::<Vec<_>>()
        };
        assert_eq!(ids(Sort::Manual), ["t1", "m", "t2"]);
        assert_eq!(ids(Sort::Priority), ["t1", "t2", "m"]);
    }

    #[test]
    fn a_line_says_its_day_once_and_its_deadline_only_when_it_differs() {
        let mut t = Task { plan: Some(Plan::on(d(24))), time: Some(15 * 60), ..Task::default() };
        assert_eq!(date_of(&t, d(24), false), "Hôm nay, 15:00");
        assert_eq!(date_of(&t, d(24), true), "15:00");
        t.deadline = Some(d(24));
        assert_eq!(date_of(&t, d(24), true), "15:00");
        t.deadline = Some(d(30));
        assert_eq!(date_of(&t, d(24), false), "Hôm nay, 15:00, hạn 30/12");
        t.plan = None;
        t.time = None;
        assert_eq!(date_of(&t, d(24), false), "Hạn 30/12");
        t.deadline = Some(d(25));
        assert_eq!(date_of(&t, d(24), false), "Hạn ngày mai");
    }
}
