//! D15. Nhật ký công việc: vừa làm được gì thì viết một dòng, app tự ghi giờ.

use super::super::focus;
use super::{Brief, Pinned, is_enter};
use crate::desk::State;
use crate::prelude::*;
use blitz_core::act::Jot;
use blitz_core::wire::WidgetKind;
use blitz_core::{Project, fmt, glance};

const KIND: WidgetKind = WidgetKind::Log;
/// Khung vừa bốn dòng mới nhất, như bản vẽ.
const MOST: usize = 4;

/// Nút xóa chỉ hiện khi chuột hay con trỏ ở dòng đó, để trang nhật ký vẫn gọn như giấy.
const ROW: &str = "[data-gone]{opacity:0;transition:opacity .15s ease}[data-log]:is(:hover,:focus-within) [data-gone]{opacity:1}";

#[derive(Clone, PartialEq)]
struct Line {
    id: Id,
    at: String,
    text: String,
    /// "Chốt 3 màn với quán An · App đặt bàn"
    say: String,
}

#[derive(Clone, PartialEq)]
struct Pick {
    id: Id,
    name: String,
    icon: String,
    hue: Word,
}

fn pick(p: &Project) -> Pick {
    let icon = if p.icon.is_empty() { "folder" } else { p.icon.as_str() };
    Pick { id: p.id.clone(), name: p.name.clone(), icon: icon.to_owned(), hue: p.hue.as_str() }
}

