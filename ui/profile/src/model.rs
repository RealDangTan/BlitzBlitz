//! Từ bản ghi và cây thư mục ra thứ để vẽ. Không đụng tới trang, nên thử được bằng test thường.

use blitz_core::t;
use blitz_core::time::days_between;
use blitz_core::wire::{DirInfo, FileInfo, FileKind, Tree};
use blitz_core::model::or_folder;
use blitz_core::{Completion, Data, Day, FileMark, Hue, Id, Millis, Project, Record, fmt};
use chrono::Datelike;
use std::collections::BTreeMap;

/// Linked folder của từng Project trên máy này.
pub type Paths = BTreeMap<Id, String>;

/// Một chỗ trong Profile: Project nào, và thư mục con nào của nó. `sub` trống là ngay ở gốc.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Place {
    pub project: Id,
    pub sub: String,
}

impl Place {
    pub fn root(project: impl Into<Id>) -> Place {
        Place { project: project.into(), sub: String::new() }
    }

    /// Tên của chỗ này trong [`Project::rows`] của Project chứa nó.
    pub fn key(&self) -> &str {
        if self.sub.is_empty() { &self.project } else { &self.sub }
    }
}

// ---- Đường dẫn

/// Dấu ngăn thư mục mà đường dẫn này đang dùng.
pub fn slash(path: &str) -> char {
    if path.contains('\\') { '\\' } else { '/' }
}

/// Đường dẫn đầy đủ của một thứ nằm trong thư mục `base`. `rel` luôn dùng dấu `/`.
pub fn join(base: &str, rel: &str) -> String {
    let sep = slash(base);
    match rel.is_empty() {
        true => base.to_owned(),
        false => format!("{}{sep}{}", base.trim_end_matches(sep), rel.replace('/', &sep.to_string())),
    }
}

/// Phần còn lại của `path` tính từ thư mục `of`, dùng dấu `/`. Windows không phân biệt chữ hoa, nên ở đây cũng vậy.
pub fn inside(path: &str, of: &str) -> Option<String> {
    let sep = slash(path);
    let of = of.trim_end_matches(sep);
    let (head, rest) = (path.get(..of.len())?, path.get(of.len()..)?);
    let rest = rest.strip_prefix(sep)?;
    (head.to_lowercase() == of.to_lowercase() && !rest.is_empty()).then(|| rest.replace(sep, "/"))
}

pub fn same_path(a: &str, b: &str) -> bool {
    let clean = |s: &str| s.trim_end_matches(['\\', '/']).to_lowercase();
    clean(a) == clean(b)
}

/// Thư mục chứa một đường dẫn tương đối. Trống là gốc.
pub fn dir_of(rel: &str) -> &str {
    rel.rsplit_once('/').map_or("", |(dir, _)| dir)
}

pub fn last_of(path: &str) -> &str {
    path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(path)
}

/// Ra ngoài một bậc, giữ dấu ngăn cuối của ổ đĩa (`D:\`).
pub fn out_of(path: &str) -> String {
    let sep = slash(path);
    let up = path.trim_end_matches(sep).rsplit_once(sep).map_or("", |(up, _)| up);
    if up.ends_with(':') || (up.is_empty() && path.starts_with(sep)) { format!("{up}{sep}") } else { up.to_owned() }
}

// ---- Project nằm trong Project

/// Project gần nhất có thư mục chứa thư mục của `id`, và đường đi từ đó vào.
pub fn parent_of(id: &str, paths: &Paths, live: &[&Project]) -> Option<(Id, String)> {
    let mine = paths.get(id)?;
    live.iter()
        .filter(|p| p.id != id)
        .filter_map(|p| Some((p.id.clone(), inside(mine, paths.get(&p.id)?)?)))
        .min_by_key(|(_, rel)| rel.len())
}

/// Các Project không nằm trong Project nào khác.
pub fn top_projects(d: &Data, paths: &Paths) -> Vec<Project> {
    let live = d.live_projects();
    live.iter().filter(|p| parent_of(&p.id, paths, &live).is_none()).map(|p| (*p).clone()).collect()
}

/// Project con của `id`, kèm đường đi từ gốc của nó.
pub fn kids_of(d: &Data, paths: &Paths, id: &str) -> Vec<(Project, String)> {
    let live = d.live_projects();
    let kid = |p: &&Project| parent_of(&p.id, paths, &live).filter(|(up, _)| up == id).map(|(_, rel)| ((*p).clone(), rel));
    live.iter().filter_map(kid).collect()
}

