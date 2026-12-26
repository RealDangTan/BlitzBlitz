//! Từ CountPicker.dc.html của bản vẽ: trang "Đếm ngày" của bảng ngày.
use crate::calendar::*;
use crate::date_pages::*;
use crate::icon_book::BOOKS;
use crate::month_pick::MonthPick;
use crate::prelude::*;
use crate::time_quick::TimeQuick;
use crate::time_wheel::TimeWheel;
use blitz_core::lunar::Lunar;
use blitz_core::rewards;
use blitz_core::rules::COUNT_AT;
use blitz_core::time::clamp_day;
use blitz_core::count::{Again, Count, CountLook, CountUnits, Preset, presets};
use blitz_core::Plan;
use chrono::Datelike;
use wasm_bindgen::JsCast;

/// Trang đang mở. Những thứ hay dùng nằm ở trang chính, mỗi thứ còn lại một hàng và một trang, như [`DatePicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum CountPage {
    #[default]
    Main,
    Again,
    Units,
    Look,
    Icon,
    Ahead,
}

impl CountPage {
    /// Tên của hàng mở trang này, để tìm lại nó khi quay về.
    fn row(self) -> &'static str {
        match self {
            CountPage::Main => "",
            CountPage::Again => "again",
            CountPage::Units => "units",
            CountPage::Look => "look",
            CountPage::Icon => "icon",
            CountPage::Ahead => "ahead",
        }
    }
}

/// Một hàng của trang chính.
#[derive(Clone, PartialEq)]
struct Row {
    page: CountPage,
    icon: &'static str,
    name: &'static str,
    say: String,
    /// Khác với lúc mới tạo, nên chữ đậm màu hơn.
    chosen: bool,
}

/// Năm gõ hoặc bấm được. Trước đó thì lịch của app không vẽ tới.
const YEARS: std::ops::RangeInclusive<i32> = 1900..=2100;

