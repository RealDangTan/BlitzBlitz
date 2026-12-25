//! Mẫu board (**Preset**): persona, customer journey, roadmap và những thứ tương tự, đặt lên board là dùng được ngay.
//!
//! Mỗi mẫu là một file JSON trong thư mục này. Thêm một mẫu: viết file, ghi tên file vào `FILES`, thêm bản dịch vào
//! `core/src/en.tsv`. Cách viết file ở `layout.rs`; các bài test ở cuối file này soát mọi mẫu.

mod layout;

use crate::geo::Rect;
use crate::thing::Thing;
use blitz_core::fmt::fold;
use blitz_core::model::{BoardItem, ItemKind};
use blitz_core::{Id, vi};
use layout::{Node, SOFT, Sheet, Words};
use serde::Deserialize;
use std::sync::OnceLock;

macro_rules! files {
    ($($id:literal),+ $(,)?) => { &[$(($id, include_str!(concat!($id, ".json")))),+] };
}

/// Mọi mẫu, theo thứ tự hiện ra trong nhóm của nó.
const FILES: &[(&str, &str)] = files![
    "persona",
    "empathy-map",
    "customer-journey",
    "service-blueprint",
    "user-interview",
    "mind-map",
    "how-might-we",
    "five-whys",
    "fishbone",
    "impact-effort",
    "opportunity-tree",
    "business-model",
    "lean-canvas",
    "value-proposition",
    "swot",
    "competitors",
    "project-brief",
    "okr",
    "roadmap",
    "weekly-plan",
    "story-map",
    "meeting-notes",
    "sailboat",
    "start-stop-continue",
    "year-review",
    "mood-board",
    "user-flow",
    "sitemap",
    "wireframe",
    "storyboard",
    "case-study",
];

/// Những mẫu hiện ra trước tiên. Board trống mời ba hoặc bốn mẫu đầu, tùy chỗ.
const OFTEN: [&str; 9] = ["persona", "mind-map", "weekly-plan", "customer-journey", "user-flow", "impact-effort", "lean-canvas", "sailboat", "case-study"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    User,
    Ideas,
    Strategy,
    Plan,
    Review,
    Design,
}

impl Group {
    /// Tên trên màn hình, icon và màu của từng nhóm.
    pub const ALL: [(Group, &'static str, &'static str, &'static str); 6] = [
        (Group::User, vi!("Hiểu người dùng"), "heart-handshake", "pink"),
        (Group::Ideas, vi!("Nảy ý, gỡ rối"), "lightbulb", "yellow"),
        (Group::Strategy, vi!("Chiến lược"), "map", "grape"),
        (Group::Plan, vi!("Lập kế hoạch"), "list-checks", "sky"),
        (Group::Review, vi!("Họp và nhìn lại"), "message-circle", "coral"),
        (Group::Design, vi!("Thiết kế"), "palette", "mint"),
    ];

    pub fn hue(self) -> &'static str {
        Group::ALL.iter().find(|(g, ..)| *g == self).map_or("sky", |x| x.3)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub id: &'static str,
    pub name: String,
    pub hint: String,
    pub group: Group,
    /// Tên khác mà người dùng có thể gõ để tìm.
    also: String,
    /// Mọi món của mẫu, góc trên trái ở (0, 0). Hai món đầu là tên mẫu và cách dùng.
    pub items: Vec<Thing>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    name: Words,
    hint: Words,
    group: Group,
    #[serde(default)]
    also: String,
    guide: Words,
    body: Vec<Node>,
    /// Mỗi danh sách là một chuỗi mũi tên, đi lần lượt qua các món có `id` này.
    #[serde(default)]
    links: Vec<Vec<Id>>,
    /// Kiểu đường của các mũi tên: `curve`, `straight`, `elbow`.
    #[serde(default)]
    wire: String,
}

impl Preset {
    fn read(id: &'static str, json: &str) -> serde_json::Result<Preset> {
        let f: File = serde_json::from_str(json)?;
        let words = |text: &Words, size: f64, w: f64, ink: &str| Node::Text { text: text.clone(), size, w, hand: false, ink: ink.into() };
        let head = Node::Col { of: vec![words(&f.name, 34.0, 800.0, ""), words(&f.guide, 18.0, 800.0, SOFT)], gap: 8.0, mid: false, w: 0.0 };
        let all = Node::Col { of: [head].into_iter().chain(f.body).collect(), gap: 30.0, mid: false, w: 0.0 };
        let ((w, h), mut on) = (all.size(), Sheet::default());
        all.place(Rect { x: 0.0, y: 0.0, w, h }, &mut on);
        for pair in f.links.iter().flat_map(|chain| chain.windows(2)) {
            on.put("", BoardItem { kind: ItemKind::Arrow, from: Some(pair[0].clone()), to: Some(pair[1].clone()), look: f.wire.clone(), ..BoardItem::default() });
        }
        Ok(Preset { id, name: f.name.to_string(), hint: f.hint.to_string(), group: f.group, also: f.also, items: on.items })
    }

