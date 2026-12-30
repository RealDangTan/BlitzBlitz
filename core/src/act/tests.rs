use super::*;

mod care;
mod dealing;
mod draw;
mod forms;
mod isle;
mod jot;
mod main_edit;
mod myself;
mod piling;
mod saving;
mod winning;

/// Thứ Sáu 25/12/2026, 9 giờ sáng, giờ Việt Nam: đúng ngày trong bảng ví dụ của docs/development-note.md.
struct App {
    ledger: Ledger,
    clock: Clock,
    seed: u64,
}

fn d(day: u32) -> Day {
    Day::from_ymd_opt(2026, 12, day).unwrap()
}

fn app() -> App {
    let clock = Clock::new(Clock::new(0, 420).at(d(25), 9 * 60), 420);
    App { ledger: Ledger::new("máy"), clock, seed: 0 }
}

impl App {
    fn go(&mut self, action: Action) -> (Commit, Reply) {
        self.try_go(action).expect("thao tác này phải làm được")
    }

    fn try_go(&mut self, action: Action) -> Result<(Commit, Reply), Refused> {
        self.seed += 1;
        self.clock.now += 1000;
        run(&mut self.ledger, &mut Ctx::new(self.clock, self.seed * 7919), action)
    }

    fn undo(&mut self, commit: &Commit) -> Commit {
        self.seed += 1;
        self.clock.now += 1000;
        undo(&mut self.ledger, &mut Ctx::new(self.clock, self.seed * 7919), &commit.changes)
    }

    fn add(&mut self, draft: Draft) -> Id {
        self.go(Action::Add(draft)).1.made[0].clone()
    }

    fn task(&self, id: &str) -> &Task {
        &self.data().tasks[id]
    }

    fn data(&self) -> &Data {
        self.ledger.data()
    }

    fn edit(&mut self, id: &str, edit: Edit) -> Reply {
        self.go(Action::Edit { ids: vec![id.into()], edits: vec![edit] }).1
    }

    fn on(&mut self, day: u32) {
        self.clock.now = self.clock.at(d(day), 9 * 60);
    }
}

fn named(title: &str) -> Draft {
    Draft { title: title.into(), ..Draft::default() }
}

fn planned(title: &str, day: u32) -> Draft {
    Draft { plan: Some(Plan::on(d(day))), ..named(title) }
}

#[test]
fn a_task_needs_a_name() {
    let mut a = app();
    assert_eq!(a.try_go(Action::Add(named("  "))).unwrap_err(), Refused::NoTitle);
    assert!(a.data().tasks.is_empty());
}

#[test]
fn a_refused_action_leaves_nothing_behind() {
    let mut a = app();
    let both = Action::Many(vec![Action::Add(named("Có tên")), Action::Add(named(""))]);
    assert!(a.try_go(both).is_err());
    assert!(a.data().tasks.is_empty());
}

#[test]
fn ticking_gives_xp_and_undo_takes_it_back() {
    let mut a = app();
    let id = a.add(Draft { effort: Some(Effort::Hour), ..named("Vẽ logo") });
    let (commit, reply) = a.go(Action::Done { id: id.clone(), on: None });
    assert_eq!(reply.gains.iter().map(|g| g.0).sum::<i64>(), 40);
    assert!(a.task(&id).is_done());
    a.undo(&commit);
    assert!(a.task(&id).is_open());
    assert_eq!(progress::xp(a.data()), 0);
}

#[test]
fn choosing_the_effort_after_ticking_changes_the_xp_of_that_tick() {
    let mut a = app();
    let id = a.add(named("Vẽ logo"));
    a.go(Action::Done { id: id.clone(), on: None });
    assert_eq!(progress::xp(a.data()), 10);
    let reply = a.edit(&id, Edit::Effort(Effort::HalfDay));
    assert_eq!(progress::xp(a.data()), 160);
    assert_eq!(reply.gains, [(160, "vì nửa ngày".to_owned())]);
    a.go(Action::Undone { id });
    assert_eq!(progress::xp(a.data()), 0);
}

#[test]
fn undoing_twice_is_a_redo() {
    let mut a = app();
    let id = a.add(named("Vẽ logo"));
    let (commit, _) = a.go(Action::Done { id: id.clone(), on: None });
    let undone = a.undo(&commit);
    a.undo(&undone);
    assert!(a.task(&id).is_done());
}

#[test]
fn ticking_twice_counts_once() {
    let mut a = app();
    let id = a.add(named("Vẽ logo"));
    a.go(Action::Done { id: id.clone(), on: None });
    a.go(Action::Done { id: id.clone(), on: None });
    assert_eq!(a.data().completions.len(), 1);
}

#[test]
fn deleting_a_done_task_keeps_its_xp() {
    let mut a = app();
    let id = a.add(Draft { effort: Some(Effort::FullDay), ..named("Làm app") });
    a.go(Action::Done { id: id.clone(), on: None });
    let before = progress::xp(a.data());
    a.go(Action::Trash { kind: Kind::Task, id: id.clone() });
    a.go(Action::EmptyTrash);
    assert!(!a.data().tasks.contains_key(&id));
    assert_eq!(progress::xp(a.data()), before);
}

#[test]
fn only_pushing_the_last_day_later_is_a_postpone() {
    let mut a = app();
    let id = a.add(named("Viết CV"));
    a.edit(&id, Edit::Plan(Some(Plan::on(d(26)))));
    a.edit(&id, Edit::Plan(Some(Plan::on(d(24)))));
    a.edit(&id, Edit::Time(Some(600), None));
    a.go(Action::Snooze { id: id.clone(), to: Later::Hour });
    a.go(Action::Snooze { id: id.clone(), to: Later::Evening });
    assert_eq!(a.data().postpones.len(), 0);
    a.go(Action::Snooze { id: id.clone(), to: Later::Tomorrow });
    assert_eq!(a.data().postpones.len(), 1);
    assert_eq!(a.task(&id).plan, Some(Plan::on(d(26))));
}

#[test]
fn a_reminder_can_wait_ten_minutes_or_until_a_time_of_day() {
    let prefs = Prefs::default();
    let at = |clock: &Clock, to: Later| Clock { now: to.at(&prefs, clock), ..*clock };
    let mut clock = app().clock;
    clock.now = clock.at(d(25), 15 * 60);
    let later = |clock: &Clock, to| (at(clock, to).today(), at(clock, to).minute());
    assert_eq!(later(&clock, Later::Soon), (d(25), 15 * 60 + 10));
    assert_eq!(later(&clock, Later::Hour), (d(25), 16 * 60));
    assert_eq!(later(&clock, Later::Evening), (d(25), prefs.evening as Minute * 60));
    assert_eq!(later(&clock, Later::Tomorrow), (d(26), prefs.morning as Minute * 60));
    // Đã quá giờ "tối nay".
    clock.now = clock.at(d(25), 22 * 60);
    assert_eq!(later(&clock, Later::Evening), (d(25), 23 * 60));
}

#[test]
fn the_third_postpone_asks_once() {
    let mut a = app();
    let id = a.add(planned("Viết CV", 24));
    assert_eq!(a.edit(&id, Edit::Plan(Some(Plan::on(d(25))))).cold, None);
    assert_eq!(a.edit(&id, Edit::Plan(Some(Plan::on(d(26))))).cold, None);
    assert_eq!(a.edit(&id, Edit::Plan(Some(Plan::on(d(28))))).cold, Some(id.clone()));
    a.go(Action::Thaw { task: id.clone(), how: Thaw::Skip });
    assert_eq!(a.edit(&id, Edit::Plan(Some(Plan::on(d(29))))).cold, None);
}

