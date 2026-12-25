//! Thư mục board, board và mọi món trên bản vẽ (BoardScreen).
//!
//! Id giữ như bản vẽ: thư mục `du-an`, `mood`; board `dat-ban`, `gom`, `set`, `phong-van`, `he`, `goc-quan`, `font`;
//! món thì `i1`, `i2`... theo thứ tự liệt kê, trừ những món có tên riêng. Hai thẻ task trỏ tới `t4` và `t6` của
//! `tasks.rs`; Project `gom`, `study` là của `profile.rs`.

use blitz_core::model::{Board, BoardFolder, BoardItem, ItemKind};
use blitz_core::{Clock, Hue, Id, Project, Record, Task};

/// Đếm id như bản vẽ: `i1`... cho món thường, `mx2`... cho món trong mood board.
#[derive(Default)]
struct Pen {
    items: u32,
    others: u32,
}

const RED: &str = "#c2331f";

fn at(id: &str, kind: ItemKind, x: f64, y: f64) -> BoardItem {
    BoardItem { id: id.into(), kind, x, y, ..BoardItem::default() }
}

/// Chữ viết tay.
fn words(text: &str, (w, h): (f64, f64), size: f64, ink: &str, tilt: f64, base: BoardItem) -> BoardItem {
    BoardItem { kind: ItemKind::Text, text: text.into(), w, h, size, ink: ink.into(), hand: true, tilt, ..base }
}

impl Pen {
    fn item(&mut self, kind: ItemKind, x: f64, y: f64) -> BoardItem {
        self.items += 1;
        at(&format!("i{}", self.items), kind, x, y)
    }

    fn note(&mut self, text: &str, hue: Hue, x: f64, y: f64, tilt: f64) -> BoardItem {
        BoardItem { text: text.into(), hue: Some(hue), tilt, ..self.item(ItemKind::Note, x, y) }
    }

    fn step(&mut self, id: &str, text: &str, x: f64, w: f64, hue: Option<Hue>) -> BoardItem {
        BoardItem { id: id.into(), text: text.into(), w, hue, ..self.item(ItemKind::Shape, x, 142.0) }
    }

    fn link(&mut self, from: &str, to: &str, ink: &str) -> BoardItem {
        BoardItem { from: Some(from.into()), to: Some(to.into()), ink: ink.into(), ..self.item(ItemKind::Arrow, 0.0, 0.0) }
    }

    fn pic(&mut self, art: &str, x: f64, y: f64, w: f64, h: f64) -> BoardItem {
        BoardItem { look: art.into(), w, h, ..self.item(ItemKind::Image, x, y) }
    }

    fn path(&mut self, d: &str, x: f64, y: f64, w: f64, h: f64) -> BoardItem {
        BoardItem { path: d.into(), ink: RED.into(), w, h, ..self.item(ItemKind::Ink, x, y) }
    }

    fn card(&mut self, task: &str, x: f64, y: f64) -> BoardItem {
        BoardItem { task: Some(task.into()), ..self.item(ItemKind::Task, x, y) }
    }

    fn other(&mut self, letter: char) -> Id {
        self.others += 1;
        format!("{letter}x{}", self.others)
    }

    /// Một khung mood: bốn ảnh, năm chấm màu và một dòng chữ.
    fn mood(&mut self, x: f64, y: f64, title: &str, arts: [&str; 4], dots: [&str; 5], say: &str) -> Vec<BoardItem> {
        const SPOTS: [(f64, f64, f64); 4] = [(18.0, 34.0, 150.0), (142.0, 34.0, 96.0), (142.0, 138.0, 140.0), (18.0, 192.0, 86.0)];
        let frame = self.other('f');
        let mut out =
            vec![BoardItem { w: 276.0, h: 404.0, text: title.into(), hue: Some(Hue::Mint), ..at(&frame, ItemKind::Frame, x, y) }];
        let mut inside = |kind, dx: f64, dy: f64| BoardItem { frame: Some(frame.clone()), ..at(&self.other('m'), kind, x + dx, y + dy) };
        for (art, (dx, dy, h)) in arts.into_iter().zip(SPOTS) {
            out.push(BoardItem { look: art.into(), w: 116.0, h, ..inside(ItemKind::Image, dx, dy) });
        }
        for (i, ink) in dots.into_iter().enumerate() {
            out.push(BoardItem { look: "dot".into(), ink: ink.into(), ..inside(ItemKind::Shape, 18.0 + i as f64 * 49.0, 302.0) });
        }
        out.push(words(say, (240.0, 27.0), 22.0, "#07402a", 0.0, inside(ItemKind::Text, 18.0, 356.0)));
        out
    }
}

