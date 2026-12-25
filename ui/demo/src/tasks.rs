//! Task folder, Section, Task và tag trên bản vẽ (TasksScreen).
//!
//! Id giữ nguyên như bản vẽ để so được từng thuộc tính: Task folder `personal`, `company`, `side`; Section `s1`
//! tới `s17`; Task `t1` tới `t48` theo thứ tự liệt kê; tag `g1` tới `g3`; Skill `design`, `viet`, `rust`.
//! Sub-task thứ hai của `t4` là `t4-2`.

use blitz_core::note::todo_line;
use blitz_core::time::{HOUR_MS, add_days};
use blitz_core::{
    Clock, Completion, Day, Effort, Every, Folder, Habit, Hue, Minute, Plan, Priority, Record, Repeat, Section, Skill, Spot, Tag, Task, Then,
};

/// Id, tên và màu.
type Named = [(&'static str, &'static str, Hue); 3];

const FOLDERS: Named = [("personal", "Personal", Hue::Pink), ("company", "Company A", Hue::Grape), ("side", "Side Hustle", Hue::Coral)];
const SKILLS: Named = [("design", "Design", Hue::Grape), ("viet", "Viết", Hue::Sky), ("rust", "Rust", Hue::Coral)];

const H: Priority = Priority::High;
const M: Priority = Priority::Medium;
const L: Priority = Priority::Low;
const N: Priority = Priority::None;

/// Chỗ đứng trên bản đồ ưu tiên. Việc không có tên ở đây thì bản đồ tự rải trong ô của nó.
const SPOTS: [(&str, f64, f64); 31] = [
    ("Vẽ 3 phương án màn chọn góc ngồi", 0.42, 0.05),
    ("Gửi báo giá Company A", 0.29, 0.11),
    ("Họp quán đầu tiên", 0.46, 0.19),
    ("Viết study case đặt bàn", 0.86, 0.09),
    ("Mua vé về quê", 0.15, 0.17),
    ("Đóng tiền nhà", 0.05, 0.06),
    ("Đặt lịch khám răng", 0.11, 0.33),
    ("Chốt màu bộ nhận diện gốm", 0.35, 0.3),
    ("Cập nhật CV", 0.44, 0.38),
    ("Xuất logo đủ cỡ", 0.2, 0.41),
    ("Gọi cho mẹ", 0.03, 0.28),
    ("Xem hết bài Rust chương 4", 0.47, 0.46),
    ("Sửa vòi nước", 0.31, 0.45),
    ("Gửi ảnh cho Linh", 0.07, 0.57),
    ("Trả sách thư viện", 0.16, 0.65),
    ("Nghe 15 phút", 0.22, 0.54),
    ("Sticker tia sét cho nhóm bạn", 0.38, 0.61),
    ("Quán gửi ảnh góc ngồi", 0.03, 0.69),
    ("Hỏi giá in sticker", 0.082, 0.9),
    ("Đổi mật khẩu wifi", 0.09, 0.91),
    ("Sao lưu ảnh điện thoại", 0.077, 0.915),
    ("Mua bóng đèn bàn", 0.088, 0.892),
    ("Linh gửi font viết tay", 0.084, 0.92),
    ("Bài về màu sắc", 0.19, 0.82),
    ("Lịch chụp ảnh gốm", 0.21, 0.96),
    ("Dọn file trên máy", 0.3, 0.8),
    ("Giặt rèm", 0.42, 0.88),
    ("Dọn tủ sách", 0.426, 0.892),
    ("Nấu món mới", 0.417, 0.873),
    ("Chương 3 Atomic Habits", 0.33, 0.95),
    ("Vlog một ngày làm design", 0.62, 0.84),
];

/// Một dòng của bảng mẫu. `effort` trống là người dùng chưa chọn Effort, `day` đếm từ hôm nay.
struct Row {
    title: &'static str,
    priority: Priority,
    effort: Option<u8>,
    day: Option<i64>,
    time: Option<Minute>,
    repeat: Option<Every>,
    skill: &'static str,
    tag: &'static str,
    text: &'static str,
    subs: &'static [(&'static str, bool)],
    files: &'static [&'static str],
    done: bool,
}

