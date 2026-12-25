use super::*;
use crate::jar::{self, JAR_HOURS_MOST};

fn set(name: &str, hours: u16) -> Action {
    Action::Jar(Saving::Set { name: name.into(), hours })
}

impl App {
    /// Xong một việc với Effort này.
    fn earn(&mut self, effort: Effort) -> Id {
        let id = self.add(Draft { effort: Some(effort), ..named("Việc") });
        self.go(Action::Done { id: id.clone(), on: None });
        id
    }

    fn open_jar(&self) -> jar::Saved {
        jar::open(self.data()).expect("đang có hũ")
    }

    fn take_gift(&mut self) -> (Commit, Reply) {
        let jar = self.open_jar().jar.id;
        self.go(Action::Jar(Saving::Take { jar }))
    }
}

#[test]
fn a_full_jar_is_taken_and_the_rest_starts_the_next_one() {
    let mut a = app();
    a.go(set("Tai nghe mới", 10));
    let big = a.earn(Effort::FullDay);
    assert!(!a.open_jar().is_full());
    let jar = a.open_jar().jar.id;
    assert_eq!(a.try_go(Action::Jar(Saving::Take { jar })).unwrap_err(), Refused::Missing, "chưa đầy thì chưa nhận");
    for _ in 0..3 {
        a.earn(Effort::Hour);
    }
    assert_eq!((a.open_jar().xp, a.open_jar().is_full()), (440, true));
    a.take_gift();
    assert_eq!((jar::open(a.data()), progress::xp(a.data())), (None, 440));

    a.go(set("Cái ghế", 20));
    assert_eq!((a.open_jar().jar.name.as_str(), a.open_jar().hours()), ("Cái ghế", 1));

    // Bỏ tick việc cả ngày: quà vẫn là đã nhận, hũ kế về 0 chứ không âm.
    a.go(Action::Undone { id: big });
    assert_eq!(a.open_jar().xp, 0);
    assert_eq!(a.data().jars.values().filter(|j| j.got.is_some()).count(), 1);
}

#[test]
fn a_new_name_or_price_keeps_what_is_saved() {
    let mut a = app();
    a.go(set("  Tai nghe ", 60));
    a.earn(Effort::HalfDay);
    let id = a.open_jar().jar.id;
    a.go(set("Tai nghe chống ồn", 30));
    let now = a.open_jar();
    assert_eq!((now.jar.id, now.jar.name.as_str(), now.jar.hours, now.xp), (id, "Tai nghe chống ồn", 30, 160));
    assert_eq!(a.data().jars.len(), 1);
}

#[test]
fn a_gift_needs_a_name_and_a_price_that_can_be_reached() {
    let mut a = app();
    assert_eq!(a.try_go(set("  ", 10)).unwrap_err(), Refused::NoTitle);
    a.go(set("Cà phê", 0));
    assert_eq!(a.open_jar().jar.hours, 1);
    a.go(set("Cà phê", u16::MAX));
    assert_eq!(a.open_jar().jar.hours, JAR_HOURS_MOST);
}

#[test]
fn from_the_next_day_the_app_asks_if_the_gift_was_taken() {
    let mut a = app();
    let asks = |a: &App| matches!(ask::next(a.data(), &a.clock), Some(ask::Question::Gift(_)));
    a.go(set("Tai nghe mới", 8));
    a.earn(Effort::FullDay);
    let jar = a.open_jar().jar.id;
    assert!(a.open_jar().is_full() && !asks(&a), "hôm hũ đầy thì Zét chỉ báo");

    a.on(26);
    assert!(asks(&a));
    a.go(Action::Jar(Saving::Answer { jar: jar.clone(), got: false }));
    assert!(a.open_jar().is_full() && !asks(&a), "để sau thì hũ còn nguyên, hôm nay thôi hỏi");

    a.on(27);
    assert!(asks(&a));
    let (commit, _) = a.go(Action::Jar(Saving::Answer { jar, got: true }));
    assert_eq!((jar::open(a.data()), jar::gifts(a.data()).len()), (None, 1));
    a.undo(&commit);
    assert!(a.open_jar().is_full() && asks(&a), "hoàn tác thì trả lại cả hũ lẫn câu hỏi");
}

#[test]
fn dropping_a_jar_can_be_undone_with_everything_in_it() {
    let mut a = app();
    a.go(set("Cái ghế", 20));
    a.earn(Effort::HalfDay);
    let jar = a.open_jar().jar.id;
    let (commit, _) = a.go(Action::Jar(Saving::Drop { jar }));
    assert_eq!((jar::open(a.data()), progress::xp(a.data())), (None, 160));
    a.undo(&commit);
    assert_eq!(a.open_jar().xp, 160);
}
