//! Từ Screen.dc.html của bản vẽ: khung của mọi màn. Máy tính có Rail bên trái, điện thoại có TabBar ở đáy.
//! Tablet cầm dọc theo điện thoại, nằm ngang theo máy tính ([`phone_layout`]).
//!
//! Trên bản vẽ, điện thoại có thêm thanh trạng thái, bàn phím và vạch vuốt vẽ giả. Máy thật đã có sẵn, nên ở đây
//! chỉ chừa chỗ cho chúng.

use crate::app::App;
use crate::bridge;
use crate::on::On;
use crate::parts::{Face, Rail, TabBar};
use crate::prelude::*;
use std::time::Duration;
use wasm_bindgen::JsCast;

/// Khung app đưa cho mọi màn, qua context.
#[derive(Clone, Copy)]
pub struct Frame {
    /// Chuyển màn: `profile`, `tasks`, `board`, `habit`, `settings`.
    pub go: On<&'static str>,
    /// Bố cục điện thoại. Chỉ dùng để xếp chỗ và chọn cỡ.
    pub phone: bool,
    /// Đang chạy trên Android, ở bố cục nào cũng vậy: dùng ngón tay, có nút Back, không có những thứ chỉ PC làm được.
    pub touch: bool,
    /// Chiều cao bàn phím vẽ giả, chỉ khác 0 khi so với bản vẽ.
    pub fake_keys: f64,
}

impl Frame {
    /// Không có khung (trang trưng bày một component) thì coi như máy tính.
    pub fn here() -> Frame {
        use_context().unwrap_or(Frame { go: On::default(), phone: false, touch: false, fake_keys: 0.0 })
    }
}

/// Bề ngang nhỏ nhất mà bố cục máy tính còn đứng vững, và chiều cao tối thiểu của máy để không lẫn với điện thoại
/// xoay ngang. Tablet 8 inch nằm ngang rộng chừng 960 tới 1024, điện thoại chỉ cao chừng 360 tới 450.
const WIDE: f64 = 960.0;
const TALL: f64 = 560.0;

/// Máy Android này lúc này dùng bố cục nào. `w` là bề ngang của app, `h` là chiều cao của **màn hình** chứ không phải của
/// app: bàn phím che mất nửa app thì bố cục vẫn đứng yên.
pub fn phone_layout(w: f64, h: f64) -> bool {
    !(w >= WIDE && h >= TALL && w > h)
}

/// Bề ngang của app và chiều cao của màn hình, để đưa cho [`phone_layout`].
fn room() -> (f64, f64) {
    let size = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or_default();
    let win = window();
    // Trình duyệt trên PC báo cỡ của cả màn hình PC, nên lúc xem thử thì lấy cỡ cửa sổ.
    let tall = if bridge::is_native() { win.screen().and_then(|s| s.height()).map(f64::from).unwrap_or_default() } else { size(win.inner_height()) };
    (size(win.inner_width()), tall)
}

/// Máy Android đang cầm là tablet hay điện thoại, tính theo cạnh ngắn. Dùng cho câu chữ và icon, không dùng cho bố cục.
pub fn is_tablet() -> bool {
    let (w, h) = room();
    w.min(h) >= TALL
}

/// Gọi máy đang cầm trong câu chữ.
pub fn handheld() -> &'static str {
    if is_tablet() { "tablet" } else { t!("điện thoại") }
}

/// Bố cục hiện tại, đổi theo khi xoay máy hoặc chia đôi màn hình. `true` là điện thoại.
pub fn watch_layout(touch: bool, always_phone: bool) -> Signal<bool> {
    if !touch || always_phone {
        return Signal::stored(always_phone);
    }
    let read = || {
        let (w, h) = room();
        phone_layout(w, h)
    };
    let phone = RwSignal::new(read());
    let look = move || {
        let now = read();
        if phone.get_untracked() != now {
            phone.set(now);
        }
    };
    let turned = move |_: web_sys::Event| {
        look();
        // Lúc vừa xoay, Android có khi báo bề ngang mới mà chiều cao màn hình vẫn là số cũ.
        set_timeout(look, Duration::from_millis(250));
    };
    for name in ["resize", "orientationchange"] {
        // App sống tới đâu thì nghe tới đó.
        std::mem::forget(window_event_listener_untyped(name, turned));
    }
    phone.into()
}

/// Avatar của người dùng, cho Rail, TabBar và Profile.
pub fn my_face(app: App) -> Memo<Face> {
    app.memo(|d, _| {
        let me = d.me();
        let hue = me.hue.as_str();
        let photo = me.photo.as_ref().map(|id| bridge::url(&format!("media/{id}"))).unwrap_or_default();
        Face { who: me.face.clone(), hue, photo }
    })
}

fn is_text(el: &web_sys::Element) -> bool {
    if let Some(input) = el.dyn_ref::<web_sys::HtmlInputElement>() {
        return !["checkbox", "radio", "file", "range", "button", "color"].contains(&input.type_().as_str());
    }
    el.tag_name() == "TEXTAREA" || el.dyn_ref::<web_sys::HtmlElement>().is_some_and(|e| e.is_content_editable())
}

/// Phím bấm khi không thứ gì đang giữ con trỏ. Bấm một nút rồi nút đó biến mất (ô tick, Hoàn tác) thì con trỏ rơi ra ngoài
/// màn, phím không đi qua màn nữa, nên Esc và phím tắt của màn phải nghe thêm ở đây.
pub fn stray_keys(on_key: On<ev::KeyboardEvent>) {
    let live = window_event_listener(ev::keydown, move |e| {
        let nowhere = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_none_or(|t| matches!(t.tag_name().as_str(), "BODY" | "HTML"));
        if nowhere && !e.default_prevented() {
            on_key.call(e);
        }
    });
    on_cleanup(move || live.remove());
}

