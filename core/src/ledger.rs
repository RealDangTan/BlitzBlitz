//! Sổ cái: gộp thay đổi theo từng ô, từ máy này và từ máy khác, và hoàn tác.
//!
//! Đây là phần quyết định "sửa sau thắng" (ADR 0002). Nó không biết gì về SQLite hay mạng: `store` lưu lại
//! những [`Change`] mà nó trả về, `sync` gửi chúng đi, còn bản chạy trong trình duyệt thì dùng thẳng nó.

use crate::data::{Data, Fields, Kind, Record};
use crate::model::Id;
use crate::time::Millis;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// Dấu thời gian của một thay đổi, so sánh được bằng thứ tự chữ: `<mili giây>-<đếm>-<máy>`.
///
/// Đi theo đồng hồ của máy nhưng không bao giờ lùi: thấy một dấu mới hơn từ máy khác thì các dấu sau của máy
/// này đứng sau nó. Nhờ vậy một máy chạy chậm vài phút vẫn không làm mất lần sửa mới nhất của người dùng.
pub type Stamp = String;

/// Đồng hồ của máy khác chạy nhanh hơn chừng này thì không kéo đồng hồ của máy mình theo.
const MAX_DRIFT: Millis = 24 * 3_600_000;

/// Dấu của ô tạm: đứng trước mọi dấu thật, nên lần sửa nào cũng thắng nó.
const LOOSE: &str = "0";

/// "Ô `field` của bản ghi `id` thành `value`."
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub at: Stamp,
    pub kind: Kind,
    pub id: Id,
    pub field: String,
    pub value: Value,
    /// Giá trị trước đó trên máy đã sửa, để hoàn tác và xem lịch sử.
    #[serde(default)]
    pub prev: Value,
    /// Các thay đổi của cùng một thao tác có chung số này.
    #[serde(default)]
    pub batch: Id,
}

/// Điều một thao tác muốn ghi. Đưa trọn bản ghi; sổ cái tự tìm ra ô nào thật sự đổi.
#[derive(Clone, Debug, PartialEq)]
pub enum Write {
    Put(Box<Record>),
    Gone(Kind, Id),
}

impl Write {
    pub fn put(record: impl Into<Record>) -> Write {
        Write::Put(Box::new(record.into()))
    }
}

/// Bản ghi vừa đổi, gửi cho giao diện. `None` là bản ghi không còn nữa.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Touched {
    pub kind: Kind,
    pub id: Id,
    pub now: Option<Record>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Commit {
    pub batch: Id,
    pub changes: Vec<Change>,
    pub touched: Vec<Touched>,
}

#[derive(Clone, Debug, Default)]
struct Cells {
    fields: Fields,
    stamps: BTreeMap<String, Stamp>,
}

/// Bản ghi ở dạng để cất: các ô và dấu thời gian của từng ô.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stored {
    pub kind: Kind,
    pub id: Id,
    pub fields: Fields,
    pub stamps: BTreeMap<String, Stamp>,
}

impl Stored {
    /// Từng ô thành một thay đổi, giữ nguyên dấu thời gian, để gửi cho máy chưa có nó.
    pub fn changes(self) -> impl Iterator<Item = Change> {
        let Stored { kind, id, mut fields, stamps } = self;
        stamps.into_iter().filter_map(move |(field, at)| {
            let value = fields.remove(&field)?;
            Some(Change { at, kind, id: id.clone(), field, value, prev: Value::Null, batch: Id::new() })
        })
    }
}

#[derive(Clone, Debug)]
pub struct Ledger {
    device: String,
    last: (Millis, u32),
    cells: HashMap<(Kind, Id), Cells>,
    data: Data,
}

impl Ledger {
    /// `device` là tên ngắn, riêng cho mỗi máy, và không được chứa dấu `-`.
    pub fn new(device: impl Into<String>) -> Self {
        Self { device: device.into().replace('-', ""), last: (0, 0), cells: HashMap::new(), data: Data::default() }
    }

    pub fn data(&self) -> &Data {
        &self.data
    }

    pub fn device(&self) -> &str {
        &self.device
    }

    /// Nạp lại những gì đã cất.
    pub fn load(&mut self, stored: impl IntoIterator<Item = Stored>) {
        for s in stored {
            for stamp in s.stamps.values() {
                self.see(stamp, Millis::MAX);
            }
            self.data.set(s.kind, &s.id, &s.fields);
            self.cells.insert((s.kind, s.id), Cells { fields: s.fields, stamps: s.stamps });
        }
    }