/// Các Project ở Main: con trước, rồi tới những Project không chứa Project nào.
pub fn main_projects(d: &Data, paths: &Paths) -> Vec<Project> {
    let live = d.live_projects();
    let ups: Vec<Option<Id>> = live.iter().map(|p| parent_of(&p.id, paths, &live).map(|(up, _)| up)).collect();
    let nested = live.iter().zip(&ups).filter(|(_, up)| up.is_some());
    let alone = live.iter().zip(&ups).filter(|(p, up)| up.is_none() && !ups.contains(&Some(p.id.clone())));
    nested.chain(alone).map(|(p, _)| (*p).clone()).collect()
}

// ---- File

/// File nằm ở đâu, để biết mở bằng cách nào.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// Trong Linked folder, đường dẫn tính từ gốc.
    Disk(String),
    /// Bản sao cất trong app: FileMark và Media.
    Copy(Id, Id),
    Board(Id),
}

/// Một file trong lưới. Board gắn với Project cũng đứng chung ở đây.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub key: String,
    pub project: Id,
    pub title: String,
    /// Đuôi file viết hoa, hoặc `BOARD`.
    pub ext: String,
    pub kind: FileKind,
    pub from: Source,
    pub size: Option<(u32, u32)>,
    pub modified: Millis,
    pub bytes: u64,
    /// Ảnh đầu tiên trên Board.
    pub face: String,
}

/// Tách "Poster cà phê.jpg" thành tên và đuôi.
pub fn split_name(name: &str) -> (&str, String) {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.contains(' ') => (stem, ext.to_uppercase()),
        _ => (name, String::new()),
    }
}

/// App tự xem được loại file nào, theo đuôi. Cùng danh sách với phần nền.
pub fn kind_of(ext: &str) -> FileKind {
    match ext {
        "PNG" | "JPG" | "JPEG" | "JFIF" | "WEBP" | "GIF" | "BMP" | "SVG" | "AVIF" | "ICO" => FileKind::Image,
        "MP4" | "M4V" | "WEBM" | "MOV" => FileKind::Video,
        "MP3" | "M4A" | "WAV" | "OGG" | "OPUS" | "FLAC" | "AAC" => FileKind::Audio,
        "PDF" => FileKind::Pdf,
        "MD" | "MARKDOWN" | "TXT" => FileKind::Text,
        _ => FileKind::Other,
    }
}

pub fn is_note(ext: &str) -> bool {
    matches!(ext, "MD" | "MARKDOWN")
}

/// Có nên cho xem mấy dòng đầu ngay trên thẻ không. Mã nguồn hay bảng số thì chỉ hiện icon.
pub fn has_preview(ext: &str) -> bool {
    is_note(ext) || ext == "TXT"
}

impl Item {
    pub fn disk(project: &str, f: &FileInfo) -> Item {
        let (stem, ext) = split_name(&f.name);
        Item {
            key: f.path.clone(),
            project: project.to_owned(),
            title: stem.to_owned(),
            ext: if ext.is_empty() { "FILE".into() } else { ext },
            kind: f.kind,
            from: Source::Disk(f.path.clone()),
            size: f.size,
            modified: f.modified,
            bytes: f.bytes,
            face: String::new(),
        }
    }

    pub fn path(&self) -> Option<&str> {
        match &self.from {
            Source::Disk(path) => Some(path),
            _ => None,
        }
    }

    /// Xem được ngay trong app.
    pub fn in_app(&self) -> bool {
        self.kind != FileKind::Other
    }
}

/// Các file nằm ngay trong một chỗ, mới sửa trước.
pub fn items_in(d: &Data, tree: Option<&Tree>, place: &Place) -> Vec<Item> {
    let mut all: Vec<Item> = tree.into_iter().flat_map(|t| &t.files).filter(|f| dir_of(&f.path) == place.sub).map(|f| Item::disk(&place.project, f)).collect();
    if place.sub.is_empty() {
        all.extend(copies(d, tree, &place.project));
        all.extend(boards(d, &place.project));
    }
    all.sort_by_key(|i| std::cmp::Reverse(i.modified));
    all
}

