//! Đọc điều Zét đề nghị thành bảng "trước → sau" và câu báo, và những câu Zét tự trả lời khi mất mạng.
use crate::prelude::*;
use crate::screen::cards::up;
use blitz_core::act::{Action, Draft, Edit};
use blitz_core::flow::Flow;
use blitz_core::fmt::{self, fold};
use blitz_core::list::Sort;
use blitz_core::time::retime;
use blitz_core::wire::{Link, LinkCall};
use blitz_core::{Data, Day, Task};

/// Việc sẽ thành thế nào nếu người dùng đồng ý. Chỉ để hiện; phần ghi thật nằm ở `core`.
fn after(t: &Task, edits: &[Edit]) -> Task {
    let mut t = t.clone();
    for e in edits.iter().cloned() {
        match e {
            Edit::Title(x) => t.title = x,
            Edit::Priority(x) => t.priority = x,
            Edit::Effort(x) => (t.effort, t.effort_chosen) = (x, true),
            Edit::Plan(None) => (t.plan, t.time, t.until, t.repeat) = (None, None, None, None),
            Edit::Plan(x) => t.plan = x,
            Edit::Time(a, b) => (t.time, t.until) = retime((t.time, t.until), (a, b)),
            Edit::Deadline(x) => t.deadline = x,
            Edit::Repeat(x) => t.repeat = x,
            Edit::Tags(x) => t.tags = x,
            Edit::Place { folder, section } => (t.folder, t.section) = (folder, section),
            Edit::Note(x) => t.note = x,
            Edit::Remind(_) | Edit::Skill(_) | Edit::Spot(_) | Edit::NextFrom(_) => {}
            Edit::Form(_) | Edit::Hue(_) | Edit::Count(_) | Edit::Loud(_) => {}
        }
    }
    t.settle_effort();
    t
}

/// Những mặt có đổi của một việc, trước và sau.
fn diff(d: &Data, today: Day, a: &Task, b: &Task) -> (String, String) {
    let or = |x: String, none: &str| if x.is_empty() { none.to_owned() } else { x };
    let tags = |t: &Task| t.tags.iter().filter_map(|id| d.tags.get(id)).map(|x| format!("#{}", x.name)).collect::<Vec<_>>().join(" ");
    let mut sides: Vec<(String, String)> = Vec::new();
    let mut add = |of: &dyn Fn(&Task) -> String| {
        let (x, y) = (of(a), of(b));
        if x != y {
            sides.push((x, y));
        }
    };
    add(&|t| t.title.clone());
    add(&|t| or(fmt::when(t, today), t!("Chưa có ngày")));
    add(&|t| or(t.deadline.map(|x| t!("hạn {}", fmt::date(x, today))).unwrap_or_default(), t!("không có hạn")));
    add(&|t| t.priority.label().to_owned());
    add(&|t| t.effort.label().to_owned());
    add(&|t| d.place_name(t));
    add(&|t| or(tags(t), t!("không có tag")));
    if a.note != b.note {
        sides.push((t!("mô tả cũ").into(), t!("mô tả mới").into()));
    }
    let (was, now): (Vec<_>, Vec<_>) = sides.into_iter().unzip();
    (was.join(", "), now.join(", "))
}

fn new_row(d: &Data, today: Day, x: &Draft) -> ChatRow {
    let t = Task { plan: x.plan, time: x.time, until: x.until, repeat: x.repeat.clone(), folder: x.folder.clone(), section: x.section.clone(), ..Task::default() };
    let (icon, hue) = d.folder_look(d.folder_of(&t));
    let place = ChatBit { icon: icon.into(), hue: hue.as_str(), label: d.place_name(&t) };
    let bit = |icon: &str, label: String| (!label.is_empty()).then(|| ChatBit { icon: icon.into(), hue: "", label });
    let bits = [
        bit("calendar", fmt::when(&t, today)),
        Some(place),
        x.deadline.and_then(|x| bit("alarm-clock", t!("hạn {}", fmt::date(x, today)))),
        (x.priority != Priority::None).then(|| bit("flag", x.priority.label().into())).flatten(),
        x.known_effort().filter(|e| *e != Effort::Quarter).and_then(|e| bit("clock", e.label().into())),
    ];
    ChatRow { title: x.title.clone(), bits: bits.into_iter().flatten().collect(), ..ChatRow::default() }
}

