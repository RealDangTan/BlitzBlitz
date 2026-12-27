//! Board và thư mục board: mở, tạo, đổi tên, chuyển chỗ, nhân đôi, xóa và tìm.

use super::bench::{Bench, all_boards, name_of};
use super::ops::copies;
use super::state::{Form, Page, Tool};
use crate::prelude::*;
use blitz_core::fmt::fold;
use blitz_core::wire::SyncState;
use std::collections::HashSet;

/// Một board trong dock hoặc trong lưới, kèm đoạn chữ khớp với ô tìm.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub board: Board,
    pub words: String,
}

/// Tìm theo tên board, tên Project, rồi tới chữ trên board. `q` đã bỏ dấu.
pub fn matching(d: &Data, b: &Board, q: &str) -> Option<String> {
    let project = b.project.as_ref().and_then(|p| d.projects.get(p)).map(|p| p.name.as_str()).unwrap_or_default();
    if fold(&name_of(b)).contains(q) || fold(project).contains(q) {
        return Some(String::new());
    }
    d.items_of(&b.id).into_iter().filter_map(|i| Thing::read(d, i)).find_map(|t| excerpt(&t.words(), q))
}

/// Đoạn chữ có `q`, bắt đầu gần chỗ khớp để đọc được trong một dòng hẹp.
fn excerpt(text: &str, q: &str) -> Option<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let letters: Vec<char> = text.chars().collect();
    // Bỏ dấu từng chữ một để biết chỗ khớp nằm ở chữ thứ mấy của câu gốc.
    let plain: Vec<(usize, char)> = letters.iter().enumerate().flat_map(|(i, c)| fold(&c.to_string()).chars().map(move |f| (i, f)).collect::<Vec<_>>()).collect();
    let want: Vec<char> = q.chars().collect();
    let hit = plain.windows(want.len()).find(|w| w.iter().map(|(_, c)| c).eq(want.iter()))?[0].0;
    if hit + want.len() <= 26 {
        return Some(text);
    }
    let from = letters.iter().enumerate().skip(hit.saturating_sub(12)).find(|(_, c)| **c == ' ').map_or(0, |(i, _)| i + 1);
    let from = if from > hit { 0 } else { from };
    Some(format!("{}{}", if from > 0 { "…" } else { "" }, letters[from..].iter().collect::<String>()))
}

/// Board của một thư mục, hoặc của mọi thư mục, đã lọc theo ô tìm và sắp xếp.
pub fn listed(d: &Data, folder: Option<&str>, q: &str, by_name: bool) -> Vec<Found> {
    let q = fold(q.trim());
    let boards = match folder {
        Some(f) => d.boards_in(f),
        None => all_boards(d),
    };
    let found = |b: &Board| if q.is_empty() { Some(String::new()) } else { matching(d, b, &q) };
    let mut list: Vec<Found> = boards.into_iter().filter_map(|b| found(b).map(|words| Found { board: b.clone(), words })).collect();
    if by_name {
        list.sort_by_cached_key(|f| (fold(&name_of(&f.board)), name_of(&f.board)));
    }
    list
}

/// "Poster (2)" cho bản nhân đôi của "Poster", số nhỏ nhất chưa ai dùng.
fn next_name(base: &str, taken: &HashSet<String>) -> String {
    let base = match base.rsplit_once(" (") {
        Some((head, tail)) if tail.strip_suffix(')').is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) => head,
        _ => base,
    };
    (2..).map(|n| format!("{base} ({n})")).find(|name| !taken.contains(name)).unwrap_or_default()
}

fn after<T>(list: &[T], order: impl Fn(&T) -> f64) -> f64 {
    list.iter().map(order).fold(0.0, f64::max) + 1.0
}

impl Bench {
    /// Thư mục mà board mới sẽ vào: thư mục đang xem, hoặc thư mục của board đang mở.
    pub fn new_board_here(self) {
        let open = self.peek_board().map(|b| b.folder);
        let folder = if self.page.get_untracked() == Page::Folder { Some(self.folder.get_untracked()) } else { open };
        self.new_board(folder.unwrap_or_default());
    }

