//! Thanh trên: tên nơi đang mở, Group by, Filter, ẩn hiện công cụ và bốn kiểu xem.
use super::fit::{Fit, head_below, top_fit};
use super::menus::Anchor;
use super::show::focus_when_shown;
use crate::prelude::*;
use crate::views::CalendarTop;
use blitz_core::list::{Filter, Group, Place, Sort, When};
use leptos::wasm_bindgen::JsCast;

#[component]
pub fn TaskTop() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let app = s.app;
    let shown = Memo::new(move |_| s.shown());
    let shelf = calc(move || s.on_shelf());
    let heading = calc(move || {
        if s.searching() {
            return t!("Tìm “{}”", s.q.with(|q| q.trim().to_owned()));
        }
        s.place.with(|p| match p {
            Place::All => "All".into(),
            Place::Today => t!("Hôm nay").into(),
            Place::Archive => "Archive".into(),
            Place::Someday => t!("Để sau").into(),
            Place::Dropped => t!("Thôi").into(),
            p => app.with(|d| d.folder_name(p.folder())),
        })
    });
    let finding = calc(move || phone && s.find.get());
    let top_on = calc(move || !finding.get());
    let step = Memo::new(move |_| top_fit(s));
    let words = calc(move || shown.get() != Some(Look::Calendar) && step.get() == Fit::Words);
    let views_on = calc(move || !shelf.get());
    let can_group = calc(move || views_on.get() && matches!(shown.get(), Some(Look::List | Look::Board)));
    let tray = calc(move || s.menu.with(|m| m.as_ref().and_then(|m| m.tray)));
    let group_open = calc(move || tray.get() == Some(Tray::Group));
    let group_on = calc(move || group_open.get() || s.group.get() != Group::Section || sort_here(s) != Some(Sort::Priority));
    let filter_open = calc(move || tray.get() == Some(Tray::Filter));
    let lit = calc(move || s.filter.with(Filter::count));
    let any = Memo::new(move |_| lit.get() > 0);
    let filter_on = calc(move || filter_open.get() || lit.get() > 0);
    let filter_n = calc(move || if lit.get() > 0 { lit.get().to_string() } else { String::new() });
    let filter_say = calc(move || if lit.get() > 0 { t!("Filter, đang lọc {} điều kiện", lit.get()) } else { "Filter".into() });
    let label = move |word: &'static str| calc(move || if words.get() { word.to_owned() } else { String::new() });
    let open = move |kind: Tray| {
        move |e: ev::MouseEvent| {
            if let Some(p) = under(s, &e) {
                open_tray(s, kind, p);
            }
        }
    };
    let is_calendar = calc(move || shown.get() == Some(Look::Calendar));
    let noday_on = calc(move || phone && is_calendar.get() && s.span.get() != Span::Year);
    let own = Memo::new(move |_| s.place.with(|p| p.folder().map(str::to_owned)).filter(|_| phone && !s.searching() && !is_calendar.get()));
    let folder_say = calc(move || own.get().map(|id| t!("Tùy chọn {}", app.with(|d| d.folder_name(Some(&id))))).unwrap_or_default());
    // Bảng càng hẹp thì càng gộp: bốn kiểu xem thành một nút, rồi tới các nút công cụ.
    let packed = calc(move || step.get() == Fit::Tools);
    let group_top = calc(move || can_group.get() && !packed.get());
    let filter_top = calc(move || views_on.get() && !packed.get());
    let can_bare = calc(move || !shelf.get() && !phone && !packed.get());
    let tools_top = calc(move || !shelf.get() && packed.get());
    let tools_on = calc(move || group_on.get() && can_group.get() || filter_on.get());
    let tools_say = calc(move || if lit.get() > 0 { t!("Công cụ, đang lọc {} điều kiện", lit.get()) } else { t!("Công cụ").into() });
    let tools = move |e: ev::MouseEvent| {
        if let Some(p) = under(s, &e) {
            tools_menu(s, &e, p, can_group.get_untracked());
        }
    };
    let views_top = calc(move || !shelf.get() && !phone && step.get() >= Fit::Icons);
    let look_top = calc(move || !shelf.get() && step.get() < Fit::Icons);
    let look_now = calc(move || Look::ALL.into_iter().find(|l| shown.get() == Some(l.0)));
    let look_icon = calc(move || look_now.get().map_or("list", |l| l.2).to_owned());
    let look_say = calc(move || look_now.get().map_or(t!("Kiểu xem").into(), |l| t!("Kiểu xem: {}", l.1)));
    let views_row = calc(move || phone && !shelf.get() && !s.searching() && !s.find.get());
    let flush = calc(move || phone && !shelf.get() && !s.searching());
    let in_today = calc(move || !head_below(s) && s.place.with(|p| *p == Place::Today) && !s.searching());
    let bare_say = calc(move || if s.bare.get() { t!("Hiện thanh công cụ") } else { t!("Ẩn thanh công cụ") }.to_owned());
    let menu = if phone {
        On::from(move |_| {
            s.nav.set(true);
            s.pop.set(Pop::Shut);
            s.bar.set(false);
        })
    } else {
        On::default()
    };
    let find_in = NodeRef::<html::Input>::new();
    focus_when_shown(find_in);
    let end_find = move |_| {
        s.find.set(false);
        s.q.set(String::new());
    };
    view! {
        <Show when=yes!(finding)>
            <header style="flex: none; height: 56px; box-sizing: border-box; padding: 0 12px 0 4px; border-bottom: 2px solid var(--line); display: flex; align-items: center; gap: 4px">
                <IconButton icon="chevron-left" label=t!("Quay lại") kind="plain" size=44.0 glyph=26.0 w=2.8 on_press=end_find />
                <div style="flex: 1; min-width: 0">
                    <SearchField value=s.q on_text=On::from(move |q| s.q.set(q)) input_ref=find_in />
                </div>
            </header>
        </Show>
        <Show when=yes!(top_on)>
            <TopBar title=heading phone=phone flush=flush on_menu=menu>
                <Show when=yes!(in_today)>
                    <TodayHead text=label(t!("Chọn trọng tâm")) />
                </Show>
                <Show when=yes!(is_calendar)>
                    <CalendarTop />
                </Show>
                <Show when=yes!(group_top)>
                    <BarButton icon="group" text=label("Group by") label="Group by" on=group_on open=group_open count="" on_press=On::from(open(Tray::Group)) />
                </Show>
                <Show when=yes!(filter_top)>
                    {move || {
                        let clear = if any.get() { On::from(move |_| s.filter.set(Filter::default())) } else { On::default() };
                        view! { <BarButton icon="funnel" text=label("Filter") label=filter_say on=filter_on open=filter_open count=filter_n on_press=On::from(open(Tray::Filter)) on_clear=clear /> }
                    }}
                </Show>
                <Show when=yes!(noday_on)>
                    <NodayButton />
                </Show>
                <Show when=yes!(own)>
                    <IconButton icon="ellipsis" label=folder_say on_press=move |e: ev::MouseEvent| {
                        if let Some(id) = own.get_untracked() {
                            s.folder_menu(&id, Anchor::button(&e, false));
                        }
                    } />
                </Show>
                <Show when=yes!(can_bare)>
                    <IconButton icon=calc(move || if s.bare.get() { "eye" } else { "eye-off" }.to_owned()) label=bare_say on=s.bare on_press=move |_| flip_bare(s) />
                </Show>
                <Show when=yes!(tools_top)>
                    <BarButton icon="ellipsis" text="" label=tools_say on=tools_on count=filter_n on_press=On::from(tools) />
                </Show>
                <Show when=yes!(look_top)>
                    <BarButton icon=look_icon text="" label=look_say on=false more=true on_press=On::from(move |e: ev::MouseEvent| look_menu(s, &e, shown.get_untracked())) />
                </Show>
                <Show when=yes!(views_top)>
                    <Segmented label=t!("Kiểu xem")>
                        <LookItems shown=shown />
                    </Segmented>
                </Show>
            </TopBar>
        </Show>
        <Show when=yes!(views_row)>
            <div style="flex: none; padding: 0 12px 10px; border-bottom: 2px solid var(--line)">
                <Segmented label=t!("Kiểu xem") fill=true>
                    <LookItems shown=shown />
                </Segmented>
            </div>
        </Show>
    }
}

