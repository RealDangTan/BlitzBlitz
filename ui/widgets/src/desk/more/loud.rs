//! D12. Nhắc to: việc bật "Nhắc to" thì tới giờ phủ cả màn hình, cho lúc mải làm mà không thấy thẻ nhắc.

use super::super::focus;
use super::super::state::active;
use crate::desk::State;
use crate::prelude::*;
use blitz_core::act::Later;
use blitz_core::fmt;
use blitz_core::remind::{self, Card};
use blitz_core::time::MINUTE_MS;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// Bao nhiêu giây không chạm phím hay chuột thì coi như người dùng đã ngừng tay.
const STILL: u32 = 2;
/// Đang gõ thì đợi nhiều nhất chừng này lần, mỗi lần một giây, rồi vẫn phủ: đây là việc người dùng dặn phải thấy.
const PATIENCE: u32 = 6;

/// Phủ lên khi người dùng ngừng tay, để chữ đang gõ không rơi vào hộp này.
fn cover(s: State, card: RwSignal<Option<Card>>, left: u32) {
    spawn_local(async move {
        let busy = left > 0 && bridge::is_native() && api::idle().await.is_ok_and(|n| n < STILL);
        if s.gone() || card.is_disposed() {
            return;
        }
        if busy {
            s.later("loud", 1000, move || cover(s, card, left - 1));
        } else {
            card.set(s.loud.get_untracked());
        }
    });
}

#[derive(Clone, Default, PartialEq)]
struct Face {
    time: String,
    title: String,
    /// "10 phút nữa" hoặc "Ngày mai", khi người dùng muốn được nhắc sớm. Đếm ngày thì là "Còn 3 ngày".
    ahead: String,
    /// Làm được ngay. Ghi chú và đếm ngày thì chỉ mở ra xem.
    tick: bool,
}

fn face(d: &Data, clock: &Clock, c: &Card) -> Face {
    let task = d.tasks.get(&c.id);
    // Đếm ngày còn giữ ngày định làm từ hồi nó là một việc, mà lời nhắc của nó tính theo ngày đang đếm.
    if let Some(t) = task.filter(|t| t.counting().is_some()) {
        let time = fmt::time(Clock { now: c.at, ..*clock }.minute());
        return Face { time, title: c.title.clone(), ahead: remind::words(clock, t, c.at), tick: c.tick };
    }
    let planned = task.and_then(|t| Some(clock.at(t.plan?.start, t.time?))).filter(|at| *at > c.at);
    let then = Clock { now: planned.unwrap_or(c.at), ..*clock };
    let left = (then.now - clock.now + MINUTE_MS - 1).div_euclid(MINUTE_MS);
    let ahead = if planned.is_none() || left <= 0 {
        String::new()
    } else if then.today() != clock.today() {
        fmt::day(then.today(), clock.today())
    } else if left < 60 {
        let n = left;
        t!("{n} phút nữa", n)
    } else {
        let n = (left + 30) / 60;
        t!("{n} giờ nữa", n)
    };
    Face { time: fmt::time(then.minute()), title: c.title.clone(), ahead, tick: c.tick }
}

/// Giữ phím Tab trong hộp.
fn trap(root: &HtmlElement, e: &ev::KeyboardEvent) {
    e.prevent_default();
    let Ok(all) = root.query_selector_all("button") else { return };
    let n = all.length();
    let here = active().and_then(|a| (0..n).find(|i| all.item(*i).is_some_and(|b| b.is_same_node(Some(&a)))));
    let next = match (here, e.shift_key()) {
        (None, _) => 0,
        (Some(0), true) => n.saturating_sub(1),
        (Some(i), true) => i - 1,
        (Some(i), false) => (i + 1) % n,
    };
    if let Some(b) = all.item(next).and_then(|b| b.dyn_into::<HtmlElement>().ok()) {
        focus(&b);
    }
}

