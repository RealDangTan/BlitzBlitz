//! Chồng việc: bị ngắt thì cất việc cũ, xong thì quay lại đúng chỗ.

use super::*;
use crate::focus;

fn halt(a: &mut App, title: &str) -> Commit {
    a.go(Action::Pile(Piling::Halt { title: title.into(), from: None })).0
}

fn back(a: &mut App) -> Commit {
    a.go(Action::Pile(Piling::Back)).0
}

/// Tên những việc đang chờ, và thứ đang làm.
fn names(a: &App) -> (Vec<String>, Option<String>) {
    let pile = focus::pile(a.data());
    let name = |h: &Halt| focus::halt_name(a.data(), h);
    (pile.waiting.iter().map(name).collect(), pile.now.as_ref().map(name))
}

fn runs(a: &App) -> Option<bool> {
    a.data().pomo_now().map(|p| p.ends.is_some())
}

/// Đang chạy một lượt cho việc "Vẽ logo".
fn drawing() -> (App, Id) {
    let mut a = app();
    let id = a.add(planned("Vẽ logo", 25));
    a.go(Action::PomoStart { task: Some(id.clone()), minutes: None });
    a.clock.now += 10 * MINUTE_MS;
    (a, id)
}

#[test]
fn an_interruption_pauses_the_round_and_coming_back_resumes_it() {
    let (mut a, id) = drawing();
    halt(&mut a, " Nghe điện thoại ");
    assert_eq!(names(&a), (vec!["Vẽ logo".to_owned()], Some("Nghe điện thoại".to_owned())));
    let p = a.data().pomo_now().unwrap().clone();
    assert_eq!((p.task.as_ref(), p.ends, p.worked(a.clock.now) / MINUTE_MS), (Some(&id), None, 10));
    a.clock.now += HOUR_MS;
    back(&mut a);
    assert_eq!(names(&a), (vec![], None));
    let p = a.data().pomo_now().unwrap();
    assert_eq!((p.ends.is_some(), p.worked(a.clock.now) / MINUTE_MS), (true, 10));
    assert!(a.data().halts.values().all(|h| h.ended.is_some()));
}

#[test]
fn one_undo_takes_back_the_whole_interruption() {
    let (mut a, _) = drawing();
    let commit = halt(&mut a, "Nghe điện thoại");
    a.undo(&commit);
    assert_eq!((names(&a), runs(&a)), ((vec![], None), Some(true)));
    let commit = {
        halt(&mut a, "");
        back(&mut a)
    };
    a.undo(&commit);
    assert_eq!((names(&a), runs(&a)), ((vec!["Vẽ logo".to_owned()], Some("Việc chưa đặt tên".to_owned())), Some(false)));
}

#[test]
fn interruptions_inside_interruptions_unwind_one_by_one() {
    let (mut a, _) = drawing();
    halt(&mut a, "Khách hỏi");
    halt(&mut a, "Điện thoại");
    assert_eq!(names(&a), (vec!["Vẽ logo".to_owned(), "Khách hỏi".to_owned()], Some("Điện thoại".to_owned())));
    back(&mut a);
    // Quay về một thứ chen vào khác thì đồng hồ của việc đầu vẫn chờ.
    assert_eq!((names(&a), runs(&a)), ((vec!["Vẽ logo".to_owned()], Some("Khách hỏi".to_owned())), Some(false)));
    back(&mut a);
    assert_eq!((names(&a), runs(&a)), ((vec![], None), Some(true)));
}

#[test]
fn a_round_without_a_task_also_waits_and_comes_back() {
    let mut a = app();
    a.go(Action::FlowStart { task: None });
    halt(&mut a, "Khách hỏi");
    halt(&mut a, "Điện thoại");
    back(&mut a);
    assert_eq!(runs(&a), Some(false));
    back(&mut a);
    assert_eq!(runs(&a), Some(true));
}

#[test]
fn a_round_that_went_to_another_task_is_left_alone() {
    let (mut a, _) = drawing();
    halt(&mut a, "");
    let other = a.add(named("Việc khác"));
    a.go(Action::PomoTask { task: Some(other) });
    back(&mut a);
    assert_eq!(runs(&a), Some(false));
}

#[test]
fn without_a_clock_the_task_in_front_of_you_waits() {
    let mut a = app();
    let id = a.add(planned("Vẽ logo", 25));
    let halt = Piling::Halt { title: "Nghe điện thoại".into(), from: Some(id) };
    a.go(Action::Pile(halt));
    assert_eq!(names(&a), (vec!["Vẽ logo".to_owned()], Some("Nghe điện thoại".to_owned())));
    assert_eq!(runs(&a), None);
}

#[test]
fn nothing_to_interrupt_and_nowhere_to_go_back_to() {
    let mut a = app();
    let halt = Piling::Halt { title: "Nghe điện thoại".into(), from: None };
    assert_eq!(a.try_go(Action::Pile(halt)).unwrap_err(), Refused::Missing);
    assert_eq!(a.try_go(Action::Pile(Piling::Back)).unwrap_err(), Refused::Missing);
    assert!(a.data().halts.is_empty());
}

#[test]
fn a_waiting_task_ticked_elsewhere_leaves_the_pile() {
    let (mut a, id) = drawing();
    halt(&mut a, "Nghe điện thoại");
    a.go(Action::Done { id, on: None });
    assert_eq!(names(&a), (vec![], Some("Nghe điện thoại".to_owned())));
    // Không còn việc nào chờ thì vẫn khép được thứ đang làm.
    back(&mut a);
    assert_eq!(names(&a), (vec![], None));
    assert!(a.data().halts.values().all(|h| h.ended.is_some()));
}
