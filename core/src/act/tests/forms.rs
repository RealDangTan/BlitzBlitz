//! Ghi chú và đếm ngày: đổi qua lại, không bao giờ xong, và ghi chú kiểu cũ thành Task.

use super::*;
use crate::ledger::Stored;
use crate::list::{Key, Place, View};
use crate::remind;

fn note(title: &str) -> Draft {
    Draft { form: Form::Note, hue: Some(Hue::Pink), ..named(title) }
}

fn yearly(day: Day) -> Count {
    Count { again: Again::Year, ahead: Some(0), ..Count::on(day) }
}

fn all_of(id: &str) -> Vec<Id> {
    vec![id.into()]
}

#[test]
fn a_new_note_or_countdown_needs_nothing_else() {
    let mut a = app();
    let n = a.add(note(""));
    assert_eq!((a.task(&n).title.as_str(), a.task(&n).form, a.task(&n).paper()), ("Ghi chú", Form::Note, Hue::Pink));
    let c = a.add(Draft { form: Form::Count, time: Some(600), ..planned("Cưới", 31) });
    let t = a.task(&c);
    assert_eq!((t.plan, t.time, t.counting().unwrap().day), (None, Some(600), d(31)));
    let blank = a.add(Draft { form: Form::Count, ..Draft::default() });
    assert_eq!((a.task(&blank).title.as_str(), a.task(&blank).counting().unwrap().day), ("Đếm ngày", d(25)));
    let step = a.add(Draft { parent: Some(n), form: Form::Note, ..named("Bước") });
    assert_eq!(a.task(&step).form, Form::Todo);
}

#[test]
fn ready_made_occasions_can_be_added_as_they_are() {
    let mut a = app();
    let day = a.clock.today();
    for p in crate::count::presets(day) {
        let id = a.add(p.draft());
        assert_eq!((a.task(&id).title.as_str(), a.task(&id).paper(), a.task(&id).counting()), (p.title, p.hue, Some(&p.count)));
    }
}

#[test]
fn a_note_is_never_done() {
    let mut a = app();
    let id = a.add(Draft { repeat: Some(Repeat::every(Every::Day)), ..note("Mật khẩu wifi") });
    let before = a.task(&id).clone();
    let c = a.add(Draft { form: Form::Count, count: Some(yearly(d(25)).into()), ..named("Giáng sinh") });
    for id in [&id, &c] {
        let (commit, reply) = a.go(Action::Many(vec![
            Action::Done { id: id.clone(), on: None },
            Action::Someday { ids: all_of(id) },
            Action::Drop { ids: all_of(id) },
            Action::Pick { task: id.clone(), day: d(25) },
        ]));
        assert_eq!((commit.changes, reply), (vec![], Reply::default()));
    }
    assert_eq!((a.task(&id), progress::xp(a.data())), (&before, 0));
}

#[test]
fn the_steps_of_a_note_still_tick_repeat_and_remind() {
    let mut a = app();
    let id = a.add(Draft { note: "Đồ đi Đà Lạt\n- [ ] Áo ấm\n- [ ] Sạc".into(), ..note("Chuyến đi") });
    let subs: Vec<Id> = a.data().subs(&id).map(|s| s.id.clone()).collect();
    assert_eq!(subs.len(), 2);
    assert!(subs.iter().all(|s| a.data().is_active(a.task(s))));
    a.edit(&subs[0], Edit::Repeat(Some(Repeat::every(Every::Day))));
    a.go(Action::Done { id: subs[0].clone(), on: None });
    assert!(a.data().completions.values().any(|c| c.what == Did::Sub && c.of == subs[0]));
    assert_eq!(a.data().subs(&id).count(), 3);
    assert!(a.task(&id).note.contains("- [x]"));
    a.edit(&subs[1], Edit::Plan(Some(Plan::on(d(26)))));
    a.edit(&subs[1], Edit::Time(Some(600), None));
    assert_eq!(a.data().sub_alarms(a.task(&id)), 1);
    assert!(remind::of_task(a.data(), &a.clock, a.task(&subs[1])).is_some());
}

#[test]
fn a_note_is_ordered_by_hand_among_the_tasks() {
    let mut a = app();
    let ids = [named("c"), Draft { form: Form::Count, ..named("đếm") }, note("b"), named("a")].map(|draft| a.add(draft));
    assert_eq!(a.seen(Place::Inbox, Group::Section), "abđếmc");
    a.drop_at(&ids[0], Some(&ids[2]), Place::Inbox, Group::Section);
    assert_eq!(a.seen(Place::Inbox, Group::Section), "acbđếm");
    a.drop_at(&ids[2], Some(&ids[3]), Place::Inbox, Group::Section);
    assert_eq!(a.seen(Place::Inbox, Group::Section), "bacđếm");
    a.drop_at(&ids[3], None, Place::Inbox, Group::Section);
    assert_eq!(a.seen(Place::Inbox, Group::Section), "bcđếma");
}