/// Góc dưới bên phải của nút vừa bấm, tính trong màn.
fn under(s: State, e: &ev::MouseEvent) -> Option<(f64, f64)> {
    let Anchor::Button { el, .. } = Anchor::button(e, false) else { return None };
    let el = el.closest("[data-box]").ok().flatten().unwrap_or(el);
    let r = el.get_bounding_client_rect();
    Some(s.spot_at(r.right(), r.bottom()))
}

/// Mở bảng Group by hoặc Filter, góc trên bên phải nằm ngay dưới điểm `p`.
fn open_tray(s: State, kind: Tray, p: (f64, f64)) {
    const WIDE: f64 = 468.0;
    let tall = s.root.get_untracked().map_or(600.0, |r| r.offset_height() as f64);
    s.pop.set(Pop::Shut);
    s.menu.set(Some(MenuBox {
        label: if kind == Tray::Group { t!("Group by và sắp xếp") } else { "Filter" }.into(),
        x: (p.0 - WIDE).max(10.0),
        y: p.1 + 6.0,
        w: WIDE,
        tray: Some(kind),
        tall: (tall - p.1 - 18.0).max(200.0),
        ..MenuBox::default()
    }));
}

/// Menu của nút "…" khi bảng hẹp: những nút không còn chỗ trên thanh.
fn tools_menu(s: State, e: &ev::MouseEvent, p: (f64, f64), can_group: bool) {
    let lit = s.filter.with_untracked(Filter::count);
    let filter = MenuItem::new("Filter", "funnel", move |_| open_tray(s, Tray::Filter, p)).on(lit > 0);
    let filter = if lit > 0 { filter.with_sub(t!("Đang lọc {lit} điều kiện", lit)) } else { filter };
    let bare = s.bare.get_untracked();
    let (say, icon) = if bare { (t!("Hiện thanh công cụ"), "eye") } else { (t!("Ẩn thanh công cụ"), "eye-off") };
    let group = can_group.then(|| MenuItem::new(t!("Group by và sắp xếp"), "group", move |_| open_tray(s, Tray::Group, p)));
    let items = group.into_iter().chain([filter, MenuItem::new(say, icon, move |_| flip_bare(s))]).collect();
    s.pop.set(Pop::Shut);
    s.menu_at(Anchor::button(e, false), t!("Công cụ"), 250.0, items);
}

