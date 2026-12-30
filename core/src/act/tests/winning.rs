//! Thành tích, theo mục 3.10 và 5.9 của docs/game-nuoi-thu.md.

use super::*;
use crate::wins::{self, COVERS, HELLO};

impl App {
    fn won(&self) -> Vec<&str> {
        self.data().wins.keys().map(String::as_str).collect()
    }

    fn has(&self, code: &str) -> bool {
        self.data().wins.contains_key(code)
    }

    fn day_of(&self, code: &str) -> Day {
        self.data().wins[code].day
    }

    fn finish(&mut self, effort: Effort) -> (Commit, Reply) {
        let id = self.add(Draft { effort: Some(effort), ..named("Việc") });
        self.go(Action::Done { id, on: None })
    }

    fn found(&mut self, code: &str) -> Reply {
        self.go(Action::Win(Winning::Found { code: code.into() })).1
    }

    fn show(&mut self, win: &str, on: bool, instead: Option<&str>) -> Result<(), Refused> {
        self.show_in(3, win, on, instead)
    }

    fn show_in(&mut self, room: usize, win: &str, on: bool, instead: Option<&str>) -> Result<(), Refused> {
        self.try_go(Action::Win(Winning::Show { win: win.into(), on, instead: instead.map(Into::into), room })).map(|_| ())
    }

    fn on_shelf(&self) -> Vec<&str> {
        self.shelf_of(3)
    }

    fn shelf_of(&self, room: usize) -> Vec<&str> {
        wins::shelf(self.data(), room).into_iter().map(|m| m.code).collect()
    }
}

#[test]
fn the_first_task_earns_a_win_that_stays_after_unticking() {
    let mut a = app();
    let id = a.add(named("Gọi cho mẹ"));
    let (commit, reply) = a.go(Action::Done { id: id.clone(), on: None });
    assert_eq!((a.won(), reply.wins.as_slice()), (vec!["viec-dau"], ["Việc đầu tiên".to_owned()].as_slice()));
    assert_eq!(reply.news(), ". Thành tích mới: Việc đầu tiên");
    // Hoàn tác là coi như chưa bấm, còn bỏ tick thì thành tích đã nhận vẫn giữ.
    let undone = a.undo(&commit);
    assert!(a.won().is_empty());
    a.undo(&undone);
    a.go(Action::Undone { id });
    assert_eq!(a.won(), ["viec-dau"]);
}

#[test]
fn work_from_before_wins_existed_counts_on_the_day_it_was_done() {
    let mut a = app();
    let day = |i: u32| Completion { id: format!("c{i}"), created: Some(1), of: "h".into(), what: Did::Habit, at: i64::from(i), day: d(i), ..Completion::default() };
    let habit = Habit { id: "h".into(), created: Some(1), name: "Đi bộ".into(), ..Habit::default() };
    let old: Vec<Write> = (1..=12).map(|i| Write::put(day(i))).chain([Write::put(habit)]).collect();
    a.ledger.commit(1, "cũ".into(), old);
    assert!(a.won().is_empty());
    let reply = a.go(Action::Roll).1;
    assert_eq!(a.won(), ["habit-10", "habit-dau"]);
    assert_eq!((a.day_of("habit-dau"), a.day_of("habit-10"), reply.wins.len()), (d(1), d(10), 2));
    assert!(a.go(Action::Roll).0.changes.is_empty());
}

#[test]
fn xp_and_sizes_and_picks_each_have_their_own_win() {
    let mut a = app();
    let ids: Vec<Id> = (0..3).map(|i| a.add(named(&format!("Việc {i}")))).collect();
    ids.iter().for_each(|id| drop(a.go(Action::Pick { task: id.clone(), day: d(25) })));
    a.go(Action::Done { id: ids[0].clone(), on: None });
    a.go(Action::Done { id: ids[1].clone(), on: None });
    assert!(!a.has("du-ba-pick"));
    a.go(Action::Done { id: ids[2].clone(), on: None });
    assert!(a.has("du-ba-pick"));

    a.finish(Effort::Hour);
    a.finish(Effort::HalfDay);
    assert!(!a.has("du-loai") && !a.has("ca-ngay"));
    a.finish(Effort::FullDay);
    assert!(a.has("du-loai") && a.has("ca-ngay") && a.has("gio-10"));
    assert!(!a.has("gio-50") && !a.has("viec-lon-10"));
}

#[test]
fn sizes_done_far_apart_do_not_add_up() {
    let mut a = app();
    for (day, effort) in [(1, Effort::Quarter), (3, Effort::Hour), (5, Effort::HalfDay), (12, Effort::FullDay)] {
        a.on(day);
        a.finish(effort);
    }
    assert!(!a.has("du-loai"));
}

