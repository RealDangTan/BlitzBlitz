//! Từ JumpGame.dc.html của bản vẽ.
//!
//! Một phút, chạm vào khối thì Zét chỉ loạng choạng rồi chạy tiếp: không thua, không trừ gì.
use crate::prelude::*;
use crate::sound;
use leptos::leptos_dom::helpers::AnimationFrameRequestHandle;
use wasm_bindgen::JsCast;

/// Một ván dài bấy nhiêu giây.
const TIME: f64 = 60.0;
/// Vận tốc lúc nhảy lên và gia tốc rơi, px mỗi giây.
const JUMP: f64 = 440.0;
const FALL: f64 = 1180.0;
/// Mép trái và mép phải của chân Zét.
const FEET: (f64, f64) = (44.0, 70.0);

struct Block {
    el: web_sys::HtmlElement,
    x: f64,
    w: f64,
    h: f64,
    hit: bool,
    past: bool,
}

impl Block {
    fn put(&self) {
        let flat = if self.hit { " scaleY(.55)" } else { "" };
        let _ = self.el.style().set_property("transform", &format!("translateX({:.1}px){flat}", self.x));
    }
}

/// Ván đang chơi. Vẽ thẳng lên từng khối, vì mỗi giây có sáu mươi lần đổi chỗ.
#[derive(Default)]
struct Run {
    blocks: Vec<Block>,
    frame: Option<AnimationFrameRequestHandle>,
    /// Đã chơi bao lâu, và lúc khối kế tiếp hiện ra. Giây.
    t: f64,
    next: f64,
    last: f64,
    /// Độ cao và vận tốc của Zét.
    y: f64,
    v: f64,
    /// Còn loạng choạng bao lâu.
    wobble: f64,
    made: u32,
}

/// Chỗ đứng của Zét ở một khoảnh khắc.
fn pose(run: &Run) -> String {
    let lean = match run.wobble {
        w if w > 0.13 => format!(" rotate({:.1}deg)", (run.t * 34.0).sin() * 14.0),
        w if w > 0.0 => " scale(1.12,.86)".into(),
        _ if run.y > 0.0 => " scale(.95,1.06)".into(),
        _ => format!(" translateY({:.1}px)", -(run.t * 11.0).sin().abs() * 3.0),
    };
    format!("translateY({:.1}px){lean}", -run.y)
}

