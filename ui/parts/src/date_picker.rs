//! Từ DatePicker.dc.html của bản vẽ.
use crate::calendar::*;
use crate::date_pages::*;
use crate::month_pick::MonthPick;
use crate::prelude::*;
use blitz_core::time::Hours;
use blitz_core::{Plan, Remind, Repeat};

/// Chọn ngày định làm trên lịch, rồi mỗi thứ còn lại một hàng: bấm vào thì mở trang riêng của nó ([`DatePage`]).
/// Hàng nào không có nơi nhận (`on_time`, `on_repeat`) thì không hiện.
#[component]
pub fn DatePicker(
    #[prop(into)] today: Signal<Day>,
    /// Ngày định làm.
    #[prop(into)]
    plan: Signal<Option<Plan>>,
    #[prop(into, optional)] time: Signal<Option<Minute>>,
    #[prop(into, optional)] until: Signal<Option<Minute>>,
    #[prop(into, optional)] repeat: Signal<Option<Repeat>>,
    #[prop(into, optional)] on_plan: On<Option<Plan>>,
    /// Giờ bắt đầu và giờ kết thúc, theo luật của `core::time::retime`: đổi giờ bắt đầu thì giờ kết thúc là `None` và nơi
    /// nhận tự giữ độ dài; hai giờ bằng nhau là bỏ giờ kết thúc.
    #[prop(into, optional)]
    on_time: On<Hours>,
    #[prop(into, optional)] on_repeat: On<Option<Repeat>>,
    /// Nằm trong Sheet trên điện thoại: không có khung riêng, ô to hơn.
    #[prop(into, optional)]
    phone: Signal<bool>,
    /// Khung cao nhất tới đâu, viết như CSS. Dài hơn thì cuộn bên trong, viền vẫn đủ bốn cạnh. Trong Sheet thì Sheet tự cuộn.
    #[prop(into, optional)]
    tall: Signal<String>,
    /// Hiện thêm hàng nhắc trước và hàng hạn chót.
    #[prop(into, optional)]
    full: Signal<bool>,
    #[prop(into, optional)] remind: Signal<Option<Remind>>,
    #[prop(into, optional)] deadline: Signal<Option<Day>>,
    #[prop(into, optional)] on_remind: On<Option<Remind>>,
    #[prop(into, optional)] on_deadline: On<Option<Day>>,
    /// "Nhắc to": tới giờ thì phủ cả màn hình máy tính. Không có nơi nhận thì công tắc không hiện.
    #[prop(into, optional)]
    loud: Signal<bool>,
    #[prop(into, optional)] on_loud: On<bool>,
    /// Thứ đứng trên cùng của trang chính, như nút chuyển trang của [`DatePager`].
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let shell = calc(move || tall.with(|tall| frame(phone.get(), tall)));
    let root = NodeRef::<html::Div>::new();
    let page = RwSignal::new(DatePage::Main);
    let is = move |p: DatePage| calc(move || page.get() == p);
    let (main, in_time, in_remind, in_repeat, in_due) =
        (is(DatePage::Main), is(DatePage::Time), is(DatePage::Remind), is(DatePage::Repeat), is(DatePage::Due));
    let back = On::from(move |()| {
        let Some(was) = page.try_get_untracked().filter(|p| *p != DatePage::Main) else { return };
        page.set(DatePage::Main);
        to_row(root, set_name(was));
    });
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" && !main.get_untracked() {
            e.prevent_default();
            e.stop_propagation();
            back.call(());
        }
    };

    // Đang chọn khoảng thì `from` là đầu đã bấm, `over` là ngày dưới con trỏ.
    let from = RwSignal::new(None::<Day>);
    let over = RwSignal::new(None::<Day>);
    let many = RwSignal::new(None::<bool>);
    let month = RwSignal::new(None::<Day>);
    let multi = calc(move || many.get().unwrap_or(plan.get().is_some_and(|p| p.days() > 1)));
    let start = calc(move || from.get().filter(|_| plan.get().is_some()));
    let wait = calc(move || multi.get() && start.get().is_some());
    // Lúc chờ ngày cuối, dải chạy theo con trỏ.
    let seen = Memo::new(move |_| {
        let p = plan.get()?;
        Some(match start.get().filter(|_| wait.get()) {
            Some(from) => Plan::span(from, over.get().unwrap_or(p.end)),
            None => p,
        })
    });
    let home = calc(move || plan.get().map_or(today.get(), |p| p.start));
    let pick = move |d: Day| {
        if !multi.get_untracked() {
            on_plan.call(Some(Plan::on(d)));
            return;
        }
        let was = start.get_untracked();
        from.set(if was.is_none() { Some(d) } else { None });
        over.set(None);
        many.set(Some(true));
        on_plan.call(Some(was.map_or(Plan::on(d), |from| Plan::span(from, d))));
    };
    let flip = move |_: ev::MouseEvent| {
        let was = multi.get_untracked();
        many.set(Some(!was));
        from.set(if was { None } else { plan.get_untracked().map(|p| p.start) });
        over.set(None);
        if let Some(p) = plan.get_untracked().filter(|p| was && p.days() > 1) {
            on_plan.call(Some(Plan::on(p.start)));
        }
    };
    let words = calc(move || match seen.get() {
        None => t!("Chưa có ngày").to_owned(),
        Some(p) if p.days() > 1 => span(p),
        Some(p) if wait.get() => format!("{} –", dm(p.start)),
        Some(p) => long(p.start),
    });
    let more = calc(move || {
        let days = match seen.get() {
            Some(p) if p.days() > 1 => t!("{} ngày", p.days()),
            Some(_) if wait.get() => t!("tới ngày nào?").into(),
            None if deadline.get().is_some() => t!("Bắt đầu ngày nào?").into(),
            _ => String::new(),
        };
        let late = seen.get().zip(deadline.get()).filter(|(p, due)| p.end > *due).map(|(_, due)| t!("sau hạn {}", dm(due)));
        [Some(days).filter(|d| !d.is_empty()), late].into_iter().flatten().collect::<Vec<_>>().join(", ")
    });
    let has_more = calc(move || !more.get().is_empty());
    let picks = Memo::new(move |_| quick(today.get()).to_vec());
    let jump = move |p: Option<Plan>| {
        from.set(None);
        over.set(None);
        many.set(None);
        month.set(None);
        on_plan.call(p);
    };

    // ---- Các hàng. Mỗi hàng: trang mở ra, icon, tên, chữ đang có, và chữ đó có phải thứ đã chọn không.
    let (timed, repeats) = (on_time.is_set(), on_repeat.is_set());
    let rows = Memo::new(move |_| {
        let mut rows = Vec::new();
        if timed {
            rows.push((DatePage::Time, "clock", t!("Giờ"), time.get().map_or(t!("Không").into(), |t| clock(t, until.get())), time.get().is_some()));
        }
        if timed && full.get() {
            // Chưa có giờ thì chưa có gì để nhắc trước: hàng này dẫn tới trang giờ.
            let say = if time.get().is_some() { remind_say(remind.get()) } else { t!("Chọn giờ trước").into() };
            rows.push((DatePage::Remind, "bell", t!("Nhắc"), say, time.get().is_some() && remind.get().is_some()));
        }
        if repeats {
            let say = repeat.get().map_or(t!("Không").into(), |r| up(&r.label()));
            rows.push((DatePage::Repeat, "repeat", t!("Lặp lại"), say, repeat.get().is_some()));
        }
        if full.get() {
            rows.push((DatePage::Due, "flag", t!("Hạn chót"), deadline.get().map_or(t!("Không").into(), long), deadline.get().is_some()));
        }
        rows
    });
    let has_rows = calc(move || rows.with(|r| !r.is_empty()));
    let row_tall = calc(move || if phone.get() { 52 } else { 46 });
    let open = move |p: DatePage| {
        page.set(if p == DatePage::Remind && time.get_untracked().is_none() { DatePage::Time } else { p });
        to_top(root, phone.get_untracked());
    };
    let children = StoredValue::new(children);
    let top = move || children.with_value(Clone::clone).map(|c| c());
    view! {
        <div>
            <style>{ROWS}</style>
            <div node_ref=root role="group" aria-label=t!("Ngày và giờ nhắc") on:keydown=on_key style=css!("width: 100%; box-sizing: border-box; color: var(--ink); {}", shell)>
                <Show when=yes!(main)>
                    {top()}
                    <div style="display: flex; flex-wrap: wrap; gap: 18px 24px">
                        <div style="flex: 1 1 210px; min-width: 0">
                            <MonthPick today=today seen=seen home=home page=month over=over due=deadline phone=phone on_pick=pick />
                        </div>
                        <div style="flex: 1 1 264px; min-width: 0; display: flex; flex-direction: column; gap: 18px">
                            <div style="display: flex; flex-direction: column; gap: 12px">
                                // Một hay hai dòng chữ thì chỗ này vẫn cao như nhau: chữ đổi theo ngày dưới con trỏ, bảng mà nhảy là bấm trượt.
                                <div style="height: 38px; display: flex; align-items: center; gap: 8px">
                                    <span aria-live="polite" style="flex: 1; min-width: 0; display: flex; flex-direction: column">
                                        <span style="font-size: 18px; white-space: nowrap; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                            <span>{txt!(words)}</span>
                                        </span>
                                        <Show when=yes!(has_more)>
                                            <span style="font-size: 14px; line-height: 17px; font-weight: 800; color: var(--ink-3); overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                                <span>{txt!(more)}</span>
                                            </span>
                                        </Show>
                                    </span>
                                    <span data-chips style="flex: none">
                                        <Chip label=t!("Nhiều ngày") icon="calendar-range" on=multi on_press=flip />
                                    </span>
                                </div>
                                <div data-chips style="display: flex; flex-wrap: wrap; gap: 8px">
                                    <Each list=picks key=|i, _| i let:c>
                                        <Chip label=calc(move || c.with(|c| c.0)) on=calc(move || !wait.get() && plan.get() == c.with(|c| c.1)) icon="" on_press=move |_| jump(c.with_untracked(|c| c.1)) />
                                    </Each>
                                </div>
                            </div>
                            <Show when=yes!(has_rows)>
                                <div style="border: 2px solid var(--line); border-radius: 16px; overflow: hidden; display: flex; flex-direction: column">
                                    <Each list=rows key=|_, r| r.0 as u8 let:r>
                                        {let ink = calc(move || if r.with(|r| r.4) { "var(--blue-3)" } else { "var(--ink-3)" });
                                        view! { <button type="button" data-set=move || set_name(r.with(|r| r.0)) on:click=move |_| open(r.with_untracked(|r| r.0)) style=css!("width: 100%; min-height: {}px; box-sizing: border-box; padding: 0 10px 0 14px; border: 0; display: flex; align-items: center; gap: 12px; text-align: left; color: var(--ink); font: 800 15px/1.25 Nunito, sans-serif; cursor: pointer", row_tall)>
                                            <Icon icon=calc(move || r.with(|r| r.1)) size=20.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                                            <span style="flex: none">
                                                <span>{move || r.with(|r| r.2)}</span>
                                            </span>
                                            <span style=css!("flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: right; color: {}", ink)>
                                                <span>{move || r.with(|r| r.3.clone())}</span>
                                            </span>
                                            <Icon icon="chevron-right" size=16.0 fill="none" stroke="var(--ink-4)" w=3.2 />
                                        </button> }}
                                    </Each>
                                </div>
                            </Show>
                        </div>
                    </div>
                </Show>
                <Show when=yes!(in_time)>
                    <TimePage today=today plan=plan time=time until=until phone=phone on_time=on_time on_back=back />
                </Show>
                <Show when=yes!(in_remind)>
                    <RemindPage remind=remind loud=loud phone=phone on_remind=on_remind on_loud=on_loud on_back=back />
                </Show>
                <Show when=yes!(in_repeat)>
                    <RepeatPage today=today plan=plan repeat=repeat phone=phone on_repeat=on_repeat on_back=back />
                </Show>
                <Show when=yes!(in_due)>
                    <DuePage today=today plan=plan deadline=deadline phone=phone on_deadline=on_deadline on_back=back />
                </Show>
            </div>
        </div>
    }
}

/// Tên của hàng mở trang này, để tìm lại nó khi quay về.
fn set_name(p: DatePage) -> &'static str {
    match p {
        DatePage::Main => "",
        DatePage::Time => "time",
        DatePage::Remind => "remind",
        DatePage::Repeat => "repeat",
        DatePage::Due => "due",
    }
}

/// Viết hoa chữ đầu.
fn up(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|a| a.to_uppercase().chain(c).collect()).unwrap_or_default()
}
