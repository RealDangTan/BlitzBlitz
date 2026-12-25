//! D10. Đếm ngày: ba tờ lịch xé cho ba dịp gần nhất.

use super::{Brief, Pinned};
use crate::desk::State;
use crate::prelude::*;
use blitz_core::glance::{self, Sheet};
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Days;
/// Khung vừa ba tờ một hàng.
const MOST: usize = 3;

#[derive(Clone, PartialEq)]
struct Page {
    id: Id,
    title: String,
    hue: Hue,
    big: String,
    font: f64,
    unit: String,
    say: String,
}

/// `narrow` là đang nằm trong thanh, tờ lịch hẹp hơn ngoài desktop.
fn page(s: Sheet, narrow: bool) -> Page {
    let (big, unit) = match (s.days, s.up) {
        (0, _) => (t!("Hôm nay").to_owned(), String::new()),
        (n, true) => (n.to_string(), t!("ngày rồi").into()),
        (1, false) => ("1".to_owned(), t!("ngày").into()),
        (n, false) => (n.to_string(), t!("ngày" @ "nhiều").into()),
    };
    // Chữ và số có bốn chữ số trở lên thì nhỏ bớt cho vừa tờ lịch.
    let font = match (big.chars().count(), narrow) {
        (0..=3, _) => 37.0,
        (4..=5, false) => 30.0,
        (4..=5, true) => 26.0,
        (_, false) => 22.0,
        (_, true) => 19.0,
    };
    let say = [s.title.as_str(), big.as_str(), unit.as_str()].join(" ").trim_end().to_owned();
    Page { id: s.id, title: s.title, hue: s.hue, big, font, unit, say }
}

/// "10 ngày", "tới Sinh nhật bố".
fn brief(first: &Sheet) -> (String, String) {
    let (n, title) = (first.days, &first.title);
    match first {
        Sheet { days: 0, .. } => (t!("Hôm nay").into(), title.clone()),
        Sheet { up: true, .. } => (t!("{n} ngày", n), t!("rồi, {title}", title)),
        _ => (t!("{n} ngày", n), t!("tới {title}", title)),
    }
}

#[component]
pub fn DaysPin() -> impl IntoView {
    let s = State::here();
    let head = s.head(KIND);
    let sheets = s.app.memo(|d, clock| glance::sheets(d, clock.today(), MOST));
    let shown = calc(move || sheets.with(|l| !l.is_empty()));
    let pages = calc(move || sheets.get().into_iter().map(|s| page(s, !head.float)).collect::<Vec<_>>());
    let brief = calc(move || {
        let Some((value, text)) = sheets.with(|l| l.first().map(brief)) else { return Brief::of(KIND) };
        let short = sheets.with(|l| l.first().map(|f| f.days.to_string())).unwrap_or_default();
        Brief { value, text, short, ..Brief::of(KIND) }
    });
    let open = move |p: Signal<Page>| move |_: ev::MouseEvent| s.open_task(p.with_untracked(|p| p.id.clone()));
    let ring = "width: 6px; height: 14px; border-radius: 3px; background: var(--ink-mid)";
    view! {
        <Pinned kind=KIND brief=brief shown=shown>
            <WidgetBox title=KIND.label() icon="calendar-heart" hue="pink" float=head.float pinned=head.pinned on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 9px">
                    <Each list=pages key=|_, p| p.id.clone() let:p>
                        <button type="button" data-hue=at!(p.hue) on:click=open(p) aria-label=at!(p.say) title=at!(p.title) style="min-width: 0; padding: 0; border: 0; background: transparent; color: inherit; cursor: pointer; display: block; text-align: center">
                            <span style="position: relative; display: block; height: 96px; box-sizing: border-box; border: 2px solid var(--edge); border-bottom-width: 5px; border-radius: 16px; background: var(--paper); overflow: hidden">
                                <span style="display: block; height: 20px; background: var(--face)" />
                                <span aria-hidden="true" style="position: absolute; left: 0; right: 0; top: 11px; display: flex; justify-content: space-between; padding: 0 20px">
                                    <span style=ring />
                                    <span style=ring />
                                </span>
                                <span style=css!("display: block; margin-top: 7px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {}px; line-height: 38px; white-space: nowrap; font-variant-numeric: tabular-nums", p.font)>
                                    <span>{txt!(p.big)}</span>
                                </span>
                                <span style="display: block; font: 800 13px/16px Nunito, sans-serif; color: var(--ink-mid)">
                                    <span>{txt!(p.unit)}</span>
                                </span>
                            </span>
                            <span style="margin-top: 7px; font: 800 14px/18px Nunito, sans-serif; text-wrap: balance; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden">
                                <span>{txt!(p.title)}</span>
                            </span>
                        </button>
                    </Each>
                </div>
            </WidgetBox>
        </Pinned>
    }
}
