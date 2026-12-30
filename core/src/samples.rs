//! Đồ mẫu cho lần đầu mở app: 6 việc trong Inbox, 3 Habit và 1 Board (docs/context.md).
//!
//! Viết bằng ngôn ngữ chọn ở màn chào. Id cố định, nên hai máy cùng qua lần đầu thì vẫn chỉ có một bộ đồ mẫu.

use crate::data::Record;
use crate::model::*;
use crate::note;
use crate::t;
use crate::time::*;

/// Mọi id của đồ mẫu đều bắt đầu bằng chữ này.
pub const PREFIX: &str = "mau-";

/// Thư mục board luôn có sẵn, vì cần ít nhất một thư mục để tạo board.
pub const FIRST_BOARD_FOLDER: &str = "mau-board-folder";

fn id(name: &str) -> Id {
    format!("{PREFIX}{name}")
}

pub fn first_day(clock: &Clock) -> Vec<Record> {
    let now = Some(clock.now);
    let today = clock.today();
    let section = |key: &str, name: &str, hue, order| Section {
        id: id(key),
        created: now,
        name: name.into(),
        hue,
        order,
        ..Section::default()
    };
    let mut n = 0.0;
    let mut task = |key: &str, section: &str, title: &str| {
        n += 1.0;
        Task {
            id: id(key),
            created: now,
            touched_at: now,
            title: title.into(),
            section: Some(id(section)),
            order: n,
            sample: true,
            ..Task::default()
        }
    };
    let step = t!("Thử tick bước nhỏ này");
    let note = format!(
        "{}\n{}",
        t!("Ghi chú viết được **chữ đậm**, danh sách và cả ảnh."),
        note::todo_line(None, false, step, &id("t2-1"))
    );
    let tasks = [
        task("t1", "s1", t!("Bấm ô bên trái để xong việc này")),
        Task { note, ..task("t2", "s1", t!("Bấm vào chữ để mở và viết ghi chú")) },
        task("t3", "s1", t!("Kéo việc này sang Việc mẫu")),
        Task {
            priority: Priority::High,
            plan: Some(Plan::on(add_days(today, 2))),
            repeat: Some(Repeat { anchor: Some(anchor(add_days(today, 2))), ..Repeat::every(Every::Month) }),
            ..task("t4", "s2", t!("Đóng tiền điện"))
        },
        Task {
            priority: Priority::Medium,
            plan: Some(Plan::on(today)),
            time: Some(20 * 60),
            ..task("t5", "s2", t!("Gọi điện về nhà"))
        },
        Task {
            priority: Priority::Low,
            effort: Effort::Hour,
            effort_chosen: true,
            plan: Some(Plan::on(today)),
            ..task("t6", "s2", t!("Dọn bàn làm việc"))
        },
        Task { parent: Some(id("t2")), ..task("t2-1", "s1", step) },
    ];
    let habit = |key: &str, name: &str, icon: &str, hue, group: &str, order| Habit {
        id: id(key),
        created: now,
        name: name.into(),
        icon: icon.into(),
        hue,
        group: Some(id(group)),
        order,
        sample: true,
        ..Habit::default()
    };
    let group = |key: &str, name: &str, hue, order| HabitGroup {
        id: id(key),
        created: now,
        name: name.into(),
        hue,
        order,
        ..HabitGroup::default()
    };
    let sticky = |key: &str, text: &str, hue, x, tilt, z| BoardItem {
        id: id(key),
        created: now,
        board: id("board"),
        kind: ItemKind::Note,
        text: text.into(),
        hue: Some(hue),
        x,
        y: 150.0,
        w: 150.0,
        h: 150.0,
        tilt,
        z,
        ..BoardItem::default()
    };

    let mut out: Vec<Record> = vec![
        section("s1", t!("Làm quen"), Hue::Yellow, 1.0).into(),
        section("s2", t!("Việc mẫu"), Hue::Sky, 2.0).into(),
        group("g1", t!("Cơ thể"), Hue::Coral, 1.0).into(),
        group("g2", t!("Trí óc"), Hue::Sky, 2.0).into(),
        habit("h1", t!("Uống nước"), "glass-water", Hue::Coral, "g1", 1.0).into(),
        habit("h2", t!("Đi bộ"), "footprints", Hue::Coral, "g1", 2.0).into(),
        habit("h3", t!("Đọc sách"), "book-open", Hue::Sky, "g2", 3.0).into(),
        BoardFolder { id: FIRST_BOARD_FOLDER.into(), created: now, name: t!("Board của tôi").into(), order: 1.0, ..BoardFolder::default() }.into(),
        Board {
            id: id("board"),
            created: now,
            name: t!("Board đầu tiên").into(),
            folder: FIRST_BOARD_FOLDER.into(),
            touched_at: now,
            sample: true,
            ..Board::default()
        }
        .into(),
        sticky("n1", t!("Kéo mình đi đâu cũng được"), Hue::Yellow, 60.0, -2.0, 1.0).into(),
        sticky("n2", t!("Chọn mình rồi bấm Thành task để đưa sang Tasks"), Hue::Sky, 236.0, 2.0, 2.0).into(),
        HabitPin {
            id: id("pin"),
            created: now,
            group: Some(id("g1")),
            text: t!("Làm xong thì nhấn giữ bong bóng. Làm càng nhiều, bong bóng càng to.").into(),
            hue: Hue::Yellow,
            tilt: -3.0,
            w: 236.0,
            h: 104.0,
            ..HabitPin::default()
        }
        .into(),
    ];
    out.extend(tasks.map(Record::from));
    out
}

fn anchor(day: Day) -> u8 {
    use chrono::Datelike;
    day.day() as u8
}
