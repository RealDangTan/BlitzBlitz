//! Từ FreeColor.dc.html của bản vẽ. Bảng chọn màu mở ra từ nút này thì mới chỉ có trong code.
use crate::prelude::*;
use crate::view::{Catch, half_typed};
use blitz_core::paint::Paint;
use js_sys::{Array, Function, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// Bề ngang của bảng, và khoảng hở giữa bảng với nút, với mép màn hình.
const WIDE: f64 = 248.0;
const GAP: f64 = 8.0;
/// Núm chỉ chỗ đang chọn, chưa kể vị trí và màu.
const KNOB: &str = "position: absolute; box-sizing: border-box; width: 24px; height: 24px; border: 3px solid #ffffff; border-radius: 50%; box-shadow: 0 0 0 1px rgba(35, 40, 74, .3), 0 2px 5px rgba(35, 40, 74, .35); transform: translate(-50%, -50%); pointer-events: none";

/// Nút màu tự chọn, đứng cuối một hàng màu có sẵn. Bấm vào thì mở bảng chọn màu.
#[component]
pub fn FreeColor(
    /// Màu tự chọn đang dùng, `#rrggbb`. Trống là đang dùng một màu có sẵn.
    #[prop(into, optional)] own: Signal<String>,
    /// Chưa có màu tự chọn thì bảng mở ra ở màu này.
    #[prop(into, default = "#4cc3ff".into())] from: Signal<String>,
    /// Gọi liên tục trong lúc kéo, mỗi lần màu đổi là một lần.
    #[prop(into, optional)] on_pick: On<String>,
    /// Chấm tròn như hàng màu mực, thay vì ô vuông như hàng màu giấy.
    #[prop(into, optional)] dot: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let paint = calc(move || own.with(|c| Paint::read(c)));
    let on = calc(move || paint.get().is_some());
    let now = calc(move || if on.get() { own.get() } else { from.get() });
    let open = RwSignal::new(false);
    let button = NodeRef::<html::Button>::new();
    let hold = calc(move || match (dot.get(), phone.get()) {
        (true, true) => "width: 40px; height: 44px",
        (true, false) => "width: 34px; height: 38px",
        _ => "width: 30px; height: 32px",
    });
    let face = calc(move || {
        let fill = paint.get().map_or("conic-gradient(#ff8a65, #ffd21f, #5fdd9d, #4cc3ff, #c794ff, #ff8fc0, #ff8a65)".to_owned(), Paint::code);
        if dot.get() {
            let ring = if on.get() { "; box-shadow: 0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "" };
            return format!("width: 24px; height: 24px; border: 2px solid var(--line-2); border-radius: 50%; background: {fill} border-box{ring}");
        }
        let tone = |name: &str| paint.get().map_or("var(--line-2)".to_owned(), |p| format!("#{:06x}", p.tone(name).0));
        format!("width: 30px; height: 32px; border: 2px solid {}; border-bottom-width: 4px; border-radius: 10px; background: {fill} border-box; color: {}", tone("--edge"), tone("--hink"))
    });
    let check = calc(move || on.get() && !dot.get());
    // Ngón tay cần chỗ chạm rộng hơn ô màu.
    let reach = calc(move || if phone.get() && !dot.get() { "inset: -7px; width: calc(100% + 14px); height: calc(100% + 14px)" } else { "inset: 0; width: 100%; height: 100%" });
    view! {
        <div>
            <div title=t!("Màu tự chọn") style=css!("position: relative; flex: none; {}; display: flex; align-items: center; justify-content: center", hold)>
                <span aria-hidden="true" style=css!("box-sizing: border-box; display: flex; align-items: center; justify-content: center; {}", face)>
                    <Show when=yes!(check)>
                        <Icon icon="check" size=17.0 fill="none" stroke="currentColor" w=3.8 />
                    </Show>
                </span>
                <button type="button" node_ref=button aria-label=t!("Màu tự chọn") aria-haspopup="dialog" aria-expanded=at!(open) on:click=move |_| open.update(|o| *o = !*o) style=css!("position: absolute; {}; box-sizing: border-box; margin: 0; padding: 0; border: 0; border-radius: 10px; background: transparent; cursor: pointer", reach)></button>
            </div>
            <Show when=yes!(open)>
                <Palette now=now button=button on_pick=on_pick on_close=move |()| open.set(false) />
            </Show>
        </div>
    }
}

/// Bảng chọn màu. Nó nằm ở lớp trên cùng của trình duyệt (`popover`), nên khung cuộn hay thanh nổi chứa nút không cắt được
/// nó, và nó tự né mép màn hình.
#[component]
fn Palette(
    /// Màu đang dùng. Nơi dùng đổi màu, như khi hoàn tác, thì bảng theo.
    now: Signal<String>,
    /// Nút mở ra bảng này.
    button: NodeRef<html::Button>,
    on_pick: On<String>,
    #[prop(into)] on_close: On<()>,
) -> impl IntoView {
    let panel = NodeRef::<html::Div>::new();
    let square = NodeRef::<html::Div>::new();
    let strip = NodeRef::<html::Div>::new();
    let color = RwSignal::new(now.with_untracked(|c| Hsv::read(c, Hsv::default())).unwrap_or_default());
    // Chữ đang gõ dở trong ô mã màu. `None` là ô đang hiện màu của bảng.
    let text = RwSignal::new(None::<String>);
    let at = RwSignal::new((0.0, 0.0));
    let hand = StoredValue::new(None::<Drag>);
    let let_go = move || {
        if let Some(drag) = hand.try_update_value(Option::take).flatten() {
            drag.stop();
        }
    };

    Effect::new(move |_| {
        let code = now.get();
        let old = color.get_untracked();
        if !code.eq_ignore_ascii_case(&old.code())
            && let Some(new) = Hsv::read(&code, old)
        {
            color.set(new);
        }
    });
    let show = move |new: Hsv| {
        let Some(old) = color.try_get_untracked() else { return };
        color.set(new);
        if new.code() != old.code() {
            on_pick.call(new.code());
        }
    };

    let settle = move || {
        let (Some(b), Some(p)) = (button.try_get_untracked().flatten(), panel.try_get_untracked().flatten()) else { return };
        let r = b.get_bounding_client_rect();
        let side = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or_default();
        let room = (side(window().inner_width()), side(window().inner_height()));
        at.set(place([r.left(), r.top(), r.right(), r.bottom()], (p.offset_width().into(), p.offset_height().into()), room));
    };
    panel.on_load(move |p| {
        let _ = p.show_popover();
        settle();
        if let Some(square) = square.get_untracked() {
            let _ = square.focus();
        }
    });

    let holds = |block: Option<web_sys::Node>, e: &web_sys::Event| {
        let to = e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        block.is_some_and(|b| b.contains(to.as_ref()))
    };
    let ours = move |e: &web_sys::Event| holds(panel.try_get_untracked().flatten().map(Into::into), e) || holds(button.try_get_untracked().flatten().map(Into::into), e);
    // Nghe trước mọi nơi khác: bấm ra ngoài là đóng, và Esc chỉ đóng bảng này chứ không bỏ chọn món bên dưới.
    let live = StoredValue::new_local(vec![
        Catch::new("pointerdown", move |e| {
            if !ours(&e) {
                on_close.call(());
            }
        }),
        Catch::new("keydown", move |e| {
            if e.dyn_ref::<web_sys::KeyboardEvent>().is_some_and(|k| k.key() == "Escape" && !half_typed(k)) {
                e.prevent_default();
                e.stop_propagation();
                if let Some(b) = button.try_get_untracked().flatten() {
                    let _ = b.focus();
                }
                on_close.call(());
            }
        }),
        Catch::new("scroll", move |_| settle()),
        Catch::new("resize", move |_| settle()),
    ]);
    on_cleanup(move || {
        let_go();
        live.try_update_value(Vec::clear);
    });
    back_closes(on_close);

    // Kéo trong một khối: `turn` đổi chỗ của con trỏ, mỗi chiều từ 0 tới 1, thành màu.
    let grab = move |e: ev::PointerEvent, block: NodeRef<html::Div>, turn: fn(Hsv, f64, f64) -> Hsv| {
        if e.button() != 0 || !e.is_primary() {
            return;
        }
        let go = move |e: &ev::PointerEvent| {
            let (Some(b), Some(old)) = (block.try_get_untracked().flatten(), color.try_get_untracked()) else { return };
            let r = b.get_bounding_client_rect();
            let part = |at: i32, from: f64, size: f64| ((f64::from(at) - from) / size.max(1.0)).clamp(0.0, 1.0);
            show(turn(old, part(e.client_x(), r.left(), r.width()), part(e.client_y(), r.top(), r.height())));
        };
        go(&e);
        let_go();
        hand.set_value(Some(Drag::start(move |e| go(&e), |_| {})));
    };
    let aim = move |e: ev::KeyboardEvent| {
        let step = if e.shift_key() { 0.1 } else { 0.01 };
        let (s, v) = match e.key().as_str() {
            "ArrowLeft" => (-step, 0.0),
            "ArrowRight" => (step, 0.0),
            "ArrowUp" => (0.0, step),
            "ArrowDown" => (0.0, -step),
            _ => return,
        };
        e.prevent_default();
        let old = color.get_untracked();
        show(Hsv { s: (old.s + s).clamp(0.0, 1.0), v: (old.v + v).clamp(0.0, 1.0), ..old });
    };
    let turn = move |e: ev::KeyboardEvent| {
        let step = if e.shift_key() { 10.0 } else { 1.0 };
        let old = color.get_untracked();
        let h = match e.key().as_str() {
            "ArrowLeft" | "ArrowDown" => old.h - step,
            "ArrowRight" | "ArrowUp" => old.h + step,
            "Home" => 0.0,
            "End" => 360.0,
            _ => return,
        };
        e.prevent_default();
        show(Hsv { h: h.clamp(0.0, 360.0), ..old });
    };

    let shown = calc(move || text.get().unwrap_or_else(|| color.get().code()));
    let take = move |code: Option<String>| {
        if let Some(new) = code.zip(color.try_get_untracked()).and_then(|(code, old)| Hsv::read(&code, old)) {
            show(new);
        }
    };
    let typing = move |e: ev::Event| {
        let now = event_target_value(&e);
        take(typed(&now, false));
        text.set(Some(now));
    };
    // Trình duyệt còn bắn `blur` cho một ô vừa bị gỡ, lúc đó các signal đã mất.
    let done = move || {
        if let Some(Some(now)) = text.try_get_untracked() {
            take(typed(&now, true));
            text.set(None);
        }
    };
    let enter = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !half_typed(&e) {
            done();
        }
    };
    let pick_all = move |e: ev::FocusEvent| event_target::<web_sys::HtmlInputElement>(&e).select();
    let sip = move |_| {
        spawn_local(async move { take(from_screen().await) });
    };

    // Phím tắt có Ctrl vẫn đi tiếp để hoàn tác được. Phím khác thì ở lại, kẻo Delete trong bảng này lại xóa món.
    let hush = move |e: ev::KeyboardEvent| {
        if !(e.ctrl_key() || e.meta_key() || e.alt_key()) {
            e.stop_propagation();
        }
    };
    let leave = move |e: ev::FocusEvent| {
        let to = e.related_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        let inside = |block: Option<web_sys::Node>| block.is_some_and(|b| b.contains(to.as_ref()));
        if to.is_some() && !inside(panel.try_get_untracked().flatten().map(Into::into)) && !inside(button.try_get_untracked().flatten().map(Into::into)) {
            on_close.call(());
        }
    };

    let pure = calc(move || Hsv { s: 1.0, v: 1.0, ..color.get() }.code());
    let code = calc(move || color.get().code());
    let whole = |v: f64| (v * 100.0).round();
    view! {
        <div node_ref=panel popover="manual" data-ui="" role="dialog" aria-label=t!("Màu tự chọn") on:keydown=hush on:focusout=leave
            style=move || format!("position: fixed; inset: auto; left: {}px; top: {}px; margin: 0; box-sizing: border-box; width: {WIDE}px; max-width: calc(100vw - 16px); overflow: visible; padding: 14px; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 20px; box-shadow: 0 14px 34px rgba(35, 40, 74, .18); color: var(--ink); font: 700 15px/1.35 Nunito, sans-serif; text-align: left; white-space: normal; cursor: default; user-select: none; -webkit-user-select: none; pointer-events: auto; display: flex; flex-direction: column; gap: 10px; animation: bz-rise .16s ease", at.get().0, at.get().1)>
            <div node_ref=square role="slider" tabindex="0" aria-label=t!("Độ rực và độ sáng") aria-valuemin="0" aria-valuemax="100" aria-valuenow=move || whole(color.get().s).to_string() aria-valuetext=move || { let (s, v) = (whole(color.get().s), whole(color.get().v)); t!("Rực {s}%, sáng {v}%", s, v) }
                on:pointerdown=move |e| grab(e, square, |old, x, y| Hsv { s: x, v: 1.0 - y, ..old }) on:keydown=aim
                style=css!("position: relative; height: 148px; border-radius: 12px; background: linear-gradient(to top, #000000, transparent), linear-gradient(to right, #ffffff, transparent), {}; cursor: crosshair; touch-action: none", pure)>
                <span aria-hidden="true" style=move || { let c = color.get(); format!("{KNOB}; left: {}%; top: {}%; background: {}", c.s * 100.0, (1.0 - c.v) * 100.0, c.code()) }></span>
            </div>
            <div node_ref=strip role="slider" tabindex="0" aria-label=t!("Sắc màu") aria-valuemin="0" aria-valuemax="360" aria-valuenow=move || color.get().h.round().to_string()
                on:pointerdown=move |e| grab(e, strip, |old, x, _| Hsv { h: x * 360.0, ..old }) on:keydown=turn
                style="position: relative; height: 32px; border-radius: 12px; display: flex; align-items: center; cursor: pointer; touch-action: none">
                <span aria-hidden="true" style="width: 100%; height: 16px; border-radius: 8px; background: linear-gradient(to right, #ff0000, #ffff00, #00ff00, #00ffff, #0000ff, #ff00ff, #ff0000)"></span>
                <span aria-hidden="true" style=move || format!("{KNOB}; left: {}%; top: 50%; background: {}", color.get().h / 3.6, pure.get())></span>
            </div>
            <div style="display: flex; align-items: center; gap: 8px">
                <span aria-hidden="true" style=css!("flex: none; box-sizing: border-box; width: 40px; height: 42px; border: 2px solid var(--line-2); border-radius: 12px; background: {}", code)></span>
                <input type="text" aria-label=t!("Mã màu") spellcheck="false" autocomplete="off" maxlength="9" prop:value=move || shown.get() on:input=typing on:keydown=enter on:focusout=move |_| done() on:focus=pick_all
                    style="flex: 1; min-width: 0; height: 42px; box-sizing: border-box; padding: 0 12px; border: 2px solid var(--line); border-radius: 12px; background: var(--paper); color: var(--ink); font: 700 16px/1.2 Nunito, sans-serif; user-select: text; -webkit-user-select: text" />
                {dropper().is_some().then(|| view! {
                    <button type="button" aria-label=t!("Hút màu trên màn hình") title=t!("Hút màu trên màn hình") on:click=sip style="flex: none; box-sizing: border-box; width: 42px; height: 42px; padding: 0; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 12px; color: var(--ink-2); display: flex; align-items: center; justify-content: center; cursor: pointer">
                        <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" style="fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round">
                            <path d="m12 9-8.414 8.414A2 2 0 0 0 3 18.828v1.344a2 2 0 0 1-.586 1.414A2 2 0 0 1 3.828 21h1.344a2 2 0 0 0 1.414-.586L15 12"></path>
                            <path d="m18 9 .4.4a1 1 0 1 1-3 3l-3.8-3.8a1 1 0 1 1 3-3l.4.4 3.4-3.4a1 1 0 1 1 3 3z"></path>
                        </svg>
                    </button>
                })}
            </div>
        </div>
    }
}

/// Góc trên trái của bảng: ngay dưới nút, hết chỗ thì lên trên nút, và luôn nằm trọn trong cửa sổ. `button` là mép trái,
/// trên, phải, dưới của nút.
fn place([left, top, right, bottom]: [f64; 4], (w, h): (f64, f64), (room_w, room_h): (f64, f64)) -> (f64, f64) {
    let (under, over) = (bottom + GAP, top - GAP - h);
    let y = if under + h + GAP <= room_h || over < GAP { under } else { over };
    (((left + right - w) / 2.0).min(room_w - w - GAP).max(GAP), y.min(room_h - h - GAP).max(GAP))
}

/// Mã người dùng gõ hay dán vào, có `#` hay không. Mã ba chữ số chỉ nhận khi đã gõ xong (`done`), kẻo mã sáu chữ số mới gõ
/// nửa chừng đã đổi màu.
fn typed(text: &str, done: bool) -> Option<String> {
    let hex = text.trim().trim_start_matches('#');
    let full: String = if done && hex.chars().count() == 3 { hex.chars().flat_map(|c| [c, c]).collect() } else { hex.to_owned() };
    Paint::read(&format!("#{full}")).map(Paint::code)
}

/// Công cụ hút màu của trình duyệt. Trên Android thì không có.
fn dropper() -> Option<Function> {
    Reflect::get(&window(), &"EyeDropper".into()).ok()?.dyn_into().ok()
}

/// Hút một màu ở bất cứ đâu trên màn hình. `None` là người dùng đổi ý.
async fn from_screen() -> Option<String> {
    let tool = Reflect::construct(&dropper()?, &Array::new()).ok()?;
    let open: Function = Reflect::get(&tool, &"open".into()).ok()?.dyn_into().ok()?;
    let going: Promise = open.call0(&tool).ok()?.unchecked_into();
    let got = JsFuture::from(going).await.ok()?;
    let code = Reflect::get(&got, &"sRGBHex".into()).ok()?.as_string()?;
    typed(&code, true)
}

/// Một màu tách thành sắc màu (0 tới 360 độ), độ rực và độ sáng (0 tới 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Hsv {
    h: f64,
    s: f64,
    v: f64,
}