pub fn rows(d: &Data, today: Day, actions: &[Action]) -> Vec<ChatRow> {
    let of = |ids: &[Id], change: &dyn Fn(&Task) -> (String, String)| {
        let row = |t: &Task| {
            let (was, now) = change(t);
            ChatRow { title: t.title.clone(), was, now, bits: vec![] }
        };
        ids.iter().filter_map(|id| d.tasks.get(id)).map(row).collect::<Vec<_>>()
    };
    let to = |ids: &[Id], now: &str| of(ids, &|_| (t!("Đang mở").into(), now.into()));
    let one = |a: &Action| match a {
        Action::Add(x) => vec![new_row(d, today, x)],
        Action::Edit { ids, edits } => of(ids, &|t| diff(d, today, t, &after(t, edits))),
        Action::Done { id, .. } => to(std::slice::from_ref(id), t!("Xong")),
        Action::Someday { ids } => to(ids, "Someday"),
        Action::Drop { ids } => to(ids, "Dropped"),
        Action::Draw { flow, board } => {
            let bit = |icon: &str, label: String| ChatBit { icon: icon.into(), hue: "", label };
            let place = board.as_ref().and_then(|id| d.boards.get(id)).map_or(t!("Board mới").into(), |b| b.name.clone());
            let bits = vec![bit("workflow", t!("{} bước", flow.steps.len())), bit("presentation", place)];
            vec![ChatRow { title: flow_name(flow), bits, ..ChatRow::default() }]
        }
        Action::Rewrite { board, texts } => {
            let place = d.boards.get(board).map_or(String::new(), |b| b.name.clone());
            let bits = vec![ChatBit { icon: "presentation".into(), hue: "", label: place }];
            let n = texts.len();
            vec![ChatRow { title: t!("Viết lại {n} chỗ", n), bits, ..ChatRow::default() }]
        }
        _ => vec![ChatRow { title: t!("Một thay đổi khác").into(), ..ChatRow::default() }],
    };
    actions.iter().flat_map(one).collect()
}

fn flow_name(flow: &Flow) -> String {
    if flow.name.trim().is_empty() { t!("Sơ đồ").into() } else { flow.name.clone() }
}

/// Mỗi lần dùng công cụ ngoài thành một dòng, kèm mọi thứ sẽ gửi đi, để người dùng biết mình đang đồng ý điều gì.
pub fn call_rows(links: &[Link], calls: &[LinkCall]) -> Vec<ChatRow> {
    let row = |c: &LinkCall| {
        let args = match serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&c.args) {
            Ok(map) => map.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", "),
            Err(_) => c.args.clone(),
        };
        let title = if args.is_empty() { c.tool.clone() } else { format!("{} ({args})", c.tool) };
        ChatRow { title, bits: vec![ChatBit { icon: "plug".into(), hue: "", label: link_name(links, c) }], ..ChatRow::default() }
    };
    calls.iter().map(row).collect()
}

fn link_name(links: &[Link], call: &LinkCall) -> String {
    links.iter().find(|l| l.id == call.link).map_or(t!("Hệ thống đã bỏ").into(), |l| l.name.clone())
}

/// Câu báo sau khi cho Zét dùng công cụ ngoài.
pub fn calls_said(links: &[Link], calls: &[LinkCall]) -> String {
    let mut names: Vec<String> = calls.iter().map(|c| link_name(links, c)).collect();
    names.dedup();
    t!("Đã gửi cho {}", names.join(", "))
}

/// Câu báo sau khi làm.
pub fn said(d: &Data, today: Day, actions: &[Action]) -> String {
    let adds: Vec<&Draft> = actions.iter().filter_map(|a| if let Action::Add(x) = a { Some(x) } else { None }).collect();
    if adds.len() == actions.len() {
        return match adds[..] {
            [x] => t!("Đã thêm vào {}", d.place_name(&Task { folder: x.folder.clone(), section: x.section.clone(), ..Task::default() })),
            _ => t!("Đã thêm {} việc", adds.len()),
        };
    }
    if let [Action::Draw { flow, .. }] = actions {
        let name = flow_name(flow);
        return t!("Đã vẽ “{name}” lên Board", name);
    }
    if let [Action::Rewrite { texts, .. }] = actions {
        let n = texts.len();
        return t!("Đã viết lại {n} chỗ trên Board", n);
    }
    let many = |n: usize| if n > 1 { t!("{n} việc ", n) } else { String::new() };
    if let [Action::Edit { ids, edits }] = actions {
        let n = many(ids.len());
        return match edits[..] {
            [Edit::Plan(Some(p))] => t!("Đã dời {n}sang {}", low(&fmt::plan(p, today)), n),
            [Edit::Plan(Some(p)), Edit::Time(Some(at), _)] => t!("Đã dời {n}sang {}, {}", low(&fmt::plan(p, today)), fmt::time(at), n),
            [Edit::Place { ref folder, ref section }] => t!("Đã chuyển {n}vào {}", d.place_name(&Task { folder: folder.clone(), section: section.clone(), ..Task::default() }), n),
            [Edit::Priority(p)] => t!("Đã đổi {n}thành {}", p.label(), n),
            [Edit::Effort(e)] => t!("Đã đổi {n}thành {}", e.label(), n),
            _ => t!("Đã đổi {}", if n.is_empty() { t!("một việc") } else { n.trim_end() }),
        };
    }
    let count = actions.iter().map(|a| match a {
        Action::Edit { ids, .. } | Action::Someday { ids } | Action::Drop { ids } => ids.len(),
        _ => 1,
    });
    t!("Đã làm xong {} thay đổi", count.sum::<usize>())
}