#[test]
fn undoing_a_postpone_forgets_it() {
    let mut a = app();
    let id = a.add(planned("Viết CV", 24));
    let (commit, _) = a.go(Action::Edit { ids: vec![id], edits: vec![Edit::Plan(Some(Plan::on(d(26))))] });
    a.undo(&commit);
    assert!(a.data().postpones.is_empty());
}

#[test]
fn moving_the_start_keeps_the_length() {
    let mut a = app();
    let id = a.add(Draft { time: Some(14 * 60), until: Some(15 * 60 + 30), ..planned("Họp", 25) });
    a.edit(&id, Edit::Time(Some(16 * 60), None));
    assert_eq!(a.task(&id).until, Some(17 * 60 + 30));
    a.edit(&id, Edit::Time(Some(16 * 60), Some(16 * 60)));
    assert_eq!((a.task(&id).time, a.task(&id).until), (Some(16 * 60), None));
    a.edit(&id, Edit::Time(Some(16 * 60), Some(17 * 60)));
    a.edit(&id, Edit::Plan(Some(Plan::span(d(25), d(27)))));
    assert_eq!(a.task(&id).until, None);
}

#[test]
fn hours_on_the_calendar_say_how_big_a_task_is() {
    let long = |minutes: Minute| Effort::of_hours((Some(600), Some(600 + minutes)));
    let sizes = [15, 30, 45, 120, 180, 300, 480, 600].map(|m| long(m).unwrap());
    use Effort::{FullDay as D, HalfDay as F, Hour as H, Quarter as Q};
    assert_eq!(sizes, [Q, Q, H, H, F, F, D, D]);
    assert_eq!((long(0), Effort::of_hours((Some(600), None)), Effort::of_hours((None, Some(600)))), (None, None, None));

    // Ba tiếng buổi chiều là việc nửa ngày, dù thêm sẵn giờ hay kéo cạnh sau.
    let mut a = app();
    let ready = a.add(Draft { time: Some(840), until: Some(1020), ..planned("Portfolio", 25) });
    let pulled = a.add(Draft { time: Some(840), ..planned("Portfolio", 25) });
    assert_eq!((a.task(&pulled).effort, a.task(&pulled).known_effort()), (Effort::Quarter, None));
    a.edit(&pulled, Edit::Time(Some(840), Some(1020)));
    for id in [&ready, &pulled] {
        assert_eq!((a.task(id).known_effort(), a.task(id).effort_chosen), (Some(Effort::HalfDay), false));
    }
    a.edit(&pulled, Edit::Time(Some(840), Some(900)));
    assert_eq!(a.task(&pulled).effort, Effort::Hour);
    // Đưa về "chưa có ngày" thì việc vẫn to chừng đó.
    a.edit(&pulled, Edit::Plan(None));
    assert_eq!(a.task(&pulled).effort, Effort::Hour);
    a.go(Action::Done { id: ready, on: None });
    assert_eq!(progress::xp(a.data()), 160);
}

#[test]
fn moving_a_dot_straight_up_leaves_its_effort_to_the_calendar() {
    let mut a = app();
    let id = a.add(Draft { time: Some(840), until: Some(1020), ..planned("Portfolio", 25) });
    let place = |a: &mut App, effort| {
        let edits = a.task(&id).on_map(Priority::High, effort, Spot { x: 0.6, y: 0.1 });
        a.go(Action::Edit { ids: vec![id.clone()], edits });
    };
    place(&mut a, Effort::HalfDay);
    a.edit(&id, Edit::Time(Some(840), Some(900)));
    assert_eq!((a.task(&id).priority, a.task(&id).effort), (Priority::High, Effort::Hour));
    // Dời sang cột khác là chọn tay.
    place(&mut a, Effort::FullDay);
    a.edit(&id, Edit::Time(Some(840), Some(1020)));
    assert_eq!(a.task(&id).effort, Effort::FullDay);

    let mut d = Draft { time: Some(840), until: Some(1020), ..Draft::default() };
    d.put_on_map(Priority::High, Effort::HalfDay, Spot { x: 0.6, y: 0.1 });
    assert_eq!((d.effort, d.known_effort()), (None, Some(Effort::HalfDay)));
}

#[test]
fn an_effort_picked_by_hand_ignores_the_hours() {
    let mut a = app();
    let id = a.add(Draft { effort: Some(Effort::FullDay), time: Some(840), until: Some(900), ..planned("Portfolio", 25) });
    a.edit(&id, Edit::Time(Some(840), Some(1020)));
    assert_eq!(a.task(&id).effort, Effort::FullDay);
    a.edit(&id, Edit::Effort(Effort::Quarter));
    a.edit(&id, Edit::Time(Some(840), Some(960)));
    assert_eq!(a.task(&id).effort, Effort::Quarter);
}

#[test]
fn tasks_from_before_the_app_read_hours_are_put_right_once() {
    let mut a = app();
    let old = |id: &str| Task { id: id.into(), created: Some(1), title: id.into(), plan: Some(Plan::on(d(25))), time: Some(840), until: Some(1020), ..Task::default() };
    let done = Task { done_at: Some(2), ..old("xong") };
    a.ledger.commit(1, "cũ".into(), vec![Write::put(old("mở")), Write::put(done)]);
    a.go(Action::Roll);
    assert_eq!((a.task("mở").effort, a.task("mở").touched_at, a.task("xong").effort), (Effort::HalfDay, None, Effort::Quarter));
    assert!(a.go(Action::Roll).0.changes.is_empty());
}

#[test]
fn a_time_without_a_day_lands_on_the_next_time_it_comes() {
    let mut a = app();
    let (later, passed) = (a.add(named("Gọi mẹ")), a.add(named("Tưới cây")));
    a.edit(&later, Edit::Time(Some(15 * 60), None));
    a.edit(&passed, Edit::Time(Some(8 * 60), None));
    assert_eq!(a.task(&later).plan, Some(Plan::on(d(25))));
    assert_eq!(a.task(&passed).plan, Some(Plan::on(d(26))));
    // Bánh xe giờ gửi từng nấc: 8:00 rồi mới tới 9:30. Chưa ai chọn ngày thì 9:30 vẫn là hôm nay.
    a.go(Action::Edit { ids: vec![passed.clone()], edits: vec![Edit::Plan(None), Edit::Time(Some(9 * 60 + 30), None)] });
    assert_eq!(a.task(&passed).plan, Some(Plan::on(d(25))));
}

#[test]
fn a_time_still_ahead_after_midnight_is_never_booked_in_the_past() {
    let mut a = app();
    // 00:12 ngày lịch 26, "hôm nay" của app vẫn là 25.
    a.clock.now = a.clock.at(d(26), 12);
    let soon = a.add(Draft { time: Some(15), ..named("Uống thuốc") });
    assert_eq!(a.task(&soon).plan, Some(Plan::on(d(26))));
    assert_eq!(crate::remind::of_task(a.data(), &a.clock, a.task(&soon)), Some(a.clock.at(d(26), 15)));
    for time in [15, 9 * 60, 23 * 60] {
        let id = a.add(Draft { time: Some(time), ..planned("Họp", 25) });
        assert_eq!(a.task(&id).plan, Some(Plan::on(d(26))));
    }
    // Không có giờ thì vẫn theo mốc 4 giờ.
    let id = a.add(planned("Đọc sách", 25));
    assert_eq!(a.task(&id).plan, Some(Plan::on(d(25))));
    a.edit(&id, Edit::Time(Some(9 * 60), None));
    assert_eq!(a.task(&id).plan, Some(Plan::on(d(26))));
    // Bấm "Hôm nay" sau khi đã có giờ cũng ra như vậy, và không tính là một lần dời.
    a.edit(&id, Edit::Plan(Some(Plan::on(d(25)))));
    assert_eq!(a.task(&id).plan, Some(Plan::on(d(26))));
    assert!(a.data().postpones.is_empty());
    // Ngày khác "hôm nay" thì giữ đúng ngày đã bấm.
    a.edit(&id, Edit::Plan(Some(Plan::on(d(27)))));
    assert_eq!(a.task(&id).plan, Some(Plan::on(d(27))));
}

