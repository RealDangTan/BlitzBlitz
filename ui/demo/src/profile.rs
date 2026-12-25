//! Người dùng, Skill, Project, Result và các thư mục trên bản vẽ (ProfileScreen).
//!
//! Id giữ như bản vẽ: Project `pc`, `behance`, `ban`, `gom`, `figma`, `tools`, `study`; Result `r1` tới `r5`. Bộ
//! [`alone`] có thêm Task `t1` tới `t17` và Skill riêng của màn này, trùng id với `tasks.rs` nên chỉ để so.

use blitz_core::time::{DAY_MS, HOUR_MS, add_days};
use blitz_core::wire::{DirInfo, FileInfo, FileKind, Root};
use blitz_core::{
    Block, BlockKind, Board, BoardItem, Completion, Day, Effort, FRONT, FileMark, Folder, Front, Habit, Hobby, Hue, ItemKind, Me, Minute, Outcome, Pair, Plan,
    Priority, Project, Record, Skill, Stop, Task, Then, Win, fmt,
};
use std::collections::BTreeMap;

const STUDY: &str = "# Study case: đặt bàn cà phê\nKhách phải gọi điện để giữ chỗ, quán thì ghi tay vào sổ. Hai bên đều hay nhầm giờ.\n**Việc mình đã làm**\n- Phỏng vấn khách quen\n- Vẽ lại luồng giữ chỗ\n- Thử với quán đầu tiên\n![Ba màn của luồng mới](wire)\n## Kết quả\nKhách giữ chỗ trong **30 giây**, quán hết nhầm giờ.";
const ASKED: &str = "# Phỏng vấn khách quen\n- Hay đến một mình, cần ổ cắm\n- Ngại gọi điện\n- Muốn xem ảnh góc ngồi\n## Câu hay nhất\n> Em chỉ cần biết còn cái bàn cạnh cửa sổ hay không thôi.";

