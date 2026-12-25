//! Từ MonthDots.dc.html của bản vẽ.
use crate::prelude::*;
use blitz_core::fmt;
use blitz_core::time::{days_in_month, weekday};
use chrono::Datelike;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, PartialEq)]
struct Dot {
    n: u32,
    on: bool,
    pb: u8,
    col: String,
    hand: &'static str,
    say: String,
    look: String,
    told: bool,
    press: On,
}

#[component]
pub fn MonthDots(
    /// Một ngày bất kỳ của tháng cần xem.
    #[prop(into)] month: Signal<Day>,
    #[prop(into)] today: Signal<Day>,
    /// Ngày nào ghi mấy lần, và cần mấy lần mới đủ.
    #[prop(into)] log: Signal<BTreeMap<u32, (u32, u32)>>,
    /// Những ngày chủ ý nghỉ.
    #[prop(into, optional)] rests: Signal<BTreeSet<u32>>,
    /// Những ngày có lời kể: thêm một chấm nhỏ ở góc.
    #[prop(into, optional)] told: Signal<BTreeSet<u32>>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] on_day: On<u32>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let size = calc(move || if phone.get() { 40 } else { 34 });
    let gap = calc(move || if phone.get() { 6 } else { 5 });
    let heads = calc(|| (0..7).map(fmt::weekday_short).collect::<Vec<_>>());
    let label = calc(move || fmt::month(month.get().year(), month.get().month(), today.get()));
    let cells = calc(move || {
        let (m, today) = (month.get(), today.get());
        let cell = |n: u32| {
            let (t, goal) = log.with(|l| l.get(&n).copied().unwrap_or_default());
            let full = t > 0 && t >= goal;
            let day = m.with_day(n).unwrap_or(m);
            let (now, later) = (day == today, day > today);
            let rest = t == 0 && rests.with(|r| r.contains(&n));
            let told = told.with(|d| d.contains(&n));
            let mut look: String = if full {
                "background: var(--face); color: var(--hink); box-shadow: inset 0 -4px 0 var(--edge)".into()
            } else if t > 0 {
                // Chưa đủ thì màu dâng lên tới đâu hay tới đó.
                let up = (15.0 + 70.0 * f64::from(t) / f64::from(goal)).round();
                let ring = if now { "; box-shadow: inset 0 0 0 3px var(--edge)" } else { "" };
                format!("background: linear-gradient(0deg, var(--light) {up}%, var(--tint) {up}%); color: var(--tink){ring}")
            } else if rest {
                "background: var(--tint); color: var(--tink); box-shadow: inset 0 0 0 2px var(--light)".into()
            } else if now {
                "background: var(--paper); color: var(--tink); box-shadow: inset 0 0 0 3px var(--edge)".into()
            } else if later {
                "background: transparent; color: var(--ink-3); font-weight: 600".into()
            } else {
                "background: var(--soft); color: var(--ink-2)".into()
            };
            if told {
                look += "; position: relative";
            }
            let mut say = t!("Ngày {n}", n);
            if now {
                say += t!(", hôm nay");
            }
            if t > 0 {
                say += &if full { t!(", {t} lần", t) } else { t!(", {t} trên {goal} lần", t, goal) };
            }
            if rest {
                say += t!(", ngày nghỉ");
            }
            if told {
                say += t!(", có nhật ký");
            }
            Dot {
                n,
                on: full,
                pb: if full { 3 } else { 0 },
                col: if n == 1 { (weekday(day) + 1).to_string() } else { "auto".into() },
                hand: if later { "default" } else { "pointer" },
                say,
                look,
                told,
                press: On::from(move |_| {
                    if !later {
                        on_day.call(n);
                    }
                }),
            }
        };
        (1..=days_in_month(m.year(), m.month())).map(cell).collect::<Vec<_>>()
    });
    view! {
        <div>
            <div data-hue=at!(hue) role="group" aria-label=at!(label) style=css!("display: grid; grid-template-columns: repeat(7, 1fr); gap: {}px 0; justify-items: center", gap)>
                <Each list=heads key=|i, _| i let:h>
                    <span style="height: 18px; font-size: 13px; line-height: 18px; font-weight: 800; color: var(--ink-3)">
                        <span>{txt!(h)}</span>
                    </span>
                </Each>
                <Each list=cells key=|i, _| i let:c>
                    <button type="button" aria-label=at!(c.say) title=at!(c.say) aria-pressed=at!(c.on) on:click=fire!(c.press) style=css!("grid-column: {}; width: {}px; height: {}px; padding: 0 0 {}px; border: 0; border-radius: 50%; {}; font: 800 14px/1 Nunito, sans-serif; cursor: {}", c.col, size, size, c.pb, c.look, c.hand)>
                        <span>{txt!(c.n)}</span>
                        <Show when=yes!(c.told)>
                            <span aria-hidden="true" style="position: absolute; right: 0; top: 0; width: 9px; height: 9px; border-radius: 50%; background: #2560f0; box-shadow: 0 0 0 2px var(--paper)" />
                        </Show>
                    </button>
                </Each>
            </div>
        </div>
    }
}