/// Menu của nút kiểu xem khi bốn kiểu không còn đủ chỗ đứng cạnh nhau.
fn look_menu(s: State, e: &ev::MouseEvent, now: Option<Look>) {
    let items = Look::ALL.into_iter().map(|(look, label, icon)| MenuItem::new(label, icon, move |_| to_look(s, look)).on(now == Some(look))).collect();
    s.pop.set(Pop::Shut);
    s.menu_at(Anchor::button(e, false), t!("Kiểu xem"), 210.0, items);
}

/// Dòng tổng Effort và nút chọn trọng tâm, chỉ có ở Hôm nay.
#[component]
pub fn TodayHead(#[prop(into)] text: Signal<String>) -> impl IntoView {
    let s = State::here();
    let load = s.app.memo(|d, clock| blitz_core::today::load(d, clock.today()).text());
    view! {
        <Show when=yes!(load)>
            <span data-load style="min-width: 0; font-size: 15px; font-weight: 700; line-height: 1.3; color: var(--ink-3)">
                <span>{txt!(load)}</span>
            </span>
        </Show>
        <BarButton icon="target" text=text label=t!("Chọn trọng tâm hôm nay") on=false on_press=move |_| s.ask.set(Some(AskBox::Picks)) />
    }
}

#[component]
fn LookItems(shown: Memo<Option<Look>>) -> impl IntoView {
    let s = State::here();
    Look::ALL
        .map(|(look, label, icon)| {
            let on = calc(move || shown.get() == Some(look));
            let press = move |_| to_look(s, look);
            if s.phone {
                view! {
                    <div style="flex: 1; min-width: 0">
                        <SegItem icon=icon label=label hue="sky" fill=true on=on on_press=press />
                    </div>
                }
                .into_any()
            } else {
                view! { <SegItem icon=icon label=label hue="sky" on=on on_press=press /> }.into_any()
            }
        })
        .collect_view()
}

fn to_look(s: State, look: Look) {
    let here = s.look.get_untracked() == look;
    let turn = move || {
        batch(|| {
            s.look.set(look);
            s.q.set(String::new());
            s.end_naming();
            s.inline.set(None);
            s.held.set(None);
            s.noday.set(false);
        });
    };
    if here { turn() } else { scene(Way::Swap, turn) }
}

