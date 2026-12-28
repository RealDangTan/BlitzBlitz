//! Từ HabitPop.dc.html của bản vẽ. Thẻ nhắc của một Habit: bong bóng của màn Habit nằm giữa, nhấn giữ là ghi. Giữ tới đâu
//! hào quang vàng dâng lên tới đó, đủ thì bung ra. Habit bật "Nhật ký" thì ghi xong kể lại ngay trong thẻ.
//!
//! Trên điện thoại nó phủ cả màn hình (`full`). Chỗ khác thì là một pop-up nhỏ, rộng [`HABIT_POP`].
use crate::prelude::*;
use crate::reminder_card::LATER;
use blitz_core::act::Later;
use blitz_core::remind::HabitFace;
use serde_json::json;

/// Pop-up nhỏ rộng bao nhiêu. Năm mức sức của Nhật ký vừa đủ đứng một hàng.
pub const HABIT_POP: i32 = 340;

/// Giữ bao lâu thì ghi, tính bằng mili giây. Lâu hơn trên màn Habit một chút, để kịp thấy hào quang dâng lên.
const FILL: f64 = 800.0;
/// Rung dồn dần trong lúc giữ, rồi một cái thật đã khi ghi xong.
const RISE: [u32; 15] = [0, 100, 8, 130, 10, 110, 14, 95, 18, 80, 24, 60, 32, 45, 60];
const DONE: [u32; 3] = [90, 50, 140];

const BITS: [&str; 7] = ["#ffd21f", "#ff8a65", "#5fdd9d", "#ffd21f", "#4cc3ff", "#ff8fc0", "#c794ff"];

