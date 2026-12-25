//! Thứ gì được rời máy này để lên cloud.
//!
//! Board và thư mục board nằm trên máy cho tới khi người dùng đưa nó lên cloud. Profile (Project, dấu trên file, khối và
//! phần đầu trang Main) luôn ở lại máy. Ảnh và file đi theo thứ dùng tới nó. Mọi thứ khác đồng bộ như thường (ADR 0002).
//!
//! Luật được hỏi ở đúng một chỗ: lúc sắp gửi. Thay đổi phải ở lại thì ra khỏi hộp gửi, và [`freed`] đưa nó vào lại khi
//! đường mở ra.

use crate::data::Kind;
use crate::ledger::{Change, Ledger, Stored};
use crate::model::Id;
use serde_json::Value;
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashSet};

/// Người gác cửa: cho hỏi từng ô một có được gửi đi không.
pub struct Gate<'a> {
    ledger: &'a Ledger,
    /// Ảnh và file đang được dùng ở thứ được gửi đi. Phải dò cả sổ, nên chỉ tính khi có người hỏi.
    used: OnceCell<BTreeSet<Id>>,
}

impl<'a> Gate<'a> {
    pub fn new(ledger: &'a Ledger) -> Self {
        Gate { ledger, used: OnceCell::new() }
    }

    pub fn lets(&self, c: &Change) -> bool {
        self.cell(c.kind, &c.id, &c.field, &c.value)
    }

    fn cell(&self, kind: Kind, id: &str, field: &str, value: &Value) -> bool {
        // Máy khác có thể còn giữ một bản từ trước, nên việc tắt cloud hay xóa vẫn phải tới được đó.
        let news = matches!(field, "cloud" | "trashed") || (field == "created" && value.is_null());
        let never = matches!(kind, Kind::BoardItem | Kind::Block | Kind::Front);
        self.open(kind, id) || (news && !never)
    }

    /// Chỉ những ô được gửi của một bản ghi.
    pub fn cut(&self, mut s: Stored) -> Stored {
        s.fields.retain(|field, value| self.cell(s.kind, &s.id, field, value));
        s.stamps.retain(|field, _| s.fields.contains_key(field));
        s
    }

    /// Nội dung của bản ghi này có được gửi đi không.
    pub fn open(&self, kind: Kind, id: &str) -> bool {
        let d = self.ledger.data();
        let shared = |id: &str| d.boards.get(id).is_some_and(|b| b.cloud);
        match kind {
            Kind::Board => shared(id),
            // Máy khác cần biết thư mục để có chỗ đặt board, dù chỉ một board trong đó lên cloud.
            Kind::BoardFolder => d.board_folders.get(id).is_some_and(|f| f.cloud) || d.boards.values().any(|b| b.cloud && b.folder == id),
            // Đọc từ sổ, vì món vừa xóa không còn trong dữ liệu nữa.
            Kind::BoardItem => self.ledger.cell(kind, id, "board").and_then(Value::as_str).is_some_and(shared),
            Kind::Project | Kind::FileMark | Kind::Block | Kind::Front => false,
            Kind::Media => self.used().contains(id),
            _ => true,
        }
    }

    fn used(&self) -> &BTreeSet<Id> {
        self.used.get_or_init(|| {
            let mut out = BTreeSet::new();
            if self.ledger.data().media.is_empty() {
                return out;
            }
            for (kind, id, fields) in self.ledger.rows() {
                let live = fields.get("created").is_some_and(|v| !v.is_null());
                if live && kind != Kind::Media && self.open(kind, id) {
                    fields.values().for_each(|v| media_in(v, &mut out));
                }
            }
            out
        })
    }
}

