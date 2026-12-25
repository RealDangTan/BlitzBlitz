//! Tờ lịch một tháng để bấm chọn ngày: ngày định làm hay hạn chót đều dùng nó.
use crate::calendar::*;
use crate::prelude::*;
use blitz_core::Plan;
use blitz_core::time::add_months;
use chrono::Datelike;

#[derive(Clone, PartialEq)]
struct Cell {
    day: Day,
    n: u32,
    aria: String,
    on: bool,
    due: bool,
    ink: &'static str,
    band: String,
    look: &'static str,
}

#[component]
pub fn MonthPick(
    #[prop(into)] today: Signal<Day>,
    /// Những ngày đang chọn.
    #[prop(into)]
    seen: Signal<Option<Plan>>,
    /// Chưa lật trang thì mở ở tháng chứa ngày này.
    #[prop(into)]
    home: Signal<Day>,
    /// Ngày 1 của tháng đã lật tới. Nơi dùng giữ nó, để rời bảng rồi quay lại vẫn đúng trang.
    page: RwSignal<Option<Day>>,
    /// Ngày dưới con trỏ.
    #[prop(into, optional)]
    over: RwSignal<Option<Day>>,
    /// Ngày có cờ hạn chót.
    #[prop(into, optional)]
    due: Signal<Option<Day>>,
    /// Đang chọn hạn chót: ngày chọn màu cam thay vì xanh.
    #[prop(optional)]
    coral: bool,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] on_pick: On<Day>,
) -> impl IntoView {
    let size = move |phone_px: f64, desk_px: f64| calc(move || if phone.get() { phone_px } else { desk_px });
    let (turn, sign) = (size(44.0, 40.0), size(22.0, 18.0));
    let first = Memo::new(move |_| page.get().unwrap_or(first_of(home.get())));
    let month = calc(move || t!("{}, {}", blitz_core::fmt::month_name(first.get().month()), first.get().year()));
    let flick = move |n: i32| move |_: ev::MouseEvent| page.set(Some(add_months(first.get_untracked(), n)));
    let (prev, next) = (flick(-1), flick(1));
    let away = move |_: ev::MouseEvent| over.set(None);
    let (tip_ink, tip_look) = if coral { ("var(--hink)", "background: var(--face); border-bottom: 4px solid var(--edge)") } else { ("#ffffff", "background: #2560f0; border-bottom: 4px solid #1a3fa8") };
    let days = Memo::new(move |_| {
        let (first, today, over, seen, due) = (first.get(), today.get(), over.get(), seen.get(), due.get());
        sheet(first)
            .into_iter()
            .map(|d| {
                let tip = seen.is_some_and(|p| d == p.start || d == p.end);
                let inn = seen.is_some_and(|p| p.days() > 1 && p.covers(d));
                let (head, tail) = (seen.is_some_and(|p| d == p.start), seen.is_some_and(|p| d == p.end));
                let (l, r) = (if head { "10px" } else { "0" }, if tail { "10px" } else { "0" });
                let gap = |edge| if edge { "2px" } else { "0" };
                Cell {
                    day: d,
                    n: d.day(),
                    aria: dm(d),
                    on: inn || tip,
                    due: due == Some(d),
                    ink: if tip {
                        tip_ink
                    } else if inn {
                        "var(--blue-3)"
                    } else if d.month() != first.month() {
                        "var(--ink-3)"
                    } else {
                        "var(--ink)"
                    },
                    band: if inn {
                        format!("left: {}; right: {}; background: var(--pick-2); border-bottom: 4px solid var(--ring); border-radius: {l} {r} {r} {l}", gap(head), gap(tail))
                    } else {
                        "display: none".into()
                    },
                    look: if tip {
                        tip_look
                    } else if d == today {
                        if inn { "border: 2px solid #4cc3ff" } else { "border: 2px solid #4cc3ff; background: var(--sky)" }
                    } else if over == Some(d) && !inn {
                        "background: var(--soft)"
                    } else {
                        "display: none"
                    },
                }
            })
            .collect::<Vec<_>>()
    });
    // Máy tính: tháng năm hay sáu tuần đều cao như nhau, lật trang thì bảng không nhảy.
    let tall = calc(move || if phone.get() { format!("{}px", days.with(|d| d.len() / 7 * 48)) } else { "clamp(190px, 31vh, 226px)".into() });
    view! {
        <div>
            <div data-hue=if coral { "coral" } else { "sky" }>
                <div style=css!("height: {}px; display: flex; align-items: center; justify-content: space-between", turn)>
                    <IconButton icon="chevron-left" label=t!("Tháng trước") kind="plain" size=turn glyph=sign w=3.2 on_press=prev />
                    <span aria-live="polite" style="font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                        <span>{txt!(month)}</span>
                    </span>
                    <IconButton icon="chevron-right" label=t!("Tháng sau") kind="plain" size=turn glyph=sign w=3.2 on_press=next />
                </div>
                <div style="margin-top: 8px; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr))">
                    {WEEK.map(|d| view! {
                        <span style="height: 24px; text-align: center; font-size: 13px; line-height: 18px; font-weight: 800; color: var(--ink-3)">
                            <span>{t!(d)}</span>
                        </span>
                    }).into_view()}
                </div>
                <div on:mouseleave=away style=css!("height: {}; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); grid-auto-rows: minmax(0, 1fr); row-gap: 4px", tall)>
                    <Each list=days key=|i, _| i let:d>
                        <button type="button" data-cover on:click=move |_| on_pick.call(d.with_untracked(|d| d.day)) on:mouseenter=move |_| over.set(Some(d.with_untracked(|d| d.day))) aria-label=at!(d.aria) aria-pressed=at!(d.on) style=css!("position: relative; min-width: 0; padding: 0; border: 0; border-radius: 10px; background: transparent; color: {}; font: 800 15px Nunito, sans-serif; cursor: pointer", d.ink)>
                            <span aria-hidden="true" style=css!("position: absolute; top: 0; bottom: 0; box-sizing: border-box; {}", d.band) />
                            <span aria-hidden="true" style=css!("position: absolute; inset: 0 2px; box-sizing: border-box; border-radius: 10px; {}", d.look) />
                            <span style="position: relative">
                                <span>{txt!(d.n)}</span>
                            </span>
                            <Show when=yes!(d.due)>
                                <span aria-hidden="true" data-hue="coral" style="position: absolute; top: -3px; right: -1px">
                                    <Icon icon="flag" size=15.0 fill="var(--fill)" stroke="var(--tink)" w=2.6 />
                                </span>
                            </Show>
                        </button>
                    </Each>
                </div>
            </div>
        </div>
    }
}