#[component]
pub fn HabitPop(
    #[prop(into)] d: Signal<HabitFace>,
    /// "21:00, đến giờ rồi"
    #[prop(into)]
    line: Signal<String>,
    #[prop(into, optional)] step: Signal<DueStep>,
    /// Phần thưởng của lần ghi vừa rồi.
    #[prop(into, optional)]
    prize: Signal<String>,
    #[prop(into, optional)] feel: Signal<u8>,
    #[prop(into, optional)] text: Signal<String>,
    /// Còn bao nhiêu lời nhắc đợi sau thẻ này.
    #[prop(into, optional)]
    more: Signal<usize>,
    /// Phủ cả màn hình.
    #[prop(optional)]
    full: bool,
    /// Mũi nhọn chỉ vào Zét, như ở `ReminderCard`. 0 là không có.
    #[prop(into, optional)]
    tail: Signal<f64>,
    /// Có bàn phím để bấm ` không.
    #[prop(optional)]
    keys: bool,
    /// Đã giữ đủ lâu.
    #[prop(into, optional)]
    on_hold: On<()>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_close: On,
    #[prop(into, optional)] on_later: On<Later>,
    #[prop(into, optional)] on_feel: On<u8>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_save: On<()>,
    #[prop(into, optional)] on_skip: On,
) -> impl IntoView {
    let is = move |s: DueStep| calc(move || step.get() == s);
    let (asks, won, tells) = (is(DueStep::Ask), is(DueStep::Won), is(DueStep::Tell));
    let charge = RwSignal::new(false);
    let hot = calc(move || charge.get() || won.get());
    let burst = RwSignal::new(0_u32);
    let hint_ref = NodeRef::<html::Div>::new();

    // Kể chuyện thì bong bóng nhỏ lại, nhường chỗ cho ô viết.
    let big = if full { big_bubble() } else { Signal::stored(78.0) };
    let r = calc(move || if tells.get() { 46.0 } else { big.get() });
    let air = if full { 58.0 } else { 38.0 };
    let tall = calc(move || 2.0 * (r.get() + if tells.get() { 24.0 } else { air }));

    let nudge = move || {
        if let Some(el) = hint_ref.get_untracked().filter(|_| !calm_motion()) {
            let at = |s: f64| json!({ "transform": format!("scale({s})") });
            animate(&el, json!([at(1.0), at(1.14), at(0.97), at(1.0)]), json!({ "duration": 380, "easing": "ease-out" }));
        }
    };
    let win = move || {
        if step.get_untracked() != DueStep::Ask {
            return;
        }
        charge.set(false);
        burst.update(|n| *n += 1);
        buzz(&DONE);
        on_hold.call(());
    };
    let on_charge = On::from(move |on: bool| {
        if step.get_untracked() != DueStep::Ask {
            return;
        }
        charge.set(on);
        buzz(if on { &RISE[..] } else { &[] });
        if !on {
            nudge();
        }
    });
    // Phím Enter và trình đọc màn hình không giữ được, nên một cú bấm của chúng là đủ.
    let tap = On::from(move |e: ev::MouseEvent| if e.detail() == 0 { win() } else if step.get_untracked() == DueStep::Ask { nudge() });

    let hue = calc(move || d.with(|d| d.hue.as_str()));
    let name = calc(move || t!("Nhắc giờ: {}", d.with(|d| d.title.clone())));
    let say = calc(move || match step.get() {
        DueStep::Ask => d.with(|d| t!("{}, nhấn giữ để ghi", d.title)),
        _ => d.with(|d| d.title.clone()),
    });
    let (days, today, goal) = (calc(move || d.with(|d| f64::from(d.days))), calc(move || d.with(|d| f64::from(d.today))), calc(move || d.with(|d| f64::from(d.goal.max(1)))));

    let first = NodeRef::<html::Section>::new();
    Effect::new(move |_| {
        if let Some(el) = first.get().filter(|_| full) {
            request_animation_frame(move || crate::dom::focus(&el));
        }
    });
    on_cleanup(move || {
        if charge.get_untracked() {
            buzz(&[]);
        }
    });

    let frame = if full {
        "position: fixed; inset: 0; z-index: 95; overflow: hidden; outline: 0; background: radial-gradient(circle at 50% 38%, var(--halo) 0, var(--tint) 44%, var(--paper) 100%); color: var(--ink); animation: bz-fade .2s ease"
    } else {
        "position: relative; width: 100%; box-sizing: border-box; background: var(--paper); border: 3px solid #ffd21f; border-radius: 22px; color: var(--ink)"
    };
    let inner = if full {
        "position: relative; width: 100%; height: 100%; box-sizing: border-box; overflow: hidden auto; overscroll-behavior: contain; padding: calc(var(--safe-top, env(safe-area-inset-top, 0px)) + 8px) 16px max(20px, env(safe-area-inset-bottom, 0px)); display: flex; flex-direction: column"
    } else {
        "position: relative; padding: 8px 10px 14px 14px; display: flex; flex-direction: column"
    };
    let point = calc(move || match tail.get() {
        0.0 => String::new(),
        x => format!("right: {x}px; bottom: -12px; border-right: 3px solid #ffd21f; border-bottom: 3px solid #ffd21f"),
    });
    view! {
        <div>
            <section node_ref=first tabindex=full.then_some("-1") role="alertdialog" aria-modal=full.then_some("true") aria-label=at!(name) data-hue=at!(hue) style=frame>
                <div data-scroll=full.then_some("") style=inner>
                    <Head d=d line=line more=more full=full keys=keys on_open=on_open on_close=on_close />
                    <span aria-hidden="true" style=if full { "flex: 1 1 0" } else { "display: none" } />
                    <div style=css!("position: relative; flex: none; height: {}px; transition: height .55s cubic-bezier(.3,1.3,.5,1)", tall)>
                        <Toys r=r off=tells />
                        <div style="position: absolute; left: 50%; top: 50%; width: 0; height: 0">
                            <Light r=r hot=hot charge=charge asks=asks full=full />
                            <div style=move || {
                                let (k, how) = if charge.get() { (0.93, "transform .9s ease-in") } else { (1.0, "transform .45s cubic-bezier(.3,1.6,.5,1)") };
                                format!("position: absolute; left: 0; top: 0; transform: scale({k}); transition: {how}")
                            }>
                                <div style=move || if charge.get() { "animation: hold-shake .16s linear .4s infinite" } else { "" }>
                                    <HabitBubble title=sig!(d.title) icon=sig!(d.icon) hue=hue times=days today=today goal=goal size=r center=true say=say
                                        fill=FILL slip=26.0 burst=calc(move || burst.get().to_string()) on_press=tap on_hold=move |()| win() on_charge=on_charge />
                                </div>
                            </div>
                            <Show when=yes!(won)>
                                <Boom r=r full=full />
                            </Show>
                        </div>
                    </div>
                    <Show when=yes!(asks)>
                        <div style="position: relative; z-index: 1; display: flex; flex-direction: column; align-items: center; gap: 10px">
                            <div node_ref=hint_ref aria-hidden="true" style=format!("font: 800 {}px/1.2 'Baloo 2', Nunito, sans-serif; text-align: center", if full { 24 } else { 18 })>
                                {move || if charge.get() { t!("Giữ nguyên nhé…") } else { t!("Nhấn giữ để ghi") }}
                            </div>
                            <Facts d=d full=full />
                        </div>
                    </Show>
                    <Show when=yes!(won)>
                        <Cheer d=d prize=prize full=full />
                    </Show>
                    <Show when=yes!(tells)>
                        <div data-scroll=(!full).then_some("") style=if full { "position: relative; z-index: 1; width: 100%; max-width: 480px; margin: 0 auto; animation: got-up .35s ease backwards" } else { "position: relative; z-index: 1; margin-right: 4px; max-height: calc(100vh - 330px); overflow: hidden auto; animation: got-up .35s ease backwards" }>
                            <HabitLogForm d=calc(move || LogView { hue: hue.get(), now: true, ..LogView::default() }) feel=feel text=text
                                on_feel=on_feel on_text=on_text on_save=on_save on_skip=on_skip on_drop=On::default() phone=full bare=true />
                        </div>
                    </Show>
                    <span aria-hidden="true" style=if full { "flex: 1.3 1 0" } else { "display: none" } />
                    <Show when=yes!(asks)>
                        <Wait full=full on_later=on_later />
                    </Show>
                </div>
                // Cả thẻ lóe vàng một cái lúc vừa ghi xong.
                <Show when=yes!(won)>
                    <span aria-hidden="true" style="position: absolute; inset: 0; border-radius: 19px; background: radial-gradient(circle at 50% 42%, #ffffff 0, #ffd21f 60%); opacity: 0; pointer-events: none; animation: hold-flash .55s ease-out" />
                </Show>
                <Show when=yes!(point)>
                    <span aria-hidden="true" style=css!("position: absolute; width: 18px; height: 18px; box-sizing: border-box; background: var(--paper); rotate: 45deg; {}", point) />
                </Show>
            </section>
        </div>
    }
}

