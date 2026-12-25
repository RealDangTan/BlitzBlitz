use super::*;

impl App {
    fn jot(&mut self, what: Jot) -> (Commit, Reply) {
        self.go(Action::Jot(what))
    }

    fn idea(&mut self, text: &str) -> Id {
        self.jot(Jot::Idea(text.into())).1.made[0].clone()
    }

    fn open_ideas(&self) -> Vec<String> {
        let mut open: Vec<&Idea> = self.data().ideas.values().filter(|i| i.settled.is_none()).collect();
        open.sort_by_key(|i| i.created);
        open.into_iter().map(|i| i.text.clone()).collect()
    }
}

#[test]
fn an_idea_parks_until_it_is_answered() {
    let mut a = app();
    let poster = a.idea(" Poster dùng màu cam? ");
    let clay = a.idea("Hỏi chị Lan chỗ mua đất sét");
    assert_eq!(a.open_ideas(), ["Poster dùng màu cam?", "Hỏi chị Lan chỗ mua đất sét"]);
    assert!(a.data().tasks.is_empty());
    a.jot(Jot::Drop { id: poster.clone() });
    a.jot(Jot::Keep { id: clay.clone() });
    assert!(a.open_ideas().is_empty());
    assert_eq!(a.data().ideas[&poster].task, None);
    let task = a.data().ideas[&clay].task.clone().unwrap();
    let t = a.task(&task);
    assert_eq!((t.title.as_str(), &t.folder, t.plan), ("Hỏi chị Lan chỗ mua đất sét", &None, None));
}

#[test]
fn keeping_an_idea_is_one_undo() {
    let mut a = app();
    let id = a.idea("Tên quán: Góc Nắng");
    let (commit, _) = a.jot(Jot::Keep { id: id.clone() });
    a.undo(&commit);
    assert_eq!(a.open_ideas(), ["Tên quán: Góc Nắng"]);
    assert!(a.data().tasks.is_empty());
    assert_eq!(a.data().ideas[&id].task, None);
}

#[test]
fn answering_twice_makes_one_task() {
    let mut a = app();
    let id = a.idea("Mua len");
    a.jot(Jot::Keep { id: id.clone() });
    a.jot(Jot::Keep { id: id.clone() });
    a.jot(Jot::Drop { id });
    assert_eq!(a.data().tasks.len(), 1);
    assert_eq!(a.try_go(Action::Jot(Jot::Keep { id: "không có".into() })).unwrap_err(), Refused::Missing);
}

#[test]
fn a_blank_jot_is_refused() {
    let mut a = app();
    assert_eq!(a.try_go(Action::Jot(Jot::Idea("  ".into()))).unwrap_err(), Refused::NoTitle);
    assert_eq!(a.try_go(Action::Jot(Jot::Log { text: String::new(), project: None })).unwrap_err(), Refused::NoTitle);
}

#[test]
fn a_log_line_belongs_to_the_day_it_was_written() {
    let mut a = app();
    // 1 giờ sáng ngày 26 vẫn là ngày 25.
    a.clock.now = a.clock.at(d(26), 60);
    let (_, reply) = a.jot(Jot::Log { text: "Chốt 3 màn với quán An".into(), project: Some("app".into()) });
    let line = a.data().log_lines[&reply.made[0]].clone();
    assert_eq!((line.day, line.at, line.tz, line.project.as_deref()), (d(25), a.clock.now, 420, Some("app")));
    let (gone, _) = a.go(Action::Remove { items: vec![(Kind::LogLine, line.id.clone())] });
    assert!(a.data().log_lines.is_empty());
    a.undo(&gone);
    assert_eq!(a.data().log_lines[&line.id], line);
    let (more, _) = a.jot(Jot::Log { text: "Gửi báo giá".into(), project: None });
    a.undo(&more);
    assert_eq!(a.data().log_lines.keys().collect::<Vec<_>>(), [&line.id], "hoàn tác lần thêm thì chỉ mất dòng vừa thêm");
}