#[test]
fn moving_the_day_and_the_hour_at_once_goes_by_the_new_hour() {
    let mut a = app();
    let id = a.add(Draft { time: Some(30), ..planned("Gọi mẹ", 25) });
    assert_eq!(a.task(&id).plan, Some(Plan::on(d(26))));
    let edits = vec![Edit::Plan(Some(Plan::on(d(25)))), Edit::Time(Some(15 * 60), None)];
    a.go(Action::Edit { ids: vec![id.clone()], edits });
    assert_eq!(a.task(&id).plan, Some(Plan::on(d(25))));
}

#[test]
fn a_time_past_midnight_said_before_it_means_tonight() {
    let mut a = app();
    a.clock.now = a.clock.at(d(25), 23 * 60 + 50);
    for draft in [named("Tắt bếp"), planned("Tắt bếp", 25)] {
        let id = a.add(Draft { time: Some(10), ..draft });
        assert_eq!(a.task(&id).plan, Some(Plan::on(d(26))));
    }
}

#[test]
fn a_passed_daytime_hour_stays_on_today() {
    let mut a = app();
    for time in [8 * 60, 15 * 60] {
        for draft in [named("Gọi mẹ"), planned("Gọi mẹ", 25)] {
            let id = a.add(Draft { time: Some(time), ..draft });
            assert_eq!(a.task(&id).plan, Some(Plan::on(d(25))));
        }
    }
}

#[test]
fn a_repeating_task_makes_its_next_turn_once() {
    let mut a = app();
    let id = a.add(Draft { repeat: Some(Repeat::every(Every::Month)), ..planned("Đóng tiền nhà", 25) });
    let reply = a.go(Action::Done { id: id.clone(), on: None }).1;
    assert_eq!(reply.next, Day::from_ymd_opt(2027, 1, 25));
    let open: Vec<_> = a.data().open_tasks().map(|t| t.plan).collect();
    assert_eq!(open, [Some(Plan::on(Day::from_ymd_opt(2027, 1, 25).unwrap()))]);
    a.go(Action::Undone { id: id.clone() });
    assert_eq!(a.data().open_tasks().map(|t| &t.id).collect::<Vec<_>>(), [&id]);
}

#[test]
fn a_next_turn_someone_edited_survives_an_untick() {
    let mut a = app();
    let id = a.add(Draft { repeat: Some(Repeat::every(Every::Week)), ..planned("Họp tuần", 25) });
    let next = a.go(Action::Done { id: id.clone(), on: None }).1.made[0].clone();
    a.edit(&next, Edit::Title("Họp tuần, phòng mới".into()));
    a.go(Action::Undone { id });
    assert!(a.task(&next).is_open());
}

#[test]
fn a_new_turn_starts_with_fresh_steps() {
    let mut a = app();
    let note = "Nhớ mang sổ\n- [ ] Đặt phòng\n- [ ] Gửi lịch";
    let repeat = Some(Repeat::every(Every::Week));
    let id = a.add(Draft { repeat, note: note.into(), ..planned("Họp tuần", 25) });
    let first = a.data().subs(&id).next().unwrap().id.clone();
    a.go(Action::Done { id: first, on: None });
    let next = a.go(Action::Done { id: id.clone(), on: None }).1.made[0].clone();
    assert_eq!(a.data().subs(&next).filter(|s| s.is_open()).count(), 2);
    assert!(!a.task(&next).note.contains("[x]"), "{}", a.task(&next).note);
    for s in a.data().subs(&next) {
        assert!(a.task(&next).note.contains(&format!("^{}", s.id)));
    }
    // Lượt cũ vẫn giữ bước đã tick.
    assert!(a.task(&id).note.contains("[x]"));
}

#[test]
fn missed_turns_fold_into_one_and_keep_an_overdue_deadline() {
    let mut a = app();
    a.on(20);
    let daily = a.add(Draft { repeat: Some(Repeat::every(Every::Day)), ..planned("Tưới cây", 20) });
    let bill = a.add(Draft { repeat: Some(Repeat::every(Every::Day)), deadline: Some(d(22)), ..planned("Hóa đơn", 20) });
    a.on(25);
    a.go(Action::Roll);
    assert_eq!(a.task(&daily).plan, Some(Plan::on(d(25))));
    assert_eq!(a.task(&bill).deadline, Some(d(22)));
    assert_eq!(a.data().tasks.len(), 2);
}

#[test]
fn steps_live_in_the_note() {
    let mut a = app();
    let id = a.add(named("Màn góc ngồi"));
    a.edit(&id, Edit::Note("Ba hướng\n- [ ] Vẽ sơ đồ\n- [x] Chụp ảnh".into()));
    let subs: Vec<Task> = a.data().subs(&id).cloned().collect();
    assert_eq!(subs.len(), 2);
    let done = subs.iter().find(|s| s.title == "Chụp ảnh").unwrap();
    assert!(done.is_done());
    assert_eq!(a.data().completions[&today::completion_id(&done.id)].what, Did::Sub);

    // Tick ngoài thẻ thì dòng trong mô tả đổi theo.
    let open = subs.iter().find(|s| s.title == "Vẽ sơ đồ").unwrap();
    a.go(Action::Done { id: open.id.clone(), on: None });
    assert!(a.task(&id).note.contains("- [x] Vẽ sơ đồ"));

    // Đổi tên ở đâu cũng được.
    a.edit(&open.id, Edit::Title("Vẽ sơ đồ quán".into()));
    assert!(a.task(&id).note.contains("- [x] Vẽ sơ đồ quán"));

    // Xóa dòng thì bước đó vào Thùng rác, và lấy lại được.
    a.edit(&id, Edit::Note("Ba hướng".into()));
    assert_eq!(a.data().subs(&id).count(), 0);
    a.go(Action::Restore { kind: Kind::Task, id: open.id.clone() });
    assert!(a.task(&id).note.contains("Vẽ sơ đồ quán"));
}

/// Một việc có hai bước, và id của từng bước.
fn two_steps(a: &mut App, draft: Draft) -> (Id, Id, Id) {
    let id = a.add(Draft { note: "Mở đầu\n- [ ] Một\n- [ ] Hai\nKết".into(), ..draft });
    let step = |title: &str| a.data().subs(&id).find(|s| s.title == title).unwrap().id.clone();
    let (one, two) = (step("Một"), step("Hai"));
    (id, one, two)
}

#[test]
fn a_deleted_step_comes_back_to_its_place_with_everything_it_had() {
    let mut a = app();
    let (id, one, _) = two_steps(&mut a, named("Việc"));
    a.edit(&one, Edit::Time(Some(15 * 60), None));
    a.go(Action::Done { id: one.clone(), on: None });
    let (note, step) = (a.task(&id).note.clone(), a.task(&one).clone());
    let commit = a.go(Action::Trash { kind: Kind::Task, id: one.clone() }).0;
    assert!(!a.task(&id).note.contains("Một"));
    assert_eq!(a.data().subs(&id).count(), 1);
    a.undo(&commit);
    assert_eq!(a.task(&id).note, note);
    assert_eq!(*a.task(&one), step);
}

#[test]
fn a_step_keeps_its_alarm_while_the_page_is_edited() {
    let mut a = app();
    let (id, one, _) = two_steps(&mut a, named("Việc"));
    a.edit(&one, Edit::Time(Some(15 * 60), None));
    let note = a.task(&id).note.replace("Mở đầu", "Mở đầu\n- [ ] Không").replace("] Một", "] Một mới");
    a.edit(&id, Edit::Note(note));
    let step = a.task(&one);
    assert_eq!((step.title.as_str(), step.plan, step.time), ("Một mới", Some(Plan::on(d(25))), Some(15 * 60)));
}