/// Hình của một file mẫu.
#[derive(Clone, Copy)]
enum Face {
    /// Ảnh vẽ sẵn.
    Art(&'static str),
    Clip(&'static str, u32),
    Sound(u32),
    Page,
    Colors(&'static str),
    Note(&'static str),
    /// Ghi chú có màu nền riêng.
    Tint(&'static str, &'static str),
    Bare,
}
use Face::*;

type Sample = (&'static str, &'static str, Face);

/// Các Project của bản vẽ: id, tên, icon, màu, đường dẫn, và file mới sửa trước.
type Row = (&'static str, &'static str, &'static str, Hue, &'static str, &'static [Sample]);

const PROJECTS: [Row; 7] = [
    (
        "pc",
        "Your PC",
        "monitor",
        Hue::Grape,
        r"D:\Ảnh và ghi chú",
        &[
            ("Poster cà phê", "JPG", Art("poster")),
            ("Wireframe đặt bàn", "FIG", Art("wire")),
            ("Study case", "MD", Note(STUDY)),
            ("Hoa văn gốm", "PNG", Art("tile")),
            ("Góc phòng", "PNG", Art("plant")),
            ("Núi sớm", "JPG", Art("mountain")),
            ("Phỏng vấn", "MD", Tint(ASKED, "#e3f5ff")),
            ("Logo gốm", "SVG", Art("logo")),
            ("Demo prototype", "MP4", Clip("demo", 48)),
            ("Ghi âm ý tưởng", "M4A", Sound(74)),
            ("Bảng màu", "FIG", Colors(r##""#23284a","#2560f0","#4cc3ff","#ffd21f","#ff8a65""##)),
            ("CV bản mới", "PDF", Page),
            ("Sticker", "MD", Note("# Ý tưởng cuối tuần\nLàm bộ sticker tia sét cho nhóm bạn. In thử giấy mờ trước, xem màu có xỉn không.")),
            ("Đồ nghề", "MD", Tint("# Đồ nghề hay dùng\n- Figma để vẽ giao diện\n- Procreate để phác tay\n- Máy ảnh cũ của bố", "#fff6d6")),
            ("Ra khơi", "PNG", Art("sea")),
        ],
    ),
    (
        "behance",
        "Behance",
        "globe",
        Hue::Sky,
        r"D:\Behance",
        &[
            ("Ảnh bìa hồ sơ", "PNG", Art("sea")),
            ("Bài đăng tháng 12", "MD", Tint("# Bài đăng tháng 12\n- Nói về màn chọn góc ngồi\n- 3 ảnh trước và sau\n- Hỏi mọi người thích hướng nào", "#ffe8f2")),
        ],
    ),
    (
        "ban",
        "App đặt bàn cà phê",
        "folder",
        Hue::Sky,
        r"D:\Behance\App đặt bàn cà phê",
        &[
            ("Ba màn chính", "PNG", Art("wire")),
            ("Poster ra mắt", "JPG", Art("poster")),
            ("Bản bấm thử", "MP4", Clip("demo", 32)),
            ("Góc cạnh cửa sổ", "JPG", Art("window")),
            ("Study case", "MD", Note(STUDY)),
        ],
    ),
    (
        "gom",
        "Bộ nhận diện gốm",
        "folder",
        Hue::Coral,
        r"D:\Behance\Bộ nhận diện gốm",
        &[
            ("Bốn phương án logo", "SVG", Art("logo")),
            ("Hoa văn", "PNG", Art("tile")),
            ("Tách men trắng", "JPG", Art("cup")),
            ("Màu men", "FIG", Colors(r##""#2560f0","#e3f5ff","#ffd21f","#ff8a65","#fff6d6""##)),
            ("Hướng dẫn dùng logo", "PDF", Page),
        ],
    ),
    (
        "figma",
        "Figma",
        "pencil",
        Hue::Pink,
        r"D:\Figma",
        &[
            ("Bộ nút và ô nhập", "FIG", Colors(r##""#ff8fc0","#ffd21f","#5fdd9d","#4cc3ff""##)),
            ("Wireframe đặt bàn", "FIG", Art("wire")),
            ("Khung logo", "FIG", Art("logo")),
            ("Góc vẽ ở nhà", "PNG", Art("desk")),
        ],
    ),
    (
        "tools",
        "Tools",
        "wrench",
        Hue::Coral,
        r"D:\Đồ nghề",
        &[
            ("Mẫu báo giá", "PDF", Page),
            ("Tính giá in sticker", "XLSX", Bare),
            ("Cách đặt tên file", "MD", Tint("# Cách đặt tên file\n1. Tên dự án\n2. Phần việc\n3. Ngày, viết ngược\n\nVí dụ: gom-logo-261223", "#ffe9e1")),
        ],
    ),
    (
        "study",
        "Study Case",
        "book-open",
        Hue::Mint,
        r"D:\Study Case",
        &[
            ("Đặt bàn cà phê", "MD", Note(STUDY)),
            ("Phỏng vấn khách quen", "MD", Tint(ASKED, "#e3f5ff")),
            ("Trước và sau", "PNG", Art("wire")),
            ("Kể lại bằng giọng", "M4A", Sound(126)),
        ],
    ),
];

/// Thư mục trên máy chưa phải là Project: đường dẫn, sửa mấy ngày trước, và file trong đó.
const FOLDERS: [(&str, i64, &[Sample]); 9] = [
    (
        r"D:\Dự án\Quán Gió",
        1,
        &[
            ("Cửa sổ vòm", "JPG", Art("window")),
            ("Tách nhìn từ trên", "JPG", Art("cup")),
            ("Góc cây", "JPG", Art("pot")),
            ("Đèn thả buổi tối", "JPG", Art("lamp")),
            ("Menu nháp", "PDF", Page),
            ("Góc vẽ", "PNG", Art("desk")),
            ("Màu sơn tường", "FIG", Colors(r##""#23284a","#ffd21f","#ff8a65","#fff6d6""##)),
            ("Lịch thi công", "MD", Tint("# Lịch thi công\n- Sơn tường: 3 ngày\n- Treo đèn\n- Kê bàn cạnh cửa sổ", "#e2faee")),
            ("Mua gì", "MD", Tint("# Mua gì\n- 12 ghế gỗ\n- 4 đèn thả", "#fff6d6")),
            ("Chủ quán kể", "M4A", Sound(210)),
            ("Báo giá", "PDF", Page),
            ("Mặt bằng", "FIG", Art("wire")),
        ],
    ),
    (
        r"D:\Dự án\Sổ chi tiêu bằng Rust",
        12,
        &[
            ("README", "MD", Tint("# Sổ chi tiêu\nGõ một dòng là ghi được một khoản.\n- Chạy khi mất mạng\n- Xuất ra Excel", "#ffe9e1")),
            ("Màn chính", "PNG", Art("demo")),
            ("main", "RS", Bare),
            ("Ý tưởng", "MD", Note("# Ý tưởng\n- Nhắc cuối tháng\n- Biểu đồ tròn")),
        ],
    ),
    (
        r"D:\Dự án\Lịch để bàn 2027",
        22,
        &[
            ("Tháng 1", "PNG", Art("mountain")),
            ("Tháng 2", "PNG", Art("sea")),
            ("Tháng 3", "PNG", Art("plant")),
            ("Tháng 4", "PNG", Art("tile")),
            ("Bản in", "PDF", Page),
        ],
    ),
    (
        r"D:\Dự án\Khóa luận",
        190,
        &[("Bản nộp", "PDF", Page), ("Bảng số liệu", "XLSX", Bare), ("Dàn ý", "MD", Note("# Dàn ý\n1. Vì sao\n2. Cách làm\n3. Kết quả"))],
    ),
    (r"D:\Dự án\Thiệp cưới Linh", 250, &[("Mặt trước", "PNG", Art("plant")), ("Mặt sau", "PNG", Art("tile")), ("Bản in", "PDF", Page)]),
    (r"D:\Dự án\Chụp ảnh gốm", 280, &[("Tách men trắng", "JPG", Art("cup")), ("Chậu nhỏ", "JPG", Art("pot")), ("Trên bàn", "JPG", Art("desk"))]),
    (r"D:\Vlog", 40, &[("Một ngày làm design", "MP4", Clip("demo", 96)), ("Ảnh bìa", "PNG", Art("desk"))]),
    (r"C:\Desktop\Sticker", 2, &[("Tia sét", "SVG", Art("logo")), ("Bảng màu", "FIG", Colors(r##""#ffd21f","#23284a","#ff8a65""##))]),
    (
        r"C:\Documents\Ảnh chụp 2026",
        0,
        &[("Buổi sớm", "JPG", Art("mountain")), ("Biển", "JPG", Art("sea")), ("Cửa sổ", "JPG", Art("window")), ("Cây ở góc", "JPG", Art("plant"))],
    ),
];

// ---- Ổ đĩa mẫu

/// Ổ đĩa của máy tính, hoặc bộ nhớ của điện thoại, mà các Project trên nằm trong đó.
pub struct Disk {
    pub roots: Vec<Root>,
    pub dirs: Vec<DirInfo>,
    /// Thư mục, thông tin, hình (JSON), chữ, và dài mấy giây.
    pub files: Vec<(String, FileInfo, String, String, u32)>,
    /// Trong thư mục này app bỏ qua những thư mục nào.
    pub skipped: Vec<(String, Vec<String>)>,
}

/// Đường dẫn đó trên điện thoại.
fn near(path: &str) -> String {
    let path = path.replace("D:", "Bộ nhớ trong").replace(r"C:\Desktop", "Tải xuống").replace(r"C:\Documents", "Tài liệu");
    path.replace('\\', "/")
}

/// Linked folder của từng Project. Trên điện thoại chúng không có đường dẫn thật, bản vẽ gọi bằng tên Project.
pub fn paths(phone: bool) -> BTreeMap<String, String> {
    let path = |(_, title, _, _, path, _): &Row| match phone {
        false => (*path).to_owned(),
        true if path.starts_with(r"D:\Behance\") => format!("Behance/{title}"),
        true => (*title).to_owned(),
    };
    PROJECTS.iter().map(|p| (p.0.to_owned(), path(p))).collect()
}

pub fn disk(phone: bool) -> Disk {
    let clock = crate::clock();
    let paths = paths(phone);
    let mut files = vec![];
    for (id, .., some) in &PROJECTS {
        files.extend(files_in(&paths[*id], some, clock.now - HOUR_MS));
    }
    let mut dirs = vec![];
    let dir = |path: &str, modified: i64, count: (u32, u32)| {
        let path = if phone { near(path) } else { path.to_owned() };
        let name = path.rsplit(['\\', '/']).next().unwrap_or_default().to_owned();
        DirInfo { name, path, modified, deep: count.0 > 0, dirs: count.0, files: count.1 }
    };
    dirs.push(dir(r"D:\Dự án", clock.now, (6, 0)));
    for (path, days, some) in FOLDERS {
        let info = dir(path, clock.now - days * DAY_MS, (0, some.len() as u32));
        files.extend(files_in(&info.path, some, info.modified));
        dirs.push(info);
    }
    let root = |path: &str, name: &str, icon: &str| Root { path: path.into(), name: name.into(), icon: icon.into() };
    let roots = if phone {
        vec![root("Bộ nhớ trong", "Bộ nhớ trong", "smartphone"), root("Tải xuống", "Tải xuống", "folder"), root("Tài liệu", "Tài liệu", "folder")]
    } else {
        vec![root(r"D:\", "D:", "monitor"), root(r"C:\Desktop", "Desktop", "folder"), root(r"C:\Documents", "Documents", "folder")]
    };
    let rust = if phone { near(FOLDERS[1].0) } else { FOLDERS[1].0.to_owned() };
    Disk { roots, dirs, files, skipped: vec![(rust, vec!["target".into(), ".git".into()])] }
}

fn files_in(dir: &str, some: &[Sample], from: i64) -> Vec<(String, FileInfo, String, String, u32)> {
    let one = |(i, (title, ext, face)): (usize, &Sample)| {
        let (look, text, secs) = match *face {
            Art(art) => (format!(r#"{{"art":"{art}"}}"#), "", 0),
            Clip(art, secs) => (format!(r#"{{"art":"{art}"}}"#), "", secs),
            Sound(secs) => (r#"{"sound":true}"#.into(), "", secs),
            Page => (r#"{"page":true}"#.into(), "", 0),
            Colors(c) => (format!(r#"{{"colors":[{c}]}}"#), "", 0),
            Note(text) => ("{}".into(), text, 0),
            Tint(text, bg) => (format!(r#"{{"bg":"{bg}"}}"#), text, 0),
            Bare => ("{}".into(), "", 0),
        };
        let size = match *face {
            Art(art) | Clip(art, _) => size_of(art),
            _ => None,
        };
        let info = FileInfo {
            path: format!("{}.{}", slug(title), ext.to_lowercase()),
            name: format!("{title}.{}", ext.to_lowercase()),
            ext: (*ext).into(),
            kind: kind(ext),
            bytes: 240_000 + 91_000 * i as u64,
            modified: from - i as i64 * 10_000,
            size,
        };
        (dir.to_owned(), info, look, text.to_owned(), secs)
    };
    some.iter().enumerate().map(one).collect()
}

fn slug(title: &str) -> String {
    let plain: String = fmt::fold(title).chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    plain.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-")
}

fn kind(ext: &str) -> FileKind {
    match ext {
        "PNG" | "JPG" | "SVG" => FileKind::Image,
        "MP4" => FileKind::Video,
        "M4A" => FileKind::Audio,
        "PDF" => FileKind::Pdf,
        "MD" => FileKind::Text,
        _ => FileKind::Other,
    }
}

/// Khổ của các ảnh vẽ sẵn.
fn size_of(art: &str) -> Option<(u32, u32)> {
    Some(match art {
        "poster" => (240, 310),
        "wire" => (240, 176),
        "tile" | "plant" => (240, 300),
        "mountain" => (240, 170),
        "logo" => (240, 220),
        "sea" => (240, 190),
        "brain" => (240, 178),
        "demo" => (240, 146),
        "window" => (116, 150),
        "cup" => (116, 96),
        "pot" => (116, 140),
        "lamp" => (116, 86),
        "desk" => (150, 112),
        _ => return None,
    })
}

// ---- Bản ghi

/// Người dùng, Project, Result, Hobby và Board của các Project, để đứng chung với dữ liệu của các màn kia.
pub fn records() -> Vec<Record> {
    let clock = crate::clock();
    let (now, today) = (Some(clock.now), clock.today());
    let mut out: Vec<Record> = vec![
        Me {
            id: blitz_core::ME.into(),
            created: now,
            name: "Tên của bạn".into(),
            intro: "Vẽ giao diện app, mê cà phê và đồ gốm".into(),
            face: "meo".into(),
            hue: Hue::Sky,
            onboarded: now,
            samples_settled: true,
            ..Me::default()
        }
        .into(),
    ];
    for (i, (id, name, icon, hue, ..)) in PROJECTS.into_iter().enumerate() {
        out.push(Project { id: id.into(), created: now, name: name.into(), icon: icon.into(), hue, order: i as f64, ..Project::default() }.into());
    }
    for path in ["poster-ca-phe.jpg", "nui-som.jpg"] {
        out.push(FileMark { id: format!("f-pc-{path}"), created: now, project: "pc".into(), path: path.into(), pinned: true, ..FileMark::default() }.into());
    }
    // Board đứng giữa các file theo lúc sửa gần nhất.
    out.extend(board("pc-y", "Brainstorm", "pc", clock.now - HOUR_MS - 25_000));
    out.extend(board("ban-y", "Sơ đồ ý tưởng", "ban", clock.now - HOUR_MS - 15_000));
    // Habit mà từng sở thích nối tới nằm trong `habits.rs`.
    let hobbies = [
        ("Chụp ảnh", "camera", Hue::Coral, "h6"),
        ("Vẽ tay", "brush", Hue::Grape, "h5"),
        ("Trồng cây", "leaf", Hue::Mint, ""),
        ("Đi bộ", "footprints", Hue::Sky, "h4"),
        ("Đọc sách", "book-open", Hue::Pink, "h7"),
    ];
    for (i, (name, icon, hue, habit)) in hobbies.into_iter().enumerate() {
        let habit = Some(habit.to_owned()).filter(|h| !h.is_empty());
        out.push(Hobby { id: format!("so-thich-{i}"), created: now, name: name.into(), icon: icon.into(), hue, order: i as f64, habit, ..Hobby::default() }.into());
    }
    out.extend(blocks(clock.now));
    out.extend(results(today));
    out.extend(older(today));
    out
}

/// Phần đầu trang và các khối người dùng tự viết trên Main.
fn blocks(now: i64) -> Vec<Record> {
    let pairs = |all: &[(&str, &str)]| all.iter().map(|(name, text)| Pair { name: (*name).into(), text: (*text).into() }).collect::<Vec<_>>();
    let stop = |title: &str, place: &str, when: &str, text: &str| Stop { title: title.into(), place: place.into(), when: when.into(), text: text.into() };
    let block = |i: i64, title: &str, kind| Block { id: format!("khoi-{i}"), created: Some(now + i), title: title.into(), kind, ..Block::default() };
    let about = "Mình vẽ giao diện cho app nhỏ, loại mở ra là dùng được ngay. Thích nói chuyện với người dùng trước, vẽ sau.\nĐang tự học **Rust** để tự làm được thứ mình vẽ.";
    let jobs = vec![
        stop("Product Designer", "Quán Gió", "6/2026 tới nay", "Vẽ lại luồng giữ chỗ, khách đặt bàn trong **30 giây**\nLàm bản bấm thử, quán đồng ý làm thật sau một buổi họp"),
        stop("Thực tập thiết kế", "Company A", "1/2026 tới 5/2026", "Gom nút và ô nhập thành **một bộ dùng chung**\nVẽ banner và bộ icon cho trang chủ"),
    ];
    let skills = [("Design", "Figma, Prototype, Icon, Nhận diện"), ("Code", "Rust, HTML, CSS"), ("Viết", "Study case, Phỏng vấn")];
    vec![
        Front { id: FRONT.into(), created: Some(now), links: pairs(&[("Email", "ban@example.com"), ("Web", "example.com"), ("Nơi ở", "Đà Lạt")]), ..Front::default() }.into(),
        Block { text: about.into(), ..block(0, "Giới thiệu", BlockKind::Text) }.into(),
        Block { stops: jobs, ..block(1, "Kinh nghiệm", BlockKind::Stops) }.into(),
        Block { pairs: pairs(&skills), ..block(2, "Kỹ năng", BlockKind::Chips) }.into(),
        Block { stops: vec![stop("Thiết kế đồ họa", "Đại học", "2022 tới 2026", "")], ..block(3, "Học vấn", BlockKind::Stops) }.into(),
        Block { pairs: pairs(&[("Tiếng Việt", "Tiếng mẹ đẻ"), ("Tiếng Anh", "Đọc và viết tốt")]), ..block(4, "Ngôn ngữ", BlockKind::Pairs) }.into(),
        Block { pairs: pairs(&[("Thiết kế trải nghiệm", "2025"), ("Tiếng Anh", "2026")]), ..block(5, "Chứng chỉ", BlockKind::Pairs) }.into(),
    ]
}

fn board(id: &str, name: &str, project: &str, touched: i64) -> [Record; 2] {
    let at = Some(touched);
    let pic = BoardItem { id: format!("{id}-1"), created: at, board: id.into(), kind: ItemKind::Image, w: 240.0, h: 178.0, look: "brain".into(), ..BoardItem::default() };
    [Board { id: id.into(), created: at, name: name.into(), folder: "du-an".into(), project: Some(project.into()), order: 20.0, touched_at: at, ..Board::default() }.into(), pic.into()]
}

fn day(y: i32, m: u32, d: u32) -> Day {
    Day::from_ymd_opt(y, m, d).unwrap_or_default()
}

fn then(id: &str, name: &str) -> Option<Then> {
    Some(Then { id: id.into(), name: name.into() })
}

fn project_then(id: &str) -> Option<Then> {
    PROJECTS.iter().find(|p| p.0 == id).and_then(|p| then(id, p.1))
}

fn finished(id: String, title: &str, on: Day, effort: Effort, project: &str) -> Completion {
    let clock = crate::clock();
    let at = clock.now - (clock.today() - on).num_days() * DAY_MS;
    Completion {
        of: format!("p-viec-{id}"),
        id,
        created: Some(at),
        title: title.into(),
        at,
        tz: clock.tz,
        day: on,
        effort,
        effort_chosen: true,
        project: project_then(project),
        ..Completion::default()
    }
}

/// Năm Result, và ba việc đã làm ra chúng. Ảnh của Result lấy từ mô tả của việc.
fn results(today: Day) -> Vec<Record> {
    let rows = [
        ("r1", "Khách giữ chỗ trong 30 giây, không phải gọi điện nữa", "ban", day(2026, 12, 18), "figma/wireframe-dat-ban.fig", true),
        ("r2", "Bộ nhận diện gốm có 4 logo và 1 hoa văn, xưởng đã in lên hộp", "gom", day(2026, 11, 20), "gom/hoa-van.png", true),
        ("r3", "Poster được quán treo ở quầy và in thành thiệp", "pc", day(2026, 10, 24), "", false),
        ("r4", "Bản bấm thử giúp quán đồng ý làm thật sau một buổi họp", "ban", day(2026, 10, 9), "ban/ban-bam-thu.mp4", true),
        ("r5", "Viết xong máy tính bỏ túi đầu tiên bằng Rust", "", day(2026, 9, 12), "", false),
    ];
    let titles = ["Làm luồng giữ chỗ mới", "Giao bộ nhận diện gốm", "", "Cho quán xem bản bấm thử", ""];
    // Đã làm gì, chỗ khó, làm cùng ai.
    let stories = [
        ["Phỏng vấn 5 khách quen, vẽ lại luồng giữ chỗ, thử với quán đầu tiên", "Quán quen ghi sổ tay, ngại đổi sang app", ""],
        ["Vẽ 4 phương án logo, chọn cùng xưởng", "Hoa văn phải in được trên giấy nhám", "Xưởng gốm"],
        ["", "", ""],
        ["", "", "Chủ quán"],
        ["", "", ""],
    ];
    let mut out: Vec<Record> = vec![];
    for (i, (id, text, project, on, pic, cv)) in rows.into_iter().enumerate() {
        let [did, hard, with] = stories[i].map(str::to_owned);
        let done = (!pic.is_empty()).then(|| finished(format!("p-c{i}"), titles[i], on, Effort::HalfDay, project));
        if let Some(c) = &done {
            let task = Task {
                id: c.of.clone(),
                created: Some(c.at - DAY_MS),
                title: c.title.clone(),
                note: format!("![Ảnh của việc này](file:{pic})"),
                effort: c.effort,
                effort_chosen: true,
                done_at: Some(c.at),
                touched_at: Some(c.at),
                ..Task::default()
            };
            out.push(task.into());
        }
        let created = crate::clock().now - (today - on).num_days() * DAY_MS;
        let outcome = Outcome {
            id: id.into(),
            created: Some(created),
            completion: done.as_ref().map(|c| c.id.clone()),
            project: Some(project.to_owned()).filter(|p| !p.is_empty()),
            text: text.into(),
            cv,
            day: Some(on),
            did,
            hard,
            with,
            ..Outcome::default()
        };
        out.push(outcome.into());
        out.extend(done.map(Record::from));
    }
    out
}

/// 36 việc nhỏ đã xong từ trước, rải trong mười hai tuần.
fn older(today: Day) -> Vec<Record> {
    let titles = [
        ("Gửi bản phác cho quán", "ban"),
        ("Chụp lại tách men trắng", "gom"),
        ("Dọn bảng màu cũ", "figma"),
        ("Viết đoạn mở bài study case", "study"),
        ("Trả lời thư khách", ""),
        ("Đổi tên file ảnh", "pc"),
        ("Thử giấy in sticker", ""),
        ("Ghi lại lời khách quen", "ban"),
        ("Vẽ thử ba nét hoa văn", "gom"),
    ];
    (0..36i64)
        .map(|i| {
            let (title, project) = titles[i as usize % titles.len()];
            let effort = if i % 5 == 2 { Effort::Hour } else { Effort::Quarter };
            finished(format!("p-cu-{i}"), title, add_days(today, -5 - i * 7 / 3), effort, project).into()
        })
        .collect()
}

/// Màn Profile trên bản vẽ đứng riêng: thêm 17 Task, 3 Skill và 10 Habit của nó.
pub fn alone() -> Vec<Record> {
    use Priority::{High, Low, Medium};
    const NONE: Priority = Priority::None;
    let clock = crate::clock();
    let (now, today) = (Some(clock.now), clock.today());
    let mut out = records();
    out.push(Folder { id: "company".into(), created: now, name: "Company A".into(), hue: Hue::Grape, order: 0.0, ..Folder::default() }.into());
    out.push(Folder { id: "side".into(), created: now, name: "Side Hustle".into(), hue: Hue::Coral, order: 1.0, ..Folder::default() }.into());
    for (i, (id, hue)) in [("Design", Hue::Grape), ("Rust", Hue::Coral), ("Viết", Hue::Sky)].into_iter().enumerate() {
        out.push(Skill { id: id.into(), created: now, name: id.into(), hue, order: i as f64, trashed: None }.into());
    }
    for i in 0..10 {
        out.push(Habit { id: format!("h{i}"), created: now, name: format!("Habit {i}"), icon: "leaf".into(), order: i as f64, ..Habit::default() }.into());
    }
    let shown = ["habit-100", "ca-ngay", "project-1"];
    let wins = [
        ("viec-dau", (1, 2)),
        ("habit-dau", (1, 2)),
        ("habit-10", (1, 14)),
        ("habit-30", (2, 9)),
        ("gio-10", (3, 21)),
        ("du-ba-pick", (4, 6)),
        ("habit-100", (5, 12)),
        ("ca-ngay", (10, 3)),
        ("project-1", (12, 18)),
    ];
    out.extend(wins.map(|(id, (month, day))| {
        let day = Day::from_ymd_opt(2026, month, day).expect("ngày có thật");
        Win { id: id.into(), created: now, day, main: Some(shown.contains(&id)) }.into()
    }));
    // Skill, tên, độ ưu tiên, ngày, giờ, Task folder, Effort, có ghi chú
    type Work = (&'static str, &'static str, Priority, Option<i64>, Option<Minute>, &'static str, usize, bool);
    let open: [Work; 10] = [
        ("Design", "Vẽ 3 phương án màn chọn góc ngồi", High, Some(0), Some(15 * 60), "", 1, true),
        ("Design", "Sửa banner trang chủ theo góp ý", High, Some(1), None, "company", 2, false),
        ("Design", "Chốt màu bộ nhận diện gốm", Medium, None, None, "", 1, false),
        ("Design", "Bộ icon cho app", Medium, None, None, "company", 1, false),
        ("Design", "Màu cho bản tối", Low, None, None, "company", 1, false),
        ("Rust", "Xem hết bài Rust chương 4", Medium, None, None, "", 1, false),
        ("Viết", "Viết study case đặt bàn", High, Some(4), None, "", 3, true),
        ("Viết", "Cập nhật CV", Medium, Some(3), None, "", 1, true),
        ("Viết", "Viết ghi chú bàn giao", Medium, None, None, "company", 1, false),
        ("Viết", "Dàn ý bài về icon", NONE, None, None, "side", 1, false),
    ];
    let done = [
        ("Design", "Vẽ lại luồng giữ chỗ"),
        ("Design", "Xuất hoa văn gốm"),
        ("Design", "Làm bản bấm thử"),
        ("Rust", "Đọc Rust chương 1 đến 3"),
        ("Rust", "Viết máy tính bỏ túi"),
        ("Viết", "Soạn câu hỏi phỏng vấn"),
        ("Viết", "Bài đăng tháng 12"),
    ];
    // Bản vẽ đánh số việc theo từng Skill, việc đang làm trước.
    let mut n = 0;
    let mut next = || {
        n += 1;
        format!("t{n}")
    };
    for skill in ["Design", "Rust", "Viết"] {
        for (_, title, priority, on, time, folder, effort, note) in open.iter().filter(|w| w.0 == skill) {
            let id = next();
            let order = id[1..].parse().unwrap_or_default();
            let task = Task {
                id,
                created: now,
                touched_at: now,
                title: (*title).into(),
                note: if *note { "Xem ghi chú trong sổ".into() } else { String::new() },
                priority: *priority,
                effort: Effort::ALL[*effort],
                effort_chosen: true,
                plan: on.map(|d| Plan::on(add_days(today, d))),
                time: *time,
                folder: Some((*folder).to_owned()).filter(|f| !f.is_empty()),
                skill: Some(skill.into()),
                order,
                ..Task::default()
            };
            out.push(task.into());
        }
        for (i, (_, title)) in done.iter().filter(|w| w.0 == skill).enumerate() {
            let id = next();
            let at = clock.now - (i as i64 + 2) * DAY_MS;
            let order = id[1..].parse().unwrap_or_default();
            let c = Completion { of: id.clone(), skill: then(skill, skill), ..finished(format!("c-{id}"), title, clock.day_of(at), Effort::Hour, "") };
            out.push(c.into());
            out.push(Task { id, created: now, title: (*title).into(), effort: Effort::Hour, effort_chosen: true, skill: Some(skill.into()), done_at: Some(at), touched_at: Some(at), order, ..Task::default() }.into());
        }
    }
    out
}

/// Lần đầu mở app: chưa có gì ngoài ba Habit.
pub fn starter() -> Vec<Record> {
    let now = Some(crate::clock().now);
    let mut out: Vec<Record> =
        vec![Me { id: blitz_core::ME.into(), created: now, name: "Tên của bạn".into(), face: "meo".into(), hue: Hue::Sky, onboarded: now, ..Me::default() }.into()];
    out.extend((0..3).map(|i| Habit { id: format!("h{i}"), created: now, name: format!("Habit {i}"), icon: "leaf".into(), order: i as f64, ..Habit::default() }.into()));
    out
}
