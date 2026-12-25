//! Zét trên desktop: đứng đâu cũng được, nói, đi dạo, mở Inbox, và cầm thẻ nhắc. Khi Zét đang tắt, nó chỉ nhảy lên lúc
//! có lời nhắc rồi đi hẳn.

use super::inbox::InboxBeside;
use super::place::{AIR, Beside};
use super::state::{Pop, Stand, State};
use super::zet_menu::ZetMenu;
use crate::prelude::*;
use ::parts::ReminderCard;
use blitz_core::act::Later;
use blitz_core::remind::Card;
use blitz_core::wire::WidgetKind;
use serde_json::json;

/// Đi dạo chậm rãi, mỗi px mất chừng này mili giây.
const PACE: f64 = 15.0;
/// Đi xa nhất bấy nhiêu px tính từ chỗ người dùng đặt.
const FAR: f64 = 230.0;
/// Thẻ nhắc: bề ngang, và chiều cao đủ cho tên dài hai dòng.
const CARD: (f64, f64) = (300.0, 150.0);

#[component]
pub fn ZetCorner() -> impl IntoView {
    let s = State::here();
    if s.stage.get_untracked().low {
        return None;
    }
    come_and_go(s);
    // Có thẻ nhắc thì Zét đứng yên cầm thẻ.
    Effect::new(move |_| {
        if s.card.with(Option::is_some) {
            untrack(|| s.halt());
        }
    });
    let on = Memo::new(move |_| s.has_zet());
    let seen = calc(move || s.stand.get().is_some());
    let cards = calc(move || s.card.get().into_iter().collect::<Vec<_>>());
    let inbox = calc(move || s.inbox_at().map(|(at, _)| at).into_iter().collect::<Vec<_>>());
    let menu = calc(move || match s.pop.get() {
        Some(Pop::Menu(at)) => vec![at],
        _ => Vec::new(),
    });
    let says = calc(move || on.get() && s.card.with(Option::is_none) && s.pop.with(Option::is_none) && s.say.with(|t| !t.is_empty()));
    let size = Memo::new(move |_| s.zet_size());
    let working = s.app.memo(|d, _| d.pomo_now().is_some_and(|p| p.kind.is_work() && p.ends.is_some()));
    let mood = calc(move || {
        let still = if s.card.with(Option::is_some) {
            "wave"
        } else if on.get() && working.get() {
            "think"
        } else {
            "idle"
        };
        s.mood.get().unwrap_or(still)
    });
    let look = calc(move || {
        let ((w, h), feet) = (size.get(), s.feet());
        let bottom = s.stage.get().h() - feet.1 + s.floor.get();
        let front = if s.pop.with(Option::is_some) || s.card.with(Option::is_some) { 44 } else { 13 };
        let walk = s.walk.get().map(|ms| format!("; transition: left {ms}ms linear")).unwrap_or_default();
        format!("position: absolute; left: {}px; bottom: {bottom}px; width: {w}px; height: {h}px; z-index: {front}{walk}", feet.0 - w / 2.0)
    });
    let jump = calc(move || {
        let ((_, h), feet) = (size.get(), s.feet());
        let drop = s.stage.get().h() - feet.1 + h + 12.0;
        // Lớp này đang ẩn thì phần nền cần một nhịp mới hiện nó ra, nên lúc nhảy lên có đợi một chút.
        let run = match s.stand.get() {
            Some(Stand::Up) => "; animation: zet-in .52s .14s both",
            Some(Stand::Down) => "; animation: zet-out .42s both",
            _ => "",
        };
        format!("display: block; --drop: {drop}px{run}")
    });
    let hint = calc(move || if on.get() { t!("Bấm để mở Inbox, kéo để dời chỗ, chuột phải để chỉnh") } else { t!("Bấm để đóng lời nhắc") });
    let hand = calc(move || if on.get() { "grab" } else { "pointer" });
    let open = calc(move || (s.pop.get() == Some(Pop::Inbox)).to_string());
    let body = NodeRef::<html::Button>::new();
    stroll(s, body);
    Some(view! {
        <Show when=yes!(seen)>
            <div style=look>
                <Show when=yes!(says)>
                    <Says />
                </Show>
                <button class="hit zet" node_ref=body type="button" data-cover aria-label=t!("Zét") aria-expanded=at!(open) title=at!(hint) on:pointerdown=move |e| s.grab_zet(e) on:click=move |_| s.tap_zet() on:contextmenu=move |e| s.open_zet_menu(e) style=css!("position: absolute; inset: 0; width: 100%; height: 100%; padding: 0; border: 0; border-radius: 30px; background: transparent; cursor: {}; touch-action: none", hand)>
                    <span style=jump>
                        <Zet size=calc(move || size.get().0) mood=mood />
                    </span>
                </button>
            </div>
        </Show>
        <Each list=inbox key=|_, _| () let:at>
            <InboxBeside at=at />
        </Each>
        <Each list=menu key=|_, p| (p.0 as i64, p.1 as i64) let:at>
            <ZetMenu at=at.get_untracked() />
        </Each>
        <Each list=cards key=|_, c| (c.id.clone(), c.at) let:c>
            <Due c=c />
        </Each>
    })
}

