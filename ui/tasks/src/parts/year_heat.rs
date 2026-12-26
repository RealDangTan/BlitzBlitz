//! Từ YearHeat.dc.html của bản vẽ.
use super::cal::{dm, weekday_name};
use super::dom::{near, scale_of};
use crate::prelude::*;
use blitz_core::fmt::number;
use blitz_core::time::{add_days, days_between, days_in_month, weekday};
use chrono::Datelike;
use wasm_bindgen::JsCast;

/// Một màu, nhạt đến đậm. Ô không có việc chỉ là nền.
const RAMP: [&str; 6] = ["var(--heat-0)", "var(--heat-1)", "var(--heat-2)", "var(--heat-3)", "var(--heat-4)", "var(--heat-5)"];
/// Từ bao nhiêu việc thì sang mức màu đó.
const FROM: [usize; 6] = [0, 1, 2, 4, 6, 8];

/// Việc của một ngày: việc có ngày đó, và việc đã xong trong ngày đó.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayLoad {
    pub count: usize,
    pub did: usize,
    /// Tên vài việc đầu, để hiện trong thẻ.
    pub names: Vec<String>,
}

impl DayLoad {
    fn text(&self, coming: bool) -> String {
        match (self.count, self.did) {
            (0, _) => t!("Không có việc").into(),
            (n, did) if did == n => t!("{n} việc đã xong", n),
            (n, did) if did > 0 => t!("{n} việc, {did} đã xong", n, did),
            (n, _) => t!("{n} việc{}", if coming { t!(" sắp tới") } else { "" }, n),
        }
    }
}

/// Thẻ hiện ra khi chỉ vào một ngày.
#[derive(Clone, PartialEq)]
struct Tip {
    day: Day,
    /// Sát mép trên nên thẻ nằm dưới ô.
    low: bool,
    x: f64,
    y: f64,
}

fn level(count: usize) -> usize {
    FROM.iter().rposition(|x| count >= *x).unwrap_or_default()
}

fn range(i: usize) -> String {
    match FROM.get(i + 1) {
        _ if i == 0 => t!("Không có việc").into(),
        None => t!("{} việc trở lên", FROM[i]),
        Some(next) if next - 1 == FROM[i] => t!("{} việc", FROM[i]),
        Some(next) => t!("{} đến {} việc", FROM[i], next - 1),
    }
}

fn long(d: Day) -> String {
    format!("{}, {}", weekday_name(d), dm(d))
}

/// Một mức màu trong bảng chú thích.
#[derive(Clone, PartialEq)]
struct Step {
    look: String,
    text: String,
}