fn flip_bare(s: State) {
    crate::views::close_voice(s);
    batch(|| {
        s.bare.update(|b| *b = !*b);
        s.bar.set(false);
        s.pop.set(Pop::Shut);
        s.zet.set(false);
    });
    s.later("bare", 30, move || {
        let say = if s.bare.get_untracked() { t!("Hiện thanh công cụ") } else { t!("Ẩn thanh công cụ") };
        let button = s.root.get_untracked().and_then(|r| r.query_selector(&format!("button[aria-label=\"{say}\"]")).ok().flatten());
        if let Some(b) = button.and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok()) {
            super::show::focus(&b);
        }
    });
}

/// Nút mở tấm "Chưa có ngày" của lịch trên điện thoại, cũng là chỗ thả để bỏ ngày.
#[component]
fn NodayButton() -> impl IntoView {
    let s = State::here();
    let over = calc(move || s.over.with(|o| o == "noday"));
    let up = calc(move || s.noday.get() && s.sel.with(Option::is_none));
    let count = calc(move || {
        let ids: std::collections::HashSet<Id> = s.lanes.with(|all| all.iter().flat_map(|l| &l.tasks).filter(|t| t.plan.is_none()).map(|t| t.id.clone()).collect());
        ids.len().to_string()
    });
    let press = move |_| {
        if s.skip.get_value() {
            return;
        }
        s.noday.set(true);
        s.pop.set(Pop::Shut);
        s.menu.set(None);
        s.bar.set(false);
    };
    view! {
        <div data-drop="noday" data-over=at!(over) style="border-radius: 14px">
            <BarButton icon="calendar-plus" text="" label=t!("Chưa có ngày") on=up open=up count=count on_press=press />
        </div>
    }
}

/// Bảng của Group by và Filter: nổi dưới nút trên máy tính, là một tấm ở đáy trên điện thoại.
#[component]
pub fn TrayBox() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let tray = Memo::new(move |_| s.menu.with(|m| m.as_ref().and_then(|m| m.tray)));
    let on = calc(move || matches!(tray.get(), Some(Tray::Group | Tray::Filter)));
    let label = calc(move || s.menu.with(|m| m.as_ref().map(|m| m.label.clone()).unwrap_or_default()));
    let filter = calc(move || tray.get() == Some(Tray::Filter));
    let title = calc(move || if filter.get() { "Filter" } else if phone { "Group by" } else { "" }.to_owned());
    let parts = Memo::new(move |_| match tray.get() {
        Some(Tray::Filter) => filter_parts(s),
        Some(Tray::Group) => group_parts(s),
        _ => vec![],
    });
    let can_clear = calc(move || filter.get() && s.filter.with(|f| f.count() > 0));
    let clear = move |_| s.filter.set(Filter::default());
    let close = move |_| s.menu.set(None);
    let bx = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(el) = bx.get() {
            request_animation_frame(move || super::show::focus(&el));
        }
    });
    if phone {
        return view! {
            <Show when=yes!(on)>
                <Sheet title=title label=label on_close=close>
                    <FilterMenu bare=true title="" label=label parts=parts can_clear=can_clear on_clear=clear on_pick=On::from(move |k: String| pick(s, &k)) />
                </Sheet>
            </Show>
        }
        .into_any();
    }
    let look = move || {
        s.menu.with(|m| {
            let m = m.clone().unwrap_or_default();
            format!("position: absolute; left: {}px; top: {}px; z-index: 41; width: {}px; filter: drop-shadow(0 8px 14px rgba(35, 40, 74, .13)); animation: bz-drop .16s ease", m.x, m.y, m.w)
        })
    };
    let tall = calc(move || s.menu.with(|m| format!("{}px", m.as_ref().map_or(600.0, |m| m.tall))));
    view! {
        <Show when=yes!(on)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng bảng") on:click=close style="position: absolute; inset: 0; z-index: 40; width: 100%; padding: 0; border: 0; background: transparent; cursor: default" />
            <div style=look>
                <FilterMenu title=title label=label parts=parts tall=tall box_ref=bx can_clear=can_clear on_clear=clear on_pick=On::from(move |k: String| pick(s, &k)) />
            </div>
        </Show>
    }
    .into_any()
}

fn chip(key: String, label: &str, icon: &str, hue: &'static str, on: bool) -> FilterChip {
    FilterChip { key, label: label.into(), icon: icon.into(), hue, on }
}