/// Bản sao cất trong app, trừ những file đang thấy được ngay trong Linked folder.
fn copies(d: &Data, tree: Option<&Tree>, project: &str) -> Vec<Item> {
    let on_disk = |path: &str| tree.is_some_and(|t| t.files.iter().any(|f| f.path == path));
    let marks = d.file_marks.values().filter(|m| m.project == project && !on_disk(&m.path));
    marks
        .filter_map(|m| {
            let media = m.media.clone()?;
            let (stem, ext) = split_name(last_of(&m.path));
            let kind = kind_of(&ext);
            let bytes = d.media.get(&media).map_or(0, |x| x.bytes);
            Some(Item {
                key: format!("mark:{}", m.id),
                project: project.to_owned(),
                title: stem.to_owned(),
                ext: if ext.is_empty() { "FILE".into() } else { ext },
                kind,
                from: Source::Copy(m.id.clone(), media),
                size: None,
                modified: m.created.unwrap_or_default(),
                bytes,
                face: String::new(),
            })
        })
        .collect()
}

/// Các board gắn với một Project, theo tên.
pub fn boards(d: &Data, project: &str) -> Vec<Item> {
    let mine = d.boards.values().filter(|b| b.trashed.is_none() && b.project.as_deref() == Some(project));
    let mut all: Vec<Item> = mine.map(|b| {
        let pic = d.items_of(&b.id).into_iter().find(|i| i.kind == blitz_core::ItemKind::Image && (i.media.is_some() || i.file.is_some() || !i.look.is_empty()));
        let face = pic.map(|i| match (&i.media, &i.file) {
            (Some(id), _) => format!("media:{id}"),
            (_, Some((project, path))) => format!("file:{project}/{path}"),
            _ => i.look.clone(),
        });
        Item {
            key: format!("board:{}", b.id),
            project: project.to_owned(),
            title: if b.name.trim().is_empty() { t!("Board mới").into() } else { b.name.clone() },
            ext: "BOARD".into(),
            kind: FileKind::Other,
            from: Source::Board(b.id.clone()),
            size: pic.map(|i| (i.w as u32, i.h as u32)),
            modified: b.touched_at.or(b.created).unwrap_or_default(),
            bytes: 0,
            face: face.unwrap_or_default(),
        }
    })
    .collect();
    all.sort_by_key(|i| fmt::fold(&i.title));
    all
}

/// Các file người dùng đã ghim của một Project, theo tên. File nằm sâu trong thư mục con cũng có.
pub fn pinned(d: &Data, tree: Option<&Tree>, project: &str) -> Vec<Item> {
    let pins: Vec<&str> = d.file_marks.values().filter(|m| m.project == project && m.pinned).map(|m| m.path.as_str()).collect();
    let mut all: Vec<Item> = tree.into_iter().flat_map(|t| &t.files).filter(|f| pins.contains(&f.path.as_str())).map(|f| Item::disk(project, f)).collect();
    all.sort_by_key(|i| fmt::fold(&i.title));
    all
}

/// Thư mục con ngay trong một chỗ, trừ những thư mục đã là Project riêng.
pub fn dirs_in(tree: &Tree, sub: &str, kids: &[(Project, String)]) -> Vec<DirInfo> {
    let own = |path: &str| kids.iter().any(|(_, rel)| rel.to_lowercase() == path.to_lowercase());
    let mut all: Vec<DirInfo> = tree.dirs.iter().filter(|d| dir_of(&d.path) == sub && !own(&d.path)).cloned().collect();
    all.sort_by_key(|d| blitz_core::fmt::fold(&d.name));
    all
}

/// Các thư mục ngay trong một chỗ, cả Project con lẫn thư mục con, kèm tên. Đứng theo thứ tự người dùng đã xếp.
pub fn nooks(d: &Data, paths: &Paths, tree: Option<&Tree>, at: &Place) -> Vec<(Place, String)> {
    let kids = kids_of(d, paths, &at.project);
    let own = kids.iter().filter(|(_, rel)| dir_of(rel) == at.sub).map(|(p, _)| (Place::root(p.id.clone()), p.name.clone()));
    let dirs = tree.map(|t| dirs_in(t, &at.sub, &kids)).unwrap_or_default();
    let dirs = dirs.into_iter().map(|x| (Place { project: at.project.clone(), sub: x.path }, x.name));
    let mut all: Vec<_> = own.chain(dirs).collect();
    if let Some(p) = d.projects.get(&at.project) {
        all.sort_by_key(|(x, _)| seat(&p.rows, x.key()));
    }
    all
}

