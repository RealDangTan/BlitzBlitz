//! Thẻ nhắc trong cửa sổ chính. Màn Tasks hiện nó cạnh Zét của mình ([`super::talk::TalkBox`]), màn khác thì khung app
//! đặt thêm một Zét nhỏ ở góc ([`DueCorner`]). Lời nhắc Habit trên điện thoại thì phủ cả màn hình ([`DueFull`]). Trên PC thẻ thường hiện ngoài desktop, nên ở đây chỉ có khi người dùng đã
//! tắt việc đó ([`App::due_inside`]).
use crate::prelude::*;
use blitz_core::act::Later;
use blitz_core::fmt;
use blitz_core::remind::{Card, What as Due};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

/// Thẻ nhắc rộng bao nhiêu trên máy tính. Thẻ của Habit có bong bóng và chỗ kể nhật ký nên rộng hơn.
pub fn wide(card: Memo<Option<Card>>) -> i32 {
    if card.with(is_habit) { HABIT_POP } else { 300 }
}

fn is_habit(card: &Option<Card>) -> bool {
    card.as_ref().is_some_and(|c| c.what == Due::Habit)
}

/// Lời nhắc Habit có phủ cả màn hình không.
fn covers() -> bool {
    let frame = Frame::here();
    frame.touch || frame.phone
}

/// Lời nhắc nằm trong thẻ cạnh Zét: mọi lời nhắc, trừ những cái đang ở [`DueFull`].
pub fn corner_card(app: App) -> Memo<Option<Card>> {
    let (card, covers) = (app.due_card(), covers());
    Memo::new(move |_| card.get().filter(|c| !covers || c.what != Due::Habit))
}

/// Gọi một lần cho cả cửa sổ chính. Phím ` đóng thẻ đang hiện, kể cả khi con trỏ nằm trong ô chữ; lúc đó dấu ấy không
/// được rơi vào ô.
pub fn listen_due(app: App) {
    app.watch_due();
    app.fetch_due();
    watch_away(app);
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

/// Thẻ nhắc đã nối với dữ liệu. Đổi sang lời nhắc khác thì dựng lại, xem [`due_key`].
#[component]
pub fn DueCard(card: Memo<Option<Card>>, tail: Signal<f64>) -> impl IntoView {
    if card.with_untracked(is_habit) {
        return view! { <HabitDueCard card=card tail=tail /> }.into_any();
    }
    let s = State::here();
    let read = move |f: fn(&Card) -> String| calc(move || card.with(|c| c.as_ref().map(f).unwrap_or_default()));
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
        <ReminderCard title=read(|c| c.title.clone()) line=read(|c| c.line.clone())
            seen=seen more=more tail=tail keys=!Frame::here().touch phone=Frame::here().touch on_open=move |_| open() on_done=move |_| done() on_close=move |_| close() on_later=later />
    }
    .into_any()
}

#[component]
fn HabitDueCard(card: Memo<Option<Card>>, #[prop(into, optional)] tail: Signal<f64>, #[prop(optional)] full: bool) -> impl IntoView {
    let s = State::here();
    let Some(c) = card.get_untracked() else { return ().into_any() };
    let h = HabitDue::new(s.app, c.clone(), true);
    let more = calc(move || card.with(|c| c.as_ref().map_or(0, |c| c.more)));
    let (line, id, go) = (c.line.clone(), c.id.clone(), c.go());
    let hold = On::from(move |()| {
        // Dòng của Habit này trong Today đứng yên một lát rồi mới đi.
        s.keep(id.clone());
        s.react("jump");
        h.win();
    });
    let open = On::from(move |_: ev::MouseEvent| {
        h.close();
        s.app.go.set(Some(go.clone()));
    });
    let later = On::from(move |to: Later| {
        h.close();
        s.answer_later(c.clone(), to);
    });
    if full {
        back_closes(move |()| h.close());
    }
    view! {
        <HabitPop d=h.face line=line step=h.step prize=h.prize feel=h.feel text=h.text more=more tail=tail full=full keys=!Frame::here().touch
            on_hold=hold on_open=open on_close=move |_| h.close() on_later=later on_feel=On::from(move |n| h.feel.set(n)) on_text=On::from(move |t| h.text.set(t))
            on_save=On::from(move |()| h.close()) on_skip=move |_| h.skip() />
    }
    .into_any()
}

