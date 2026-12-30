//! Từ các trang đã đọc tới file: nhúng ảnh và phông vào SVG, rồi nhờ trình duyệt chụp SVG đó ra PNG, hoặc ra JPEG cho PDF.

use super::ink::{Color, n, paint};
use super::pdf::{self, Leaf};
use super::plan::{Format, scale};
use super::trace::{Page, SLOT, Shot};
use crate::geo::Rect;
use blitz_core::t;
use blitz_core::wire::Oops;
use js_sys::{Promise, Uint8Array};
use kit::bridge::photo;
use leptos::prelude::{document, window};
use std::collections::BTreeSet;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement, Response, Url};

/// Một file đã xong.
pub struct Made {
    pub file: Blob,
    /// Ảnh to gấp mấy lần cỡ thật. Dưới 1 là board lớn quá nên phải thu nhỏ.
    pub scale: f64,
    /// Bao nhiêu ảnh không đọc được, nên để trống trong file.
    pub lost: usize,
}

/// Thay cho ảnh không đọc được: một điểm trong suốt.
const EMPTY: &str = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";

/// Đợi trang vẽ xong những gì vừa đổi, và phông chữ đã mở hết.
pub async fn settled() {
    pause(60).await;
    if let Ok(ready) = document().fonts().ready() {
        let _ = JsFuture::from(ready).await;
    }
}

/// `area` là số điểm ảnh nhiều nhất của một trang. `back` là màu nền, trống là trong suốt. Mỗi trang đi kèm khung của nó trên board. Chỉ PDF mới có nhiều trang.
pub async fn make(kind: Format, pages: Vec<(Page, Rect)>, back: Option<Color>, area: f64) -> Result<Made, Oops> {
    let fonts = fonts(&pages).await;
    let (mut lost, mut least, mut leaves) = (0, f64::MAX, vec![]);
    for (page, r) in &pages {
        let (svg, missing) = sheet(page, r, back.as_ref(), &fonts).await;
        lost += missing;
        if kind == Format::Svg {
            return Ok(Made { file: photo::blob(svg.as_bytes(), "image/svg+xml")?, scale: 1.0, lost });
        }
        let mime = if kind == Format::Pdf { "image/jpeg" } else { "image/png" };
        let (file, canvas, k) = snap(&svg, r.w, r.h, area, mime).await.ok_or_else(too_big)?;
        if kind == Format::Png {
            return Ok(Made { file, scale: k, lost });
        }
        least = least.min(k);
        leaves.push(Leaf { jpeg: bytes(&file).await.ok_or_else(too_big)?, pixels: (canvas.width(), canvas.height()), w: r.w, h: r.h });
    }
    Ok(Made { file: photo::blob(&pdf::write(&leaves), "application/pdf")?, scale: least, lost })
}

fn too_big() -> Oops {
    Oops(t!("Máy không dựng nổi ảnh này, có thể vì board quá lớn. Bạn thử xuất từng khung nhé.").into())
}

/// Một trang thành file SVG hoàn chỉnh, và số ảnh không đọc được.
async fn sheet(page: &Page, r: &Rect, back: Option<&Color>, fonts: &str) -> (String, usize) {
    // Chữ và số thứ tự của ảnh nằm xen kẽ, cách nhau bằng dấu giữ chỗ.
    let mut parts = page.body.split(SLOT);
    let (mut body, mut lost) = (parts.next().unwrap_or_default().to_owned(), 0);
    while let (Some(no), Some(rest)) = (parts.next(), parts.next()) {
        let data = match no.parse().ok().and_then(|no: usize| page.shots.get(no)) {
            Some(shot) => shoot(shot).await,
            None => None,
        };
        lost += usize::from(data.is_none());
        body += data.as_deref().unwrap_or(EMPTY);
        body += rest;
    }
    let (w, h) = (n(r.w), n(r.h));
    let ground = back.map(|c| format!("<rect width=\"{w}\" height=\"{h}\"{}/>", paint("fill", Some(c)))).unwrap_or_default();
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\"><defs><style>{fonts}</style>{}</defs>{ground}<g transform=\"translate({} {})\">{body}</g></svg>",
        page.defs, n(-r.x), n(-r.y),
    );
    (svg, lost)
}

// ---- Ảnh trên board

/// Đọc một ảnh, thu về gấp đôi cỡ nó hiện trên board, rồi viết thành địa chỉ `data:`. Vẽ lại bằng JPEG hoặc PNG vì nhiều app
/// thiết kế không mở được WebP nằm trong SVG.
async fn shoot(shot: &Shot) -> Option<String> {
    for url in &shot.urls {
        if let Some(data) = redraw(url, shot.w, shot.h).await {
            return Some(data);
        }
    }
    None
}

