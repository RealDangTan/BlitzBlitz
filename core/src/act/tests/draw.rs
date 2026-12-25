use super::*;
use crate::flow::{Step, Way};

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
    assert!(a.data().boards.is_empty() && a.data().board_folders.is_empty());
}