/// Lời nhắc Habit trên điện thoại, phủ cả màn hình. Khung app đặt một lần, trên mọi màn, nên đổi màn hay xoay máy thì
/// phần đang kể vẫn còn.
#[component]
pub fn DueFull() -> impl IntoView {
    let all = State::here().app.due_card();
    let card = Memo::new(move |_| all.get().filter(|c| c.what == Due::Habit));
    let key = due_key(card);
    covers().then_some(move || key.get().map(|_| view! { <HabitDueCard card=card full=true /> }))
}

/// Có tấm hay menu đang mở thì thẻ nhắc đợi tới lúc nó đóng, kẻo che mất nút ở đáy. Zét của màn Tasks cũng nằm dưới các tấm.
/// Mỗi màn là một lớp riêng, nên hạ `z-index` ở đây không đưa được thẻ xuống dưới tấm của màn đó.
///
/// Trừ khi người dùng vừa từ ngoài quay lại (`data-late`) và tấm đó mở từ trước lúc họ rời app (`data-left`): họ có thể vừa
/// bấm thông báo, mà Android đã gỡ nó rồi, nên phải thấy thẻ ngay. Màn Tasks có thẻ của riêng nó, nên thẻ ở đây (`over`) chỉ
/// hiện trong đúng trường hợp này.
const WAIT: &str = "[data-due-corner=over]{visibility:hidden}\
body:has([data-left]) [data-due-corner=over][data-late]{visibility:visible}\
body:has([data-cover][tabindex=\"-1\"]:not([aria-hidden]):not([data-left])) [data-due-corner],\
body:has([data-cover][tabindex=\"-1\"]:not([aria-hidden])) [data-due-corner]:not([data-late]){visibility:hidden}";

/// Những thứ có thể che thẻ nhắc: nền của tấm, menu, ngăn kéo, và trang riêng của điện thoại.
const COVERS: &str = "[data-cover][tabindex=\"-1\"]:not([aria-hidden]),.page";

/// Rời app thì đánh dấu những gì đang mở, quay lại thì ghi giờ, xem [`WAIT`]. Đánh dấu lúc rời, vì lúc quay lại thì chỗ mà
/// thông báo nhờ mở có thể đã mở xong.
fn watch_away(app: App) {
    if !Frame::here().touch {
        return;
    }
    window_event_listener_untyped("visibilitychange", move |_| {
        if !document().hidden() {
            app.back.set(app.now().now);
            return;
        }
        let Ok(open) = document().query_selector_all(COVERS) else { return };
        for i in 0..open.length() {
            if let Some(el) = open.item(i).and_then(|n| n.dyn_into::<web_sys::Element>().ok()) {
                let _ = el.set_attribute("data-left", "");
            }
        }
    });
}

/// Zét cầm thẻ nhắc, cho những màn không có Zét ở góc. `over` là màn Tasks, xem [`WAIT`].
#[component]
pub fn DueCorner(#[prop(optional)] over: bool) -> impl IntoView {
    let s = State::here();
    let card = corner_card(s.app);
    let key = due_key(card);
    let on = calc(move || key.with(Option::is_some));
    // Task đang mở sẵn ở màn Tasks thì người dùng đã thấy nó rồi.
    let late = move || key.with(|k| k.as_ref().is_some_and(|(id, at)| *at <= s.app.back.get() && !(over && s.sel.with(|open| open.as_ref() == Some(id)))));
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
            <style>{WAIT}</style>
            <div data-due-corner=if over { "over" } else { "" } data-late=move || late().then_some("") data-phone=s.phone.then_some("") style=format!("position: fixed; right: 0; bottom: {bottom}; z-index: 56; pointer-events: none")>
                <ZetTalk phone=s.phone compact=true mood="wave" bubble=calc(move || wide(card)) on_zet=close>
                    {move || key.get().map(|_| view! { <DueCard card=card tail=tail /> })}
                </ZetTalk>
            </div>
        </Show>
    }
}

impl State {
    fn answer_done(self, c: Card) {
        if c.tick {
            self.finish(&c.id, None);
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