async fn redraw(url: &str, w: f64, h: f64) -> Option<String> {
    let img = HtmlImageElement::new().ok()?;
    // Ảnh đến từ địa chỉ khác với trang, không xin phép trước thì trình duyệt không cho đọc lại.
    img.set_cross_origin(Some("anonymous"));
    img.set_src(url);
    JsFuture::from(img.decode()).await.ok()?;
    // Ảnh SVG có khi không ghi cỡ.
    let real = |side: u32, shown: f64| if side == 0 { shown * 2.0 } else { f64::from(side) };
    let (nw, nh) = (real(img.natural_width(), w), real(img.natural_height(), h));
    let k = (2.0 * w / nw).max(2.0 * h / nh).min(1.0);
    let (canvas, pen) = canvas(nw * k, nh * k)?;
    let (w, h) = (f64::from(canvas.width()), f64::from(canvas.height()));
    pen.draw_image_with_html_image_element_and_dw_and_dh(&img, 0.0, 0.0, w, h).ok()?;
    let solid = pen.get_image_data(0.0, 0.0, w, h).ok()?.data().0.iter().skip(3).step_by(4).all(|a| *a == 255);
    canvas.to_data_url_with_type_and_encoder_options(if solid { "image/jpeg" } else { "image/png" }, &0.92.into()).ok()
}

fn canvas(w: f64, h: f64) -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
    let canvas: HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(w.floor().max(1.0) as u32);
    canvas.set_height(h.floor().max(1.0) as u32);
    let pen = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    Some((canvas, pen))
}

// ---- Phông

/// Các phông mà những trang này dùng, nhúng thẳng vào file: ảnh dựng từ SVG không thấy được phông của app.
async fn fonts(pages: &[(Page, Rect)]) -> String {
    let used: BTreeSet<&(String, String)> = pages.iter().flat_map(|(p, _)| &p.fonts).collect();
    let letters: BTreeSet<char> = pages.iter().flat_map(|(p, _)| &p.letters).copied().collect();
    let Some(css) = fetched("fonts.css").await else { return String::new() };
    let Some(css) = text(&css).await else { return String::new() };
    let mut out = String::new();
    for (face, url) in faces(&css, &used, &letters) {
        if let Some(file) = fetched(url).await && let Ok(data) = photo::data_url(&file).await {
            out += &face.replace(url, &data);
        }
    }
    out
}

/// Những dòng `@font-face` cần tới, kèm địa chỉ file của từng dòng.
fn faces<'a>(css: &'a str, used: &BTreeSet<&(String, String)>, letters: &BTreeSet<char>) -> Vec<(&'a str, &'a str)> {
    struct Face<'a> {
        css: &'a str,
        url: &'a str,
        family: &'a str,
        weight: &'a str,
        ranges: Vec<(u32, u32)>,
    }
    fn between<'a>(all: &'a str, open: &str, shut: char) -> Option<&'a str> {
        all.split_once(open)?.1.split(shut).next()
    }
    let read = |from: usize| {
        let css = &css[from..=from + css[from..].find('}')?];
        let range = |part: &str| {
            let (a, b) = part.trim().strip_prefix("U+").map(|p| p.split_once('-').unwrap_or((p, p)))?;
            Some((u32::from_str_radix(a, 16).ok()?, u32::from_str_radix(b, 16).ok()?))
        };
        let ranges = between(css, "unicode-range:", '}')?.trim_end_matches(';').split(',').filter_map(range).collect();
        Some(Face { css, url: between(css, "url(", ')')?, family: between(css, "font-family:'", '\'')?, weight: between(css, "font-weight:", ';')?, ranges })
    };
    let all: Vec<Face> = css.match_indices("@font-face").filter_map(|(at, _)| read(at)).collect();
    let wanted = |f: &Face| {
        used.iter().any(|(names, weight)| {
            // Trình duyệt dùng phông đầu tiên nó có trong danh sách tên.
            let first = names.split(',').map(|n| n.trim().trim_matches(['"', '\''])).find(|n| all.iter().any(|f| f.family == *n));
            // Phông không có đúng độ đậm đó thì trình duyệt lấy cái gần nhất, nên đưa cả vào cho chắc.
            first == Some(f.family) && (f.weight == weight || !all.iter().any(|o| o.family == f.family && o.weight == weight))
        })
    };
    let has = |f: &Face| letters.iter().any(|c| f.ranges.iter().any(|(a, b)| (*a..=*b).contains(&u32::from(*c))));
    all.iter().filter(|f| wanted(f) && has(f)).map(|f| (f.css, f.url)).collect()
}

