//! Từ HabitBubble.dc.html của bản vẽ.
use crate::prelude::*;
use serde_json::json;
use std::f64::consts::TAU;
use std::time::Duration;
use wasm_bindgen::JsCast;

#[component]
pub fn HabitBubble(
    #[prop(into, default = "Uống nước".into())] title: Signal<String>,
    /// Số ngày đã làm đủ.
    #[prop(into, default = 23.0.into())] times: Signal<f64>,
    /// Bán kính. 0 là tự tính theo số ngày.
    #[prop(into, optional)] size: Signal<f64>,
    #[prop(into, optional)] tag: Signal<String>,
    #[prop(into, default = "glass-water".into())] icon: Signal<String>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] today: Signal<f64>,
    /// Daily goal. Từ 2 trở lên thì mỗi lần ghi, vòng đầy thêm một phần.
    #[prop(into, default = 1.0.into())] goal: Signal<f64>,
    #[prop(into, optional)] hold: Signal<f64>,
    #[prop(into, default = true.into())] ring: Signal<bool>,
    #[prop(into, optional)] ghost: Signal<bool>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] center: Signal<bool>,
    #[prop(into, optional)] say: Signal<String>,
    #[prop(into, optional)] tip: Signal<String>,
    #[prop(into, default = "pointer".into())] hand: Signal<String>,
    #[prop(into, optional)] burst: Signal<String>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Phải giữ bao lâu thì vòng đầy, tính bằng mili giây.
    #[prop(into, default = 500.0.into())] fill: Signal<f64>,
    /// Ngón tay được xê dịch chừng này px mà vẫn tính là giữ yên.
    #[prop(into, default = 6.0.into())] slip: Signal<f64>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_hold: On<()>,
    /// Vòng bắt đầu đầy (`true`), hoặc thả ra khi chưa đầy (`false`).
    #[prop(into, optional)] on_charge: On<bool>,
    #[prop(into, optional)] on_menu: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let v = Memo::new(move |_| {
        let (title, n, today, tag) = (title.get(), times.get(), today.get(), tag.get());
        let (ring, ghost, selected) = (ring.get(), ghost.get(), selected.get());
        let long = title.encode_utf16().count() as f64;
        let r = if size.get() > 0.0 { size.get() } else { (25.0 * n.max(1.0).sqrt()).max(46.0) }.round();
        let wrap = long * 7.0 > r * 1.66;
        let goal = goal.get().max(1.0);
        let done = ring && today >= goal;
        // Mỗi bong bóng nhún một nhịp riêng.
        let k = long + r % 5.0;
        let glyph = (r * if title.is_empty() && r < 30.0 { 1.08 } else if wrap && r < 66.0 { 0.42 } else { 0.5 }).round();
        let halo = "0 0 0 4px var(--paper), 0 0 0 8px var(--blue)";
        // Chưa ngày nào đủ thì chỉ nói hôm nay được mấy lần. Không có tên là bong bóng chỉ có hình, chữ nằm ở bên ngoài.
        let first = ring && n == 0.0 && today > 0.0 && !title.is_empty();
        // Bong bóng nhỏ thì nói gọn, để cỡ chỉ theo số ngày chứ không phải nở ra cho vừa chữ.
        let small = r < 56.0;
        let sub = if !tag.is_empty() {
            tag.clone()
        } else if first {
            t!("hôm\u{a0}nay\u{a0}{today}/{goal}", today, goal)
        } else if ring && goal > 1.0 && small {
            t!("{n}\u{a0}ngày, {today}/{goal}", n, today, goal)
        } else if ring && goal > 1.0 {
            t!("{n}\u{a0}ngày, hôm\u{a0}nay\u{a0}{today}/{goal}", n, today, goal)
        } else if ring && today > 1.0 && !small {
            t!("{n}\u{a0}ngày, hôm\u{a0}nay\u{a0}{today}\u{a0}lần", n, today)
        } else {
            t!("{n}\u{a0}ngày", n)
        };
        Look {
            off: if center.get() { 0.0 } else { 174.0 },
            bl: -r,
            d: 2.0 * r,
            px: (r * if wrap { 0.18 } else { 0.1 }).round(),
            pb: (r * 0.08).round(),
            gp: (r * 0.05).round(),
            lip: (r * 0.1).round().max(7.0),
            glyph,
            fs: (r * 0.235).round().clamp(14.0, 28.0),
            cs: (r * 0.17).round().max(13.0),
            sw: (r * 1.6).round(),
            gap: if ring { 12 } else { 2 },
            hollow: u8::from(!done),
            part: if done { 0.0 } else { (today / goal * 1000.0).round() / 10.0 },
            dur: format!("{:.2}", 5.0 + (k % 9.0) * 0.45),
            delay: format!("{:.1}", (k % 7.0) * 0.8),
            zoom: format!("{:.3}", (glyph / 48.0 * 1000.0).round() / 1000.0),
            bg: if ghost || done { "var(--tint)" } else { "var(--face)" },
            tone: if ghost || done { "var(--tink)" } else { "var(--hink)" },
            rim: if ghost { "3px dashed var(--edge)" } else { "0" },
            foot: if ghost { "transparent" } else if done { "var(--light)" } else { "var(--edge)" },
            line: if done { "var(--light)" } else { "var(--edge)" },
            glow: if selected && !ring { format!(", {halo}") } else { String::new() },
            picked: if selected { format!("box-shadow: {halo}") } else { String::new() },
            done,
            open: !done,
            has_sub: !tag.is_empty() || n > 0.0 || first,
            sub,
            aria: match say.get() {
                s if !s.is_empty() => s,
                _ if n > 0.0 => t!("{title}, {n} ngày", title, n),
                _ => title,
            },
        }
    });
    let rub = calc(move || if phone.get() { "pan-y" } else { "none" });
    let tip = calc(move || Some(tip.get()).filter(|t| !t.is_empty()));

    // Bấm nhanh: on_press. Nhấn giữ yên tới khi vòng đầy: on_hold. Thả sớm hoặc kéo đi quá `slip` thì vòng rút về, không ghi gì.
    const WAIT: u32 = 100;
    const TAP: f64 = 350.0;
    let run = StoredValue::new_local(None::<web_sys::Animation>);
    let held = StoredValue::new(false);
    let from = StoredValue::new(0.0);
    let hand_down = StoredValue::new(None::<Drag>);
    let (arc_ref, pop_ref, star_ref) = (NodeRef::<leptos::svg::Circle>::new(), NodeRef::<html::Div>::new(), NodeRef::<html::Div>::new());

    let quit = move || {
        if let Some(run) = run.try_update_value(Option::take).flatten() {
            run.update_playback_rate(-3.0);
            on_charge.call(false);
        }
    };
    let start = move || {
        quit();
        held.set_value(false);
        from.set_value(clock_ms());
        let Some(arc) = arc_ref.get_untracked().filter(|_| on_hold.is_set() && ring.get_untracked()) else { return };
        let filling = animate(
            &arc,
            json!([{ "strokeDasharray": "0 200" }, { "strokeDasharray": "100 200" }]),
            json!({ "delay": WAIT, "duration": fill.get_untracked(), "fill": "both" }),
        );
        let Some(filling) = filling else { return };
        let this = filling.clone();
        on_finish(&filling, move || {
            // Đang rút về, hoặc bong bóng đã biến mất.
            if run.try_with_value(|r| r.as_ref() == Some(&this)) != Some(true) {
                this.cancel();
                return;
            }
            run.set_value(None);
            held.set_value(true);
            animate(
                &arc,
                json!([{ "strokeDasharray": "100 200", "opacity": 1 }, { "strokeDasharray": "100 200", "opacity": 0 }]),
                json!({ "duration": 420, "easing": "ease-in" }),
            );
            this.cancel();
            on_hold.call(());
        });
        run.set_value(Some(filling));
        on_charge.call(true);
    };
    let end = move || {
        quit();
        if clock_ms() - from.get_value() > TAP {
            held.set_value(true);
        }
        // Cú bấm (click) tới ngay sau khi thả, nên đợi một chút rồi mới quên là vừa nhấn giữ.
        let forget = move || {
            held.try_set_value(false);
        };
        set_timeout(forget, Duration::from_millis(60));
    };
    let let_go = move || {
        if let Some(drag) = hand_down.try_update_value(Option::take).flatten() {
            drag.stop();
        }
    };
    let down = move |e: ev::PointerEvent| {
        on_grab.call(e.clone());
        if e.button() != 0 || !e.is_primary() {
            return;
        }
        let (x, y) = (f64::from(e.client_x()), f64::from(e.client_y()));
        let_go();
        let drag = Drag::start(
            move |e| {
                if (f64::from(e.client_x()) - x).hypot(f64::from(e.client_y()) - y) >= slip.get_untracked() {
                    quit();
                }
            },
            move |_| end(),
        );
        hand_down.set_value(Some(drag));
        start();
    };
    let key_down = move |e: ev::KeyboardEvent| {
        if e.key() == " " && !e.repeat() {
            start();
        }
    };
    let key_up = move |e: ev::KeyboardEvent| {
        if e.key() == " " {
            end();
        }
    };
    let tap = move |e: ev::MouseEvent| {
        if !held.get_value() {
            on_press.call(e);
        }
    };
    let menu = move |e: ev::MouseEvent| {
        let touch = e.dyn_ref::<web_sys::PointerEvent>().is_some_and(|p| p.pointer_type() == "touch");
        if run.with_value(Option::is_some) || held.get_value() || touch {
            e.prevent_default();
        } else {
            on_menu.call(e);
        }
    };
    on_cleanup(let_go);

    // `burst` đổi sang giá trị mới thì bong bóng nảy và bắn giấy. Lần vẽ đầu thì không.
    Effect::new(move |old: Option<String>| {
        let now = burst.get();
        if old.is_some_and(|old| old != now)
            && !now.is_empty()
            && !calm_motion()
            && let Some(pop) = pop_ref.get_untracked()
        {
            let scale = |s: f64| json!({ "transform": format!("scale({s})") });
            animate(
                &pop,
                json!([scale(1.0), scale(0.93), scale(1.09), scale(0.98), scale(1.0)]),
                json!({ "duration": 620, "easing": "ease-out" }),
            );
            if let Some(star) = star_ref.get_untracked() {
                confetti(&star, f64::from(pop.offset_width()) / 2.0);
            }
        }
        now
    });
    view! {
        <div>
            <div data-hue=at!(hue) style=css!("position: absolute; left: {}px; top: {}px", v.off, v.off)>
                <div style=css!("position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; transition: left .55s cubic-bezier(.3,1.3,.5,1), top .55s cubic-bezier(.3,1.3,.5,1), width .55s cubic-bezier(.3,1.3,.5,1), height .55s cubic-bezier(.3,1.3,.5,1); animation: bob {}s ease-in-out -{}s infinite alternate", v.bl, v.bl, v.d, v.d, v.dur, v.delay)>
                    <Show when=yes!(ring)>
                        <span aria-hidden="true" style=css!("position: absolute; inset: -11px; border-radius: 50%; background: {}; transition: background .3s ease; {}", v.line, v.picked) />
                        <span aria-hidden="true" style=css!("position: absolute; inset: -7px; border-radius: 50%; background: var(--paper); opacity: {}; transition: opacity .3s ease", v.hollow) />
                        <svg aria-hidden="true" style="position: absolute; left: -12px; top: -12px; width: calc(100% + 24px); height: calc(100% + 24px); overflow: visible; rotate: -90deg">
                            <circle cx="50%" cy="50%" pathLength="100" style=css!("r: calc(50% - 7px); fill: none; stroke: var(--light); stroke-width: 11px; stroke-dasharray: {} 200; transition: stroke-dasharray .4s ease", v.part) />
                            <circle node_ref=arc_ref cx="50%" cy="50%" pathLength="100" style=css!("r: calc(50% - 7px); fill: none; stroke: var(--edge); stroke-width: 11px; stroke-dasharray: {} 200", hold) />
                        </svg>
                    </Show>
                    <div node_ref=pop_ref title=at!(tip) style="position: absolute; inset: 0">
                        <button type="button" aria-label=at!(v.aria) on:click=tap on:contextmenu=menu on:pointerdown=down on:keydown=key_down on:keyup=key_up on:focusout=move |_| quit() style=css!("position: absolute; inset: 0; width: 100%; height: 100%; box-sizing: border-box; padding: 0 {}px {}px; border: {}; border-radius: 50%; background: {}; box-shadow: inset 0 -{}px 0 {}{}; color: {}; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: {}px; font-family: Nunito, sans-serif; text-align: center; cursor: {}; outline-offset: {}px; touch-action: {}; -webkit-touch-callout: none; transition: background .3s ease, box-shadow .3s ease, transform .09s ease, filter .15s ease", v.px, v.pb, v.rim, v.bg, v.lip, v.foot, v.glow, v.tone, v.gp, hand, v.gap, rub)>
                            <span aria-hidden="true" style="position: absolute; left: 18%; top: 11%; width: 21%; height: 10%; border-radius: 50%; background: #ffffff; opacity: .6; rotate: -36deg" />
                            <span aria-hidden="true" style=css!("flex: none; position: relative; width: {}px; height: {}px; transition: width .55s cubic-bezier(.3,1.3,.5,1), height .55s cubic-bezier(.3,1.3,.5,1)", v.glyph, v.glyph)>
                                <span style=css!("position: absolute; left: 50%; top: 50%; width: 48px; height: 48px; margin: -24px; transform: scale({}); transition: transform .55s cubic-bezier(.3,1.3,.5,1)", v.zoom)>
                                    <Show when=yes!(v.open)>
                                        <Icon icon=icon size=48.0 fill="#ffffff" stroke="var(--hink)" w=1.9 />
                                    </Show>
                                    <Show when=yes!(v.done)>
                                        <span style="display: block; animation: bz-tick .36s ease">
                                            <Icon icon="check" size=48.0 fill="none" stroke="var(--tink)" w=3.4 />
                                        </span>
                                    </Show>
                                </span>
                            </span>
                            <span style=css!("max-width: 100%; font-size: {}px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; text-wrap: balance; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; transition: font-size .5s ease", v.fs)>
                                <span>{txt!(title)}</span>
                            </span>
                            <Show when=yes!(v.has_sub)>
                                <span style=css!("max-width: {}px; font-size: {}px; line-height: 1.1; font-weight: 800; transition: font-size .5s ease", v.sw, v.cs)>
                                    <span>{txt!(v.sub)}</span>
                                </span>
                            </Show>
                        </button>
                    </div>
                    <div node_ref=star_ref aria-hidden="true" style="position: absolute; left: 50%; top: 50%; width: 0; height: 0; pointer-events: none" />
                </div>
            </div>
        </div>
    }
}