#[component]
pub fn Screen(
    #[prop(into)] tab: Signal<&'static str>,
    /// Ẩn TabBar, ví dụ khi đang mở một trang riêng.
    #[prop(into, default = true.into())] tabs: Signal<bool>,
    /// Màu nền sau thanh trạng thái của điện thoại.
    #[prop(into, default = "var(--paper)".to_owned().into())] cap: Signal<String>,
    /// CSS thêm vào khung, thường là `cursor: grabbing`.
    #[prop(into, optional)] cursor: Signal<String>,
    #[prop(optional)] root: NodeRef<leptos::html::Div>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_down: On<ev::PointerEvent>,
    children: Children,
) -> impl IntoView {
    let frame = Frame::here();
    let me = my_face(App::here());
    stray_keys(on_key);
    let body = children();
    let ink = "background: var(--paper); color: var(--ink); font-family: Nunito, 'Segoe UI', sans-serif; font-weight: 700; font-size: 15px; line-height: 1.35; user-select: none; -webkit-user-select: none;";
    if !frame.phone {
        // Tablet nằm ngang: chừa thanh trạng thái ở trên và vạch vuốt ở dưới. Máy tính không có hai thứ đó.
        let ink = if frame.touch { format!("padding: var(--safe-top, 0px) 0 var(--safe-bottom, 0px); {ink}") } else { ink.to_owned() };
        return view! {
            <div>
                <div data-screen data-tablet=frame.touch node_ref=root tabindex="-1" on:keydown=fire!(on_key) on:pointerdown=fire!(on_down) style=move || format!("position: relative; width: 100%; min-width: 1100px; height: 100vh; min-height: 700px; box-sizing: border-box; display: flex; overflow: hidden; outline: 0; {ink} {}", cursor.get())>
                    <Rail active=tab me=me on_go=frame.go />
                    {body}
                </div>
            </div>
        }
        .into_any();
    }

    // Đang gõ thì thanh tab nhường chỗ cho bàn phím. Chờ nhấc tay rồi mới đổi, để nút vừa bấm không chạy mất.
    let typing = RwSignal::new(false);
    let held = StoredValue::new(false);
    let soon = StoredValue::new(None::<TimeoutHandle>);
    // Gỡ màn khi một nút bên trong đang giữ con trỏ thì `focusout` tới sau khi màn đã mất, nên ở đây chỉ dùng `try_`.
    let look = move || {
        if soon.try_with_value(|s| s.iter().for_each(TimeoutHandle::clear)).is_none() {
            return;
        }
        let check = move || {
            let Some(root) = root.try_get_untracked().flatten().filter(|_| held.try_get_value() == Some(false)) else { return };
            let now = document().active_element().is_some_and(|a| root.contains(Some(&a)) && is_text(&a));
            if typing.try_get_untracked().is_some_and(|was| was != now) {
                typing.set(now);
            }
        };
        soon.set_value(set_timeout_with_handle(check, Duration::from_millis(60)).ok());
    };
    let lift = move |_: ev::PointerEvent| {
        if held.try_get_value() == Some(true) {
            held.set_value(false);
            look();
        }
    };
    let live = [window_event_listener(ev::pointerup, lift), window_event_listener(ev::pointercancel, lift)];
    on_cleanup(move || {
        live.into_iter().for_each(WindowListenerHandle::remove);
        soon.try_with_value(|s| s.iter().for_each(TimeoutHandle::clear));
    });
    let keys = calc(move || if typing.get() { frame.fake_keys } else { 0.0 });
    let bar = calc(move || tabs.get() && !typing.get());
    view! {
        <div>
            <div data-screen data-phone node_ref=root tabindex="-1" on:keydown=fire!(on_key)
                on:pointerdown:capture=move |_| held.set_value(true) on:pointerdown=fire!(on_down)
                on:focusin=move |_| look() on:focusout=move |_| look()
                style=move || format!("position: relative; width: 100%; height: 100vh; box-sizing: border-box; display: flex; flex-direction: column; overflow: hidden; outline: 0; isolation: isolate; --kb: {}px; {ink} {}", keys.get(), cursor.get())>
                <div data-safe-top style=css!("flex: none; background: {}; height: var(--safe-top, env(safe-area-inset-top, 0px))", cap)></div>
                <div style="flex: 1; min-height: 0; display: flex">{body}</div>
                <Show when=yes!(bar)>
                    <TabBar active=tab me=me on_go=frame.go />
                </Show>
                <Show when=yes!(keys)>
                    <div data-fake-keys style=css!("flex: none; position: relative; z-index: 70; height: {}px", keys)></div>
                </Show>
            </div>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::phone_layout;

    #[test]
    fn a_tablet_lying_down_gets_the_desktop_layout() {
        for (w, h) in [(1280.0, 800.0), (1024.0, 600.0), (960.0, 600.0), (1366.0, 1024.0)] {
            assert!(!phone_layout(w, h), "{w}x{h}");
        }
    }

    #[test]
    fn a_tablet_standing_up_gets_the_phone_layout() {
        for (w, h) in [(800.0, 1280.0), (600.0, 1024.0), (1024.0, 1366.0)] {
            assert!(phone_layout(w, h), "{w}x{h}");
        }
    }

    #[test]
    fn a_phone_keeps_its_layout_when_turned() {
        for (w, h) in [(412.0, 915.0), (915.0, 412.0), (1000.0, 450.0)] {
            assert!(phone_layout(w, h), "{w}x{h}");
        }
    }

    #[test]
    fn half_a_split_screen_is_too_narrow_for_the_desktop_layout() {
        assert!(phone_layout(640.0, 800.0));
    }
}