#[component]
pub fn LoudCall() -> impl IntoView {
    let s = State::here();
    let card = RwSignal::new(None::<Card>);
    let on = calc(move || card.with(Option::is_some));
    let frame = NodeRef::<html::Div>::new();
    // Vừa bấm mở app chính, nên bàn phím phải ở lại đó chứ không trả về app cũ.
    let away = StoredValue::new(false);
    Effect::new(move |_| {
        let next = s.loud.get();
        s.stop("loud");
        // Đang phủ mà còn việc khác thì hiện luôn việc đó, không hạ xuống rồi phủ lại.
        if next.is_none() || on.get_untracked() {
            card.set(next);
        } else {
            cover(s, card, PATIENCE);
        }
    });
    let which = Memo::new(move |_| card.with(|c| c.as_ref().map(|c| (c.id.clone(), c.at))));
    Effect::new(move |was: Option<bool>| {
        let (was, open) = (was == Some(true), which.with(Option::is_some));
        untrack(|| s.redraw());
        if open {
            if !was {
                s.wake();
            }
            s.later("loud-focus", 60, move || {
                let first = frame.try_get_untracked().flatten().and_then(|f| f.query_selector("button").ok().flatten());
                if let Some(b) = first.and_then(|b| b.dyn_into::<HtmlElement>().ok()) {
                    focus(&b);
                }
            });
        } else if was && !away.get_value() && bridge::is_native() {
            spawn_local(async {
                let _ = api::give_back().await;
            });
        }
        away.set_value(false);
        open
    });
    on_cleanup(move || {
        s.stop("loud");
        s.stop("loud-focus");
    });

    let face = s.app.memo(move |d, clock| card.with(|c| c.as_ref().map(|c| face(d, clock, c))).unwrap_or_default());
    let say = calc(move || {
        let title = face.with(|f| f.title.clone());
        t!("Tới giờ: {title}", title)
    });
    let (go_label, go_icon) = (
        calc(move || if face.with(|f| f.tick) { t!("Làm luôn") } else { t!("Mở ra xem") }.to_owned()),
        calc(move || if face.with(|f| f.tick) { "play" } else { "" }.to_owned()),
    );
    let go = move |_: ev::MouseEvent| {
        let Some(c) = card.get_untracked() else { return };
        if c.tick {
            s.end_due(&c.id);
            s.app.send(Action::PomoStart { task: Some(c.id), minutes: None });
        } else {
            away.set_value(true);
            s.end_due(&c.id);
            s.open_main(c.go());
        }
    };
    let later = move |_: ev::MouseEvent| {
        if let Some(c) = card.get_untracked() {
            s.due_later(c, Later::Moment);
        }
    };
    let close = move || {
        if let Some(c) = card.get_untracked() {
            s.end_due(&c.id);
        }
    };
    let key = move |e: ev::KeyboardEvent| match e.key().as_str() {
        "Escape" => {
            // Khung bên ngoài cũng nghe Esc, và sẽ đóng thêm thứ khác.
            e.prevent_default();
            e.stop_propagation();
            close();
        }
        "Tab" => {
            if let Some(f) = frame.get_untracked() {
                trap(&f, &e);
            }
        }
        _ => {}
    };
    view! {
        <Show when=yes!(on)>
            <div node_ref=frame class="hit" role="alertdialog" aria-modal="true" aria-label=at!(say) tabindex="-1" on:keydown=key style="position: absolute; inset: 0; z-index: 90; background: var(--shade); display: flex; align-items: center; justify-content: center; outline: 0; animation: bz-fade .2s ease">
                <section data-hue="sky" style="position: relative; flex: none; width: 720px; height: 450px; box-sizing: border-box; border-radius: 18px; overflow: hidden; background: var(--face); color: var(--hink); animation: bz-rise .24s ease">
                    <svg aria-hidden="true" width="720" height="450" viewBox="0 0 720 450" style="position: absolute; inset: 0; display: block">
                        <circle cx="174" cy="218" r="190" style="fill: var(--light)" />
                        <circle cx="174" cy="218" r="128" style="fill: var(--tint)" />
                        <path d="M0 392Q180 350 360 384T720 372V450H0z" style="fill: var(--edge)" />
                    </svg>
                    <span style="position: absolute; left: 88px; top: 134px">
                        <Zet size=176.0 mood="wave" />
                    </span>
                    <div style="position: absolute; left: 350px; right: 34px; top: 82px">
                        <div style="display: flex; align-items: baseline; gap: 12px">
                            <span style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 58px; line-height: 60px; font-variant-numeric: tabular-nums">
                                <span>{txt!(face.time)}</span>
                            </span>
                            <span style="font: 800 18px/24px Nunito, sans-serif">
                                <span>{txt!(face.ahead)}</span>
                            </span>
                        </div>
                        <div style="margin-top: 8px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 35px; line-height: 41px; text-wrap: balance; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 4; -webkit-box-orient: vertical; overflow: hidden">
                            <span>{txt!(face.title)}</span>
                        </div>
                        <div style="margin-top: 26px; display: flex; flex-wrap: wrap; align-items: center; gap: 9px">
                            <Button label=go_label icon=go_icon on_press=go />
                            <Button label=t!("5 phút nữa") kind="soft" on_press=later />
                            <Button label=t!("Thôi" @ "nhắc") kind="soft" on_press=move |_: ev::MouseEvent| close() />
                        </div>
                    </div>
                </section>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::count::Count;
    use blitz_core::remind::What;
    use blitz_core::{Form, Plan, Task};

    #[test]
    fn a_countdown_tells_the_days_left_and_not_its_old_plan() {
        let day = |n| Day::from_ymd_opt(2026, 12, n).unwrap();
        let clock = Clock::new(Clock::new(0, 420).at(day(25), 540), 420);
        let mut data = Data::default();
        let count = Some(Count { ahead: Some(3), ..Count::on(day(28)) });
        let trip = Task { id: "t".into(), title: "Đi Đà Lạt".into(), form: Form::Count, count, plan: Some(Plan::on(day(26))), time: Some(540), ..Task::default() };
        data.put(trip.into());
        let card = Card { what: What::Task, id: "t".into(), at: clock.now, title: "Đi Đà Lạt".into(), line: String::new(), icon: None, tick: false, more: 0 };
        let face = face(&data, &clock, &card);
        assert_eq!((face.ahead.as_str(), face.time, face.tick), ("Còn 3 ngày", fmt::time(540), false));
    }
}
