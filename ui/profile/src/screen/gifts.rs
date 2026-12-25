//! Quà đã nhận từ hũ quà, kèm những việc đã đổi lấy nó.
use super::main_page::Head;
use crate::prelude::*;
use blitz_core::jar::{self, Work};
use blitz_core::{fmt, lang};
use std::collections::BTreeSet;

/// Chưa bấm xem thêm thì hiện bấy nhiêu món, và trong mỗi món bấy nhiêu việc.
const GIFTS: usize = 4;
const WORKS: usize = 3;

#[derive(Clone, PartialEq)]
struct Got {
    id: Id,
    name: String,
    about: String,
    works: Vec<Work>,
    /// "Xem thêm 5 việc". Trống khi đã hiện hết.
    left: String,
}

#[component]
pub fn Gifts() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let all = s.app.memo(|d, _| jar::gifts(d));
    // Những món đang xem hết việc. Chuỗi trống là đang xem hết các món.
    let opened = RwSignal::new(BTreeSet::<Id>::new());
    let list = Memo::new(move |_| {
        let (clock, opened) = (s.app.clock.get(), opened.get());
        let most = if opened.contains("") { usize::MAX } else { GIFTS };
        let got = all.get().into_iter().take(most).map(|g| {
            let day = g.jar.got.map(|at| lang::mid(&fmt::day(clock.day_of(at), clock.today()))).unwrap_or_default();
            let shown = if opened.contains(&g.jar.id) { usize::MAX } else { WORKS };
            let left = g.works.len().saturating_sub(shown);
            Got {
                about: t!("{} giờ công sức, nhận {}", g.jar.hours, day),
                left: if left > 0 { t!("Xem thêm {left} việc", left) } else { String::new() },
                works: g.works.into_iter().take(shown).collect(),
                name: g.jar.name,
                id: g.jar.id,
            }
        });
        got.collect::<Vec<_>>()
    });
    let on = calc(move || all.with(|l| !l.is_empty()));
    let more = calc(move || all.with(Vec::len) > list.with(Vec::len));
    let more_text = calc(move || t!("Xem cả {} món quà", all.with(Vec::len)));
    let open = move |key: Id| opened.update(|o| _ = o.insert(key));
    let (cols, gap) = if phone { (1, 12) } else { (2, 14) };
    view! {
        <Show when=yes!(on)>
            <div style="display: flex; flex-direction: column; gap: 14px">
                <Head text=t!("Quà đã nhận") />
                <div style=format!("display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr)); gap: {gap}px")>
                    <Each list=list key=|_, g| g.id.clone() let:g>
                        <article data-hue="grape" style="min-width: 0; padding: 14px 16px; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 7px; border-radius: 22px; display: flex; flex-direction: column; gap: 10px">
                            <div style="display: flex; align-items: center; gap: 12px">
                                <span aria-hidden="true" style="flex: none; width: 46px; height: 46px; border-radius: 14px; background: var(--tint); display: flex; align-items: center; justify-content: center">
                                    <Icon icon="gift" size=26.0 fill="var(--face)" stroke="var(--hink)" w=2.0 />
                                </span>
                                <div style="flex: 1; min-width: 0">
                                    <h3 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 19px; line-height: 1.25; overflow-wrap: anywhere">
                                        <span>{txt!(g.name)}</span>
                                    </h3>
                                    <div style="font-size: 14px; line-height: 1.4; font-weight: 700; color: var(--ink-3)">
                                        <span>{txt!(g.about)}</span>
                                    </div>
                                </div>
                            </div>
                            <ul style="margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 6px">
                                <Each list=sig!(g.works) key=|i, _| i let:w>
                                    {
                                        let times = calc(move || {
                                            let n = w.with(|w| w.times);
                                            if n > 1 { t!("{n} lần", n) } else { String::new() }
                                        });
                                        view! {
                                            <li style="display: flex; align-items: baseline; gap: 10px; font-size: 15px; line-height: 1.4; font-weight: 700; color: var(--ink-2)">
                                                <span style="flex: 1; min-width: 0; overflow-wrap: anywhere">{txt!(w.title)}</span>
                                                <Show when=yes!(times)>
                                                    <span style="flex: none; font-size: 14px; color: var(--ink-3)"><span>{txt!(times)}</span></span>
                                                </Show>
                                            </li>
                                        }
                                    }
                                </Each>
                            </ul>
                            <Show when=move || g.with(|g| !g.left.is_empty())>
                                <div style="margin: -4px 0 -6px -10px">
                                    <Button label=sig!(g.left) kind="plain" on_press=move |_| open(g.with_untracked(|g| g.id.clone())) />
                                </div>
                            </Show>
                        </article>
                    </Each>
                </div>
                <Show when=yes!(more)>
                    <Button label=more_text kind="plain" on_press=move |_| open(Id::new()) />
                </Show>
            </div>
        </Show>
    }
}