const ROW: Row = Row {
    title: "",
    priority: N,
    effort: None,
    day: None,
    time: None,
    repeat: None,
    skill: "",
    tag: "",
    text: "",
    subs: &[],
    files: &[],
    done: false,
};

const fn row(title: &'static str, priority: Priority) -> Row {
    Row { title, priority, ..ROW }
}

const fn sized(title: &'static str, priority: Priority, effort: u8) -> Row {
    Row { effort: Some(effort), ..row(title, priority) }
}

const fn dated(title: &'static str, priority: Priority, effort: u8, day: i64) -> Row {
    Row { day: Some(day), ..sized(title, priority, effort) }
}

type Group = (&'static str, &'static str, Hue, &'static [Row]);

const GROUPS: [Group; 17] = [
    ("", "Tạm thời", Hue::Yellow, &[row("Gửi ảnh cho Linh", L), row("Hỏi giá in sticker", N), row("Đổi mật khẩu wifi", N)]),
    (
        "",
        "Quan trọng",
        Hue::Coral,
        &[
            Row {
                time: Some(15 * 60),
                skill: "design",
                tag: "g1",
                text: "## Cần có\n- 3 hướng **khác hẳn** nhau\n- Xem được ảnh góc ngồi trước khi đặt\n- Dùng một tay được\n\nChốt với quán trước *thứ sáu*.",
                subs: &[("Vẽ sơ đồ quán", true), ("Chọn 2 góc máy", false), ("Gửi quán xem thử", false)],
                files: &["[[App đặt bàn cà phê|BOARD]]"],
                ..dated("Vẽ 3 phương án màn chọn góc ngồi", H, 1, 0)
            },
            Row { time: Some(14 * 60), tag: "g1", files: &["[[Báo giá v2|PDF]]"], ..dated("Gửi báo giá Company A", H, 1, 0) },
            Row { skill: "design", ..sized("Chốt màu bộ nhận diện gốm", M, 1) },
            dated("Họp quán đầu tiên", H, 1, 3),
            row("Đặt lịch khám răng", M),
            Row { done: true, ..sized("Nộp hồ sơ thuế", N, 1) },
        ],
    ),
    (
        "",
        "Tuần này",
        Hue::Sky,
        &[
            Row { text: "Thêm **App đặt bàn cà phê** và phần *kết quả*.", skill: "viet", ..dated("Cập nhật CV", M, 1, 4) },
            sized("Dọn file trên máy", N, 1),
            Row {
                skill: "viet",
                text: "1. Vấn đề của quán\n2. Ba hướng đã thử\n3. Kết quả sau một tháng\n![Bảng ý tưởng hôm đầu](brain)",
                ..dated("Viết study case đặt bàn", H, 3, 5)
            },
            row("Trả sách thư viện", L),
            sized("Xuất logo đủ cỡ", M, 0),
            sized("Lịch chụp ảnh gốm", N, 0),
            Row { done: true, ..sized("Soạn câu hỏi phỏng vấn", M, 1) },
            dated("Mua vé về quê", H, 0, 1),
            row("Gọi cho mẹ", M),
            row("Sao lưu ảnh điện thoại", N),
        ],
    ),
    ("", "Học", Hue::Grape, &[Row { skill: "rust", ..sized("Xem hết bài Rust chương 4", M, 1) }, row("Nghe 15 phút", L)]),
    (
        "",
        "Nhà cửa",
        Hue::Mint,
        &[
            Row { repeat: Some(Every::Month), ..dated("Đóng tiền nhà", H, 0, 2) },
            row("Mua bóng đèn bàn", N),
            sized("Giặt rèm", N, 1),
            Row { done: true, ..sized("Tưới cây", N, 0) },
            Row { tag: "g2", ..sized("Sửa vòi nước", M, 1) },
        ],
    ),
    (
        "",
        "Ý tưởng",
        Hue::Mint,
        &[
            Row { text: "Khoảng **6 mẫu**, in thử 20 tờ.", ..sized("Sticker tia sét cho nhóm bạn", L, 1) },
            Row { text: "Mở đầu bằng góc bàn buổi sáng.\n![Góc bàn làm việc](desk)", ..sized("Vlog một ngày làm design", N, 2) },
        ],
    ),
    ("", "Đọc sau", Hue::Pink, &[row("Bài về màu sắc", N), sized("Chương 3 Atomic Habits", N, 1)]),
    ("", "Cuối tuần", Hue::Pink, &[sized("Dọn tủ sách", N, 1), sized("Nấu món mới", N, 1)]),
    ("", "Chờ người khác", Hue::Yellow, &[Row { tag: "g3", ..sized("Linh gửi font viết tay", N, 0) }, row("Quán gửi ảnh góc ngồi", L)]),
    ("personal", "Sức khỏe", Hue::Mint, &[dated("Khám mắt", M, 1, 6), sized("Mua giày chạy", N, 1), row("Lấy kết quả xét nghiệm", L)]),
    (
        "personal",
        "Gia đình",
        Hue::Coral,
        &[dated("Gia hạn bảo hiểm xe", M, 0, -1), dated("Chọn quà sinh nhật cho bố", H, 1, 8), row("Gọi thợ sửa máy giặt", N)],
    ),
    (
        "personal",
        "Tiền nong",
        Hue::Yellow,
        &[Row { repeat: Some(Every::Month), ..dated("Chốt chi tiêu tháng", M, 1, 8) }, row("Hủy gói xem phim không dùng", L)],
    ),
    (
        "company",
        "Đang làm",
        Hue::Sky,
        &[
            dated("Gửi hóa đơn tháng 12", H, 0, 0),
            Row { skill: "design", ..dated("Sửa banner trang chủ theo góp ý", H, 2, 1) },
            Row { skill: "viet", ..sized("Viết ghi chú bàn giao", M, 1) },
        ],
    ),
    (
        "company",
        "Chờ duyệt",
        Hue::Yellow,
        &[Row { skill: "design", ..sized("Bộ icon cho app", M, 1) }, Row { skill: "design", ..sized("Màu cho bản tối", L, 1) }],
    ),
    ("company", "Họp", Hue::Mint, &[Row { repeat: Some(Every::Week), ..dated("Họp tuần", M, 1, 5) }]),
    ("side", "Shop sticker", Hue::Pink, &[sized("Chụp ảnh sản phẩm", M, 2), sized("In thử 20 tờ", L, 1), row("Trả lời khách hỏi ship", H)]),
    ("side", "Blog", Hue::Sky, &[Row { skill: "viet", ..sized("Dàn ý bài về icon", N, 1) }, dated("Đăng bài tháng 1", L, 1, 9)]),
];

pub fn records() -> Vec<Record> {
    records_at(&crate::clock())
}

/// Cùng bộ dữ liệu, tính từ một ngày khác. Bản vẽ màn Tasks lấy thứ Tư 23/12/2026 làm hôm nay.
pub fn records_at(clock: &Clock) -> Vec<Record> {
    let (now, today) = (Some(clock.now), clock.today());
    let mut out: Vec<Record> = Vec::new();
    for (i, (id, name, hue)) in FOLDERS.into_iter().enumerate() {
        out.push(Folder { id: id.into(), created: now, name: name.into(), hue, order: i as f64, ..Folder::default() }.into());
    }
    for (i, (id, name, hue)) in SKILLS.into_iter().enumerate() {
        out.push(Skill { id: id.into(), created: now, name: name.into(), hue, order: i as f64, trashed: None }.into());
    }
    for (i, (id, name, icon, hue)) in
        [("g1", "Khách hàng", "briefcase", Hue::Sky), ("g2", "Ở nhà", "house", Hue::Mint), ("g3", "Chờ", "hourglass", Hue::Yellow)].into_iter().enumerate()
    {
        out.push(Tag { id: id.into(), created: now, name: name.into(), icon: icon.into(), hue, order: i as f64 }.into());
    }
    let mut n = 0;
    for (i, (folder, name, hue, rows)) in GROUPS.iter().enumerate() {
        let section = format!("s{}", i + 1);
        let folder = Some(folder.to_string()).filter(|f| !f.is_empty());
        out.push(
            Section { id: section.clone(), created: now, name: (*name).into(), hue: *hue, folder: folder.clone(), order: i as f64, ..Section::default() }
                .into(),
        );
        for row in rows.iter() {
            n += 1;
            out.extend(task(row, n, clock, today, &section, &folder));
        }
    }
    out
}

fn task(row: &Row, n: usize, clock: &Clock, today: Day, section: &str, folder: &Option<String>) -> Vec<Record> {
    let id = format!("t{n}");
    let start = row.day.map(|d| add_days(today, d));
    let sub = |i: usize| format!("{id}-{}", i + 1);
    let todo = row.subs.iter().enumerate().map(|(i, (title, done))| todo_line(None, *done, title, &sub(i)));
    let lines = [row.text.to_owned()].into_iter().chain(todo).chain(row.files.iter().map(|f| f.to_string()));
    let base = Task {
        created: Some(clock.now),
        touched_at: Some(clock.now),
        section: Some(section.into()),
        folder: folder.clone(),
        order: n as f64,
        ..Task::default()
    };
    let main = Task {
        id: id.clone(),
        title: row.title.into(),
        note: lines.filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n"),
        priority: row.priority,
        effort: Effort::ALL[row.effort.unwrap_or(0) as usize],
        effort_chosen: row.effort.is_some(),
        plan: start.map(Plan::on),
        time: row.time,
        repeat: row.repeat.map(Repeat::every),
        skill: Some(row.skill.to_owned()).filter(|s| !s.is_empty()),
        tags: Some(row.tag.to_owned()).filter(|t| !t.is_empty()).into_iter().collect(),
        spot: SPOTS.iter().find(|(t, ..)| *t == row.title).map(|&(_, x, y)| Spot { x, y }),
        done_at: row.done.then_some(clock.now - HOUR_MS),
        ..base.clone()
    };
    let subs = row.subs.iter().enumerate().map(|(i, (title, done))| Task {
        id: sub(i),
        title: (*title).into(),
        parent: Some(id.clone()),
        order: i as f64,
        done_at: done.then_some(clock.now - HOUR_MS),
        ..base.clone()
    });
    let mut out: Vec<Record> = subs.map(Record::from).collect();
    if row.done {
        out.push(completion(&main, clock).into());
    }
    out.push(main.into());
    out
}

/// Bản ghi "đã làm xong" đi cùng một Task đã tick.
pub fn completion(t: &Task, clock: &Clock) -> Completion {
    let at = t.done_at.unwrap_or(clock.now);
    let then = |id: &Option<String>, all: Named| {
        let (id, name, _) = all.into_iter().find(|(x, ..)| Some(*x) == id.as_deref())?;
        Some(Then { id: id.into(), name: name.into() })
    };
    Completion {
        id: format!("c-{}", t.id),
        created: Some(at),
        of: t.id.clone(),
        title: t.title.clone(),
        at,
        tz: clock.tz,
        day: clock.day_of(at),
        effort: t.effort,
        effort_chosen: t.effort_chosen,
        priority: t.priority,
        skill: then(&t.skill, SKILLS),
        folder: then(&t.folder, FOLDERS),
        ..Completion::default()
    }
}

/// Ba Habit hiện ở nơi Hôm nay trên bản vẽ này. Không nằm trong `records` vì bản app chạy thử lấy Habit của HabitScreen.
pub fn habits_at(clock: &Clock) -> Vec<Record> {
    let habit = |i: usize, name: &str, icon: &str, hue| Habit {
        id: format!("h{}", i + 1),
        created: Some(clock.now),
        name: name.into(),
        icon: icon.into(),
        hue,
        order: i as f64,
        ..Habit::default()
    };
    let walked = Completion {
        id: "c-h3".into(),
        created: Some(clock.now),
        what: blitz_core::Did::Habit,
        of: "h3".into(),
        title: "Đi bộ 20 phút".into(),
        at: clock.now - HOUR_MS,
        tz: clock.tz,
        day: clock.today(),
        ..Completion::default()
    };
    vec![
        habit(0, "Uống nước", "glass-water", Hue::Coral).into(),
        habit(1, "Đọc 10 trang", "book-open", Hue::Sky).into(),
        habit(2, "Đi bộ 20 phút", "footprints", Hue::Mint).into(),
        walked.into(),
    ]
}
