//! Chọn nơi để, ngày, Priority và Effort cho một việc chưa thêm. Thanh Add task, tấm ở đáy điện thoại và thẻ giọng nói
//! dùng chung, chỉ khác nơi cất bản nháp.
use crate::prelude::*;
use blitz_core::count::Preset;
use blitz_core::note::{LineKind, parse};
use blitz_core::time::{Hours, retime};
use blitz_core::{Count, Form, Repeat, fmt};

/// Một bản nháp đang soạn: đọc ở đâu và ghi vào đâu.
#[derive(Clone, Copy)]
pub struct Sketch {
    pub draft: Signal<Draft>,
    /// Nơi đã chọn; `None` là theo nơi đang mở.
    pub seat: Signal<Option<Seat>>,
    pub set: Callback<Draft>,
    pub sit: Callback<Option<Seat>>,
}

impl Sketch {
    /// Bản nháp của thanh Add task.
    pub fn bar(s: State) -> Sketch {
        Sketch {
            draft: s.draft.into(),
            seat: s.seat.into(),
            set: Callback::new(move |d| s.draft.set(d)),
            sit: Callback::new(move |to| s.seat.set(to)),
        }
    }

    pub fn change(self, f: impl FnOnce(&mut Draft)) {
        let mut d = self.draft.get_untracked();
        f(&mut d);
        self.set.run(d);
    }

    /// Nơi việc này sẽ nằm.
    pub fn home(self, s: State) -> Seat {
        let seat = self.seat.get();
        s.app.with(|d| seat.filter(|x| seat_lives(d, x))).unwrap_or_else(|| s.home())
    }

    /// Đang soạn một đếm ngày, không phải một việc.
    pub fn counts(self) -> bool {
        self.draft.with(|d| d.form == Form::Count)
    }

    /// "24 – 27/12, 15:00, mỗi tuần", hoặc "Đếm ngày, còn 44 ngày".
    pub fn when(self, s: State) -> String {
        let d = self.draft.get();
        if let Some(r) = d.reading(s.app.clock.get().today()) {
            return r.chip();
        }
        let t = blitz_core::Task { plan: d.plan, time: d.time, until: d.until, repeat: d.repeat, ..Default::default() };
        fmt::when(&t, s.app.clock.get().today())
    }
}

#[component]
pub fn PickDate(x: Sketch, #[prop(optional)] phone: bool, #[prop(into, optional)] tall: Signal<String>) -> impl IntoView {
    let s = State::here();
    let today = calc(move || s.app.clock.get().today());
    // Chọn giờ hay cách lặp trước khi chọn ngày thì hiểu là hôm nay.
    let or_today = move |d: &mut Draft, set: bool| {
        if set && d.plan.is_none() {
            d.plan = Some(Plan::on(s.today()));
        }
    };
    let on_plan = move |plan: Option<Plan>| {
        x.change(|d| {
            d.plan = plan;
            match plan {
                None => (d.time, d.until, d.repeat) = (None, None, None),
                // Giờ kết thúc chỉ có nghĩa trong một ngày.
                Some(p) if p.days() > 1 => d.until = None,
                Some(_) => {}
            }
        })
    };
    let on_time = move |(time, until): Hours| {
        x.change(|d| {
            (d.time, d.until) = retime((d.time, d.until), (time, until));
            or_today(d, time.is_some());
        })
    };
    let on_repeat = move |repeat: Option<Repeat>| {
        x.change(|d| {
            or_today(d, repeat.is_some());
            d.repeat = repeat;
        })
    };
    let time = calc(move || x.draft.with(|d| d.time));
    let on_turn = move |count: bool| x.change(|d| d.turn(if count { Form::Count } else { Form::Todo }, s.today()));
    let page = move |(count, top): (bool, ChildrenFn)| {
        if count {
            view! {
                <CountPicker phone=phone tall=tall today=today time=time
                    count=calc(move || x.draft.with(|d| d.count.as_deref().cloned()).unwrap_or_default())
                    title=calc(move || x.draft.with(|d| d.title.trim().to_owned()))
                    hue=calc(move || x.draft.with(|d| d.hue.unwrap_or_default().as_str()))
                    on_count=move |count: Count| x.change(|d| d.count = Some(count.into()))
                    on_hue=move |hue: Hue| x.change(|d| d.hue = Some(hue))
                    on_time=move |t: Minute| x.change(|d| (d.time, d.until) = retime((d.time, d.until), (Some(t), None)))
                    on_preset=move |p: Preset| x.change(|d| p.fill(d, s.today()))>
                    {top()}
                </CountPicker>
            }
            .into_any()
        } else {
            view! {
                <DatePicker phone=phone tall=tall today=today
                    plan=calc(move || x.draft.with(|d| d.plan))
                    time=time until=calc(move || x.draft.with(|d| d.until))
                    repeat=calc(move || x.draft.with(|d| d.repeat.clone()))
                    on_plan=on_plan on_time=on_time on_repeat=on_repeat>
                    {top()}
                </DatePicker>
            }
            .into_any()
        }
    };
    let single = calc(move || x.draft.with(|d| d.form == Form::Note));
    view! { <DatePager count=calc(move || x.counts()) single=single on_turn=on_turn page=page /> }
}