    pub fn new_board(self, folder: Id) {
        self.flush();
        self.q.set(String::new());
        self.nav.set(false);
        let blank = self.app.peek(|d| all_boards(d).into_iter().find(|b| b.name.is_empty() && d.items_of(&b.id).is_empty()).cloned());
        let mut save: Vec<Record> = vec![];
        let live = self.app.peek(|d| d.live_board_folders().into_iter().cloned().collect::<Vec<_>>());
        let folder = match live.iter().find(|f| f.id == folder).or(live.first()) {
            Some(f) => f.id.clone(),
            None => {
                let first = BoardFolder { id: self.new_id(), name: t!("Board của tôi").into(), order: 1.0, ..BoardFolder::default() };
                let id = first.id.clone();
                save.push(first.into());
                id
            }
        };
        self.folded.update(|f| {
            f.remove(&folder);
        });
        let id = match &blank {
            // Board trống chưa đặt tên thì dùng lại, để không đẻ ra một dãy board trống.
            Some(b) if b.folder == folder => {
                self.name_board(&b.id.clone());
                return;
            }
            Some(b) => {
                save.push(Board { folder, ..b.clone() }.into());
                b.id.clone()
            }
            None => {
                let order = self.app.peek(|d| after(&d.boards_in(&folder), |b| b.order));
                let now = Some(self.app.now().now);
                let new = Board { id: self.new_id(), folder, order, touched_at: now, ..Board::default() };
                let id = new.id.clone();
                save.push(new.into());
                id
            }
        };
        self.act(Action::Save(save), move |b, _| b.name_board(&id));
    }

    /// Mở board rồi đặt con trỏ vào ô tên.
    pub fn name_board(self, id: &str) {
        let id = id.to_owned();
        scene(Way::Swap, move || {
            self.go(&id);
            self.tool.set(Tool::Select);
            self.naming.set(self.peek_board().map(|b| b.name));
        });
    }

    /// Bấm vào tên ở thanh trên: mở ô đổi tên và chỗ để board, bấm lần nữa thì đóng.
    pub fn press_name(self) {
        if self.naming.with_untracked(Option::is_some) {
            return self.end_naming();
        }
        self.end_writing();
        self.picked.set(vec![]);
        self.naming.set(self.peek_board().map(|b| b.name));
    }

    /// Ghi tên đang gõ. Chờ một chút sau chữ cuối, để cả tên là một bước hoàn tác.
    pub fn named(self, text: String) {
        self.naming.set(Some(text));
        self.saved.set(t!("Đang lưu"));
        self.later("name", 900, move || self.save_name());
    }

    fn save_name(self) {
        self.never_mind("name");
        let (Some(name), Some(b)) = (self.naming.get_untracked(), self.peek_board()) else { return };
        let name = name.trim().to_owned();
        if name != b.name {
            let touched_at = Some(self.app.now().now);
            self.act(Action::Save(vec![Board { name, touched_at, ..b }.into()]), |_, _| {});
        }
    }

    pub fn end_naming(self) {
        if self.naming.with_untracked(Option::is_some) {
            self.save_name();
            self.naming.set(None);
            self.stay();
        }
    }

    /// Đổi thư mục hoặc Project của board đang mở.
    pub fn place_board(self, f: impl Fn(&mut Board)) {
        self.save_name();
        let Some(mut b) = self.peek_board() else { return };
        if let Some(name) = self.naming.get_untracked() {
            b.name = name.trim().to_owned();
        }
        f(&mut b);
        self.act(Action::Save(vec![b.into()]), |_, _| {});
    }

    pub fn move_board(self, id: &str, folder: &str) {
        let found = self.app.peek(|d| Some((d.boards.get(id)?.clone(), d.board_folders.get(folder)?.clone(), after(&d.boards_in(folder), |b| b.order))));
        let Some((b, place, order)) = found.filter(|(b, ..)| b.folder != folder) else { return };
        let text = moved_text(&b, &place);
        self.act(Action::Save(vec![Board { folder: folder.to_owned(), order, ..b }.into()]), move |b, reply| b.say_undo(text, reply));
    }

    /// Đưa một board hay cả thư mục lên cloud để máy khác cùng thấy, hoặc từ nay chỉ giữ ở máy này.
    pub fn to_cloud(self, kind: Kind, id: &str, on: bool) {
        let name = self.app.peek(|d| if kind == Kind::Board { d.boards.get(id).map(name_of) } else { d.board_folders.get(id).map(|f| f.name.clone()) });
        let Some(name) = name else { return };
        let text = if !on {
            t!("{name} giờ chỉ ở máy này. Máy khác giữ bản đã nhận", name)
        } else if self.app.sync.with_untracked(|s| *s == SyncState::Off) {
            t!("{name} sẽ lên cloud khi bạn thêm máy khác, ở Cài đặt, mục Máy và sao lưu", name)
        } else {
            t!("Đã đưa {name} lên cloud", name)
        };
        self.act(Action::Cloud { kind, id: id.to_owned(), on }, move |b, reply| b.say_undo(text, reply));
    }