/// Bong bóng to nhất mà màn hình điện thoại còn chừa đủ chỗ cho chữ và nút.
fn big_bubble() -> Signal<f64> {
    let look = || {
        let size = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or(640.0);
        let win = window();
        (size(win.inner_width()) * 0.34).min(size(win.inner_height()) * 0.19).clamp(78.0, 170.0).round()
    };
    let r = RwSignal::new(look());
    let on = window_event_listener(ev::resize, move |_| r.set(look()));
    on_cleanup(move || on.remove());
    r.into()
}

/// Giờ nhắc, còn mấy lời nhắc nữa và nút đóng. Tên dài thì bong bóng cắt bớt, nên ở đây viết cho đủ.
#[component]
fn Head(d: Signal<HabitFace>, line: Signal<String>, more: Signal<usize>, full: bool, keys: bool, on_open: On, on_close: On) -> impl IntoView {
    let long = calc(move || d.with(|d| if d.title.chars().count() > 22 { d.title.clone() } else { String::new() }));
    let rest = calc(move || format!("+{}", more.get()));
    let rest_label = calc(move || t!("Còn {} lời nhắc nữa", more.get()));
    let shut = if keys { t!("Đóng, chưa đổi gì (phím `)") } else { t!("Đóng, chưa đổi gì") };
    let (small, tap) = if full { (18, 44) } else { (15, 32) };
    view! {
        <div style="position: relative; z-index: 1; flex: none; display: flex; align-items: flex-start; gap: 6px">
            <button type="button" data-tap data-grab on:click=fire!(on_open) title=t!("Mở trong BlitzBlitz") style=format!("flex: 1; min-width: 0; min-height: {tap}px; padding: 0; border: 0; background: transparent; display: flex; flex-direction: column; align-items: flex-start; justify-content: center; color: var(--ink); text-align: left; cursor: pointer")>
                <Show when=yes!(long)>
                    <span style=format!("overflow-wrap: anywhere; font: 800 {}px/1.24 'Baloo 2', Nunito, sans-serif", small + 2)>{txt!(long)}</span>
                </Show>
                <span style=format!("display: flex; align-items: center; gap: 6px; font: 800 {small}px/1.3 Nunito, sans-serif; color: var(--ink-2)")>
                    <Icon icon="bell" size=f64::from(small) + 1.0 fill="#ffd21f" stroke="var(--sun-ink)" w=2.0 />
                    <span>{txt!(line)}</span>
                </span>
            </button>
            <Show when=yes!(more)>
                <span aria-label=at!(rest_label) title=at!(rest_label) style="flex: none; margin-top: 5px; padding: 1px 7px; border-radius: 9px; background: var(--sun-2); font: 800 13px/1.4 Nunito, sans-serif; color: var(--sun-ink)">
                    <span>{txt!(rest)}</span>
                </span>
            </Show>
            <span style="flex: none; display: flex; align-items: center">
                {keys.then(|| view! { <kbd aria-hidden="true" style="min-width: 18px; height: 20px; box-sizing: border-box; border: 2px solid var(--line); border-bottom-width: 3px; border-radius: 6px; display: flex; align-items: center; justify-content: center; font: 800 13px/1 Nunito, sans-serif; color: var(--ink-3)">"`"</kbd> })}
                <IconButton icon="x" label=shut kind="plain" size=f64::from(tap) glyph=if full { 22.0 } else { 16.0 } w=3.0 on_press=on_close />
            </span>
        </div>
    }
}