#[test]
fn a_repeating_step_gets_its_next_line_and_loses_it_on_untick() {
    let mut a = app();
    let (id, one, two) = two_steps(&mut a, named("Việc"));
    a.edit(&one, Edit::Repeat(Some(Repeat::every(Every::Day))));
    let before = a.task(&id).note.clone();
    let ticked = before.replace("- [ ] Một", "- [x] Một");
    a.edit(&id, Edit::Note(ticked.clone()));
    let next = a.data().subs(&id).find(|s| s.from.as_ref() == Some(&one)).unwrap().clone();
    assert_eq!((next.plan, next.is_open()), (Some(Plan::on(d(26))), true));
    let lines = format!("Mở đầu\n- [x] Một ^{one}\n- [ ] Một ^{}\n- [ ] Hai ^{two}\nKết", next.id);
    assert_eq!(a.task(&id).note, lines);

    a.edit(&id, Edit::Note(lines.replace("- [x]", "- [ ]")));
    assert_eq!(a.task(&id).note, before);
    assert_eq!(a.data().subs(&id).count(), 2);
}

#[test]
fn a_new_turn_takes_only_the_open_turn_of_a_repeating_step() {
    let mut a = app();
    let weekly = Some(Repeat::every(Every::Week));
    let (id, one, _) = two_steps(&mut a, Draft { repeat: weekly, ..planned("Họp tuần", 25) });
    a.edit(&one, Edit::Repeat(Some(Repeat::every(Every::Day))));
    a.go(Action::Done { id: one, on: None });
    let next = a.go(Action::Done { id: id.clone(), on: None }).1.made[0].clone();
    assert_eq!(a.data().subs(&next).count(), 2);
    assert_eq!(a.task(&next).note.matches("- [ ] ").count(), 2);

    // Tick nốt lượt cuối ở việc đã xong thì không đẻ thêm lượt nào.
    let last = a.data().subs(&id).find(|s| s.is_open() && s.repeat.is_some()).unwrap().id.clone();
    a.go(Action::Done { id: last, on: None });
    assert_eq!((a.data().subs(&id).count(), a.data().subs(&next).count()), (3, 2));
}

#[test]
fn step_alarms_follow_the_next_turn() {
    let mut a = app();
    a.on(20);
    let weekly = Some(Repeat::every(Every::Week));
    let (id, one, two) = two_steps(&mut a, Draft { repeat: weekly, ..planned("Họp tuần", 20) });
    a.edit(&one, Edit::Time(Some(15 * 60), None));
    a.go(Action::Snooze { id: one.clone(), to: Later::Hour });
    a.edit(&two, Edit::Plan(Some(Plan::on(d(30)))));
    // Lỡ cả tuần: giờ nhắc đã qua đi theo lượt mới, giờ còn ở phía trước thì giữ nguyên.
    a.on(28);
    a.go(Action::Roll);
    assert_eq!((a.task(&id).plan, a.task(&one).plan), (Some(Plan::on(d(27))), Some(Plan::on(d(27)))));
    assert_eq!((a.task(&one).snoozed, a.task(&two).plan), (None, Some(Plan::on(d(30)))));

    a.go(Action::Snooze { id: one, to: Later::Hour });
    let next = a.go(Action::Done { id, on: None }).1.made[0].clone();
    let step = a.data().subs(&next).find(|s| s.title == "Một").unwrap();
    assert_eq!((step.plan, step.time, step.snoozed), (Some(Plan::on(add_days(d(27), 7))), Some(15 * 60), None));
}

#[test]
fn a_step_alarm_rings_even_when_reminders_are_off_by_default() {
    let mut a = app();
    let quiet = Prefs { lead: None, ..a.data().prefs() };
    a.go(Action::Save(vec![quiet.into()]));
    let (id, one, two) = two_steps(&mut a, named("Việc"));
    for t in [&id, &one] {
        a.edit(t, Edit::Time(Some(15 * 60), None));
    }
    a.edit(&two, Edit::Remind(Some(Remind::Off)));
    a.edit(&two, Edit::Time(Some(15 * 60), None));
    let rings = |t: &str| crate::remind::of_task(a.data(), &a.clock, a.task(t));
    assert_eq!((rings(&id), rings(&one), rings(&two)), (None, Some(a.clock.at(d(25), 15 * 60)), None));
}

#[test]
fn moving_a_step_never_asks_whether_to_keep_it() {
    let mut a = app();
    let (_, one, _) = two_steps(&mut a, named("Việc"));
    for day in 25..30 {
        assert_eq!(a.edit(&one, Edit::Plan(Some(Plan::on(d(day))))).cold, None);
    }
}

#[test]
fn saving_the_same_note_changes_nothing() {
    let mut a = app();
    let id = a.add(Draft { note: "- [ ] Một\n- [ ] Hai".into(), ..named("Việc") });
    let note = a.task(&id).note.clone();
    let (commit, reply) = a.go(Action::Edit { ids: vec![id], edits: vec![Edit::Note(note)] });
    assert!(commit.changes.is_empty(), "{:?}", commit.changes);
    assert_eq!(reply.batch, "");
}

#[test]
fn a_step_moves_with_its_task() {
    let mut a = app();
    let id = a.add(Draft { note: "- [ ] Một".into(), ..named("Việc") });
    let folder = Folder { name: "Company A".into(), ..Folder::default() };
    let f = a.go(Action::Save(vec![folder.into()])).1.made[0].clone();
    a.edit(&id, Edit::Place { folder: Some(f.clone()), section: None });
    assert_eq!(a.data().subs(&id).next().unwrap().folder, Some(f));
}

#[test]
fn three_picks_a_day_and_no_more() {
    let mut a = app();
    let ids: Vec<Id> = (0..4).map(|n| a.add(named(&format!("Việc {n}")))).collect();
    for id in &ids[..3] {
        a.go(Action::Pick { task: id.clone(), day: d(25) });
    }
    let fourth = Action::Pick { task: ids[3].clone(), day: d(25) };
    assert_eq!(a.try_go(fourth.clone()).unwrap_err(), Refused::PicksFull);
    // Pick đã xong thì nhường chỗ.
    a.go(Action::Done { id: ids[0].clone(), on: None });
    a.go(fourth);
    assert_eq!(a.task(&ids[3]).plan, Some(Plan::on(d(25))));
}

#[test]
fn someday_drops_the_dates_and_reopen_brings_the_task_back() {
    let mut a = app();
    let id = a.add(Draft { deadline: Some(d(30)), ..planned("Học đàn", 26) });
    a.go(Action::Someday { ids: vec![id.clone()] });
    assert_eq!((a.task(&id).plan, a.task(&id).deadline), (None, None));
    a.go(Action::Reopen { id: id.clone() });
    assert!(a.task(&id).is_open());
}

#[test]
fn dropping_gives_nothing_and_takes_nothing() {
    let mut a = app();
    let id = a.add(named("Mua máy ảnh"));
    a.go(Action::Drop { ids: vec![id.clone()] });
    assert_eq!(progress::xp(a.data()), 0);
    assert!(a.data().completions.is_empty());
}

#[test]
fn trying_for_fifteen_minutes_adds_a_step_for_today() {
    let mut a = app();
    let id = a.add(planned("Viết CV", 20));
    a.go(Action::Thaw { task: id.clone(), how: Thaw::Try });
    let sub = a.data().subs(&id).next().unwrap();
    assert_eq!((sub.plan, sub.effort), (Some(Plan::on(d(25))), Effort::Quarter));
    assert!(a.task(&id).note.contains(&sub.id));
}