/// Những ô phải gửi từ đầu vì `changes` vừa mở đường cho chúng: board vừa lên cloud thì cả thư mục và các món trên đó, một
/// tấm ảnh vừa được dùng ở thứ được gửi thì cả bản ghi của ảnh. Gọi khi `changes` đã nằm trong sổ.
pub fn freed(ledger: &Ledger, changes: &[Change]) -> Vec<Change> {
    let (d, gate) = (ledger.data(), Gate::new(ledger));
    let (mut free, mut boards, mut media) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for c in changes {
        match (c.kind, c.field.as_str()) {
            (Kind::BoardFolder, "cloud") => {
                free.insert((c.kind, c.id.clone()));
            }
            (Kind::Board, "cloud" | "folder") => {
                let Some(b) = d.boards.get(&c.id).filter(|b| b.cloud) else { continue };
                free.insert((Kind::BoardFolder, b.folder.clone()));
                if c.field == "cloud" {
                    boards.insert(b.id.clone());
                }
            }
            _ => {}
        }
        if c.kind != Kind::Media && gate.lets(c) {
            let (mut now, mut had) = (BTreeSet::new(), BTreeSet::new());
            media_in(&c.value, &mut now);
            media_in(&c.prev, &mut had);
            media.extend(now.into_iter().filter(|id| !had.contains(id)));
        }
    }
    if !boards.is_empty() {
        let on = |id: Option<&Value>| id.and_then(Value::as_str).is_some_and(|b| boards.contains(b));
        free.extend(ledger.rows().filter(|(kind, _, f)| *kind == Kind::BoardItem && on(f.get("board"))).map(|(kind, id, _)| (kind, id.clone())));
        free.extend(boards.into_iter().map(|id| (Kind::Board, id)));
    }
    let mut out: Vec<Stored> = free.into_iter().filter_map(|(kind, id)| ledger.stored(kind, &id)).collect();
    out.iter().flat_map(|s| s.fields.values()).for_each(|v| media_in(v, &mut media));
    out.extend(media.iter().filter(|id| d.media.contains_key(*id)).filter_map(|id| ledger.stored(Kind::Media, id)));
    // Ô vừa đổi đã nằm sẵn trong `changes`.
    let sent: HashSet<&str> = changes.iter().map(|c| c.at.as_str()).collect();
    out.into_iter().flat_map(Stored::changes).filter(|c| !sent.contains(c.at.as_str())).collect()
}

