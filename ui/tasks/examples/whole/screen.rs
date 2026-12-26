//! Cả màn Tasks với một bộ trạng thái của bản vẽ: `{"set": {...}, "phone": true}`. Trên bản vẽ, tên việc và tên Section
//! thay cho id, nên ở đây tra tên ra id.
//!
//! Mấy thứ bản vẽ không có, để thử phần làm theo tài liệu: `due` trong `patch` là hạn chót đếm từ hôm nay, `prefs` là
//! cài đặt của người dùng, `cold` là việc nằm lâu mà Zét đang hỏi, và `live` cho đồng hồ chạy thật.
use blitz_core::list::Place;
use blitz_core::note::{LineKind, parse, todo_line};
use blitz_core::remind::{Reminder, What as Due};
use blitz_core::time::{DAY_MS, HOUR_MS, add_days};
use blitz_core::wire::{Local, Snapshot};
use blitz_core::{Form, Memo as Bit, Outcome, Prefs, Task, today};
use kit::demo::Props;
use serde_json::Value;
use tasks::prelude::*;

pub fn show(p: &Props) -> AnyView {
    let set = Props(p.0["set"].clone());
    // Bản vẽ lấy thứ Tư 23/12/2026, 9:41 làm lúc này. `live` thì đồng hồ chạy thật.
    let live = set.flag("live");
    let clock = if live { kit::bridge::web::clock() } else { Clock::new(demo::clock().now - DAY_MS, demo::clock().tz) };
    let records = records(&set, &clock);
    let stored = demo::stored(records.clone());
    kit::bridge::web::seed(clock, stored.clone(), Local::default(), Default::default());
    provide_context(App::new(Snapshot { device: "web".into(), stored, ..Snapshot::default() }, clock, !live));
    let s = State::new();
    provide_context(s);
    apply(s, &set, &records);
    view! { <TasksScreen /> }.into_any()
}

/// Id của việc hay Section mang tên này.
fn find(all: &[Record], name: &str) -> Id {
    all.iter()
        .find_map(|r| match r {
            Record::Task(t) if t.title == name => Some(t.id.clone()),
            Record::Section(s) if s.name == name => Some(s.id.clone()),
            _ => None,
        })
        .unwrap_or_else(|| name.to_owned())
}

fn day(v: &Value, clock: &Clock) -> Option<Plan> {
    let at = |v: &Value| v.as_i64().map(|n| add_days(clock.today(), n));
    let from = at(&v["day"])?;
    Some(Plan::span(from, at(&v["end"]).unwrap_or(from)))
}

fn minute(v: &Value) -> Option<Minute> {
    let (h, m) = v["time"].as_str()?.split_once(':')?;
    Some(h.parse::<Minute>().ok()? * 60 + m.parse::<Minute>().ok()?)
}

fn records(set: &Props, clock: &Clock) -> Vec<Record> {
    let mut all = if set.flag("starter") { blitz_core::samples::first_day(clock) } else { demo::tasks::records_at(clock) };
    if !set.flag("starter") {
        all.extend(demo::tasks::habits_at(clock));
        // Người dùng cũ: đã qua lần đầu, và hôm nay đã được mời chọn trọng tâm.
        all.push(blitz_core::Me { id: blitz_core::ME.into(), samples_settled: true, onboarded: Some(clock.now), ..Default::default() }.into());
    }
    if let Some(prefs) = set.json::<Prefs>("prefs") {
        all.push(Prefs { id: blitz_core::PREFS.into(), ..prefs }.into());
    }
    let mut more: Vec<Record> = vec![];
    let old = Value::Object(set.0["patch"].as_object().cloned().unwrap_or_default());
    for r in &mut all {
        if let Record::Task(t) = r
            && !old[&t.title].is_null()
        {
            more.extend(patch(t, &old[&t.title].clone(), clock));
        }
    }
    for (i, v) in set.0["addTasks"].as_array().into_iter().flatten().enumerate() {
        let section = find(&all, v["s"].as_str().unwrap_or_default());
        let folder = all.iter().find_map(|r| match r {
            Record::Section(s) if s.id == section => s.folder.clone(),
            _ => None,
        });
        let title = v["title"].as_str().unwrap_or_default().into();
        let made = Some(clock.now);
        let mut t = Task { id: format!("a{i}"), created: made, touched_at: made, title, section: Some(section), folder, order: i as f64 - 100.0, ..Task::default() };
        more.extend(patch(&mut t, v, clock));
        more.push(t.into());
    }
    for (i, v) in set.0["notes"].as_array().into_iter().flatten().enumerate() {
        let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
        let media = v["media"] == true;
        let (folder, section) = (Some(text("folder")).filter(|f| f != "inbox"), Some(find(&all, &text("s"))).filter(|s| !s.is_empty()));
        if !media {
            let made = Some(clock.now);
            more.push(Task { id: text("id"), created: made, touched_at: made, title: text("text"), form: Form::Note, hue: Hue::parse(&text("hue")), folder, section, order: i as f64, ..Task::default() }.into());
            continue;
        }
        more.push(
            Bit {
                id: text("id"),
                created: Some(clock.now),
                folder,
                section,
                order: i as f64,
                text: text("label"),
                src: text("art"),
                label: text("kind"),
                ..Bit::default()
            }
            .into(),
        );
    }
    all.extend(more);
    all
}

