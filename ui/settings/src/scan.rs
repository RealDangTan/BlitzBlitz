//! Quét mã QR bằng camera, ngay trong app. Không gọi app camera của máy: máy ít RAM thì Android tắt luôn BlitzBlitz trong lúc
//! app camera chạy. Chỉ có trong code, chưa có trên bản vẽ.

use crate::prelude::*;
use rqrr::PreparedImage;
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlVideoElement, MediaStream, MediaStreamConstraints, MediaStreamTrack};

/// Hình đưa vào bộ đọc là một hình vuông cạnh chừng này px. Mã ghép máy chỉ có 37 ô mỗi cạnh nên vậy là đủ nét, mà máy yếu
/// vẫn đọc kịp.
const SIDE: u32 = 480;
/// Chừng này lại xem hình một lần.
const EACH: Duration = Duration::from_millis(200);

/// Chữ trong mã QR trên một hình vuông RGBA, nếu thấy mã.
fn read(pixels: &[u8], side: usize) -> Option<String> {
    let light = |x: usize, y: usize| {
        let at = (y * side + x) * 4;
        let [r, g, b] = [0, 1, 2].map(|i| u32::from(pixels[at + i]));
        ((r * 299 + g * 587 + b * 114) / 1000) as u8
    };
    let mut image = PreparedImage::prepare_from_greyscale(side, side, light);
    let grids = image.detect_grids();
    grids.iter().find_map(|grid| Some(grid.decode().ok()?.1))
}

/// Tấm canvas ẩn để lấy từng hình ra khỏi camera.
struct Eye(CanvasRenderingContext2d);

impl Eye {
    fn new() -> Option<Eye> {
        let canvas: HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
        canvas.set_width(SIDE);
        canvas.set_height(SIDE);
        // Hình nào cũng được đọc lại ngay, nên đừng để nó trên card màn hình.
        let how = js_sys::Object::new();
        js_sys::Reflect::set(&how, &"willReadFrequently".into(), &true.into()).ok()?;
        Some(Eye(canvas.get_context_with_context_options("2d", &how).ok()??.dyn_into().ok()?))
    }

    /// Đọc đúng hình vuông ở giữa, là phần người dùng đang thấy trong khung.
    fn look(&self, video: &HtmlVideoElement) -> Option<String> {
        let (w, h) = (f64::from(video.video_width()), f64::from(video.video_height()));
        let cut = w.min(h);
        if cut <= 0.0 {
            return None;
        }
        let (x, y, side) = ((w - cut) / 2.0, (h - cut) / 2.0, f64::from(SIDE));
        self.0.draw_image_with_html_video_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(video, x, y, cut, cut, 0.0, 0.0, side, side).ok()?;
        read(&self.0.get_image_data(0.0, 0.0, side, side).ok()?.data(), SIDE as usize)
    }
}

/// Mở camera sau, ở cỡ hình nhỏ cho nhẹ máy. Lần đầu thì máy hỏi quyền.
async fn open() -> Result<MediaStream, JsValue> {
    let video = r#"{"facingMode":"environment","width":{"ideal":640},"height":{"ideal":480}}"#;
    let want = MediaStreamConstraints::new();
    want.set_video(&js_sys::JSON::parse(video)?);
    let opening = window().navigator().media_devices()?.get_user_media_with_constraints(&want)?;
    Ok(JsFuture::from(opening).await?.unchecked_into())
}

fn hush(stream: &MediaStream) {
    stream.get_tracks().iter().for_each(|t| t.unchecked_into::<MediaStreamTrack>().stop());
}

fn why(e: &JsValue) -> &'static str {
    match js_sys::Reflect::get(e, &"name".into()).ok().and_then(|n| n.as_string()).as_deref() {
        Some("NotAllowedError" | "SecurityError") => t!("App chưa được dùng camera. Bạn cho phép camera trong cài đặt của máy rồi quét lại, hoặc dán mã bằng chữ nhé."),
        Some("NotFoundError" | "OverconstrainedError") => t!("Không thấy camera nào trên máy. Bạn dán mã bằng chữ nhé."),
        Some("NotReadableError" | "AbortError") => t!("App khác đang giữ camera. Bạn tắt app đó rồi quét lại nhé."),
        _ => t!("Không mở được camera. Bạn quét lại, hoặc dán mã bằng chữ nhé."),
    }
}

