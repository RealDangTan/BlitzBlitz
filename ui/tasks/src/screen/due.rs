//! Thẻ nhắc trong cửa sổ chính. Màn Tasks hiện nó cạnh Zét của mình ([`super::talk::TalkBox`]), màn khác thì khung app
//! đặt thêm một Zét nhỏ ở góc ([`DueCorner`]). Trên PC thẻ thường hiện ngoài desktop, nên ở đây chỉ có khi người dùng đã
//! tắt việc đó ([`App::due_inside`]).
use crate::prelude::*;
use blitz_core::act::Later;
use blitz_core::fmt;
use blitz_core::remind::{Card, What as Due};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

/// Thẻ nhắc rộng bao nhiêu trên máy tính.
pub const WIDE: i32 = 300;

/// Gọi một lần cho cả cửa sổ chính. Phím ` đóng thẻ đang hiện, kể cả khi con trỏ nằm trong ô chữ; lúc đó dấu ấy không
/// được rơi vào ô.
pub fn listen_due(app: App) {
    app.watch_due();
    app.fetch_due();
    let card = app.due_card();
    // Giữ phím thì trình duyệt gửi lặp lại, nên cả lần nhấn đó chỉ đóng một thẻ.
    let mine = StoredValue::new(false);
    let press = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(move |e: web_sys::KeyboardEvent| {
        if e.code() != "Backquote" || e.ctrl_key() || e.alt_key() || e.meta_key() || e.shift_key() {
            return;
        }
        if !e.repeat() {
            let id = card.with_untracked(|c| c.as_ref().map(|c| c.id.clone()));
            mine.set_value(id.is_some());
            if let Some(id) = id {
                app.end_due(&id);
            }
        }
        if mine.get_value() {
            e.prevent_default();
            e.stop_immediate_propagation();
        }
    });
    let _ = window().add_event_listener_with_callback_and_bool("keydown", press.into_js_value().unchecked_ref(), true);
}

/// Lời nhắc nào đang hiện, để thẻ chỉ dựng lại khi sang lời nhắc khác.
pub fn due_key(card: Memo<Option<Card>>) -> Memo<Option<(Id, Millis)>> {
    Memo::new(move |_| card.with(|c| c.as_ref().map(|c| (c.id.clone(), c.at))))
}

/// Thẻ nhắc đã nối với dữ liệu.
#[component]
pub fn DueCard(card: Memo<Option<Card>>, tail: Signal<f64>) -> impl IntoView {
    let s = State::here();
    let read = move |f: fn(&Card) -> String| calc(move || card.with(|c| c.as_ref().map(f).unwrap_or_default()));
    let hue = calc(move || card.with(|c| c.as_ref().and_then(|c| c.icon.as_ref()).map_or("sky", |(_, hue)| hue.as_str())));
    let more = calc(move || card.with(|c| c.as_ref().map_or(0, |c| c.more)));
    let seen = calc(move || card.with(|c| c.as_ref().is_some_and(|c| !c.tick)));
    // Trả lời xong thì thẻ của lời nhắc này đi ngay, không đợi phần nền.
    let answer = move |f: fn(State, Card)| {
        move || {
            if let Some(c) = card.get_untracked() {
                s.app.end_due(&c.id);
                f(s, c);
            }
        }
    };
    let (open, done, close) = (answer(|s, c| s.app.go.set(Some(c.go()))), answer(State::answer_done), answer(|_, _| {}));
    let later = On::from(move |to: Later| {
        if let Some(c) = card.get_untracked() {
            s.app.end_due(&c.id);
            s.answer_later(c, to);
        }
    });
    view! {
        <ReminderCard title=read(|c| c.title.clone()) line=read(|c| c.line.clone()) icon=read(|c| c.icon.as_ref().map(|i| i.0.clone()).unwrap_or_default())
            hue=hue seen=seen more=more tail=tail keys=!Frame::here().touch phone=Frame::here().touch on_open=move |_| open() on_done=move |_| done() on_close=move |_| close() on_later=later />
    }
}

/// Zét cầm thẻ nhắc, cho những màn không có Zét ở góc.
#[component]
pub fn DueCorner() -> impl IntoView {
    let s = State::here();
    let card = s.app.due_card();
    let key = due_key(card);
    let on = calc(move || key.with(Option::is_some));
    let close = move |_: ev::MouseEvent| {
        if let Some(c) = card.get_untracked() {
            s.app.end_due(&c.id);
        }
    };
    // Trên điện thoại thì đứng trên thanh tab.
    let bottom = if s.phone { "calc(64px + max(20px, env(safe-area-inset-bottom, 0px)))" } else { "0" };
    let tail = Signal::stored(if s.phone { 22.0 } else { 34.0 });
    view! {
        <Show when=yes!(on)>
            <div data-phone=s.phone.then_some("") style=format!("position: fixed; right: 0; bottom: {bottom}; z-index: 56; pointer-events: none")>
                <ZetTalk phone=s.phone compact=true mood="wave" bubble=WIDE on_zet=close>
                    {move || key.get().map(|_| view! { <DueCard card=card tail=tail /> })}
                </ZetTalk>
            </div>
        </Show>
    }
}

impl State {
    fn answer_done(self, c: Card) {
        if !c.tick {
            return;
        }
        match c.what {
            Due::Task => self.finish(&c.id, None),
            Due::Habit => self.press_habit(&c.id),
        }
    }

    fn answer_later(self, c: Card, to: Later) {
        if c.what == Due::Task {
            self.snooze(&c.id, to);
            return;
        }
        let app = self.app;
        spawn_local(async move {
            match api::habit_later(&c.id, to).await {
                Ok(at) => app.say(again_text(at, &app.now())),
                Err(e) => app.say(e.0),
            }
        });
    }
}

/// "Nhắc lại: Hôm nay, 16:00"
pub fn again_text(at: Millis, now: &Clock) -> String {
    let then = Clock { now: at, ..*now };
    t!("Nhắc lại: {}, {}", fmt::day(then.today(), now.today()), fmt::time(then.minute()))
}