fn group_parts(s: State) -> Vec<FilterPart> {
    let own = s.place.with(Place::has_sections);
    let (group, sort) = (s.group.get(), sort_here(s));
    let groups = Group::ALL.iter().enumerate().map(|(i, g)| {
        let (label, icon) = g.label();
        let label = if *g == Group::Section && !own { t!("Mặc định") } else { label };
        chip(format!("group:{i}"), label, icon, "sky", *g == group)
    });
    let sorts = Sort::ALL.iter().enumerate().map(|(i, x)| {
        let (label, _, icon) = x.label();
        chip(format!("sort:{i}"), label, icon, "sky", Some(*x) == sort)
    });
    let hint = sort.map_or(t!("Mỗi thư mục đang xếp một kiểu"), |s| s.label().1);
    let title = if s.phone { "" } else { "Group by" };
    vec![
        FilterPart { title: title.into(), hint: String::new(), chips: groups.collect() },
        FilterPart { title: t!("Sắp xếp").into(), hint: hint.into(), chips: sorts.collect() },
    ]
}

/// Bốn khoảng ngày để lọc: khóa, tên, màu.
const WHENS: [(When, &str, &str); 4] =
    [(When::Before, vi!("Từ hôm trước"), "grape"), (When::Today, vi!("Hôm nay"), "yellow"), (When::Week, vi!("Tuần này"), "mint"), (When::Never, vi!("Chưa có ngày"), "gray")];

pub fn priority_hue(p: Priority) -> &'static str {
    match p {
        Priority::High => "coral",
        Priority::Medium => "yellow",
        Priority::Low => "sky",
        Priority::None => "gray",
    }
}

const PRIORITIES: [Priority; 4] = [Priority::High, Priority::Medium, Priority::Low, Priority::None];

fn filter_parts(s: State) -> Vec<FilterPart> {
    let f = s.filter.get();
    let part = |title: &str, chips: Vec<FilterChip>| FilterPart { title: title.into(), hint: String::new(), chips };
    let pr = PRIORITIES.map(|p| chip(format!("pr:{}", p.as_str()), p.label(), "flag", priority_hue(p), f.priority.contains(&p)));
    let when = WHENS.iter().enumerate().map(|(i, (w, label, hue))| chip(format!("when:{i}"), t!(label), "", hue, f.when.contains(w)));
    let tags = s.app.with(|d| d.live_tags().iter().map(|g| chip(format!("tag:{}", g.id), &g.name, &g.icon, g.hue.as_str(), f.tag.contains(&g.id))).collect::<Vec<_>>());
    let all = vec![
        part(t!("Mức quan trọng"), pr.into()),
        part(t!("Ngày"), when.collect()),
        part("Tag", tags),
        part(t!("Đính kèm"), vec![chip("files:".into(), t!("Có ảnh hoặc file"), "paperclip", "sky", f.files)]),
    ];
    all.into_iter().filter(|p| !p.chips.is_empty()).collect()
}

fn flip<T: PartialEq>(list: &mut Vec<T>, x: T) {
    match list.iter().position(|y| *y == x) {
        Some(i) => drop(list.remove(i)),
        None => list.push(x),
    }
}

fn pick(s: State, key: &str) {
    let (kind, v) = key.split_once(':').unwrap_or((key, ""));
    let nth = || v.parse::<usize>().unwrap_or(0);
    match kind {
        "group" => s.group.set(Group::ALL[nth().min(Group::ALL.len() - 1)]),
        "sort" => sort_by(s, Sort::ALL[nth().min(Sort::ALL.len() - 1)]),
        "pr" => PRIORITIES.into_iter().filter(|p| p.as_str() == v).for_each(|p| s.filter.update(|f| flip(&mut f.priority, p))),
        "when" => s.filter.update(|f| flip(&mut f.when, WHENS[nth().min(3)].0)),
        "tag" => s.filter.update(|f| flip(&mut f.tag, v.to_owned())),
        _ => s.filter.update(|f| f.files = !f.files),
    }
}

/// Cách sắp xếp đang thấy. `None` khi xem All mà mỗi Task folder xếp một kiểu.
fn sort_here(s: State) -> Option<Sort> {
    s.app.with(|d| s.place.with(|p| blitz_core::list::sort_here(d, p, s.group.get())))
}

/// Mỗi nơi tự nhớ cách sắp xếp của nó. Chọn "Tự kéo" thì chưa việc nào đổi chỗ, từ đó mới kéo.
fn sort_by(s: State, sort: Sort) {
    s.app.send(Action::SortBy { place: s.place.get_untracked(), group: s.group.get_untracked(), sort });
}
