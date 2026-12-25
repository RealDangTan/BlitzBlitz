//! Trang trưng bày của màn Habit: `bash .tools/show.sh habit`, rồi `node .tools/pw/same.mjs habit Habit M-Habit`.
use blitz_core::time::clamp_day;
use blitz_core::wire::{Go, Local, Snapshot};
use habit::prelude::*;
use habit::{HabitScreen, State};
use kit::demo::{Props, run_on};
use serde_json::Value;
use std::collections::BTreeMap;

/// Bản vẽ màn Habit lấy hôm nay là 23/12/2026.
fn drawn_today() -> Day {
    clamp_day(2026, 12, 23)
}

fn show(name: &str, p: &Props) -> Option<AnyView> {
    let (p, phone) = (p.clone(), p.flag("phone"));
    let month = clamp_day(2026, if p.has("month") { p.num("month") as u32 + 1 } else { 12 }, 1);
    Some(match name {
        "HabitScreen" => screen(&p),
        "HabitForm" => {
            let hue = |label: &str, hue, on| Choice { id: label.into(), label: label.into(), hue, on };
            let sections = vec![hue("Cơ thể", "coral", false), hue("Sáng tạo", "grape", true), hue("Trí óc", "sky", false)];
            let step = match p.text("step").as_str() {
                "when" => FormStep::When,
                "who" => FormStep::Who,
                "review" => FormStep::Review,
                _ => FormStep::What,
            };
            let d = RwSignal::new(FormView { step, title: "Phác tay".into(), icon: "pencil".into(), hue: "grape", sched: Sched::default(), sections, ..FormView::default() });
            let go = move |to: FormStep| d.update(|d| d.step = to);
            let next = move |()| {
                if let Some(to) = d.with_untracked(|d| d.step).next() {
                    go(to);
                }
            };
            view! { <HabitForm d=d phone=phone goal=true on_step=On::from(go) on_next=On::from(next) /> }.into_any()
        }
        "HabitPanel" => {
            let d = PanelView {
                title: "Uống nước".into(),
                icon: "glass-water".into(),
                hue: "coral",
                place: "Cơ thể".into(),
                today_text: "Chưa ghi lần nào".into(),
                add_label: "Đã làm".into(),
                add_icon: "check".into(),
                today: drawn_today(),
                month,
                month_title: "Tháng 12".into(),
                month_text: "23 ngày".into(),
                log: drawn_log(1),
                year_title: "Cả năm".into(),
                year_text: "290 ngày".into(),
                counts: drawn_counts(),
                sched: Sched::from_goal(None, 1),
                note: "Một cốc lúc ngủ dậy, một cốc trước mỗi bữa ăn.".into(),
                ..PanelView::default()
            };
            view! { <HabitPanel d=d phone=phone /> }.into_any()
        }
        "HabitPhoto" => view! { <HabitPhoto art=p.text("art") title=p.text("title") width=if p.has("width") { p.num("width") } else { 168.0 } tilt=p.num("tilt") editing=p.flag("editing") /> }.into_any(),
        "HabitSchedule" => view! { <HabitSchedule value=Sched::default() hue=p.word("hue") phone=phone /> }.into_any(),
        "MonthDots" => view! { <MonthDots month=month today=drawn_today() log=drawn_log(p.num("goal").max(1.0) as u32) hue=p.word("hue") phone=phone /> }.into_any(),
        "YearDots" => view! { <YearDots counts=drawn_counts() month=p.num("month") as u32 + 1 hue=p.word("hue") phone=phone /> }.into_any(),
        "SectionPill" => view! {
            <SectionPill title=p.text("title") hue=p.word("hue") editing=p.flag("editing") nudge=p.num("nudge") can_drop=p.has("onDrop") on_press=p.on("onPress") phone=phone />
        }
        .into_any(),
        "HabitLogForm" => {
            let d = LogView { title: "Vẽ".into(), icon: "palette".into(), hue: "grape", date: "Hôm nay, 23/12".into(), now: true, old: false };
            view! { <HabitLogForm d=d feel=p.num("feel") as u8 text=p.text("text") on_feel=On::default() on_text=On::default() on_save=On::default() on_skip=On::default() on_drop=On::default() phone=phone /> }.into_any()
        }
        "HabitLogs" => {
            let row = |d, date: &str, feel, text: &str| LogRow { day: clamp_day(2026, 12, d), date: date.into(), feel, text: text.into() };
            let rows = vec![
                row(23, "Hôm nay, 23/12", 4, "Vẽ xong ba tư thế ngồi. **Nét dài** vui nhất."),
                row(21, "Thứ Hai, 21/12", 2, "Tay còn cứng, mai thử:\n- khởi động năm phút\n- bút chì 4B"),
                row(19, "Thứ Bảy, 19/12", 5, ""),
            ];
            view! { <HabitLogs rows=rows more=p.flag("more") on_open=On::default() on_more=On::default() /> }.into_any()
        }
        "HabitLegend" => view! { <HabitLegend select=p.flag("select") /> }.into_any(),
        _ => return None,
    })
}

