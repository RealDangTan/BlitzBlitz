//! Trang trưng bày của `parts`: `bash .tools/show.sh parts`, rồi `node .tools/pw/same.mjs parts DatePicker`.
//! Dữ liệu mẫu của bản vẽ nằm ở đây, không nằm trong component.
use blitz_core::fmt::parse_time;
use blitz_core::note::Peek;
use blitz_core::remind::HabitFace;
use blitz_core::time::{Hours, add_days, clamp_day, retime};
use blitz_core::act::{Draft, Edit};
use blitz_core::count::Preset;
use blitz_core::{Count, Every, Form, Hue, Plan, Remind, Repeat, Spot, Status, Tag, Task};
use kit::demo::{Props, run};
use parts::prelude::*;
use wasm_bindgen::JsCast;

fn show(name: &str, p: &Props) -> Option<AnyView> {
    let p = p.clone();
    let phone = p.flag("phone");
    Some(match name {
        "AttachMenu" => view! {
            <AttachMenu start=p.word("start") pics=pics() files=files() boards=boards() on_pick=p.on("onPick") on_files=p.on("onFiles") phone=phone />
        }
        .into_any(),
        "CountCard" => view! {
            <CountCard title=p.text("title") face=p.json::<CountFace>("face").unwrap_or_default() hue=p.word("hue") alarm=p.flag("alarm") where_=p.text("where") wide=p.flag("wide") selected=p.flag("selected") lifted=p.flag("lifted")
                on_open=p.on("onOpen") on_grab=p.on("onGrab") phone=phone />
        }
        .into_any(),
        "CountPaper" => view! {
            <CountPaper title=p.text("title") face=p.json::<CountFace>("face").unwrap_or_default() hue=p.word("hue") alarm=p.flag("alarm") where_=p.text("where") wide=p.flag("wide") phone=phone />
        }
        .into_any(),
        "CountPicker" => count_picker(&p),
        "DatePager" => date_pager(&p),
        "DatePicker" => date_picker(&p),
        "IconPick" => view! { <IconPick icon=p.text("icon") hue=p.word("hue") tall=p.text("tall") on_pick=p.on("onPick") phone=phone /> }.into_any(),
        "MarkdownDoc" => markdown_doc(&p),
        "PhotoViewer" => view! { <PhotoViewer src=p.text("art") label=p.text("label") on_remove=p.on("onRemove") /> }.into_any(),
        "MiniMatrix" => {
            let (priority, effort) = (priority(&p.text("priority")), effort(&p.text("effort")).unwrap_or_default());
            let spot = p.json::<Spot>("xy");
            view! { <MiniMatrix priority=priority effort=effort spot=spot fluid=p.flag("fluid") on_pick=p.on("onPick") phone=phone /> }.into_any()
        }
        "PlaceMenu" => view! {
            <PlaceMenu label=p.text("label") tall=p.num("tall") folders=p.json("folders").unwrap_or_else(folders) value=p.text("value") on_pick=p.on("onPick") phone=phone />
        }
        .into_any(),
        "AlarmMark" => view! { <AlarmMark alarm=p.flag("alarm") alarms=p.num("alarms") as usize ink=p.word("ink") /> }.into_any(),
        "NoteCard" => view! {
            <NoteCard title=p.text("title") body=p.json::<Vec<Peek>>("body").unwrap_or_default() hue=p.word("hue") tags=tags(&p.json::<Vec<DrawnTag>>("tags").unwrap_or_default()) date=p.text("date") alarm=p.flag("alarm") alarms=p.num("alarms") as usize
                art=p.text("art") where_=p.text("where") tilt=p.num("tilt") wide=p.flag("wide") phone=phone selected=p.flag("selected") lifted=p.flag("lifted") on_open=p.on("onOpen") on_grab=p.on("onGrab") />
        }
        .into_any(),
        "NoteChip" => view! { <NoteChip title=p.text("title") hue=p.word("hue") icon=p.text("icon") date=p.text("date") selected=p.flag("selected") lifted=p.flag("lifted") on_open=p.on("onOpen") on_grab=p.on("onGrab") /> }.into_any(),
        "ReminderCard" => view! {
            <ReminderCard title=p.text("title") line=p.text("line") seen=p.flag("seen") more=p.num("more") as usize tail=p.num("tail") keys=p.flag("keys") on_open=p.on("onOpen") on_done=p.on("onDone") on_close=p.on("onClose") on_later=p.on("onLater") phone=phone />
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
        "HabitPop" => {
            let d = HabitFace {
                title: "Đọc sách".into(),
                icon: "book-open".into(),
                hue: Hue::Grape,
                days: 12,
                today: u32::from(!p.text("step").is_empty()),
                goal: 1,
                streak: "Chuỗi 5 ngày".into(),
                week: "Tuần này 3 trên 5 ngày".into(),
                least: "Ít nhất: đọc một trang".into(),
            };
            let step = match p.text("step").as_str() {
                "won" => DueStep::Won,
                "tell" => DueStep::Tell,
                _ => DueStep::Ask,
            };
            view! {
                <HabitPop d=Signal::stored(d) line="21:00, đến giờ rồi" step=Signal::stored(step) prize="+10 XP, vì Habit. +2 xu" feel=p.num("feel") as u8 text=p.text("text") more=p.num("more") as usize
                    full=p.flag("full") tail=p.num("tail") keys=p.flag("keys") on_open=p.on("onOpen") on_close=p.on("onClose") />
            }
            .into_any()
        }
        "Grip" => view! { <Grip label=p.text("label") /> }.into_any(),
        "SectionCard" => {
            let empty = p.flag("empty");
            view! {
                <SectionCard title=p.text("title") hue=p.word("hue") count=p.text("count") over=p.flag("over") editing=p.flag("editing") empty=empty empty_text=p.text("emptyText")
                    movable=p.flag("movable") fixed=p.flag("fixed") phone=p.flag("phone") fill=p.flag("fill") most=p.text("most") stick=p.num("stick") sticky=p.flag("sticky") on_add=p.on("onAdd") on_menu=p.on("onMenu") on_grab=p.on("onGrab")
                    on_name=p.on("onName") on_name_key=p.on("onNameKey") on_name_done=p.on("onNameDone") on_hue=p.on("onHue")>
                    {(!empty).then(|| view! {
                        <TaskRow title="Gửi báo giá Company A" priority="high" date="Hôm nay" />
                        <TaskRow title="Trả sách thư viện" priority="low" date="" />
                        <TaskRow title="Tưới cây" done=true />
                    })}
                </SectionCard>
            }
            .into_any()
        }
        "SubTools" => view! { <SubTools time=p.text("time") rings=p.flag("rings") open=p.flag("open") touch=p.flag("touch") editing=p.flag("editing") on_alarm=p.on("onAlarm") on_remove=p.on("onRemove") /> }.into_any(),
        "TagMenu" => tag_menu(&p),
        "TaskPanel" => task_panel(&p),
        "TaskRow" if p.flag("live") => {
            let (done, opened) = (RwSignal::new(false), RwSignal::new(0));
            view! {
                <TaskRow title=calc(move || format!("Mở {} lần", opened.get())) done=done phone=phone wide=p.flag("wide") on_toggle=move |_| done.update(|d| *d = !*d) on_open=move |_| opened.update(|n| *n += 1) />
            }
            .into_any()
        }
        "TaskRow" => view! {
            <TaskRow title=p.text("title") priority=p.word("priority") date=p.text("date") effort=p.word("effort") where_=p.text("where") art=p.text("art") note=p.flag("note") alarm=p.flag("alarm") alarms=p.num("alarms") as usize
                done=p.flag("done") wide=p.flag("wide") phone=phone selected=p.flag("selected") lifted=p.flag("lifted") tags=tags(&p.json::<Vec<DrawnTag>>("tags").unwrap_or_default())
                on_toggle=p.on("onToggle") on_open=p.on("onOpen") on_grab=p.on("onGrab") />
        }
        .into_any(),
        _ => return None,
    })
}

/// Tag trên bản vẽ gọi tên là `title`.
#[derive(Clone, Default, serde::Deserialize)]
#[serde(default)]
struct DrawnTag {
    id: String,
    title: String,
    icon: String,
    hue: Hue,
    on: bool,
}

impl DrawnTag {
    fn id(&self) -> String {
        if self.id.is_empty() { self.title.clone() } else { self.id.clone() }
    }
}

fn tags(drawn: &[DrawnTag]) -> Vec<Tag> {
    drawn.iter().map(|t| Tag { id: t.id(), name: t.title.clone(), icon: t.icon.clone(), hue: t.hue, ..Tag::default() }).collect()
}

fn sample_tags() -> Vec<DrawnTag> {
    let tag = |title: &str, icon: &str, hue, on| DrawnTag { id: String::new(), title: title.into(), icon: icon.into(), hue, on };
    vec![tag("Khách hàng", "briefcase", Hue::Sky, true), tag("Ở nhà", "house", Hue::Mint, false), tag("Chờ", "hourglass", Hue::Yellow, false)]
}

/// Danh sách tag tự nhớ lấy, như khi nằm trong app.
#[derive(Clone, Copy)]
struct Shelf {
    all: RwSignal<Vec<Tag>>,
    picked: RwSignal<Vec<String>>,
}

impl Shelf {
    fn new(drawn: &[DrawnTag]) -> Shelf {
        let picked = drawn.iter().filter(|t| t.on).map(DrawnTag::id).collect();
        Shelf { all: RwSignal::new(tags(drawn)), picked: RwSignal::new(picked) }
    }
    fn toggle(self, id: String) {
        self.picked.update(|p| match p.iter().position(|x| *x == id) {
            Some(i) => _ = p.remove(i),
            None => p.push(id),
        });
    }
    fn make(self, t: Tag) {
        self.toggle(t.name.clone());
        self.all.update(|all| all.push(Tag { id: t.name.clone(), ..t }));
    }
    fn save(self, t: Tag) {
        self.all.update(|all| all.iter_mut().filter(|g| g.id == t.id).for_each(|g| *g = t.clone()));
    }
    fn drop(self, id: String) {
        self.all.update(|all| all.retain(|g| g.id != id));
    }
}

fn tag_menu(p: &Props) -> AnyView {
    let given = p.json::<Vec<DrawnTag>>("tags");
    if given.is_none() {
        // Bản vẽ chỉ tự đưa con trỏ vào ô khi được nối dữ liệu.
        let blur = || _ = document().active_element().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()).map(|e| e.blur());
        request_animation_frame(blur);
    }
    let s = Shelf::new(&given.unwrap_or_else(sample_tags));
    view! {
        <TagMenu tags=s.all picked=s.picked q=p.text("q") on_toggle=move |id| s.toggle(id) on_make=move |t| s.make(t) on_save=move |t| s.save(t) on_drop=move |id| s.drop(id) phone=p.flag("phone") />
    }
    .into_any()
}

