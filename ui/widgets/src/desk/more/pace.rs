//! D11. Nhịp tuần này: mỗi Habit có Weekly goal là một hàng nấc, còn mấy nấc nữa là đủ.

use super::{Brief, Pinned};
use crate::desk::State;
use crate::prelude::*;
use blitz_core::glance::{self, Pace};
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Pace;
/// Nhiều Habit hơn thì danh sách tự cuộn, px. Vừa đúng bốn hàng.
const TALL: f64 = 320.0;

#[derive(Clone, PartialEq)]
struct Line {
    id: Id,
    name: String,
    icon: String,
    hue: Hue,
    text: String,
    say: String,
    /// Mỗi nấc là một buổi, `true` là đã làm.
    steps: Vec<bool>,
}

fn line(p: Pace) -> Line {
    let text = p.text();
    // Làm nhiều hơn mục tiêu thì hàng nấc vẫn chỉ đầy, không dài thêm.
    let steps = (0..p.goal).map(|i| i < p.days).collect();
    let say = if p.full { t!("{}, {}. Hôm nay đã ghi rồi", p.name, text) } else { t!("{}, {}. Bấm để ghi", p.name, text) };
    Line { id: p.id, name: p.name, icon: p.icon, hue: p.hue, text, say, steps }
}

#[component]
pub fn PacePin() -> impl IntoView {
    let s = State::here();
    let paces = s.app.memo(|d, clock| glance::paces(d, clock.today()));
    let shown = calc(move || paces.with(|l| !l.is_empty()));
    let lines = calc(move || paces.get().into_iter().map(line).collect::<Vec<_>>());
    let brief = calc(move || {
        let left = paces.with(|l| l.iter().map(|p| u32::from(p.left())).sum::<u32>());
        match left {
            0 => Brief { icon: "check", text: t!("đủ nhịp tuần rồi!").into(), ..Brief::of(KIND) },
            n => Brief { value: t!("{n} buổi", n), text: t!("nữa là đủ nhịp tuần").into(), short: n.to_string(), ..Brief::of(KIND) },
        }
    });
    let head = s.head(KIND);
    let press = move |l: Signal<Line>| move |_: ev::MouseEvent| s.press(&l.with_untracked(|l| l.id.clone()));
    view! {
        <Pinned kind=KIND brief=brief shown=shown>
            <WidgetBox title=KIND.label() icon="flame" hue="coral" float=head.float pinned=head.pinned on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <div style=format!("max-height: {TALL}px; overflow: hidden auto; scrollbar-width: thin; display: flex; flex-direction: column; gap: 9px")>
                    <Each list=lines key=|_, l| l.id.clone() let:l>
                        <button type="button" on:click=press(l) data-hue=at!(l.hue) aria-label=at!(l.say) title=at!(l.say) style="flex: none; margin: 0; width: 100%; box-sizing: border-box; padding: 10px 13px 11px; border: 0; border-radius: 17px; background: var(--tint); color: inherit; text-align: left; cursor: pointer">
                            <span style="display: flex; align-items: center; gap: 9px">
                                <Icon icon=sig!(l.icon) size=22.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                                <span style="flex: 1; min-width: 0; font: 800 16px/20px Nunito, sans-serif; overflow-wrap: anywhere">
                                    <span>{txt!(l.name)}</span>
                                </span>
                                <span style="flex: none; font: 800 14px/20px Nunito, sans-serif; color: var(--tink)">
                                    <span>{txt!(l.text)}</span>
                                </span>
                            </span>
                            <span style="margin-top: 9px; display: flex; gap: 6px">
                                <Each list=sig!(l.steps) key=|i, _| i let:done>
                                    {
                                    let rim = calc(move || if done.get() { "solid" } else { "dashed" });
                                    let fill = calc(move || if done.get() { "var(--face)" } else { "var(--paper)" });
                                    view! {
                                    <span style=css!("flex: 1; height: 17px; box-sizing: border-box; border: 2px {} var(--edge); border-radius: 8px; background: {}; transition: background .2s ease", rim, fill) />
                                    }
                                    }
                                </Each>
                            </span>
                        </button>
                    </Each>
                </div>
            </WidgetBox>
        </Pinned>
    }
}