/// `done` chạy khi chọn xong bằng chuột hay ngón tay. Đi bằng phím mũi tên thì bảng vẫn mở để đi tiếp.
#[component]
pub fn PickLevel(x: Sketch, #[prop(optional)] phone: bool, #[prop(into)] done: On<()>) -> impl IntoView {
    let keyed = || js_sys::Reflect::get(&window(), &"event".into()).ok().and_then(|e| js_sys::Reflect::get(&e, &"type".into()).ok()).is_some_and(|t| t == "keydown");
    view! {
        <MiniMatrix phone=phone fluid=true
            priority=calc(move || x.draft.with(|d| d.priority))
            effort=calc(move || x.draft.with(|d| d.effort.unwrap_or_default()))
            spot=calc(move || x.draft.with(|d| d.spot))
            on_pick=move |(priority, effort, spot): (Priority, Effort, Spot)| {
                x.change(|d| (d.priority, d.effort, d.spot) = (priority, Some(effort), Some(spot)));
                if !keyed() {
                    done.call(());
                }
            } />
    }
}

#[component]
pub fn PickPlace(x: Sketch, #[prop(optional)] phone: bool, #[prop(into, default = 560.0.into())] tall: Signal<f64>, #[prop(into)] done: On<()>) -> impl IntoView {
    let s = State::here();
    let folders = s.app.memo(|d, _| places(d));
    let value = calc(move || seat_id(&x.home(s)));
    let pick = move |id: String| {
        x.sit.run(Some(s.app.peek(|d| seat_of(d, &id))));
        done.call(());
    };
    view! { <PlaceMenu phone=phone folders=folders value=value tall=tall on_pick=pick /> }
}

/// Id mà `PlaceMenu` dùng cho một nơi: của Section, hoặc của thư mục khi nằm ngoài Section.
pub fn seat_id(seat: &Seat) -> String {
    seat.section.clone().or(seat.folder.clone()).unwrap_or_else(|| blitz_core::INBOX.into())
}

pub fn seat_of(d: &Data, id: &str) -> Seat {
    match d.sections.get(id) {
        Some(sec) => Seat { folder: sec.folder.clone(), section: Some(sec.id.clone()) },
        None => Seat { folder: (id != blitz_core::INBOX).then(|| id.to_owned()), section: None },
    }
}