    pub fn copy_board(self, id: &str) {
        self.flush();
        let read = self.app.peek(|d| {
            let b = d.boards.get(id)?.clone();
            let items: Vec<Thing> = d.items_of(id).into_iter().map(|i| Thing { item: i.clone(), task: None }).collect();
            let names: HashSet<String> = all_boards(d).into_iter().map(|b| b.name.clone()).collect();
            Some((items, names, after(&d.boards_in(&b.folder), |b| b.order), b))
        });
        let Some((items, names, order, b)) = read else { return };
        let (new, name) = (self.new_id(), next_name(&name_of(&b), &names));
        let mut save: Vec<Record> = vec![Board { id: new.clone(), created: None, name: name.clone(), order, sample: false, ..b }.into()];
        save.extend(copies(&items, 0.0, &new, 0.0, || self.new_id()).into_iter().map(Record::from));
        self.act(Action::Save(save), move |b, reply| {
            b.newest.set(new);
            b.later("newest", 700, move || b.newest.set(Id::new()));
            b.say_undo(t!("Đã nhân đôi thành {name}", name), reply);
        });
    }

    /// Xóa board đang mở thì mở board cạnh nó; đang xem thư mục thì ở yên trong thư mục.
    pub fn bin_board(self, id: &str) {
        let read = self.app.peek(|d| {
            let b = d.boards.get(id)?.clone();
            let next = d.boards_in(&b.folder).into_iter().find(|x| x.id != id).or_else(|| all_boards(d).into_iter().find(|x| x.id != id)).map(|x| x.id.clone());
            Some((b, next))
        });
        let Some((b, next)) = read else { return };
        let open = self.board_id() == id;
        let text = t!("Đã xóa board {}. Task vẫn còn trong Tasks", name_of(&b));
        self.act(Action::Trash { kind: Kind::Board, id: id.to_owned() }, move |b, reply| {
            if let Some(next) = next.filter(|_| open) {
                let page = b.page.get_untracked();
                scene(Way::Swap, move || {
                    b.go(&next);
                    b.page.set(page);
                });
            }
            b.say_undo(text, reply);
        });
    }

    pub fn bin_folder(self, id: &str) {
        let read = self.app.peek(|d| {
            let to = d.live_board_folders().into_iter().find(|f| f.id != id)?;
            Some((d.board_folders.get(id)?.name.clone(), to.id.clone(), to.name.clone(), d.boards_in(id).len()))
        });
        let Some((name, to, to_name, n)) = read else { return };
        let moved = if n > 0 { t!(", {n} board chuyển sang {to_name}", n, to_name) } else { String::new() };
        let gone = id.to_owned();
        self.act(Action::Trash { kind: Kind::BoardFolder, id: id.to_owned() }, move |b, reply| {
            if b.folder.with_untracked(|f| *f == gone) {
                b.folder.set(to);
            }
            b.form.set(None);
            b.say_undo(t!("Đã xóa {name}{moved}", name, moved), reply);
        });
    }

    pub fn save_form(self) {
        let Some(form) = self.form.get_untracked() else { return };
        let (name, hue) = (form.title.trim().to_owned(), Hue::parse(form.hue));
        if name.is_empty() {
            return;
        }
        self.form.set(None);
        if let Some(old) = form.id.as_ref().and_then(|id| self.app.peek(|d| d.board_folders.get(id).cloned())) {
            self.act(Action::Save(vec![BoardFolder { name, icon: form.icon, hue, ..old }.into()]), |_, _| {});
            self.stay();
            return;
        }
        let order = self.app.peek(|d| after(&d.live_board_folders(), |f| f.order));
        let new = BoardFolder { id: self.new_id(), name, icon: form.icon, hue, order, ..BoardFolder::default() };
        let id = new.id.clone();
        self.act(Action::Save(vec![new.into()]), move |b, _| b.show_folder(&id));
    }

    /// Mở ô sửa một thư mục, có sẵn bảng icon khi `icons`.
    pub fn edit_folder(self, id: &str, icons: bool) {
        let form = self.app.peek(|d| d.board_folders.get(id).map(|f| Form { id: Some(f.id.clone()), title: f.name.clone(), icon: f.icon().to_owned(), hue: hue_of(f), icons }));
        self.form.set(form);
        // Mở từ menu của lưới thì dock có thể đang ẩn.
        if self.phone {
            self.nav.set(true);
        } else {
            self.dock.set(true);
        }
    }