/// Ánh sáng quanh bong bóng: tia xoay chậm, quầng vàng dâng lên khi đang giữ, đốm sáng bay vào, vòng vàng khép lại.
#[component]
fn Light(r: Signal<f64>, hot: Signal<bool>, #[prop(into)] charge: Signal<bool>, asks: Signal<bool>, full: bool) -> impl IntoView {
    let far = if full { 640.0 } else { 166.0 };
    let rays = move |color: &str, spin: &str| {
        format!("position: absolute; left: {0}px; top: {0}px; width: {1}px; height: {1}px; border-radius: 50%; background: repeating-conic-gradient({color} 0 9deg, transparent 9deg 22.5deg); -webkit-mask-image: radial-gradient(closest-side, #000 18%, transparent 96%); mask-image: radial-gradient(closest-side, #000 18%, transparent 96%); pointer-events: none; animation: got-rays {spin} linear infinite", -far, 2.0 * far)
    };
    let gold = move || {
        let (on, how) = if hot.get() { (0.75, "opacity .8s ease-in") } else { (0.0, "opacity .3s ease") };
        format!("{}; opacity: {on}; transition: {how}", rays("#ffd21f", "11s"))
    };
    let glow = move || {
        let half = r.get() + if full { 110.0 } else { 74.0 };
        let (on, k, how) = if hot.get() { (0.95, 1.0, ".85s cubic-bezier(.4,0,.7,1)") } else { (0.35, 0.72, ".35s ease") };
        format!("position: absolute; left: {0}px; top: {0}px; width: {1}px; height: {1}px; border-radius: 50%; background: radial-gradient(closest-side, #ffd21f 45%, transparent 100%); opacity: {on}; transform: scale({k}); transition: opacity {how}, transform {how}; pointer-events: none", -half, 2.0 * half)
    };
    let around = move |gap: f64| {
        let half = r.get() + gap;
        format!("position: absolute; left: {0}px; top: {0}px; width: {1}px; height: {1}px", -half, 2.0 * half)
    };
    let idle = calc(move || asks.get() && !charge.get());
    let spark = move |i: u32| {
        let (turn, z) = (f64::from(i) * 22.5 + f64::from(i % 3) * 6.0, 6 + (i % 3) * 3);
        let (time, wait) = (0.5 + f64::from(i % 4) * 0.09, f64::from(i) * 0.067);
        let color = ["#ffd21f", "#ffffff", "var(--face)", "#ffb400"][(i % 4) as usize];
        view! {
            <span style=move || format!("position: absolute; left: {0}px; top: {0}px; width: {z}px; height: {z}px; border-radius: 50%; background: {color}; opacity: 0; --a: {turn}deg; --r0: {1}px; --r1: {2}px; animation: hold-in {time}s ease-in -{wait}s infinite", -f64::from(z) / 2.0, r.get() + 10.0, r.get() + if full { 130.0 } else { 86.0 }) />
        }
    };
    view! {
        <span aria-hidden="true" style=format!("{}; opacity: .7", rays("var(--halo)", "46s")) />
        <span aria-hidden="true" style=gold />
        <span aria-hidden="true" style=glow />
        <Show when=yes!(idle)>
            <span aria-hidden="true" style=move || format!("{}; box-sizing: border-box; border: 5px solid #ffd21f; border-radius: 50%; opacity: 0; pointer-events: none; animation: hold-beat 2.2s ease-out infinite", around(14.0)) />
        </Show>
        <Show when=yes!(charge)>
            <span aria-hidden="true" style="position: absolute; left: 0; top: 0; pointer-events: none; animation: bz-fade .25s ease">
                {(0..16).map(spark).collect_view()}
            </span>
            <svg aria-hidden="true" style=move || format!("{}; overflow: visible; rotate: -90deg; pointer-events: none", around(24.0))>
                <circle cx="50%" cy="50%" pathLength="100" style="r: calc(50% - 4px); fill: none; stroke: #ffd21f; stroke-width: 8px; stroke-linecap: round; stroke-dasharray: 100 200; filter: drop-shadow(0 0 6px #ffb400); animation: hold-arc .8s linear .1s backwards" />
            </svg>
        </Show>
    }
}

