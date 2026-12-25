//! D23. Đã xong hôm nay: từng việc và Habit đã xong, mới nhất trước.
use super::{Brief, Pinned, State, WidgetKind};
use crate::prelude::*;
use blitz_core::model::Completion;
use blitz_core::time::MINUTE_MS;
use blitz_core::{fmt, recap};

const KIND: WidgetKind = WidgetKind::Done;
/// Nhiều hơn thì gộp vào dòng cuối, để widget không cao quá nửa màn hình nhỏ.
const ROWS: usize = 6;
/// Mới xong trong bấy nhiêu phút thì nói "vừa xong" thay cho giờ.
const JUST: Millis = 5 * MINUTE_MS;

#[derive(Clone, PartialEq)]
struct Line {
    id: Id,
    title: String,
    at: String,
    back: &'static str,
}

#[component]
pub fn DonePin() -> impl IntoView {
    let s = State::here();
    let all = s.app.memo(|d, clock| {
        let line = |(i, c): (usize, Completion)| Line {
            id: c.id,
            title: c.title,
            at: if clock.now - c.at < JUST { t!("vừa xong").into() } else { fmt::time(Clock { now: c.at, ..*clock }.minute()) },
            back: if i == 0 { "var(--tint)" } else { "transparent" },
        };
        recap::done_today(d, clock).into_iter().enumerate().map(line).collect::<Vec<_>>()
    });
    let count = calc(move || all.with(Vec::len));
    let none = calc(move || count.get() == 0);
    let rows = calc(move || all.with(|all| all.iter().take(ROWS).cloned().collect::<Vec<_>>()));
    let more = calc(move || match count.get().saturating_sub(ROWS) {
        0 => String::new(),
        n => t!("và {n} việc nữa", n),
    });
    let brief = calc(move || match count.get() {
        0 => Brief { text: t!("Cứ từ từ thôi").into(), ..Brief::of(KIND) },
        n => Brief { value: n.to_string(), text: t!("việc đã xong").into(), short: n.to_string(), ..Brief::of(KIND) },
    });
    let head = s.head(KIND);
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="list-checks" hue="mint" float=head.float pinned=head.pinned on_fold=head.fold on_pin=head.off on_grab=head.grab>
                <div style="display: flex; flex-direction: column">
                    <Each list=rows key=|_, r| r.id.clone() let:r>
                        <div data-hue="mint" style=css!("min-height: 40px; margin: 0 -4px; box-sizing: border-box; padding: 8px 10px; border-radius: 13px; background: {}; display: flex; align-items: center; gap: 11px", r.back)>
                            <span style="flex: none; width: 24px; height: 24px; box-sizing: border-box; border: 2px solid var(--edge); border-radius: 7px; background: var(--face); display: flex; align-items: center; justify-content: center">
                                <Icon icon="check" size=16.0 fill="none" stroke="var(--hink)" w=3.8 />
                            </span>
                            <span style="flex: 1; min-width: 0; font: 800 15px/20px Nunito, sans-serif; color: var(--ink); overflow-wrap: anywhere; text-wrap: balance">
                                <span>{txt!(r.title)}</span>
                            </span>
                            <span style="flex: none; font: 800 13px/20px Nunito, sans-serif; color: var(--ink-3); font-variant-numeric: tabular-nums">
                                <span>{txt!(r.at)}</span>
                            </span>
                        </div>
                    </Each>
                </div>
                <Show when=yes!(more)>
                    <div style="padding: 6px 6px 0; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-3)">
                        <span>{txt!(more)}</span>
                    </div>
                </Show>
                <Show when=yes!(none)>
                    <div style="padding: 6px 2px 4px; font: 700 15px/21px Nunito, sans-serif; color: var(--ink-2)">
                        <span>{t!("Xong việc nào thì việc đó nằm lại ở đây.")}</span>
                    </div>
                </Show>
            </WidgetBox>
        </Pinned>
    }
}
