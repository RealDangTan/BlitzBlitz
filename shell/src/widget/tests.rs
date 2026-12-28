use super::*;
use blitz_core::remind::{Reminder, What};
use blitz_core::{Board, BoardFolder, BoardItem, Completion, Count, Did, Effort, Flashcard, Form, Habit, Hue, Isle, ItemKind, Media, Pet, Plan, Prefs, Priority, Task, Tongue, isle};
use paint::{Area, Ink};

const ALL: [Kind; 14] = [
    Kind::Zet,
    Kind::Add,
    Kind::Next,
    Kind::Lot,
    Kind::Week,
    Kind::Matrix,
    Kind::Habit,
    Kind::Bubbles,
    Kind::Profile,
    Kind::Board,
    Kind::Photo,
    Kind::Count,
    Kind::Pet,
    Kind::Flash,
];

/// 8 giờ sáng thứ Hai 28/12/2026 ở Việt Nam.
fn clock() -> Clock {
    Clock::new(1_798_419_600_000, 420)
}

fn word(id: &str, rank: u32, front: &str, back: &str) -> Flashcard {
    let (front, read, back) = (front.into(), "/ˈbɒrəʊ/".into(), back.into());
    Flashcard { id: id.into(), tongue: Tongue::En, rank, front, read, back, ..Flashcard::default() }
}

/// Một con đã nở được một giờ.
fn turtle(name: &str) -> Pet {
    let hatches = Some(clock().now - 60 * 60_000);
    Pet { id: "t".into(), sp: isle::FIRST_EGGS[0].into(), name: name.into(), hatches, ..Pet::default() }
}

fn some_day() -> Data {
    let (mut data, today) = (Data::default(), clock().today());
    let task = |id: &str, title: &str, priority, effort, time: Option<u16>| Task {
        id: id.into(),
        title: title.into(),
        priority,
        effort,
        plan: Some(Plan::on(today)),
        time,
        ..Task::default()
    };
    data.put(task("a", "Gửi báo giá cho chị Lan", Priority::High, Effort::Quarter, Some(690)).into());
    data.put(task("b", "Viết xong phần đăng nhập và thử trên máy thật", Priority::Medium, Effort::HalfDay, None).into());
    data.put(task("c", "Mua sữa", Priority::Low, Effort::Quarter, None).into());
    data.put(task("d", "Dọn bàn", Priority::None, Effort::FullDay, None).into());
    let count = Task { form: Form::Count, count: Some(Count::on(add_days(today, 40))), ..task("e", "Tết", Priority::None, Effort::Quarter, None) };
    data.put(count.into());
    for (i, (name, icon, hue, goal)) in
        [("Uống nước", "glass-water", Hue::Sky, 8), ("Đọc sách", "book-open", Hue::Grape, 1), ("Chạy bộ", "leaf", Hue::Mint, 1)].into_iter().enumerate()
    {
        let habit = Habit { id: format!("h{i}"), name: name.into(), icon: icon.into(), hue, daily_goal: goal, order: i as f64, ..Habit::default() };
        data.put(habit.into());
    }
    let did = |id: &str, what, of: &str, title: &str| Completion {
        id: id.into(),
        what,
        of: of.into(),
        title: title.into(),
        at: clock().now,
        day: today,
        effort: Effort::HalfDay,
        ..Completion::default()
    };
    data.put(did("c-x", Did::Task, "x", "Thiết kế xong bộ màn hình của app").into());
    data.put(did("n1", Did::Habit, "h0", "Uống nước").into());
    data.put(did("n2", Did::Habit, "h1", "Đọc sách").into());
    data.put(BoardFolder { id: "f".into(), name: "Quán".into(), ..BoardFolder::default() }.into());
    data.put(Board { id: "b".into(), folder: "f".into(), name: "App đặt bàn cà phê".into(), ..Board::default() }.into());
    let item = |id: &str, kind, x, y, text: &str| BoardItem { id: id.into(), board: "b".into(), kind, x, y, text: text.into(), ..BoardItem::default() };
    data.put(BoardItem { hue: Some(Hue::Coral), tilt: -3.0, ..item("i1", ItemKind::Note, 0.0, 0.0, "Khách đặt bàn qua điện thoại") }.into());
    data.put(item("i2", ItemKind::Shape, 260.0, 40.0, "Chọn giờ").into());
    data.put(BoardItem { from: Some("i1".into()), to: Some("i2".into()), ..item("i3", ItemKind::Arrow, 0.0, 0.0, "") }.into());
    data.put(item("i4", ItemKind::Text, 20.0, 190.0, "Luồng chính").into());
    data.put(Isle { id: isle::ISLE.into(), created: Some(clock().now), ..Isle::default() }.into());
    data.put(turtle("Mận").into());
    data.put(Media { id: "m".into(), name: "bien.jpg".into(), mime: "image/jpeg".into(), ..Media::default() }.into());
    data.put(Prefs { tongue: Some(Tongue::En), ..data.prefs() }.into());
    data.put(word("w1", 1, "borrow", "mượn, vay").into());
    data.put(word("w2", 2, "take care of someone", "chăm sóc ai đó").into());
    data
}

