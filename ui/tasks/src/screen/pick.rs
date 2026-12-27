//! Chọn nơi để, ngày, Priority và Effort cho một việc chưa thêm. Thanh Add task và tấm ở đáy điện thoại dùng chung.
use crate::prelude::*;
use blitz_core::count::Preset;
use blitz_core::note::{LineKind, parse};
use blitz_core::time::{Hours, retime};
use blitz_core::{Count, Form, Repeat, fmt};

/// Một bản nháp đang soạn: đọc ở đâu và ghi vào đâu.
#[derive(Clone, Copy)]
pub struct Sketch {
    /// Có sẵn thư mục hay Section trong này là nơi đọc được từ lời nói. Nó chỉ dành cho việc đang soạn.
    pub draft: Signal<Draft>,
    /// Nơi đã chọn trong bảng, giữ cho cả những việc thêm sau; `None` là theo nơi đang mở.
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
            sit: Callback::new(move |to| {
                s.seat.set(to);
                s.draft.update(|d| (d.folder, d.section) = (None, None));
            }),
        }
    }

    pub fn change(self, f: impl FnOnce(&mut Draft)) {
        let mut d = self.draft.get_untracked();
        f(&mut d);
        self.set.run(d);
    }

    /// Nơi đọc được từ lời nói.
    fn told(self) -> Option<Seat> {
        self.draft.with(told)
    }

    /// Nơi việc này sẽ nằm: nơi vừa nói, rồi tới nơi đã chọn, rồi tới nơi đang mở.
    pub fn home(self, s: State) -> Seat {
        let named = [self.told(), self.seat.get()];
        s.app.with(|d| named.into_iter().flatten().find(|x| seat_lives(d, x))).unwrap_or_else(|| s.home())
    }

    /// Đang soạn một đếm ngày, không phải một việc.
    pub fn counts(self) -> bool {
        self.draft.with(|d| d.form == Form::Count)
    }

    /// "24 – 27/12, 15:00, mỗi tuần", hoặc "Đếm ngày, còn 44 ngày".
    pub fn when(self, s: State) -> String {
        self.draft.with(|d| when(d, s.app.clock.get().today()))
    }
}

fn told(d: &Draft) -> Option<Seat> {
    (d.folder.is_some() || d.section.is_some()).then(|| Seat { folder: d.folder.clone(), section: d.section.clone() })
}