/// Tên mọi thứ trong một nơi theo số thứ tự của chúng: việc, ghi chú, và ảnh.
fn in_order(a: &App, place: Place) -> String {
    let tasks = list::lanes(a.data(), &a.clock, &View { place: place.clone(), ..View::default() }).into_iter().flat_map(|l| l.tasks).collect::<Vec<_>>();
    let all = list::with_media(a.data(), &place, &tasks, a.data().media_of(place.folder()));
    let name = |x: &list::Item| match x {
        list::Item::Task(t) => t.title.clone(),
        list::Item::Media(m) => m.text.clone(),
    };
    all.iter().map(name).collect()
}

fn photo(text: &str, order: f64) -> Record {
    Memo { text: text.into(), src: "media:m".into(), label: "JPG".into(), order, ..Memo::default() }.into()
}

#[test]
fn a_picture_is_ordered_by_hand_among_the_tasks() {
    let mut a = app();
    let ids = ["b", "a"].map(|t| a.add(named(t)));
    let pics = a.go(Action::Save(vec![photo("X", 0.0), photo("Y", 1.0)])).1.made;
    assert_eq!(in_order(&a, Place::Inbox), "abXY", "app tự xếp thì ảnh đứng sau mọi việc");
    // Kéo ảnh vào giữa hai việc: những thứ khác giữ nguyên thứ tự đang thấy, và một lần hoàn tác là về hết.
    let commit = a.drop_at(&pics[0], Some(&ids[0]), Place::Inbox, Group::Section);
    assert_eq!(in_order(&a, Place::Inbox), "aXbY");
    assert_eq!(list::sort_of(a.data(), &Place::Inbox), list::Sort::Manual);
    a.undo(&commit);
    assert_eq!(in_order(&a, Place::Inbox), "abXY");
    a.drop_at(&pics[0], Some(&ids[0]), Place::Inbox, Group::Section);
    // Việc cũng đứng được trước hay sau một ảnh.
    a.drop_at(&ids[1], Some(&pics[1]), Place::Inbox, Group::Section);
    assert_eq!(in_order(&a, Place::Inbox), "XbaY");
    a.drop_at(&pics[0], None, Place::Inbox, Group::Section);
    assert_eq!(in_order(&a, Place::Inbox), "baYX");
    a.add(named("mới"));
    assert_eq!(in_order(&a, Place::Inbox), "mớibaYX");
}

#[test]
fn a_picture_can_be_ordered_in_a_folder_seen_from_all_but_not_in_today() {
    let mut a = app();
    let f = a.folder("Nhà");
    let task = a.add(Draft { folder: Some(f.clone()), ..named("a") });
    let Record::Memo(m) = photo("X", 5.0) else { unreachable!() };
    let pic = a.go(Action::Save(vec![Memo { folder: Some(f.clone()), ..m }.into()])).1.made[0].clone();
    a.drop_at(&pic, Some(&task), Place::All, Group::Section);
    assert_eq!(in_order(&a, Place::Folder(f)), "Xa");
    let act = |id: &Id| Action::Reorder { id: id.clone(), before: None, place: Place::Today, group: Group::Section };
    assert_eq!(a.try_go(act(&pic)).unwrap_err(), Refused::Missing);
}

#[test]
fn a_picture_without_a_section_brings_its_own_group() {
    let mut a = app();
    a.go(Action::Save(vec![Section { name: "Long-term".into(), ..Section::default() }.into()]));
    let keys = |a: &App, group| list::lanes(a.data(), &a.clock, &View { group, ..View::default() }).into_iter().map(|l| l.key).collect::<Vec<_>>();
    assert_eq!(keys(&a, Group::Section).len(), 1);
    a.go(Action::Save(vec![photo("X", 0.0)]));
    assert_eq!(keys(&a, Group::Section)[0], Key::Loose(None));
    assert_eq!(keys(&a, Group::Section).len(), 2);
    assert!(!keys(&a, Group::Priority).contains(&Key::Loose(None)));
}

#[test]
fn a_note_stays_out_of_the_focus_of_the_day() {
    let mut a = app();
    let id = a.add(Draft { deadline: Some(d(25)), form: Form::Note, ..planned("Nhớ mang ô", 25) });
    let kept = [Key::Picks, Key::Due, Key::Today, Key::Carried].map(|k| k.keeps(a.task(&id), d(25)));
    assert_eq!(kept, [false, false, true, false]);
}