    pub fn paint_folder(self, id: &str, hue: &str) {
        let Some(f) = self.app.peek(|d| d.board_folders.get(id).cloned()) else { return };
        self.act(Action::Save(vec![BoardFolder { hue: Hue::parse(hue).or(f.hue), ..f }.into()]), |_, _| {});
    }

    /// Xem mọi board của một thư mục.
    pub fn show_folder(self, id: &str) {
        self.end_naming();
        self.flush();
        self.let_go();
        let grid = self.page.get_untracked() == Page::Folder;
        let here = grid && self.folder.with_untracked(|f| f == id);
        let id = id.to_owned();
        let turn = move || {
            self.nav.set(false);
            self.menu.set(None);
            if self.side.with_untracked(Option::is_some) {
                self.side.set(None);
                self.dock.set(true);
            }
            self.q.set(String::new());
            self.folded.update(|f| {
                f.remove(&id);
            });
            self.folder.set(id);
            self.page.set(Page::Folder);
            self.stay();
        };
        if here { turn() } else { scene(if grid { Way::Swap } else { Way::Out }, turn) }
    }
}

pub fn hue_of(f: &BoardFolder) -> &'static str {
    f.hue.unwrap_or(Hue::Mint).as_str()
}

/// Vào thư mục đang ở trên cloud là board lên cloud theo, nên nói luôn điều đó.
pub fn moved_text(b: &Board, to: &BoardFolder) -> String {
    let (name, place) = (name_of(b), &to.name);
    if to.cloud && !b.cloud { t!("Đã chuyển {name} sang {place} và đưa lên cloud", name, place) } else { t!("Đã chuyển {} sang {place}", name, place) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_match_deep_in_a_note_is_shown_near_its_start() {
        assert_eq!(excerpt("Chụp ổ cắm ở từng bàn", "o cam").as_deref(), Some("Chụp ổ cắm ở từng bàn"));
        let long = "Khách đến nơi mới biết quán đã hết bàn ngoài hiên";
        assert_eq!(excerpt(long, "ngoai hien").as_deref(), Some("…đã hết bàn ngoài hiên"));
        assert_eq!(excerpt(long, "không có"), None);
    }

    #[test]
    fn a_copy_gets_the_first_free_number() {
        let taken = |l: &[&str]| l.iter().map(|s| (*s).to_owned()).collect::<HashSet<String>>();
        assert_eq!(next_name("Poster", &taken(&["Poster"])), "Poster (2)");
        assert_eq!(next_name("Poster (2)", &taken(&["Poster", "Poster (2)"])), "Poster (3)");
        assert_eq!(next_name("Poster (hè)", &taken(&[])), "Poster (hè) (2)");
    }

    #[test]
    fn the_open_board_stays_open_when_boards_are_rearranged() {
        let mut d = Data::default();
        for (n, id) in ["f", "g"].into_iter().enumerate() {
            d.put(BoardFolder { id: id.into(), created: Some(1), order: n as f64, ..BoardFolder::default() }.into());
        }
        let board = |id: &str, folder: &str| Board { id: id.into(), created: Some(1), folder: folder.into(), order: 1.0, ..Board::default() };
        d.put(board("một", "f").into());
        d.put(Board { order: 2.0, ..board("hai", "f") }.into());
        let at = |d: &Data, id: &str, had: &str| super::super::bench::opened(d, id, had).map(|b| b.id.clone()).unwrap_or_default();
        assert_eq!(at(&d, "", ""), "một");
        d.put(board("một", "g").into());
        assert_eq!((at(&d, "", "").as_str(), at(&d, "", "một").as_str()), ("hai", "một"));
        d.put(Board { trashed: Some(5), ..board("một", "g") }.into());
        assert_eq!(at(&d, "một", "một"), "hai");
    }

    #[test]
    fn search_ignores_accents_and_reads_task_names() {
        let mut d = Data::default();
        d.put(BoardFolder { id: "f".into(), created: Some(1), ..BoardFolder::default() }.into());
        d.put(Board { id: "b".into(), created: Some(1), folder: "f".into(), name: "Phỏng vấn".into(), ..Board::default() }.into());
        d.put(Task { id: "t".into(), created: Some(1), title: "Gửi báo giá".into(), ..Task::default() }.into());
        d.put(BoardItem { id: "i".into(), created: Some(1), board: "b".into(), kind: ItemKind::Task, task: Some("t".into()), ..BoardItem::default() }.into());
        let words = |q: &str| listed(&d, None, q, false).into_iter().map(|f| f.words).collect::<Vec<_>>();
        assert_eq!(words("phong van"), [""]);
        assert_eq!(words("BAO GIA"), ["Gửi báo giá"]);
        assert!(words("không có").is_empty());
    }
}