fn when(d: &Draft, today: Day) -> String {
    if let Some(r) = d.reading(today) {
        return r.chip();
    }
    let t = blitz_core::Task { plan: d.plan, time: d.time, until: d.until, repeat: d.repeat.clone(), ..Default::default() };
    fmt::when(&t, today)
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
            effort=calc(move || x.draft.with(|d| d.known_effort().unwrap_or_default()))
            spot=calc(move || x.draft.with(|d| d.spot))
            on_pick=move |(priority, effort, spot): (Priority, Effort, Spot)| {
                x.change(|d| d.put_on_map(priority, effort, spot));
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

/// Các chip của bản nháp: nơi để, rồi ngày, hạn, mức quan trọng và tag nếu đã có. Đếm ngày thì không có mức quan trọng.
/// Dấu x trong chip bỏ đúng điều đó.
#[component]
pub fn PickChips(x: Sketch, #[prop(into)] open: On<Pop>) -> impl IntoView {
    let s = State::here();
    let place = Memo::new(move |_| {
        let home = x.home(s);
        s.app.with(|d| {
            let (icon, hue) = d.folder_look(home.folder.as_deref());
            (seat_name(d, &home), icon.to_owned(), hue.as_str())
        })
    });
    let chosen = Memo::new(move |_| x.seat.with(Option::is_some) || x.told().is_some());
    let counts = Memo::new(move |_| x.counts());
    let dated = Memo::new(move |_| counts.get() || x.draft.with(|d| d.plan.is_some()));
    let day_icon = calc(move || if counts.get() { "hourglass" } else { "calendar" });
    let day_hue = calc(move || x.draft.with(|d| if d.form == Form::Count { d.hue.unwrap_or_default().as_str() } else { "sky" }));
    let leveled = Memo::new(move |_| x.draft.with(|d| d.priority != Priority::None || d.known_effort().is_some()));
    // Mức đọc ra từ giờ thì bỏ giờ mới hết, nên chip của nó không có dấu x.
    let by_hand = Memo::new(move |_| x.draft.with(|d| d.priority != Priority::None || d.effort.is_some()));
    let when = calc(move || x.when(s));
    let due = Memo::new(move |_| {
        let today = s.app.clock.get().today();
        x.draft.with(|d| d.deadline.map(|day| t!("Hạn {}", fmt::day(day, today))))
    });
    let tags = Memo::new(move |_| {
        let ids = x.draft.with(|d| d.tags.clone());
        s.app.with(|d| ids.iter().filter_map(|id| d.tags.get(id)).cloned().collect::<Vec<Tag>>())
    });
    let level = calc(move || x.draft.with(|d| format!("{}, {}", d.priority.label(), d.known_effort().unwrap_or_default().label())));
    let level_hue = calc(move || x.draft.with(|d| match d.priority {
        Priority::High => "coral",
        Priority::Medium => "yellow",
        _ => "sky",
    }));
    let see_level = calc(move || !counts.get() && leveled.get());
    let clear = move |on: bool, f: fn(Sketch)| if on { On::from(move |_: ev::MouseEvent| f(x)) } else { On::default() };
    view! {
        {move || {
            let off = clear(chosen.get(), |x| x.sit.run(None));
            view! { <Chip label=calc(move || place.get().0) icon=calc(move || place.get().1) hue=calc(move || place.get().2) on=chosen on_press=move |_| open.call(Pop::Place) on_clear=off /> }
        }}
        <Show when=yes!(dated)>
            {move || {
                let off = if counts.get() {
                    On::from(move |_: ev::MouseEvent| x.change(|d| d.turn(Form::Todo, s.today())))
                } else {
                    clear(dated.get(), |x| x.change(|d| (d.plan, d.time, d.until, d.repeat) = (None, None, None, None)))
                };
                view! { <Chip label=when icon=day_icon hue=day_hue on=dated on_press=move |_| open.call(Pop::Date) on_clear=off /> }
            }}
        </Show>
        {move || {
            let label = due.get()?;
            Some(view! { <Chip label=label icon="flag" hue="coral" on=true on_clear=move |_: ev::MouseEvent| x.change(|d| d.deadline = None) /> })
        }}
        <Show when=yes!(see_level)>
            {move || {
                let off = clear(by_hand.get(), |x| x.change(|d| (d.priority, d.effort, d.spot) = (Priority::None, None, None)));
                view! { <Chip label=level icon="grid-2x2" hue=level_hue on=leveled on_press=move |_| open.call(Pop::Matrix) on_clear=off /> }
            }}
        </Show>
        <Each list=tags key=|_, t| t.id.clone() let:tag>
            <Chip label=sig!(tag.name) icon=sig!(tag.icon) hue=calc(move || tag.with(|t| t.hue.as_str())) on=true on_clear=move |_: ev::MouseEvent| {
                let gone = tag.with_untracked(|t| t.id.clone());
                x.change(|d| d.tags.retain(|id| *id != gone));
            } />
        </Each>
    }
}

/// Các task khác tách ra từ câu vừa nói, sẽ được thêm cùng lúc. Bấm một dòng thì nó đổi chỗ với task đang mở trong thanh,
/// để sửa bằng đúng những nút đó.
#[component]
pub fn MoreTasks() -> impl IntoView {
    let s = State::here();
    let rows = Memo::new(move |_| {
        let today = s.app.clock.get().today();
        let home = s.home();
        let about = |d: &Draft| {
            let due = d.deadline.map(|day| t!("Hạn {}", fmt::day(day, today)));
            let level = (d.priority != Priority::None).then(|| d.priority.label().to_owned());
            let place = s.app.with(|all| seat_name(all, &told(d).filter(|x| seat_lives(all, x)).unwrap_or_else(|| home.clone())));
            [Some(when(d, today)).filter(|w| !w.is_empty()), due, level, Some(place)].into_iter().flatten().collect::<Vec<_>>().join(" · ")
        };
        s.more.with(|all| all.iter().enumerate().map(|(i, d)| (i, d.title.clone(), about(d))).collect::<Vec<_>>())
    });
    let some = Memo::new(move |_| rows.with(|r| !r.is_empty()));
    let head = calc(move || {
        let n = rows.with(Vec::len);
        t!("Và {n} task nữa trong câu vừa nói:", n)
    });
    let swap = move |i: usize| {
        batch(|| {
            let mut here = s.draft.get_untracked();
            s.more.update(|all| if let Some(d) = all.get_mut(i) { std::mem::swap(d, &mut here) });
            s.draft.set(here);
        });
        s.stay();
    };
    let drop = move |i: usize| {
        s.more.update(|all| if i < all.len() { all.remove(i); });
        s.stay();
    };
    view! {
        <Show when=yes!(some)>
            <div role="group" aria-label=at!(head) style="flex: 1 0 100%; min-width: 0; max-height: 176px; overflow-y: auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; display: flex; flex-direction: column; gap: 6px; animation: bz-rise .2s ease">
                <span style="color: var(--ink-3); font: 700 14px/1.3 Nunito, sans-serif">{txt!(head)}</span>
                <Each list=rows key=|_, (i, _, _)| *i let:row>
                    {
                        let at = row.with_untracked(|r| r.0);
                        let gone = calc(move || t!("Bỏ {}", row.with(|r| r.1.clone())));
                        view! {
                            <div style="box-sizing: border-box; min-height: 46px; padding: 3px 5px 3px 12px; border-radius: 12px; background: var(--soft); display: flex; align-items: center; gap: 8px">
                                <button type="button" title=t!("Mở ra để sửa") on:click=move |_| swap(at) style="flex: 1; min-width: 0; min-height: 40px; padding: 0; border: 0; background: transparent; color: var(--ink); text-align: left; cursor: pointer; display: flex; flex-direction: column; justify-content: center; gap: 2px">
                                    <span style="max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font: 800 15px/1.25 Nunito, sans-serif">{move || row.with(|r| r.1.clone())}</span>
                                    <span style="max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--ink-2); font: 700 13px/1.25 Nunito, sans-serif">{move || row.with(|r| r.2.clone())}</span>
                                </button>
                                <IconButton icon="x" label=gone kind="plain" size=40.0 glyph=17.0 on_press=move |_| drop(at) />
                            </div>
                        }
                    }
                </Each>
            </div>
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