/// Chỗ chứa một thư mục. `None` là Project đứng ngay ở dock.
pub fn up_of(d: &Data, paths: &Paths, at: &Place) -> Option<Place> {
    if !at.sub.is_empty() {
        return Some(Place { project: at.project.clone(), sub: dir_of(&at.sub).to_owned() });
    }
    let (project, rel) = parent_of(&at.project, paths, &d.live_projects())?;
    Some(Place { project, sub: dir_of(&rel).to_owned() })
}

/// Số file trong một thư mục con, kể cả các thư mục bên trong nó.
pub fn count_in(tree: &Tree, sub: &str) -> usize {
    if sub.is_empty() {
        return tree.files.len();
    }
    tree.files.iter().filter(|f| f.path.strip_prefix(sub).is_some_and(|rest| rest.starts_with('/'))).count()
}

// ---- Chữ

/// "hôm qua", "12/12", "tháng 6", "tháng 6/2025".
pub fn ago(day: Day, today: Day) -> String {
    let (name, year) = (blitz_core::lang::mid(fmt::month_name(day.month())), day.year());
    match days_between(day, today) {
        i64::MIN..=0 => t!("hôm nay").into(),
        1 => t!("hôm qua").into(),
        2 => t!("hôm kia").into(),
        _ if day.year() != today.year() => t!("{name}/{year}", name, year),
        _ if day.month() == today.month() => format!("{}/{}", day.day(), day.month()),
        _ => name,
    }
}

/// "12/2026", cho Result.
pub fn month_of(day: Day, today: Day) -> String {
    if day == today { t!("hôm nay").into() } else { format!("{}/{}", day.month(), day.year()) }
}

/// "6 thư mục", "12 file, sửa hôm qua", "2 thư mục, 12 file, sửa hôm qua".
pub fn dir_note(d: &DirInfo, day: Day, today: Day) -> String {
    let dirs = t!("{} thư mục", d.dirs);
    let files = t!("{} file, sửa {}", d.files, ago(day, today));
    match (d.dirs, d.files) {
        (0, _) => files,
        (_, 0) => dirs,
        _ => format!("{dirs}, {files}"),
    }
}

/// Gọi loại file bằng từ người dùng hay nói.
fn word(f: &FileInfo) -> String {
    match f.kind {
        FileKind::Image => t!("ảnh").into(),
        FileKind::Video => "video".into(),
        FileKind::Audio => t!("ghi âm").into(),
        _ if is_note(&f.ext) => t!("ghi chú").into(),
        _ if f.ext == "FIG" => "file Figma".into(),
        _ if f.ext.is_empty() => t!("file khác").into(),
        _ => f.ext.clone(),
    }
}

/// "12 file: 5 ảnh, 2 PDF, 1 ghi âm", loại gặp trước đứng trước. Quá năm loại thì gộp phần còn lại.
pub fn summary(files: &[FileInfo]) -> String {
    const MOST: usize = 5;
    let mut sums: Vec<(String, usize)> = Vec::new();
    for f in files {
        let w = word(f);
        match sums.iter_mut().find(|(k, _)| *k == w) {
            Some((_, n)) => *n += 1,
            None => sums.push((w, 1)),
        }
    }
    let rest: usize = sums.iter().skip(MOST).map(|(_, n)| n).sum();
    let mut parts: Vec<String> = sums.iter().take(MOST).map(|(k, n)| format!("{n} {k}")).collect();
    if rest > 0 {
        parts.push(t!("{rest} loại khác", rest));
    }
    match parts.is_empty() {
        true => t!("Chưa có file nào").into(),
        false => format!("{} file: {}", files.len(), parts.join(", ")),
    }
}

/// "Bỏ qua target và .git vì máy tự sinh ra."
pub fn skipped(names: &[String]) -> String {
    let mut names: Vec<&str> = names.iter().map(|n| last_of(n)).collect();
    names.dedup();
    match names.as_slice() {
        [] => String::new(),
        [one] => t!("Bỏ qua {one} vì máy tự sinh ra.", one),
        [head @ .., last] => t!("Bỏ qua {} và {last} vì máy tự sinh ra.", head.join(", "), last),
    }
}