    pub fn stored(&self, kind: Kind, id: &str) -> Option<Stored> {
        let c = self.cells.get(&(kind, id.to_owned()))?;
        Some(Stored { kind, id: id.to_owned(), fields: c.fields.clone(), stamps: c.stamps.clone() })
    }

    pub fn all_stored(&self) -> impl Iterator<Item = Stored> + '_ {
        self.cells.iter().map(|((kind, id), c)| Stored {
            kind: *kind,
            id: id.clone(),
            fields: c.fields.clone(),
            stamps: c.stamps.clone(),
        })
    }

    /// Mọi bản ghi và các ô của nó, kể cả bản ghi đã xóa.
    pub(crate) fn rows(&self) -> impl Iterator<Item = (Kind, &Id, &Fields)> {
        self.cells.iter().map(|((kind, id), c)| (*kind, id, &c.fields))
    }

    /// Một ô, kể cả của bản ghi đã xóa.
    pub(crate) fn cell(&self, kind: Kind, id: &str, field: &str) -> Option<&Value> {
        self.cells.get(&(kind, id.to_owned()))?.fields.get(field)
    }

    /// Ghi một thao tác của máy này.
    pub fn commit(&mut self, now: Millis, batch: Id, writes: Vec<Write>) -> Commit {
        let mut changes = Vec::new();
        for write in writes {
            let (kind, id, want) = match write {
                Write::Put(record) => (record.kind(), record.id().to_owned(), record.fields()),
                Write::Gone(kind, id) => {
                    let mut f = Fields::new();
                    f.insert("created".into(), Value::Null);
                    (kind, id, f)
                }
            };
            let blank = kind.blank();
            let had = self.cells.get(&(kind, id.clone())).map(|c| c.fields.clone()).unwrap_or_default();
            for (field, value) in want {
                let prev = had.get(&field).or_else(|| blank.get(&field)).cloned().unwrap_or(Value::Null);
                if prev != value {
                    let at = self.tick(now);
                    let change =
                        Change { at, kind, id: id.clone(), field, value, prev, batch: batch.clone() };
                    self.lay(&change);
                    changes.push(change);
                }
            }
        }
        self.settle(batch, changes)
    }

    /// Dựng lại `record` từ bản ghi `from`, một lần, trên mọi máy. Mỗi ô mang dấu của chính ô nó lấy nội dung, mà `source`
    /// nói là ô nào. Nhờ vậy máy nào làm cũng ra cùng một kết quả, và máy làm muộn không đè lên những gì đã sửa từ đó.
    pub fn derive(&mut self, batch: Id, record: Record, from: (Kind, &str), source: impl Fn(&str) -> &str) -> Commit {
        let stamps = self.cells.get(&(from.0, from.1.to_owned())).map(|c| c.stamps.clone()).unwrap_or_default();
        let (kind, id) = (record.kind(), record.id().to_owned());
        let had = self.cells.get(&(kind, id.clone())).map(|c| c.fields.clone()).unwrap_or_default();
        let blank = kind.blank();
        let mut changes = Vec::new();
        for (field, value) in record.fields() {
            let own = stamps.get(source(&field));
            if own.is_none() && blank.get(&field) == Some(&value) {
                continue;
            }
            let Some(stamp) = own.or(stamps.get("created")) else { continue };
            // Tên ô đứng sau để hai ô lấy từ cùng một chỗ vẫn có dấu riêng.
            let at = format!("{stamp}.{field}");
            let prev = had.get(&field).or_else(|| blank.get(&field)).cloned().unwrap_or(Value::Null);
            let change = Change { at, kind, id: id.clone(), field, value, prev, batch: batch.clone() };
            if self.lay(&change) {
                changes.push(change);
            }
        }
        self.settle(batch, changes)
    }

    /// Để một ô thành ô tạm: giá trị vẫn dùng, nhưng lần sửa nào từ máy khác cũng thắng nó, kể cả lần sửa cũ hơn. Trả về
    /// dấu mới để cất, hoặc `None` khi chưa có ô đó.
    pub fn loosen(&mut self, kind: Kind, id: &str, field: &str) -> Option<Stamp> {
        let stamp = self.cells.get_mut(&(kind, id.to_owned()))?.stamps.get_mut(field)?;
        *stamp = LOOSE.into();
        Some(stamp.clone())
    }

    /// Ô tạm thành ô thật, như vừa được đặt ở máy này. Trả về dấu mới để cất, hoặc `None` khi ô đó không phải ô tạm.
    pub fn firm(&mut self, now: Millis, kind: Kind, id: &str, field: &str) -> Option<Stamp> {
        if !self.is_loose(kind, id, field) {
            return None;
        }
        let at = self.tick(now);
        self.cells.get_mut(&(kind, id.to_owned()))?.stamps.insert(field.to_owned(), at.clone());
        Some(at)
    }

    /// Bỏ ô tạm, nên nó về giá trị mặc định. `None` khi ô đó không phải ô tạm.
    pub fn drop_loose(&mut self, kind: Kind, id: &str, field: &str) -> Option<Touched> {
        if !self.is_loose(kind, id, field) {
            return None;
        }
        let cell = self.cells.get_mut(&(kind, id.to_owned()))?;
        cell.stamps.remove(field);
        cell.fields.remove(field);
        self.data.set(kind, id, &cell.fields);
        Some(Touched { kind, id: id.to_owned(), now: self.data.get(kind, id) })
    }

    fn is_loose(&self, kind: Kind, id: &str, field: &str) -> bool {
        self.cells.get(&(kind, id.to_owned())).and_then(|c| c.stamps.get(field)).is_some_and(|at| at == LOOSE)
    }

    /// Nhận thay đổi từ máy khác. Chỉ trả về những thay đổi thật sự thắng.
    pub fn merge(&mut self, now: Millis, incoming: impl IntoIterator<Item = Change>) -> Commit {
        let mut won = Vec::new();
        for change in incoming {
            self.see(&change.at, now + MAX_DRIFT);
            if self.lay(&change) {
                won.push(change);
            }
        }
        self.settle(Id::new(), won)
    }

    /// Hoàn tác một thao tác: ô nào từ đó tới nay chưa ai sửa tiếp thì trở về giá trị cũ.
    pub fn undo(&mut self, now: Millis, batch: Id, done: &[Change]) -> Commit {
        // Một thao tác có thể sửa cùng một ô hai lần: giá trị cần trả về là của lần đầu, còn dấu phải khớp là lần cuối.
        let mut cells: BTreeMap<(Kind, &str, &str), (&Change, &Change)> = BTreeMap::new();
        for c in done {
            cells.entry((c.kind, &c.id, &c.field)).and_modify(|e| e.1 = c).or_insert((c, c));
        }
        let mut changes = Vec::new();
        for ((kind, id, field), (first, last)) in cells {
            let key = (kind, id.to_owned());
            if self.cells.get(&key).and_then(|c| c.stamps.get(field)) != Some(&last.at) {
                continue;
            }
            let back = Change {
                at: self.tick(now),
                kind,
                id: id.to_owned(),
                field: field.to_owned(),
                value: first.prev.clone(),
                prev: last.value.clone(),
                batch: batch.clone(),
            };
            self.lay(&back);
            changes.push(back);
        }
        self.settle(batch, changes)
    }

    fn settle(&mut self, batch: Id, changes: Vec<Change>) -> Commit {
        let mut touched: Vec<Touched> = Vec::new();
        for c in &changes {
            if touched.iter().any(|t| t.kind == c.kind && t.id == c.id) {
                continue;
            }
            let fields = &self.cells[&(c.kind, c.id.clone())].fields;
            self.data.set(c.kind, &c.id, fields);
            touched.push(Touched { kind: c.kind, id: c.id.clone(), now: self.data.get(c.kind, &c.id) });
        }
        Commit { batch, changes, touched }
    }

    /// Đặt giá trị vào ô nếu dấu của nó mới hơn dấu đang có.
    fn lay(&mut self, c: &Change) -> bool {
        let cell = self.cells.entry((c.kind, c.id.clone())).or_default();
        if cell.stamps.get(&c.field).is_some_and(|have| *have >= c.at) {
            return false;
        }
        cell.fields.insert(c.field.clone(), c.value.clone());
        cell.stamps.insert(c.field.clone(), c.at.clone());
        true
    }

    fn tick(&mut self, now: Millis) -> Stamp {
        self.last = if now > self.last.0 { (now, 0) } else { (self.last.0, self.last.1 + 1) };
        format!("{:013}-{:05}-{}", self.last.0, self.last.1, self.device)
    }

    fn see(&mut self, stamp: &str, limit: Millis) {
        let mut parts = stamp.splitn(3, '-');
        let ms = parts.next().and_then(|s| s.parse::<Millis>().ok());
        let n = parts.next().and_then(|s| s.parse::<u32>().ok());
        if let (Some(ms), Some(n)) = (ms, n)
            && ms <= limit
            && (ms, n) > self.last
        {
            self.last = (ms, n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Priority, Tag, Task};

    fn task(title: &str) -> Task {
        Task { id: "t".into(), created: Some(1), title: title.into(), ..Task::default() }
    }

    fn edit(l: &mut Ledger, now: Millis, f: impl FnOnce(&mut Task)) -> Commit {
        let mut t = l.data().tasks["t"].clone();
        f(&mut t);
        l.commit(now, format!("b{now}"), vec![Write::put(t)])
    }

    fn pair() -> (Ledger, Ledger) {
        let (mut pc, mut phone) = (Ledger::new("pc"), Ledger::new("phone"));
        let first = pc.commit(1_000, "b".into(), vec![Write::put(task("Gọi mẹ"))]);
        phone.merge(1_000, first.changes);
        (pc, phone)
    }

    #[test]
    fn only_fields_that_differ_are_written() {
        let mut l = Ledger::new("pc");
        let c = l.commit(5, "b".into(), vec![Write::put(task("Gọi mẹ"))]);
        let fields: Vec<_> = c.changes.iter().map(|c| c.field.as_str()).collect();
        assert_eq!(fields, ["created", "title"]);
        assert!(l.commit(6, "b2".into(), vec![Write::put(task("Gọi mẹ"))]).changes.is_empty());
    }

    #[test]
    fn two_devices_editing_different_fields_keep_both() {
        let (mut pc, mut phone) = pair();
        let a = edit(&mut pc, 2_000, |t| t.title = "Gọi cho mẹ".into());
        let b = edit(&mut phone, 2_001, |t| t.priority = Priority::High);
        pc.merge(3_000, b.changes);
        phone.merge(3_000, a.changes);
        assert_eq!(pc.data(), phone.data());
        assert_eq!(pc.data().tasks["t"].title, "Gọi cho mẹ");
        assert_eq!(pc.data().tasks["t"].priority, Priority::High);
    }

    #[test]
    fn on_the_same_field_the_later_edit_wins_in_any_order() {
        let (mut pc, mut phone) = pair();
        let a = edit(&mut pc, 2_000, |t| t.title = "A".into());
        let b = edit(&mut phone, 2_500, |t| t.title = "B".into());
        assert!(pc.merge(3_000, b.changes).touched.len() == 1);
        assert!(phone.merge(3_000, a.changes).touched.is_empty());
        assert_eq!(pc.data().tasks["t"].title, "B");
        assert_eq!(phone.data().tasks["t"].title, "B");
    }

    #[test]
    fn a_loose_field_keeps_its_value_but_loses_to_any_real_edit() {
        let (mut pc, mut phone) = pair();
        let old = edit(&mut pc, 2_000, |t| t.title = "Của PC".into());
        edit(&mut phone, 3_000, |t| t.title = "Của điện thoại".into());
        assert!(phone.loosen(Kind::Task, "t", "title").is_some());
        assert_eq!(phone.data().tasks["t"].title, "Của điện thoại");
        phone.merge(4_000, old.changes);
        assert_eq!(phone.data().tasks["t"].title, "Của PC");
        // Đã có giá trị thật thì không bỏ được nữa.
        assert!(phone.drop_loose(Kind::Task, "t", "title").is_none());

        phone.loosen(Kind::Task, "t", "title");
        assert!(phone.firm(5_000, Kind::Task, "t", "title").is_some_and(|at| at.contains("phone")));
        assert!(phone.drop_loose(Kind::Task, "t", "title").is_none());

        phone.loosen(Kind::Task, "t", "title");
        let gone = phone.drop_loose(Kind::Task, "t", "title").unwrap();
        assert_eq!(phone.data().tasks["t"].title, "");
        assert_eq!(gone.now, phone.data().get(Kind::Task, "t"));
    }

    #[test]
    fn a_slow_clock_still_writes_after_what_it_has_seen() {
        let (mut pc, mut phone) = pair();
        let a = edit(&mut pc, 100_000, |t| t.title = "PC".into());
        phone.merge(5_000, a.changes);
        let b = edit(&mut phone, 5_001, |t| t.title = "Điện thoại, sửa sau".into());
        pc.merge(100_001, b.changes);
        assert_eq!(pc.data().tasks["t"].title, "Điện thoại, sửa sau");
    }

    #[test]
    fn undo_restores_only_what_nobody_touched_since() {
        let (mut pc, mut phone) = pair();
        let c = edit(&mut pc, 2_000, |t| {
            t.title = "Mới".into();
            t.priority = Priority::High;
        });
        phone.merge(2_001, c.changes.clone());
        let other = edit(&mut phone, 2_500, |t| t.title = "Tên từ điện thoại".into());
        pc.merge(2_600, other.changes);
        pc.undo(3_000, "u".into(), &c.changes);
        assert_eq!(pc.data().tasks["t"].priority, Priority::None);
        assert_eq!(pc.data().tasks["t"].title, "Tên từ điện thoại");
    }

    #[test]
    fn undoing_a_new_record_removes_it_and_undoing_that_brings_it_back() {
        let mut l = Ledger::new("pc");
        let made = l.commit(1, "b".into(), vec![Write::put(task("Gọi mẹ"))]);
        let undone = l.undo(2, "u".into(), &made.changes);
        assert!(l.data().tasks.is_empty());
        assert_eq!(undone.touched[0].now, None);
        l.undo(3, "r".into(), &undone.changes);
        assert_eq!(l.data().tasks["t"].title, "Gọi mẹ");
    }

    #[test]
    fn a_record_made_again_with_the_same_id_keeps_nothing_old() {
        let mut l = Ledger::new("pc");
        let g = |name: &str, icon: &str| Tag { id: "g".into(), created: Some(1), name: name.into(), icon: icon.into(), ..Tag::default() };
        l.commit(1, "a".into(), vec![Write::put(g("Cũ", "house"))]);
        l.commit(2, "b".into(), vec![Write::Gone(Kind::Tag, "g".into())]);
        l.commit(3, "c".into(), vec![Write::put(g("Mới", ""))]);
        assert_eq!(l.data().tags["g"].icon, "");
    }

    #[test]
    fn a_record_built_from_another_is_the_same_on_every_device() {
        let (mut pc, mut phone) = pair();
        let build = |l: &mut Ledger| {
            let t = l.data().tasks["t"].clone();
            let tag = Tag { id: "g".into(), created: t.created, name: t.title, ..Tag::default() };
            l.derive("b".into(), tag.into(), (Kind::Task, "t"), |field| if field == "name" { "title" } else { field })
        };
        let first = build(&mut pc);
        let kept = pc.commit(2_000, "s".into(), vec![Write::put(Tag { icon: "house".into(), ..pc.data().tags["g"].clone() })]);
        assert_eq!(build(&mut phone).changes, first.changes);
        // Máy kia làm rồi thì làm lại không đổi gì.
        assert!(build(&mut pc).changes.is_empty());
        assert!(phone.merge(2_000, first.changes).changes.is_empty());
        phone.merge(2_000, kept.changes);
        assert_eq!(pc.data().tags, phone.data().tags);
        // Mỗi ô một dấu riêng, vì hàng chờ gửi nhận ra từng thay đổi bằng dấu của nó.
        let stamps = pc.stored(Kind::Tag, "g").unwrap().stamps;
        assert_eq!(stamps.values().collect::<std::collections::BTreeSet<_>>().len(), stamps.len());
    }

    #[test]
    fn loading_what_was_stored_gives_the_same_data() {
        let (mut pc, _) = pair();
        edit(&mut pc, 2_000, |t| t.title = "Sửa".into());
        let mut again = Ledger::new("pc");
        again.load(pc.all_stored().collect::<Vec<_>>());
        assert_eq!(again.data(), pc.data());
        let c = edit(&mut again, 1, |t| t.title = "Sau khi mở lại".into());
        assert!(c.changes[0].at > pc.stored(Kind::Task, "t").unwrap().stamps["title"]);
    }
}