/// Bốn ghi chú trong khung "Khách nói gì".
fn inside(note: BoardItem) -> BoardItem {
    BoardItem { frame: Some("pv".into()), ..note }
}

fn named(id: &str, item: BoardItem) -> BoardItem {
    BoardItem { id: id.into(), ..item }
}

type Sheet = (&'static str, &'static str, &'static str, Option<&'static str>, Vec<BoardItem>);

fn sheets() -> Vec<Sheet> {
    let p = &mut Pen::default();
    let mut cafe = vec![
        p.note("Khách ngại gọi điện để giữ chỗ", Hue::Yellow, 50.0, 142.0, -2.0),
        p.note("Quán ghi tay vào sổ, hay nhầm giờ", Hue::Pink, 214.0, 136.0, 2.0),
        p.note("Nhiều người đến một mình", Hue::Sky, 48.0, 308.0, 1.5),
        named("goc", p.note("Muốn xem ảnh góc ngồi trước khi đặt", Hue::Coral, 212.0, 314.0, -1.5)),
        p.step("b1", "Mở app", 424.0, 150.0, None),
        p.step("b2", "Chọn góc ngồi", 636.0, 154.0, Some(Hue::Yellow)),
        p.step("b3", "Giữ chỗ", 848.0, 150.0, None),
        p.link("b1", "b2", ""),
        p.link("b2", "b3", ""),
        p.link("goc", "the", "#2560f0"),
        p.pic("sketch", 424.0, 262.0, 190.0, 330.0),
        words("ảnh phải to, thấy cả ổ cắm", (130.0, 56.0), 25.0, RED, -5.0, p.item(ItemKind::Text, 636.0, 284.0)),
        p.path("M64 4C58 30 38 42 6 40M18 28L5 40l15 10", 604.0, 350.0, 70.0, 56.0),
    ];
    let arts = ["window", "cup", "pot", "lamp"];
    cafe.extend(p.mood(792.0, 276.0, "Mood board", arts, ["#ff8a65", "#fff6d6", "#07402a", "#4cc3ff", "#ffd21f"], "ấm, nhiều cây, đèn vàng"));
    cafe.push(named("the", p.card("t4", 48.0, 536.0)));
    let pottery = vec![
        p.note("Logo đóng dấu được lên đáy cốc", Hue::Yellow, 50.0, 142.0, -2.0),
        p.note("Màu lấy từ men thật", Hue::Sky, 214.0, 138.0, 1.5),
        p.card("t6", 48.0, 330.0),
        p.pic("tile", 424.0, 142.0, 240.0, 170.0),
        p.pic("plant", 424.0, 330.0, 240.0, 170.0),
        words("nét thô, hơi lệch tay", (200.0, 34.0), 25.0, RED, -3.0, p.item(ItemKind::Text, 690.0, 160.0)),
    ];
    let stickers = vec![
        p.note("6 mẫu, in thử 20 tờ", Hue::Yellow, 50.0, 142.0, -2.0),
        p.note("Viền trắng dày cho dễ cắt", Hue::Pink, 214.0, 138.0, 2.0),
        p.note("Tặng nhóm bạn trước", Hue::Mint, 378.0, 144.0, -1.0),
    ];
    let heard = BoardItem { w: 352.0, h: 356.0, text: "Khách nói gì".into(), hue: Some(Hue::Sky), ..at("pv", ItemKind::Frame, 48.0, 190.0) };
    let interviews = vec![
        heard,
        inside(p.note("Đến nơi mới biết hết bàn", Hue::Yellow, 72.0, 228.0, -2.0)),
        inside(p.note("Thích ngồi gần ổ cắm", Hue::Pink, 232.0, 232.0, 1.5)),
        inside(p.note("Ngại gọi điện hỏi giá phụ thu", Hue::Mint, 70.0, 386.0, 1.5)),
        inside(p.note("Cuối tuần đi nhóm 5, 6 người", Hue::Sky, 234.0, 384.0, -1.5)),
        named("v1", p.note("Chụp ổ cắm ở từng bàn", Hue::Coral, 508.0, 200.0, -4.0)),
        named("v2", p.note("Hỏi quán giờ nào vắng", Hue::Coral, 700.0, 260.0, 3.0)),
        named("v3", p.note("Thử giữ chỗ 15 phút", Hue::Coral, 540.0, 390.0, 2.5)),
        named("v4", p.note("Gọi lại 2 khách đi nhóm", Hue::Coral, 742.0, 432.0, -3.0)),
        words("làm trước tết!", (160.0, 34.0), 27.0, RED, -4.0, p.item(ItemKind::Text, 940.0, 224.0)),
        p.path("M74 4C60 30 34 36 6 34M18 22L5 34l14 9", 868.0, 260.0, 76.0, 40.0),
    ];
    let mut summer = p.mood(
        48.0,
        164.0,
        "Biển và nắng",
        ["sea", "mountain", "cup", "plant"],
        ["#4cc3ff", "#fff6d6", "#ff8a65", "#1e9bdb", "#ffd21f"],
        "mát, sáng, nhiều khoảng trống",
    );
    summer.push(p.note("Cho loạt poster hè", Hue::Sky, 362.0, 170.0, 1.5));
    let mut corner = p.mood(
        48.0,
        164.0,
        "Góc cửa sổ",
        ["window", "lamp", "pot", "cup"],
        ["#ff8a65", "#36125f", "#07402a", "#fff6d6", "#ffd21f"],
        "ấm, nhiều cây, đèn vàng",
    );
    corner.push(p.note("Xin quán chụp lúc 4 giờ chiều", Hue::Coral, 362.0, 170.0, -1.5));
    let mut font: Vec<BoardItem> = [("Cà phê sáng", "#23284a"), ("Hẹn gặp ở quán", RED), ("Mở cửa 7 giờ", "#2560f0")]
        .into_iter()
        .enumerate()
        .map(|(i, (text, ink))| words(text, (420.0, 58.0), 48.0, ink, 0.0, p.item(ItemKind::Text, 50.0, 150.0 + i as f64 * 74.0)))
        .collect();
    font.push(p.note("Dấu tiếng Việt phải rõ", Hue::Yellow, 520.0, 150.0, 2.0));
    vec![
        ("dat-ban", "du-an", "App đặt bàn cà phê", None, cafe),
        ("gom", "du-an", "Bộ nhận diện gốm", Some("gom"), pottery),
        ("set", "du-an", "Sticker tia sét", Some("sticker"), stickers),
        ("phong-van", "du-an", "Phỏng vấn khách", Some("study"), interviews),
        ("he", "mood", "Màu mùa hè", None, summer),
        ("goc-quan", "mood", "Góc quán nhỏ", None, corner),
        ("font", "mood", "Font viết tay", None, font),
    ]
}