fn low(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|first| first.to_lowercase().chain(c).collect()).unwrap_or_default()
}

// ---- Những câu Zét tự trả lời, không cần AI

/// Việc hẹn hôm nay hoặc từ hôm trước còn mở, xếp theo `sort`.
pub fn due(d: &Data, today: Day, sort: Sort) -> Vec<&Task> {
    let mut all: Vec<&Task> = d.open_tasks().filter(|t| t.plan.is_some_and(|p| p.start <= today)).collect();
    all.sort_by(|a, b| sort.cmp(a, b));
    all
}

pub fn today_text(d: &Data, today: Day) -> (String, Vec<Id>) {
    let all = due(d, today, Sort::Priority);
    let Some(first) = all.first() else { return (t!("Hôm nay xong hết rồi! Nghỉ một chút, hoặc làm một habit.").into(), vec![]) };
    let at = first.time.map(|t| t!(", hẹn lúc {}", fmt::time(t))).unwrap_or_default();
    let long = span(all.iter().map(|t| u32::from(t.effort.minutes())).sum());
    (t!("Hôm nay còn {} việc, khoảng {long}. Làm “{}” trước nhé{at}.", all.len(), first.title, long, at), all.iter().map(|t| t.id.clone()).collect())
}

/// "45 phút", "3 tiếng rưỡi".
fn span(minutes: u32) -> String {
    let halves = (minutes + 15) / 30;
    match (minutes < 60, halves % 2) {
        (true, _) => t!("{minutes} phút", minutes),
        (_, 0) => t!("{} tiếng", halves / 2),
        _ => t!("{} tiếng rưỡi", halves / 2),
    }
}

/// Câu bắt đầu bằng lời nhờ ghi lại: trả về phần còn lại, là tên việc.
fn after_add(said: &str) -> Option<&str> {
    const ASK: [&str; 6] = ["them", "tao", "ghi", "note", "nhac", "nho"];
    const MORE: [&str; 13] = ["lai", "giup", "ho", "cho", "minh", "toi", "them", "mot", "1", "viec", "task", "moi", "la"];
    let mut rest = said.trim_start();
    let mut asked = false;
    loop {
        let word = rest.split_whitespace().next().unwrap_or_default();
        let known = fold(word.trim_end_matches(':'));
        let fits = if asked { MORE.contains(&known.as_str()) } else { ASK.contains(&known.as_str()) };
        if word.is_empty() || !fits {
            return asked.then_some(rest);
        }
        asked = true;
        rest = rest[word.len()..].trim_start();
        if word.ends_with(':') {
            return Some(rest);
        }
    }
}

/// Câu hỏi về việc hôm nay, thứ duy nhất trả lời được khi mất mạng.
pub fn asks_today(said: &str) -> bool {
    let s = fold(said);
    let today = s.strip_prefix("hom nay").is_some_and(|r| r.split(|c: char| !c.is_alphanumeric()).any(|w| ["gi", "may", "con"].contains(&w)));
    after_add(said).is_none() && (today || ["lam gi", "bat dau", "what should i do", "what's left", "what is left", "do first", "start with"].iter().any(|w| s.contains(w)))
}

