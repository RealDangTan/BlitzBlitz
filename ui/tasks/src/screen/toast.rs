//! Thông báo vừa làm gì. Bản vẽ đặt nó ở ba chỗ, tùy cái gì đang che đáy màn.
use super::menus::Anchor;
use crate::prelude::*;
use crate::views::chat_on;
use blitz_core::list::Place;

const SHOWN_MS: u64 = 7000;
const UNDO: &str = vi!("Hoàn tác");

#[derive(Clone, Copy, PartialEq)]
pub enum ToastSpot {
    /// Ngay trên thanh Add task.
    Bar,
    /// Góc dưới trái, khi không có thanh Add task.
    Alone,
    /// Đáy điện thoại, đè lên bảng chi tiết hoặc khung chat đang che màn.
    Top,
}

/// Mỗi câu báo hiện 7 giây. Gọi một lần khi màn được vẽ.
pub fn hide_in_time(s: State) {
    Effect::new(move |_| match s.app.said.with(|x| x.as_ref().map(|x| x.no)) {
        Some(no) => s.later("toast", SHOWN_MS, move || {
            if s.app.said.with_untracked(|x| x.as_ref().is_some_and(|x| x.no == no)) {
                s.app.said.set(None);
            }
        }),
        None => {
            s.never("toast");
            s.just.set(None);
        }
    });
}

/// Có thanh Add task ở đáy.
pub fn has_bar(s: State) -> bool {
    !s.bare.get() && !matches!(s.place.get(), Place::Archive | Place::Someday | Place::Dropped)
}

pub fn alone(s: State) -> bool {
    s.app.said.with(Option::is_some) && !has_bar(s) && !(s.phone && s.sel.with(Option::is_some))
}

pub fn on_top(s: State) -> bool {
    s.phone && s.app.said.with(Option::is_some) && (s.sel.with(Option::is_some) || chat_on(s))
}

#[component]
pub fn SaidToast(at: ToastSpot) -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let text = calc(move || s.app.said.with(|x| x.as_ref().map(|x| x.text.clone()).unwrap_or_default()));
    let button = calc(move || s.app.said.with(|x| x.as_ref().and_then(|x| x.button.clone())));
    let undo = calc(move || button.with(|b| b.as_ref().is_some_and(|b| b.0 == t!(UNDO))));
    let more = calc(move || match button.get() {
        Some((label, _)) if label != t!(UNDO) => label,
        _ if s.just.with(Option::is_some) => t!("Đổi Effort").into(),
        _ => String::new(),
    });
    let press = move || {
        if let Some((_, run)) = button.get_untracked() {
            run.call(());
        }
    };
    let on_undo = move |_: ev::MouseEvent| {
        s.hold.set(vec![]);
        if s.talk.with_untracked(|t| matches!(t, Some(Talk::Result(_)))) {
            s.talk.set(None);
        }
        s.never("ask");
        press();
    };
    let on_more = move |e: ev::MouseEvent| match s.just.get_untracked().filter(|_| undo.get_untracked()) {
        Some(id) => effort_menu(s, id, Anchor::button(&e, true)),
        None => press(),
    };
    let on_close = move |_: ev::MouseEvent| s.app.said.set(None);
    let toast = view! { <Toast phone=phone text=text undo=undo more=more on_undo=on_undo on_more=on_more on_close=on_close /> };
    let most = if phone { "calc(100cqw - 20px)" } else { "620px" };
    match at {
        ToastSpot::Bar => {
            let left = calc(move || if phone && s.bar.get() { 10 } else { 0 });
            view! { <div style=move || format!("width: max-content; max-width: {most}; margin-left: {}px; pointer-events: auto; animation: bz-rise .22s ease", left.get())>{toast}</div> }.into_any()
        }
        ToastSpot::Alone => {
            let left = if phone { 10 } else { 22 };
            let low = calc(move || if phone && (s.talk.with(Option::is_some) || s.app.due.with(|l| !l.is_empty())) { 100 } else { 22 });
            view! { <div style=move || format!("position: absolute; left: {left}px; bottom: {}px; z-index: 8; width: max-content; max-width: {most}; animation: bz-rise .22s ease", low.get())>{toast}</div> }.into_any()
        }
        ToastSpot::Top => view! {
            <div style="position: absolute; left: 10px; right: 10px; bottom: calc(var(--kb, 0px) + 88px); z-index: 58; display: flex; justify-content: center; pointer-events: none">
                <div style="pointer-events: auto; animation: bz-rise .22s ease">{toast}</div>
            </div>
        }
        .into_any(),
    }
}

/// Chọn lại Effort cho việc vừa tick. XP tính lại theo mức mới.
fn effort_menu(s: State, id: Id, from: Anchor) {
    let now = s.task(&id).map(|t| t.effort);
    let items = Effort::ALL
        .iter()
        .map(|&e| {
            let id = id.clone();
            let press = move |_| {
                let id = id.clone();
                s.just.set(None);
                spawn_local(async move {
                    match s.app.act(Action::Edit { ids: vec![id], edits: vec![Edit::Effort(e)] }).await {
                        Ok(r) => {
                            s.app.say_undo(format!("Effort: {}{}", e.label(), super::ops::gains_text(&r)), r.batch);
                            s.wait_to_ask();
                        }
                        Err(e) => s.app.say(e.0),
                    }
                });
            };
            MenuItem::new(super::cards::up(e.label()), "clock", press).on(now == Some(e))
        })
        .collect();
    s.menu_at(from, "Effort", 200.0, items);
}