/// Zét có mặt khi đang bật, hoặc khi có thẻ nhắc cần nó cầm. Bật lên hay được gọi tới thì nhảy từ dưới mép màn hình lên;
/// tắt đi hay cầm thẻ xong mà đang tắt thì nhảy xuống, và sau đó không còn gì ở lại.
fn come_and_go(s: State) {
    let now = Memo::new(move |_| {
        let zet = s.widget(WidgetKind::Zet);
        (s.has_zet() || s.card.with(Option::is_some), zet.on && zet.desk)
    });
    // Chỗ đứng lúc còn mặt. Vừa tắt thì chỗ đã cất không còn tính nữa, mà nó phải nhảy xuống từ đúng chỗ đang đứng.
    let last = StoredValue::new((0.0, 0.0));
    Effect::new(move |_| {
        if now.get().0 {
            last.set_value(s.feet());
        }
    });
    Effect::new(move |was: Option<(bool, bool)>| {
        let (here, on) = now.get();
        let (was_here, was_on) = was.unwrap_or((false, on));
        match (was_here, here) {
            // Vừa mở app, hoặc vừa được kéo từ màn hình khác sang, thì nó đứng sẵn.
            (false, true) if on && was_on => {
                s.stop("stand");
                s.stand.set(Some(Stand::Here));
            }
            (_, true) if !was_here || on != was_on => {
                s.zet.set(None);
                s.stand.set(Some(Stand::Up));
                s.later("stand", 700, move || s.stand.set(Some(Stand::Here)));
            }
            (true, false) if on => {
                s.stop("stand");
                s.stand.set(None);
                s.zet.set(None);
            }
            (true, false) => {
                s.zet.set(Some(last.get_value()));
                s.stand.set(Some(Stand::Down));
                s.later("stand", if calm_motion() { 0 } else { 430 }, move || {
                    s.stand.set(None);
                    s.zet.set(None);
                });
            }
            _ => {}
        }
        (here, on)
    });
}

/// Câu Zét đang nói.
#[component]
fn Says() -> impl IntoView {
    let s = State::here();
    let at = Memo::new(move |_| s.stage.get().say(s.feet(), s.zet_size()));
    let look = calc(move || {
        let at = at.get();
        let (side, pack) = if at.flip { ("left", "flex-start") } else { ("right", "flex-end") };
        let edge = if at.under { "top" } else { "bottom" };
        format!("position: absolute; {side}: {}px; {edge}: calc(100% + 16px); width: 300px; display: flex; justify-content: {pack}; animation: bz-rise .2s ease", at.off)
    });
    view! {
        <div style=look>
            <ZetSay text=s.say tail=calc(move || at.get().tail) flip=calc(move || at.get().flip) under=calc(move || at.get().under) />
        </div>
    }
}

/// Kiểu của một thứ nổi lên trên đầu hoặc dưới chân Zét.
pub fn near(s: State, at: Beside, wide: f64) -> String {
    let (y, tall) = (s.feet().1, s.zet_size().1);
    let edge = if at.under {
        format!("top: {}px", y + AIR)
    } else {
        format!("bottom: {}px", s.stage.get().h() - y + s.floor.get() + tall + AIR)
    };
    format!("position: absolute; left: {}px; {edge}; width: {wide}px; z-index: 45", at.left)
}

