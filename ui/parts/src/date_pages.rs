//! Các trang con của [`DatePicker`]: mỗi trang chỉnh một thứ, có nút lùi về trang chính.
use crate::calendar::*;
use crate::month_pick::MonthPick;
use crate::prelude::*;
use crate::time_quick::TimeQuick;
use crate::time_wheel::TimeWheel;
use blitz_core::time::{Hours, weekday};
use blitz_core::{Every, Plan, Remind, Repeat};

/// Trang đang mở của [`DatePicker`]. Thêm một thứ để chỉnh là thêm một trang ở đây và một hàng ở trang chính.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DatePage {
    /// Lịch, nút chọn nhanh và các hàng.
    #[default]
    Main,
    Time,
    Remind,
    Repeat,
    Due,
}

/// Kiểu của các hàng mở trang con, bên cạnh `style` riêng của từng hàng.
pub const ROWS: &str = "[data-set]{background:var(--paper)}[data-set]:hover{background:var(--soft);filter:none}[data-set]:active{background:var(--line);transform:none}[data-set]+[data-set]{border-top:2px solid var(--dock)!important}[data-set]:focus-visible{outline-offset:-4px;border-radius:14px}";

/// Khung của bảng ngày. `tall` là cao nhất tới đâu, viết như CSS; trong Sheet thì Sheet lo cả khung lẫn việc cuộn.
pub fn frame(phone: bool, tall: &str) -> String {
    if phone {
        return String::new();
    }
    let most = if tall.is_empty() { String::new() } else { format!("; max-height: {tall}; overflow: hidden auto; overscroll-behavior: contain; scrollbar-width: thin") };
    format!("background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 14px 18px 18px{most}")
}

/// Về trang chính thì con trỏ đứng lại đúng hàng `name` vừa mở.
pub fn to_row(root: NodeRef<html::Div>, name: &'static str) {
    request_animation_frame(move || {
        if let Some(root) = root.try_get_untracked().flatten()
            && let Some(row) = crate::dom::all(&root, "[data-set]").into_iter().find(|r| r.get_attribute("data-set").as_deref() == Some(name))
        {
            crate::dom::focus(&row);
            crate::dom::show(&row);
        }
    });
}

/// Trang mới bắt đầu từ trên cùng, dù trang chính đang cuộn tới đâu.
pub fn to_top(root: NodeRef<html::Div>, phone: bool) {
    if let Some(root) = root.get_untracked() {
        root.set_scroll_top(0);
        if phone && let Ok(Some(sheet)) = root.closest("[data-scroll]") {
            sheet.set_scroll_top(0);
        }
    }
}

/// Khung của một trang con: nút lùi, tên, và nút bỏ thứ đang chỉnh khi nó đang có.
#[component]
pub fn SubPage(
    #[prop(into)] title: Signal<String>,
    /// Chữ trên nút bỏ. Trống thì không có nút.
    #[prop(into, optional)]
    undo: Signal<String>,
    #[prop(into, optional)] on_undo: On,
    #[prop(into)] on_back: On<()>,
    /// Nút lùi nhận con trỏ khi trang vừa mở. Tắt đi khi trong trang có chỗ khác hợp hơn.
    #[prop(default = true)]
    focus: bool,
    children: Children,
) -> impl IntoView {
    back_closes(on_back);
    let back = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        if let Some(el) = back.get().filter(|_| focus) {
            crate::dom::focus(&el);
        }
    });
    // Nút bỏ biến mất theo thứ vừa bỏ. Con trỏ phải ở lại trang, không thì Esc đóng cả bảng thay vì lùi một trang.
    let drop = move |e: ev::MouseEvent| {
        if let Some(el) = back.get_untracked() {
            crate::dom::focus(&el);
        }
        on_undo.call(e);
    };
    view! {
        <div style="animation: bz-fade .16s ease">
            <div style="min-height: 44px; display: flex; align-items: center; gap: 4px">
                <button node_ref=back type="button" aria-label=t!("Về bảng ngày") title=t!("Về bảng ngày") on:click=move |_| on_back.call(()) style="flex: none; width: 44px; height: 44px; margin-left: -10px; padding: 0; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                    <Icon icon="chevron-left" size=22.0 fill="none" stroke="var(--ink-2)" w=3.2 />
                </button>
                <span style="flex: 1; min-width: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                    <span>{txt!(title)}</span>
                </span>
                <Show when=yes!(undo)>
                    <span data-chips style="flex: none">
                        <Chip label=undo icon="x" on_press=drop />
                    </span>
                </Show>
            </div>
            <div style="margin-top: 12px">{children()}</div>
        </div>
    }
}

