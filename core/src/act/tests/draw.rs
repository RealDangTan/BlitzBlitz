use super::*;
use crate::flow::{Step, Way};
use crate::scene::{Piece, PieceKind, Scene};

fn login() -> Flow {
    let step = |key: &str| Step { key: key.into(), text: key.into(), ..Step::default() };
    let links = vec![Way { from: "Mở app".into(), to: "Đăng nhập".into(), ..Way::default() }];
    Flow { name: "Đăng nhập".into(), steps: vec![step("Mở app"), step("Đăng nhập")], links, ..Flow::default() }
}

#[test]
fn a_flow_gets_its_own_board_and_leaves_in_one_undo() {
    let mut a = app();
    let (commit, reply) = a.go(Action::Draw { flow: login(), board: None });
    let (board, frame) = reply.drawn[0].clone();
    let b = &a.data().boards[&board];
    assert_eq!((b.name.as_str(), b.cloud), ("Đăng nhập", false));
    assert!(a.data().live_board_folders().iter().any(|f| f.id == b.folder));
    let items = a.data().items_of(&board);
    assert_eq!((items.len(), items[0].id.as_str(), items[0].kind), (4, frame.as_str(), ItemKind::Frame));
    a.undo(&commit);
    assert!(a.data().live_board_folders().is_empty() && a.data().items_of(&board).is_empty());
}

#[test]
fn a_flow_on_a_used_board_stands_beside_what_is_there() {
    let mut a = app();
    let first = a.go(Action::Draw { flow: login(), board: None }).1.drawn[0].clone();
    let second = a.go(Action::Draw { flow: login(), board: Some(first.0.clone()) }).1.drawn[0].clone();
    assert_eq!(first.0, second.0);
    let at = |id: &str| a.data().board_items[id].clone();
    let (old, new) = (at(&first.1), at(&second.1));
    assert!(new.x > old.x + old.w && new.z > old.z);
    assert_eq!(a.data().items_of(&first.0).len(), 8);
}

#[test]
fn nothing_is_made_when_there_is_nothing_to_draw() {
    let mut a = app();
    assert_eq!(a.try_go(Action::Draw { flow: Flow::default(), board: None }).unwrap_err(), Refused::NothingToDraw);
    assert_eq!(a.try_go(Action::Draw { flow: login(), board: Some("đã xóa".into()) }).unwrap_err(), Refused::Missing);
    assert_eq!(a.try_go(Action::Stage { scene: Scene::default(), board: None }).unwrap_err(), Refused::NothingToDraw);
    assert!(a.data().boards.is_empty() && a.data().board_folders.is_empty());
}

#[test]
fn a_whole_board_is_set_out_beside_what_is_there_and_leaves_in_one_undo() {
    let mut a = app();
    let first = a.go(Action::Draw { flow: login(), board: None }).1.drawn[0].clone();
    let note = |x: f64| Piece { kind: PieceKind::Note, text: "Màu ấm".into(), x, y: 0.0, ..Piece::default() };
    let scene = Scene { name: "Moodboard".into(), items: vec![note(0.0), note(300.0)], arrows: vec![] };
    let (commit, reply) = a.go(Action::Stage { scene: scene.clone(), board: Some(first.0.clone()) });
    let (old, new) = (a.data().board_items[&first.1].clone(), a.data().board_items[&reply.drawn[0].1].clone());
    assert!(new.x > old.x + old.w && new.z > old.z);
    assert_eq!(a.data().items_of(&first.0).len(), 6);
    a.undo(&commit);
    assert_eq!(a.data().items_of(&first.0).len(), 4);
    let own = a.go(Action::Stage { scene, board: None }).1.drawn[0].0.clone();
    assert_eq!((a.data().boards[&own].name.as_str(), a.data().items_of(&own).len()), ("Moodboard", 2));
}

#[test]
fn words_on_a_board_are_rewritten_in_place_and_come_back_in_one_undo() {
    let mut a = app();
    let item = |id: &str, kind, text: &str| BoardItem { id: id.into(), created: Some(1), board: "b".into(), kind, x: 40.0, w: 200.0, h: 64.0, text: text.into(), hue: Some(Hue::Pink), ..BoardItem::default() };
    a.go(Action::Save(vec![
        Board { id: "b".into(), created: Some(1), name: "Persona".into(), ..Board::default() }.into(),
        item("ten", ItemKind::Note, "Minh Anh").into(),
        item("o", ItemKind::Shape, "7:00").into(),
        item("anh", ItemKind::Image, "").into(),
        BoardItem { board: "khac".into(), ..item("xa", ItemKind::Note, "Ở board khác") }.into(),
    ]));
    let long = "Một câu dài hơn hẳn chữ cũ nên ô phải cao lên thì mới chứa hết được chữ này";
    let texts = [("ten", "An"), ("o", long), ("anh", "x"), ("xa", "x"), ("mất", "x")].map(|(id, t)| (id.to_owned(), t.to_owned()));
    let (commit, reply) = a.go(Action::Rewrite { board: "b".into(), texts: texts.into() });
    assert_eq!(reply.drawn, [("b".to_owned(), "ten".to_owned())]);
    let now = |a: &App, id: &str| a.data().board_items[id].clone();
    assert_eq!(now(&a, "ten"), BoardItem { text: "An".into(), ..item("ten", ItemKind::Note, "") });
    assert!(now(&a, "o").text == long && now(&a, "o").h > 64.0 && now(&a, "o").x == 40.0);
    assert!(now(&a, "anh").text.is_empty() && now(&a, "xa").text == "Ở board khác");
    a.undo(&commit);
    assert_eq!((now(&a, "ten").text, now(&a, "o").h), ("Minh Anh".to_owned(), 64.0));
    // Không có gì đổi thì không có gì để hoàn tác.
    assert!(a.go(Action::Rewrite { board: "b".into(), texts: vec![("ten".into(), "Minh Anh".into())] }).1.drawn.is_empty());
    assert_eq!(a.try_go(Action::Rewrite { board: "mất".into(), texts: vec![] }).unwrap_err(), Refused::Missing);
}