/// `goal` là cần mấy lần một ngày. Từ 2 trở lên thì có ngày mới làm một phần.
fn drawn_log(goal: u32) -> BTreeMap<u32, (u32, u32)> {
    let times = |d: u32| if goal > 1 { d % goal + 1 } else { 1 };
    [1, 2, 3, 5, 7, 8, 9, 12, 14, 15, 16, 19, 21, 22].into_iter().map(|d| (d, (times(d), goal))).collect()
}

fn drawn_counts() -> Vec<u32> {
    vec![18, 20, 24, 22, 26, 25, 27, 26, 24, 28, 27, 23]
}

/// Cả màn, với bộ dữ liệu của bản vẽ và đúng ngày của nó. `set` là trạng thái lúc mở, viết như bản vẽ.
fn screen(p: &Props) -> AnyView {
    let clock = Clock::new(1_798_080_060_000 - 86_400_000, 420);
    let set: Value = p.json("set").unwrap_or_default();
    let mut records = if set["starter"] == true { demo::habits::starter() } else { demo::habits::records_at(&clock) };
    if set["settle"] == true {
        // Làm đủ lâu mà chưa hỏi lần nào: để xem câu hỏi thành nếp.
        for r in &mut records {
            if let Record::Habit(h) = r {
                h.settle_asked = 0;
            }
        }
    }
    let id_of = |kind: Kind, name: &str| {
        let found = records.iter().find(|r| match r {
            Record::Habit(h) => kind == Kind::Habit && h.name == name,
            Record::HabitGroup(g) => kind == Kind::HabitGroup && g.name == name,
            _ => false,
        });
        found.map(|r| r.id().to_owned()).unwrap_or_default()
    };
    let (sel, form) = (set["sel"].as_str().map(|n| id_of(Kind::Habit, n)), set.get("form").map(|f| {
        let text = |k: &str| f[k].as_str().unwrap_or_default().to_owned();
        let goal = (f["sched"]["kind"] == "days").then(|| f["sched"]["days"].as_array().map_or(3, |d| d.len() as u8));
        let group = id_of(Kind::HabitGroup, &text("s"));
        let hue = match text("s").as_str() {
            "Sáng tạo" => Hue::Grape,
            "Trí óc" => Hue::Sky,
            _ => Hue::Coral,
        };
        Form { step: FormStep::What, title: text("title"), icon: text("icon"), hue, own: false, group, at: None, goal, weekdays: vec![], daily: 1, cue: CueDraft::None, who: String::new(), least: String::new(), full: String::new(), journal: false }
    }));
    let stored = demo::stored(records);
    bridge::web::seed(clock, stored.clone(), Local::default(), Default::default());
    let app = App::new(Snapshot { device: "web".into(), stored, ..Snapshot::default() }, clock, true);
    provide_context(app);
    let s = State::new();
    provide_context(s);
    s.form.set(form);
    app.go.set(sel.map(Go::Habit));
    // `window.dispatchEvent(new Event('tab'))` là đổi sang tab khác, gọi lần nữa là quay lại.
    let here = RwSignal::new(true);
    let _ = window_event_listener_untyped("tab", move |_| here.update(|x| *x = !*x));
    view! {
        <Show when=move || here.get()>
            <HabitScreen />
        </Show>
    }
    .into_any()
}

fn main() {
    run_on(demo::stored(demo::habits::records()), show);
}
