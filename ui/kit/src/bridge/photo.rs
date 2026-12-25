//! Chuẩn bị ảnh trước khi gửi cho phần nền.
//!
//! Phần nền đọc được PNG, JPEG, WebP, GIF và BMP. Loại khác mà trình duyệt đọc được, như SVG và AVIF, thì vẽ lại ở đây.
//! Trên Android mọi byte phải đi qua một chuỗi JSON, nên ảnh nặng cũng được thu nhỏ trước khi gửi.

use blitz_core::t;
use super::{broken, is_android};
use blitz_core::wire::Oops;
use js_sys::{Array, Function, Promise, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, CanvasRenderingContext2d, FileReader, HtmlCanvasElement, HtmlImageElement, Url};

/// Cạnh dài nhất của ảnh cất trong app, như ở phần nền (ADR 0003).
const SIDE: f64 = 2_560.0;
/// Hình vẽ bằng nét thì phóng to bao nhiêu cũng nét, nên được vẽ lớn chừng này.
const DRAWN: f64 = 1_600.0;
/// Avatar hiện to nhất cũng chỉ vài trăm điểm ảnh.
const PORTRAIT: f64 = 1_024.0;
/// Ảnh nhẹ hơn mức này thì Android gửi nguyên bản.
const LIGHT: f64 = 1_500_000.0;
/// File không phải ảnh thì phần nền chỉ cất tới đây. Hỏi trước khi đọc, kẻo một đoạn phim vài GB làm hết bộ nhớ.
const MOST_FILE: f64 = 8_000_000.0;
const MOST_PHOTO: f64 = 200_000_000.0;

/// Loại ảnh, viết như `image/png`. Trống là không phải ảnh.
///
/// Nội dung nói trước, rồi mới tới loại mà máy báo và đuôi file: điện thoại hay đưa ảnh không có đuôi, còn Windows
/// không biết HEIC và AVIF là gì.
pub async fn kind(file: &Blob, name: &str) -> String {
    let head = match file.slice_with_f64_and_f64(0.0, 16.0) {
        Ok(head) => bytes(&head).await.unwrap_or_default(),
        Err(_) => vec![],
    };
    kind_of(&head, &file.type_(), name)
}

fn kind_of(head: &[u8], told: &str, name: &str) -> String {
    let seen = match head {
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [0xff, 0xd8, 0xff, ..] => "image/jpeg",
        [b'G', b'I', b'F', b'8', ..] => "image/gif",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        [_, _, _, _, b'f', b't', b'y', b'p', b'a', b'v', b'i', b'f' | b's', ..] => "image/avif",
        [_, _, _, _, b'f', b't', b'y', b'p', b'h', b'e', b'i' | b'v', _, ..] => "image/heic",
        [b'I', b'I', 42, 0, ..] | [b'M', b'M', 0, 42, ..] => "image/tiff",
        _ => "",
    };
    if !seen.is_empty() {
        return seen.into();
    }
    if told.starts_with("image/") {
        return told.into();
    }
    match name.rsplit_once('.').map(|(_, ext)| ext.trim().to_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg" | "jfif") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("bmp") => "image/bmp",
        Some("svg") => "image/svg+xml",
        Some("avif") => "image/avif",
        Some("ico") => "image/x-icon",
        Some("heic" | "heif") => "image/heic",
        Some("tif" | "tiff") => "image/tiff",
        Some("jxl") => "image/jxl",
        _ => "",
    }
    .into()
}

/// Các byte để gửi cho phần nền: nguyên bản khi phần nền tự đọc được, không thì là bản vừa vẽ lại.
pub async fn ready(file: &Blob, name: &str) -> Result<Vec<u8>, Oops> {
    let kind = kind(file, name).await;
    let size = file.size();
    if kind.is_empty() && size > MOST_FILE {
        return Err(Oops(t!("File này nặng {} MB. App chỉ cất được file tới 8 MB.", (size / 1e6).ceil())));
    }
    if size > MOST_PHOTO {
        return Err(Oops(t!("Ảnh này quá lớn để mở trong app.").into()));
    }
    let known = matches!(kind.as_str(), "" | "image/png" | "image/jpeg" | "image/webp" | "image/gif" | "image/bmp");
    if !known {
        let new = redraw(file, &kind, SIDE).await.ok_or_else(|| unread(&kind))?;
        return bytes(&new).await;
    }
    // Vẽ lại thì ảnh GIF hết động, nên GIF luôn đi nguyên bản.
    if is_android() && size > LIGHT && !matches!(kind.as_str(), "" | "image/gif")
        && let Some(small) = redraw(file, &kind, SIDE).await
    {
        return bytes(&small).await;
    }
    bytes(file).await
}

/// Ảnh làm Avatar, thu nhỏ và viết thành địa chỉ `data:` để hiện ngay khi chưa cất.
pub async fn portrait(file: &Blob, name: &str) -> Result<String, Oops> {
    let kind = kind(file, name).await;
    if kind.is_empty() {
        return Err(Oops(t!("Ở đây chỉ nhận ảnh.").into()));
    }
    let small = redraw(file, &kind, PORTRAIT).await.ok_or_else(|| unread(&kind))?;
    // Ảnh GIF nhỏ thì giữ bản gốc cho nó còn động.
    let moves = kind == "image/gif" && file.size() < LIGHT;
    data_url(if moves { file } else { &small }).await
}

fn unread(kind: &str) -> Oops {
    Oops(match kind {
        "image/heic" | "image/heif" => t!("App chưa đọc được ảnh HEIC. Bạn đổi nó sang JPG rồi thêm lại nhé.").into(),
        _ => t!("App chưa đọc được loại ảnh này, hoặc file ảnh đã hỏng.").into(),
    })
}