/// Chữ nhỏ đứng trên một nhóm.
pub const CAP: &str = "font-size: 14px; line-height: 1.2; font-weight: 800; color: var(--ink-3)";

/// Giờ gợi ý khi việc chưa có giờ: đầu giờ tới nếu làm hôm nay, còn lại là 9:00.
fn guess(plan: Option<Plan>, today: Day) -> Minute {
    let hour = js_sys::Date::new_0().get_hours() as Minute;
    if plan.is_none_or(|p| p.start == today) { (hour + 1).min(23) * 60 } else { 9 * 60 }
}

const LONG: [(&str, Minute); 3] = [(vi!("30 phút"), 30), (vi!("1 giờ"), 60), (vi!("2 giờ"), 120)];

/// Hai hay ba cột đều nhau tùy bề rộng. Cột chưa có gì vẫn giữ chỗ, nên giờ kết thúc hiện ra thì nút vừa bấm vẫn nằm yên.
const COLS: &str = "display: grid; grid-template-columns: repeat(auto-fill, minmax(max(132px, 30%), 1fr)); gap: 18px 16px; align-items: start";
const COL: &str = "min-width: 0; display: flex; flex-direction: column; gap: 8px";

/// Đọc từ trái sang: bắt đầu lúc mấy giờ, chọn giờ đó bằng một cú bấm, kéo dài bao lâu, kết thúc lúc mấy giờ. Bánh xe kết thúc chỉ hiện khi có giờ kết thúc.
#[component]
pub fn TimePage(today: Signal<Day>, plan: Signal<Option<Plan>>, time: Signal<Option<Minute>>, until: Signal<Option<Minute>>, phone: Signal<bool>, on_time: On<Hours>, on_back: On<()>) -> impl IntoView {
    let hint = guess(plan.get_untracked(), today.get_untracked());
    let start = Memo::new(move |_| time.get().unwrap_or(hint));
    let end = Memo::new(move |_| until.get().unwrap_or(1440));
    let (unset, no_end) = (calc(move || time.get().is_none()), calc(move || until.get().is_none()));
    // Việc nhiều ngày chỉ có giờ bắt đầu.
    let one_day = calc(move || plan.get().is_none_or(|p| p.days() == 1));
    let undo = calc(move || if unset.get() { "" } else { t!("Bỏ giờ") });
    let set_label = calc(move || t!("Đặt {}", hm(start.get())));
    let spans = calc(move || !unset.get() && one_day.get());
    let ended = calc(move || spans.get() && !no_end.get());
    let run = move |long: Minute| calc(move || time.get().zip(until.get()).is_some_and(|(a, b)| a + long == b));
    let last = move |long: Minute| {
        let start = start.get_untracked();
        on_time.call((Some(start), Some((start + long).min(1440))));
    };
    let wheels = NodeRef::<html::Div>::new();
    // Nút "Đặt" cũng biến mất khi bấm, nên con trỏ về bánh xe giờ.
    let set = move |_: ev::MouseEvent| {
        if let Some(el) = wheels.get_untracked().and_then(|w| crate::dom::all(&w, "[data-wheel]").into_iter().next()) {
            crate::dom::focus(&el);
        }
        on_time.call((Some(start.get_untracked()), None));
    };
    view! {
        <SubPage title=t!("Giờ") undo=undo on_undo=move |_| on_time.call((None, None)) on_back=on_back focus=false>
            <div node_ref=wheels data-wheels style=COLS>
                <div style=COL>
                    <div style=CAP>{t!("Bắt đầu")}</div>
                    <TimeWheel label=t!("Giờ bắt đầu") value=start quiet=unset phone=phone focus=true on_pick=move |t| on_time.call((Some(t), None)) />
                </div>
                // Các nút nhanh đứng yên một chỗ dù đã có giờ hay chưa, để bấm liền tay. Thứ đổi theo giờ nằm bên dưới.
                <div style=COL>
                    <div style=CAP>{t!("Chọn nhanh")}</div>
                    <TimeQuick value=start phone=phone on_pick=move |t| on_time.call((Some(t), None)) />
                    <Show when=yes!(unset)>
                        <Button label=set_label icon="clock" on_press=set />
                    </Show>
                </div>
                <Show when=yes!(spans)>
                    <div style=COL>
                        <div style=CAP>{t!("Kéo dài")}</div>
                        <div data-chips style="display: flex; flex-wrap: wrap; gap: 8px">
                            <Chip label=t!("Không đặt") icon="" on=no_end on_press=move |_| last(0) />
                            {LONG.map(|(label, long)| view! { <Chip label=t!(label) icon="" on=run(long) on_press=move |_| last(long) /> }).into_view()}
                        </div>
                    </div>
                </Show>
                <Show when=yes!(ended)>
                    <div style=COL>
                        <div style=CAP>{t!("Kết thúc")}</div>
                        <TimeWheel label=t!("Giờ kết thúc") value=end after=calc(move || Some(start.get())) phone=phone on_pick=move |t| on_time.call((Some(start.get_untracked()), Some(t))) />
                    </div>
                </Show>
            </div>
        </SubPage>
    }
}