async fn fetched(url: &str) -> Option<Blob> {
    let reply: Response = JsFuture::from(window().fetch_with_str(url)).await.ok()?.dyn_into().ok()?;
    if !reply.ok() {
        return None;
    }
    JsFuture::from(reply.blob().ok()?).await.ok()?.dyn_into().ok()
}

async fn text(file: &Blob) -> Option<String> {
    String::from_utf8(bytes(file).await?).ok()
}

async fn bytes(file: &Blob) -> Option<Vec<u8>> {
    Some(Uint8Array::new(&JsFuture::from(file.array_buffer()).await.ok()?).to_vec())
}

// ---- Chụp

/// Chụp SVG ra ảnh, kèm việc ảnh to gấp mấy lần cỡ thật. Máy không đủ sức thì thử lại với ảnh nhỏ bằng nửa.
async fn snap(svg: &str, w: f64, h: f64, area: f64, mime: &str) -> Option<(Blob, HtmlCanvasElement, f64)> {
    let url = Url::create_object_url_with_blob(&photo::blob(svg.as_bytes(), "image/svg+xml").ok()?).ok()?;
    let mut got = None;
    if let Some(img) = opened(&url).await {
        let mut k = scale(w, h, area);
        for _ in 0..4 {
            got = print(&img, w * k, h * k, mime).await.map(|(file, canvas)| (file, canvas, k));
            if got.is_some() {
                break;
            }
            k /= 2.0;
        }
    }
    let _ = Url::revoke_object_url(&url);
    got
}

async fn opened(url: &str) -> Option<HtmlImageElement> {
    let img = HtmlImageElement::new().ok()?;
    img.set_src(url);
    JsFuture::from(img.decode()).await.ok()?;
    // Phông nhúng chỉ được mở khi SVG vẽ lần đầu, và lần đó có khi còn thiếu chữ. Nên vẽ nháp rồi đợi một nhịp.
    let (_, pen) = canvas(1.0, 1.0)?;
    let _ = pen.draw_image_with_html_image_element_and_dw_and_dh(&img, 0.0, 0.0, 1.0, 1.0);
    pause(120).await;
    Some(img)
}

async fn print(img: &HtmlImageElement, w: f64, h: f64, mime: &str) -> Option<(Blob, HtmlCanvasElement)> {
    let (canvas, pen) = canvas(w, h)?;
    pen.draw_image_with_html_image_element_and_dw_and_dh(img, 0.0, 0.0, f64::from(canvas.width()), f64::from(canvas.height())).ok()?;
    let shot = Promise::new(&mut |ok, no| {
        if canvas.to_blob_with_type_and_encoder_options(&ok, mime, &0.92.into()).is_err() {
            let _ = no.call0(&JsValue::NULL);
        }
    });
    // Ảnh quá sức máy thì trình duyệt trả về `null`.
    let file = JsFuture::from(shot).await.ok()?.dyn_into().ok()?;
    Some((file, canvas))
}

async fn pause(ms: i32) {
    let wait = Promise::new(&mut |ok, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&ok, ms);
    });
    let _ = JsFuture::from(wait).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSS: &str = include_str!("../../../app/assets/fonts.css");

    fn picked(family: &str, weight: &str, words: &str) -> Vec<String> {
        let one = (family.to_owned(), weight.to_owned());
        faces(CSS, &BTreeSet::from([&one]), &words.chars().collect()).into_iter().map(|(_, url)| url.to_owned()).collect()
    }

    #[test]
    fn only_the_fonts_in_use_go_into_the_file() {
        assert_eq!(picked("\"Baloo 2\", Nunito, sans-serif", "800", "abc"), ["fonts/baloo-2-latin-800-normal.woff2"]);
        let two = picked("Nunito, sans-serif", "800", "việc");
        assert!(two.len() == 2 && two.iter().all(|u| u.contains("nunito") && u.contains("800")), "{two:?}");
        // Phông chỉ có một độ đậm thì độ đậm nào cũng dùng nó.
        assert_eq!(picked("'Patrick Hand', cursive", "800", "a").len(), 1);
        assert!(picked("Consolas, monospace", "400", "a").is_empty());
    }

    #[test]
    fn a_face_is_taken_whole() {
        let one = ("Inter".to_owned(), "600".to_owned());
        let got = faces(CSS, &BTreeSet::from([&one]), &BTreeSet::from(['a']));
        assert!(got.len() == 1 && got[0].0.starts_with("@font-face{") && got[0].0.ends_with('}') && got[0].0.contains(got[0].1));
    }
}