#[test]
fn a_habit_counts_every_press_but_earns_once_a_day() {
    let mut a = app();
    let h = a.go(Action::Save(vec![Habit { name: "Uống nước".into(), ..Habit::default() }.into()])).1.made[0].clone();
    let press = Action::Press { habit: h.clone(), amount: Amount::Full, on: None };
    assert_eq!(a.go(press.clone()).1.gains.iter().map(|g| g.0).sum::<i64>(), 10);
    assert_eq!(a.go(press).1.gains.iter().map(|g| g.0).sum::<i64>(), 0);
    assert_eq!(habits::presses(a.data(), &h).count(), 2);
    a.go(Action::Unpress { habit: h.clone(), day: d(25) });
    assert_eq!(habits::presses(a.data(), &h).count(), 1);
}

#[test]
fn pressing_on_a_rest_day_ends_the_rest() {
    let mut a = app();
    let h = a.go(Action::Save(vec![Habit { name: "Chạy".into(), ..Habit::default() }.into()])).1.made[0].clone();
    a.go(Action::Rest { habit: h.clone(), day: d(25), on: true });
    assert!(habits::is_rest(a.data(), &h, d(25)));
    a.go(Action::Press { habit: h.clone(), amount: Amount::Least, on: None });
    assert!(!habits::is_rest(a.data(), &h, d(25)));
}

#[test]
fn a_day_of_a_habit_has_one_log_that_can_be_edited_and_cleared() {
    let mut a = app();
    let h = a.go(Action::Save(vec![Habit { name: "Vẽ".into(), journal: true, ..Habit::default() }.into()])).1.made[0].clone();
    let log = |feel, text: &str| Action::Log { habit: h.clone(), day: d(25), feel, text: text.into() };
    a.go(log(4, "  Vẽ xong **tay**\n"));
    a.go(log(9, "Vẽ xong hai bàn tay"));
    let all = habits::logs(a.data(), &h);
    assert_eq!(all.iter().map(|l| (l.feel, l.text.as_str())).collect::<Vec<_>>(), [(5, "Vẽ xong hai bàn tay")]);
    // Bỏ lần nhấn thì lời đã viết vẫn còn.
    a.go(Action::Press { habit: h.clone(), amount: Amount::Full, on: None });
    a.go(Action::Unpress { habit: h.clone(), day: d(25) });
    assert_eq!(habits::logs(a.data(), &h).len(), 1);
    a.go(log(0, " "));
    assert!(habits::logs(a.data(), &h).is_empty());
}

#[test]
fn a_shown_card_is_noted_once_a_day_until_the_time_changes() {
    let mut a = app();
    let new = Habit { name: "Đọc sách".into(), cue: Cue::times([480]), ..Habit::default() };
    let h = a.go(Action::Save(vec![new.into()])).1.made[0].clone();
    let nudged = |minute: Minute| Action::Nudged { habit: h.clone(), at: app().clock.at(d(25), minute) };
    let at = |a: &App| a.data().nudges.values().map(|n| (n.day, n.at)).collect::<Vec<_>>();
    a.go(nudged(480));
    let first = at(&a);
    assert_eq!(first, [(d(25), a.clock.at(d(25), 480))]);
    assert!(a.go(nudged(480)).0.changes.is_empty() && a.go(nudged(500)).0.changes.is_empty());
    // Sửa tên thì không đếm lại, đổi giờ thì có.
    let habit = |a: &App| a.data().habits[&h].clone();
    a.go(Action::Save(vec![Habit { name: "Đọc".into(), ..habit(&a) }.into()]));
    assert_eq!(habit(&a).cue_at, None);
    a.go(Action::Save(vec![Habit { cue: Cue::times([900]), ..habit(&a) }.into()]));
    assert_eq!(habit(&a).cue_at, Some(a.clock.now));
    assert!(a.go(nudged(480)).0.changes.is_empty(), "thẻ của giờ cũ không đè gì");
    a.go(nudged(900));
    assert_eq!(at(&a), [(d(25), a.clock.at(d(25), 900))]);
    a.go(Action::NudgeAsked { habit: h.clone() });
    a.go(Action::NudgeAgain { habit: h.clone() });
    assert!(habit(&a).cue_asked < habit(&a).cue_at);
    // Xóa hẳn Habit thì dấu thẻ cũng đi, và thẻ tới muộn không làm hỏng cả lượt ghi.
    a.go(Action::Trash { kind: Kind::Habit, id: h.clone() });
    a.clock.now += (TRASH_DAYS + 1) * DAY_MS;
    a.go(Action::Roll);
    assert!(a.data().habits.is_empty() && a.data().nudges.is_empty());
    assert!(a.go(Action::Many(vec![Action::Nudged { habit: "không có".into(), at: 1 }])).0.changes.is_empty());
}

#[test]
fn a_deleted_cue_habit_leaves_its_name() {
    let mut a = app();
    let first = a.go(Action::Save(vec![Habit { name: "Pha cà phê".into(), ..Habit::default() }.into()])).1.made[0].clone();
    let cue = Some(Cue::After(first.clone()));
    let next = a.go(Action::Save(vec![Habit { name: "Đọc sách".into(), cue, ..Habit::default() }.into()])).1.made[0].clone();
    a.go(Action::Trash { kind: Kind::Habit, id: first });
    assert_eq!(habits::cue_text(a.data(), &a.data().habits[&next]), "Sau khi pha cà phê");
}

#[test]
fn pomodoro_runs_work_rest_and_a_long_rest() {
    let mut a = app();
    a.go(Action::PomoStart { task: None, minutes: None });
    let mut seen = vec![];
    for _ in 0..8 {
        let p = a.data().pomo_now().unwrap();
        seen.push((p.kind, p.round));
        a.go(Action::PomoNext);
    }
    use PomoKind::*;
    assert_eq!(seen, [(Work, 1), (Rest, 1), (Work, 2), (Rest, 2), (Work, 3), (Rest, 3), (Work, 4), (Long, 4)]);
    assert_eq!(a.data().pomo_now().map(|p| (p.kind, p.round)), Some((Work, 1)));
}

#[test]
fn a_paused_pomodoro_keeps_its_time() {
    let mut a = app();
    a.go(Action::PomoStart { task: None, minutes: None });
    a.clock.now += 5 * MINUTE_MS;
    a.go(Action::PomoPause);
    let left = a.data().pomo_now().unwrap().left;
    a.clock.now += HOUR_MS;
    a.go(Action::PomoResume);
    let p = a.data().pomo_now().unwrap();
    assert_eq!(p.ends, Some(a.clock.now + left));
}

#[test]
fn a_chosen_length_is_kept_through_pauses_and_later_rounds() {
    let mut a = app();
    a.go(Action::PomoStart { task: None, minutes: Some(45) });
    let p = a.data().pomo_now().unwrap().clone();
    assert_eq!((p.length, p.ends), (45 * MINUTE_MS, Some(a.clock.now + 45 * MINUTE_MS)));
    a.clock.now += 10 * MINUTE_MS;
    a.go(Action::PomoPause);
    a.clock.now += HOUR_MS;
    a.go(Action::PomoResume);
    a.clock.now = a.data().pomo_now().unwrap().ends.unwrap();
    let (over, next) = pomo_over(a.data(), a.clock.now).unwrap();
    assert_eq!(over, PomoKind::Work);
    a.go(next);
    let done = &a.data().pomos[&p.id];
    assert_eq!((done.length, done.full), (45 * MINUTE_MS, true));
    // Hết giờ nghỉ, rồi bấm bắt đầu mà không chọn lại: vẫn 45 phút.
    a.go(Action::PomoNext);
    assert_eq!(a.data().pomo_now().unwrap().length, 45 * MINUTE_MS);
    a.go(Action::PomoStop);
    a.go(Action::PomoStart { task: None, minutes: None });
    assert_eq!(a.data().pomo_now().unwrap().length, 45 * MINUTE_MS);
}

