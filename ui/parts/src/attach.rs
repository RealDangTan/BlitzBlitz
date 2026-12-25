//! Ảnh, file, board và link gắn vào mô tả của một Task.

use crate::prelude::*;
use blitz_core::wire::Oops;
use wasm_bindgen::prelude::*;
use web_sys::{File, FileList, HtmlInputElement};

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Attach {
    pub label: String,
    /// `JPG`, `PDF`, `BOARD`, `LINK`...
    pub kind: String,
    /// `media:<id>`, `board:<id>`, `file:<id project>/<đường dẫn>` hoặc một địa chỉ web.
    #[serde(alias = "art", alias = "url")]
    pub src: String,
}

impl Attach {
    pub fn is_image(&self) -> bool {
        matches!(self.kind.as_str(), "JPG" | "JPEG" | "PNG" | "WEBP" | "GIF" | "SVG" | "BMP" | "AVIF" | "ICO" | "HEIC" | "HEIF" | "TIFF" | "JXL")
    }

    /// Đoạn phim mà trình duyệt hiện được khung hình đầu.
    pub fn is_video(&self) -> bool {
        matches!(self.kind.as_str(), "MP4" | "M4V" | "MOV" | "WEBM")
    }

    /// Dòng Markdown của nó.
    pub fn line(&self) -> String {
        // Các dấu này làm hỏng dòng Markdown nếu nằm trong tên.
        let label = self.label.replace(['[', ']', '|', '\n'], " ");
        let label = label.trim();
        if self.is_image() {
            format!("![{label}]({})", self.src)
        } else if self.kind == "LINK" {
            format!("[{label}]({})", self.src)
        } else if self.src.is_empty() {
            format!("[[{label}|{}]]", self.kind)
        } else {
            format!("[[{label}|{}|{}]]", self.kind, self.src)
        }
    }

    /// Một địa chỉ web người dùng vừa dán. Thiếu `https://` thì thêm vào.
    pub fn link(address: &str) -> Option<Attach> {
        let a = address.trim();
        if a.is_empty() || a.contains(char::is_whitespace) {
            return None;
        }
        let bare = a.strip_prefix("https://").or_else(|| a.strip_prefix("http://"));
        let src = if bare.is_some() { a.to_owned() } else { format!("https://{a}") };
        Some(Attach { label: bare.unwrap_or(a).into(), kind: "LINK".into(), src: src.replace(')', "%29") })
    }

    /// Một file vừa cất vào app với id `media`. `mime` là loại ảnh, trống khi không phải ảnh.
    pub fn kept(name: &str, mime: &str, media: &str) -> Attach {
        let (stem, ext) = name.rsplit_once('.').filter(|(stem, _)| !stem.is_empty()).unwrap_or((name, ""));
        let kind = match mime.strip_prefix("image/") {
            Some("jpeg") => "JPG".to_owned(),
            Some("x-icon" | "vnd.microsoft.icon") => "ICO".into(),
            Some(m) => m.split('+').next().unwrap_or(m).to_uppercase(),
            None if ext.is_empty() => "FILE".into(),
            None => ext.to_uppercase(),
        };
        // Ảnh chụp màn hình dán vào luôn mang tên này, không nói lên gì.
        let label = if stem.is_empty() || name == "image.png" { t!("Ảnh vừa dán") } else { stem };
        Attach { label: label.into(), kind, src: format!("media:{media}") }
    }
}

/// Kết quả của một lần cất file.
#[derive(Default)]
pub struct Kept {
    pub all: Vec<Attach>,
    /// Câu cần nói với người dùng khi có file không cất được.
    pub trouble: Option<String>,
}

/// Mô tả `note` với các món này viết tiếp vào cuối, mỗi món một dòng.
pub fn with_lines(note: &str, all: &[Attach]) -> String {
    let old = Some(note).filter(|n| !n.is_empty()).map(str::to_owned);
    old.into_iter().chain(all.iter().map(Attach::line)).collect::<Vec<_>>().join("\n")
}

/// Gọi tên những thứ vừa thêm: "ảnh", "3 ảnh", hay "3 file" khi có nhiều loại. Mỗi `kind` như của [`Attach`].
pub fn name_all(kinds: &[&str]) -> String {
    let name = |kind: &&str| {
        let a = Attach { kind: (*kind).to_owned(), ..Attach::default() };
        match () {
            _ if a.is_video() => "video",
            _ if a.is_image() => t!("ảnh"),
            _ => "file",
        }
    };
    let first = kinds.first().map_or("file", name);
    let one = if kinds.iter().all(|k| name(k) == first) { first } else { "file" };
    if kinds.len() > 1 { format!("{} {one}", kinds.len()) } else { one.into() }
}