#[component]
pub fn LogPin() -> impl IntoView {
    let s = State::here();
    let lines = s.app.memo(|d, clock| {
        let line = |l: &blitz_core::LogLine| {
            let project = l.project.as_ref().and_then(|p| d.projects.get(p));
            let say = project.map_or_else(|| l.text.clone(), |p| format!("{} · {}", l.text, p.name));
            Line { id: l.id.clone(), at: fmt::hhmm(Clock::new(l.at, l.tz).minute()), text: l.text.clone(), say }
        };
        glance::log_on(d, clock.today(), MOST).into_iter().map(line).collect::<Vec<_>>()
    });
    let now = calc(move || fmt::hhmm(s.app.clock.get().minute()));

    // Chưa chọn gì thì theo dòng gần nhất. Chọn "Không gắn" cũng là đã chọn.
    let chosen = RwSignal::new(None::<Option<Id>>);
    let picks = s.app.memo(|d, _| d.live_projects().into_iter().filter(|p| p.closed.is_none()).map(pick).collect::<Vec<_>>());
    let last = s.app.memo(|d, _| glance::log_project(d).map(|p| p.id.clone()));
    let project = Memo::new(move |_| {
        let id = chosen.get().unwrap_or_else(|| last.get())?;
        picks.with(|l| l.iter().find(|p| p.id == id).cloned())
    });
    let has_picks = calc(move || picks.with(|l| !l.is_empty()));
    let open = RwSignal::new(false);
    let label = calc(move || project.with(|p| p.as_ref().map_or_else(|| t!("Gắn Project").to_owned(), |p| p.name.clone())));
    let icon = calc(move || project.with(|p| p.as_ref().map_or_else(|| "folder".to_owned(), |p| p.icon.clone())));
    let hue = calc(move || project.with(|p| p.as_ref().map_or("grape", |p| p.hue)));
    let tied = calc(move || project.with(Option::is_some));
    let free = calc(move || !tied.get());

    let text = RwSignal::new(String::new());
    let input = NodeRef::<html::Input>::new();
    let refocus = move || {
        if let Some(el) = input.get_untracked() {
            focus(&el);
        }
    };
    let choose = move |id: Option<Id>| {
        chosen.set(Some(id));
        open.set(false);
        refocus();
    };
    let write = move |e: ev::KeyboardEvent| {
        let said = text.get_untracked();
        if !is_enter(&e) || said.trim().is_empty() {
            return;
        }
        e.prevent_default();
        text.set(String::new());
        let project = project.with_untracked(|p| p.as_ref().map(|p| p.id.clone()));
        spawn_local(async move {
            if let Err(e) = s.app.act(Action::Jot(Jot::Log { text: said.clone(), project })).await {
                text.try_update(|t| {
                    if t.is_empty() {
                        *t = said;
                    }
                });
                s.app.say(e.0);
            }
        });
    };
    let shut = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" {
            // Esc chỉ đóng bảng chọn này.
            e.stop_propagation();
            open.set(false);
            refocus();
        }
    };
    let gone = move |l: Signal<Line>| {
        move |_: ev::MouseEvent| {
            let id = l.with_untracked(|l| l.id.clone());
            s.app.send_undoable(Action::Remove { items: vec![(Kind::LogLine, id)] }, |_| t!("Đã xóa nhật ký").into());
        }
    };
    let brief = calc(|| Brief { text: t!("Vừa làm được gì?").into(), ..Brief::of(KIND) });
    let head = s.head(KIND);
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="notebook-pen" hue="grape" float=head.float pinned=head.pinned on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <style>{ROW}</style>
                <div style="margin: 0 -2px; box-sizing: border-box; padding: 0 12px; border: 2px solid var(--line); border-radius: 15px; background: var(--paper) repeating-linear-gradient(transparent 0 37px, var(--line) 37px 39px)">
                    <Each list=lines key=|_, l| l.id.clone() let:l>
                        <div data-log title=at!(l.say) style="height: 39px; display: flex; align-items: center; gap: 11px; animation: bz-rise .2s ease">
                            <span style="flex: none; width: 40px; font: 800 13px/37px Nunito, sans-serif; color: var(--ink-3); font-variant-numeric: tabular-nums">
                                <span>{txt!(l.at)}</span>
                            </span>
                            <span style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 400 21px/37px 'Patrick Hand', 'Segoe Print', cursive">
                                <span>{txt!(l.text)}</span>
                            </span>
                            <span data-gone style="flex: none; margin-right: -8px">
                                <IconButton icon="x" label=t!("Xóa dòng này") kind="plain" size=34.0 glyph=15.0 w=2.6 on_press=gone(l) />
                            </span>
                        </div>
                    </Each>
                    <label style="height: 39px; display: flex; align-items: center; gap: 11px; cursor: text">
                        <span style="flex: none; width: 40px; font: 800 13px/37px Nunito, sans-serif; color: var(--tink); font-variant-numeric: tabular-nums">
                            <span>{txt!(now)}</span>
                        </span>
                        <input node_ref=input data-quiet aria-label=t!("Vừa làm được gì?") placeholder=t!("Vừa làm được gì?") prop:value=txt!(text) on:input=move |e| text.set(event_target_value(&e)) on:keydown=write style="flex: 1; min-width: 0; height: 36px; padding: 0; border: 0; outline: 0; background: transparent; font: 400 21px/26px 'Patrick Hand', 'Segoe Print', cursive; color: var(--ink)" />
                    </label>
                </div>
                <Show when=yes!(has_picks)>
                    <div style="margin-top: 11px">
                        <Chip label=label icon=icon hue=hue on=tied on_press=move |_: ev::MouseEvent| open.update(|o| *o = !*o) />
                    </div>
                    <Show when=yes!(open)>
                        <div role="group" aria-label=t!("Chọn Project") on:keydown=shut style="margin-top: 8px; padding-top: 9px; border-top: 2px dashed var(--line); max-height: 176px; overflow: hidden auto; scrollbar-width: thin; display: flex; flex-wrap: wrap; gap: 7px; animation: bz-drop .16s ease">
                            <Each list=picks key=|_, p| p.id.clone() let:p>
                                {
                                let on = calc(move || project.with(|now| now.as_ref().is_some_and(|now| p.with(|p| p.id == now.id))));
                                view! {
                                <Chip label=sig!(p.name) icon=sig!(p.icon) hue=sig!(p.hue) on=on on_press=move |_: ev::MouseEvent| choose(Some(p.with_untracked(|p| p.id.clone()))) />
                                }
                                }
                            </Each>
                            <Chip label=t!("Không gắn") icon="ban" on=free on_press=move |_: ev::MouseEvent| choose(None) />
                        </div>
                    </Show>
                </Show>
            </WidgetBox>
        </Pinned>
    }
}