#[test]
fn a_silly_length_is_pulled_back_into_range() {
    let mut a = app();
    for (asked, got) in [(0, 5), (5, 5), (180, 180), (999, 180)] {
        a.go(Action::PomoStart { task: None, minutes: Some(asked) });
        assert_eq!(a.data().pomo_now().unwrap().length, got * MINUTE_MS, "{asked}");
    }
    assert_eq!([(25, true), (180, true), (25, false), (5, false), (7, false)].map(|(now, up)| pomo_step(now, up)), [30, 180, 20, 5, 5]);
}

#[test]
fn counting_up_earns_a_rest_as_long_as_the_work() {
    let mut a = app();
    a.go(Action::FlowStart { task: None });
    a.clock.now += 47 * MINUTE_MS;
    let p = a.data().pomo_now().unwrap().clone();
    assert_eq!((p.kind, p.worked(a.clock.now) / MINUTE_MS), (PomoKind::Flow, 47));
    assert_eq!(pomo_over(a.data(), a.clock.now), None);
    a.go(Action::PomoNext);
    let rest = a.data().pomo_now().unwrap();
    assert_eq!((rest.kind, rest.length), (PomoKind::Rest, 9 * MINUTE_MS));
    assert_eq!([0, 10, 60, 600].map(|m| flow_rest(m * MINUTE_MS)), [3, 3, 12, 30]);
}

#[test]
fn a_pause_does_not_count_as_work() {
    let mut a = app();
    a.go(Action::FlowStart { task: None });
    a.clock.now += 20 * MINUTE_MS;
    a.go(Action::PomoPause);
    a.clock.now += HOUR_MS;
    assert_eq!(a.data().pomo_now().unwrap().worked(a.clock.now) / MINUTE_MS, 20);
    a.go(Action::PomoResume);
    a.clock.now += 5 * MINUTE_MS;
    let id = a.data().pomo_now().unwrap().id.clone();
    a.go(Action::PomoStop);
    a.clock.now += HOUR_MS;
    // Đã dừng thì con số không tăng nữa.
    assert_eq!(a.data().pomos[&id].worked(a.clock.now) / MINUTE_MS, 25);
}

#[test]
fn counting_up_forgotten_overnight_stops_by_itself() {
    let mut a = app();
    a.go(Action::FlowStart { task: None });
    a.clock.now += (FLOW_MOST as i64 + 1) * MINUTE_MS;
    let (over, next) = pomo_over(a.data(), a.clock.now).unwrap();
    assert_eq!((over, next), (PomoKind::Flow, Action::PomoStop));
}

