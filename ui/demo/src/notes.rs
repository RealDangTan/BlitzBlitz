//! Ghi chú mẫu, và một việc có nhiều Sub-task đặt giờ nhắc. Bảng của `tasks` giữ đúng những việc trên bản vẽ, nên chúng
//! nằm riêng ở đây.

use blitz_core::note::todo_line;
use blitz_core::time::add_days;
use blitz_core::{Clock, Form, Hue, Minute, Plan, Record, Task};

/// Tên Sub-task, xong chưa, và giờ nhắc của nó.
type Sub = (&'static str, bool, Option<Minute>);

struct Paper {
    id: &'static str,
    title: &'static str,
    form: Form,
    hue: Hue,
    section: &'static str,
    day: Option<i64>,
    time: Option<Minute>,
    tag: &'static str,
    text: &'static str,
    subs: &'static [Sub],
}

const PAPER: Paper = Paper { id: "", title: "", form: Form::Note, hue: Hue::Yellow, section: "", day: None, time: None, tag: "", text: "", subs: &[] };

const PAPERS: [Paper; 4] = [
    Paper {
        id: "n1",
        title: "Đồ mang về quê",
        section: "s1",
        tag: "g2",
        text: "Gói xong trước **tối thứ sáu**.",
        subs: &[("Quà cho bố mẹ", true, None), ("Sạc dự phòng", false, None), ("In vé tàu", false, Some(16 * 60))],
        ..PAPER
    },
    Paper { id: "n2", title: "Hẹn Linh chọn font viết tay cho bộ sticker mới", hue: Hue::Pink, section: "s3", ..PAPER },
    Paper {
        id: "n3",
        title: "Góc bàn muốn có",
        hue: Hue::Mint,
        section: "s6",
        day: Some(0),
        text: "## Ý chính\n- Đèn vàng, *một* chậu cây\n- Bỏ bớt dây điện\n![Góc bàn làm việc](desk)",
        ..PAPER
    },
    Paper {
        id: "n4",
        title: "Chuẩn bị đi Đà Lạt",
        form: Form::Todo,
        section: "s8",
        day: Some(1),
        time: Some(7 * 60),
        subs: &[
            ("Gọi xe ra bến", false, Some(6 * 60)),
            ("Lấy áo khoác", false, Some(8 * 60)),
            ("Nhận phòng", false, Some(14 * 60)),
            ("Đặt bàn ăn tối", false, Some(17 * 60)),
            ("Mua vé vườn hoa", false, Some(19 * 60)),
        ],
        ..PAPER
    },
];

pub fn records(clock: &Clock) -> Vec<Record> {
    PAPERS.iter().enumerate().flat_map(|(i, p)| paper(p, i, clock)).collect()
}

fn paper(p: &Paper, i: usize, clock: &Clock) -> Vec<Record> {
    let sub = |i: usize| format!("{}-{}", p.id, i + 1);
    let day = |n: i64| Plan::on(add_days(clock.today(), n));
    // Đứng trước mọi việc trong Section của nó, vì đó là món mới thêm.
    let base = Task { created: Some(clock.now), touched_at: Some(clock.now), section: Some(p.section.into()), order: -(i as f64) - 1.0, ..Task::default() };
    let subs = p.subs.iter().enumerate().map(|(i, &(title, done, time))| Task {
        id: sub(i),
        title: title.into(),
        parent: Some(p.id.into()),
        order: i as f64,
        done_at: done.then_some(clock.now),
        plan: time.map(|_| day(p.day.unwrap_or(0))),
        time,
        ..base.clone()
    });
    let lines = p.subs.iter().enumerate().map(|(i, (title, done, _))| todo_line(None, *done, title, &sub(i)));
    let note = Some(p.text.to_owned()).filter(|t| !t.is_empty()).into_iter().chain(lines).collect::<Vec<_>>().join("\n");
    let main = Task {
        id: p.id.into(),
        title: p.title.into(),
        note,
        form: p.form,
        hue: (p.form == Form::Note).then_some(p.hue),
        plan: p.day.map(day),
        time: p.time,
        tags: Some(p.tag.to_owned()).filter(|t| !t.is_empty()).into_iter().collect(),
        ..base.clone()
    };
    subs.chain([main]).map(Record::from).collect()
}