/// Cất các file rồi gắn vào một trang mô tả. Trang còn mở (`open`) thì `put` chèn vào chỗ con trỏ. Đã đóng thì ghi thẳng
/// bằng thao tác mà `late` trả về, kèm tên của nơi nhận: ảnh từ điện thoại mất vài giây, người dùng không phải đứng đợi.
pub fn clip(
    app: App,
    files: Vec<File>,
    open: impl Fn() -> bool + 'static,
    put: impl FnOnce(Vec<Attach>) + 'static,
    late: impl FnOnce(&Data, &[Attach]) -> Option<(Action, String)> + 'static,
) {
    spawn_local(async move {
        let Kept { all, trouble } = keep_files(app, files).await;
        if all.is_empty() || open() {
            put(all);
            if let Some(why) = trouble {
                app.say(why);
            }
            return;
        }
        let Some((action, name)) = app.peek(|d| late(d, &all)) else { return };
        let what = name_all(&all.iter().map(|a| a.kind.as_str()).collect::<Vec<_>>());
        let said = trouble.unwrap_or_else(|| t!("Đã thêm {what} vào “{name}”", what, name));
        app.send_undoable(action, move |_| said);
    });
}

/// Như [`clip`], cho mô tả của một việc.
pub fn clip_to_task(app: App, task: Id, files: Vec<File>, open: impl Fn() -> bool + 'static, put: On<Vec<Attach>>) {
    clip(app, files, open, move |all| put.call(all), move |d, all| {
        let t = d.tasks.get(&task)?;
        Some((Action::Edit { ids: vec![t.id.clone()], edits: vec![Edit::Note(with_lines(&t.note, all))] }, t.title.clone()))
    });
}

/// Cất các file người dùng vừa dán, kéo vào hoặc chọn. File gốc không bị đụng tới. Một file hỏng thì các file kia vẫn
/// được cất.
pub async fn keep_files(app: App, files: Vec<File>) -> Kept {
    keep(app, files, false).await
}

/// Như [`keep_files`], cho nơi chỉ nhận ảnh.
pub async fn keep_photos(app: App, files: Vec<File>) -> Kept {
    keep(app, files, true).await
}

async fn keep(app: App, files: Vec<File>, photos: bool) -> Kept {
    let (mut all, mut lost) = (vec![], vec![]);
    let busy = t!(BUSY);
    for (i, f) in files.iter().enumerate() {
        // Ảnh từ điện thoại mất một hai giây. Không nói gì thì người dùng tưởng bấm chưa ăn và chọn lại.
        let nth = if files.len() > 1 { format!(" {}/{}", i + 1, files.len()) } else { String::new() };
        let slow = set_timeout_with_handle(move || app.say(t!("{busy}{nth}, bạn chờ chút nhé", busy, nth)), SLOW).ok();
        let (name, kind) = (f.name(), bridge::photo::kind(f, &f.name()).await);
        let got = if photos && kind.is_empty() { Err(Oops(t!("Ở đây chỉ nhận ảnh.").into())) } else { api::media_add(f, &name).await };
        if let Some(slow) = slow {
            slow.clear();
        }
        match got {
            Ok(id) => all.push(Attach::kept(&name, &kind, &id)),
            Err(e) => lost.push((name, e.0)),
        }
    }
    if app.said.with_untracked(|s| s.as_ref().is_some_and(|s| s.text.starts_with(busy))) {
        app.said.set(None);
    }
    Kept { trouble: trouble(&lost, files.len()), all }
}

/// Nói về các file không cất được, mỗi cái là tên và lý do. Khác lý do thì kể tên, vì một câu không nói hết được.
fn trouble(lost: &[(String, String)], count: usize) -> Option<String> {
    let (_, why) = lost.first()?;
    let same = lost.iter().all(|(_, w)| w == why);
    let mut names = lost.iter().take(3).map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(", ");
    if lost.len() > 3 {
        names += &t!(" và {} file nữa", lost.len() - 3);
    }
    let what = if same { why.clone() } else { t!("Chưa đọc được {names}.", names) };
    let done = count - lost.len();
    Some(if done > 0 { t!("Đã thêm {done} trong {count} file. {what}", done, count, what) } else { what })
}

const BUSY: &str = vi!("Đang thêm");
const SLOW: std::time::Duration = std::time::Duration::from_millis(700);

/// Mở một file đã cất trong app bằng app mặc định của máy.
pub fn open_kept(app: App, media: &str) {
    let id = media.to_owned();
    spawn_local(async move {
        if let Err(e) = api::open_media(&id).await {
            app.say(e.0);
        }
    });
}

/// Các file trong một lần dán, thả hay chọn.
pub fn files_in(list: Option<FileList>) -> Vec<File> {
    list.map(|l| (0..l.length()).filter_map(|i| l.item(i)).collect()).unwrap_or_default()
}