/// Khung quét. Camera tắt khi khung biến mất.
#[component]
pub(crate) fn Scanner(
    /// Chữ trong mã vừa đọc được.
    #[prop(into)]
    on_found: On<String>,
    /// Cần đóng khung, kèm lý do nếu camera không mở được.
    #[prop(into)]
    on_close: On<String>,
) -> impl IntoView {
    let video = NodeRef::<html::Video>::new();
    let live = RwSignal::new(false);
    let camera = StoredValue::new_local(None::<MediaStream>);
    spawn_local(async move {
        let opened = open().await;
        // Người dùng có thể đã đóng khung trong lúc máy còn hỏi quyền.
        let here = video.try_get_untracked().flatten();
        match (opened, here) {
            (Ok(stream), Some(video)) => {
                video.set_src_object(Some(&stream));
                let _ = video.play();
                camera.set_value(Some(stream));
            }
            (Ok(stream), None) => hush(&stream),
            (Err(e), Some(_)) => on_close.call(why(&e).into()),
            (Err(_), None) => {}
        }
    });
    let eye = Eye::new();
    let look = move || {
        let seen = video.try_get_untracked().flatten().zip(eye.as_ref()).and_then(|(video, eye)| eye.look(&video));
        if let Some(text) = seen {
            on_found.call(text);
        }
    };
    if let Ok(beat) = set_interval_with_handle(look, EACH) {
        on_cleanup(move || beat.clear());
    }
    on_cleanup(move || {
        camera.try_update_value(|c| {
            if let Some(stream) = c.take() {
                hush(&stream);
            }
        });
    });
    // Rời app thì trả camera lại cho máy. Hộp hỏi quyền của Android cũng che app, nên chỉ tính từ lúc đã có hình.
    let left = window_event_listener_untyped("visibilitychange", move |_| {
        if document().hidden() && live.try_get_untracked() == Some(true) {
            on_close.call(String::new());
        }
    });
    on_cleanup(move || left.remove());
    back_closes(move |()| on_close.call(String::new()));
    let say = calc(move || if live.get() { t!("Đưa mã QR trên máy kia vào khung, app tự nhận.") } else { t!("Đang mở camera") }.to_owned());
    view! {
        <div style="position: relative; box-sizing: border-box; width: 100%; max-width: 340px; aspect-ratio: 1; margin: 14px auto 0; overflow: hidden; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 22px; background: #000000">
            <video node_ref=video prop:muted=true autoplay playsinline aria-hidden="true" on:playing=move |_| live.set(true) style="display: block; width: 100%; height: 100%; object-fit: cover" />
            <span aria-hidden="true" style="position: absolute; inset: 13%; border: 4px solid #ffffff; border-radius: 20px" />
        </div>
        <p aria-live="polite" style="margin: 12px 4px 0; min-height: 21px; font: 700 15px/1.4 Nunito, sans-serif; color: var(--ink-2); text-align: center; text-wrap: pretty">
            <span>{txt!(say)}</span>
        </p>
        <div style="margin-top: 12px; display: flex; justify-content: center">
            <Button label=t!("Dán mã bằng chữ") kind="soft" icon="keyboard" on_press=On::from(move |_| on_close.call(String::new())) />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qrcode::{Color, QrCode};

    /// Mã đậm trên nền sáng, mỗi ô 8 px, nằm giữa hình.
    fn shot(text: &str) -> Vec<u8> {
        let code = QrCode::new(text).unwrap();
        let (wide, cells) = (code.width(), code.to_colors());
        let side = SIDE as usize;
        let edge = (side - wide * 8) / 2;
        let cell = |x: usize, y: usize| Some(((x.checked_sub(edge)?) / 8, (y.checked_sub(edge)?) / 8)).filter(|(x, y)| *x < wide && *y < wide);
        let dark = |x: usize, y: usize| cell(x, y).is_some_and(|(x, y)| cells[y * wide + x] == Color::Dark);
        (0..side * side).flat_map(|i| if dark(i % side, i / side) { [40, 30, 60, 255] } else { [230, 235, 225, 255] }).collect()
    }

    #[test]
    fn a_pairing_code_is_read_from_the_camera() {
        let text = "BLITZBLITZ.TEN-BAN.WORKERS.DEV/0123-4567-89AB-CDEF-GHJK-MNPQ-RSTV-WXYZ-0123-4567-89AB-CDEF-GHJK-MNPQ";
        assert_eq!(read(&shot(text), SIDE as usize).as_deref(), Some(text));
    }

    #[test]
    fn a_picture_without_a_code_gives_nothing() {
        assert_eq!(read(&vec![200; (SIDE * SIDE * 4) as usize], SIDE as usize), None);
    }
}
