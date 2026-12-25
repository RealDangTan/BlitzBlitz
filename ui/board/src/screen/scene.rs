//! Các món của board đang mở. Món không đổi thì giữ nguyên bản cũ, nhờ vậy màn hình chỉ vẽ lại món vừa đổi.

use crate::prelude::*;
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::Arc;

/// Một món dùng chung giữa nhiều nơi mà không chép lại.
#[derive(Clone, Debug)]
pub struct One(Arc<Thing>);

impl PartialEq for One {
    fn eq(&self, other: &One) -> bool {
        self.same(other) || self.0 == other.0
    }
}

impl Deref for One {
    type Target = Thing;
    fn deref(&self) -> &Thing {
        &self.0
    }
}

impl From<Thing> for One {
    fn from(t: Thing) -> One {
        One(Arc::new(t))
    }
}

impl One {
    /// Đúng là một bản, không chỉ giống nhau.
    pub fn same(&self, other: &One) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// Mọi món của một board, từ dưới lên trên.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    list: Vec<One>,
    at: HashMap<Id, usize>,
}

impl Scene {
    pub fn read(d: &Data, board: &str, old: Option<&Scene>) -> Scene {
        let list: Vec<One> = d.items_of(board).into_iter().filter_map(|i| Thing::read(d, i)).map(|t| keep(t, old)).collect();
        let at = list.iter().enumerate().map(|(i, t)| (t.id.clone(), i)).collect();
        Scene { list, at }
    }

    pub fn get(&self, id: &str) -> Option<&One> {
        self.at.get(id).map(|i| &self.list[*i])
    }

    /// Thu khung của các ảnh cũ về đúng tỉ lệ thật (`real`, theo nguồn ảnh). Chỉ đổi trên màn hình, không đụng bản ghi.
    pub fn reframed(mut self, real: &HashMap<String, (f64, f64)>, old: Option<&Scene>) -> Scene {
        for t in self.list.iter_mut().filter(|t| !real.is_empty() && t.is_blind()) {
            let Some(size) = real.get(&t.art()) else { continue };
            let mut now = Thing::clone(t);
            now.reframe(*size);
            *t = keep(now, old);
        }
        self
    }

    /// Các món đang thấy: món của board, chồng thêm bản tạm.
    pub fn with(&self, shadow: &HashMap<Id, Option<One>>, board: &str) -> Vec<One> {
        if shadow.is_empty() {
            return self.list.clone();
        }
        let kept = self.list.iter().filter_map(|t| match shadow.get(&t.id) {
            Some(now) => now.clone(),
            None => Some(t.clone()),
        });
        let new = shadow.iter().filter(|(id, _)| !self.at.contains_key(*id)).filter_map(|(_, t)| t.clone());
        let mut all: Vec<One> = kept.chain(new.filter(|t| t.board == board)).collect();
        all.sort_by(|a, b| a.z.total_cmp(&b.z));
        all
    }
}

/// Món không đổi so với lần trước thì dùng lại bản cũ.
fn keep(t: Thing, old: Option<&Scene>) -> One {
    match old.and_then(|o| o.get(&t.id)) {
        Some(had) if **had == t => had.clone(),
        _ => One::from(t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, z: f64) -> BoardItem {
        BoardItem { id: id.into(), created: Some(1), board: "b".into(), z, ..BoardItem::default() }
    }

    fn data(items: &[BoardItem]) -> Data {
        let mut d = Data::default();
        items.iter().for_each(|i| d.put(i.clone().into()));
        d
    }

    fn ids(list: &[One]) -> Vec<&str> {
        list.iter().map(|t| t.id.as_str()).collect()
    }

    #[test]
    fn untouched_items_keep_their_copy() {
        let old = Scene::read(&data(&[item("a", 0.0), item("b", 1.0)]), "b", None);
        let new = Scene::read(&data(&[item("a", 0.0), BoardItem { x: 9.0, ..item("b", 1.0) }]), "b", Some(&old));
        assert!(new.get("a").unwrap().same(old.get("a").unwrap()));
        assert!(!new.get("b").unwrap().same(old.get("b").unwrap()));
    }

    #[test]
    fn an_old_picture_fits_its_frame_once_its_size_is_known() {
        let pic = |id: &str| BoardItem { kind: ItemKind::Image, media: Some(id.into()), w: 220.0, h: 156.0, ..item(id, 0.0) };
        let d = data(&[pic("a"), pic("b")]);
        let real = HashMap::from([("media:a".to_owned(), (900.0, 1200.0))]);
        let read = |old: Option<&Scene>| Scene::read(&d, "b", old).reframed(&real, old);
        let first = read(None);
        let size = |id: &str| first.get(id).unwrap().size();
        assert_eq!((size("a"), size("b")), ((117.0, 156.0), (220.0, 156.0)));
        assert!(read(Some(&first)).get("a").unwrap().same(first.get("a").unwrap()));
    }

    #[test]
    fn a_shadow_replaces_hides_and_adds() {
        let base = Scene::read(&data(&[item("a", 0.0), item("b", 1.0), item("c", 2.0)]), "b", None);
        let one = |i: BoardItem| Some(One::from(Thing { item: i, task: None }));
        let shadow = HashMap::from([
            ("a".to_owned(), one(item("a", 5.0))),
            ("b".to_owned(), None),
            ("new".to_owned(), one(item("new", 3.0))),
            ("elsewhere".to_owned(), one(BoardItem { board: "khác".into(), ..item("elsewhere", 9.0) })),
        ]);
        assert_eq!(ids(&base.with(&shadow, "b")), ["c", "new", "a"]);
    }

    #[test]
    fn the_card_of_a_deleted_task_is_not_shown() {
        let mut d = data(&[]);
        d.put(Task { id: "t".into(), created: Some(1), ..Task::default() }.into());
        d.put(BoardItem { kind: ItemKind::Task, task: Some("t".into()), ..item("the", 0.0) }.into());
        assert!(Scene::read(&d, "b", None).get("the").is_some());
        d.put(Task { id: "t".into(), created: Some(1), trashed: Some(2), ..Task::default() }.into());
        assert!(Scene::read(&d, "b", None).get("the").is_none());
    }
}
