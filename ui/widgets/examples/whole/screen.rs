//! Cả lớp desktop với một bộ trạng thái của bản vẽ: `{"set": {...}}`. Bản vẽ giả màn hình 1440x900 có taskbar bên trong,
//! nên ở đây đặt hình nền giả xuống dưới, giả luôn thông tin cửa sổ, và cho Zét đứng cao hơn đáy.
use crate::scene::DeskScene;
use blitz_core::model::Did;
use blitz_core::remind::{Reminder, What};
use blitz_core::wire::{DeskInfo, DeskScreen, Local, Snapshot, Widget, WidgetKind};
use blitz_core::{Completion, Habit, Plan, Pomo, PomoKind, Section, Sticky, Task};
use kit::demo::Props;
use serde_json::Value;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use widgets::desk::place::Stage;
use widgets::desk::{Layer, State};
use widgets::prelude::*;

const LOOK: &str = "position: relative; width: 100%; min-width: 1100px; height: 100vh; min-height: 700px; box-sizing: border-box; overflow: hidden; outline: 0; background: #cdebfb; color: #23284a; font-family: Nunito, 'Segoe UI', sans-serif; font-weight: 700; font-size: 15px; line-height: 1.35; user-select: none; -webkit-user-select: none";

pub fn show(p: &Props) -> AnyView {
    let set = Props(p.0["set"].clone());
    let time = if set.has("time") { set.text("time") } else { "15:00".into() };
    // Bản vẽ lấy thứ Tư 23/12/2026 làm hôm nay.
    let old = demo::clock();
    let day = blitz_core::time::add_days(old.today(), -1);
    let clock = Clock { now: old.at(day, minute(&time)), ..old };
    let size = |key: &str, or: f64| if p.has(key) { p.num(key) } else { or };
    let (w, h, scale) = (size("w", 1440.0), size("h", 900.0), size("scale", 1.0));
    let at = (size("x", 0.0) as i32, size("y", 0.0) as i32);

    // `ran`: đồng hồ Pomodoro trên bản vẽ chạy ngay từ lúc mở trang, nên lúc chụp nó đã trôi mất vài giây.
    let stored = demo::stored(records(&set, &clock, p.num("ran")));
    let local = local(&set, w, at, scale);
    kit::bridge::web::seed(clock, stored.clone(), local.clone(), Default::default());
    // Thử tương tác thì cần đồng hồ chạy; so hình thì đứng yên.
    let live = p.flag("live");
    let app = App::new(Snapshot { device: "web".into(), stored, local, ..Snapshot::default() }, clock, !live);
    provide_context(app);
    hear(app);
    // `ask`: lớp thật tự hỏi phần nền xem mình đang ở đâu, như trong app.
    if p.flag("ask") {
        return view! { <widgets::Desk /> }.into_any();
    }

    let whole = [at.0, at.1, (w * scale) as i32, (h * scale) as i32];
    let others: Vec<[i32; 4]> = serde_json::from_value(p.0["others"].clone()).unwrap_or_default();
    let info = DeskInfo {
        here: DeskScreen { scale, primary: !p.flag("second"), ..whole.into() },
        low: p.flag("low"),
        others: others.into_iter().map(DeskScreen::from).collect(),
    };
    let s = State::new(app, RwSignal::new(Stage::new(&info)), size("floor", 48.0));
    s.open.set(set.flag("open"));
    s.game.set(set.flag("game"));
    s.say.set(set.text("say"));
    if set.text("mood") == "happy" {
        s.mood.set(Some("happy"));
    }
    if set.flag("remind") {
        s.due.set(vec![Reminder { at: clock.now, what: What::Task, id: "b".into() }]);
    }
    let look = if p.flag("bare") { None } else { Some(LOOK) };
    match look {
        Some(look) => view! {
            <Layer s=s look=look>
                <DeskScene app=set.flag("app") time=time />
            </Layer>
        }
        .into_any(),
        None => view! { <Layer s=s /> }.into_any(),
    }
}

/// Giả tin của phần nền: `dispatchEvent(new CustomEvent('news', { detail: '{"desk":{"cursor":{"x":1,"y":1}}}' }))`.
fn hear(app: App) {
    let heard = Closure::<dyn Fn(web_sys::CustomEvent)>::new(move |e: web_sys::CustomEvent| {
        let Some(news) = e.detail().as_string().and_then(|s| serde_json::from_str::<Value>(&s).ok()) else { return };
        if let Ok(d) = serde_json::from_value(news["desk"].clone()) {
            app.desk.update(|n| *n = Some((n.map_or(0, |n| n.0) + 1, d)));
        }
        if let Ok(k) = serde_json::from_value(news["pomo"].clone()) {
            app.pomo.update(|n| *n = Some((n.map_or(0, |n| n.0) + 1, k)));
        }
        if let Ok(r) = serde_json::from_value::<Reminder>(news["remind"].clone()) {
            app.remind(r);
        }
    });
    let _ = window().add_event_listener_with_callback("news", heard.into_js_value().unchecked_ref());
}

