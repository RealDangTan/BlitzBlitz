//! D3. Chồng việc: có thứ chen vào thì việc đang làm nằm chờ ở trên, xong thì quay lại đúng việc đó.

use super::super::pomo::Aim;
use super::super::state::State;
use super::now::doing;
use super::{Brief, FrameTools, Pinned, is_enter};
use crate::prelude::*;
use blitz_core::act::Piling;
use blitz_core::wire::WidgetKind;
use blitz_core::{Halt, fmt, focus};

const KIND: WidgetKind = WidgetKind::Pile;
/// Màu của các tầng đang chờ, xoay vòng.
const HUES: [Word; 4] = ["yellow", "sky", "mint", "pink"];
/// Mỗi tầng lên cao thụt vào thêm chừng này px, tới một mức thì thôi để còn đọc được tên.
const INSET: usize = 10;
const MOST_INSET: usize = 80;

/// Một việc đang chờ.
#[derive(Clone, PartialEq)]
struct Floor {
    id: Id,
    title: String,
    /// Bị ngắt lúc nào: "15:07", hôm trước thì là "24/12".
    at: String,
    hue: Word,
    pad: usize,
}

#[derive(Clone, Default, PartialEq)]
struct Tower {
    floors: Vec<Floor>,
    /// Tên thứ đang làm. Trống khi chẳng có gì để ngắt.
    title: String,
    /// Đang làm việc nào, khi chưa có gì chen vào.
    task: Option<Id>,
    /// Đang làm một thứ chen vào, nên xong thì có chỗ để quay lại.
    cut: bool,
    /// Việc sẽ quay lại.
    next: Option<(Option<Id>, String)>,
}

impl Tower {
    fn of(d: &Data, clock: &Clock, ahead: Option<Id>) -> Tower {
        let pile = focus::pile(d);
        let many = pile.waiting.len();
        let floor = |(i, h): (usize, &Halt)| Floor {
            id: h.id.clone(),
            title: focus::halt_name(d, h),
            at: h.at.map(|at| when(at, clock)).unwrap_or_default(),
            hue: HUES[i % HUES.len()],
            pad: ((many - i) * INSET).min(MOST_INSET),
        };
        let name = |id: &Id| d.tasks.get(id).map(|t| t.title.clone()).unwrap_or_default();
        let title = match (&pile.now, &ahead) {
            (Some(h), _) => focus::halt_name(d, h),
            (None, Some(id)) => name(id),
            (None, None) if focus::round(d).is_some() => t!("Đang tập trung").into(),
            (None, None) => String::new(),
        };
        Tower {
            floors: pile.waiting.iter().enumerate().map(floor).collect(),
            title,
            task: ahead,
            // Tự bấm chạy lại đồng hồ của việc đầu tiên thì nó vẫn nằm trong chồng, nhưng không phải là thứ chen vào.
            cut: many > 0 || pile.now.as_ref().is_some_and(|h| h.at.is_none()),
            next: pile.waiting.last().map(|h| (h.task.clone(), focus::halt_name(d, h))),
        }
    }
}

fn when(at: Millis, clock: &Clock) -> String {
    let (day, today) = (clock.day_of(at), clock.today());
    if day == today { fmt::time(Clock { now: at, ..*clock }.minute()) } else { fmt::date(day, today) }
}