/// Ô `data` của bản vẽ.
#[derive(Clone, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct DrawnPanel {
    title: String,
    done: bool,
    priority: String,
    effort: String,
    xy: Option<Spot>,
    place: String,
    place_id: String,
    day: Option<i64>,
    end: Option<i64>,
    time: String,
    repeat: String,
    tags: Vec<DrawnTag>,
    all_tags: Vec<DrawnTag>,
    desc: String,
    saved: String,
    has_result: bool,
    result: String,
    head: f64,
    place_open: bool,
    date_open: bool,
    matrix_open: bool,
    tag_open: bool,
    insert: String,
    /// Của app: hạn chót và trạng thái.
    deadline: Option<i64>,
    status: Status,
    form: Form,
    hue: Option<Hue>,
}

impl Default for DrawnPanel {
    fn default() -> Self {
        DrawnPanel {
            title: "Vẽ 3 phương án màn chọn góc ngồi".into(),
            done: false,
            priority: "high".into(),
            effort: "1 tiếng".into(),
            xy: None,
            place: "Inbox, Quan trọng".into(),
            place_id: String::new(),
            day: Some(0),
            end: None,
            time: "15:00".into(),
            repeat: String::new(),
            tags: vec![sample_tags().remove(0)],
            all_tags: vec![],
            desc: "## Cần có\n- 3 hướng **khác hẳn** nhau\n- Xem được ảnh góc ngồi\n- [x] Vẽ sơ đồ quán\n- [ ] Chọn 2 góc máy\n![Nháp 3 hướng](wire)\n[[App đặt bàn cà phê|BOARD]]".into(),
            saved: "Tự lưu".into(),
            has_result: false,
            result: String::new(),
            head: 0.0,
            place_open: false,
            date_open: false,
            matrix_open: false,
            tag_open: false,
            insert: String::new(),
            deadline: None,
            status: Status::Open,
            form: Form::Todo,
            hue: None,
        }
    }
}