/// Ba chip: nơi để, ngày, mức quan trọng. Đếm ngày thì không có mức quan trọng. Dấu x trong chip bỏ đúng điều đó.
/// `all` là hiện cả chip chưa chọn gì.
#[component]
pub fn PickChips(x: Sketch, #[prop(optional)] all: bool, #[prop(into)] open: On<Pop>) -> impl IntoView {
    let s = State::here();
    let place = Memo::new(move |_| {
        let home = x.home(s);
        s.app.with(|d| {
            let (icon, hue) = d.folder_look(home.folder.as_deref());
            (seat_name(d, &home), icon.to_owned(), hue.as_str())
        })
    });
    let chosen = Memo::new(move |_| x.seat.with(Option::is_some));
    let counts = Memo::new(move |_| x.counts());
    let dated = Memo::new(move |_| counts.get() || x.draft.with(|d| d.plan.is_some()));
    let day_icon = calc(move || if counts.get() { "hourglass" } else { "calendar" });
    let day_hue = calc(move || x.draft.with(|d| if d.form == Form::Count { d.hue.unwrap_or_default().as_str() } else { "sky" }));
    let leveled = Memo::new(move |_| x.draft.with(|d| d.priority != Priority::None || d.effort.is_some()));
    let when = calc(move || Some(x.when(s)).filter(|w| !w.is_empty()).unwrap_or_else(|| t!("Chưa có ngày").into()));
    let level = calc(move || x.draft.with(|d| format!("{}, {}", d.priority.label(), d.effort.unwrap_or_default().label())));
    let level_hue = calc(move || x.draft.with(|d| match d.priority {
        Priority::High => "coral",
        Priority::Medium => "yellow",
        _ => "sky",
    }));
    let (see_day, see_level) = (calc(move || all || dated.get()), calc(move || !counts.get() && (all || leveled.get())));
    let clear = move |on: bool, f: fn(Sketch)| if on { On::from(move |_: ev::MouseEvent| f(x)) } else { On::default() };
    view! {
        {move || {
            let off = clear(chosen.get(), |x| x.sit.run(None));
            view! { <Chip label=calc(move || place.get().0) icon=calc(move || place.get().1) hue=calc(move || place.get().2) on=chosen on_press=move |_| open.call(Pop::Place) on_clear=off /> }
        }}
        <Show when=yes!(see_day)>
            {move || {
                let off = if counts.get() {
                    On::from(move |_: ev::MouseEvent| x.change(|d| d.turn(Form::Todo, s.today())))
                } else {
                    clear(dated.get(), |x| x.change(|d| (d.plan, d.time, d.until, d.repeat) = (None, None, None, None)))
                };
                view! { <Chip label=when icon=day_icon hue=day_hue on=dated on_press=move |_| open.call(Pop::Date) on_clear=off /> }
            }}
        </Show>
        <Show when=yes!(see_level)>
            {move || {
                let off = clear(leveled.get(), |x| x.change(|d| (d.priority, d.effort, d.spot) = (Priority::None, None, None)));
                view! { <Chip label=level icon="grid-2x2" hue=level_hue on=leveled on_press=move |_| open.call(Pop::Matrix) on_clear=off /> }
            }}
        </Show>
    }
}

/// Ảnh, file và board gần đây, để gắn lại mà không phải tìm trên máy.
#[derive(Clone, Default, PartialEq)]
pub struct Recent {
    pub pics: Vec<Attach>,
    pub files: Vec<Attach>,
    pub boards: Vec<Attach>,
}

pub fn recent(d: &Data) -> Recent {
    let mut out = Recent::default();
    let mut tasks: Vec<_> = d.live_tasks().filter(|t| t.note.contains("](") || t.note.contains("[[")).collect();
    tasks.sort_by_key(|t| std::cmp::Reverse(t.touched_at.or(t.created)));
    let add = |list: &mut Vec<Attach>, most: usize, a: Attach| {
        if list.len() < most && !list.iter().any(|x| x.src == a.src && x.label == a.label) {
            list.push(a);
        }
    };
    for line in tasks.into_iter().flat_map(|t| parse(&t.note)) {
        match line.kind {
            LineKind::Image { src } => add(&mut out.pics, 6, Attach { label: line.body, kind: "JPG".into(), src }),
            LineKind::File { label, target } if label != "BOARD" => add(&mut out.files, 4, Attach { label: line.body, kind: label, src: target }),
            _ => {}
        }
    }
    let mut boards: Vec<_> = d.boards.values().filter(|b| b.trashed.is_none()).collect();
    boards.sort_by_key(|b| std::cmp::Reverse(b.touched_at.or(b.created)));
    out.boards = boards.into_iter().take(6).map(|b| Attach { label: b.name.clone(), kind: "BOARD".into(), src: format!("board:{}", b.id) }).collect();
    out
}

/// Bảng đính kèm. `give` nhận món vừa chọn, `take` nhận các file lấy từ máy.
#[component]
pub fn PickFile(#[prop(optional)] phone: bool, #[prop(into)] give: On<Attach>, #[prop(into)] take: On<Vec<web_sys::File>>) -> impl IntoView {
    let s = State::here();
    let now = s.app.memo(|d, _| recent(d));
    view! { <AttachMenu phone=phone pics=sig!(now.pics) files=sig!(now.files) boards=sig!(now.boards) on_pick=give on_files=take /> }
}