#[test]
fn turning_into_a_note_and_back_keeps_everything() {
    let mut a = app();
    let id = a.add(Draft { priority: Priority::High, time: Some(600), note: "- [ ] Bước".into(), ..planned("Vẽ logo", 26) });
    let before = a.task(&id).clone();
    a.edit(&id, Edit::Form(Form::Note));
    assert!(!a.task(&id).is_open() && a.data().is_shown(a.task(&id)));
    a.edit(&id, Edit::Hue(Some(Hue::Mint)));
    a.edit(&id, Edit::Form(Form::Todo));
    assert_eq!(a.task(&id), &Task { hue: Some(Hue::Mint), touched_at: a.task(&id).touched_at, ..before });
}

#[test]
fn a_done_task_turned_into_a_note_is_open_again() {
    let mut a = app();
    let id = a.add(named("Ý tưởng"));
    a.go(Action::Done { id: id.clone(), on: None });
    let (commit, _) = a.go(Action::Edit { ids: all_of(&id), edits: vec![Edit::Form(Form::Note)] });
    assert_eq!((a.task(&id).done_at, a.data().completions.len()), (None, 0));
    a.undo(&commit);
    assert!(a.task(&id).is_done());
    let later = a.add(named("Để sau"));
    a.go(Action::Someday { ids: all_of(&later) });
    a.edit(&later, Edit::Form(Form::Note));
    assert!(a.data().is_shown(a.task(&later)));
}

#[test]
fn choosing_a_count_makes_a_countdown_but_never_out_of_a_step() {
    let mut a = app();
    let id = a.add(planned("Sinh nhật Linh", 30));
    a.edit(&id, Edit::Form(Form::Count));
    assert_eq!(a.task(&id).counting(), Some(&Count::on(d(30))));
    a.edit(&id, Edit::Form(Form::Todo));
    assert_eq!((a.task(&id).counting(), a.task(&id).plan), (None, Some(Plan::on(d(30)))));
    a.edit(&id, Edit::Count(yearly(d(28))));
    assert_eq!(a.task(&id).reading(d(25)).unwrap().line, "Còn tới 28/12");
    let step = a.add(Draft { parent: Some(id), ..named("Mua quà") });
    a.go(Action::Edit { ids: all_of(&step), edits: vec![Edit::Form(Form::Note), Edit::Count(yearly(d(28)))] });
    assert_eq!((a.task(&step).form, a.task(&step).count.is_none()), (Form::Todo, true));
}

#[test]
fn putting_off_a_countdown_reminder_does_not_move_its_day() {
    let mut a = app();
    let id = a.add(Draft { form: Form::Count, count: Some(yearly(d(25)).into()), ..named("Giáng sinh") });
    a.go(Action::Snooze { id: id.clone(), to: Later::Tomorrow });
    assert_eq!((a.task(&id).plan, a.task(&id).counting().unwrap().day), (None, d(25)));
    assert_eq!(remind::of_task(a.data(), &a.clock, a.task(&id)), Some(a.clock.at(d(26), 9 * 60)));
    a.edit(&id, Edit::Count(Count { look: CountLook::Dots, ..yearly(d(25)) }));
    assert!(a.task(&id).snoozed.is_some());
    a.edit(&id, Edit::Count(yearly(d(29))));
    assert_eq!(a.task(&id).snoozed, None);
}

#[test]
fn moving_a_note_is_not_putting_work_off() {
    let mut a = app();
    let id = a.add(Draft { form: Form::Note, ..planned("Xem lại", 25) });
    for day in 26..30 {
        assert_eq!(a.edit(&id, Edit::Plan(Some(Plan::on(d(day))))).cold, None);
    }
    assert!(a.data().postpones.is_empty());
    a.clock.now += 60 * DAY_MS;
    assert!(ask::cold(a.data(), &a.clock).is_empty());
}

#[test]
fn a_repeating_note_moves_on_with_the_days() {
    let mut a = app();
    let id = a.add(Draft { repeat: Some(Repeat::every(Every::Day)), form: Form::Note, time: Some(600), ..planned("Tưới cây", 25) });
    a.on(28);
    a.go(Action::Roll);
    assert_eq!(a.task(&id).plan, Some(Plan::on(d(28))));
    let once = a.add(Draft { form: Form::Note, ..planned("Một lần", 27) });
    a.go(Action::Roll);
    assert_eq!(a.task(&once).plan, Some(Plan::on(d(27))));
    assert!(today::today(a.data(), &a.clock).carried.is_empty());
}