#[test]
fn an_old_start_message_without_a_length_still_reads() {
    let old: Action = serde_json::from_str(r#"{"pomo_start":{"task":null}}"#).unwrap();
    assert_eq!(old, Action::PomoStart { task: None, minutes: None });
}

#[test]
fn a_round_can_change_its_task_or_drop_it() {
    let mut a = app();
    let (one, two) = (a.add(named("Vẽ")), a.add(named("Viết")));
    assert_eq!(a.try_go(Action::PomoTask { task: Some(one.clone()) }).unwrap_err(), Refused::Missing);
    a.go(Action::PomoStart { task: Some(one), minutes: None });
    let was = a.data().pomo_now().unwrap().clone();
    a.go(Action::PomoTask { task: Some(two.clone()) });
    assert_eq!(a.data().pomo_now().unwrap(), &Pomo { task: Some(two.clone()), ..was.clone() });
    assert_eq!(a.task(&two).touched_at, Some(a.clock.now));
    a.go(Action::PomoTask { task: None });
    assert_eq!(a.data().pomo_now().unwrap(), &Pomo { task: None, ..was });
}

#[test]
fn the_rest_remembers_the_task_but_the_next_round_drops_it_once_done() {
    let mut a = app();
    let t = a.add(named("Vẽ"));
    a.go(Action::PomoStart { task: Some(t.clone()), minutes: None });
    a.go(Action::PomoNext);
    assert_eq!(a.data().pomo_now().unwrap().task.as_ref(), Some(&t));
    a.go(Action::Done { id: t.clone(), on: None });
    assert_eq!(a.data().pomo_now().unwrap().task, Some(t));
    a.go(Action::PomoNext);
    assert_eq!(a.data().pomo_now().map(|p| (p.kind, p.task.clone())), Some((PomoKind::Work, None)));
}

#[test]
fn two_open_rounds_from_two_devices_end_together() {
    let mut a = app();
    a.go(Action::PomoStart { task: None, minutes: Some(15) });
    let other = Pomo { id: "máy kia".into(), created: Some(1), round: 1, length: MINUTE_MS, ends: Some(a.clock.now), ..Pomo::default() };
    a.go(Action::Save(vec![other.into()]));
    // Lượt mới bấm là lượt đang chạy, lượt cũ hết giờ thì không báo gì.
    assert_eq!(pomo_over(a.data(), a.clock.now), None);
    a.clock.now += 15 * MINUTE_MS;
    let (_, next) = pomo_over(a.data(), a.clock.now).unwrap();
    a.go(next);
    assert_eq!(a.data().pomos.values().filter(|p| p.ended.is_none()).count(), 1);
    a.clock.now += 5 * MINUTE_MS;
    assert_eq!(pomo_over(a.data(), a.clock.now), Some((PomoKind::Rest, Action::PomoStop)));
    a.go(Action::PomoStop);
    assert_eq!(pomo_over(a.data(), a.clock.now), None);
}

#[test]
fn the_first_day_has_samples_that_clear_in_one_undoable_step() {
    let mut a = app();
    let hello = Action::Welcome { name: "Bạn".into(), face: "meo".into(), hue: Hue::Sky, photo: None, samples: true, lang: None };
    a.go(hello);
    assert_eq!(a.data().open_tasks().count(), 6);
    assert_eq!((a.data().live_habits().len(), a.data().boards.len(), a.data().board_items.len()), (3, 1, 2));
    let mine = a.add(named("Việc của mình"));
    let (commit, _) = a.go(Action::ClearSamples);
    assert_eq!(a.data().open_tasks().map(|t| &t.id).collect::<Vec<_>>(), [&mine]);
    assert_eq!(a.data().live_habits().len(), 3);
    assert!(a.data().me().samples_settled);
    a.undo(&commit);
    assert_eq!(a.data().open_tasks().count(), 7);
}

#[test]
fn newcomers_keep_the_language_they_were_greeted_in_and_old_data_stays_vietnamese() {
    let hello = |lang| Action::Welcome { name: "An".into(), face: "meo".into(), hue: Hue::Sky, photo: None, samples: false, lang };
    let mut new = app();
    assert_eq!(new.data().lang(Lang::En), Lang::En);
    new.go(hello(Some(Lang::En)));
    assert_eq!(new.data().lang(Lang::Vi), Lang::En);
    // Dữ liệu có từ trước khi app hỏi ngôn ngữ thì không có ô nào nói về nó.
    let mut old = app();
    old.go(hello(None));
    assert_eq!(old.data().lang(Lang::En), Lang::Vi);
}

#[test]
fn the_last_board_folder_cannot_go() {
    let mut a = app();
    let folder = |name: &str| Record::from(BoardFolder { name: name.into(), ..BoardFolder::default() });
    let one = a.go(Action::Save(vec![folder("Một")])).1.made[0].clone();
    let trash = |id: &Id| Action::Trash { kind: Kind::BoardFolder, id: id.clone() };
    assert_eq!(a.try_go(trash(&one)).unwrap_err(), Refused::LastBoardFolder);
    let two = a.go(Action::Save(vec![folder("Hai")])).1.made[0].clone();
    let b = a.go(Action::Save(vec![Board { folder: one.clone(), ..Board::default() }.into()])).1.made[0].clone();
    a.go(trash(&one));
    assert_eq!(a.data().boards[&b].folder, two);
}

#[test]
fn a_board_note_becomes_a_task_without_losing_its_place() {
    let mut a = app();
    let item = BoardItem { board: "b".into(), text: "Gọi quán\nhỏi giờ mở cửa".into(), x: 40.0, ..BoardItem::default() };
    let id = a.go(Action::Save(vec![item.into()])).1.made[0].clone();
    a.go(Action::NotesToTasks { items: vec![id.clone()] });
    let item = &a.data().board_items[&id];
    assert_eq!((item.kind, item.x), (ItemKind::Task, 40.0));
    let t = a.task(item.task.as_ref().unwrap());
    assert_eq!((t.title.as_str(), t.note.as_str()), ("Gọi quán", "hỏi giờ mở cửa"));
}

#[test]
fn trash_empties_itself_after_thirty_days() {
    let mut a = app();
    let id = a.add(Draft { note: "- [ ] Một".into(), ..named("Việc") });
    a.go(Action::Trash { kind: Kind::Task, id: id.clone() });
    assert_eq!(bin(a.data()).len(), 1);
    a.clock.now += (TRASH_DAYS - 1) * DAY_MS;
    a.go(Action::Roll);
    assert_eq!(a.data().tasks.len(), 2);
    a.clock.now += 2 * DAY_MS;
    a.go(Action::Roll);
    assert!(a.data().tasks.is_empty());
}

#[test]
fn manual_order_puts_a_task_where_it_was_dropped() {
    let mut a = app();
    let ids: Vec<Id> = ["c", "b", "a"].map(|n| a.add(named(n))).into();
    assert_eq!(a.seen(Place::Inbox, Group::Section), "abc");
    a.drop_at(&ids[0], Some(&ids[1]), Place::Inbox, Group::Section);
    assert_eq!(a.seen(Place::Inbox, Group::Section), "acb");
    a.drop_at(&ids[2], None, Place::Inbox, Group::Section);
    assert_eq!(a.seen(Place::Inbox, Group::Section), "cba");
    a.add(named("mới"));
    assert_eq!(a.seen(Place::Inbox, Group::Section), "mớicba");
}

impl App {
    /// Tên các việc đang thấy, mỗi nhóm cách nhau một dấu `|`.
    fn seen(&self, place: Place, group: Group) -> String {
        let lanes = list::lanes(self.data(), &self.clock, &View { place, group, ..View::default() });
        let names = |l: &list::Lane| l.tasks.iter().map(|t| t.title.clone()).collect::<String>();
        lanes.iter().filter(|l| !l.tasks.is_empty()).map(names).collect::<Vec<_>>().join("|")
    }

    fn drop_at(&mut self, id: &str, before: Option<&Id>, place: Place, group: Group) -> Commit {
        self.go(Action::Reorder { id: id.into(), before: before.cloned(), place, group }).0
    }

    fn folder(&mut self, name: &str) -> Id {
        self.go(Action::Save(vec![Folder { name: name.into(), ..Folder::default() }.into()])).1.made[0].clone()
    }
}

#[test]
fn dropping_where_the_app_sorts_keeps_what_was_seen_and_undoes_in_one_step() {
    let mut a = app();
    let add = |a: &mut App, title: &str, priority| a.add(Draft { priority, ..named(title) });
    let low = add(&mut a, "l", Priority::Low);
    let (h1, _) = (add(&mut a, "h", Priority::High), add(&mut a, "m", Priority::Medium));
    assert_eq!(a.seen(Place::Inbox, Group::Section), "hml");
    let commit = a.drop_at(&low, Some(&h1), Place::Inbox, Group::Section);
    assert_eq!(a.seen(Place::Inbox, Group::Section), "lhm");
    assert_eq!(list::sort_of(a.data(), &Place::Inbox), Sort::Manual);
    a.undo(&commit);
    assert_eq!(a.seen(Place::Inbox, Group::Section), "hml");
    assert_eq!(list::sort_of(a.data(), &Place::Inbox), Sort::Priority);
}

#[test]
fn a_filter_or_a_group_does_not_change_the_order_kept_for_the_place() {
    let mut a = app();
    let add = |a: &mut App, title: &str, priority| a.add(Draft { priority, ..named(title) });
    let ids = [("d", Priority::Low), ("c", Priority::High), ("b", Priority::Low), ("a", Priority::High)].map(|(t, p)| add(&mut a, t, p));
    assert_eq!(a.seen(Place::Inbox, Group::Priority), "ac|bd");
    // Kéo trong nhóm Low: nhóm High đứng yên.
    a.drop_at(&ids[0], Some(&ids[2]), Place::Inbox, Group::Priority);
    assert_eq!(a.seen(Place::Inbox, Group::Priority), "ac|db");
    assert_eq!(a.seen(Place::Inbox, Group::Section), "acdb");
}

#[test]
fn every_place_keeps_its_own_way_of_sorting() {
    let mut a = app();
    let f = a.folder("Nhà");
    let there = |title: &str| Draft { folder: Some(f.clone()), ..named(title) };
    let ids = ["c", "b", "a"].map(|t| a.add(there(t)));
    let here = ["z", "y"].map(|t| a.add(named(t)));
    let at = Place::Folder(f.clone());
    a.drop_at(&ids[0], Some(&ids[2]), at.clone(), Group::Section);
    assert_eq!((list::sort_of(a.data(), &at), list::sort_of(a.data(), &Place::Inbox)), (Sort::Manual, Sort::Priority));
    // All cho thấy đúng thứ tự của từng thư mục, và kéo ở đó cũng là xếp thư mục đó.
    assert_eq!(a.seen(Place::All, Group::Section), "yz|cab");
    assert_eq!(list::sort_here(a.data(), &Place::All, Group::Section), None);
    a.drop_at(&ids[1], Some(&ids[2]), Place::All, Group::Section);
    assert_eq!(a.seen(at.clone(), Group::Section), "cba");
    // Nhóm kiểu khác trong All thì có thứ tự riêng, không làm xáo thư mục nào.
    a.drop_at(&here[0], Some(&ids[1]), Place::All, Group::None);
    assert!(a.seen(Place::All, Group::None).contains("zb"));
    assert_eq!(a.seen(at.clone(), Group::Section), "cba");
    a.go(Action::SortBy { place: Place::All, group: Group::Section, sort: Sort::Name });
    assert_eq!(a.seen(Place::All, Group::Section), "yz|abc");
    assert_eq!(list::sort_here(a.data(), &Place::All, Group::Section), Some(Sort::Name));
}

#[test]
fn today_has_its_own_order_and_picks_are_ordered_apart() {
    let mut a = app();
    let ids = ["e", "d", "c", "b", "a"].map(|t| a.add(planned(t, 25)));
    for i in [4, 3] {
        a.go(Action::Pick { task: ids[i].clone(), day: d(25) });
    }
    assert_eq!(a.seen(Place::Today, Group::Section), "ab|cde");
    let inbox = a.seen(Place::Inbox, Group::Section);
    a.drop_at(&ids[0], Some(&ids[1]), Place::Today, Group::Section);
    assert_eq!(a.seen(Place::Today, Group::Section), "ab|ced");
    a.drop_at(&ids[3], Some(&ids[4]), Place::Today, Group::Section);
    assert_eq!(a.seen(Place::Today, Group::Section), "ba|ced");
    assert_eq!(a.seen(Place::Inbox, Group::Section), inbox);
    a.add(planned("mới", 25));
    assert_eq!(a.seen(Place::Today, Group::Section), "ba|mớiced");
}

#[test]
fn ties_and_worn_out_numbers_are_numbered_again() {
    let mut a = app();
    let ids = ["c", "b", "a"].map(|t| a.add(named(t)));
    a.go(Action::SortBy { place: Place::Inbox, group: Group::Section, sort: Sort::Manual });
    assert_eq!(a.seen(Place::Inbox, Group::Section), "abc");
    // Đổi chỗ hai việc trên cùng trăm lần: khoảng giữa hai số cứ chia đôi mãi thì cũng hết.
    for i in 0..101 {
        a.drop_at(&ids[1 + i % 2], Some(&ids[0]), Place::Inbox, Group::Section);
    }
    assert_eq!(a.seen(Place::Inbox, Group::Section), "abc");
    let same: Vec<Record> = ids.iter().map(|id| Task { order: 5.0, ..a.task(id).clone() }.into()).collect();
    a.go(Action::Save(same));
    a.drop_at(&ids[0], Some(&ids[1]), Place::Inbox, Group::Section);
    let seen = a.seen(Place::Inbox, Group::Section);
    assert!(seen.contains("cb"), "{seen}");
}

#[test]
fn sections_go_where_they_are_dropped_and_only_among_their_own() {
    let mut a = app();
    let f = a.folder("Nhà");
    // Section đầu tiên của mỗi thư mục đều mang số 0, và bản cũ có khi còn trùng số nhau.
    let new = |name: &str, folder: Option<&Id>, order| Section { name: name.into(), folder: folder.cloned(), order, ..Section::default() }.into();
    let all = vec![new("a", None, 0.0), new("b", None, 0.0), new("c", None, 1.0), new("x", Some(&f), 0.0), new("y", Some(&f), 1.0)];
    let ids = a.go(Action::Save(all)).1.made;
    let names = |a: &App, folder: Option<&str>| a.data().sections_of(folder).iter().map(|s| s.name.clone()).collect::<String>();
    assert_eq!(names(&a, None).len(), 3);
    a.go(Action::ReorderSection { id: ids[2].clone(), before: Some(ids[1].clone()) });
    assert!(names(&a, None).contains("cb"));
    let (commit, _) = a.go(Action::ReorderSection { id: ids[2].clone(), before: None });
    assert!(names(&a, None).ends_with('c'));
    a.undo(&commit);
    assert!(names(&a, None).contains("cb"));
    assert_eq!(names(&a, Some(&f)), "xy");
}

#[test]
fn a_dock_keeps_the_order_it_was_dragged_into() {
    let mut a = app();
    let ids = a.go(Action::Save(["a", "b", "c"].map(|n| Folder { name: n.into(), ..Folder::default() }.into()).to_vec())).1.made;
    let names = |a: &App| a.data().live_folders().iter().map(|f| f.name.clone()).collect::<String>();
    let (commit, _) = a.go(Action::Arrange { kind: Kind::Folder, ids: vec![ids[2].clone(), ids[0].clone(), ids[1].clone()] });
    assert_eq!(names(&a), "cab");
    // Thứ vừa bị xóa ở máy khác thì bỏ qua, và chỉ ghi số của thứ thật sự đổi chỗ.
    assert_eq!(commit.changes.len(), 2);
    a.go(Action::Arrange { kind: Kind::Folder, ids: vec![ids[1].clone(), "không có".into(), ids[2].clone(), ids[0].clone()] });
    assert_eq!(names(&a), "bca");
    let boards = a.go(Action::Save(["x", "y"].map(|n| Board { name: n.into(), folder: "f".into(), ..Board::default() }.into()).to_vec())).1.made;
    a.go(Action::Arrange { kind: Kind::Board, ids: vec![boards[1].clone(), boards[0].clone()] });
    assert_eq!(a.data().boards_in("f").iter().map(|b| b.name.as_str()).collect::<String>(), "yx");
}

#[test]
fn a_folder_on_the_cloud_shares_every_board_it_holds() {
    let mut a = app();
    let folders = a.go(Action::Save(["f", "g"].map(|id| BoardFolder { id: id.into(), order: if id == "f" { 0.0 } else { 1.0 }, ..BoardFolder::default() }.into()).to_vec()));
    assert_eq!(folders.0.touched.len(), 2);
    let board = |id: &str, folder: &str| Board { id: id.into(), folder: folder.into(), ..Board::default() };
    let cloud = |a: &App| ["x", "y", "z"].map(|id| a.data().boards.get(id).is_some_and(|b| b.cloud));
    let set = |kind, id: &str, on| Action::Cloud { kind, id: id.into(), on };
    a.go(Action::Save(vec![board("x", "f").into(), board("z", "g").into()]));
    assert_eq!(cloud(&a), [false; 3]);
    a.go(set(Kind::BoardFolder, "f", true));
    // Board thêm vào sau, hay kéo từ thư mục khác sang, cũng lên theo.
    a.go(Action::Save(vec![board("y", "f").into()]));
    assert_eq!(cloud(&a), [true, true, false]);
    a.go(Action::Save(vec![board("z", "f").into()]));
    assert_eq!(cloud(&a), [true; 3]);
    // Giữ riêng một board ở máy này thì thư mục thôi tự đưa board mới lên, các board khác vẫn ở trên cloud.
    a.go(set(Kind::Board, "x", false));
    assert!(!a.data().board_folders["f"].cloud);
    assert_eq!(cloud(&a), [false, true, true]);
    // Bản nhân đôi của một board trên cloud thì đợi người dùng tự đưa lên.
    a.go(Action::Save(vec![Board { id: "copy".into(), created: None, ..a.data().boards["y"].clone() }.into()]));
    assert!(!a.data().boards["copy"].cloud);
}

#[test]
fn deleting_a_folder_never_puts_its_boards_on_the_cloud() {
    let mut a = app();
    let folder = |id: &str, order| BoardFolder { id: id.into(), order, ..BoardFolder::default() }.into();
    a.go(Action::Save(vec![folder("f", 0.0), folder("g", 1.0)]));
    a.go(Action::Save(vec![Board { id: "x".into(), folder: "g".into(), ..Board::default() }.into()]));
    a.go(Action::Cloud { kind: Kind::BoardFolder, id: "f".into(), on: true });
    a.go(Action::Trash { kind: Kind::BoardFolder, id: "g".into() });
    let x = &a.data().boards["x"];
    assert_eq!((x.folder.as_str(), x.cloud, a.data().board_folders["f"].cloud), ("f", false, false));
}

#[test]
fn two_devices_choosing_for_two_places_both_win() {
    let sort = |place| Action::SortBy { place, group: Group::Section, sort: Sort::Manual };
    let (mut a, mut b) = (app(), app());
    b.ledger = Ledger::new("hai");
    let (from_a, _) = a.go(sort(Place::Inbox));
    let (from_b, _) = b.go(sort(Place::Today));
    a.ledger.merge(a.clock.now, from_b.changes);
    b.ledger.merge(b.clock.now, from_a.changes);
    for d in [a.data(), b.data()] {
        assert_eq!([Place::Inbox, Place::Today].map(|p| list::sort_of(d, &p)), [Sort::Manual; 2]);
    }
}

#[test]
fn doing_it_yesterday_counts_for_yesterday() {
    let mut a = app();
    let id = a.add(named("Gọi cho mẹ"));
    a.go(Action::Done { id: id.clone(), on: Some(d(24)) });
    assert_eq!(a.data().completions[&today::completion_id(&id)].day, d(24));
}

#[test]
fn saving_a_note_keeps_its_pictures_and_files() {
    let mut a = app();
    let note = "Xem ảnh\n![Góc quán](media:m1)\n[[Báo giá v2|PDF|media:m9]]";
    let id = a.add(Draft { note: note.into(), ..named("Đi xem quán") });
    assert_eq!(a.data().tasks[&id].note, note);
    a.edit(&id, Edit::Note(format!("{note}\nthêm chữ")));
    assert_eq!(crate::note::cover(&a.data().tasks[&id].note).as_deref(), Some("media:m1"));
    assert!(a.data().tasks[&id].note.contains("[[Báo giá v2|PDF|media:m9]]"));
}
