//! D27. Năm của tôi: mỗi ô một ngày, càng nhiều việc xong càng đậm.
use super::{Brief, Pinned, State, WidgetKind};
use crate::prelude::*;
use blitz_core::time::weekday;
use blitz_core::{fmt, lang, recap};
use wasm_bindgen::JsCast;

const KIND: WidgetKind = WidgetKind::Year;
const RAMP: [&str; 6] = ["var(--heat-0)", "var(--heat-1)", "var(--heat-2)", "var(--heat-3)", "var(--heat-4)", "var(--heat-5)"];
/// Khung vẽ, chỗ của hàng đầu, khoảng cách giữa các ô và cạnh một ô.
const SIZE: (f64, f64) = (686.0, 118.0);
const TOP: f64 = 22.0;
const STEP: (f64, f64) = (12.9, 13.6);
const CELL: f64 = 11.4;

/// Một ô bo góc trong thuộc tính `d`. Gộp cả năm vào vài path thì nhẹ hơn 365 phần tử.
pub(super) fn tile(x: f64, y: f64, w: f64, h: f64) -> String {
    let (left, w, h) = (x + 2.5, w - 5.0, h - 5.0);
    format!("M{left:.1} {y:.1}h{w:.1}a2.5 2.5 0 0 1 2.5 2.5v{h:.1}a2.5 2.5 0 0 1 -2.5 2.5h-{w:.1}a2.5 2.5 0 0 1 -2.5 -2.5v-{h:.1}a2.5 2.5 0 0 1 2.5 -2.5z")
}

fn spot((col, row): (usize, usize)) -> (f64, f64) {
    (col as f64 * STEP.0, TOP + row as f64 * STEP.1)
}

/// "T12", tiếng Anh thì "Dec".
fn month(m: u32) -> String {
    if lang::english() { fmt::month_name(m).chars().take(3).collect() } else { format!("T{m}") }
}

#[component]
pub fn YearPin() -> impl IntoView {
    let s = State::here();
    let map = s.app.memo(|d, clock| recap::year(d, clock.today()));
    let paths = Memo::new(move |_| {
        map.with(|m| {
            let mut out: [String; 6] = Default::default();
            for (i, count) in m.days.iter().enumerate() {
                let (x, y) = spot(m.cell(i));
                out[recap::heat(*count)] += &tile(x, y, CELL, CELL);
            }
            out
        })
    });
    let months = Memo::new(move |_| {
        // Ngày 1 rơi giữa tuần thì tên tháng đứng trên tuần kế, là tuần đầu tiên trọn trong tháng.
        let label = |m: &recap::YearMap, (i, month_no): (usize, u32)| {
            let (col, row) = m.cell(i);
            (spot((col + usize::from(row > 0), 0)).0, month(month_no))
        };
        map.with(|m| m.months().map(|at| label(m, at)).collect::<Vec<_>>())
    });
    // Ngày con trỏ đang chỉ vào. Một lần nghe trên cả hình là đủ, từ vị trí tính ra ngày.
    let hot = RwSignal::new(None::<usize>);
    let point = move |e: ev::PointerEvent| {
        let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let r = el.get_bounding_client_rect();
        let x = (f64::from(e.client_x()) - r.left()) / r.width().max(1.0) * SIZE.0;
        let y = (f64::from(e.client_y()) - r.top()) / r.height().max(1.0) * SIZE.1 - TOP;
        let at = (x >= 0.0 && y >= 0.0).then(|| map.with_untracked(|m| m.at((x / STEP.0) as usize, (y / STEP.1) as usize))).flatten();
        if hot.get_untracked() != at {
            hot.set(at);
        }
    };
    let is_hot = calc(move || hot.with(Option::is_some));
    let ring = calc(move || {
        let (x, y) = map.with(|m| spot(m.cell(hot.get().unwrap_or_default())));
        tile(x, y, CELL, CELL)
    });
    let total = calc(move || map.with(recap::YearMap::total));
    let foot = calc(move || {
        let year = map.with(|m| m.year);
        match (hot.get(), total.get()) {
            (Some(i), _) => {
                let (day, n) = map.with(|m| (m.day(i), m.days.get(i).copied().unwrap_or_default()));
                let name = format!("{}, {}", fmt::weekday_long(weekday(day)), fmt::date(day, s.app.clock.get().today()));
                // Ngày trống thì chỉ có tên ngày.
                if n > 0 { format!("{name}: {}", t!("{n} việc đã xong", n)) } else { name }
            }
            (None, 0) => t!("Năm {year} còn nguyên phía trước", year),
            (None, n) => {
                let n = fmt::number(n.into());
                t!("{n} việc đã xong trong năm {year}", n, year)
            }
        }
    });
    let say = calc(move || t!("Mỗi ô một ngày trong năm {}, càng đậm càng nhiều việc xong", map.with(|m| m.year)));
    let brief = calc(move || {
        let (year, n) = (map.with(|m| m.year), total.get());
        Brief { value: fmt::number(n.into()), text: t!("việc trong năm {}", year), short: n.to_string(), ..Brief::of(KIND) }
    });
    let head = s.head(KIND);
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="calendar-days" hue="sky" float=true on_fold=head.fold on_pin=head.off on_grab=head.grab>
                <svg role="img" aria-label=at!(say) viewBox="0 0 686 118" on:pointermove=point on:pointerleave=move |_| hot.set(None) style="display: block; width: 100%; height: auto; overflow: visible">
                    <g fill={"var(--ink-3)"} style="font: 800 12.5px Nunito, sans-serif">
                        <Each list=months key=|i, _| i let:m>
                            <text x=move || m.with(|m| m.0) y="12">{move || m.with(|m| m.1.clone())}</text>
                        </Each>
                    </g>
                    {(0..RAMP.len()).map(|i| view! { <path d=move || paths.with(|p| p[i].clone()) fill=RAMP[i] /> }).collect_view()}
                    <Show when=yes!(is_hot)>
                        <path d=at!(ring) fill="none" stroke="var(--ink)" stroke-width="2.2" />
                    </Show>
                </svg>
                <div style="margin-top: 9px; display: flex; align-items: center; gap: 5px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">
                    <span style="flex: 1; font-variant-numeric: tabular-nums">{txt!(foot)}</span>
                    <span style="font-size: 13px; color: var(--ink-3)">{t!("ít")}</span>
                    {RAMP[1..].iter().map(|c| view! { <span style=format!("width: 13px; height: 13px; border-radius: 4px; background: {c}") /> }).collect_view()}
                    <span style="font-size: 13px; color: var(--ink-3)">{t!("nhiều")}</span>
                </div>
            </WidgetBox>
        </Pinned>
    }
}