/// Một thay đổi tới từ máy khác, sau `ms` mili giây: để thử lúc đang gõ.
#[derive(serde::Deserialize)]
struct After {
    ms: u64,
    title: Option<String>,
    note: Option<String>,
    id: Option<String>,
}

fn task_panel(p: &Props) -> AnyView {
    let d = p.json::<DrawnPanel>("data").unwrap_or_default();
    let on = |n: i64| add_days(today(), n);
    let task = RwSignal::new(Task {
        id: "t1".into(),
        title: d.title.clone(),
        note: d.desc.clone(),
        priority: priority(&d.priority),
        effort: effort(&d.effort).unwrap_or_default(),
        spot: d.xy,
        plan: d.day.map(|a| Plan::span(on(a), on(d.end.unwrap_or(a)))),
        time: parse_time(&d.time),
        repeat: repeat(&d.repeat),
        deadline: d.deadline.map(on),
        status: d.status,
        done_at: d.done.then_some(1),
        form: d.form,
        hue: d.hue,
        tags: d.tags.iter().map(DrawnTag::id).collect(),
        ..Task::default()
    });
    let known = if d.all_tags.is_empty() { &d.tags } else { &d.all_tags };
    let s = Shelf::new(known);
    let pop = RwSignal::new(match (d.place_open, d.date_open, d.matrix_open, d.tag_open, d.insert.as_str()) {
        (true, ..) => TaskPop::Place,
        (_, true, ..) => TaskPop::Date,
        (_, _, true, ..) => TaskPop::Matrix,
        (_, _, _, true, _) => TaskPop::Tag,
        (.., "pic") => TaskPop::Pic,
        (.., "file") => TaskPop::File,
        (.., "board") => TaskPop::Board,
        _ => TaskPop::Shut,
    });
    let result = RwSignal::new(d.has_result.then(|| d.result.clone()));
    // Chữ được lưu nằm ở đây để trang thử đọc lại.
    let log = |s: String| _ = document().body().map(|b| b.set_attribute("data-saved", &s));
    let edit = move |(id, edits): (String, Vec<Edit>)| {
        for e in edits {
            log(format!("{id}: {e:?}"));
            task.update(|t| {
                if t.id != id {
                    return;
                }
                match e {
                    Edit::Title(s) => t.title = s.trim().into(),
                    Edit::Note(s) => t.note = s,
                    Edit::Priority(p) => t.priority = p,
                    Edit::Effort(e) => t.effort = e,
                    Edit::Spot(s) => t.spot = s,
                    Edit::Plan(p) => t.plan = p,
                    Edit::Time(a, b) => (t.time, t.until) = retime((t.time, t.until), (a, b)),
                    Edit::Repeat(r) => t.repeat = r,
                    Edit::Remind(r) => t.remind = r,
                    Edit::Deadline(d) => t.deadline = d,
                    Edit::Tags(ids) => t.tags = ids,
                    Edit::Hue(h) => t.hue = h,
                    Edit::Form(f) => t.form = f,
                    Edit::Count(c) => (t.form, t.count) = (Form::Count, Some(c)),
                    _ => {}
                }
            });
        }
    };
    if let Some(a) = p.json::<After>("after") {
        let change = move || {
            task.update(|t| {
                t.title = a.title.unwrap_or(t.title.clone());
                t.note = a.note.unwrap_or(t.note.clone());
                t.id = a.id.unwrap_or(t.id.clone());
            })
        };
        set_timeout(change, std::time::Duration::from_millis(a.ms));
    }
    let files_in = |(files, put): (Vec<web_sys::File>, On<Vec<Attach>>)| {
        put.call(files.iter().map(|f| Attach { src: "desk".into(), ..Attach::kept(&f.name(), &f.type_(), "") }).collect());
    };
    let set = move |status: Status| move |_: String| task.update(|t| t.status = status);
    let later = move |_: String| task.update(|t| (t.status, t.deadline) = (Status::Someday, None));
    let make = move |t: Tag| {
        s.make(t.clone());
        task.update(|x| x.tags.push(t.name));
    };
    view! {
        <TaskPanel task=task today=today() place=d.place place_id=d.place_id places=folders() tags=s.all result=result saved=d.saved head=d.head
            pics=pics() files=files() boards=boards() pop=pop phone=p.flag("phone") full=p.flag("full") on_pop=move |w| pop.set(w) on_edit=edit on_result=move |(_, s)| result.set(Some(s))
            on_toggle=move |_| task.update(|t| t.done_at = if t.done_at.is_some() { None } else { Some(1) }) on_tag_make=make on_tag_save=move |t| s.save(t) on_tag_drop=move |id| s.drop(id)
            on_form=move |(_, form)| task.update(|t| t.form = form) on_files=files_in on_later=later on_drop=set(Status::Dropped) on_reopen=set(Status::Open) {..} style="display: block; height: 100%" />
    }
    .into_any()
}