fn see<T>(data: &Data, stay: &Stay, f: impl FnOnce(&Look) -> T) -> T {
    f(&Look::new(data, clock(), stay, &|id| Some(format!("{id}.jpg"))))
}

fn taps(data: &Data, stay: &Stay, kind: Kind) -> Vec<Tap> {
    let (w, h) = kind.size();
    see(data, stay, |l| draw(l, kind, (w, h), 0.0)).taps.into_iter().map(|s| s.tap).collect()
}

#[test]
fn every_widget_draws_at_any_size_with_or_without_data() {
    for data in [Data::default(), some_day()] {
        for kind in ALL {
            let (w, h) = kind.size();
            for size in [(w, h), (w * 0.6, h * 0.6), (w * 1.7, h), (w, h * 2.2), (1.0, 1.0)] {
                let face = see(&data, &Stay::default(), |l| draw(l, kind, size, 24.0));
                let mut deep = 0;
                for op in &face.ops {
                    match op {
                        Op::Push { .. } | Op::Bend { .. } => deep += 1,
                        Op::Pop => deep -= 1,
                        _ => {}
                    }
                    assert!(deep >= 0, "{kind:?}");
                }
                assert_eq!(deep, 0, "{kind:?}");
                assert!(!face.say.is_empty() && !face.taps.is_empty(), "{kind:?} {size:?}");
                for spot in &face.taps {
                    let [x, y, w, h] = spot.at;
                    let inside = x > -8.0 && y > -8.0 && x + w < face.w + 8.0 && y + h < face.h + 8.0;
                    assert!(inside && !spot.say.is_empty(), "{kind:?} {size:?} {spot:?}");
                }
                assert!(serde_json::to_string(&face).is_ok());
            }
        }
    }
}