/// Phần mềm sẽ mở loại file này. Điện thoại để máy hỏi nên không đoán tên.
pub fn app_of(ext: &str, phone: bool) -> &'static str {
    match ext {
        "BOARD" => t!("màn Board"),
        _ if phone => t!("app khác"),
        "FIG" => "Figma",
        "PSD" => "Photoshop",
        "AI" => "Illustrator",
        "XLSX" | "XLS" => "Excel",
        "DOCX" | "DOC" => "Word",
        "PPTX" | "PPT" => "PowerPoint",
        "BLEND" => "Blender",
        _ => t!("phần mềm gốc"),
    }
}

/// "1:14"
pub fn clock(secs: f64) -> String {
    let s = if secs.is_finite() { secs.max(0.0) as u64 } else { 0 };
    format!("{}:{:02}", s / 60, s % 60)
}

/// Dòng "Đã làm gì" điền sẵn khi khép một Project: vài việc nặng nhất, và làm từ khi nào tới khi nào.
/// `work` xếp mới nhất trước.
pub fn did_text(work: &[Completion], today: Day) -> String {
    const MOST: usize = 5;
    let (Some(last), Some(first)) = (work.first(), work.last()) else { return String::new() };
    let mut big: Vec<&Completion> = work.iter().collect();
    big.sort_by_key(|c| std::cmp::Reverse(c.effort));
    // Việc lặp lại mỗi tuần thì chỉ kể tên một lần.
    let mut names: Vec<&str> = vec![];
    for c in big {
        if !names.contains(&c.title.as_str()) {
            names.push(&c.title);
        }
    }
    let rest = if names.len() > MOST { t!(" và {} việc khác", names.len() - MOST) } else { String::new() };
    let names = names.into_iter().take(MOST).collect::<Vec<_>>().join(", ");
    let days = if first.day == last.day {
        t!("Ngày {}", fmt::date(last.day, today))
    } else {
        t!("Từ {} tới {}", fmt::date(first.day, today), fmt::date(last.day, today))
    };
    format!("{names}{rest}\n{days}")
}

/// Một việc lớn hoặc Result cũ, để Main nhắc lại.
#[derive(Clone, Debug, PartialEq)]
pub struct Old {
    pub text: String,
    /// "3 tháng trước"
    pub when: String,
}

/// Ba ngày mới có một ngày nhắc, mỗi lần một chuyện khác. Chỉ lấy chuyện đã qua hai tháng.
pub fn old_work(d: &Data, today: Day) -> Option<Old> {
    const EVERY: usize = 3;
    const OLD: i64 = 60;
    let day = today.num_days_from_ce() as usize;
    if !day.is_multiple_of(EVERY) {
        return None;
    }
    let told = d.outcomes.values().filter(|o| o.trashed.is_none()).filter_map(|o| Some((o.day?, o.text.clone())));
    let known = |id: &str| d.outcomes.values().any(|o| o.trashed.is_none() && o.completion.as_deref() == Some(id));
    let big = d.completions.values().filter(|c| !c.sample && c.effort.is_big() && !known(&c.id)).map(|c| (c.day, c.title.clone()));
    let mut all: Vec<(Day, String)> = told.chain(big).filter(|(at, _)| days_between(*at, today) >= OLD).collect();
    all.sort();
    let (at, text) = all.get(day / EVERY % all.len().max(1))?.clone();
    let months = days_between(at, today) / 30;
    let when = if months >= 12 { t!("{} năm trước", months / 12) } else { t!("{months} tháng trước", months) };
    Some(Old { text, when })
}

// ---- Lưới Pinterest

/// Chiều cao một thẻ ghi chú rộng `w`, đoán từ chữ. Chỉ để chia cột cho đều, không cần đúng tuyệt đối.
pub fn note_height(md: &str, w: f64) -> f64 {
    let len = |l: &str| l.encode_utf16().count() as f64;
    let first = md.split("\n#").next().unwrap_or_default();
    let lines = first.split('\n').filter(|l| !l.trim().is_empty() && !l.starts_with("![")).take(6);
    lines.fold(30.0, |sum, l| {
        let row = match l.starts_with('#') {
            true if len(l) > 26.0 => 44.0,
            true => 22.0,
            false => (len(l) * 7.6 / (w - 50.0)).ceil() * 20.0,
        };
        sum + row + 7.0
    })
}