/// Bản vẽ coi hôm nay là thứ Tư 23/12/2026 và đếm ngày từ đó.
fn today() -> Day {
    Day::from_ymd_opt(2026, 12, 23).unwrap()
}

fn plan(p: &Props) -> Option<Plan> {
    let day = p.json::<i64>("day")?;
    Some(Plan::span(add_days(today(), day), add_days(today(), p.json("end").unwrap_or(day).max(day))))
}

fn repeat(word: &str) -> Option<Repeat> {
    let every = match word {
        "day" => Every::Day,
        "week" => Every::Week,
        "month" => Every::Month,
        "year" => Every::Year,
        _ => return None,
    };
    Some(Repeat::every(every))
}

/// Tự giữ điều vừa chọn, như khi nằm trong app.
fn date_picker(p: &Props) -> AnyView {
    let (phone, full) = (p.flag("phone"), p.flag("full"));
    let (day, time, again) = (RwSignal::new(plan(p)), RwSignal::new(parse_time(&p.text("time"))), RwSignal::new(repeat(&p.text("repeat"))));
    let until = RwSignal::new(parse_time(&p.text("until")));
    let remind = RwSignal::new(None::<Remind>);
    let deadline = RwSignal::new(p.json::<i64>("deadline").map(|n| add_days(today(), n)));
    let on_time = move |to: Hours| {
        let (a, b) = retime((time.get_untracked(), until.get_untracked()), to);
        time.set(a);
        until.set(b);
    };
    view! {
        <DatePicker today=today() plan=day time=time repeat=again on_plan=move |d| day.set(d) on_time=on_time on_repeat=move |r| again.set(r)
            full=full until=until remind=remind deadline=deadline on_remind=move |r| remind.set(r) on_deadline=move |d| deadline.set(d) phone=phone tall=p.text("tall") />
    }
    .into_any()
}