#[component]
pub fn PilePin() -> impl IntoView {
    let s = State::here();
    let ahead = doing(s);
    let tower = s.app.memo(move |d, clock| Tower::of(d, clock, ahead.get()));
    // Đang hỏi việc gì chen vào.
    let asking = RwSignal::new(false);
    let text = RwSignal::new(String::new());
    let input = NodeRef::<html::Input>::new();
    Effect::new(move |_| {
        if asking.get() {
            s.wake();
            request_animation_frame(move || {
                if let Some(el) = input.try_get_untracked().flatten() {
                    super::super::focus(&el);
                }
            });
        }
    });

    let cancel = move || {
        asking.set(false);
        text.set(String::new());
    };
    let halt = move || {
        let (old, from) = tower.with_untracked(|t| (t.title.clone(), t.task.clone()));
        let title = text.get_untracked();
        cancel();
        s.app.send_undoable(Action::Pile(Piling::Halt { title, from }), move |_| t!("Đã gác lại “{old}”", old));
    };
    let back = move |_: ev::MouseEvent| {
        cancel();
        let next = tower.with_untracked(|t| t.next.clone());
        // Việc cũ có thể không còn lượt nào, nên nhớ thêm ở đây để nó vẫn là việc trước mắt.
        if let Some((Some(id), _)) = &next {
            s.aim.set(Aim::Task(id.clone()));
        }
        s.app.send_undoable(Action::Pile(Piling::Back), move |_| match next {
            Some((_, title)) => t!("Quay lại “{title}”", title),
            None => t!("Xong rồi").to_owned(),
        });
    };
    let keys = move |e: ev::KeyboardEvent| {
        if is_enter(&e) {
            e.prevent_default();
            halt();
        } else if e.key() == "Escape" {
            e.stop_propagation();
            cancel();
        }
    };
    let on_text = On::<String>::from(move |t: String| text.set(t));
    let ask = move |_: ev::MouseEvent| asking.set(true);

    let brief = calc(move || {
        tower.with(|t| match t.floors.len() {
            0 => Brief { text: if t.title.is_empty() { KIND.label().into() } else { t.title.clone() }, ..Brief::of(KIND) },
            n => Brief { value: n.to_string(), text: t!("việc đang chờ").into(), short: n.to_string(), ..Brief::of(KIND) },
        })
    });
    let grab = s.head(KIND).grab;
    let idle = calc(move || !asking.get());
    let title = calc(move || match tower.with(|t| t.title.clone()) {
        none if none.is_empty() => t!("Chưa có việc nào").to_owned(),
        title => title,
    });
    let cut = calc(move || tower.with(|t| t.cut));
    let can_halt = calc(move || tower.with(|t| !t.cut && !t.title.is_empty()));
    let done = calc(move || if tower.with(|t| t.next.is_some()) { t!("Xong, quay lại") } else { t!("Xong rồi") }.to_owned());
    view! {
        <Pinned kind=KIND brief=brief>
            <section data-widget=KIND.label() style="width: 100%">
                <div on:pointerdown=fire!(grab) style="cursor: grab; touch-action: none">
                    <Each list=calc(move || tower.with(|t| t.floors.clone())) key=|_, f| f.id.clone() let:f>
                        <div data-hue=at!(f.hue) style=css!("height: 44px; margin: 0 {}px -8px; box-sizing: border-box; padding: 0 14px 8px; border: 2px solid var(--light); border-radius: 16px 16px 0 0; background: var(--halo); display: flex; align-items: center; gap: 9px; animation: bz-rise .2s ease", f.pad)>
                            <Icon icon="pause" size=16.0 fill="var(--tink)" stroke="var(--tink)" w=2.0 />
                            <span title=at!(f.title) style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 14px/20px Nunito, sans-serif; color: var(--tink)">
                                <span>{txt!(f.title)}</span>
                            </span>
                            <span style="font: 800 14px/20px Nunito, sans-serif; color: var(--tink); font-variant-numeric: tabular-nums">
                                <span>{txt!(f.at)}</span>
                            </span>
                        </div>
                    </Each>
                </div>
                <div style="position: relative; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 22px; padding: 9px 8px 14px 16px">
                    <div on:pointerdown=fire!(grab) style="cursor: grab; touch-action: none">
                        <div style="display: flex; align-items: center">
                            <span style="flex: 1; min-width: 0; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-3)">{t!("Đang làm")}</span>
                            <FrameTools kind=KIND />
                        </div>
                        <div style="padding-right: 8px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 21px; line-height: 1.15; color: var(--ink); text-wrap: balance; overflow-wrap: anywhere">
                            <span>{txt!(title)}</span>
                        </div>
                    </div>
                    <Show when=yes!(idle)>
                        <div style="margin-top: 13px; display: flex; flex-wrap: wrap; gap: 8px">
                            <Show when=yes!(cut)>
                                <Button label=done kind="primary" icon="undo-2" on_press=back />
                                <Button label=t!("Lại bị ngắt") kind="soft" on_press=ask />
                            </Show>
                            <Show when=yes!(can_halt)>
                                <Button label=t!("Bị ngắt") kind="color" icon="hand" hue="coral" on_press=ask />
                            </Show>
                        </div>
                    </Show>
                    <Show when=yes!(asking)>
                        <div style="margin-top: 11px; padding-right: 8px">
                            <input node_ref=input aria-label=t!("Việc gì chen vào?") placeholder=t!("Việc gì chen vào? Để trống cũng được") prop:value=txt!(text) on:input=fire!(on_text) on:keydown=keys style="display: block; width: 100%; height: 44px; box-sizing: border-box; padding: 0 12px; border: 2px solid var(--line-2); border-radius: 13px; background: var(--page); font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink); outline-offset: 2px" />
                            <div style="margin-top: 10px; display: flex; flex-wrap: wrap; gap: 6px">
                                <Button label=t!("Gác việc này lại") kind="color" hue="coral" on_press=move |_: ev::MouseEvent| halt() />
                                <Button label=t!("Thôi" @ "nút") kind="plain" on_press=move |_: ev::MouseEvent| cancel() />
                            </div>
                        </div>
                    </Show>
                </div>
            </section>
        </Pinned>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::Task;

    #[test]
    fn the_newest_interruption_sits_right_on_top_of_the_card() {
        let clock = Clock::new(1_800_000_000_000, 420);
        let mut d = Data::default();
        d.put(Task { id: "a".into(), created: Some(1), title: "Vẽ logo".into(), ..Task::default() }.into());
        let first = clock.now - 60_000;
        for (id, task, at) in [("1", Some("a"), Some(first)), ("2", None, Some(clock.now)), ("3", None, None)] {
            d.put(Halt { id: id.into(), created: Some(1), title: id.into(), task: task.map(Into::into), at, ended: None }.into());
        }
        let now = Tower::of(&d, &clock, Some("a".into()));
        let floors: Vec<_> = now.floors.iter().map(|f| (f.title.as_str(), f.hue, f.pad)).collect();
        assert_eq!(floors, [("Vẽ logo", "yellow", 20), ("2", "sky", 10)]);
        assert_eq!((now.title.as_str(), now.cut, now.next), ("3", true, Some((None, "2".to_owned()))));
    }

    #[test]
    fn with_nothing_waiting_the_card_shows_the_task_ahead() {
        let mut d = Data::default();
        d.put(Task { id: "a".into(), created: Some(1), title: "Vẽ logo".into(), ..Task::default() }.into());
        let now = Tower::of(&d, &Clock::new(0, 420), Some("a".into()));
        assert_eq!((now.title.as_str(), now.cut), ("Vẽ logo", false));
        assert_eq!(Tower::of(&d, &Clock::new(0, 420), None).title, "");
    }
}