#[component]
pub fn JumpGame(
    #[prop(into, optional)] on_close: On,
    /// Có tiếng khi nhảy và khi chạm khối.
    #[prop(into, optional)] sound: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let mode = RwSignal::new("idle");
    let n = RwSignal::new(0usize);
    let run = StoredValue::new_local(Run::default());
    let stage_ref = NodeRef::<html::Button>::new();
    let (bar_ref, blocks_ref, zet_ref) = (NodeRef::<html::Span>::new(), NodeRef::<html::Span>::new(), NodeRef::<html::Span>::new());

    let block = move |x: f64, h: f64, w: f64, hue: &str| {
        let el = document().create_element("span").ok()?.dyn_into::<web_sys::HtmlElement>().ok()?;
        let _ = el.set_attribute("data-hue", hue);
        el.style().set_css_text(&format!("position:absolute;bottom:0;left:0;width:{w}px;height:{h}px;box-sizing:border-box;border-radius:8px 8px 3px 3px;background:var(--face);border:3px solid var(--edge);border-bottom-width:0;transform-origin:50% 100%"));
        let block = Block { el, x, w, h, hit: false, past: false };
        let _ = block.el.style().set_property("transform", &format!("translateX({x}px)"));
        blocks_ref.get_untracked()?.append_child(&block.el).ok()?;
        Some(block)
    };
    // Hai khối đứng sẵn lúc chưa chơi.
    Effect::new(move |_| {
        if blocks_ref.get().is_some() {
            run.update_value(|r| r.blocks = [block(216.0, 34.0, 26.0, "coral"), block(268.0, 24.0, 30.0, "grape")].into_iter().flatten().collect());
        }
    });
    let look = move |el: NodeRef<html::Span>, transform: &str| {
        if let Some(el) = el.get_untracked() {
            let _ = web_sys::HtmlElement::style(&el).set_property("transform", transform);
        }
    };

    // Một khung hình. Trả về còn chơi tiếp không.
    let step = move |r: &mut Run| {
        let now = clock_ms();
        let dt = if r.last > 0.0 { ((now - r.last) / 1000.0).min(0.034) } else { 0.016 };
        let wide = stage_ref.get_untracked().map_or(308.0, |e| e.offset_width() as f64);
        r.last = now;
        r.t += dt;
        if r.y > 0.0 {
            r.y += r.v * dt;
            r.v -= FALL * dt;
            if r.y <= 0.0 {
                r.y = 0.0;
                r.wobble = r.wobble.max(0.12);
            }
        }
        r.wobble = (r.wobble - dt).max(0.0);
        if r.t > r.next && r.t < TIME - 2.0 {
            r.made += 1;
            let k = r.made;
            let hue = ["coral", "grape", "yellow", "pink", "sky"][k as usize % 5];
            r.blocks.extend(block(wide + 10.0, (20 + k * 17 % 24) as f64, (22 + k * 11 % 14) as f64, hue));
            r.next = r.t + 1.15 + (k * 37 % 10) as f64 / 12.0;
        }
        let go = (150.0 + r.t * 1.3) * dt;
        for b in &mut r.blocks {
            b.x -= go;
            if !b.hit && b.x < FEET.1 && b.x + b.w > FEET.0 && r.y < b.h - 5.0 {
                b.hit = true;
                r.wobble = 0.5;
                let _ = b.el.style().set_property("opacity", ".45");
                if sound.get_untracked() {
                    sound::bump();
                }
            }
            if !b.past && b.x + b.w < 40.0 {
                b.past = true;
                if !b.hit {
                    n.update(|n| *n += 1);
                }
            }
            b.put();
        }
        r.blocks.retain(|b| {
            let seen = b.x > -50.0;
            if !seen {
                b.el.remove();
            }
            seen
        });
        look(zet_ref, &pose(r));
        look(bar_ref, &format!("scaleX({:.4})", (1.0 - r.t / TIME).max(0.0)));
        if r.t < TIME {
            return true;
        }
        r.blocks.drain(..).for_each(|b| b.el.remove());
        look(zet_ref, "");
        mode.set("over");
        false
    };
    fn next_frame(run: StoredValue<Run, LocalStorage>, step: impl Fn(&mut Run) -> bool + Copy + 'static) {
        let frame = request_animation_frame_with_handle(move || {
            if run.try_update_value(step) == Some(true) {
                next_frame(run, step);
            }
        });
        run.try_update_value(|r| r.frame = frame.ok());
    }
    let quit = move || {
        if let Some(f) = run.try_update_value(|r| r.frame.take()).flatten() {
            f.cancel();
        }
    };
    let begin = move || {
        quit();
        run.update_value(|r| {
            r.blocks.drain(..).for_each(|b| b.el.remove());
            *r = Run { next: 0.9, ..Run::default() };
        });
        n.set(0);
        mode.set("play");
        if let Some(el) = stage_ref.get_untracked() {
            crate::desk::focus(&el);
        }
        next_frame(run, step);
    };
    on_cleanup(quit);

    let jump = move || {
        let up = run.try_update_value(|r| {
            let ground = r.y <= 0.0;
            if ground {
                r.v = JUMP;
                r.y = 0.1;
            }
            ground
        });
        if up == Some(true) && sound.get_untracked() {
            sound::hop();
        }
    };
    let playing = move || mode.get_untracked() == "play";
    let tap = On::<ev::PointerEvent>::from(move |e: ev::PointerEvent| {
        if e.button() == 0 && playing() {
            jump();
        }
    });
    let key = On::<ev::KeyboardEvent>::from(move |e: ev::KeyboardEvent| {
        if ![" ", "ArrowUp", "Enter"].contains(&e.key().as_str()) {
            return;
        }
        e.prevent_default();
        e.stop_propagation();
        if playing() {
            jump();
        } else if !e.repeat() {
            begin();
        }
    });
    let start = On::from(move |_: ev::MouseEvent| begin());

    let rest = calc(move || mode.get() != "play");
    let over = calc(move || mode.get() == "over");
    let ring = calc(move || if rest.get() { "" } else { "outline: 0;" });
    let mood = calc(move || if over.get() { "happy" } else { "idle" });
    let title = calc(move || if over.get() { t!("Qua được {} khối!", n.get()) } else { t!("Bấm để nhảy qua khối").into() });
    let act = calc(move || if over.get() { t!("Chơi lại") } else { t!("Chơi") }.to_owned());
    let on_phone = move |yes: &'static str, no: &'static str| calc(move || if phone.get() { yes } else { no });
    let tall = on_phone("position: absolute; inset: 0; display: flex; flex-direction: column;", "");
    let head = on_phone("54", "46");
    let hold = calc(move || if on_grab.is_set() { "cursor: grab; touch-action: none" } else { "" });
    let shut = calc(move || if phone.get() { 44.0 } else { 36.0 });
    let stage = on_phone("flex: 1; min-height: 0", "height: 164px");
    let fit = on_phone("left: 0; bottom: 140px; width: 74.4%; height: calc((100% - 140px) / 1.35); transform: scale(1.35); transform-origin: 0 100%", "inset: 0; width: 100%");
    let sign = on_phone("24%", "4px");
    let jump_say = on_phone(t!("Nhảy"), t!("Nhảy, bấm hoặc nhấn phím cách"));
    view! {
        <div>
            <section data-widget=t!("Zét nhảy") style=css!("{} width: 100%; box-sizing: border-box; background: #e3f5ff; border: 2px solid #97eac0; border-bottom-width: 6px; border-radius: 22px; overflow: hidden", tall)>
                <header on:pointerdown=fire!(on_grab) title=on_grab.is_set().then(|| t!("Kéo để xếp chỗ")) style=css!("flex: none; height: {}px; padding: 0 6px 0 16px; display: flex; align-items: center; gap: 10px; {}", head, hold)>
                    <h3 style="margin: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; color: #23284a">
                        {t!("Zét nhảy")}
                    </h3>
                    <span role="presentation" style="flex: 1; height: 10px; border-radius: 5px; background: #ffffff; overflow: hidden">
                        <span node_ref=bar_ref style="display: block; width: 100%; height: 100%; border-radius: 5px; background: #2fb873; transform-origin: 0 50%" />
                    </span>
                    <span aria-live="polite" style="min-width: 20px; text-align: right; font: 800 16px/1 Nunito, sans-serif; color: #07402a; font-variant-numeric: tabular-nums">
                        <span>{txt!(n)}</span>
                    </span>
                    <IconButton icon="x" label=t!("Đóng trò chơi") kind="plain" size=shut glyph=16.0 w=3.0 on_press=on_close />
                </header>
                <div style=css!("position: relative; {}", stage)>
                    <button type="button" data-cover node_ref=stage_ref aria-label=at!(jump_say) on:pointerdown=fire!(tap) on:keydown=fire!(key) style=css!("position: absolute; {}; padding: 0; border: 0; background: transparent; overflow: hidden; outline-offset: -5px; {} cursor: pointer; touch-action: none", fit, ring)>
                        <span aria-hidden="true" style="position: absolute; left: 0; right: 0; bottom: 0; height: 30px; background: #5fdd9d; border-top: 5px solid #2fb873; box-sizing: border-box" />
                        <span aria-hidden="true" node_ref=blocks_ref style="position: absolute; left: 0; bottom: 26px; width: 0; height: 0" />
                        <span node_ref=zet_ref style="position: absolute; left: 34px; bottom: 23px; width: 46px; height: 46px; transform-origin: 50% 100%">
                            <Zet size=46.0 hands=false mood=mood />
                        </span>
                    </button>
                    <Show when=yes!(phone)>
                        <div aria-hidden="true" on:pointerdown=fire!(tap) style="position: absolute; left: 0; right: 0; bottom: 0; height: 141px; background: #5fdd9d; cursor: pointer; touch-action: none" />
                    </Show>
                    <Show when=yes!(rest)>
                        <div style=css!("position: absolute; left: 0; right: 0; top: {}; display: flex; flex-direction: column; align-items: center; gap: 8px; pointer-events: none", sign)>
                            <span style="font: 800 16px/1.3 Nunito, sans-serif; color: #23284a">
                                <span>{txt!(title)}</span>
                            </span>
                            <span style="pointer-events: auto">
                                <Button label=act kind="color" hue="mint" icon="play" on_press=start />
                            </span>
                        </div>
                    </Show>
                </div>
            </section>
        </div>
    }
}