/// Bong bóng con và ngôi sao trôi hai bên. Chỉ để vui mắt.
#[component]
fn Toys(r: Signal<f64>, off: Signal<bool>) -> impl IntoView {
    // Cách mép trái bao nhiêu phần trăm, cao thấp so với tâm theo bán kính, cỡ, màu.
    const DOTS: [(f64, f64, f64, &str); 6] =
        [(4.0, -0.62, 24.0, "sky"), (88.0, -0.86, 18.0, "pink"), (10.0, 0.52, 16.0, "mint"), (84.0, 0.36, 28.0, "grape"), (17.0, -1.12, 12.0, "yellow"), (79.0, 0.98, 13.0, "coral")];
    const STARS: [(f64, f64, f64); 4] = [(13.0, -0.12, 20.0), (80.0, -0.38, 24.0), (20.0, 0.98, 16.0), (91.0, 0.82, 17.0)];
    let place = move |x: f64, y: f64| format!("position: absolute; left: {x}%; top: calc(50% + {:.0}px)", y * r.get());
    view! {
        <div aria-hidden="true" style=move || format!("position: absolute; inset: 0; pointer-events: none; opacity: {}; transition: opacity .3s ease", u8::from(!off.get()))>
            {DOTS.iter().enumerate().map(|(i, &(x, y, z, hue))| view! {
                <span data-hue=hue style=move || format!("{}; width: {z}px; height: {z}px; border-radius: 50%; background: var(--face); box-shadow: inset 0 -{}px 0 var(--edge); animation: shop-float {}s ease-in-out -{}s infinite", place(x, y), (z / 7.0).ceil(), 3.2 + i as f64 * 0.45, i as f64 * 0.8) />
            }).collect_view()}
            {STARS.iter().enumerate().map(|(i, &(x, y, z))| view! {
                <span style=move || format!("{}; line-height: 0; animation: shop-star {}s ease-in-out -{}s infinite", place(x, y), 1.9 + i as f64 * 0.4, i as f64 * 0.7)>
                    <Icon icon="star" size=z fill="#ffd21f" stroke="#e0a800" w=2.0 />
                </span>
            }).collect_view()}
        </div>
    }
}