#[test]
fn a_note_goes_to_the_bin_and_back() {
    let mut a = app();
    let id = a.add(note("Mật khẩu"));
    a.go(Action::Trash { kind: Kind::Task, id: id.clone() });
    assert!(!a.data().is_shown(a.task(&id)));
    assert_eq!(bin(a.data()).len(), 1);
    a.go(Action::Restore { kind: Kind::Task, id: id.clone() });
    assert!(a.data().is_shown(a.task(&id)));
}

#[test]
fn a_tick_from_another_device_does_not_hide_a_note() {
    let mut a = app();
    let id = a.add(named("Ý tưởng"));
    let mut phone = App { ledger: Ledger::new("phone"), clock: a.clock, seed: 900 };
    phone.ledger.load(a.ledger.all_stored().collect::<Vec<_>>());
    let ticked = phone.go(Action::Done { id: id.clone(), on: None }).0;
    a.edit(&id, Edit::Form(Form::Note));
    a.ledger.merge(a.clock.now, ticked.changes);
    assert!(a.task(&id).done_at.is_some() && a.data().is_shown(a.task(&id)));
    let archive = list::lanes(a.data(), &a.clock, &View { place: Place::Archive, ..View::default() });
    assert!(archive.is_empty());
    // Đổi lại thành việc thì nó còn mở, không biến mất vào Archive.
    a.edit(&id, Edit::Form(Form::Todo));
    assert!(a.task(&id).is_open());
}

// ---- Ghi chú kiểu cũ

fn memo(text: &str, src: &str) -> Memo {
    let (text, src) = (text.to_owned(), src.to_owned());
    Memo { text, src, hue: Hue::Grape, order: 3.0, ..Memo::default() }
}

fn save(a: &mut App, m: Memo) -> Id {
    let r = a.go(Action::Save(vec![m.clone().into()])).1;
    r.made.first().cloned().unwrap_or(m.id)
}

/// Máy thứ hai, đang có đúng những gì máy thứ nhất có.
fn twin(a: &App) -> App {
    let mut b = App { ledger: Ledger::new("phone"), clock: a.clock, seed: 500 };
    b.ledger.load(a.ledger.all_stored().collect::<Vec<_>>());
    b
}

/// Hai máy gửi cho nhau tất cả những gì mình có.
fn sync(a: &mut App, b: &mut App) {
    let everything = |l: &Ledger| -> Vec<Change> {
        let cells = |s: Stored| {
            let Stored { kind, id, fields, stamps } = s;
            let change = move |(field, at): (String, String)| {
                let value = fields[&field].clone();
                Change { at, kind, id: id.clone(), field, value, prev: serde_json::Value::Null, batch: Id::new() }
            };
            stamps.into_iter().map(change).collect::<Vec<_>>()
        };
        l.all_stored().flat_map(cells).collect()
    };
    let (from_a, from_b) = (everything(&a.ledger), everything(&b.ledger));
    a.ledger.merge(a.clock.now, from_b);
    b.ledger.merge(b.clock.now, from_a);
    assert_eq!(a.data(), b.data());
}

#[test]
fn an_old_board_note_becomes_a_task_and_a_picture_stays() {
    let mut a = app();
    let id = save(&mut a, memo("Mật khẩu wifi\n\nNhà: **12345**", ""));
    let blank = save(&mut a, memo("  ", ""));
    let photo = save(&mut a, memo("Ảnh", "abc.png"));
    let created = a.data().memos[&id].created;
    a.go(Action::Roll);
    let t = a.task(&id);
    assert_eq!((t.title.as_str(), t.note.as_str(), t.form, t.hue), ("Mật khẩu wifi", "Nhà: **12345**", Form::Note, Some(Hue::Grape)));
    assert_eq!((t.order, t.created), (3.0, created));
    assert_eq!(a.task(&blank).title, "Ghi chú");
    assert_eq!(a.data().memos.keys().collect::<Vec<_>>(), [&photo]);
    assert!(a.go(Action::Roll).0.changes.is_empty());
}

#[test]
fn two_devices_turning_the_same_note_agree_and_keep_later_edits() {
    let mut a = app();
    let id = save(&mut a, memo("Cũ", ""));
    let mut b = twin(&a);
    a.go(Action::Roll);
    a.edit(&id, Edit::Title("Mới".into()));
    a.edit(&id, Edit::Hue(Some(Hue::Mint)));
    // Máy kia mở sau, chưa kịp nhận gì, cũng tự đổi.
    b.clock.now += DAY_MS;
    b.go(Action::Roll);
    sync(&mut a, &mut b);
    assert_eq!((b.task(&id).title.as_str(), b.task(&id).hue, b.data().memos.len()), ("Mới", Some(Hue::Mint), 0));
}

