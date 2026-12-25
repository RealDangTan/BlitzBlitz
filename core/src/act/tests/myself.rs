//! Đưa MYSELF.md vào Main rồi xuất ra lại. Cách đọc từng dòng thì thử ở `myself.rs`.

use super::*;
use crate::blocks;
use crate::myself::{self, exports, read, write};

const FILE: &str = "# Đan\nVẽ giao diện\n- Email: ban@example.com\n\n## Kinh nghiệm\n### Designer, Quán Gió\n6/2026 tới nay\n- Vẽ luồng giữ chỗ\n\n\
## Kỹ năng\n- Design: Figma, Icon\n\n## Sở thích\n- Chụp ảnh\n- Trồng cây\n";

impl App {
    fn take_in(&mut self, md: &str) -> Commit {
        let action = myself::take(self.data(), &read(md));
        self.go(action).0
    }

    fn titles(&self) -> Vec<String> {
        blocks::slots(self.data()).into_iter().filter(|s| !blocks::is_auto(&s.block.id)).map(|s| s.title).collect()
    }

    fn all_out(&self) -> String {
        write(self.data(), &exports(self.data()).into_iter().map(|s| s.block.id).collect::<Vec<_>>())
    }
}

#[test]
fn a_file_goes_in_and_comes_out_the_same() {
    let mut a = app();
    a.take_in(FILE);
    assert_eq!((a.data().me().name.as_str(), a.data().front().links.len()), ("Đan", 1));
    assert_eq!(a.titles(), ["Kinh nghiệm", "Kỹ năng", "Sở thích"]);
    assert_eq!(a.all_out(), FILE);
}

#[test]
fn a_second_file_replaces_only_the_blocks_it_names() {
    let mut a = app();
    a.take_in(FILE);
    let ids: Vec<Id> = blocks::slots(a.data()).into_iter().map(|s| s.block.id).collect();
    let hobbies: Vec<Id> = a.data().hobbies.keys().cloned().collect();
    let next = "## Kỹ năng\n- Code: Rust\n## Sở thích\n- Trồng cây\n- Chụp ảnh\n## Giải thưởng\n- Giải nhì một cuộc thi thiết kế\n";
    let seen = myself::preview(a.data(), &read(next));
    assert_eq!(seen.parts.iter().map(|(p, old)| (p.title.as_str(), *old)).collect::<Vec<_>>(), [("Kỹ năng", true), ("Sở thích", true), ("Giải thưởng", false)]);
    assert_eq!(seen.kept, ["Kinh nghiệm"]);

    let before = a.data().clone();
    let commit = a.take_in(next);
    assert_eq!(a.data().me().name, "Đan", "file không viết tên thì tên giữ nguyên");
    assert_eq!(a.titles(), ["Kinh nghiệm", "Kỹ năng", "Sở thích", "Giải thưởng"]);
    assert!(ids.iter().all(|id| blocks::find(a.data(), id).is_some()));
    assert_eq!(a.data().hobbies.keys().cloned().collect::<Vec<_>>(), hobbies, "sở thích trùng tên vẫn là bản ghi cũ, còn nối với habit");
    // Khối thẻ chỉ còn nhóm một món thì vẫn là khối thẻ.
    assert!(a.data().blocks.values().any(|b| b.title == "Kỹ năng" && b.kind == BlockKind::Chips));
    a.undo(&commit);
    assert_eq!(a.data(), &before);
}

#[test]
fn a_block_waiting_in_the_tray_comes_back_when_the_file_has_it() {
    let mut a = app();
    a.take_in(FILE);
    a.go(Action::Main(MainEdit::Lay { ids: vec![] }));
    a.take_in("## Kỹ năng\n- Code: Rust\n");
    let shown: Vec<String> = blocks::slots(a.data()).into_iter().filter(|s| !s.block.hidden).map(|s| s.title).collect();
    assert_eq!(shown, ["Kỹ năng"]);
}

#[test]
fn results_for_the_cv_go_out_but_never_come_back_in() {
    let mut a = app();
    a.take_in(FILE);
    let results = [("Quán làm thật", true), ("Chỉ để nhớ", false)];
    a.go(Action::Save(results.map(|(text, cv)| Outcome { text: text.into(), cv, ..Outcome::default() }.into()).to_vec()));
    let out = a.all_out();
    assert!(out.contains("## Kết quả nổi bật\n- Quán làm thật\n") && !out.contains("Chỉ để nhớ"));
    assert_eq!(read(&out).parts.len(), 3);
    let one: Vec<Id> = exports(a.data()).into_iter().filter(|s| s.title == "Kỹ năng").map(|s| s.block.id).collect();
    assert!(!write(a.data(), &one).contains("Kinh nghiệm"));
}
