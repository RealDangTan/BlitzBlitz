use super::*;
use crate::blocks::{self, HOBBIES, LEVEL, PROJECTS, RESULTS};

impl App {
    fn main(&mut self, what: MainEdit) -> (Commit, Reply) {
        self.go(Action::Main(what))
    }

    fn block(&mut self, title: &str, kind: BlockKind) -> Id {
        self.tiles("", title, kind, &[])
    }

    fn tiles(&mut self, id: &str, title: &str, kind: BlockKind, names: &[(&str, &str)]) -> Id {
        let old = blocks::find(self.data(), id).unwrap_or_default();
        let tile = |(id, name): &(&str, &str)| Tile { hobby: Some((*id).to_owned()).filter(|x| !x.is_empty()), name: (*name).into(), habit: None };
        let write = MainEdit::Write { block: Block { title: title.into(), kind, ..old }, tiles: names.iter().map(tile).collect() };
        let made = self.main(write).1.made;
        made.first().filter(|_| id.is_empty()).cloned().unwrap_or(id.into())
    }

    /// Tên các khối đang hiện, theo thứ tự.
    fn page(&self) -> Vec<String> {
        blocks::slots(self.data()).into_iter().filter(|s| !s.block.hidden).map(|s| s.title).collect()
    }

    fn ids(&self) -> Vec<Id> {
        blocks::slots(self.data()).into_iter().filter(|s| !s.block.hidden).map(|s| s.block.id).collect()
    }

    fn hobbies(&self, block: &str) -> Vec<(String, Id)> {
        blocks::hobbies_in(self.data(), block).into_iter().map(|h| (h.name.clone(), h.id.clone())).collect()
    }

    fn result(&mut self, text: &str, day: u32) -> Id {
        self.go(Action::Save(vec![Outcome { text: text.into(), day: Some(d(day)), ..Outcome::default() }.into()])).1.made[0].clone()
    }

    fn on_main(&self) -> Vec<&str> {
        blocks::on_main(self.data()).into_iter().map(|o| o.text.as_str()).collect()
    }
}

#[test]
fn a_new_page_has_the_blocks_the_app_fills_in() {
    let mut a = app();
    assert_eq!(a.page(), ["Level", "Kết quả nổi bật", "Project"]);
    assert!(a.data().blocks.is_empty(), "chưa ai đụng tới thì chưa có bản ghi nào");
    a.block("Học vấn", BlockKind::Stops);
    a.block("Giải thưởng", BlockKind::Text);
    a.block(" Kinh nghiệm ", BlockKind::Stops);
    assert_eq!(a.page(), ["Level", "Kinh nghiệm", "Kết quả nổi bật", "Học vấn", "Project", "Giải thưởng"]);
    let looks: Vec<_> = blocks::slots(a.data()).into_iter().map(|s| (s.icon, s.span)).collect();
    assert_eq!(looks[1], ("briefcase", 2));
    assert_eq!(looks[5], ("text-align-start", 1));
}

#[test]
fn blocks_stand_where_they_are_put_and_new_ones_go_last() {
    let mut a = app();
    let work = a.block("Kinh nghiệm", BlockKind::Stops);
    a.main(MainEdit::Lay { ids: vec![PROJECTS.into(), work.clone(), LEVEL.into()] });
    assert_eq!(a.page(), ["Project", "Kinh nghiệm", "Level"]);
    a.block("Giới thiệu", BlockKind::Text);
    assert_eq!(a.page(), ["Project", "Kinh nghiệm", "Level", "Giới thiệu"]);
    // Lấy "Kết quả nổi bật" từ khay ra đặt lên đầu.
    let ids = [RESULTS.into()].into_iter().chain(a.ids()).collect();
    a.main(MainEdit::Lay { ids });
    assert_eq!(a.page()[..2], ["Kết quả nổi bật", "Project"]);
    a.main(MainEdit::Size { id: work, span: 9 });
    assert_eq!(blocks::slots(a.data())[2].span, 3);
    let (reset, _) = a.main(MainEdit::Reset);
    assert_eq!(a.page(), ["Giới thiệu", "Level", "Kinh nghiệm", "Kết quả nổi bật", "Project"]);
    a.undo(&reset);
    assert_eq!(a.page()[..2], ["Kết quả nổi bật", "Project"]);
}