#[derive(Clone, PartialEq)]
struct Choice {
    at: usize,
    say: String,
    on: bool,
}

/// Vài lựa chọn mà chỉ một cái được chọn: chữ của từng cái và nó có đang được chọn không. `on_pick` nhận số thứ tự.
#[component]
pub fn Choices(label: &'static str, list: Signal<Vec<(String, bool)>>, #[prop(into)] on_pick: On<usize>) -> impl IntoView {
    let rows = calc(move || list.get().into_iter().enumerate().map(|(at, (say, on))| Choice { at, say, on }).collect::<Vec<_>>());
    view! {
        <div role="radiogroup" aria-label=label style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 8px 12px">
            <Each list=rows key=|i, _| i let:c>
                {
                    let on = sig!(c.on);
                    let look = calc(move || if on.get() { "background: var(--tint); border-color: var(--face); color: var(--tink)" } else { "background: var(--paper); border-color: var(--line); color: var(--ink)" });
                    view! {
                        <button type="button" role="radio" data-hue="sky" aria-checked=at!(on) on:click=move |_| on_pick.call(c.with_untracked(|c| c.at)) style=css!("min-width: 0; height: 46px; box-sizing: border-box; padding: 0 12px 0 14px; border-width: 2px 2px 4px; border-style: solid; border-radius: 14px; display: flex; align-items: center; gap: 10px; text-align: left; font: 800 15px/1.2 Nunito, sans-serif; cursor: pointer; {}", look)>
                            <span style="flex: 1; min-width: 0">
                                <span>{txt!(c.say)}</span>
                            </span>
                            <Show when=yes!(on)>
                                <Icon icon="check" size=18.0 fill="none" stroke="var(--tink)" w=3.6 />
                            </Show>
                        </button>
                    }
                }
            </Each>
        </div>
    }
}

#[component]
pub fn RemindPage(remind: Signal<Option<Remind>>, loud: Signal<bool>, phone: Signal<bool>, on_remind: On<Option<Remind>>, on_loud: On<bool>, on_back: On<()>) -> impl IntoView {
    let list = Memo::new(move |_| reminds(remind.get()));
    let pick = move |r: Option<Remind>| {
        on_remind.call(r);
        on_back.call(());
    };
    view! {
        <SubPage title=t!("Nhắc") on_back=on_back>
            <Choices label=t!("Nhắc") list=calc(move || list.with(|l| l.iter().map(|r| (remind_say(*r), remind.get() == *r)).collect())) on_pick=move |i: usize| pick(list.with_untracked(|l| l[i])) />
            <LoudSwitch on=loud phone=phone on_turn=on_loud />
        </SubPage>
    }
}

