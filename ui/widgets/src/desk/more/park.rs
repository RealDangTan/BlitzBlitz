//! D14. Chợt nghĩ ra gì à? Đang làm mà nghĩ ra gì thì viết ra rồi làm tiếp, hết lượt app đưa lại từng ý.
//!
//! Ngoài lượt mà chưa có ý nào thì ô viết vẫn ở đó: ý đến lúc nào thì ghi được lúc đó, và người bật widget này luôn biết
//! nó đứng ở đâu.

use super::{Brief, Pinned, is_enter};
use crate::desk::State;
use crate::prelude::*;
use blitz_core::Idea;
use blitz_core::act::Jot;
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Park;
/// Vừa trả lời thì dòng đó đứng lại chừng này mili giây cho kịp thấy nó đi đâu.
const HOLD: u64 = 2600;
/// Nhiều ý hơn thì danh sách tự cuộn, px.
const TALL: f64 = 300.0;

#[derive(Clone, Copy, PartialEq)]
enum Fate {
    Open,
    Kept,
    Dropped,
}

#[derive(Clone, PartialEq)]
struct Line {
    id: Id,
    text: String,
    fate: Fate,
}

#[component]
pub fn ParkPin() -> impl IntoView {
    let s = State::here();
    let head = s.head(KIND);
    let hold = head.timer("park", "park-bar");
    let working = s.app.memo(|d, _| d.pomo_now().is_some_and(|p| p.kind.is_work()));
    let fresh = RwSignal::new(Vec::<Id>::new());
    let lines = s.app.memo(move |d, _| {
        let mut all: Vec<_> = fresh.with(|l| d.ideas.values().filter(|i| i.settled.is_none() || l.contains(&i.id)).collect());
        all.sort_by(|a, b| (a.created, &a.id).cmp(&(b.created, &b.id)));
        let line = |i: &Idea| {
            let fate = match (i.settled, &i.task) {
                (None, _) => Fate::Open,
                (_, Some(_)) => Fate::Kept,
                _ => Fate::Dropped,
            };
            Line { id: i.id.clone(), text: i.text.clone(), fate }
        };
        all.into_iter().map(line).collect::<Vec<_>>()
    });
    let count = Memo::new(move |_| lines.with(|l| l.iter().filter(|i| i.fate == Fate::Open).count()));
    let piled = calc(move || working.get() && count.get() > 0);
    let listed = calc(move || !working.get() && lines.with(|l| !l.is_empty()));
    let title = calc(move || if listed.get() { t!("Mấy ý lúc nãy") } else { KIND.label() }.to_owned());
    let hint = calc(move || if working.get() { t!("Viết ra, rồi làm tiếp") } else { t!("Viết ra cho nhẹ đầu") });
    let brief = calc(move || match count.get() {
        0 => Brief { text: KIND.label().into(), ..Brief::of(KIND) },
        n => {
            let text = if working.get() { t!("đang đậu ở đây") } else { t!("đợi bạn chọn") };
            Brief { value: t!("{n} ý", n), text: text.into(), short: n.to_string(), bright: !working.get(), ..Brief::of(KIND) }
        }
    });

    let text = RwSignal::new(String::new());
    let input = NodeRef::<html::Input>::new();
    let write = move |e: ev::KeyboardEvent| {
        let said = text.get_untracked();
        if !is_enter(&e) || said.trim().is_empty() {
            return;
        }
        e.prevent_default();
        text.set(String::new());
        // Đang trong lượt thì viết xong là quay lại việc, nên trả bàn phím về app đang làm.
        if working.get_untracked() && bridge::is_native() {
            if let Some(el) = input.get_untracked() {
                let _ = el.blur();
            }
            spawn_local(async {
                let _ = api::give_back().await;
            });
        }
        spawn_local(async move {
            if let Err(e) = s.app.act(Action::Jot(Jot::Idea(said.clone()))).await {
                text.try_update(|t| {
                    if t.is_empty() {
                        *t = said;
                    }
                });
                s.app.say(e.0);
            }
        });
    };
    let answer = move |line: Signal<Line>, keep: bool| {
        let id = line.with_untracked(|l| l.id.clone());
        fresh.update(|l| l.push(id.clone()));
        s.later(hold, HOLD, move || {
            fresh.try_set(Vec::new());
        });
        let (what, said) = if keep { (Jot::Keep { id }, t!("Đã thêm vào Inbox")) } else { (Jot::Drop { id }, t!("Đã bỏ ý này")) };
        s.app.send_undoable(Action::Jot(what), move |_| said.into());
    };
    on_cleanup(move || s.stop(hold));
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=title icon="lightbulb" hue="yellow" float=head.float pinned=head.pinned on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <Show when=yes!(listed)>
                    <div style=format!("margin-bottom: 9px; max-height: {TALL}px; overflow: hidden auto; scrollbar-width: thin; display: flex; flex-direction: column; gap: 7px")>
                        <Each list=lines key=|_, l| l.id.clone() let:l>
                            {
                            let open = calc(move || l.with(|l| l.fate == Fate::Open));
                            let done = calc(move || !open.get());
                            let kept = calc(move || l.with(|l| l.fate == Fate::Kept));
                            let dropped = calc(move || l.with(|l| l.fate == Fate::Dropped));
                            let hue = calc(move || if kept.get() { "mint" } else if dropped.get() { "gray" } else { "yellow" });
                            let ink = calc(move || if dropped.get() { "var(--ink-3)" } else { "var(--ink)" });
                            let through = calc(move || if open.get() { "none" } else { "line-through" });
                            let say = calc(move || if kept.get() { t!("đã vào Inbox") } else { t!("đã bỏ") });
                            view! {
                            <div data-hue=at!(hue) style="flex: none; min-height: 52px; box-sizing: border-box; padding: 4px 5px 4px 14px; border-radius: 14px; background: var(--tint); display: flex; align-items: center; gap: 4px">
                                <span style=css!("flex: 1; min-width: 0; font: 400 21px/24px 'Patrick Hand', 'Segoe Print', cursive; color: {}; text-decoration: {}; overflow-wrap: anywhere", ink, through)>
                                    <span>{txt!(l.text)}</span>
                                </span>
                                <Show when=yes!(open)>
                                    <button type="button" on:click=move |_| answer(l, true) style="flex: none; height: 40px; padding: 0 11px; border: 0; border-radius: 11px; background: transparent; font: 800 14px/20px Nunito, sans-serif; color: var(--blue); cursor: pointer">
                                        <span>{t!("Thành task")}</span>
                                    </button>
                                    <IconButton icon="x" label=t!("Bỏ ý này") kind="plain" size=38.0 glyph=17.0 w=2.6 on_press=move |_: ev::MouseEvent| answer(l, false) />
                                </Show>
                                <Show when=yes!(done)>
                                    <span role="status" style="flex: none; padding-right: 11px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">
                                        <span>{txt!(say)}</span>
                                    </span>
                                </Show>
                            </div>
                            }
                            }
                        </Each>
                    </div>
                </Show>
                <input node_ref=input aria-label=t!("Ý vừa nghĩ ra") placeholder=at!(hint) prop:value=txt!(text) on:input=move |e| text.set(event_target_value(&e)) on:keydown=write style="width: 100%; height: 50px; box-sizing: border-box; padding: 0 13px; border: 2px solid var(--line-2); border-radius: 13px; background: var(--page); font: 400 22px/26px 'Patrick Hand', 'Segoe Print', cursive; color: var(--ink)" />
                <Show when=yes!(piled)>
                    <div style="margin-top: 11px; display: flex; align-items: center; gap: 11px">
                        <span style="position: relative; flex: none; width: 52px; height: 42px">
                            <span style="position: absolute; left: 14px; top: 2px; width: 34px; height: 34px; border-radius: 5px; background: var(--light); transform: rotate(9deg)" />
                            <span style="position: absolute; left: 7px; top: 3px; width: 34px; height: 34px; border-radius: 5px; background: var(--light); box-shadow: 0 2px 0 var(--edge); transform: rotate(2deg)" />
                            <span style="position: absolute; left: 0; top: 4px; width: 34px; height: 34px; border-radius: 5px; background: var(--face); box-shadow: 0 3px 0 var(--edge); transform: rotate(-6deg); color: var(--hink); text-align: center; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 19px; line-height: 34px">
                                <span>{txt!(count)}</span>
                            </span>
                        </span>
                        <span style="font: 800 14px/19px Nunito, sans-serif; color: var(--ink-2); text-wrap: balance">
                            <span>{t!("ý đang đậu ở đây, hết lượt mình đưa lại")}</span>
                        </span>
                    </div>
                </Show>
            </WidgetBox>
        </Pinned>
    }
}