/// Kích thước và màu tính từ các prop.
#[derive(Clone, PartialEq)]
struct Look {
    off: f64,
    bl: f64,
    d: f64,
    px: f64,
    pb: f64,
    gp: f64,
    lip: f64,
    glyph: f64,
    fs: f64,
    cs: f64,
    sw: f64,
    gap: u8,
    hollow: u8,
    /// Đã được bao nhiêu phần trăm Daily goal, khi chưa đủ.
    part: f64,
    dur: String,
    delay: String,
    zoom: String,
    bg: &'static str,
    tone: &'static str,
    rim: &'static str,
    foot: &'static str,
    line: &'static str,
    glow: String,
    picked: String,
    done: bool,
    open: bool,
    has_sub: bool,
    sub: String,
    aria: String,
}

/// Mười hai mảnh giấy bắn ra quanh bong bóng rồi tự biến mất.
fn confetti(star: &web_sys::Element, r: f64) {
    const HUES: [&str; 6] = ["var(--face)", "#ffd21f", "var(--edge)", "#5fdd9d", "#4cc3ff", "#ff8fc0"];
    for i in 0..12_u8 {
        let Ok(bit) = document().create_element("span") else { return };
        let turn = f64::from(i) / 12.0 * TAU + 0.2;
        let z = 11 + (i % 3) * 5;
        let far = r + 46.0 + f64::from(i % 4) * 10.0;
        let at = |q: f64| format!("translate({}px,{}px)", turn.cos() * q, turn.sin() * q);
        let half = -f64::from(z) / 2.0;
        let round = if i % 2 == 1 { "50%" } else { "3px" };
        let look = format!(
            "position:absolute;left:{half}px;top:{half}px;width:{z}px;height:{z}px;border-radius:{round};background:{}",
            HUES[usize::from(i % 6)]
        );
        let _ = bit.set_attribute("style", &look);
        let _ = star.append_child(&bit);
        let run = animate(
            &bit,
            json!([
                { "transform": format!("{} scale(.4)", at(r + 4.0)), "opacity": 1 },
                { "transform": format!("{} scale(1.1) rotate(140deg)", at(far)), "opacity": 1, "offset": 0.6 },
                { "transform": format!("{} scale(.3) rotate(220deg)", at(far + 16.0)), "opacity": 0 },
            ]),
            json!({ "duration": 950, "easing": "cubic-bezier(.2,.8,.4,1)" }),
        );
        match run {
            Some(run) => on_finish(&run, move || bit.remove()),
            None => bit.remove(),
        }
    }
}
