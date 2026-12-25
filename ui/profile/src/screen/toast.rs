//! Thông báo vừa làm gì, hiện 7 giây.
use super::menus::Anchor;
use super::ops::gains_text;
use crate::prelude::*;
use blitz_core::Effort;

const SHOWN_MS: u64 = 7000;
const UNDO: &str = vi!("Hoàn tác");

/// Gọi một lần khi màn được vẽ.
pub fn hide_in_time(s: State) {
    Effect::new(move |_| match s.app.said.with(|x| x.as_ref().map(|x| x.no)) {
        Some(no) => s.later("toast", SHOWN_MS, move || {
            if s.app.said.with_untracked(|x| x.as_ref().is_some_and(|x| x.no == no)) {
                s.app.said.set(None);
            }
        }),
        None => s.never("toast"),
    });
}

/// `phone` là chỗ đứng trên điện thoại, nơi đáy màn còn có TabBar hoặc dải ảnh nhỏ.
#[component]
pub fn SaidToast(phone: bool) -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.phone == phone && s.app.said.with(Option::is_some));
    let text = calc(move || s.app.said.with(|x| x.as_ref().map(|x| x.text.clone()).unwrap_or_default()));
    let button = calc(move || s.app.said.with(|x| x.as_ref().and_then(|x| x.button.clone())));
    let undo = calc(move || button.with(|b| b.as_ref().is_some_and(|b| b.0 == t!(UNDO))));
    let just = calc(move || s.just.get().filter(|j| s.app.said.with(|x| x.as_ref().is_some_and(|x| x.no == j.0))).map(|j| j.1));
    let more = calc(move || match button.get() {
        Some((label, _)) if label != t!(UNDO) => label,
        _ if just.with(Option::is_some) => t!("Đổi Effort").into(),
        _ => String::new(),
    });
    let press = move || {
        if let Some((_, run)) = button.get_untracked() {
            s.never("ask");
            run.call(());
        }
    };
    let on_more = move |e: ev::MouseEvent| match just.get_untracked().filter(|_| undo.get_untracked()) {
        Some(id) => effort_menu(s, id, &e),
        None => press(),
    };
    let at = move || match (phone, s.ask.with(Option::is_some)) {
        // Đang sắp khối thì đáy màn là khay, nên thông báo lên trên.
        (false, _) if s.arrange.get() => "position: absolute; left: 26px; top: 100px; z-index: 8; width: max-content; max-width: calc(100% - 52px); animation: bz-rise .22s ease".to_owned(),
        (true, _) if s.arrange.get() => "position: absolute; left: 12px; top: 68px; z-index: 60; width: max-content; max-width: calc(100% - 24px); animation: bz-rise .22s ease".to_owned(),
        (false, _) => "position: absolute; left: 22px; bottom: 22px; z-index: 8; width: max-content; max-width: calc(100% - 44px); animation: bz-rise .22s ease".to_owned(),
        (true, true) => "position: absolute; left: 12px; top: 100px; z-index: 60; width: max-content; max-width: calc(100% - 24px); animation: bz-rise .22s ease".to_owned(),
        (true, false) => {
            let low = if s.file.with(Option::is_some) { 152 } else { 84 };
            format!("position: absolute; left: 12px; bottom: calc(max(var(--kb, 0px), {low}px) + 12px); z-index: 60; width: max-content; max-width: calc(100% - 24px); animation: bz-rise .22s ease")
        }
    };
    view! {
        <Show when=yes!(on)>
            <div style=at>
                <Toast text=text undo=undo more=more on_undo=move |_| press() on_more=on_more on_close=move |_| s.app.said.set(None) />
            </div>
        </Show>
    }
}

/// Chọn lại Effort cho việc vừa tick. XP tính lại theo mức mới.
fn effort_menu(s: State, id: Id, e: &ev::MouseEvent) {
    let now = s.app.peek(|d| d.tasks.get(&id).map(|t| t.effort));
    let items = Effort::ALL
        .into_iter()
        .map(|effort| {
            let id = id.clone();
            let press = move |_| {
                let id = id.clone();
                s.just.set(None);
                spawn_local(async move {
                    match s.app.act(Action::Edit { ids: vec![id], edits: vec![Edit::Effort(effort)] }).await {
                        Ok(r) => {
                            s.app.say_undo(format!("Effort: {}{}", effort.label(), gains_text(&r)), r.batch);
                            s.ask_soon();
                        }
                        Err(e) => s.app.say(e.0),
                    }
                });
            };
            let label = effort.label();
            let label: String = label.chars().take(1).flat_map(char::to_uppercase).chain(label.chars().skip(1)).collect();
            MenuItem::new(label, "clock", press).on(now == Some(effort))
        })
        .collect();
    let from = match Anchor::button(e) {
        Anchor::Under(el) => Anchor::Over(el),
        other => other,
    };
    s.menu_at(from, "Effort", items);
}