/// Đếm ngày trên bản vẽ: `day` đếm từ hôm nay, các kiểu viết như trong `core`.
fn count(p: &Props) -> Count {
    let known = Count { day: add_days(today(), p.json("day").unwrap_or(45)), ..p.json("count").unwrap_or_default() };
    if known.icon.is_empty() { Count { icon: "flower-2".into(), ..known } } else { known }
}

/// Tự giữ điều vừa chọn. Có `ready` thì hiện các dịp có sẵn, như lúc tạo mới.
fn count_picker(p: &Props) -> AnyView {
    let draft = RwSignal::new(Draft { title: p.text("title"), form: Form::Count, hue: Hue::parse(&p.text("hue")), count: Some(count(p).into()), time: parse_time(&p.text("time")), ..Draft::default() });
    let take = On::from(move |x: Preset| draft.update(|d| x.fill(d, today())));
    view! {
        <CountPicker today=today() count=calc(move || draft.with(|d| d.count.clone()).unwrap_or_default()) title=calc(move || draft.with(|d| d.title.clone()))
            hue=calc(move || draft.with(|d| d.hue.unwrap_or_default().as_str())) time=calc(move || draft.with(|d| d.time)) on_count=move |c| draft.update(|d| d.count = Some(c))
            on_hue=move |h| draft.update(|d| d.hue = Some(h)) on_time=move |t| draft.update(|d| d.time = Some(t)) on_preset=if p.flag("ready") { take } else { On::default() } phone=p.flag("phone") tall=p.text("tall") />
    }
    .into_any()
}

