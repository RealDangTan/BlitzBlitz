//! Archive: việc đã xong, chia theo ngày và xếp thành cột so le.
use super::panel::outcome_of;
use crate::prelude::*;
use blitz_core::time::{add_days, weekday};
use blitz_core::{Task, fmt, note, today};
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;

/// Mỗi lần cuộn tới gần đáy thì vẽ thêm chừng này việc, để kho nhiều năm vẫn mở ra ngay.
const PAGE: usize = 120;

/// Bề rộng một cột, theo bề ngang của vùng chính.
fn columns(w: f64) -> (usize, f64) {
    let n = ((w - 44.0 - 136.0 + 14.0) / 234.0).floor().clamp(1.0, 4.0);
    (n as usize, (w - 180.0 - (n - 1.0) * 14.0) / n)
}

/// Cao chừng bao nhiêu, đủ để chia việc vào các cột cho đều. Trên bản vẽ là `tall`.
fn tall(c: &DoneLine, wide: f64) -> f64 {
    let lines = |text: &str, side: f64, letter: f64| (text.encode_utf16().count() as f64 / ((wide - side) / letter)).ceil();
    let art = if c.art.is_empty() { 0.0 } else { 156.0 };
    let result = if !c.result.is_empty() {
        29.0 + lines(&c.result, 52.0, 7.6) * 21.0
    } else if c.big {
        48.0
    } else {
        0.0
    };
    art + 72.0 + lines(&c.title, 66.0, 8.6) * 22.0 + result
}

/// Xếp vào cột thấp nhất. Chênh nhau chưa tới 24 px thì giữ cột bên trái, để đọc vẫn theo hàng.
fn pack(cards: Vec<DoneLine>, n: usize, wide: f64) -> Vec<Vec<DoneLine>> {
    let mut cols = vec![(0.0, Vec::new()); n];
    for c in cards {
        let mut k = 0;
        for (i, (h, _)) in cols.iter().enumerate() {
            if *h < cols[k].0 - 24.0 {
                k = i;
            }
        }
        cols[k].0 += tall(&c, wide) + 14.0;
        cols[k].1.push(c);
    }
    cols.into_iter().map(|c| c.1).collect()
}

fn groups(d: &Data, clock: &Clock, only: bool, w: f64, most: usize) -> Vec<DoneGroup> {
    let now = clock.today();
    let (n, wide) = columns(w);
    let mut all: Vec<(Day, &Task, String)> = d
        .live_tasks()
        .filter(|t| t.is_done() && t.parent.is_none())
        .filter_map(|t| {
            let at = clock.day_of(t.done_at?);
            let text = outcome_of(d, &t.id).map(|o| o.text.clone()).unwrap_or_default();
            (!only || !text.is_empty()).then_some((at, t, text))
        })
        .collect();
    all.sort_by(|(_, a, _), (_, b, _)| b.done_at.cmp(&a.done_at).then(a.order.total_cmp(&b.order)));
    let line = |(at, t, result): &(Day, &Task, String), old: bool| DoneLine {
        id: t.id.clone(),
        title: t.title.clone(),
        result: result.clone(),
        art: note::cover(&t.note).unwrap_or_default(),
        place: d.place_name(t),
        day: if old { fmt::date(*at, now) } else { String::new() },
        hue: d.section_of(t).and_then(|s| d.sections.get(s)).map_or("sky", |s| s.hue.as_str()),
        big: t.effort.is_big(),
    };
    let yesterday = add_days(now, -1);
    let part = |i: usize, title: &str, hue: &'static str, day: Option<Day>| {
        let mine: Vec<_> = all.iter().filter(|(at, ..)| day.map_or(*at < yesterday, |d| *at == d)).collect();
        let cards: Vec<_> = mine.iter().take(most).map(|x| line(x, day.is_none())).collect();
        (!mine.is_empty()).then(|| DoneGroup {
            id: format!("v:a{i}"),
            day: day.map(|d| chrono::Datelike::day(&d).to_string()).unwrap_or_default(),
            wd: day.map(|d| fmt::weekday_short(weekday(d)).to_owned()).unwrap_or_default(),
            title: title.into(),
            count: t!("{} việc", mine.len()),
            hue,
            cols: pack(cards, n, wide),
            more: true,
        })
    };
    let mut out: Vec<_> =
        [part(0, t!("Hôm nay"), "mint", Some(now)), part(1, t!("Hôm qua"), "sky", Some(yesterday)), part(2, t!("Trước đó"), "grape", None)].into_iter().flatten().collect();
    if let Some(last) = out.last_mut() {
        last.more = false;
    }
    out
}