/// Sửa một việc theo bản vẽ, trả về những bản ghi đi kèm: Sub-task, lần xong và Result.
fn patch(t: &mut Task, v: &Value, clock: &Clock) -> Vec<Record> {
    let mut more: Vec<Record> = vec![];
    if let Some(desc) = v["desc"].as_str() {
        let mut n = 0;
        let lines = desc.split('\n').map(|raw| {
            let line = parse(raw).remove(0);
            let LineKind::Todo { done, .. } = line.kind else { return raw.to_owned() };
            n += 1;
            let id = format!("{}-{n}", t.id);
            let sub = Task { id: id.clone(), created: t.created, title: line.body.clone(), parent: Some(t.id.clone()), order: n as f64, done_at: done.then_some(clock.now), ..Task::default() };
            more.push(sub.into());
            todo_line(None, done, &line.body, &id)
        });
        t.note = lines.collect::<Vec<_>>().join("\n");
    }
    if v.get("day").is_some() {
        t.plan = day(v, clock);
    }
    if let Some(n) = v["due"].as_i64() {
        t.deadline = Some(add_days(clock.today(), n));
    }
    if let Some(time) = minute(v) {
        t.time = Some(time);
    }
    if let Some(p) = v["pr"].as_str() {
        t.priority = Priority::ALL.into_iter().find(|x| x.as_str() == p).unwrap_or_default();
    }
    if let Some(e) = v["ef"].as_u64() {
        (t.effort, t.effort_chosen) = (Effort::ALL[e as usize], true);
    }
    if v["done"] == true {
        // Việc đứng trước trên bản vẽ là việc xong sau cùng.
        t.done_at = Some(clock.now + v["doneAt"].as_i64().unwrap_or(0) * DAY_MS - HOUR_MS / 2 - ((t.order + 200.0) * 1000.0) as i64);
        more.push(demo::tasks::completion(t, clock).into());
    }
    if let Some(text) = v["result"].as_str() {
        let done = today::completion_id(&t.id);
        more.push(Outcome { id: format!("o-{}", t.id), created: t.done_at, completion: Some(done), text: text.into(), cv: true, ..Outcome::default() }.into());
    }
    more
}

fn draft(v: &Value, all: &[Record], clock: &Clock) -> (Draft, Option<Seat>) {
    let mut t = Task::default();
    patch(&mut t, v, clock);
    let seat = v["s"].as_str().map(|name| {
        let id = find(all, name);
        let folder = all.iter().find_map(|r| match r {
            Record::Section(s) if s.id == id => s.folder.clone(),
            _ => None,
        });
        Seat { folder, section: Some(id) }
    });
    let d = Draft {
        title: v["title"].as_str().unwrap_or_default().into(),
        note: v["desc"].as_str().unwrap_or_default().into(),
        priority: t.priority,
        effort: t.effort_chosen.then_some(t.effort),
        plan: t.plan,
        time: t.time,
        ..Draft::default()
    };
    (d, seat)
}