fn date_pager(p: &Props) -> AnyView {
    let on = RwSignal::new(p.flag("count"));
    let (count, phone) = (RwSignal::new(count(p)), p.flag("phone"));
    let plan = RwSignal::new(plan(p));
    let page = move |(days, top): (bool, ChildrenFn)| {
        if days {
            view! { <CountPicker today=today() count=count on_count=move |c| count.set(c) on_hue=|_| () on_time=|_| () phone=phone>{top()}</CountPicker> }.into_any()
        } else {
            view! { <DatePicker today=today() plan=plan on_plan=move |d| plan.set(d) phone=phone>{top()}</DatePicker> }.into_any()
        }
    };
    view! { <DatePager count=on single=p.flag("single") on_turn=move |to| on.set(to) page=page /> }.into_any()
}

/// Bản vẽ không cất file thật: ảnh dán vào hiện thành một ảnh vẽ sẵn, file khác thành một dòng file.
fn drawn(f: &web_sys::File) -> String {
    let (name, image) = (f.name(), f.type_().starts_with("image/"));
    let kept = Attach::kept(&name, &f.type_(), "");
    Attach { src: if image { "desk".into() } else { String::new() }, ..kept }.line()
}

fn markdown_doc(p: &Props) -> AnyView {
    let doc = StoredValue::new(None::<DocHandle>);
    let on_files = move |files: Vec<web_sys::File>| {
        if let Some(doc) = doc.get_value() {
            files.iter().for_each(|f| doc.insert.call(drawn(f)));
        }
    };
    view! {
        <MarkdownDoc text=p.text("text") hint=p.text("hint") line=p.num("line") as i32 pic_height=p.text("picHeight") pic_max=p.num("picMax") tail=p.num("tail")
            starters=p.flag("starters") on_open=p.on("onOpen") on_ready=move |d| doc.set_value(Some(d)) on_files=on_files phone=p.flag("phone") />
    }
    .into_any()
}

fn priority(word: &str) -> Priority {
    Priority::ALL.into_iter().find(|p| p.as_str() == word).unwrap_or_default()
}

fn effort(label: &str) -> Option<Effort> {
    Effort::ALL.into_iter().find(|e| e.label() == label)
}

fn attach(label: &str, kind: &str, src: &str) -> Attach {
    Attach { label: label.into(), kind: kind.into(), src: src.into() }
}

fn pics() -> Vec<Attach> {
    vec![attach("Góc cửa sổ", "JPG", "window"), attach("Tách cà phê", "JPG", "cup"), attach("Đèn thả", "JPG", "lamp")]
}

fn files() -> Vec<Attach> {
    vec![attach("Báo giá v2", "PDF", ""), attach("Ghi chú phỏng vấn", "MD", "")]
}

fn boards() -> Vec<Attach> {
    vec![attach("App đặt bàn cà phê", "BOARD", ""), attach("Bộ nhận diện gốm", "BOARD", "")]
}

fn folders() -> Vec<PlaceFolder> {
    let folder = |id: &str, title: &str, icon: &str, hue, sections| PlaceFolder { id: id.into(), title: title.into(), icon: icon.into(), hue, sections };
    let section = |id: &str, title: &str, hue| PlaceSection { id: id.into(), title: title.into(), hue };
    let inbox = vec![section("s1", "Tạm thời", Hue::Yellow), section("s2", "Quan trọng", Hue::Coral), section("s3", "Tuần này", Hue::Sky)];
    vec![
        folder("inbox", "Inbox", "inbox", Hue::Sky, inbox),
        folder("personal", "Personal", "folder", Hue::Pink, vec![]),
        folder("company", "Company A", "folder", Hue::Grape, vec![]),
        folder("side", "Side Hustle", "folder", Hue::Coral, vec![]),
    ]
}

fn main() {
    run(show);
}