/// Nội dung viết thành `data:<loại>;base64,...`. Trình duyệt tự đổi nên nhanh hơn đổi bằng Rust.
pub async fn data_url(file: &Blob) -> Result<String, Oops> {
    let reader = FileReader::new().map_err(broken)?;
    wait(|ok, no| {
        reader.set_onload(Some(ok));
        reader.set_onerror(Some(no));
        let _ = reader.read_as_data_url(file);
    })
    .await
    .map_err(broken)?;
    reader.result().ok().and_then(|v| v.as_string()).ok_or_else(|| broken("FileReader"))
}

/// Gói các byte lại thành một file có loại `kind`.
pub fn blob(bytes: &[u8], kind: &str) -> Result<Blob, Oops> {
    let how = BlobPropertyBag::new();
    how.set_type(kind);
    Blob::new_with_u8_array_sequence_and_options(&Array::of1(&Uint8Array::from(bytes)), &how).map_err(broken)
}

async fn bytes(file: &Blob) -> Result<Vec<u8>, Oops> {
    Ok(Uint8Array::new(&JsFuture::from(file.array_buffer()).await.map_err(broken)?).to_vec())
}

async fn wait(start: impl FnOnce(&Function, &Function)) -> Result<JsValue, JsValue> {
    let mut start = Some(start);
    let mut begin = |ok: Function, no: Function| {
        if let Some(start) = start.take() {
            start(&ok, &no);
        }
    };
    JsFuture::from(Promise::new(&mut begin)).await
}

/// Vẽ lại ảnh bằng trình duyệt: đúng chiều, vừa cỡ, và ở một loại mà phần nền đọc được. `None` là không đọc nổi.
async fn redraw(file: &Blob, kind: &str, side: f64) -> Option<Blob> {
    let how = BlobPropertyBag::new();
    // SVG chỉ được nhận khi có ghi rõ loại.
    how.set_type(kind);
    let typed = Blob::new_with_blob_sequence_and_options(&Array::of1(file), &how).ok()?;
    let url = Url::create_object_url_with_blob(&typed).ok()?;
    let new = draw(&url, kind, side).await;
    let _ = Url::revoke_object_url(&url);
    new
}

async fn draw(url: &str, kind: &str, side: f64) -> Option<Blob> {
    let photo = HtmlImageElement::new().ok()?;
    photo.set_src(url);
    JsFuture::from(photo.decode()).await.ok()?;
    let (w, h) = fit(photo.natural_width() as f64, photo.natural_height() as f64, kind == "image/svg+xml", side)?;
    let canvas: HtmlCanvasElement = web_sys::window()?.document()?.create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(w as u32);
    canvas.set_height(h as u32);
    let pen: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    let _ = Reflect::set(&pen, &"imageSmoothingQuality".into(), &"high".into());
    pen.draw_image_with_html_image_element_and_dw_and_dh(&photo, 0.0, 0.0, w, h).ok()?;
    // Ảnh chụp không có nền trong. Loại khác có thể có, nên giữ ở loại chứa được nền trong.
    let to = match kind {
        "image/jpeg" | "image/bmp" | "image/heic" => "image/jpeg",
        "image/svg+xml" | "image/x-icon" => "image/png",
        _ => "image/webp",
    };
    let got = wait(|ok, no| {
        if canvas.to_blob_with_type_and_encoder_options(ok, to, &0.9.into()).is_err() {
            let _ = no.call0(&JsValue::NULL);
        }
    });
    got.await.ok()?.dyn_into().ok()
}

/// Cỡ mới của ảnh: cạnh dài không quá `side`, và chỉ hình vẽ bằng nét mới được phóng to.
fn fit(w: f64, h: f64, drawn: bool, side: f64) -> Option<(f64, f64)> {
    let long = w.max(h);
    if w < 1.0 || h < 1.0 {
        return None;
    }
    let k = if drawn { (DRAWN / long).max(1.0) } else { 1.0 }.min(side / long);
    Some(((w * k).round().max(1.0), (h * k).round().max(1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_content_names_the_kind_before_the_file_does() {
        assert_eq!(kind_of(b"\xff\xd8\xff\xe0\0\x10JFIF", "", "1000012345"), "image/jpeg");
        assert_eq!(kind_of(b"RIFF\x10\0\0\0WEBPVP8 ", "image/jpeg", "a.jpg"), "image/webp");
        assert_eq!(kind_of(b"\0\0\0\x1cftypavif\0\0\0\0", "", "a.avif"), "image/avif");
        assert_eq!(kind_of(b"\0\0\0\x18ftypheic\0\0\0\0", "", "IMG_1.HEIC"), "image/heic");
        assert_eq!(kind_of(b"\0\0\0\x18ftypmif1\0\0\0\0", "", "IMG_1.heif"), "image/heic");
        assert_eq!(kind_of(b"<svg xmlns=", "image/svg+xml", "a"), "image/svg+xml");
        assert_eq!(kind_of(b"\0\0\0\x20ftypisom\0\0\0\0", "video/mp4", "a.mp4"), "");
        assert_eq!(kind_of(b"%PDF-1.7", "application/pdf", "gia.pdf"), "");
        assert_eq!(kind_of(b"", "", "README"), "");
    }

    #[test]
    fn only_drawings_grow() {
        assert_eq!(fit(4032.0, 3024.0, false, SIDE), Some((2560.0, 1920.0)));
        assert_eq!(fit(800.0, 600.0, false, SIDE), Some((800.0, 600.0)));
        assert_eq!(fit(24.0, 12.0, true, SIDE), Some((1600.0, 800.0)));
        assert_eq!(fit(5000.0, 10.0, true, SIDE), Some((2560.0, 5.0)));
        assert_eq!(fit(0.0, 10.0, false, SIDE), None);
    }
}