/// Thẻ nhắc cạnh Zét.
#[component]
fn Due(#[prop(into)] c: Signal<Card>) -> impl IntoView {
    let s = State::here();
    // Đang mở Inbox thì thẻ nằm cạnh khung đó, và không có mũi nhọn vì nó không ở ngay trên đầu Zét.
    let at = Memo::new(move |_| match s.inbox_at() {
        Some((inbox, wide)) => s.stage.get().next_to(inbox, wide, CARD.0),
        None => s.stage.get().beside(s.feet(), s.zet_size(), CARD),
    });
    // Zét còn đang nhảy lên thì đợi nó đứng vững rồi thẻ mới hiện.
    let rise = if s.stand.get_untracked() == Some(Stand::Here) { "bz-rise .22s ease" } else { "wg-rise .22s .56s ease both" };
    let look = calc(move || format!("{}; animation: {rise}", near(s, at.get(), CARD.0)));
    let now = move || c.get_untracked();
    let open = move |_: ev::MouseEvent| {
        let c = now();
        s.end_due(&c.id);
        s.open_main(c.go());
    };
    let later = On::from(move |to: Later| s.due_later(now(), to));
    let icon = calc(move || c.with(|c| c.icon.as_ref().map(|i| i.0.clone()).unwrap_or_default()));
    let hue = calc(move || c.with(|c| c.icon.as_ref().map_or("sky", |i| i.1.as_str())));
    view! {
        <div class="hit" data-pop style=look>
            <ReminderCard title=sig!(c.title) line=sig!(c.line) icon=icon hue=hue seen=calc(move || !c.with(|c| c.tick)) more=sig!(c.more) tail=calc(move || at.get().tail) under=calc(move || at.get().under)
                on_open=open on_done=move |_| s.due_done(&now()) on_close=move |_| s.end_due(&now().id) on_later=later />
        </div>
    }
}

/// Lâu lâu Zét đi vài bước quanh chỗ của nó. Giữa hai lần đi không có gì chạy ngoài một cái hẹn giờ.
fn stroll(s: State, body: NodeRef<html::Button>) {
    let may = Memo::new(move |_| {
        let zet = s.widget(WidgetKind::Zet);
        s.has_zet() && zet.options.walk && s.stage.with(|stage| stage.on_floor(stage.zet(zet.at, s.zet_size())))
    });
    Effect::new(move |_| {
        if may.get() {
            wait(s, body);
        } else {
            s.stop("stroll");
        }
    });
}

fn wait(s: State, body: NodeRef<html::Button>) {
    let minutes = 4.0 + js_sys::Math::random() * 4.0;
    s.later("stroll", (minutes * 60_000.0) as u64, move || {
        walk(s, body);
        wait(s, body);
    });
}

fn walk(s: State, body: NodeRef<html::Button>) {
    let idle = !calm_motion()
        && !s.held.get_untracked()
        && s.mood.get_untracked().is_none()
        && s.say.with_untracked(String::is_empty)
        && s.pop.get_untracked().is_none()
        && s.card.with_untracked(Option::is_none)
        && !s.working();
    if !idle {
        return;
    }
    let (stage, size) = (s.stage.get_untracked(), untrack(|| s.zet_size()));
    let home = stage.zet(untrack(|| s.widget(WidgetKind::Zet).at), size);
    let to = stage.keep_zet((home.0 + (js_sys::Math::random() * 2.0 - 1.0) * FAR, home.1), size);
    let ms = (to.0 - s.feet_now().0).abs() * PACE;
    if ms < 60.0 * PACE {
        return;
    }
    s.walk.set(Some(ms as u32));
    s.zet.set(Some(to));
    s.later("walk", ms as u64, move || s.walk.set(None));
    if let Some(el) = body.try_get_untracked().flatten().and_then(|b| b.first_element_child()) {
        let steps = json!([
            { "transform": "rotate(0) translateY(0)" },
            { "transform": "rotate(-4deg) translateY(-4px)" },
            { "transform": "rotate(0) translateY(0)" },
            { "transform": "rotate(4deg) translateY(-4px)" },
            { "transform": "rotate(0) translateY(0)" },
        ]);
        let steps = animate(&el, steps, json!({ "duration": 640, "iterations": (ms / 640.0).round().max(1.0) }));
        s.steps.set_value(steps);
    }
}