/// Các file trong một lần dán. Word và Excel gửi kèm ảnh chụp của đoạn chữ, nên có chữ thì để chữ được dán như thường.
pub fn pasted(e: &ev::ClipboardEvent) -> Vec<File> {
    e.clipboard_data().filter(|d| !d.types().includes(&"text/plain".into(), 0)).map(|d| files_in(d.files())).unwrap_or_default()
}

/// Mở hộp chọn file của máy.
///
/// `then` là hàm trần, không phải [`On`]: tấm vừa bấm thường khép lại trong lúc người dùng còn đang chọn, và `On` tạo
/// trong tấm đó sẽ mất theo nó.
pub fn browse(images: bool, then: impl FnOnce(Vec<File>) + 'static) {
    let Ok(input) = document().create_element("input").map(|e| e.unchecked_into::<HtmlInputElement>()) else { return };
    input.set_type("file");
    input.set_multiple(true);
    if images {
        input.set_accept("image/*");
    }
    let from = input.clone();
    let chosen = Closure::once_into_js(move || {
        let files = files_in(from.files());
        if !files.is_empty() {
            then(files);
        }
    });
    let _ = input.add_event_listener_with_callback("change", chosen.unchecked_ref());
    input.click();
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::note::{LineKind, parse_line};

    #[test]
    fn names_cannot_break_their_line() {
        let a = Attach { label: "Bản [cũ] | v2".into(), kind: "PDF".into(), src: "media:m1".into() };
        let line = parse_line(&a.line());
        assert_eq!(line.kind, LineKind::File { label: "PDF".into(), target: "media:m1".into() });
        assert_eq!(line.body, "Bản  cũ    v2");
        let pic = Attach { kind: "PNG".into(), ..a };
        assert_eq!(parse_line(&pic.line()).kind, LineKind::Image { src: "media:m1".into() });
    }

    #[test]
    fn links_get_a_scheme_and_a_short_name() {
        let a = Attach::link(" figma.com/file ").unwrap();
        assert_eq!(a.line(), "[figma.com/file](https://figma.com/file)");
        assert_eq!(Attach::link("https://a.vn").unwrap().line(), "[a.vn](https://a.vn)");
        assert_eq!(Attach::link("  "), None);
        assert_eq!(Attach::link("không phải link"), None);
    }

    #[test]
    fn late_files_go_under_the_note() {
        let pic = Attach { label: "Bàn cũ".into(), kind: "JPG".into(), src: "media:m1".into() };
        assert_eq!(with_lines("", std::slice::from_ref(&pic)), "![Bàn cũ](media:m1)");
        assert_eq!(with_lines("Đo lại", &[pic.clone(), pic]), "Đo lại\n![Bàn cũ](media:m1)\n![Bàn cũ](media:m1)");
    }

    #[test]
    fn names_what_was_added() {
        assert_eq!(name_all(&["JPG"]), "ảnh");
        assert_eq!(name_all(&["JPG", "PNG"]), "2 ảnh");
        assert_eq!(name_all(&["MP4"]), "video");
        assert_eq!(name_all(&["JPG", "PDF", "MP4"]), "3 file");
    }

    #[test]
    fn says_what_could_not_be_kept() {
        let lost = |all: &[(&str, &str)]| all.iter().map(|(n, w)| ((*n).to_owned(), (*w).to_owned())).collect::<Vec<_>>();
        assert_eq!(trouble(&[], 2), None);
        assert_eq!(trouble(&lost(&[("a.heic", "Vì HEIC.")]), 1).unwrap(), "Vì HEIC.");
        assert_eq!(trouble(&lost(&[("a.heic", "Vì HEIC.")]), 3).unwrap(), "Đã thêm 2 trong 3 file. Vì HEIC.");
        let four = lost(&[("a", "x"), ("b", "y"), ("c", "x"), ("d", "x")]);
        assert_eq!(trouble(&four, 4).unwrap(), "Chưa đọc được a, b, c và 1 file nữa.");
    }

    #[test]
    fn kept_files_are_named_after_the_original() {
        let a = Attach::kept("Báo giá v2.pdf", "application/pdf", "m1");
        assert_eq!((a.label.as_str(), a.kind.as_str()), ("Báo giá v2", "PDF"));
        assert_eq!(Attach::kept("image.png", "image/png", "m2").line(), "![Ảnh vừa dán](media:m2)");
        assert!(Attach::kept("anh.JPG", "image/jpeg", "m3").is_image());
        assert_eq!(Attach::kept("README", "", "m4").kind, "FILE");
        assert_eq!(Attach::kept("1000012345", "image/jpeg", "m5").kind, "JPG");
        assert!(Attach::kept("logo.ico", "image/x-icon", "m6").is_image());
        assert!(Attach::kept("quay.mov", "", "m7").is_video());
    }
}