/// Vừa ghi xong: ba vòng sóng lan ra và một chùm giấy màu.
#[component]
fn Boom(r: Signal<f64>, full: bool) -> impl IntoView {
    let r = r.get_untracked();
    let wide = if full { 1.0 } else { 0.62 };
    let wave = |i: u32| {
        let color = ["#ffd21f", "#ffffff", "var(--face)"][i as usize];
        format!("position: absolute; left: {0}px; top: {0}px; width: {1}px; height: {1}px; box-sizing: border-box; border: 12px solid {color}; border-radius: 50%; opacity: 0; animation: hold-ring .85s cubic-bezier(.1,.6,.3,1) {2}s backwards", -r, 2.0 * r, f64::from(i) * 0.13)
    };
    let bit = |i: u32| {
        let turn = f64::from(i) * 360.0 / 34.0 + f64::from(i % 5) * 3.0;
        let far = r + wide * (90.0 + f64::from((i * 37) % 11) * 14.0);
        let w = 8 + (i % 4) * 3;
        let (h, corner) = if i.is_multiple_of(3) { (w, 99) } else { (w * 17 / 10, 3) };
        let time = 1.0 + f64::from(i % 5) * 0.13;
        format!("position: absolute; left: -{}px; top: -{}px; width: {w}px; height: {h}px; border-radius: {corner}px; background: {}; opacity: 0; --a: {turn}deg; --r0: {r}px; --r1: {far}px; --z: {}deg; animation: hold-out {time}s cubic-bezier(.1,.7,.3,1)", w / 2, h / 2, BITS[(i % 7) as usize], 160 + (i * 53) % 300)
    };
    view! {
        <span aria-hidden="true" style="position: absolute; left: 0; top: 0; z-index: 2; pointer-events: none">
            {(0..3).map(|i| view! { <span style=wave(i) /> }).collect_view()}
            {(0..34).map(|i| view! { <span style=bit(i) /> }).collect_view()}
        </span>
    }
}

/// Chuỗi, tuần này và mức ít nhất của Habit.
#[component]
fn Facts(d: Signal<HabitFace>, full: bool) -> impl IntoView {
    let chip = move |icon: &'static str, hue: &'static str, text: Signal<String>| {
        let small = if full { 15 } else { 13 };
        view! {
            <Show when=yes!(text)>
                <span data-hue=hue style=format!("max-width: 100%; box-sizing: border-box; padding: 5px 11px 5px 8px; border-radius: 99px; background: var(--tint); color: var(--tink); display: flex; align-items: center; gap: 6px; font: 800 {small}px/1.25 Nunito, sans-serif")>
                    <Icon icon=icon size=f64::from(small) + 2.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                    <span style="min-width: 0; overflow-wrap: anywhere">{txt!(text)}</span>
                </span>
            </Show>
        }
    };
    view! {
        <div style="max-width: 100%; display: flex; flex-wrap: wrap; justify-content: center; gap: 6px">
            {chip("flame", "coral", sig!(d.streak))}
            {chip("calendar-check", "sky", sig!(d.week))}
            {chip("feather", "mint", sig!(d.least))}
        </div>
    }
}

