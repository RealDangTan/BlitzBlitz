//! Từ ToolTray.dc.html của bản vẽ.
//!
//! Khay trên điện thoại chia đều bề ngang cho các món. Không đủ chỗ thì cuộn bằng ngón tay, chữ không bị ép vào nhau.
use crate::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// Bề ngang nhỏ nhất mà ngón tay còn bấm trúng và chữ dưới hai món không chạm nhau.
const LEAST: f64 = 64.0;
/// Đệm mỗi bên khay trên điện thoại.
const SIDE: f64 = 8.0;
/// Món đang cầm nhô lên khỏi khay. Lớp cuộn cao hơn khay chừng này để không cắt mất phần nhô.
const RISE: f64 = 20.0;

/// Món kéo ra được: nhô lên khi rê chuột tới, và cao hơn nữa khi nhấn xuống.
const LIFT: &str = r#"[data-tug="true"]{cursor:grab!important}[data-tug="true"]>span:first-child{transition:transform .16s ease,translate .16s ease!important}@media(hover:hover){[data-tug="true"]:hover>span:first-child{translate:0 -7px}}[data-tug="true"]:active{cursor:grabbing!important}[data-tug="true"]:active>span:first-child{translate:0 -12px}"#;

/// Bề ngang của mỗi món khi khay điện thoại rộng `tray` có `n` món.
pub fn tool_column(tray: f64, n: usize) -> f64 {
    least(tray).max((tray - 2.0 * SIDE) / n as f64)
}

/// Bề ngang của một món khi khay phải cuộn: món ở mép luôn lộ một nửa, để biết là còn món phía sau.
fn least(tray: f64) -> f64 {
    let room = tray - SIDE;
    let whole = (room / LEAST - 0.5).floor().max(1.0);
    (room / (whole + 0.5)).max(LEAST)
}

/// Phải cuộn tới đâu để thấy trọn món nằm từ `x`, rộng `w`, và hở thêm một mẩu món bên cạnh.
fn reveal(now: f64, room: f64, x: f64, w: f64) -> f64 {
    let peek = w / 2.0;
    now.min(x - peek).max(x + w + peek - room).max(0.0)
}

#[component]
pub fn ToolTray(
    #[prop(into, default = t!("Công cụ").into())] label: Signal<String>,
    #[prop(into, default = 700.0.into())] width: Signal<f64>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Món đang cầm là món thứ mấy. Khay điện thoại tự cuộn cho thấy món đó.
    #[prop(into, optional)] held: Signal<Option<usize>>,
    /// Khay điện thoại đang cuộn bao xa. Nơi dùng giữ con số này thì khay dựng lại vẫn đứng đúng chỗ cũ.
    #[prop(default = RwSignal::new(0.0))] slide: RwSignal<f64>,
    children: Children,
) -> impl IntoView {
    let high = calc(move || if phone.get() { 84 } else { 104 });
    let pad = calc(move || if phone.get() { "0" } else { "0 16px 12px" });
    let sides = calc(move || if phone.get() { "border-left: 0; border-right: 0; position: relative;" } else { "" });
    let row = if phone.get_untracked() { sliding(width, held, slide, children()).into_any() } else { children().into_any() };
    view! {
        <div>
            <style>{LIFT}</style>
            <div role="toolbar" aria-label=at!(label) style=css!("width: {}px; height: {}px; box-sizing: border-box; padding: {}; background: var(--paper); border: 2px solid var(--line); border-bottom: 0; {} border-radius: 26px 26px 0 0; box-shadow: 0 -6px 0 rgba(35, 40, 74, .05); display: flex; align-items: flex-end; justify-content: space-between", width, high, pad, sides)>
                {row}
            </div>
        </div>
    }
}

