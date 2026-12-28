//! Lớp trên desktop: một cửa sổ trong suốt phủ mỗi màn hình. Phần nền của nó là `shell/src/desk.rs`.
//!
//! Từ `WidgetScreen.dc.html` của bản vẽ. Bản vẽ giả cả màn hình nền; ở đây chỉ có những gì nổi trên màn hình thật.

mod acts;
mod bar;
mod due;
mod hold;
mod inbox;
mod isle;
pub mod more;
mod news;
mod order;
mod pins;
pub mod place;
mod pomo;
pub mod rows;
mod state;
mod tuck;
mod zet;
mod zet_menu;
mod zones;

pub use state::{Carry, State, Thing, widget};

use crate::prelude::*;
use blitz_core::wire::DeskInfo;
use js_sys::Reflect;
use place::Stage;
use rows::PomoView;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

/// Chân Zét cách đáy khung của nó 2 px, nên hạ xuống chừng đó để đứng đúng trên taskbar.
const FLOOR: f64 = -2.0;

/// Góc nóng nở ra; thẻ nhắc hiện lên; Zét nhảy từ dưới mép màn hình lên, và nhảy xuống để đi. Từ `pet-` trở đi là của Đảo
/// nhỏ: thú thở, chớp mắt, vẫy đuôi, nhảy lên vui, trứng lắc, sóng, và các bảng hiện lên. `ph-` là đồ vật trong nhà của thú.
const MOVES: &str = "@keyframes wg-corner{from{transform:scale(.25)}}\
@keyframes wg-rise{from{transform:translateY(14px) scale(.96);opacity:0}}\
@keyframes zet-in{0%{transform:translateY(var(--drop));animation-timing-function:cubic-bezier(.2,.7,.3,1)}62%{transform:translateY(-30px);animation-timing-function:ease-in}}\
@keyframes zet-out{0%{transform:none;animation-timing-function:ease-out}32%{transform:translateY(-26px);animation-timing-function:ease-in}100%{transform:translateY(var(--drop))}}\
@keyframes pet-breathe{50%{transform:scale(1.025,.965)}}\
@keyframes pet-blink{0%,94%,100%{transform:none}97%{transform:scaleY(.1)}}\
@keyframes pet-wag{50%{transform:rotate(7deg)}}\
@keyframes pet-hop{0%,100%{transform:none}25%{transform:scale(1.1,.86)}55%{transform:translateY(-16px) scale(.95,1.06)}80%{transform:scale(1.07,.92)}}\
@keyframes pet-egg{0%,72%,100%{transform:none}78%,90%{transform:rotate(-6deg)}84%,96%{transform:rotate(6deg)}}\
@keyframes pet-doze{50%{transform:scale(1.05,.93)}}\
@keyframes pet-nod{0%,60%,100%{transform:none}78%{transform:translateY(4px) rotate(-5deg)}86%{transform:translateY(-3px)}}\
@keyframes pet-chew{50%{transform:scaleY(.62)}}\
@keyframes pet-munch{50%{transform:scale(1.03,.965)}}\
@keyframes pet-start{0%{transform:none}30%{transform:translateY(-13px) scale(.95,1.07)}65%{transform:scale(1.07,.92)}}\
@keyframes pet-lean{0%,100%{transform:rotate(-3deg)}50%{transform:rotate(-6deg) scale(1.02,.98)}}\
@keyframes pet-thump{0%,100%{transform:rotate(-4deg)}50%{transform:rotate(-4deg) translateX(2.5px) scale(1.015,.985)}}\
@keyframes pet-shake{0%,100%{transform:rotate(-5deg) scale(1.03,.97)}50%{transform:rotate(5deg) scale(.98,1.02)}}\
@keyframes pet-dangle{0%,100%{transform:rotate(-7deg)}50%{transform:rotate(7deg)}}\
@keyframes pet-dance{0%,100%{transform:translateX(-5px) rotate(-6deg)}25%,75%{transform:translateY(-7px) scale(.98,1.03)}50%{transform:translateX(5px) rotate(6deg)}}\
@keyframes pet-roll{0%{transform:none}12%{transform:scale(1.06,.92)}88%{transform:rotate(360deg) scale(1.04,.95)}100%{transform:rotate(360deg)}}\
@keyframes pet-run{0%,100%{transform:rotate(-3deg)}50%{transform:translateY(-7px) rotate(3deg)}}\
@keyframes pet-arm{50%{transform:rotate(-28deg)}}\
@keyframes ph-in{from{transform:translateY(10px);opacity:0}}\
@keyframes ph-pop{0%{transform:scale(.3);opacity:0}70%{transform:scale(1.12)}}\
@keyframes ph-rise{0%{transform:translateY(8px) scale(.5);opacity:0}25%{opacity:1}100%{transform:translateY(-46px) scale(1);opacity:0}}\
@keyframes ph-z{0%{transform:translate(0,10px) scale(.6);opacity:0}30%{opacity:1}100%{transform:translate(18px,-34px) scale(1.1);opacity:0}}\
@keyframes ph-drop{from{transform:translateY(-14px);opacity:0}30%{opacity:1}to{transform:translateY(150px);opacity:0}}\
@keyframes ph-nudge{0%,82%,100%{transform:none}87%,95%{transform:rotate(-9deg)}91%{transform:rotate(9deg)}}\
@keyframes ph-dash{to{stroke-dashoffset:-26}}\
@keyframes code-out{from{stroke-dashoffset:var(--gone)}to{stroke-dashoffset:100}}\
@keyframes ph-show{0%,12%{transform:none;opacity:0}22%{opacity:1}70%{transform:translate(92px,-74px) rotate(-10deg);opacity:1}84%,100%{transform:translate(92px,-74px) scale(.7);opacity:0}}\
@keyframes ph-bob{50%{transform:translateY(-4px)}}\
@keyframes ph-swim{from{transform:translateX(-26px)}50%{transform:translateX(26px) rotate(4deg)}to{transform:translateX(-26px)}}\
@keyframes isle-wave{50%{transform:translateX(9px)}}\
@keyframes isle-in{from{transform:translateY(14px);opacity:0}}\
@keyframes pg-in{from{transform:translateY(12px);opacity:0}}\
@keyframes pg-pop{0%{transform:scale(.6);opacity:0}70%{transform:scale(1.06)}}";