#[component]
pub fn YearHeat(
    #[prop(into)] year: Signal<i32>,
    #[prop(into)] today: Signal<Day>,
    /// Từng ngày của năm, bắt đầu từ 1/1.
    #[prop(into)]
    log: Signal<Vec<DayLoad>>,
    /// Chú thích nằm ở cột bên phải, thay vì một hàng ở dưới.
    #[prop(into, default = true.into())]
    side: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, default = 4.into())] cols: Signal<usize>,
    #[prop(into, default = 640.0.into())] least: Signal<f64>,
    #[prop(into, optional)] on_day: On<Day>,
    #[prop(into, optional)] on_month: On<Day>,
) -> impl IntoView {
    let first = calc(move || Day::from_ymd_opt(year.get(), 1, 1).unwrap_or(today.get()));
    let year_len = calc(move || days_between(first.get(), Day::from_ymd_opt(year.get(), 12, 31).unwrap_or(first.get())) + 1);
    let here = calc(move || today.with(|t| t.year()) == year.get());
    let hot = RwSignal::new(None::<Tip>);
    let load = move |day: Day| log.with(|l| usize::try_from(days_between(first.get(), day)).ok().and_then(|i| l.get(i).cloned()).unwrap_or_default());
    let name = move |d: Day| if d == today.get() { t!("Hôm nay, {}", dm(d)) } else { long(d) };
    // Mỗi năm chỉ có một ô nhận phím Tab; từ đó đi tiếp bằng mũi tên.
    let seat = Memo::new(move |_| {
        let ok = |d: &Day| d.year() == year.get();
        hot.get().map(|h| h.day).filter(ok).or(Some(today.get()).filter(ok)).unwrap_or(first.get())
    });
    let months = Memo::new(move |_| {
        (1..=12).filter_map(|m| Day::from_ymd_opt(year.get(), m, 1)).map(|a| (a, a.year() == today.get().year() && a.month() == today.get().month())).collect::<Vec<_>>()
    });
    let days = |m: Signal<(Day, bool)>| {
        calc(move || {
            let a = m.get().0;
            (0..days_in_month(a.year(), a.month()) as i64).map(|k| add_days(a, k)).collect::<Vec<_>>()
        })
    };
    let look = move |d: Signal<Day>| {
        calc(move || {
            let (d, now) = (d.get(), today.get());
            let lead = if d.day() == 1 { format!("; grid-column: {}", weekday(d) + 1) } else { String::new() };
            let ring = if hot.with(|h| h.as_ref().is_some_and(|h| h.day == d)) { "var(--ink)" } else if d == now { "#e0a800" } else { "" };
            let halo = if ring.is_empty() {
                String::new()
            } else {
                format!("; position: relative; z-index: 1; box-shadow: 0 0 0 2px var(--paper), 0 0 0 {}px {ring}", if d == now { 5 } else { 4 })
            };
            format!("background: {}{lead}{halo}", RAMP[level(load(d).count)])
        })
    };
    let heads = Signal::stored(vec![t!("T2"), "", t!("T4"), "", t!("T6"), "", t!("CN")]);
    let sums = Memo::new(move |_| log.with(|l| l.iter().take(year_len.get() as usize).fold((0, 0), |(all, did), x| (all + x.count, did + x.did))));
    let total = calc(move || number(sums.get().0 as i64));
    let under = calc(move || t!("việc trong năm {}", year.get()));
    let sum = calc(move || format!("{} {}", total.get(), under.get()));
    let parts = calc(move || {
        let (all, did) = sums.get();
        let part = |n: usize, what: &str| (n > 0).then(|| format!("{} {what}", number(n as i64)));
        [part(did, t!("đã xong")), part(all - did, t!("đang chờ"))].into_iter().flatten().collect::<Vec<_>>().join(", ")
    });
    let scale = calc(move || {
        let mut rows: Vec<Step> = (0..6).map(|i| Step { look: format!("background: {}", RAMP[i]), text: range(i) }).collect();
        if side.get() && here.get() {
            rows.push(Step { look: "background: var(--paper); box-shadow: inset 0 0 0 3px #e0a800".into(), text: t!("Hôm nay").into() });
        }
        rows
    });
    let below = calc(move || !side.get());
    let pick = move |on_phone: &'static str, desk: &'static str| calc(move || if phone.get() { on_phone } else { desk });
    let (fold, sum_w, tip_hit) = (pick("wrap", "nowrap"), pick("100%", "0%"), pick("auto", "none"));
    let (pad_y, gap_y, head_h) = (pick("12", "16"), pick("14", "12"), pick("40", "26"));
    let high = calc(move || if cols.get() > 4 || phone.get() { "auto" } else { "100%" });
    let (pad_x, gap_x) = (calc(move || if side.get() { 24 } else { 16 }), calc(move || if side.get() { 28 } else { 18 }));
    let round = calc(move || if side.get() { 6 } else { 4 });

    let tip = move |f: fn(&Tip) -> f64| calc(move || hot.with(|h| h.as_ref().map(f).unwrap_or_default()));
    let (tip_x, tip_y) = (tip(|t| t.x), tip(|t| t.y));
    let tip_up = calc(move || if hot.with(|h| h.as_ref().is_some_and(|h| h.low)) { "0" } else { "-100%" });
    let hot_day = move || hot.with(|h| h.as_ref().map(|h| h.day));
    let tip_day = calc(move || hot_day().map(name).unwrap_or_default());
    let tip_count = calc(move || hot_day().map(|d| load(d).text(d > today.get())).unwrap_or_default());
    let tip_names = calc(move || {
        let x = hot_day().map(load).unwrap_or_default();
        let mut names: Vec<String> = x.names.into_iter().take(3).collect();
        if x.count > 3 {
            names.push(t!("và {} việc nữa", x.count - 3));
        }
        names
    });

    let box_ = NodeRef::<html::Div>::new();
    let day_of = move |e: &web_sys::Element| Some(add_days(today.get_untracked(), e.get_attribute("data-n")?.parse().ok()?));
    let point = move |e: &web_sys::Event| {
        let found = near(e, "[data-n]").and_then(|b| Some((day_of(&b)?, b))).zip(box_.get_untracked());
        let Some(((day, b), el)) = found else { return hot.set(None) };
        if hot.with_untracked(|h| h.as_ref().is_some_and(|h| h.day == day)) {
            return;
        }
        let (r, a, wide) = (el.get_bounding_client_rect(), b.get_bounding_client_rect(), el.offset_width() as f64);
        let k = scale_of(&el);
        let low = (a.top() - r.top()) / k < 180.0;
        hot.set(Some(Tip {
            day,
            low,
            x: ((a.left() + a.width() / 2.0 - r.left()) / k).min(wide - 122.0).max(122.0),
            y: (if low { a.bottom() } else { a.top() } - r.top()) / k + if low { 7.0 } else { -9.0 },
        }));
    };
    let peek = move |e: &web_sys::Event| {
        if !phone.get_untracked() {
            point(e);
        }
    };
    // Đổi màn lúc con trỏ còn ở đây thì trình duyệt báo rời đi sau khi lịch đã bị gỡ.
    let away = move || {
        if phone.try_get_untracked() == Some(false) {
            hot.set(None);
        }
    };
    let choose = move |e: ev::MouseEvent| {
        let day = near(&e, "[data-n]").and_then(|b| day_of(&b));
        let month = near(&e, "[data-month]").and_then(|b| Day::from_ymd_opt(year.get_untracked(), b.get_attribute("data-month")?.parse::<u32>().ok()? + 1, 1));
        match (day, month) {
            // Điện thoại: ô nhỏ nên chạm lần đầu chỉ chọn ngày, thẻ hiện ra rồi mới mở.
            _ if phone.get_untracked() && near(&e, "[data-open]").is_some() => {
                if let Some(h) = hot.get_untracked() {
                    on_day.call(h.day);
                }
            }
            (_, Some(m)) => on_month.call(m),
            _ if phone.get_untracked() => point(&e),
            (Some(d), _) => on_day.call(d),
            _ => {}
        }
    };
    let step = move |e: ev::KeyboardEvent| {
        let by = match e.key().as_str() {
            "ArrowLeft" => -1,
            "ArrowRight" => 1,
            "ArrowUp" => -7,
            "ArrowDown" => 7,
            _ => return,
        };
        let Some(n) = near(&e, "[data-n]").and_then(|b| b.get_attribute("data-n")?.parse::<i64>().ok()) else { return };
        e.prevent_default();
        let next = box_.get_untracked().and_then(|el| el.query_selector(&format!("[data-n=\"{}\"]", n + by)).ok().flatten());
        if let Some(b) = next.and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = b.focus();
        }
    };
    // Điện thoại: năm dài hơn màn, mở ra là thấy ngay tháng có hôm nay.
    box_.on_load(move |el| {
        if phone.get_untracked() {
            request_animation_frame(move || {
                let seen = || Some((el.closest("[data-scroll]").ok()??.dyn_into::<web_sys::HtmlElement>().ok()?, el.query_selector("[data-n=\"0\"]").ok()??));
                if let Some((b, t)) = seen() {
                    let (r, high) = (b.get_bounding_client_rect(), b.offset_height() as f64);
                    let k = scale_of(&b);
                    b.set_scroll_top(b.scroll_top() + ((t.get_bounding_client_rect().top() - r.top()) / k - high * 0.55) as i32);
                }
            });
        }
    });
    view! {
        <div>
            <div style="width: 100%; height: 100%; display: flex; align-items: flex-start; gap: 16px">
                <div node_ref=box_ on:pointerover=move |e| peek(&e) on:pointerleave=move |_| away() on:focusin=move |e| peek(&e) on:focusout=move |_| away() on:keydown=step on:click=choose style=css!("position: relative; flex: 1; min-width: 0; height: {}; min-height: {}px; box-sizing: border-box; padding: {}px {}px; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 20px; display: flex; flex-direction: column; gap: 14px", high, least, pad_y, pad_x)>
                    <div style=css!("flex: 1; display: grid; grid-template-columns: repeat({}, minmax(0, 1fr)); gap: {}px {}px; align-content: space-between", cols, gap_y, gap_x)>
                        <Each list=months key=|i, _| i let:m>
                            {let ink = calc(move || if m.get().1 { "var(--blue)" } else { "var(--ink)" });
                            let go = move || t!("Xem {}", blitz_core::lang::mid(blitz_core::fmt::month_name(m.get().0.month())));
                            view! {
                            <section aria-label=move || t!("{}, {}", blitz_core::fmt::month_name(m.get().0.month()), year.get()) style="width: 100%; max-width: 264px; justify-self: center">
                                <button type="button" data-month=move || m.get().0.month0() title=go aria-label=go style=css!("display: block; height: {}px; margin: 0 0 1px -6px; padding: 0 6px; border: 0; border-radius: 8px; background: transparent; color: {}; font: 800 16px/{}px 'Baloo 2', Nunito, sans-serif; text-align: left; cursor: pointer", head_h, ink, head_h)>
                                    <span>{move || blitz_core::fmt::month_name(m.get().0.month())}</span>
                                </button>
                                <div aria-hidden="true" style="display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 3px">
                                    <Each list=heads key=|i, _| i let:d>
                                        <span style="height: 18px; display: flex; justify-content: center; font-size: 13px; line-height: 17px; font-weight: 800; color: var(--ink-3); white-space: nowrap">
                                            <span>{txt!(d)}</span>
                                        </span>
                                    </Each>
                                </div>
                                <div style="display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 3px">
                                    <Each list=days(m) key=|i, _| i let:d>
                                        {let face = look(d);
                                        view! {
                                        <button type="button" data-cover data-n=move || days_between(today.get(), d.get()) tabindex=move || if d.get() == seat.get() { 0 } else { -1 } aria-label=move || format!("{}, {}", name(d.get()), load(d.get()).text(d.get() > today.get())) style=css!("{}; aspect-ratio: 1; min-width: 0; padding: 0; border: 0; border-radius: {}px; cursor: pointer", face, round) />
                                        }}
                                    </Each>
                                </div>
                            </section>
                            }}
                        </Each>
                    </div>
                    <Show when=yes!(below)>
                        <div style=css!("flex: none; display: flex; flex-wrap: {}; align-items: center; gap: 6px; font-size: 14px; line-height: 20px; font-weight: 800; color: var(--ink-2)", fold)>
                            <span style=css!("flex: 1 0 {}; min-width: 0; color: var(--ink)", sum_w)>
                                <span>{txt!(sum)}</span>
                            </span>
                            <span>
                                {t!("Ít")}
                            </span>
                            <Each list=scale key=|i, _| i let:s>
                                <span title=at!(s.text) style=css!("width: 18px; height: 18px; border-radius: 5px; {}", s.look) />
                            </Each>
                            <span>
                                {t!("Nhiều")}
                            </span>
                        </div>
                    </Show>
                    <Show when=yes!(hot)>
                        <div role="status" style=css!("position: absolute; left: {}px; top: {}px; transform: translate(-50%, {}); z-index: 4; width: max-content; max-width: 236px; box-sizing: border-box; padding: 9px 14px 10px; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 5px solid var(--line-2); border-radius: 14px; pointer-events: {}; cursor: pointer; animation: bz-fade .14s ease", tip_x, tip_y, tip_up, tip_hit)>
                            <Show when=yes!(phone)>
                                <button type="button" data-cover data-open aria-label=move || t!("Xem {}", tip_day.get()) style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; border-radius: 12px; background: transparent; cursor: pointer" />
                                <span aria-hidden="true" style="float: right; margin: 9px -5px 0 10px">
                                    <Icon icon="chevron-right" size=22.0 fill="none" stroke="var(--blue)" w=3.0 />
                                </span>
                            </Show>
                            <span style="display: block; font-size: 13px; line-height: 18px; font-weight: 800; color: var(--ink-3)">
                                <span>{txt!(tip_day)}</span>
                            </span>
                            <span style="display: block; font-size: 17px; line-height: 23px; font-weight: 800; color: var(--ink)">
                                <span>{txt!(tip_count)}</span>
                            </span>
                            <Each list=tip_names key=|i, _| i let:t>
                                <span style="display: block; margin-top: 2px; font-size: 14px; line-height: 19px; font-weight: 700; color: var(--ink-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                    <span>{txt!(t)}</span>
                                </span>
                            </Each>
                        </div>
                    </Show>
                </div>
                <Show when=yes!(side)>
                    <aside aria-label=t!("Chú thích") style="flex: none; width: 224px; box-sizing: border-box; padding: 16px 20px 18px; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 20px">
                        <span style="display: block; font: 800 44px/1.05 'Baloo 2', Nunito, sans-serif">
                            <span>{txt!(total)}</span>
                        </span>
                        <span style="display: block; font-size: 15px; line-height: 21px; font-weight: 800; color: var(--ink-2)">
                            <span>{txt!(under)}</span>
                        </span>
                        <span style="display: block; margin-top: 2px; font-size: 14px; line-height: 20px; color: var(--ink-3); text-wrap: balance">
                            <span>{txt!(parts)}</span>
                        </span>
                        <hr style="margin: 14px 0 12px; border: 0; border-top: 2px solid var(--line)" />
                        <span style="display: block; margin-bottom: 8px; font-size: 14px; line-height: 20px; font-weight: 800">
                            {t!("Số việc mỗi ngày")}
                        </span>
                        <div style="display: flex; flex-direction: column; gap: 7px">
                            <Each list=scale key=|i, _| i let:s>
                                <span style="display: flex; align-items: center; gap: 10px; font-size: 14px; line-height: 22px; font-weight: 700; color: var(--ink-2)">
                                    <span aria-hidden="true" style=css!("flex: none; width: 22px; height: 22px; border-radius: 6px; {}", s.look) />
                                    <span>{txt!(s.text)}</span>
                                </span>
                            </Each>
                        </div>
                    </aside>
                </Show>
            </div>
        </div>
    }
}