/// Một thư mục board, một board và các món của nó, theo thứ tự chồng lên nhau.
pub fn folder(id: &str, name: &str, order: usize) -> Record {
    BoardFolder { id: id.into(), created: Some(crate::clock().now), name: name.into(), order: order as f64, ..BoardFolder::default() }.into()
}

pub fn board(id: &str, folder: &str, name: &str, project: Option<&str>, order: usize, items: Vec<BoardItem>) -> Vec<Record> {
    let now = Some(crate::clock().now);
    let (id, name) = (Id::from(id), name.into());
    let mut out: Vec<Record> = vec![
        Board { id: id.clone(), created: now, name, folder: folder.into(), project: project.map(Id::from), order: order as f64, touched_at: now, ..Board::default() }
            .into(),
    ];
    out.extend(items.into_iter().enumerate().map(|(i, item)| BoardItem { board: id.clone(), created: now, z: i as f64, ..item }.into()));
    out
}

pub fn records() -> Vec<Record> {
    let mut out = vec![folder("du-an", "Dự án", 0), folder("mood", "Mood board", 1)];
    for (i, (id, folder, name, project, items)) in sheets().into_iter().enumerate() {
        out.extend(board(id, folder, name, project, i, items));
    }
    out
}

/// Màn Board trên bản vẽ đứng riêng với 14 Task và 3 Project này, coi thứ Tư 23/12/2026 là hôm nay.
/// Bộ này chỉ để so với bản vẽ; bản app chạy thử lấy Task và Project từ các màn kia.
pub fn alone() -> Vec<Record> {
    const TASKS: [&str; 14] = [
        "Vẽ 3 phương án màn chọn góc ngồi",
        "Chốt màu bộ nhận diện gốm",
        "Gửi báo giá Company A",
        "Soạn câu hỏi phỏng vấn",
        "Sửa banner trang chủ theo góp ý",
        "Họp quán đầu tiên",
        "Viết study case đặt bàn",
        "Quán gửi ảnh góc ngồi",
        "Chọn quà sinh nhật cho bố",
        "Khám mắt",
        "Bộ icon cho app",
        "Màu cho bản tối",
        "Chụp ảnh sản phẩm",
        "In thử 20 tờ",
    ];
    const NOTE: &str = "## Cần có\n- 3 hướng **khác hẳn** nhau\n- Xem được ảnh góc ngồi trước khi đặt\n![Nháp 3 hướng, vẽ tối qua](wire)\n- [x] Vẽ sơ đồ quán\n- [ ] Chọn 2 góc máy\n[[App đặt bàn cà phê|BOARD]]\n[[Báo giá v2|PDF]]\nChốt với quán trước *thứ sáu*.";
    let mut out = records();
    out.extend(others(&TASKS).into_iter().map(|r| match r {
        Record::Task(t) if t.title == TASKS[0] => Task { note: NOTE.into(), tags: vec![], ..t }.into(),
        other => other,
    }));
    out
}