/// Lớp cuộn của khay điện thoại. Chính nó không nhận ngón tay, chỉ các món bên trong nhận, nên phần cao hơn khay không
/// che mất mặt vẽ. Chỉ cuộn ngang: kéo dọc vẫn tới tay nơi dùng, để kéo một món ra mặt vẽ.
fn sliding(width: Signal<f64>, held: Signal<Option<usize>>, slide: RwSignal<f64>, items: impl IntoView) -> impl IntoView {
    let layer = NodeRef::<html::Div>::new();
    // Còn món khuất ở bên trái, bên phải.
    let more = RwSignal::new((false, false));
    // Chuyển màn nhanh thì khay bị gỡ trước khi khung hình sau kịp chạy.
    let gone = move || more.is_disposed() || slide.is_disposed();
    let read = move |el: &HtmlElement| {
        let (now, most) = (el.scroll_left(), el.scroll_width() - el.client_width());
        slide.set(now.into());
        more.set((now > 2, now < most - 2));
    };
    Effect::new(move |built: Option<bool>| {
        let (Some(el), at) = (layer.get(), held.get()) else { return false };
        width.track();
        let built = built.unwrap_or(false);
        // Khay chỉ đo được khi đã nằm trong trang.
        request_animation_frame(move || {
            if gone() {
                return;
            }
            let el: &HtmlElement = &el;
            if !built {
                el.set_scroll_left(slide.get_untracked() as i32);
            }
            if let Some(item) = at.and_then(|i| nth(el, i)) {
                let _ = el.style().set_property("scroll-behavior", if built { "smooth" } else { "auto" });
                let [now, room, x, w] = [el.scroll_left(), el.client_width(), item.offset_left(), item.offset_width()].map(f64::from);
                el.set_scroll_left(reveal(now, room, x, w) as i32);
            }
            read(el);
        });
        true
    });
    let on_scroll = move |_| {
        if let Some(el) = layer.try_get_untracked().flatten().filter(|_| !gone()) {
            read(&el);
        }
    };
    let look = move || {
        let (left, right) = more.get();
        let edge = |on: bool| if on { 26 } else { 0 };
        let fade = format!("linear-gradient(90deg, transparent, #000 {}px, #000 calc(100% - {}px), transparent)", edge(left), edge(right));
        let mask = if left || right { format!("; -webkit-mask-image: {fade}; mask-image: {fade}") } else { String::new() };
        format!("position: absolute; inset: -{RISE}px 0 0; --least: {}px; box-sizing: border-box; padding: 0 {SIDE}px 8px; display: flex; align-items: flex-end; overflow-x: auto; overflow-y: hidden; overscroll-behavior: contain; touch-action: pan-x; scrollbar-width: none; pointer-events: none{mask}", least(width.get()))
    };
    view! {
        <style>".tool-row::-webkit-scrollbar{display:none}.tool-row>*{flex:1 1 0;min-width:var(--least);pointer-events:auto}"</style>
        <div class="tool-row" node_ref=layer on:scroll=on_scroll style=look>
            {items}
        </div>
    }
}

fn nth(layer: &HtmlElement, i: usize) -> Option<HtmlElement> {
    layer.query_selector_all(":scope > *").ok()?.item(i as u32)?.dyn_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_share_the_tray_when_there_is_room() {
        assert_eq!(tool_column(360.0, 4), 86.0);
        assert_eq!(tool_column(412.0, 4), 99.0);
        assert_eq!(tool_column(800.0, 7), 112.0);
    }

    #[test]
    fn a_crowded_tray_shows_half_of_the_tool_at_its_edge() {
        for tray in [320.0, 360.0, 390.0, 412.0, 430.0] {
            let one = tool_column(tray, 7);
            assert!((LEAST..90.0).contains(&one), "{tray}: {one}");
            assert!((((tray - SIDE) / one).fract() - 0.5).abs() < 1e-9, "{tray}");
        }
    }

    #[test]
    fn the_tool_in_hand_is_brought_into_view() {
        // Khay rộng 400, mỗi món 70.
        assert_eq!(reveal(0.0, 400.0, 78.0, 70.0), 0.0);
        assert_eq!(reveal(0.0, 400.0, 358.0, 70.0), 63.0);
        assert_eq!(reveal(98.0, 400.0, 8.0, 70.0), 0.0);
        assert_eq!(reveal(50.0, 400.0, 218.0, 70.0), 50.0);
    }
}