const LOOK: &str = "position: relative; width: 100%; height: 100vh; box-sizing: border-box; overflow: hidden; outline: 0; color: var(--ink); font-family: Nunito, 'Segoe UI', sans-serif; font-weight: 700; font-size: 15px; line-height: 1.35; user-select: none; -webkit-user-select: none";

/// Dữ liệu mà nhiều widget cùng đọc, tính một lần cho cả cửa sổ.
#[derive(Clone, Copy)]
pub struct Feed {
    pub tasks: Memo<Vec<blitz_core::Task>>,
    pub habits: Memo<Vec<(blitz_core::Habit, u32)>>,
    pub pomo: Memo<PomoView>,
}

impl Feed {
    fn new(s: State) -> Feed {
        use blitz_core::wire::WidgetKind::{Habit, Today};
        let app = s.app;
        Feed {
            tasks: app.memo(move |d, clock| rows::tasks(d, clock, s.widget(Today).options.late)),
            habits: app.memo(move |d, clock| rows::habits_now(d, clock, s.widget(Habit).options.left)),
            pomo: app.memo(move |d, _| {
                s.second.track();
                rows::pomo(d, &app.now(), s.minutes.get())
            }),
        }
    }

    pub fn here() -> Feed {
        expect_context()
    }
}

/// Lớp trên desktop của cửa sổ này.
#[component]
pub fn Desk() -> impl IntoView {
    let app = App::here();
    let stage = RwSignal::new(Stage::new(&whole_window(), (0.0, 0.0)));
    let ready = RwSignal::new(false);
    // Hỏi lại mỗi khi cửa sổ đổi cỡ, vì lúc đó các màn hình khác cũng có thể vừa đổi.
    let look = move || {
        spawn_local(async move {
            let info = api::desk().await.unwrap_or_else(|_| whole_window());
            let now = Stage::new(&info, taskbar());
            if stage.try_with_untracked(|was| *was != now) == Some(true) {
                stage.set(now);
            }
            if ready.try_get_untracked() == Some(false) {
                ready.set(true);
            }
        });
    };
    look();
    on_screens_changed(look);
    view! {
        <Show when=yes!(ready)>
            <Layer s=State::new(app, stage, FLOOR) />
        </Show>
    }
}

/// Mở trong trình duyệt thường thì cả trang là một màn hình.
fn whole_window() -> DeskInfo {
    let side = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0) as u32;
    DeskInfo { primary: true, size: (side(window().inner_width()), side(window().inner_height())), scale: 1.0, ..DeskInfo::default() }
}

fn screen(key: &str) -> Option<wasm_bindgen::JsValue> {
    Reflect::get(&Reflect::get(&window(), &"screen".into()).ok()?, &key.into()).ok()
}