fn minute(time: &str) -> Minute {
    let (h, m) = time.split_once(':').expect("giờ:phút");
    h.parse::<Minute>().expect("giờ") * 60 + m.parse::<Minute>().expect("phút")
}

fn records(set: &Props, clock: &Clock, ran: f64) -> Vec<Record> {
    let (day, now) = (clock.today(), clock.now);
    let made = Some(now - 86_400_000);
    let task = |id: &str, title: &str| Task { id: id.into(), created: made, title: title.into(), ..Task::default() };
    let high = |id: &str, title: &str, time| Task { priority: Priority::High, plan: Some(Plan::on(day)), time, ..task(id, title) };
    let habit = |id: &str, name: &str, icon: &str, hue, order| Habit {
        id: id.into(),
        created: made,
        name: name.into(),
        icon: icon.into(),
        hue,
        order,
        ..Habit::default()
    };
    let mut out: Vec<Record> = vec![
        Section { id: "qt".into(), created: made, name: "Quan trọng".into(), ..Section::default() }.into(),
        Task { done_at: Some(now - 3_600_000), ..high("a", "Gửi báo giá Company A", Some(840)) }.into(),
        Task { section: Some("qt".into()), ..high("b", "Vẽ 3 phương án màn chọn góc ngồi", Some(900)) }.into(),
        high("c", "Đóng tiền nhà", None).into(),
        habit("h1", "Uống nước", "glass-water", Hue::Coral, 1.0).into(),
        habit("h2", "Tập gym", "dumbbell", Hue::Coral, 2.0).into(),
        habit("h3", "Đọc sách", "book-open", Hue::Sky, 3.0).into(),
        habit("h4", "Vẽ mỗi ngày", "brush", Hue::Grape, 4.0).into(),
        Completion { id: "x4".into(), created: Some(now - 7_200_000), what: Did::Habit, of: "h4".into(), title: "Vẽ mỗi ngày".into(), day, at: now - 7_200_000, ..Completion::default() }.into(),
    ];
    for (i, n) in set.0["notes"].as_array().into_iter().flatten().enumerate() {
        let n = Props(n.clone());
        let linked = n.has("place") && !n.text("place").is_empty();
        if linked {
            out.push(task(&format!("t-{}", n.text("id")), &n.text("text")).into());
        }
        let sticky = Sticky {
            id: n.text("id"),
            created: made,
            text: n.text("text"),
            hue: Hue::parse(n.word("hue")).unwrap_or_default(),
            tilt: n.num("tilt"),
            order: i as f64,
            task: linked.then(|| format!("t-{}", n.text("id"))),
            ..Sticky::default()
        };
        out.push(sticky.into());
    }
    let p = Props(set.0["pomo"].clone());
    if p.has("mode") && p.text("mode") != "idle" {
        let rest = p.text("mode") == "rest";
        let (length, left) = (if rest { 300_000 } else { 1_500_000 }, (p.num("left") - ran) as Millis * 1000);
        let pomo = Pomo {
            id: "p".into(),
            created: Some(now),
            kind: if rest { PomoKind::Rest } else { PomoKind::Work },
            task: Some(p.text("task")),
            round: p.num("round") as u8,
            length,
            ends: p.flag("on").then_some(now + left),
            left,
            ..Pomo::default()
        };
        out.push(pomo.into());
    }
    out
}

/// Bản vẽ ghi chỗ đứng bằng px giao diện, tính từ mép phải; máy cất bằng px thật.
fn local(set: &Props, w: f64, at: (i32, i32), scale: f64) -> Local {
    let real = |x: f64, y: f64| (at.0 + (x * scale).round() as i32, at.1 + (y * scale).round() as i32);
    let mut out = Local { widgets: WidgetKind::ALL.map(Widget::new).to_vec(), ..Local::default() };
    for w1 in &mut out.widgets {
        if matches!(w1.kind, WidgetKind::Game | WidgetKind::Zet) {
            w1.on = true;
        }
        let pin = Props(set.0["pins"][w1.kind.as_str()].clone());
        if pin.has("r") {
            w1.desk = true;
            w1.at = Some(real(w - pin.num("r") - 312.0, pin.num("y")));
        }
    }
    for n in set.0["notes"].as_array().into_iter().flatten().map(|n| Props(n.clone())) {
        if n.has("x") {
            out.pins.insert(n.text("id"), real(n.num("x"), n.num("y")));
        }
    }
    out
}