/// Mỗi dòng thành một việc, để nguyên chữ.
pub fn note_down(said: &str, home: &Seat) -> Vec<Action> {
    let rest = after_add(said).unwrap_or(said);
    let names = rest.lines().map(str::trim).filter(|x| !x.is_empty());
    names.map(|x| Action::Add(Draft { title: up(x), folder: home.folder.clone(), section: home.section.clone(), ..Draft::default() })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> Day {
        s.parse().unwrap()
    }

    fn task(id: &str, plan: &str) -> Task {
        Task { id: id.into(), title: format!("Việc {id}"), plan: Some(Plan::on(day(plan))), ..Task::default() }
    }

    fn data() -> Data {
        let mut d = Data::default();
        for t in [task("a", "2026-12-24"), Task { time: Some(14 * 60), priority: Priority::High, ..task("b", "2026-12-23") }, task("c", "2026-12-30")] {
            d.tasks.insert(t.id.clone(), t);
        }
        d
    }

    #[test]
    fn a_move_shows_the_day_before_and_after_and_keeps_the_hour() {
        let (d, today) = (data(), day("2026-12-24"));
        let act = Action::Edit { ids: vec!["b".into()], edits: vec![Edit::Plan(Some(Plan::on(day("2026-12-25"))))] };
        let got = rows(&d, today, std::slice::from_ref(&act));
        assert_eq!((got[0].was.as_str(), got[0].now.as_str()), ("Hôm qua, 14:00", "Ngày mai, 14:00"));
        assert_eq!(said(&d, today, &[act]), "Đã dời sang ngày mai");
    }

    #[test]
    fn a_new_task_shows_where_it_goes() {
        let (d, today) = (data(), day("2026-12-24"));
        let act = Action::Add(Draft { title: "Gọi Linh".into(), effort: Some(Effort::Hour), ..Draft::default() });
        let look = |d: &Data, act: &Action| rows(d, today, std::slice::from_ref(act))[0].bits.iter().map(|b| format!("{} {}", b.icon, b.label)).collect::<Vec<_>>();
        assert_eq!(look(&d, &act), ["inbox Inbox", "clock 1 tiếng"]);
        assert_eq!(said(&d, today, &[act]), "Đã thêm vào Inbox");
        // Task folder thì mang icon người dùng đã chọn cho nó.
        let mut d = d;
        d.put(blitz_core::Folder { id: "f".into(), created: Some(1), name: "Đà Lạt".into(), icon: "plane".into(), ..Default::default() }.into());
        assert_eq!(look(&d, &Action::Add(Draft { title: "Đặt vé".into(), folder: Some("f".into()), ..Draft::default() })), ["plane Đà Lạt"]);
    }

    #[test]
    fn a_drawing_says_how_big_it_is_and_which_board_it_goes_to() {
        let step = |key: &str| blitz_core::flow::Step { key: key.into(), text: key.into(), ..Default::default() };
        let flow = Flow { name: "Đăng nhập".into(), steps: vec![step("a"), step("b")], ..Flow::default() };
        let act = Action::Draw { flow, board: None };
        let got = rows(&data(), day("2026-12-24"), std::slice::from_ref(&act));
        assert_eq!(got[0].title, "Đăng nhập");
        assert_eq!(got[0].bits.iter().map(|b| b.label.as_str()).collect::<Vec<_>>(), ["2 bước", "Board mới"]);
        assert_eq!(said(&data(), day("2026-12-24"), &[act]), "Đã vẽ “Đăng nhập” lên Board");
    }

    #[test]
    fn an_outside_call_shows_everything_it_would_send() {
        let links = [Link { id: "l".into(), name: "Notion".into(), ..Link::default() }];
        let call = |args: &str| LinkCall { link: "l".into(), tool: "tao_trang".into(), args: args.into() };
        let got = call_rows(&links, &[call(r#"{"ten":"Kế hoạch","so":3}"#), call("{}")]);
        assert!(got[0].title.contains(r#"ten: "Kế hoạch""#) && got[0].title.contains("so: 3"));
        assert_eq!((got[1].title.as_str(), got[1].bits[0].label.as_str()), ("tao_trang", "Notion"));
        assert_eq!(calls_said(&links, &[call("{}"), call("{}")]), "Đã gửi cho Notion");
    }

    #[test]
    fn today_starts_with_the_most_important_task_and_counts_earlier_ones() {
        let (text, ids) = today_text(&data(), day("2026-12-24"));
        assert_eq!(text, "Hôm nay còn 2 việc, khoảng 30 phút. Làm “Việc b” trước nhé, hẹn lúc 14:00.");
        assert_eq!(ids, ["b", "a"]);
    }

    #[test]
    fn a_note_loses_only_its_opening_request() {
        let titles = |s: &str| note_down(s, &Seat::default()).into_iter().map(|a| if let Action::Add(d) = a { d.title } else { String::new() }).collect::<Vec<_>>();
        assert_eq!(titles("Thêm việc: gọi cho Linh chiều mai"), ["Gọi cho Linh chiều mai"]);
        assert_eq!(titles("nhắc mình mua sữa\n\ntrả sách"), ["Mua sữa", "Trả sách"]);
        assert_eq!(titles("mua bóng đèn"), ["Mua bóng đèn"]);
    }

    #[test]
    fn asking_about_today_is_not_a_new_task() {
        assert!(asks_today("Hôm nay làm gì trước?"));
        assert!(asks_today("hom nay con may viec"));
        assert!(!asks_today("Thêm việc: hôm nay làm gì đó vui"));
        assert!(!asks_today("Mua sữa"));
    }

    #[test]
    fn long_work_reads_as_hours() {
        assert_eq!([span(45), span(60), span(95), span(240)], ["45 phút", "1 tiếng", "1 tiếng rưỡi", "4 tiếng"]);
    }
}