/// Chỉnh một đếm ngày: chọn dịp, ngày, kiểu đếm, màu; kiểu thẻ, icon, lặp lại và lời nhắc nằm ở các trang con.
#[component]
pub fn CountPicker(
    #[prop(into)] today: Signal<Day>,
    #[prop(into)] count: Signal<Count>,
    /// Tên trên hình xem trước. Trống thì hình chỉ có con số.
    #[prop(into, optional)]
    title: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    /// Giờ nhắc. Chưa chọn thì là giờ mặc định của `core`.
    #[prop(into, optional)]
    time: Signal<Option<Minute>>,
    #[prop(into)] on_count: On<Count>,
    #[prop(into)] on_hue: On<Hue>,
    #[prop(into)] on_time: On<Minute>,
    /// Như của [`DatePicker`].
    #[prop(into, optional)]
    loud: Signal<bool>,
    #[prop(into, optional)] on_loud: On<bool>,
    /// Chọn một dịp có sẵn. Có hàm này thì mới có hàng các dịp, vì chỉ lúc tạo mới cần tới nó.
    #[prop(into, optional)]
    on_preset: On<Preset>,
    /// Như của [`DatePicker`].
    #[prop(into, optional)]
    phone: Signal<bool>,
    #[prop(into, optional)] tall: Signal<String>,
    /// Thứ đứng trên cùng của trang chính, như nút chuyển trang của [`DatePager`].
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let shell = calc(move || tall.with(|tall| frame(phone.get(), tall)));
    let root = NodeRef::<html::Div>::new();
    let page = RwSignal::new(CountPage::Main);
    let is = move |p: CountPage| calc(move || page.get() == p);
    let (main, in_again, in_units, in_look, in_icon, in_ahead) =
        (is(CountPage::Main), is(CountPage::Again), is(CountPage::Units), is(CountPage::Look), is(CountPage::Icon), is(CountPage::Ahead));
    let back = On::from(move |()| {
        let Some(was) = page.try_get_untracked().filter(|p| *p != CountPage::Main) else { return };
        page.set(CountPage::Main);
        to_row(root, was.row());
    });
    let open = move |p: CountPage| {
        page.set(p);
        to_top(root, phone.get_untracked());
    };
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" && !main.get_untracked() {
            e.prevent_default();
            e.stop_propagation();
            back.call(());
        }
    };
    let change = move |f: &dyn Fn(Count) -> Count| on_count.call(f(count.get_untracked()));
    let face = calc(move || count.with(|c| CountFace::read(c, today.get())));

    // ---- Các dịp có sẵn
    let month = RwSignal::new(None::<Day>);
    let ready = Memo::new(move |_| if on_preset.is_set() { presets(today.get()) } else { vec![] });
    let has_ready = calc(move || ready.with(|r| !r.is_empty()));
    let take = move |p: Preset| {
        month.set(None);
        on_preset.call(p);
    };

    // ---- Ngày
    let day = Memo::new(move |_| count.with(|c| c.day));
    let seen = calc(move || Some(Plan::on(day.get())));
    let go_year = move |year: i32| {
        let old = day.get_untracked();
        if YEARS.contains(&year) {
            month.set(None);
            change(&|c| Count { day: clamp_day(year, old.month(), old.day()), ..c });
        }
    };
    let year = calc(move || day.get().year().to_string());
    let on_year = move |e: ev::Event| {
        if let Ok(year) = event_target_value(&e).trim().parse() {
            go_year(year);
        }
    };
    // Rời ô khi năm còn gõ dở thì ô trở về năm đang dùng.
    let end_year = move |e: ev::FocusEvent| {
        if let Some(input) = e.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) {
            input.set_value(&year.get_untracked());
        }
    };
    let moon = calc(move || count.with(|c| if c.again == Again::Lunar { Lunar::of(c.day).label() } else { String::new() }));

    // ---- Còn hay đã bao lâu: theo điều đang thật sự đọc được, vì ngày đã qua mà không lặp lại thì chỉ đếm lên được.
    let up = calc(move || face.with(|f| f.up));
    let early = calc(move || count.with(|c| c.up && c.day > today.get()));

    let rows = Memo::new(move |_| {
        count.with(|c| {
            let row = |page, icon, name, say: String, chosen| Row { page, icon, name, say, chosen };
            let again = match c.again {
                // Ngày âm nói rõ hơn là chữ "theo âm lịch".
                Again::Lunar => t!("Mỗi {}", Lunar::of(c.day).label()),
                other => other.label().to_owned(),
            };
            let icon = BOOKS.iter().flat_map(|g| &g.items).find(|g| g.icon == c.icon).map(|g| g.label.to_owned());
            let mut rows = vec![
                row(CountPage::Look, "palette", t!("Kiểu thẻ"), c.look.label().into(), c.look != CountLook::default()),
                row(CountPage::Icon, "sticker", "Icon", icon.unwrap_or_else(|| if c.icon.is_empty() { t!("Không") } else { t!("Đang dùng") }.into()), !c.icon.is_empty()),
                row(CountPage::Units, "ruler", t!("Đếm theo"), c.units.label().into(), c.units != CountUnits::default()),
                row(CountPage::Again, "repeat", t!("Lặp lại"), again, c.again != Again::Never),
            ];
            // Ngày đã qua và không trở lại thì không còn gì để nhắc trước.
            if c.next(today.get()).is_some() {
                let say = match c.ahead {
                    Some(_) => format!("{}, {}", ahead_say(c.ahead), hm(time.get().unwrap_or(COUNT_AT))),
                    None => t!("Không").into(),
                };
                rows.push(row(CountPage::Ahead, "bell", t!("Nhắc"), say, c.ahead.is_some()));
            }
            rows
        })
    });
    let row_tall = calc(move || if phone.get() { 52 } else { 46 });
    let turn_size = calc(move || if phone.get() { 44.0 } else { 38.0 });

    // ---- Trang con
    let agains = calc(move || Again::ALL.map(|a| (a.label().to_owned(), count.with(|c| c.again == a))).to_vec());
    let pick_again = move |i: usize| {
        change(&|c| Count { again: Again::ALL[i], ..c });
        back.call(());
    };
    let units = calc(move || CountUnits::ALL.map(|u| (u.label().to_owned(), count.with(|c| c.units == u))).to_vec());
    let pick_units = move |i: usize| {
        change(&|c| Count { units: CountUnits::ALL[i], ..c });
        back.call(());
    };
    let ahead = Memo::new(move |_| count.with(|c| c.ahead));
    let ahead_list = Memo::new(move |_| aheads(ahead.get()));
    let ahead_rows = calc(move || ahead_list.with(|l| l.iter().map(|a| (ahead_say(*a), ahead.get() == *a)).collect::<Vec<_>>()));
    let pick_ahead = move |i: usize| {
        let to = ahead_list.with_untracked(|l| l[i]);
        change(&|c| Count { ahead: to, ..c });
    };
    let rings = calc(move || ahead.get().is_some());
    let at = calc(move || time.get().unwrap_or(COUNT_AT));
    let icon = calc(move || count.with(|c| c.icon.clone()));
    // Kiểu là quà lên Level mà chưa tới: Level sẽ mở nó. Vẽ riêng ngoài app thì không có dữ liệu, nên không khóa gì.
    let app = use_context::<App>();
    let shut = Memo::new(move |_| {
        let Some(app) = app else { return vec![] };
        app.with(|d| CountLook::ALL.into_iter().filter(|l| !rewards::has_look(d, *l)).filter_map(|l| Some((l, rewards::look_level(l)?))).collect::<Vec<_>>())
    });
    let pick_look = move |look: CountLook| {
        if let Some((_, level)) = shut.with_untracked(|s| s.iter().find(|x| x.0 == look).copied()) {
            if let Some(app) = app {
                app.say(t!("“{}” là quà của Level {level}", look.label(), level));
            }
            return;
        }
        change(&|c| Count { look, ..c });
        back.call(());
    };
    let pick_icon = move |icon: String| {
        change(&|c| Count { icon: icon.clone(), ..c });
        back.call(());
    };
    let no_icon = calc(move || if icon.with(String::is_empty) { "" } else { t!("Bỏ icon") });

    let children = StoredValue::new(children);
    let top = move || children.with_value(Clone::clone).map(|c| c());
    view! {
        <div>
            <style>{ROWS}</style>
            <div node_ref=root role="group" aria-label=t!("Đếm ngày") on:keydown=on_key style=css!("width: 100%; box-sizing: border-box; color: var(--ink); {}", shell)>
                <Show when=yes!(main)>
                    {top()}
                    <div style="display: flex; flex-direction: column; gap: 16px">
                        <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 16px 24px">
                            <div style="flex: 1 1 210px; min-width: 0; display: flex; flex-direction: column; align-items: center; gap: 12px">
                                <div style="width: 100%; max-width: 300px">
                                    <CountPaper title=title face=face hue=hue alarm=rings />
                                </div>
                                <ColorPick hue=hue phone=phone on_pick=move |h: &'static str| on_hue.call(Hue::parse(h).unwrap_or_default()) />
                            </div>
                            <Show when=yes!(has_ready)>
                                <div style="flex: 1 1 264px; min-width: 0; display: flex; flex-direction: column; gap: 8px">
                                    <div style=CAP>{t!("Dịp có sẵn")}</div>
                                    <div data-chips style="display: flex; flex-wrap: wrap; gap: 8px">
                                        <Each list=ready key=|i, _| i let:p>
                                            <Chip label=calc(move || p.with(|p| p.title)) icon=sig!(p.count.icon) hue=calc(move || p.with(|p| p.hue.as_str()))
                                                on=calc(move || p.with(|p| count.with(|c| (c.day, c.again, &c.icon) == (p.count.day, p.count.again, &p.count.icon)))) on_press=move |_| take(p.get_untracked()) />
                                        </Each>
                                    </div>
                                </div>
                            </Show>
                        </div>
                        <div style="display: flex; flex-wrap: wrap; gap: 16px 24px">
                            <div style="flex: 1 1 210px; min-width: 0; display: flex; flex-direction: column; gap: 10px">
                                <MonthPick today=today seen=seen home=day page=month phone=phone on_pick=move |d: Day| change(&|c| Count { day: d, ..c }) />
                                // Dịp thường ở nhiều năm trước, lật từng tháng thì lâu.
                                <div style="display: flex; align-items: center; justify-content: space-between; gap: 10px; font-size: 15px; font-weight: 800">
                                    <span style="min-width: 0; display: flex; flex-direction: column">
                                        {t!("Năm")}
                                        <Show when=yes!(moon)>
                                            <span style="font-size: 14px; line-height: 1.2; color: var(--ink-3)">
                                                <span>{txt!(moon)}</span>
                                            </span>
                                        </Show>
                                    </span>
                                    <span style="flex: none; display: flex; align-items: center; gap: 4px">
                                        <IconButton icon="minus" label=t!("Năm trước") size=turn_size glyph=16.0 w=3.2 on_press=move |_| go_year(day.get_untracked().year() - 1) />
                                        <input aria-label=t!("Năm") inputmode="numeric" maxlength="4" autocomplete="off" prop:value=txt!(year) on:input=on_year on:focusout=end_year style=css!("width: 62px; height: {}px; box-sizing: border-box; padding: 0; border: 2px solid var(--line); border-radius: 12px; background: var(--paper); color: var(--ink); text-align: center; font: 800 16px Nunito, sans-serif", turn_size) />
                                        <IconButton icon="plus" label=t!("Năm sau") size=turn_size glyph=16.0 w=3.2 on_press=move |_| go_year(day.get_untracked().year() + 1) />
                                    </span>
                                </div>
                            </div>
                            <div style="flex: 1 1 264px; min-width: 0; display: flex; flex-direction: column; gap: 14px">
                                <div style="display: flex; flex-direction: column; gap: 6px">
                                    <Segmented label=t!("Đếm ngược hay đếm lên") fill=true>
                                        {[(false, t!("Còn bao lâu")), (true, t!("Đã bao lâu"))].map(|(to, label)| view! {
                                            <div style="flex: 1; min-width: 0">
                                                <SegItem icon="" label=label pad=6.0 fill=true on=calc(move || up.get() == to) on_press=move |_| change(&|c| c.toward(to, today.get_untracked())) />
                                            </div>
                                        }).into_view()}
                                    </Segmented>
                                    <Show when=yes!(early)>
                                        <span aria-live="polite" style="padding: 0 4px; font-size: 14px; line-height: 1.35; font-weight: 700; color: var(--ink-3)">{t!("Ngày này chưa tới. Qua ngày đó app sẽ đếm lên.")}</span>
                                    </Show>
                                </div>
                                <div style="border: 2px solid var(--line); border-radius: 16px; overflow: hidden; display: flex; flex-direction: column">
                                    <Each list=rows key=|_, r| r.page as u8 let:r>
                                        {let ink = calc(move || if r.with(|r| r.chosen) { "var(--blue-3)" } else { "var(--ink-3)" });
                                        view! { <button type="button" data-set=move || r.with(|r| r.page.row()) on:click=move |_| open(r.with_untracked(|r| r.page)) style=css!("width: 100%; min-height: {}px; box-sizing: border-box; padding: 0 10px 0 14px; border: 0; display: flex; align-items: center; gap: 12px; text-align: left; color: var(--ink); font: 800 15px/1.25 Nunito, sans-serif; cursor: pointer", row_tall)>
                                            <Icon icon=sig!(r.icon) size=20.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                                            <span style="flex: none">
                                                <span>{txt!(r.name)}</span>
                                            </span>
                                            <span style=css!("flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: right; color: {}", ink)>
                                                <span>{txt!(r.say)}</span>
                                            </span>
                                            <Icon icon="chevron-right" size=16.0 fill="none" stroke="var(--ink-4)" w=3.2 />
                                        </button> }}
                                    </Each>
                                </div>
                            </div>
                        </div>
                    </div>
                </Show>
                <Show when=yes!(in_look)>
                    <SubPage title=t!("Kiểu thẻ") on_back=back>
                        <div role="radiogroup" aria-label=t!("Kiểu thẻ") style="display: grid; grid-template-columns: repeat(auto-fit, minmax(130px, 1fr)); gap: 14px">
                            {CountLook::ALL.map(|l| {
                                let on = calc(move || count.with(|c| c.look == l));
                                let ring = calc(move || if on.get() { "var(--blue)" } else { "transparent" });
                                // Kiểu đang dùng thì không khóa, kể cả khi Level tụt vì bỏ tick một việc.
                                let level = calc(move || shut.with(|s| s.iter().find(|x| x.0 == l).map(|x| x.1)).filter(|_| !on.get()).map(|n| format!("Level {n}")).unwrap_or_default());
                                let dim = calc(move || if level.with(String::is_empty) { "" } else { "opacity: .55" });
                                let sample = calc(move || CountFace { look: l.as_str(), ..face.get() });
                                view! {
                                    <button type="button" role="radio" aria-checked=at!(on) on:click=move |_| pick_look(l) style="min-width: 0; padding: 0; border: 0; background: transparent; display: flex; flex-direction: column; align-items: stretch; gap: 7px; color: var(--ink); font: 800 15px/1.2 Nunito, sans-serif; cursor: pointer">
                                        <span style=css!("position: relative; display: block; padding: 3px; border: 3px solid {}; border-radius: 15px", ring)>
                                            // Hình mẫu là chính tấm thẻ, thu nhỏ lại.
                                            <span style=css!("display: block; zoom: .62; {}", dim)>
                                                <CountPaper face=sample hue=hue />
                                            </span>
                                            <Show when=yes!(level)>
                                                <span style="position: absolute; right: 0; top: -5px; padding: 3px 8px 3px 6px; border-radius: 999px; background: var(--ink); display: inline-flex; align-items: center; gap: 4px; color: var(--paper); font: 800 12px/1.2 Nunito, sans-serif">
                                                    <Icon icon="lock" size=12.0 fill="none" stroke="var(--paper)" w=3.0 />
                                                    <span>{txt!(level)}</span>
                                                </span>
                                            </Show>
                                        </span>
                                        <span>{l.label()}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </SubPage>
                </Show>
                <Show when=yes!(in_icon)>
                    <SubPage title="Icon" undo=no_icon on_undo=move |_| pick_icon(String::new()) on_back=back>
                        <IconPick icon=icon hue=hue phone=phone on_pick=pick_icon />
                    </SubPage>
                </Show>
                <Show when=yes!(in_units)>
                    <SubPage title=t!("Đếm theo") on_back=back>
                        <Choices label=t!("Đếm theo") list=units on_pick=pick_units />
                    </SubPage>
                </Show>
                <Show when=yes!(in_again)>
                    <SubPage title=t!("Lặp lại") on_back=back>
                        <Choices label=t!("Lặp lại") list=agains on_pick=pick_again />
                    </SubPage>
                </Show>
                <Show when=yes!(in_ahead)>
                    <SubPage title=t!("Nhắc") on_back=back>
                        <Choices label=t!("Nhắc") list=ahead_rows on_pick=pick_ahead />
                        <Show when=yes!(rings)>
                            <div data-wheels style="margin-top: 18px; max-width: 320px; display: flex; flex-direction: column; gap: 8px">
                                <div style=CAP>{t!("Vào lúc")}</div>
                                <TimeWheel label=t!("Giờ nhắc") value=at phone=phone on_pick=on_time />
                                <TimeQuick value=at phone=phone on_pick=on_time />
                            </div>
                            <LoudSwitch on=loud phone=phone on_turn=on_loud />
                        </Show>
                    </SubPage>
                </Show>
            </div>
        </div>
    }
}