/// Số việc xong trong tháng này, tổng số, và số việc có Result.
fn sums(d: &Data, clock: &Clock) -> (usize, usize, usize) {
    let month = |day: Day| (chrono::Datelike::year(&day), chrono::Datelike::month(&day));
    let now = month(clock.today());
    let done = |t: &&Task| t.parent.is_none() && t.is_done();
    let mine = d.live_tasks().filter(done).filter(|t| t.done_at.is_some_and(|at| month(clock.day_of(at)) == now)).count();
    let with = d.live_tasks().filter(done).filter(|t| outcome_of(d, &t.id).is_some()).count();
    (mine, d.live_tasks().filter(done).count(), with)
}

#[component]
pub fn Archive() -> impl IntoView {
    let s = State::here();
    let app = s.app;
    let on = Memo::new(move |_| s.in_archive());
    let most = RwSignal::new(PAGE);
    Effect::new(move |_| {
        if !on.get() {
            most.set(PAGE);
        }
    });
    let sum = app.memo(sums);
    let title = app.memo(move |_, clock| match sum.get() {
        (_, 0, _) => String::new(),
        (n, ..) => t!("{} bạn đã xong {n} việc", fmt::month_name(chrono::Datelike::month(&clock.today())), n),
    });
    let only = s.only_results;
    let filters = calc(move || {
        let (_, all, with) = sum.get();
        let chip = |key: &str, label: String, icon: &str, on: bool| FilterChip { key: key.into(), label, icon: icon.into(), hue: "mint", on };
        if all == 0 {
            return vec![];
        }
        vec![chip("", t!("Tất cả").into(), "", !only.get()), chip("result", t!("Có kết quả, {with}", with), "star", only.get())]
    });
    let list = app.memo(move |d, clock| if on.get() { groups(d, clock, only.get(), s.w.get(), most.get()) } else { vec![] });
    let empty_title = calc(move || if only.get() { t!("Chưa việc nào có kết quả") } else { t!("Chưa có việc nào xong") }.to_owned());
    let empty_text = calc(move || if only.get() { t!("Bấm vào một việc đã xong rồi ghi một dòng kết quả.") } else { t!("Tick xong một việc là nó tự về đây.") }.to_owned());
    let frame = NodeRef::<html::Div>::new();
    // Sự kiện cuộn không nổi lên thẻ cha, nên bắt nó từ lúc đi xuống.
    Effect::new(move |_| {
        let Some(el) = frame.get() else { return };
        let near = Closure::<dyn Fn(web_sys::Event)>::new(move |e: web_sys::Event| {
            let Some(area) = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
            // Cuộn dở rồi sang tab khác thì sự kiện có thể tới sau khi trang đã đóng.
            let (Some(sum), Some(shown)) = (sum.try_get_untracked(), most.try_get_untracked()) else { return };
            let left = area.scroll_height() - area.scroll_top() - area.client_height();
            if left < 600 && sum.1 > shown {
                most.update(|n| *n += PAGE);
            }
        });
        let _ = el.add_event_listener_with_callback_and_bool("scroll", near.as_ref().unchecked_ref(), true);
        near.forget();
    });
    view! {
        <Show when=yes!(on)>
            <div node_ref=frame style="position: absolute; inset: 0; z-index: 3">
                <ArchiveView phone=s.phone title=title filters=filters groups=list empty_title=empty_title empty_text=empty_text
                    on_filter=On::from(move |k: String| only.set(!k.is_empty())) on_toggle=move |id: Id| s.toggle(&id) on_open=move |id: Id| s.open(id)
                    on_ask=move |id: Id| s.start_talk(Talk::Result(today::completion_id(&id)), true) />
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(title: &str, art: bool) -> DoneLine {
        DoneLine { title: title.into(), art: if art { "window".into() } else { String::new() }, ..DoneLine::default() }
    }

    #[test]
    fn cards_go_to_the_shortest_column_but_stay_in_reading_order() {
        let cols = pack(vec![card("a", true), card("b", false), card("c", false), card("d", false)], 2, 240.0);
        let names = |i: usize| cols[i].iter().map(|c| c.title.clone()).collect::<String>();
        assert_eq!((names(0), names(1)), ("a".to_owned(), "bcd".to_owned()));
    }

    #[test]
    fn a_wide_screen_never_has_more_than_four_columns() {
        assert_eq!(columns(3000.0).0, 4);
        assert_eq!(columns(412.0).0, 1);
    }
}