impl Hsv {
    /// Màu xám không có sắc màu, màu đen còn không có cả độ rực. Những phần đó giữ theo `old`, để kéo tới sát mép rồi kéo
    /// ngược lại vẫn về đúng màu cũ.
    fn read(code: &str, old: Hsv) -> Option<Hsv> {
        let code = Paint::read(code)?.code();
        let all = u32::from_str_radix(&code[1..], 16).ok()?;
        let [r, g, b] = [16, 8, 0].map(|by| f64::from((all >> by) & 0xff) / 255.0);
        let v = r.max(g).max(b);
        let wide = v - r.min(g).min(b);
        if v == 0.0 {
            return Some(Hsv { v, ..old });
        }
        if wide == 0.0 {
            return Some(Hsv { s: 0.0, v, ..old });
        }
        let turn = if v == r { (g - b) / wide } else if v == g { (b - r) / wide + 2.0 } else { (r - g) / wide + 4.0 };
        Some(Hsv { h: (turn * 60.0).rem_euclid(360.0), s: wide / v, v })
    }

    fn code(self) -> String {
        let one = |n: f64| {
            let k = (n + self.h / 60.0).rem_euclid(6.0);
            ((self.v - self.v * self.s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
        };
        format!("#{:02x}{:02x}{:02x}", one(5.0), one(3.0), one(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(code: &str) -> Hsv {
        Hsv::read(code, Hsv::default()).unwrap()
    }

    #[test]
    fn a_colour_survives_the_trip_there_and_back() {
        for code in ["#000000", "#ffffff", "#ff0000", "#00ff00", "#0000ff", "#4cc3ff", "#7a4b2a", "#23284a", "#808080", "#010203", "#fe01fd"] {
            assert_eq!(read(code).code(), code);
        }
    }

    #[test]
    fn the_wheel_starts_at_red() {
        assert_eq!(read("#ff0000"), Hsv { h: 0.0, s: 1.0, v: 1.0 });
        assert_eq!((read("#00ff00").h, read("#0000ff").h, read("#ff00ff").h), (120.0, 240.0, 300.0));
        // Hai đầu của thanh sắc màu là cùng một màu đỏ.
        assert_eq!(Hsv { h: 360.0, s: 1.0, v: 1.0 }.code(), "#ff0000");
    }

    #[test]
    fn black_and_gray_remember_the_colour_before_them() {
        let old = read("#4cc3ff");
        let black = Hsv::read("#000000", old).unwrap();
        assert_eq!((black.h, black.s, black.v), (old.h, old.s, 0.0));
        let gray = Hsv::read("#808080", old).unwrap();
        assert_eq!((gray.h, gray.s), (old.h, 0.0));
        assert_eq!(Hsv::read("xanh", old), None);
    }

    #[test]
    fn a_code_may_be_typed_in_a_few_ways() {
        assert_eq!(typed(" #4CC3FF ", false).as_deref(), Some("#4cc3ff"));
        assert_eq!(typed("4cc3ff", false).as_deref(), Some("#4cc3ff"));
        // Ba chữ số đầu của một mã dài chưa phải là màu, trừ khi người dùng gõ xong ở đó.
        assert_eq!((typed("#4cc", false), typed("#4cc", true).as_deref()), (None, Some("#44cccc")));
        assert!(["", "#", "4cc3f", "4cc3ff0", "xanh", "đỏđ"].iter().all(|t| typed(t, true).is_none()));
    }

    #[test]
    fn the_panel_never_leaves_the_window() {
        let size = (248.0, 280.0);
        let button = |x: f64, y: f64| [x, y, x + 30.0, y + 32.0];
        // Dưới nút khi còn chỗ, trên nút khi nút ở gần đáy.
        assert_eq!(place(button(500.0, 100.0), size, (1200.0, 800.0)), (391.0, 140.0));
        assert_eq!(place(button(500.0, 700.0), size, (1200.0, 800.0)), (391.0, 412.0));
        // Sát mép thì lùi vào, và cửa sổ thấp thì đè lên nút chứ không tràn.
        assert_eq!(place(button(5.0, 700.0), size, (360.0, 800.0)).0, 8.0);
        assert_eq!(place(button(325.0, 700.0), size, (360.0, 800.0)).0, 104.0);
        assert_eq!(place(button(100.0, 200.0), size, (360.0, 400.0)).1, 112.0);
    }
}