fn apply(s: State, set: &Props, all: &[Record]) {
    let clock = s.app.now();
    let id = |key: &str| Some(set.text(key)).filter(|x| !x.is_empty()).map(|x| find(all, &x));
    match set.text("folder").as_str() {
        "" | "inbox" => {}
        "today" => s.place.set(Place::Today),
        "archive" => s.place.set(Place::Archive),
        f => s.place.set(Place::Folder(f.into())),
    }
    match set.text("view").as_str() {
        "list" => s.look.set(Look::List),
        "board" => s.look.set(Look::Board),
        "matrix" => s.look.set(Look::Matrix),
        "calendar" => s.look.set(Look::Calendar),
        _ => {}
    }
    s.span.set(if set.has("span") { Span::parse(&set.text("span")) } else { Span::Month });
    s.bar.set(set.flag("barOpen"));
    s.nav.set(set.flag("nav"));
    s.zet.set(set.flag("zet"));
    if set.has("mood") {
        s.mood.set(set.word("mood"));
    }
    if set.has("draft") {
        let (d, seat) = draft(&set.0["draft"], all, &clock);
        s.draft.set(d);
        s.seat.set(seat);
    }
    s.pop.set(match set.text("pop").as_str() {
        "date" => Pop::Date,
        "place" => Pop::Place,
        _ => Pop::Shut,
    });
    s.sel.set(id("sel"));
    s.held.set(id("pick"));
    let hold = set.0["hold"].as_array().into_iter().flatten().filter_map(|v| v.as_str());
    s.hold.set(hold.map(|x| find(all, x)).collect());
    if let Some(id) = id("ask") {
        s.talk.set(Some(Talk::Result(today::completion_id(&id))));
    }
    if let Some(id) = id("remind") {
        s.app.due.set(vec![Reminder { at: clock.at(clock.today(), 15 * 60), what: Due::Task, id }]);
    }
    if let Some(id) = id("cold") {
        s.talk.set(Some(Talk::Cold(id)));
    }
    if set.has("toast") {
        let text = set.0["toast"]["text"].as_str().unwrap_or_default().to_owned();
        s.app.say_undo(text, Id::from("mau"));
    }
    if set.has("drag") {
        let title = set.0["drag"]["title"].as_str().unwrap_or_default().to_owned();
        s.drag.set(Some(Carry { what: What::Task, id: find(all, &title), title, hue: "mint", icon: "square-check", from: None, at: None }));
        s.ghost.set((set.0["ghostAt"]["x"].as_f64().unwrap_or_default(), set.0["ghostAt"]["y"].as_f64().unwrap_or_default()));
        s.over.set(set.text("over").strip_prefix("section:").map(|x| format!("section:{}", find(all, x))).unwrap_or_default());
    }
    if set.has("voice") {
        let v = &set.0["voice"];
        let step = match v["step"].as_str() {
            Some("open") => VoiceStep::Open,
            Some("think") => VoiceStep::Think,
            _ => VoiceStep::Listen,
        };
        s.voice.set(Some(Voice { step, text: v["text"].as_str().unwrap_or_default().into(), ..Voice::default() }));
    }
    let more = set.0["more"].as_array().into_iter().flatten().map(|d| draft(d, all, &clock));
    s.more.set(more.map(|(d, seat)| Draft { folder: seat.as_ref().and_then(|x| x.folder.clone()), section: seat.and_then(|x| x.section), ..d }).collect());
    if set.flag("reading") {
        s.spoken.set(Some(Spoken { busy: true, ..Spoken::default() }));
    }
    let said = set.0["chat"].as_array().into_iter().flatten().enumerate().map(|(i, m)| Msg {
        id: i as u32 + 1,
        me: m["me"] == true,
        text: m["text"].as_str().unwrap_or_default().into(),
        plan: m["plan"]["ops"].as_array().map(|ops| Offer {
            actions: ops
                .iter()
                .map(|o| Action::Edit { ids: vec![find(all, o["id"].as_str().unwrap_or_default())], edits: vec![Edit::Plan(day(&o["set"], &clock))] })
                .collect(),
            said: m["plan"]["said"].as_str().unwrap_or_default().into(),
            ..Offer::default()
        }),
        ..Msg::default()
    });
    s.chat.set(said.collect());
    // Bàn phím vẽ giả chỉ hiện khi con trỏ đang ở ô gõ.
    if set.flag("keys") {
        s.later("keys", 60, move || s.focus_bar());
    }
}