#[test]
fn putting_one_block_away_leaves_the_rest_in_the_usual_order() {
    let mut a = app();
    a.main(MainEdit::Lay { ids: vec![RESULTS.into(), PROJECTS.into()] });
    assert_eq!(a.data().blocks.keys().collect::<Vec<_>>(), [LEVEL]);
    a.block("Giới thiệu", BlockKind::Text);
    assert_eq!(a.page(), ["Giới thiệu", "Kết quả nổi bật", "Project"]);
}

#[test]
fn a_block_needs_a_name_and_drops_only_empty_rows() {
    let mut a = app();
    let blank = MainEdit::Write { block: Block::default(), tiles: vec![] };
    assert_eq!(a.try_go(Action::Main(blank)).unwrap_err(), Refused::NoName);
    let pair = |name: &str, text: &str| Pair { name: name.into(), text: text.into() };
    let stops = vec![
        Stop { title: " Vẽ app ".into(), text: " - Vẽ lại luồng giữ chỗ\n\n**30 giây** là xong ".into(), ..Stop::default() },
        Stop { place: " ".into(), text: " - \n".into(), ..Stop::default() },
        Stop { text: "Dọn kho ảnh".into(), ..Stop::default() },
        Stop { when: "2024".into(), ..Stop::default() },
    ];
    let pairs = vec![pair(" Design ", " Figma, Icon "), pair(" ", ""), pair(" ", "Rust"), pair("Khác", "")];
    let block = Block { title: "Đã làm".into(), kind: BlockKind::Stops, stops, pairs, ..Block::default() };
    let id = a.main(MainEdit::Write { block, tiles: vec![] }).1.made[0].clone();
    let b = &a.data().blocks[&id];
    let kept = [
        Stop { title: "Vẽ app".into(), text: "Vẽ lại luồng giữ chỗ\n**30 giây** là xong".into(), ..Stop::default() },
        Stop { text: "Dọn kho ảnh".into(), ..Stop::default() },
        Stop { when: "2024".into(), ..Stop::default() },
    ];
    assert_eq!(b.stops, kept, "mốc chưa ghi vị trí vẫn còn");
    assert_eq!(b.pairs, [pair("Design", "Figma, Icon"), pair("", "Rust"), pair("Khác", "")], "thẻ chưa có tên nhóm vẫn còn");
}

#[test]
fn a_tile_without_a_name_takes_the_name_of_its_habit() {
    let mut a = app();
    let habit = a.go(Action::Save(vec![Habit { name: "Đi bộ".into(), ..Habit::default() }.into()])).1.made[0].clone();
    let block = blocks::find(a.data(), HOBBIES).unwrap();
    let tiles = vec![Tile { habit: Some(habit.clone()), ..Tile::default() }, Tile::default()];
    a.main(MainEdit::Write { block: Block { title: "Sở thích".into(), ..block }, tiles });
    let all: Vec<_> = blocks::hobbies_in(a.data(), HOBBIES).into_iter().map(|h| (h.name.clone(), h.habit.clone())).collect();
    assert_eq!(all, [("Đi bộ".to_owned(), Some(habit))]);
}

#[test]
fn hobbies_from_before_blocks_show_up_in_their_own_block() {
    let mut a = app();
    let old = a.go(Action::Save(vec![Hobby { name: "Chụp ảnh".into(), icon: "star".into(), ..Hobby::default() }.into()])).1.made[0].clone();
    assert!(a.page().contains(&"Sở thích".to_owned()));
    // Đổi tên thì đoán lại icon, ô không còn trong dãy thì bỏ.
    a.tiles(HOBBIES, "Sở thích", BlockKind::Tiles, &[("", "Đọc sách"), (&old, "Chụp ảnh")]);
    assert_eq!(a.hobbies(HOBBIES).iter().map(|h| h.0.as_str()).collect::<Vec<_>>(), ["Đọc sách", "Chụp ảnh"]);
    assert_eq!((a.data().hobbies[&old].icon.as_str(), &a.data().hobbies[&old].block), ("star", &None));
    a.tiles(HOBBIES, "Thú vui", BlockKind::Tiles, &[(&old, "Trồng cây")]);
    assert_eq!((a.data().hobbies.len(), a.data().hobbies[&old].icon.as_str()), (1, "leaf"));
    assert!(a.page().contains(&"Thú vui".to_owned()));
}