#[test]
fn a_tap_survives_the_trip_through_kotlin() {
    let day = clock().today();
    let all = [Tap::Open(None), Tap::Open(Some(Go::QuickAdd)), Tap::Done("a".into()), Tap::Undo, Tap::Day(day), Tap::Zone(2), Tap::Pet(None), Tap::Pet(Some(Play::Care { act: CareAct::Sweep, item: String::new(), n: 0 }))];
    for tap in all {
        let there = serde_json::to_string(&tap).unwrap();
        assert_eq!(serde_json::from_str::<Tap>(&there).unwrap(), tap);
    }
    // `Widgets.kt` nhận ra lần bấm mở app nhờ ô này.
    assert_eq!(serde_json::to_string(&Tap::Open(None)).unwrap(), r#"{"open":null}"#);
    let ask: Ask = serde_json::from_str(r#"{"tap":[7,"undo"],"draw":[{"id":7,"kind":"lot","sizes":[[160,170.5]],"corner":16}]}"#).unwrap();
    assert_eq!((ask.tap, ask.draw[0].kind), (Some((7, Tap::Undo)), Kind::Lot));
}

#[test]
fn the_next_task_counts_down_and_asks_to_be_drawn_again_in_time() {
    let (data, stay, now) = (some_day(), Stay::default(), clock().now);
    see(&data, &stay, |l| {
        // 11:30 còn 3 giờ 30 phút. Phải vẽ lại lúc con số đổi, tức là khi còn 3 giờ 29 phút.
        assert!(draw(l, Kind::Next, (184.0, 184.0), 0.0).say.contains("11:30"));
        let left = clock().at(l.today, 690) - now;
        assert_eq!(l.next.get(), now + left - 209 * 60_000);
    });
}

#[test]
fn a_ticked_task_stays_for_a_moment_so_it_can_be_undone() {
    let mut data = some_day();
    let done = Task { done_at: Some(clock().now), ..data.tasks["a"].clone() };
    data.put(done.into());
    let last = |ago| Stay { last: Some(Last { id: "a".into(), batch: "x".into(), at: clock().now - ago }), ..Stay::default() };
    for kind in [Kind::Zet, Kind::Next, Kind::Week, Kind::Matrix] {
        assert!(taps(&data, &last(1_000), kind).contains(&Tap::Undo), "{kind:?}");
        assert!(!taps(&data, &last(LINGER), kind).contains(&Tap::Undo), "{kind:?}");
    }
    see(&data, &last(1_000), |l| assert_eq!(l.next.get(), clock().now - 1_000 + LINGER));
}

#[test]
fn a_chosen_day_is_forgotten_the_next_morning() {
    let (data, today) = (some_day(), clock().today());
    let say = |on| see(&data, &Stay { day: Some((add_days(today, 1), on)), ..Stay::default() }, |l| draw(l, Kind::Week, (380.0, 184.0), 0.0).say);
    assert!(say(today).contains("còn trống"));
    assert!(say(add_days(today, -1)).contains("Gửi báo giá"));
}

#[test]
fn the_pet_can_be_cared_for_without_opening_the_app() {
    let mut data = some_day();
    let plays = |data: &Data, stay: &Stay| taps(data, stay, Kind::Pet).into_iter().filter(|t| matches!(t, Tap::Pet(Some(_)))).collect::<Vec<_>>();
    let feeds = |all: &[Tap]| all.iter().any(|t| matches!(t, Tap::Pet(Some(Play::Feed { pet, .. })) if pet == "t"));
    assert!(feeds(&plays(&data, &Stay::default())));
    assert!(taps(&data, &Stay::default(), Kind::Pet).contains(&Tap::Open(Some(Go::Isle))));
    // Vừa được ăn thì nó khen, và phải vẽ lại khi nó thôi vui.
    let stay = Stay { cared: Some(pet::Cared { act: CareAct::Eat, at: clock().now, id: Id::new() }), ..Stay::default() };
    see(&data, &stay, |l| {
        assert!(draw(l, Kind::Pet, (380.0, 184.0), 0.0).say.contains("Ngon quá"));
        assert_eq!(l.next.get(), clock().now + LINGER);
    });
    // Chưa có tên hay chưa mở đảo thì phải vào app trước.
    data.put(turtle("").into());
    for data in [data, Data::default()] {
        assert!(plays(&data, &Stay::default()).is_empty());
        assert!(taps(&data, &Stay::default(), Kind::Pet).iter().all(|t| *t == Tap::Open(Some(Go::Isle))));
    }
}

#[test]
fn a_flashcard_is_flipped_before_it_is_answered() {
    let data = some_day();
    let answers = |stay: &Stay| taps(&data, stay, Kind::Flash).into_iter().filter(|t| matches!(t, Tap::Deck(_))).collect::<Vec<_>>();
    assert!(answers(&Stay::default()).is_empty());
    assert!(taps(&data, &Stay::default(), Kind::Flash).contains(&Tap::Show("w1".into())));
    let turned = Stay { item: Some("w1".into()), ..Stay::default() };
    assert_eq!(answers(&turned), [false, true].map(|knew| Tap::Deck(Dealing::Answer { card: "w1".into(), knew })));
    see(&data, &turned, |l| assert!(draw(l, Kind::Flash, (184.0, 184.0), 0.0).say.contains("mượn, vay")));
    // Đang nhớ mặt sau của thẻ khác thì thẻ này vẫn hiện từ mặt trước.
    assert!(answers(&Stay { item: Some("w2".into()), ..Stay::default() }).is_empty());
    // Chưa chọn học gì thì mở bảng chọn.
    let ask = taps(&Data::default(), &Stay::default(), Kind::Flash);
    assert_eq!(ask, [Tap::Open(Some(Go::Settings("flash".into())))]);
}

#[test]
fn the_app_can_be_closed_when_a_widget_is_pressed() {
    let dir = std::env::temp_dir().join(format!("blitz-widget-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let house = House::Cold(Box::new(RefCell::new(Home::open(&dir, &dir.join("backups")).unwrap())));
    let add = Action::Add(blitz_core::act::Draft { title: "Mua sữa".into(), plan: Some(Plan::on(crate::home::now().today())), ..Default::default() });
    let id = house.change(|h| h.act(add)).unwrap().reply.made[0].clone();
    let open = |house: &House| house.with(|h| h.data().tasks[&id].is_open());
    let slot = || Slot { id: 5, kind: Kind::Zet, sizes: vec![(380.0, 184.0)], corner: 0.0 };
    let press = |tap| serve(&house, Ask { tap: Some((5, tap)), draw: vec![slot()], ..Ask::default() }).unwrap();

    let drawn = press(Tap::Done(id.clone()));
    assert!(!open(&house) && drawn.drawn[0].faces[0].taps.iter().any(|s| s.tap == Tap::Undo));
    // Bấm trúng hai lần thì vẫn hoàn tác được lần đầu.
    press(Tap::Done(id.clone()));
    press(Tap::Undo);
    assert!(open(&house));
    // Bấm vào thứ không còn nữa thì chỉ vẽ lại.
    press(Tap::Done("mất rồi".into()));

    press(Tap::Zone(3));
    assert_eq!(house.stay(5).unwrap().zone, 3);
    // Trả lời Flashcard thì ghi thật, và thẻ sau hiện từ mặt trước.
    house.change(|h| h.act(Action::Save(vec![Prefs { tongue: Some(Tongue::En), ..h.data().prefs() }.into()]))).unwrap();
    house.change(|h| h.act(Action::Deck(Dealing::Stock(vec![word("w1", 1, "borrow", "mượn, vay")])))).unwrap();
    press(Tap::Show("w1".into()));
    assert_eq!(house.stay(5).unwrap().item, Some("w1".into()));
    press(Tap::Deck(Dealing::Answer { card: "w1".into(), knew: true }));
    assert_eq!(house.stay(5).unwrap().item, None);
    assert_eq!(house.with(|h| h.data().flashcards["w1"].step), 1);
    // Vuốt cho vui thì không ghi gì vào dữ liệu, chỉ widget này nhớ.
    press(Tap::Pet(None));
    assert_eq!(house.stay(5).unwrap().cared.map(|c| (c.act, c.id)), Some((CareAct::Stroke, Id::new())));
    serve(&house, Ask { gone: vec![5], ..Ask::default() }).unwrap();
    assert_eq!(house.stay(5).unwrap(), Stay::default());
    drop(house);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Xem mọi widget trên PC, bản sáng và bản tối:
/// `cargo test -p blitz-shell --lib widget::tests::gallery -- --ignored` rồi mở `.tools/tmp/widget.html`.
#[test]
#[ignore = "chỉ để xem bằng mắt"]
fn gallery() {
    let mut page = String::from(
        "<!doctype html><meta charset=utf-8><link rel=stylesheet href=../../ui/app/assets/fonts.css><style>body{margin:0;font:14px sans-serif}\
         section{padding:20px;display:flex;flex-wrap:wrap;gap:16px}p{margin:0;line-height:var(--l);overflow:hidden;display:-webkit-box;\
         -webkit-box-orient:vertical;-webkit-line-clamp:var(--n)}</style>",
    );
    let done = Stay { last: Some(Last { id: "a".into(), batch: "x".into(), at: clock().now }), ..Stay::default() };
    let mut after = some_day();
    after.put(Task { done_at: Some(clock().now), ..after.tasks["a"].clone() }.into());
    for dark in [false, true] {
        page += if dark { "<section style='background:#0b0d18'>" } else { "<section style='background:#c9d3ee'>" };
        for (data, stay) in [(&some_day(), &Stay::default()), (&after, &done), (&Data::default(), &Stay::default())] {
            for kind in ALL {
                let (w, h) = kind.size();
                page += &svg(&see(data, stay, |l| draw(l, kind, (w, h), 0.0)), dark);
            }
        }
        // Tấm nhắc ở đáy màn hình, lúc thường và lúc đang chọn giờ "Báo lại".
        for picking in [false, true] {
            let r = Reminder { at: clock().now, what: What::Task, id: "a".into() };
            let ask = card::Ask {
                what: r.what,
                id: r.id.clone(),
                at: r.at,
                tap: None,
                size: (412.0, 915.0),
                top: 30.0,
                foot: 24.0,
                step: Default::default(),
                picking,
                more: 1,
            };
            if let Some(sheet) = card::sheet(&some_day(), &clock(), &r, &ask) {
                page += &svg(&sheet.face, dark);
            }
        }
        page += "</section>";
    }
    let to = concat!(env!("CARGO_MANIFEST_DIR"), "/../.tools/tmp");
    std::fs::create_dir_all(to).unwrap();
    std::fs::write(format!("{to}/widget.html"), page).unwrap();
}

fn svg(face: &Face, dark: bool) -> String {
    let ink = |i: Ink| format!("#{:08x}", if dark { i.1 } else { i.0 }.rotate_left(8));
    let none = |i: Option<Ink>| i.map_or("none".into(), ink);
    let mut out = format!("<svg width={0} height={1} viewBox='0 0 {0} {1}' stroke-linecap=round stroke-linejoin=round>", face.w, face.h);
    for (n, op) in face.ops.iter().enumerate() {
        out += &match op {
            Op::Push { turn, shift, clip } => {
                let id = face.ops.as_ptr() as usize + n;
                let cut = clip.map(|[x, y, w, h, r]| {
                    format!("<clipPath id=c{id}><rect x={x} y={y} width={w} height={h} rx={r} /></clipPath><g clip-path='url(#c{id})'>")
                });
                let ([a, cx, cy], [x, y, k]) = (turn, shift);
                format!("<g transform='rotate({a} {cx} {cy}) translate({x} {y}) scale({k})'>{}", cut.unwrap_or("<g>".into()))
            }
            Op::Bend { shift: [x, y], scale: [a, b], clip } => {
                let id = face.ops.as_ptr() as usize + n;
                let cut = clip.as_ref().map(|d| format!("<clipPath id=c{id}><path d='{d}' /></clipPath><g clip-path='url(#c{id})'>"));
                format!("<g transform='translate({x} {y}) scale({a} {b})'>{}", cut.unwrap_or("<g>".into()))
            }
            Op::Pop => "</g></g>".into(),
            Op::Block { at: [x, y, w, h], r, fill } => {
                format!("<rect x={x} y={y} width={} height={} rx={r} fill='{}' />", w.max(0.0), h.max(0.0), ink(*fill))
            }
            Op::Path { d, fill, line, wide } => format!("<path d='{d}' fill='{}' stroke='{}' stroke-width={wide} />", none(*fill), none(*line)),
            Op::Image { at: [x, y, w, h], r, .. } => format!("<rect x={x} y={y} width={w} height={h} rx={r} fill='#9fc3a8' />"),
            Op::Text(text) => words(text, &ink),
        };
    }
    for spot in &face.taps {
        let [x, y, w, h]: Area = spot.at;
        out += &format!("<rect x={x} y={y} width={w} height={h} fill=transparent><title>{}</title></rect>", spot.say);
    }
    out + "</svg>"
}

/// Gần giống `Painter.kt`: đủ để thấy chữ tràn, che nhau hay sai màu.
fn words(text: &paint::Text, ink: &dyn Fn(Ink) -> String) -> String {
    let v = serde_json::to_value(text).unwrap();
    let (n, s) = (|k: &str| v[k].as_f64().unwrap(), |k: &str| v[k].as_str().unwrap().to_owned());
    let at: Vec<f64> = v["at"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    let font = match s("font").as_str() {
        "baloo" => "800 {}px 'Baloo 2'",
        "hand" => "400 {}px 'Patrick Hand'",
        _ => "800 {}px Nunito",
    };
    let glyph = v["glyph"].as_object().map_or(String::new(), |g| {
        let d: String = g["strokes"].as_array().unwrap().iter().map(|p| format!("<path d='{}' />", p[0].as_str().unwrap())).collect();
        let size = &g["size"];
        format!("<svg width={size} height={size} viewBox='0 0 24 24' fill=none stroke=currentColor stroke-width={} style='flex:none;margin-right:{}px'>{d}</svg>", g["wide"], g["gap"])
    });
    let colour: Ink = Ink(v["ink"][0].as_u64().unwrap() as u32, v["ink"][1].as_u64().unwrap() as u32);
    let side = ["flex-start", "center", "flex-end"][(n("side") * 2.0) as usize];
    format!(
        "<foreignObject x={} y={} width={} height={}><div style=\"height:100%;display:flex;justify-content:{side};align-items:{};color:{};font:{};text-align:{}\">{glyph}<p style='--l:{}px;--n:{};{}'>{}</p></div></foreignObject>",
        at[0],
        at[1],
        at[2].max(0.0),
        at[3].max(0.0),
        if v["middle"] == true { "center" } else { "flex-start" },
        ink(colour),
        font.replace("{}", &n("size").to_string()),
        ["left", "center", "right"][(n("side") * 2.0) as usize],
        n("line"),
        n("rows"),
        if v["strike"] == true { "text-decoration:line-through" } else { "" },
        s("text"),
    )
}