/// Xếp lần lượt từng thẻ vào cột đang thấp nhất. Cột phải thấp hơn hẳn mới đổi, để hàng đầu đi từ trái sang.
pub fn columns(heights: &[f64], n: usize, gap: f64) -> Vec<Vec<usize>> {
    let mut cols: Vec<(f64, Vec<usize>)> = vec![(0.0, vec![]); n.max(1)];
    for (i, h) in heights.iter().enumerate() {
        let low = (1..cols.len()).fold(0, |a, b| if cols[b].0 < cols[a].0 - 1.0 { b } else { a });
        cols[low].0 += h + gap;
        cols[low].1.push(i);
    }
    cols.into_iter().map(|c| c.1).collect()
}

/// Id của dấu gắn lên một file hay thư mục con, giống nhau ở mọi máy.
pub fn mark_id(project: &str, path: &str) -> Id {
    format!("f-{project}-{}", blitz_core::id::derived(&[path]))
}

// ---- Icon, màu và thứ tự của thư mục

/// Icon và màu của một Project hay một thư mục con. Thư mục chưa chọn màu thì theo màu của Project.
pub fn dress_of(d: &Data, at: &Place) -> (String, Hue) {
    let Some(p) = d.projects.get(&at.project) else { return (or_folder("").into(), Hue::Yellow) };
    if at.sub.is_empty() {
        return (p.icon().into(), p.hue);
    }
    let mark = d.file_marks.get(&mark_id(&p.id, &at.sub));
    (or_folder(mark.map_or("", |m| m.icon.as_str())).into(), mark.and_then(|m| m.hue).unwrap_or(p.hue))
}

/// Bản ghi cần lưu để chỗ này mang icon hoặc màu mới. Thư mục trên máy không bị đụng tới.
pub fn dressed(d: &Data, at: &Place, icon: Option<String>, hue: Option<Hue>) -> Option<Record> {
    let p = d.projects.get(&at.project)?.clone();
    if at.sub.is_empty() {
        return Some(Project { icon: icon.unwrap_or(p.icon), hue: hue.unwrap_or(p.hue), ..p }.into());
    }
    let id = mark_id(&p.id, &at.sub);
    let m = d.file_marks.get(&id).cloned().unwrap_or(FileMark { id, project: p.id, path: at.sub.clone(), ..FileMark::default() });
    Some(FileMark { icon: icon.unwrap_or(m.icon), hue: hue.or(m.hue), ..m }.into())
}

/// Đứng thứ mấy theo [`Project::rows`]. Thứ chưa được xếp thì đứng sau.
pub fn seat(rows: &[String], key: &str) -> usize {
    rows.iter().position(|k| k == key).unwrap_or(usize::MAX)
}