/// Câu mừng, dòng tin vui và phần thưởng.
#[component]
fn Cheer(d: Signal<HabitFace>, prize: Signal<String>, full: bool) -> impl IntoView {
    // Con số đổi ngay sau khi ghi, nên chốt câu mừng từ đầu để nó không nhảy sang câu khác giữa chừng.
    let word = d.with_untracked(HabitFace::cheer);
    let news = calc(move || d.with(HabitFace::news));
    let (big, small) = if full { (40, 19) } else { (26, 15) };
    view! {
        <div role="status" style=format!("position: relative; z-index: 1; min-height: {}px; display: flex; flex-direction: column; align-items: center; gap: 6px; text-align: center; animation: got-up .35s ease .1s backwards", if full { 150 } else { 112 })>
            <div style=format!("font: 800 {big}px/1.1 'Baloo 2', Nunito, sans-serif")>{word}</div>
            <div style=format!("display: flex; align-items: center; gap: 6px; font: 800 {small}px/1.3 Nunito, sans-serif; color: var(--ink-2)")>
                <Icon icon="flame" size=f64::from(small) + 3.0 fill="#ff8a65" stroke="#e0603a" w=2.0 />
                <span>{txt!(news)}</span>
            </div>
            <Show when=yes!(prize)>
                <span style=format!("max-width: 100%; box-sizing: border-box; padding: 5px 12px; border-radius: 12px; background: var(--sun-2); color: var(--sun-ink); font: 800 {}px/1.35 Nunito, sans-serif; text-wrap: balance; animation: shop-in .4s ease", small - 1)>{txt!(prize)}</span>
            </Show>
        </div>
    }
}

/// Nút "Báo lại" và các lựa chọn của nó.
#[component]
fn Wait(full: bool, on_later: On<Later>) -> impl IntoView {
    let picking = RwSignal::new(false);
    let idle = calc(move || !picking.get());
    let look = if full {
        "height: 50px; padding: 0 16px; border-radius: 16px; font: 800 16px/1 Nunito, sans-serif"
    } else {
        "height: 36px; padding: 0 5px; border-radius: 12px; font: 800 13.5px/1 Nunito, sans-serif"
    };
    let button = format!("{look}; flex: 1 1 auto; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 4px; display: flex; align-items: center; justify-content: center; gap: 7px; color: var(--ink-2); white-space: nowrap; cursor: pointer");
    let (one, each) = (button.clone(), StoredValue::new(button));
    let row = format!("position: relative; z-index: 1; flex: none; width: 100%; max-width: 440px; box-sizing: border-box; margin: {} auto 0; display: flex; gap: 6px", if full { "16px" } else { "12px" });
    view! {
        <div style=row>
            <Show when=yes!(idle)>
                <button type="button" aria-expanded="false" on:click=move |_| picking.set(true) style=one.clone()>
                    <Icon icon="clock" size=17.0 fill="none" stroke="var(--ink-2)" w=2.6 />
                    {t!("Báo lại")}
                </button>
            </Show>
            <Show when=yes!(picking)>
                <div role="group" aria-label=t!("Báo lại lúc nào") style=format!("flex: 1; min-width: 0; display: flex; flex-wrap: {}; gap: 6px; animation: bz-rise .16s ease", if full { "wrap" } else { "nowrap" })>
                    {LATER.map(|(label, to)| view! {
                        <button type="button" on:click=move |_| on_later.call(to) style=each.get_value()>{t!(label)}</button>
                    }).into_view()}
                </div>
            </Show>
        </div>
    }
}