/// Lần đầu mở app: một board với hai ghi chú chỉ cách dùng, chưa có Task nào.
pub fn first_day() -> Vec<Record> {
    let note = |id, text: &str, hue, x, tilt| BoardItem { text: text.into(), hue: Some(hue), tilt, ..at(id, ItemKind::Note, x, 150.0) };
    let notes = vec![
        note("m1", "Kéo mình đi đâu cũng được", Hue::Yellow, 60.0, -2.0),
        note("m2", "Chọn mình rồi bấm Thành task để đưa sang Tasks", Hue::Sky, 236.0, 2.0),
    ];
    let mut out = vec![folder("du-an", "Board của tôi", 0)];
    out.extend(board("dau", "du-an", "Board đầu tiên", None, 0, notes));
    out.extend(others(&[]));
    out
}

pub fn wednesday() -> Clock {
    let now = crate::clock();
    Clock::new(now.now - 24 * blitz_core::time::HOUR_MS, now.tz)
}

/// Task folder, Section, các Task có tên trong `keep`, và ba Project.
fn others(keep: &[&str]) -> Vec<Record> {
    let linked = [("side", "gom"), ("company", "study")];
    let mut out: Vec<Record> = crate::tasks::records_at(&wednesday())
        .into_iter()
        .filter(|r| match r {
            Record::Task(t) => keep.contains(&t.title.as_str()),
            Record::Completion(_) => false,
            _ => true,
        })
        .map(|r| match r {
            Record::Folder(mut f) => {
                f.project = linked.iter().find(|(folder, _)| *folder == f.id).map(|(_, p)| Id::from(*p));
                f.into()
            }
            other => other,
        })
        .collect();
    let project = |(i, (id, name)): (usize, (&str, &str))| Project { id: id.into(), created: Some(crate::clock().now), name: name.into(), order: i as f64, ..Project::default() };
    out.extend([("gom", "Bộ nhận diện gốm"), ("study", "Study Case"), ("sticker", "Sticker")].into_iter().enumerate().map(project).map(Record::from));
    out
}