    /// Phần để vẽ hình nhỏ: bỏ tên và cách dùng, để thân mẫu to hơn.
    pub fn face(&self) -> Vec<Thing> {
        self.items.iter().skip(2).cloned().collect()
    }

    fn says(&self, q: &str) -> bool {
        [&self.name, &self.hint, &self.also].into_iter().any(|s| fold(s).contains(q))
    }
}

/// Mọi mẫu. Đọc một lần, vì đổi ngôn ngữ thì cả trang tải lại.
pub fn all() -> &'static [Preset] {
    static ALL: OnceLock<Vec<Preset>> = OnceLock::new();
    ALL.get_or_init(|| FILES.iter().filter_map(|(id, json)| Preset::read(id, json).ok()).collect())
}

/// Những mẫu hay dùng, theo thứ tự nên mời.
pub fn often() -> Vec<&'static Preset> {
    OFTEN.iter().filter_map(|id| all().iter().find(|p| p.id == *id)).collect()
}

/// Mẫu khớp với ô tìm. Chưa gõ gì thì là các mẫu của nhóm, `None` là những mẫu hay dùng.
pub fn find(q: &str, group: Option<Group>) -> Vec<&'static Preset> {
    let q = fold(q.trim());
    match group {
        _ if !q.is_empty() => all().iter().filter(|p| p.says(&q)).collect(),
        Some(g) => all().iter().filter(|p| p.group == g).collect(),
        None => often(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::thing::What;
    use crate::wire::{Side, wire_of};
    use std::collections::HashSet;

    fn each(f: impl Fn(&Preset)) {
        assert!(!all().is_empty());
        all().iter().for_each(f);
    }

    #[test]
    fn every_file_can_be_read() {
        for (id, json) in FILES {
            if let Err(e) = Preset::read(id, json) {
                panic!("{id}.json: {e}");
            }
        }
        assert_eq!(often().len(), OFTEN.len());
        assert!(Group::ALL.iter().all(|(g, ..)| !find("", Some(*g)).is_empty()));
    }

    #[test]
    fn arrows_and_frames_point_at_items_of_the_same_preset() {
        each(|p| {
            let ids: HashSet<&Id> = p.items.iter().map(|t| &t.id).collect();
            assert_eq!(ids.len(), p.items.len(), "{}: trùng id", p.id);
            for t in &p.items {
                let ends = [&t.from, &t.to, &t.frame];
                assert!(ends.into_iter().flatten().all(|id| ids.contains(id)), "{}: {:?} trỏ vào chỗ không có", p.id, t.item);
            }
        });
    }

    #[test]
    fn nothing_covers_anything_else() {
        each(|p| {
            // Nét bút là hình vẽ nền và đường kẻ, nên được nằm dưới món khác.
            let solid: Vec<&Thing> = p.items.iter().filter(|t| !matches!(t.what(), What::Link | What::Path | What::Frame)).collect();
            for (i, a) in solid.iter().enumerate() {
                for b in &solid[i + 1..] {
                    assert!(!a.rect().touches(&b.rect()), "{}: “{}” đè lên “{}”", p.id, a.text, b.text);
                }
            }
            let frames: Vec<&Thing> = p.items.iter().filter(|t| t.what() == What::Frame).collect();
            for (i, a) in frames.iter().enumerate() {
                assert!(frames[i + 1..].iter().all(|b| !a.rect().touches(&b.rect())), "{}: khung “{}” đè lên khung khác", p.id, a.text);
            }
        });
    }

    #[test]
    fn what_is_in_a_frame_stays_inside_it() {
        each(|p| {
            for t in p.items.iter().filter(|t| !t.is_link() && t.what() != What::Path) {
                let Some(f) = t.frame.as_ref().and_then(|f| p.items.iter().find(|t| t.id == *f)) else { continue };
                let (r, o) = (t.rect(), f.rect());
                assert!(r.x >= o.x && r.y >= o.y && r.r() <= o.r() && r.b() <= o.b(), "{}: “{}” tràn khỏi khung “{}”", p.id, t.text, f.text);
            }
        });
    }

    #[test]
    fn elbow_arrows_enter_a_frame_from_above() {
        // Vào từ cạnh bên thì đường đi cắt ngang tên của khung bên cạnh.
        each(|p| {
            let get = |id: &str| p.items.iter().find(|t| t.id == id);
            let to_frame = |t: &&Thing| t.is_link() && t.look == "elbow" && t.to.as_deref().and_then(get).is_some_and(|f| f.what() == What::Frame);
            for t in p.items.iter().filter(to_frame) {
                assert_eq!(wire_of(t, &get).map(|w| w.sides), Some((Side::Bottom, Side::Top)), "{}: mũi tên tới {:?}", p.id, t.to);
            }
        });
    }

    #[test]
    fn search_ignores_accents_and_knows_other_names() {
        let ids = |q: &str| find(q, None).iter().map(|p| p.id).collect::<Vec<_>>();
        assert!(ids("hanh trinh khach hang").contains(&"customer-journey"));
        assert!(ids("PERSONA").contains(&"persona"));
        assert!(ids("không có mẫu nào tên thế này").is_empty());
        assert_eq!(ids("  ").len(), OFTEN.len());
    }
}