#[test]
fn a_second_block_of_tiles_has_its_own() {
    let mut a = app();
    a.tiles(HOBBIES, "Sở thích", BlockKind::Tiles, &[("", "Đi bộ")]);
    let food = a.tiles("", "Món ruột", BlockKind::Tiles, &[("", "Phở")]);
    assert_eq!((a.hobbies(HOBBIES).len(), a.hobbies(&food)[0].0.as_str()), (1, "Phở"));
}

#[test]
fn a_block_goes_through_the_bin_with_its_tiles() {
    let mut a = app();
    a.go(Action::Save(vec![Hobby { name: "Đi bộ".into(), ..Hobby::default() }.into()]));
    a.go(Action::Trash { kind: Kind::Block, id: HOBBIES.into() });
    assert!(!a.page().contains(&"Sở thích".to_owned()) && a.data().hobbies.len() == 1);
    a.go(Action::Restore { kind: Kind::Block, id: HOBBIES.into() });
    assert!(a.page().contains(&"Sở thích".to_owned()));
    a.go(Action::Trash { kind: Kind::Block, id: HOBBIES.into() });
    let late = a.go(Action::Save(vec![Hobby { name: "Bơi".into(), ..Hobby::default() }.into()])).1.made[0].clone();
    a.go(Action::EmptyTrash);
    assert_eq!(a.hobbies(HOBBIES), [("Bơi".to_owned(), late)], "ô thêm sau lúc xóa thì không mất theo");
}

#[test]
fn a_hobby_can_be_tied_to_a_habit_or_become_one() {
    let mut a = app();
    let id = a.go(Action::Save(vec![Hobby { name: "Vẽ tay".into(), icon: "brush".into(), hue: Hue::Grape, ..Hobby::default() }.into()])).1.made[0].clone();
    let (made, reply) = a.main(MainEdit::Tie { hobby: id.clone(), habit: None });
    let habit = reply.made[0].clone();
    assert_eq!((a.data().habits[&habit].name.as_str(), a.data().habits[&habit].icon.as_str()), ("Vẽ tay", "brush"));
    a.go(Action::Press { habit: habit.clone(), amount: Amount::default(), on: None });
    a.go(Action::Press { habit: habit.clone(), amount: Amount::default(), on: Some(d(24)) });
    a.go(Action::Press { habit: habit.clone(), amount: Amount::default(), on: Day::from_ymd_opt(2026, 11, 30) });
    let days = |a: &App| blocks::tie(a.data(), &a.data().hobbies[&id], d(25)).map(|(h, days)| (h.name.clone(), days));
    assert_eq!(days(&a), Some(("Vẽ tay".into(), 2)), "chỉ đếm ngày trong tháng này");
    a.go(Action::Trash { kind: Kind::Habit, id: habit });
    assert_eq!(days(&a), None);
    a.undo(&made);
    assert_eq!(a.data().hobbies[&id].habit, None);
    assert_eq!(a.try_go(Action::Main(MainEdit::Tie { hobby: id, habit: Some("không có".into()) })).unwrap_err(), Refused::Missing);
}

#[test]
fn main_shows_the_latest_results_until_someone_picks() {
    let mut a = app();
    let ids: Vec<Id> = [("một", 1), ("hai", 2), ("ba", 3), ("bốn", 4)].map(|(t, day)| a.result(t, day)).to_vec();
    assert_eq!(a.on_main(), ["bốn", "ba", "hai"]);
    let show = |a: &mut App, i: usize, on| a.try_go(Action::Main(MainEdit::Show { result: ids[i].clone(), on }));
    assert_eq!(show(&mut a, 0, true).unwrap_err(), Refused::MainFull);
    show(&mut a, 2, false).unwrap();
    assert_eq!(a.on_main(), ["bốn", "hai"], "chỗ vừa gỡ để trống");
    show(&mut a, 0, true).unwrap();
    assert_eq!(a.on_main(), ["bốn", "hai", "một"]);
    show(&mut a, 3, false).unwrap();
    a.result("năm", 5);
    assert_eq!(a.on_main(), ["năm", "hai", "một"], "kết quả mới tự lên khi còn chỗ");
}