/// Ghi thứ tự mới của vài dòng vào [`Project::rows`]. Dòng ở tầng khác giữ nguyên chỗ của nó.
pub fn woven(rows: &[String], now: Vec<String>) -> Vec<String> {
    let mine: std::collections::BTreeSet<String> = now.iter().cloned().collect();
    let mut next = now.into_iter();
    let mut all: Vec<String> = rows.iter().filter_map(|k| if mine.contains(k) { next.next() } else { Some(k.clone()) }).collect();
    all.extend(next);
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::Effort;

    #[test]
    fn a_subfolder_follows_its_project_until_it_is_dressed() {
        let mut d = Data::default();
        d.put(Project { id: "a".into(), created: Some(1), name: "a".into(), hue: Hue::Coral, ..Project::default() }.into());
        let at = Place { project: "a".into(), sub: "ảnh/bìa".into() };
        assert_eq!(dress_of(&d, &at), ("folder".into(), Hue::Coral));

        d.put(dressed(&d, &at, Some("star".into()), None).unwrap());
        assert_eq!(dress_of(&d, &at), ("star".into(), Hue::Coral));
        d.put(dressed(&d, &at, None, Some(Hue::Mint)).unwrap());
        assert_eq!(dress_of(&d, &at), ("star".into(), Hue::Mint));
        assert_eq!(dress_of(&d, &Place::root("a")), ("folder".into(), Hue::Coral));

        d.put(dressed(&d, &Place::root("a"), Some("rocket".into()), Some(Hue::Sky)).unwrap());
        assert_eq!(dress_of(&d, &Place::root("a")), ("rocket".into(), Hue::Sky));
    }

    #[test]
    fn sorting_one_level_leaves_the_others_alone() {
        let list = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(woven(&list("a x b y"), list("b a")), list("b x a y"));
        assert_eq!(woven(&list("x a"), list("c a b")), list("x c a b"));
        assert_eq!(woven(&[], list("a b")), list("a b"));
        assert_eq!((seat(&list("a b"), "b"), seat(&[], "b")), (1, usize::MAX));
    }

    fn project(id: &str, order: f64) -> Project {
        Project { id: id.into(), created: Some(1), name: id.into(), order, ..Project::default() }
    }

    fn some(rows: &[(&str, &str)]) -> (Data, Paths) {
        let mut d = Data::default();
        let mut paths = Paths::new();
        for (i, (id, path)) in rows.iter().enumerate() {
            d.put(project(id, i as f64).into());
            paths.insert((*id).into(), (*path).into());
        }
        (d, paths)
    }

    fn file(path: &str, ext: &str) -> FileInfo {
        FileInfo { path: path.into(), name: last_of(path).into(), ext: ext.into(), kind: kind_of(ext), bytes: 1, modified: 1, size: None }
    }

    #[test]
    fn a_project_inside_another_folder_belongs_to_the_nearest_one() {
        let (d, paths) = some(&[("a", r"D:\Behance"), ("b", r"d:\behance\App"), ("c", r"D:\Behance\App\v2"), ("x", r"D:\Behance 2")]);
        let live = d.live_projects();
        assert_eq!(parent_of("b", &paths, &live), Some(("a".into(), "App".into())));
        assert_eq!(parent_of("c", &paths, &live), Some(("b".into(), "v2".into())));
        assert_eq!(parent_of("x", &paths, &live), None);
        let names = |all: Vec<Project>| all.into_iter().map(|p| p.id).collect::<Vec<_>>();
        assert_eq!(names(top_projects(&d, &paths)), ["a", "x"]);
        assert_eq!(names(main_projects(&d, &paths)), ["b", "c", "x"]);
    }

    #[test]
    fn a_folder_that_is_its_own_project_is_not_listed_twice() {
        let (d, paths) = some(&[("a", r"D:\Behance"), ("b", r"D:\Behance\App")]);
        let dir = |path: &str| DirInfo { path: path.into(), name: last_of(path).into(), modified: 0, deep: false, dirs: 0, files: 1 };
        let tree = Tree { dirs: vec![dir("app"), dir("Gốm"), dir("Gốm/Ảnh")], files: vec![file("Gốm/Ảnh/a.png", "PNG"), file("Gốm 2/b.png", "PNG")], ..Tree::default() };
        let left: Vec<String> = dirs_in(&tree, "", &kids_of(&d, &paths, "a")).into_iter().map(|d| d.path).collect();
        assert_eq!(left, ["Gốm"]);
        assert_eq!(count_in(&tree, "Gốm"), 1);
        assert_eq!(count_in(&tree, ""), 2);
    }

    #[test]
    fn the_dock_knows_the_boards_and_pinned_files_of_a_project() {
        let (mut d, _) = some(&[("a", r"D:\Quán"), ("b", r"D:\Khác")]);
        for (id, name, project, trashed) in [("1", "Thực đơn", "a", None), ("2", "Bảng màu", "a", None), ("3", "", "a", None), ("4", "Đã xóa", "a", Some(5)), ("5", "Của b", "b", None)] {
            d.put(blitz_core::Board { id: id.into(), created: Some(1), name: name.into(), project: Some(project.into()), trashed, ..Default::default() }.into());
        }
        let names = |all: Vec<Item>| all.into_iter().map(|i| i.title).collect::<Vec<_>>();
        assert_eq!(names(boards(&d, "a")), ["Bảng màu", "Board mới", "Thực đơn"]);

        for (path, pinned) in [("menu.pdf", true), ("ảnh/bìa.png", true), ("index.md", false), ("đã mất.md", true)] {
            d.put(FileMark { id: mark_id("a", path), created: Some(1), project: "a".into(), path: path.into(), pinned, ..FileMark::default() }.into());
        }
        let tree = Tree { files: vec![file("index.md", "MD"), file("menu.pdf", "PDF"), file("ảnh/bìa.png", "PNG")], ..Tree::default() };
        assert_eq!(names(pinned(&d, Some(&tree), "a")), ["bìa", "menu"]);
        assert!(pinned(&d, Some(&tree), "b").is_empty() && pinned(&d, None, "a").is_empty());
    }

    #[test]
    fn paths_keep_the_slash_of_their_machine() {
        assert_eq!(join(r"D:\Ảnh", "Tết/a.png"), r"D:\Ảnh\Tết\a.png");
        assert_eq!(join(r"D:\", "a"), r"D:\a");
        assert_eq!(join("/home/an", "a/b"), "/home/an/a/b");
        assert_eq!(out_of(r"D:\Dự án\Quán"), r"D:\Dự án");
        assert_eq!(out_of(r"D:\Dự án"), r"D:\");
        assert_eq!(out_of("/home"), "/");
        assert!(same_path(r"D:\Vlog\", r"d:\vlog"));
    }

    #[test]
    fn dates_get_vaguer_as_they_get_older() {
        let d = |s: &str| s.parse::<Day>().unwrap();
        let today = d("2026-12-24");
        for (day, text) in [("2026-12-24", "hôm nay"), ("2026-12-23", "hôm qua"), ("2026-12-22", "hôm kia"), ("2026-12-02", "2/12"), ("2026-06-30", "tháng 6"), ("2025-06-30", "tháng 6/2025")] {
            assert_eq!(ago(d(day), today), text);
        }
    }

    #[test]
    fn a_summary_counts_kinds_in_the_order_they_appear() {
        let files = [file("a.jpg", "JPG"), file("b.pdf", "PDF"), file("c.png", "PNG"), file("d.md", "MD")];
        assert_eq!(summary(&files), "4 file: 2 ảnh, 1 PDF, 1 ghi chú");
        assert_eq!(summary(&[]), "Chưa có file nào");
        assert_eq!(skipped(&["target".into(), "web/node_modules".into(), ".git".into()]), "Bỏ qua target, node_modules và .git vì máy tự sinh ra.");
    }

    #[test]
    fn cards_fill_the_shortest_column() {
        assert_eq!(columns(&[100.0, 50.0, 50.0, 10.0], 2, 0.0), [vec![0, 3], vec![1, 2]]);
        assert_eq!(columns(&[1.0], 0, 0.0), [vec![0]]);
    }

    fn done(id: &str, title: &str, day: &str, effort: Effort) -> Completion {
        Completion { id: id.into(), title: title.into(), day: day.parse().unwrap(), effort, ..Completion::default() }
    }

    #[test]
    fn a_closing_story_names_the_biggest_work_once() {
        let today: Day = "2026-12-24".parse().unwrap();
        let work = [
            done("3", "Gửi báo giá", "2026-12-19", Effort::Quarter),
            done("2", "Vẽ luồng", "2026-11-02", Effort::FullDay),
            done("1", "Gửi báo giá", "2026-10-01", Effort::Quarter),
        ];
        assert_eq!(did_text(&work, today), "Vẽ luồng, Gửi báo giá\nTừ 1/10 tới 19/12");
        assert_eq!(did_text(&work[..1], today), "Gửi báo giá\nNgày 19/12");
        assert_eq!(did_text(&[], today), "");
        let many: Vec<_> = (0..7).map(|i| done(&i.to_string(), &format!("việc {i}"), "2026-12-01", Effort::Hour)).collect();
        assert!(did_text(&many, today).starts_with("việc 0, việc 1, việc 2, việc 3, việc 4 và 2 việc khác\n"));
    }

    #[test]
    fn only_big_work_older_than_two_months_is_told_again() {
        let mut d = Data::default();
        d.put(done("small", "Trả lời thư", "2026-01-05", Effort::Hour).into());
        d.put(done("new", "Dựng trang", "2026-12-01", Effort::FullDay).into());
        let start: Day = "2026-12-22".parse().unwrap();
        let days: Vec<Day> = start.iter_days().take(3).collect();
        assert!(days.iter().all(|t| old_work(&d, *t).is_none()));
        d.put(done("old", "Bộ nhận diện", "2026-09-01", Effort::FullDay).into());
        let told: Vec<Old> = days.iter().filter_map(|t| old_work(&d, *t)).collect();
        assert_eq!(told, [Old { text: "Bộ nhận diện".into(), when: "3 tháng trước".into() }]);
    }
}