/// Id trong kho ảnh là băm 32 chữ số của nội dung, nên nhận ra được ở bất cứ ô nào: `media:<id>` giữa một mô tả, hay cả ô
/// là id. Nhờ vậy loại bản ghi mới có ảnh thì không phải thêm gì ở đây.
fn media_in(v: &Value, out: &mut BTreeSet<Id>) {
    match v {
        Value::String(s) => out.extend(s.split(|c: char| !c.is_ascii_hexdigit()).filter(|w| w.len() == 32).map(str::to_owned)),
        Value::Array(all) => all.iter().for_each(|v| media_in(v, out)),
        Value::Object(all) => all.values().for_each(|v| media_in(v, out)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Record;
    use crate::ledger::Write;
    use crate::model::*;

    const PIC: &str = "0123456789abcdef0123456789abcdef";

    fn put(l: &mut Ledger, r: impl Into<Record>) -> Vec<Change> {
        let now = 1_000 + l.rows().count() as i64;
        l.commit(now, "b".into(), vec![Write::put(r)]).changes
    }

    fn folder() -> BoardFolder {
        BoardFolder { id: "f".into(), created: Some(1), name: "Quán".into(), ..BoardFolder::default() }
    }

    fn board() -> Board {
        Board { id: "b".into(), created: Some(1), name: "Poster".into(), folder: "f".into(), ..Board::default() }
    }

    fn desk() -> Ledger {
        let mut l = Ledger::new("pc");
        put(&mut l, folder());
        put(&mut l, board());
        put(&mut l, Media { id: PIC.into(), created: Some(1), name: "a.png".into(), ..Media::default() });
        put(&mut l, BoardItem { id: "i".into(), created: Some(1), board: "b".into(), media: Some(PIC.into()), ..BoardItem::default() });
        l
    }

    fn open(l: &Ledger) -> Vec<Kind> {
        let gate = Gate::new(l);
        let mut out: Vec<Kind> = l.rows().filter(|(kind, id, _)| gate.open(*kind, id)).map(|(kind, ..)| kind).collect();
        out.sort();
        out
    }

    fn kinds(all: &[Change]) -> BTreeSet<Kind> {
        all.iter().map(|c| c.kind).collect()
    }

    #[test]
    fn a_board_stays_until_it_is_put_on_the_cloud_then_goes_with_all_it_holds() {
        let mut l = desk();
        assert!(open(&l).is_empty());
        let on = put(&mut l, Board { cloud: true, ..board() });
        assert_eq!(open(&l), [Kind::Media, Kind::BoardFolder, Kind::Board, Kind::BoardItem]);
        let more = freed(&l, &on);
        assert_eq!(kinds(&more), [Kind::Media, Kind::BoardFolder, Kind::Board, Kind::BoardItem].into());
        // Máy khác nhận đủ để dựng lại đúng board đó.
        let mut phone = Ledger::new("phone");
        phone.merge(9_000, on.into_iter().chain(more));
        assert_eq!(phone.data(), l.data());
    }

    #[test]
    fn taking_it_off_the_cloud_tells_the_others_and_nothing_more() {
        let mut l = desk();
        put(&mut l, Board { cloud: true, ..board() });
        let off = put(&mut l, board());
        assert!(freed(&l, &off).is_empty());
        let edit = put(&mut l, Board { name: "Poster hè".into(), ..board() });
        let binned = put(&mut l, Board { name: "Poster hè".into(), trashed: Some(5), ..board() });
        let gate = Gate::new(&l);
        assert!(off.iter().all(|c| gate.lets(c)) && binned.iter().all(|c| gate.lets(c)));
        assert!(!edit.iter().any(|c| gate.lets(c)));
        let kept = gate.cut(l.stored(Kind::Board, "b").unwrap());
        assert_eq!(kept.fields.keys().collect::<Vec<_>>(), ["cloud", "trashed"]);
        assert_eq!(kept.stamps.len(), 2);
    }

    #[test]
    fn a_picture_goes_once_something_that_goes_uses_it() {
        let mut l = desk();
        let task = |note: &str| Task { id: "t".into(), created: Some(1), title: "Gửi ảnh".into(), note: note.into(), ..Task::default() };
        put(&mut l, task(""));
        assert_eq!(open(&l), [Kind::Task]);
        let used = put(&mut l, task(&format!("Xem ![Góc quán](media:{PIC})")));
        assert_eq!(open(&l), [Kind::Task, Kind::Media]);
        assert_eq!(kinds(&freed(&l, &used)), [Kind::Media].into());
        // Sửa tiếp mô tả đó thì khỏi gửi lại ảnh.
        let again = put(&mut l, task(&format!("Xem kỹ ![Góc quán](media:{PIC})")));
        assert!(freed(&l, &again).is_empty());
    }

    #[test]
    fn a_board_on_the_cloud_takes_its_new_folder_along() {
        let mut l = desk();
        put(&mut l, Board { cloud: true, ..board() });
        put(&mut l, BoardFolder { id: "g".into(), name: "Nhà".into(), ..folder() });
        let moved = put(&mut l, Board { cloud: true, folder: "g".into(), ..board() });
        let more = freed(&l, &moved);
        assert!(more.iter().all(|c| c.id == "g") && more.iter().any(|c| c.field == "name"));
    }

    #[test]
    fn the_profile_never_leaves_the_machine_but_its_deletion_does() {
        let mut l = Ledger::new("pc");
        let project = Project { id: "p".into(), created: Some(1), name: "Quán".into(), ..Project::default() };
        let first = put(&mut l, project.clone());
        let mark = put(&mut l, FileMark { id: "m".into(), created: Some(1), project: "p".into(), path: "a.psd".into(), ..FileMark::default() });
        let binned = put(&mut l, Project { trashed: Some(5), ..project });
        let gate = Gate::new(&l);
        assert!(!first.iter().chain(&mark).any(|c| gate.lets(c)));
        assert!(binned.iter().all(|c| gate.lets(c)));
    }

    #[test]
    fn the_blocks_of_main_stay_with_everything_about_them() {
        let mut l = Ledger::new("pc");
        put(&mut l, Media { id: PIC.into(), created: Some(1), name: "bia.png".into(), ..Media::default() });
        let block = Block { id: "k".into(), created: Some(1), title: "Kinh nghiệm".into(), ..Block::default() };
        let cover = Cover { photo: format!("media:{PIC}"), ..Cover::default() };
        let mut all = put(&mut l, block.clone());
        all.extend(put(&mut l, Front { id: crate::FRONT.into(), created: Some(1), cover, ..Front::default() }));
        all.extend(put(&mut l, Block { trashed: Some(5), ..block }));
        let gate = Gate::new(&l);
        assert!(!all.iter().any(|c| gate.lets(c)));
        assert!(freed(&l, &all).is_empty(), "ảnh bìa cũng ở lại");
    }
}
