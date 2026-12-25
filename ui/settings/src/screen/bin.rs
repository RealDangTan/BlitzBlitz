//! Trang Thùng rác.

use super::ui::{Card, Ui};
use crate::prelude::*;
use blitz_core::Form;
use blitz_core::act::bin;
use blitz_core::blocks;
use blitz_core::rules::TRASH_DAYS;
use blitz_core::time::days_between;

/// Một món trong Thùng rác, đã thành chữ.
#[derive(Clone, Debug, PartialEq)]
struct Item {
    kind: Kind,
    id: Id,
    title: String,
    note: String,
    icon: String,
    hue: &'static str,
    /// Còn bao nhiêu ngày trước khi tự xóa.
    left: i64,
}

fn items(data: &Data, clock: &Clock) -> Vec<Item> {
    let today = clock.today();
    let item = |(r, at): (Record, Millis)| {
        let (title, what, icon, hue) = describe(data, &r)?;
        let day = clock.day_of(at);
        let when = match days_between(day, today) {
            ..=0 => t!("hôm nay").into(),
            1 => t!("hôm qua").into(),
            _ => t!("ngày {}", blitz_core::fmt::date(day, today)),
        };
        let left = (TRASH_DAYS - days_between(day, today)).max(0);
        Some(Item { kind: r.kind(), id: r.id().to_owned(), title, note: t!("{what}, xóa {when}", what, when), icon: icon.into(), hue, left })
    };
    bin(data).into_iter().filter_map(item).collect()
}

/// Tên, loại và nơi nó từng nằm, icon, màu.
fn describe<'a>(data: &Data, r: &'a Record) -> Option<(String, String, &'a str, &'static str)> {
    let hue = |h: Hue| h.as_str();
    Some(match r {
        Record::Task(t) => {
            let what = match t.parent.as_ref().and_then(|p| data.tasks.get(p)) {
                Some(p) => t!("Sub-task của {}", p.title),
                None => t!("{} trong {}", t.form.label(), data.folder_name(data.folder_of(t))),
            };
            let (icon, color) = match t.form {
                Form::Todo => ("square-check", Hue::Sky),
                Form::Note => ("sticky-note", t.paper()),
                Form::Count => ("hourglass", t.paper()),
            };
            (named(&t.title), what, icon, hue(color))
        }
        Record::Folder(f) => (named(&f.name), t!("Thư mục task").into(), f.icon(), hue(f.hue)),
        Record::Section(s) => (named(&s.name), t!("Section trong {}", data.folder_name(s.folder.as_deref())), "panel-top", hue(s.hue)),
        Record::Skill(s) => (named(&s.name), "Skill".into(), "sprout", hue(s.hue)),
        Record::Habit(h) => (named(&h.name), "Habit".into(), "leaf", hue(h.hue)),
        Record::HabitGroup(g) => (named(&g.name), t!("Nhóm habit").into(), "folder", hue(g.hue)),
        Record::Outcome(o) => (named(&o.text), t!("Kết quả trong Profile").into(), "award", "yellow"),
        Record::Block(b) => (blocks::title(b), t!("Khối trên Main").into(), "toy-brick", "coral"),
        Record::Project(p) => (named(&p.name), t!("Project trong Profile").into(), "briefcase", hue(p.hue)),
        Record::BoardFolder(f) => (named(&f.name), t!("Thư mục board").into(), "folder", f.hue.map_or("sky", hue)),
        Record::Board(b) => {
            let folder = data.board_folders.get(&b.folder).map(|f| t!(" trong {}", f.name)).unwrap_or_default();
            (named(&b.name), format!("Board{folder}"), "presentation", "mint")
        }
        Record::Sticky(s) => (named(&s.text), t!("Ghi chú dán").into(), "sticky-note", hue(s.hue)),
        _ => return None,
    })
}

/// Dòng đầu của tên hay của ghi chú.
fn named(text: &str) -> String {
    let first = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or(t!("Chưa đặt tên"));
    first.to_owned()
}