#[test]
fn words_typed_in_the_old_note_on_another_device_are_not_lost() {
    let mut a = app();
    let id = save(&mut a, memo("Cũ", ""));
    let mut b = twin(&a);
    a.go(Action::Roll);
    b.clock.now += DAY_MS;
    let m = b.data().memos[&id].clone();
    save(&mut b, Memo { text: "Sửa trên điện thoại\nThêm dòng".into(), ..m });
    b.go(Action::Roll);
    sync(&mut a, &mut b);
    assert_eq!((a.task(&id).title.as_str(), a.task(&id).note.as_str()), ("Sửa trên điện thoại", "Thêm dòng"));
}

#[test]
fn an_old_note_brought_back_by_a_backup_turns_again() {
    let mut a = app();
    let id = save(&mut a, memo("Trong bản sao lưu", ""));
    let old = a.data().memos[&id].clone();
    a.go(Action::Roll);
    a.edit(&id, Edit::Title("Sửa sau bản sao lưu".into()));
    // Lấy lại bản sao lưu là ghi những gì có trong đó rồi gỡ những gì nó không có.
    a.go(Action::Many(vec![Action::Save(vec![old.into()]), Action::Remove { items: vec![(Kind::Task, id.clone())] }]));
    a.go(Action::Roll);
    assert_eq!((a.task(&id).title.as_str(), a.data().memos.len()), ("Trong bản sao lưu", 0));
}

#[test]
fn a_new_reminder_choice_forgets_the_snooze_of_the_old_one() {
    let mut a = app();
    let id = a.add(planned("Tết", 30));
    a.edit(&id, Edit::Count(yearly(d(30))));
    a.go(Action::Snooze { id: id.clone(), to: Later::Tomorrow });
    assert!(a.task(&id).snoozed.is_some());
    a.edit(&id, Edit::Count(Count { look: CountLook::Dots, ..yearly(d(30)) }));
    assert!(a.task(&id).snoozed.is_some(), "đổi cách vẽ thì vẫn nhắc như đã hẹn");
    a.edit(&id, Edit::Count(Count { ahead: None, ..yearly(d(30)) }));
    assert_eq!((a.task(&id).snoozed, remind::of_task(a.data(), &a.clock, a.task(&id))), (None, None));
    let task = a.add(Draft { time: Some(600), ..planned("Gọi mẹ", 26) });
    a.go(Action::Snooze { id: task.clone(), to: Later::Tomorrow });
    a.edit(&task, Edit::Remind(Some(Remind::Off)));
    assert_eq!(remind::of_task(a.data(), &a.clock, a.task(&task)), None);
}

#[test]
fn a_countdown_without_a_plan_leaves_no_stray_hour_behind() {
    let mut a = app();
    let id = a.add(Draft { form: Form::Count, time: Some(420), ..named("Tết") });
    assert_eq!(a.task(&id).time, Some(420));
    a.edit(&id, Edit::Form(Form::Todo));
    assert_eq!((a.task(&id).time, a.task(&id).plan), (None, None));
    let both = a.add(Draft { time: Some(600), ..planned("Cưới", 26) });
    a.edit(&both, Edit::Form(Form::Count));
    a.edit(&both, Edit::Form(Form::Todo));
    assert_eq!((a.task(&both).time, a.task(&both).plan), (Some(600), Some(Plan::on(d(26)))));
}

#[test]
fn a_note_of_today_stays_where_it_is_dropped() {
    let mut a = app();
    let ids = [planned("a", 25), planned("b", 25), Draft { form: Form::Note, ..planned("n", 25) }].map(|draft| a.add(draft));
    assert!(a.seen(Place::Today, Group::Section).ends_with('n'), "app tự xếp thì ghi chú đứng cuối");
    let first = a.data().tasks.values().find(|t| a.seen(Place::Today, Group::Section).starts_with(&t.title)).map(|t| t.id.clone());
    a.drop_at(&ids[2], first.as_ref(), Place::Today, Group::Section);
    assert!(a.seen(Place::Today, Group::Section).starts_with('n'));
}

#[test]
fn a_dated_note_is_not_dropped_where_undated_notes_are_hidden() {
    let mut a = app();
    let id = a.add(Draft { form: Form::Note, ..planned("Nhớ mang ô", 26) });
    let edits = |to: Key| to.edits(a.data(), a.task(&id), &Key::Day(Some(d(26))));
    assert!(edits(Key::Day(None)).is_none() && edits(Key::Day(Some(d(27)))).is_some());
}
