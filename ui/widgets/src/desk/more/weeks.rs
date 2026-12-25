//! D28. Đời theo tuần: mỗi hàng một năm, mỗi ô một tuần, màu là Project được làm nhiều nhất tuần đó.
use super::year::tile;
use super::{Brief, Pinned, State, WidgetKind};
use crate::prelude::*;
use blitz_core::recap::{self, WEEKS, WeekMap, YEARS};

const KIND: WidgetKind = WidgetKind::Weeks;
/// Nhiều Project hơn thì vẫn tô, chỉ thôi ghi tên để chú thích không dài hơn hình.
const NAMES: usize = 8;

#[derive(Clone, PartialEq)]
struct Run {
    name: String,
    hue: Word,
    d: String,
}

fn spot((row, col): (usize, usize)) -> (f64, f64) {
    (46.0 + col as f64 * 12.3, 2.0 + row as f64 * 25.0)
}

fn week(at: (usize, usize)) -> String {
    let (x, y) = spot(at);
    tile(x, y, 10.8, 19.8)
}

#[component]
pub fn WeeksPin() -> impl IntoView {
    let s = State::here();
    let map = s.app.memo(|d, clock| recap::weeks(d, clock.today()));
    let years = Memo::new(move |_| map.with(|m| (0..YEARS).map(|row| m.first + row as i32).collect::<Vec<_>>()));
    let runs = Memo::new(move |_| {
        let run = |g: &recap::WeekGroup| Run { name: g.name.clone(), hue: g.hue.as_str(), d: g.cells.iter().map(|at| week(*at)).collect() };
        map.with(|m| m.groups.iter().map(run).collect::<Vec<_>>())
    });
    let names = calc(move || runs.with(|l| l.iter().take(NAMES).cloned().collect::<Vec<_>>()));
    let none = calc(move || runs.with(Vec::is_empty));
    // Tuần trống có một màu duy nhất, đã qua hay chưa tới cũng vậy, để không ô nào trông như bị bỏ lỡ.
    let blank: String = (0..YEARS).flat_map(|row| (0..WEEKS).map(move |col| week((row, col)))).collect();
    let blank = StoredValue::new(blank);
    let here = calc(move || {
        let (x, y) = spot(map.with(|m| m.here));
        format!("M{:.1} {:.1}h12.8v22.8h-12.8z", x - 1.0, y - 1.5)
    });
    let count = |m: &WeekMap| m.groups.iter().map(|g| g.cells.len()).sum::<usize>();
    let brief = calc(move || match map.with(count) {
        0 => Brief { text: t!("Mỗi ô một tuần").into(), ..Brief::of(KIND) },
        n => Brief { value: n.to_string(), text: t!("tuần đã lên màu").into(), short: n.to_string(), ..Brief::of(KIND) },
    });
    let head = s.head(KIND);
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="layers" hue="coral" float=true on_fold=head.fold on_pin=head.off on_grab=head.grab>
                <svg role="img" aria-label=t!("Mỗi ô một tuần, mỗi hàng một năm, màu là Project được làm nhiều nhất tuần đó") viewBox="0 0 686 152" style="display: block; width: 100%; height: auto; overflow: visible">
                    <g fill={"var(--ink-3)"} style="font: 800 12.5px Nunito, sans-serif">
                        <Each list=years key=|i, _| i let:y>
                            {
                            let row = calc(move || 17 + 25 * (y.get() - map.with(|m| m.first)));
                            view! { <text x="0" y=at!(row)>{txt!(y)}</text> }
                            }
                        </Each>
                    </g>
                    <path d=blank.get_value() fill="var(--line)" />
                    <Each list=runs key=|i, _| i let:r>
                        <path data-hue=at!(r.hue) d=at!(r.d) fill="var(--face)" />
                    </Each>
                    <path d=at!(here) fill="none" stroke="var(--ink)" stroke-width="2.6" />
                </svg>
                <div style="margin-top: 10px; display: flex; flex-wrap: wrap; gap: 6px 16px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">
                    <Each list=names key=|i, _| i let:n>
                        <span style="min-width: 0; display: flex; align-items: center; gap: 6px">
                            <span data-hue=at!(n.hue) style="flex: none; width: 14px; height: 14px; border-radius: 5px; background: var(--face)" />
                            <span style="max-width: 200px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">{txt!(n.name)}</span>
                        </span>
                    </Each>
                    <Show when=yes!(none)>
                        <span>{t!("Tuần nào có việc xong thì ô đó lên màu.")}</span>
                    </Show>
                </div>
            </WidgetBox>
        </Pinned>
    }
}