/// Một món kèm những gì chỉ sống nhờ nó: việc con của Task, hình vẽ của Board. Bỏ sót thì chúng nằm lại mãi.
fn whole(data: &Data, kind: Kind, id: &str) -> Vec<(Kind, Id)> {
    let mut out = vec![(kind, id.to_owned())];
    match kind {
        Kind::Task => out.extend(data.tasks.values().filter(|t| t.parent.as_deref() == Some(id)).map(|t| (Kind::Task, t.id.clone()))),
        Kind::Board => out.extend(data.items_of(id).into_iter().map(|i| (Kind::BoardItem, i.id.clone()))),
        Kind::Block => out.extend(blocks::gone_with(data, id).into_iter().map(|h| (Kind::Hobby, h.id.clone()))),
        _ => {}
    }
    out
}

impl Ui {
    /// Số món trong Thùng rác.
    pub fn bin_count(self) -> usize {
        self.app.with(|d| bin(d).len())
    }

    pub fn bin(self) -> Vec<Card> {
        let clock = self.app.clock.get();
        let rows: Vec<Line> = self.app.with(|d| items(d, &clock)).into_iter().map(|i| self.bin_line(i)).collect();
        if rows.is_empty() { Vec::new() } else { vec![Card::new("", rows)] }
    }

    fn bin_line(self, item: Item) -> Line {
        let left = t!("còn {} ngày", item.left);
        let (kind, id, title) = (item.kind, item.id.clone(), item.title.clone());
        let back = Ctl::button(t!("Lấy lại"), "soft", if self.phone { "" } else { "undo-2" }, move |_: ev::MouseEvent| {
            let said = t!("Đã đưa “{title}” về chỗ cũ", title);
            self.app.send_undoable(Action::Restore { kind, id: id.clone() }, move |_| said);
        });
        let note = if self.phone { format!("{}, {left}", item.note) } else { item.note.clone() };
        let days = (!self.phone).then(|| Ctl::text(left));
        let line = Line::new(&item.title, days.into_iter().chain([back]).collect::<Vec<_>>()).note(note).icon(&item.icon, item.hue);
        let menu = move |e: ev::MouseEvent| self.bin_menu(&e, item.clone());
        Line { on_menu: menu.into(), ..line }
    }

    /// Bấm chuột phải hay nhấn giữ một món: xóa hẳn riêng món đó.
    fn bin_menu(self, e: &ev::MouseEvent, item: Item) {
        e.prevent_default();
        let title = item.title.clone();
        let forever = move |_: ev::MouseEvent| {
            let (kind, id) = (item.kind, item.id.clone());
            let act = move |()| {
                let items = self.app.peek(|d| whole(d, kind, &id));
                self.app.send(Action::Remove { items });
            };
            self.ask(|| Ask {
                title: t!("Xóa hẳn").into(),
                text: t!("Xóa hẳn “{}”? Sau đó không lấy lại được.", item.title),
                yes: t!("Xóa hẳn").into(),
                icon: "trash-2".into(),
                act: act.into(),
            });
        };
        self.choose(e, title, || vec![MenuItem::new(t!("Xóa hẳn"), "trash-2", forever).danger()]);
    }

    pub fn ask_clear(self) {
        let count = untrack(|| self.bin_count());
        let act = move |()| {
            spawn_local(async move {
                match self.app.act(Action::EmptyTrash).await {
                    Ok(_) => self.app.say(t!("Thùng rác đã trống")),
                    Err(e) => self.app.say(e.0),
                }
            });
        };
        self.ask(|| Ask {
            title: t!("Dọn sạch thùng rác").into(),
            text: t!("Xóa hẳn {count} món? Sau đó không lấy lại được.", count),
            yes: t!("Xóa hẳn").into(),
            icon: "trash-2".into(),
            act: act.into(),
        });
    }
}