/// Taskbar chiếm bao nhiêu bề ngang và bề dọc so với vùng làm việc.
fn taskbar() -> (f64, f64) {
    let side = |key| screen(key).and_then(|v| v.as_f64()).unwrap_or(0.0);
    let part = |all, work| {
        let (all, work) = (side(all), side(work));
        if bridge::is_native() && work > 0.0 { ((all - work) / work).max(0.0) } else { 0.0 }
    };
    (part("width", "availWidth"), part("height", "availHeight"))
}

/// Cửa sổ đổi cỡ, cắm thêm hay rút bớt màn hình.
fn on_screens_changed(look: impl Fn() + Copy + 'static) {
    if let Some(screen) = Reflect::get(&window(), &"screen".into()).ok().and_then(|s| s.dyn_into::<web_sys::EventTarget>().ok()) {
        let heard = Closure::<dyn Fn()>::new(look).into_js_value();
        let _ = screen.add_event_listener_with_callback("change", heard.unchecked_ref());
    }
    let live = window_event_listener(ev::resize, move |_| look());
    on_cleanup(move || live.remove());
}

/// Đặt con trỏ vào một thứ mà không làm trang cuộn theo.
pub fn focus(el: &web_sys::HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = el.focus_with_options(&options);
}

/// Đảo nhỏ mở ngay trong app, cho máy không có lớp trên desktop: một tấm trượt từ đáy lên.
#[component]
pub fn IsleSheet(on_close: On) -> impl IntoView {
    let room = window().inner_width().ok().and_then(|w| w.as_f64()).unwrap_or_default();
    let wide = room >= isle::OUTER.0 + 32.0;
    let across = if wide { isle::OUTER.0 } else { 312.0 };
    view! {
        <div style="position: fixed; inset: 0; z-index: 70">
            <style>{MOVES}</style>
            <Sheet title="" label=t!("Đảo nhỏ") on_close=on_close>
                <div style=format!("width: {across}px; margin: 0 auto")>
                    <isle::PetGame wide=wide />
                </div>
            </Sheet>
        </div>
    }
}

/// Mọi thứ nổi trên desktop. `children` nằm dưới cùng, cho trang trưng bày đặt hình nền giả.
#[component]
pub fn Layer(s: State, #[prop(default = LOOK)] look: &'static str, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    provide_context(s);
    provide_context(Feed::new(s));
    news::listen(s);
    kit::screen::stray_keys(On::from(move |e| s.on_key(e)));
    let poke = zones::watch(s);
    on_cleanup(move || s.stop_all());
    let high = calc(move || !s.stage.get().low);
    view! {
        <div>
            <style>{MOVES}</style>
            <div data-screen node_ref=s.root tabindex="-1"
                on:keydown=move |e| s.on_key(e)
                on:pointermove=move |e| s.cursor((e.client_x() as f64, e.client_y() as f64))
                on:pointerdown=move |e| s.on_down(e)
                on:animationend=move |_| poke()
                on:transitionend=move |_| poke()
                style=look>
                {children.map(|c| c())}
                <pins::Pins />
                <pins::Notes />
                <more::More />
                <zet::ZetCorner />
                <Show when=yes!(high)>
                    <bar::HotCorner />
                    <bar::BarHost />
                    <order::OrderHint />
                    <order::OrderMenu />
                    <due::DuePop />
                </Show>
                <Words />
            </div>
        </div>
    }
}

/// Câu thông báo ở đáy màn hình.
#[component]
fn Words() -> impl IntoView {
    let s = State::here();
    let said = s.app.said;
    let on = calc(move || said.with(Option::is_some));
    let text = calc(move || said.with(|s| s.as_ref().map(|s| s.text.clone()).unwrap_or_default()));
    let button = calc(move || said.with(|s| s.as_ref().and_then(|s| s.button.as_ref()).map(|(b, _)| b.clone()).unwrap_or_default()));
    let undo = calc(move || button.with(|b| b == t!("Hoàn tác")));
    let more = calc(move || Some(button.get()).filter(|b| b != t!("Hoàn tác")).unwrap_or_default());
    let press = move |_: ev::MouseEvent| {
        if let Some((_, press)) = said.get_untracked().and_then(|s| s.button) {
            press.call(());
        }
    };
    let bottom = calc(move || s.floor.get() + 26.0);
    view! {
        <Show when=yes!(on)>
            <div style=css!("position: absolute; left: 0; right: 0; bottom: {}px; z-index: 60; display: flex; justify-content: center; pointer-events: none", bottom)>
                <div class="hit" data-pop style="pointer-events: auto; animation: bz-rise .2s ease">
                    <Toast text=text undo=undo more=more on_undo=press on_more=press on_close=move |_| said.set(None) />
                </div>
            </div>
        </Show>
    }
}