#[test]
fn samples_earn_nothing() {
    let mut a = app();
    a.go(Action::Welcome { name: "An".into(), face: "meo".into(), hue: Hue::Sky, photo: None, samples: true, lang: None });
    let sample = a.data().tasks.values().find(|t| t.sample && t.is_open() && !t.is_sub() && t.form == Form::Todo).unwrap().id.clone();
    a.go(Action::Done { id: sample, on: None });
    assert!(a.won().is_empty(), "{:?}", a.won());
}

#[test]
fn secrets_the_screen_sees_are_told_to_core_once() {
    let mut a = app();
    assert_eq!(a.found(HELLO).wins, ["Bạn thân của Zét"]);
    assert!(a.found(HELLO).wins.is_empty());
    a.found(COVERS);
    assert_eq!(a.won(), [HELLO, COVERS]);
    // Thành tích thật thì giao diện không tự nhận thay được.
    let cheat = Action::Win(Winning::Found { code: "gio-1000".into() });
    assert_eq!(a.try_go(cheat).unwrap_err(), Refused::Missing);
}

#[test]
fn opening_the_app_on_new_years_day_is_a_secret() {
    let mut a = app();
    a.go(Action::Roll);
    assert!(!a.has("egg-tet"));
    a.clock.now = a.clock.at(Day::from_ymd_opt(2027, 2, 6).unwrap(), 9 * 60);
    a.go(Action::Roll);
    assert!(a.has("egg-tet"));
}

#[test]
fn a_hundred_strokes_on_one_board_is_a_secret() {
    let mut a = app();
    let ink = |board: &str, n: usize| (0..n).map(|_| BoardItem { board: board.into(), kind: ItemKind::Ink, ..BoardItem::default() }.into()).collect::<Vec<Record>>();
    a.go(Action::Save(ink("x", 60)));
    a.go(Action::Save(ink("y", 99)));
    assert!(!a.has("egg-board"));
    a.go(Action::Save(ink("y", 1)));
    assert!(a.has("egg-board"));
}

#[test]
fn the_shelf_fills_itself_until_the_user_chooses() {
    let mut a = app();
    let win = |id: &str, day: u32| Win { id: id.into(), day: d(day), ..Win::default() }.into();
    a.go(Action::Save(vec![win("viec-dau", 1), win("habit-dau", 2), win("gio-10", 3), win("ca-ngay", 4)]));
    assert_eq!(a.on_shelf(), ["ca-ngay", "gio-10", "habit-dau"]);
    assert_eq!(a.show("viec-dau", true, None), Err(Refused::ShelfFull));
    a.show("viec-dau", true, Some("gio-10")).unwrap();
    assert_eq!(a.on_shelf(), ["ca-ngay", "habit-dau", "viec-dau"]);
    // Lấy xuống thì chỗ đó để trống, cái cũ không tự nhảy vào. Cái đạt sau này thì có.
    a.show("ca-ngay", false, None).unwrap();
    assert_eq!(a.on_shelf(), ["habit-dau", "viec-dau"]);
    a.go(Action::Save(vec![win("project-1", 9)]));
    assert_eq!(a.on_shelf(), ["project-1", "habit-dau", "viec-dau"]);
}

#[test]
fn a_wider_block_shows_more_wins_and_a_narrow_one_keeps_the_last_choice() {
    assert_eq!([1, 2, 3].map(wins::room), [1, 5, 8]);
    let mut a = app();
    let win = |id: &str, day: u32| Win { id: id.into(), day: d(day), ..Win::default() }.into();
    a.go(Action::Save(vec![win("viec-dau", 1), win("habit-dau", 2), win("gio-10", 3), win("ca-ngay", 4)]));
    a.show_in(5, "gio-10", true, None).unwrap();
    a.show_in(5, "ca-ngay", true, None).unwrap();
    assert_eq!((a.shelf_of(1), a.shelf_of(5).len()), (vec!["ca-ngay"], 4));
    // Khối chỉ còn một chỗ: cái vừa chọn phải đứng ở đó, dù trước kia đã chọn cái mới hơn.
    assert_eq!(a.show_in(1, "viec-dau", true, None), Err(Refused::ShelfFull));
    a.show_in(1, "viec-dau", true, Some("ca-ngay")).unwrap();
    assert_eq!(a.shelf_of(1), ["viec-dau"]);
    // Nới khối ra thì những cái kia trở lại, trừ cái đã nhường chỗ.
    assert_eq!(a.shelf_of(5), ["gio-10", "habit-dau", "viec-dau"]);
}
