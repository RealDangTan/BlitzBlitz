//! Ảnh và file cho thẻ `<img>`, `<video>`, `<audio>`, `<iframe>`:
//!
//! - `media/<id>`: ảnh cất trong app
//! - `file/<project>/<đường dẫn>`: file gốc trong Linked folder
//! - `thumb/<project>/<đường dẫn>`: ảnh nhỏ của file đó
//!
//! Video và nhạc được đọc từng khúc (Range), nên file vài GB cũng không chiếm bộ nhớ.

use blitz_core::t;
use crate::Shell;
use blitz_core::wire::Oops;
use std::borrow::Cow;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use tauri::http::{Request, Response, StatusCode, header};

type Body = Cow<'static, [u8]>;

/// Mỗi lần trả tối đa chừng này khi trình duyệt hỏi từng khúc.
const PIECE: u64 = 4_000_000;
/// Không hỏi từng khúc thì chỉ trả trọn những file nhỏ hơn mức này.
const WHOLE: u64 = 200_000_000;
const THUMB: u32 = 480;

pub fn serve(shell: &Shell, request: &Request<Vec<u8>>) -> Response<Body> {
    let range = request.headers().get(header::RANGE).and_then(|v| v.to_str().ok());
    find(shell, request.uri().path())
        .and_then(|(file, forever)| send(&file, range, forever).map_err(|e| Oops(e.to_string())))
        .unwrap_or_else(|e| plain(StatusCode::NOT_FOUND, e.0))
}

/// File cần trả, và nó có bao giờ đổi không.
fn find(shell: &Shell, path: &str) -> Result<(PathBuf, bool), Oops> {
    let gone = || Oops(t!("Không có file này.").into());
    let parts: Vec<String> = path
        .trim_start_matches('/')
        .split('/')
        .map(|p| percent_encoding::percent_decode_str(p).decode_utf8().map(Cow::into_owned))
        .collect::<Result<_, _>>()
        .map_err(|_| gone())?;
    match parts.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["media", id] => Ok((shell.home().store.media_path(id).ok_or_else(gone)?, true)),
        [kind @ ("file" | "thumb"), project, rest @ ..] if !rest.is_empty() => {
            let root = shell.home().root(project)?;
            let file = blitz_files::resolve(&root, &rest.join("/"))?;
            if *kind == "thumb" {
                return match blitz_files::thumb(&shell.places.cache.join("thumbs"), &file, THUMB) {
                    Ok(small) => Ok((small, false)),
                    // Loại này chỉ trình duyệt đọc được, và file thường nhỏ sẵn: đưa luôn bản gốc.
                    Err(blitz_files::Error::BadImage) if only_browser(&file) => Ok((file, false)),
                    Err(e) => Err(e.into()),
                };
            }
            Ok((file, false))
        }
        _ => Err(gone()),
    }
}

fn send(path: &Path, range: Option<&str>, forever: bool) -> std::io::Result<Response<Body>> {
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    let (mime, active) = mime(path);
    let mut out = Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::CACHE_CONTROL, if forever { "public, max-age=31536000, immutable" } else { "no-cache" });
    if active {
        // File của người dùng có thể chứa mã. Xem được, nhưng không chạy được gì.
        out = out.header(
            header::CONTENT_SECURITY_POLICY,
            "sandbox; default-src 'none'; img-src 'self' data:; style-src 'unsafe-inline'; font-src data:",
        );
    }
    let asked = match range.map(|r| parse_range(r, size)) {
        Some(None) => {
            return Ok(out
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{size}"))
                .body(Body::default())
                .expect("header cố định"));
        }
        Some(Some(r)) => Some(r),
        None if size > WHOLE => Some((0, PIECE.min(size) - 1)),
        None => None,
    };
    let (start, end) = asked.unwrap_or((0, size.saturating_sub(1)));
    let len = if size == 0 { 0 } else { end - start + 1 };
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::with_capacity(len as usize);
    file.take(len).read_to_end(&mut bytes)?;
    if asked.is_some() {
        out = out.status(StatusCode::PARTIAL_CONTENT).header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{size}"));
    }
    Ok(out.header(header::CONTENT_LENGTH, bytes.len()).body(bytes.into()).expect("header cố định"))
}

fn plain(status: StatusCode, text: String) -> Response<Body> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(text.into_bytes().into())
        .expect("header cố định")
}

/// `bytes=a-b`, `bytes=a-` hoặc `bytes=-n`. Trả về byte đầu và byte cuối.
fn parse_range(range: &str, size: u64) -> Option<(u64, u64)> {
    let first = range.strip_prefix("bytes=")?.split(',').next()?;
    let (from, to) = first.trim().split_once('-')?;
    let last = size.checked_sub(1)?;
    let (start, end) = match (from.parse::<u64>(), to.parse::<u64>()) {
        (Ok(a), Ok(b)) => (a, b.min(last)),
        (Ok(a), Err(_)) => (a, last),
        (Err(_), Ok(n)) if n > 0 => (size.saturating_sub(n), last),
        _ => return None,
    };
    (start <= end).then(|| (start, end.min(start + PIECE - 1)))
}

fn only_browser(file: &Path) -> bool {
    matches!(mime(file).0, "image/svg+xml" | "image/avif" | "image/x-icon")
}

/// Loại nội dung, và nó có thể chứa mã chạy được không.
fn mime(path: &Path) -> (&'static str, bool) {
    let ext = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "svg" => return ("image/svg+xml", true),
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" | "aac" => "audio/mp4",
        "ogg" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        "pdf" => "application/pdf",
        "txt" | "md" | "csv" | "log" | "json" | "html" | "htm" | "xml" | "js" | "css" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    };
    (mime, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_stay_inside_the_file() {
        assert_eq!(parse_range("bytes=0-", 100), Some((0, 99)));
        assert_eq!(parse_range("bytes=10-19", 100), Some((10, 19)));
        assert_eq!(parse_range("bytes=90-500", 100), Some((90, 99)));
        assert_eq!(parse_range("bytes=-5", 100), Some((95, 99)));
        assert_eq!(parse_range("bytes=-500", 100), Some((0, 99)));
        assert_eq!(parse_range("bytes=0-", 3 * PIECE), Some((0, PIECE - 1)));
        for bad in ["bytes=100-", "bytes=9-2", "bytes=-0", "bytes=a-b", "chars=0-1"] {
            assert_eq!(parse_range(bad, 100), None, "{bad}");
        }
        assert_eq!(parse_range("bytes=0-", 0), None);
    }

    #[test]
    fn a_page_from_a_users_folder_is_only_text() {
        assert_eq!(mime(Path::new("a.HTML")).0, "text/plain; charset=utf-8");
        assert!(mime(Path::new("a.svg")).1);
        assert!(only_browser(Path::new("a.SVG")) && !only_browser(Path::new("a.png")));
    }

    #[test]
    fn a_piece_of_a_video_comes_back_alone() {
        let path = std::env::temp_dir().join(format!("blitz-khuc-{}.mp4", std::process::id()));
        std::fs::write(&path, b"0123456789").unwrap();
        let got = send(&path, Some("bytes=2-4"), false).unwrap();
        assert_eq!((got.status(), got.body().as_ref()), (StatusCode::PARTIAL_CONTENT, &b"234"[..]));
        assert_eq!(got.headers()[header::CONTENT_RANGE], "bytes 2-4/10");
        let all = send(&path, None, true).unwrap();
        assert_eq!((all.status(), all.body().len()), (StatusCode::OK, 10));
        std::fs::remove_file(&path).unwrap();
    }
}