/// Nút bật "Nhắc to" cho một việc, dưới các mốc nhắc. Không có `on_turn` thì không hiện.
#[component]
pub fn LoudSwitch(on: Signal<bool>, phone: Signal<bool>, on_turn: On<bool>) -> impl IntoView {
    view! {
        <Show when=move || on_turn.is_set()>
            <div style="margin-top: 14px; display: flex; flex-direction: column; gap: 4px">
                <Switch on=on label=t!("Nhắc to") what="" phone=phone on_press=move |_| on_turn.call(!on.get_untracked()) />
                <span style="font: 700 14px/19px Nunito, sans-serif; color: var(--ink-3); text-wrap: pretty">
                    {t!("Tới giờ thì phủ cả màn hình máy tính, để đang mải làm vẫn thấy.")}
                </span>
            </div>
        </Show>
    }
}

const EVERY: [(&str, Every); 4] = [(vi!("Mỗi ngày"), Every::Day), (vi!("Mỗi tuần"), Every::Week), (vi!("Mỗi tháng"), Every::Month), (vi!("Mỗi năm"), Every::Year)];

#[component]
pub fn RepeatPage(today: Signal<Day>, plan: Signal<Option<Plan>>, repeat: Signal<Option<Repeat>>, phone: Signal<bool>, on_repeat: On<Option<Repeat>>, on_back: On<()>) -> impl IntoView {
    let every = calc(move || repeat.get().map(|r| r.every));
    let (spread, weekly) = (calc(move || every.get().is_some()), calc(move || every.get() == Some(Every::Week)));
    let undo = calc(move || if spread.get() { t!("Bỏ lặp lại") } else { "" });
    let step_text = calc(move || {
        let Some(r) = repeat.get() else { return String::new() };
        let unit = match r.every {
            Every::Day => t!("ngày"),
            Every::Week => t!("tuần"),
            Every::Month => t!("tháng"),
            Every::Year => t!("năm"),
        };
        format!("{} {unit}", r.n)
    });
    let step = move |d: i32| {
        move |_: ev::MouseEvent| {
            if let Some(r) = repeat.get_untracked() {
                let n = (r.n as i32 + d).clamp(1, 99) as u16;
                on_repeat.call(Some(Repeat { n, ..r }));
            }
        }
    };
    let own_day = move || plan.get().map_or(today.get(), |p| p.start);
    let on_days = Memo::new(move |_| match repeat.get() {
        Some(r) if !r.days.is_empty() => r.days,
        Some(_) => vec![weekday(own_day())],
        None => vec![],
    });
    let flip_day = move |d: u8| {
        let Some(r) = repeat.get_untracked() else { return };
        let mut days = on_days.get_untracked();
        match days.iter().position(|x| *x == d) {
            // Lặp hằng tuần luôn cần ít nhất một thứ.
            Some(_) if days.len() == 1 => return,
            Some(i) => _ = days.remove(i),
            None => days.push(d),
        }
        days.sort_unstable();
        on_repeat.call(Some(Repeat { days, ..r }));
    };
    let tall = calc(move || if phone.get() { 44.0 } else { 40.0 });
    view! {
        <SubPage title=t!("Lặp lại") undo=undo on_undo=move |_| on_repeat.call(None) on_back=on_back>
            <div style="display: flex; flex-direction: column; gap: 18px">
                <div data-chips style="display: flex; flex-wrap: wrap; gap: 8px">
                    {EVERY.map(|(label, e)| view! { <Chip label=t!(label) icon="" on=calc(move || every.get() == Some(e)) on_press=move |_| on_repeat.call(Some(Repeat::every(e))) /> }).into_view()}
                </div>
                <Show when=yes!(spread)>
                    <div style="display: flex; align-items: center; justify-content: space-between; gap: 12px; font-size: 15px; font-weight: 800; color: var(--ink)">
                        {t!("Cứ mỗi")}
                        <span style="display: flex; align-items: center; gap: 4px">
                            <IconButton icon="minus" label=t!("Lặp dày hơn") size=tall glyph=16.0 w=3.2 on_press=step(-1) />
                            <span aria-live="polite" style="min-width: 88px; text-align: center">
                                <span>{txt!(step_text)}</span>
                            </span>
                            <IconButton icon="plus" label=t!("Lặp thưa hơn") size=tall glyph=16.0 w=3.2 on_press=step(1) />
                        </span>
                    </div>
                </Show>
                <Show when=yes!(weekly)>
                    <div style="display: flex; flex-direction: column; gap: 8px">
                        <div style=CAP>{t!("Vào thứ")}</div>
                        <div role="group" aria-label=t!("Lặp vào thứ") style="display: flex; gap: 5px">
                            {(0_u8..7).map(|i| {
                                let on = calc(move || on_days.with(|d| d.contains(&i)));
                                let look = calc(move || if on.get() { "background: var(--tint); border-color: var(--face); color: var(--tink)" } else { "background: var(--paper); border-color: var(--line); color: var(--ink-2)" });
                                view! {
                                    <button type="button" data-hue="sky" aria-pressed=at!(on) on:click=move |_| flip_day(i) style=css!("flex: 1; min-width: 0; height: {}px; box-sizing: border-box; padding: 0; border-width: 2px 2px 4px; border-style: solid; border-radius: 12px; font: 800 14px Nunito, sans-serif; cursor: pointer; {}", tall, look)>
                                        <span>{t!(WEEK[i as usize])}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </Show>
            </div>
        </SubPage>
    }
}

#[component]
pub fn DuePage(today: Signal<Day>, plan: Signal<Option<Plan>>, deadline: Signal<Option<Day>>, phone: Signal<bool>, on_deadline: On<Option<Day>>, on_back: On<()>) -> impl IntoView {
    let page = RwSignal::new(None::<Day>);
    let home = calc(move || deadline.get().or(plan.get().map(|p| p.end)).unwrap_or(today.get()));
    let seen = calc(move || deadline.get().map(Plan::on));
    let undo = calc(move || if deadline.get().is_some() { t!("Bỏ hạn") } else { "" });
    let picks = Memo::new(move |_| quick_due(today.get()).to_vec());
    let words = calc(move || match plan.get() {
        Some(p) if p.days() > 1 => t!("Định làm {}", span(p)),
        Some(p) => t!("Định làm {}", blitz_core::lang::mid(&long(p.start))),
        None => t!("Ngày muộn nhất phải xong").into(),
    });
    let pick = move |d: Option<Day>| {
        on_deadline.call(d);
        on_back.call(());
    };
    view! {
        <SubPage title=t!("Hạn chót") undo=undo on_undo=move |_| pick(None) on_back=on_back>
            <div style="display: flex; flex-wrap: wrap; gap: 16px 24px">
                <div style="flex: 1 1 210px; min-width: 0">
                    <MonthPick today=today seen=seen home=home page=page coral=true phone=phone on_pick=move |d| pick(Some(d)) />
                </div>
                <div data-chips style="flex: 1 1 264px; min-width: 0; display: flex; flex-direction: column; gap: 12px">
                    <span style="font-size: 15px; font-weight: 800; color: var(--ink-3)">
                        <span>{txt!(words)}</span>
                    </span>
                    <div style="display: flex; flex-wrap: wrap; gap: 8px">
                        <Each list=picks key=|i, _| i let:c>
                            <Chip label=calc(move || c.with(|c| c.0)) hue="coral" icon="" on=calc(move || deadline.get() == Some(c.with(|c| c.1))) on_press=move |_| pick(Some(c.with_untracked(|c| c.1))) />
                        </Each>
                    </div>
                </div>
            </div>
        </SubPage>
    }
}
