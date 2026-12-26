//! Main: bạn là ai và làm được gì, xếp thành từng khối.
use super::arrange::{keep_fit, walls};
use super::cover::CoverBox;
use super::done::{DoneList, Memory};
use super::gifts::Gifts;
use super::levels;
use super::menus::Anchor;
use super::results::{Told, told};
use super::wins::WinsBody;
use crate::prelude::*;
use blitz_core::act::MainEdit;
use blitz_core::blocks::{self, HOBBIES, LEVEL, PROJECTS, RESULTS, Slot, WINS};
use blitz_core::model::Did;
use blitz_core::{BlockKind, progress};

/// Những khối mời viết đầu tiên.
const STARTS: [(&str, BlockKind); 4] = [
    (vi!("Kinh nghiệm"), BlockKind::Stops),
    (vi!("Kỹ năng"), BlockKind::Chips),
    (vi!("Học vấn"), BlockKind::Stops),
    (vi!("Sở thích"), BlockKind::Tiles),
];

#[component]
pub fn MainPage() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let (room, pad, gap) = if phone { ("56px 0 0", "0 14px 100px", 28) } else { ("0", "0 26px 44px", 34) };
    let arrange = calc(move || s.arrange.get());
    let reading = calc(move || !s.arrange.get());
    let arrange_desk = calc(move || s.arrange.get() && !phone);
    let arrange_phone = calc(move || s.arrange.get() && phone);
    let wall = calc(move || !s.arrange.get() || !phone);
    let own = has_own(s);
    let first = calc(move || !own.get() && !s.arrange.get());
    let can_add = calc(move || own.get());
    view! {
        <section data-scroll aria-label=t!("Trang của bạn") style=format!("position: absolute; inset: {room}; overflow: auto; background: var(--dock)")>
            <Show when=yes!(reading)>
                <Hero own=own />
            </Show>
            <Show when=yes!(arrange_desk)>
                <ArrangeHead />
            </Show>
            <Show when=yes!(first)>
                <FirstDay />
            </Show>
            <Show when=yes!(wall)>
                <Wall />
            </Show>
            <Show when=yes!(arrange_phone)>
                <Rows />
            </Show>
            <Show when=yes!(reading)>
                <div style=format!("padding: {pad}; display: flex; flex-direction: column; gap: {gap}px")>
                    <Show when=yes!(can_add)>
                        <button type="button" on:click=move |_| s.add_block() style="width: 100%; min-height: 64px; box-sizing: border-box; border: 3px dashed var(--dash); border-radius: 20px; background: transparent; display: flex; align-items: center; justify-content: center; gap: 9px; color: var(--ink-2); font: 800 17px/1.2 Nunito, sans-serif; cursor: pointer">
                            <Icon icon="plus" size=21.0 fill="none" stroke="var(--ink-2)" w=3.0 />
                            {t!("Thêm khối")}
                        </button>
                    </Show>
                    <Memory />
                    <Gifts />
                    <DoneList />
                </div>
            </Show>
            <CoverBox />
            // Nút Back của máy cũng thôi sắp khối.
            {move || (phone && arrange.get()).then(|| back_closes(move |()| s.stop_arrange()))}
        </section>
    }
}

/// Người dùng đã có khối nào của riêng mình chưa, kể cả khối đang cất.
fn has_own(s: State) -> Memo<bool> {
    s.app.memo(|d, _| blocks::slots(d).iter().any(|b| !blocks::is_auto(&b.block.id)))
}

#[component]
fn Hero(own: Memo<bool>) -> impl IntoView {
    let s = State::here();
    let title = calc(move || s.my_name());
    let intro = s.app.memo(|d, _| d.me().intro);
    let links = s.app.memo(|d, _| d.front().links);
    let me = my_face(s.app);
    let mood = calc(move || match s.mood.get() {
        "idle" => "happy",
        mood => mood,
    });
    let done = s.app.memo(|d, _| d.completions.values().filter(|c| c.what == Did::Task).count());
    let habits = s.app.memo(|d, _| d.live_habits().len());
    let stats = calc(move || {
        let projects = s.app.with(|d| main_projects(d, &s.app.paths.get()).len());
        [(done.get(), t!("việc đã xong")), (projects, t!("project")), (habits.get(), t!("habit đang giữ"))].map(|(n, text)| (n.to_string(), text.to_owned())).to_vec()
    });
    let grab = calc(move || s.cover_open.get() && !s.phone && s.app.with(|d| !d.front().cover.photo.is_empty()));
    view! {
        <ProfileHero phone=s.phone title=title intro=intro face=me links=links stats=stats cover=s.cover() grab=grab mood=mood can_arrange=own
            on_zet=move |_| s.greet()
            on_banner=move |_| s.cover_open.update(|c| *c = !*c)
            on_cover=move |e| s.slide_cover(e)
            on_face=move |_| s.face.set(true)
            on_edit=move |_| s.edit_hero()
            on_file=move |_| s.open_myself()
            on_arrange=move |_| s.start_arrange()
        />
    }
}

/// Đầu trang lúc đang sắp khối.
#[component]
fn ArrangeHead() -> impl IntoView {
    let s = State::here();
    let reset = move |_: ev::MouseEvent| s.app.send_undoable(Action::Main(MainEdit::Reset), |_| t!("Đã xếp lại như lúc đầu").into());
    view! {
        <header style="position: sticky; top: 0; z-index: 4; min-height: 86px; box-sizing: border-box; padding: 12px 26px; border-bottom: 2px solid var(--line); background: var(--paper); display: flex; align-items: center; gap: 8px">
            <div style="flex: 1; min-width: 0">
                <h1 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 27px; line-height: 1.2">
                    {t!("Sắp khối")}
                </h1>
                <p style="margin: 0; font-size: 16px; line-height: 1.4; color: var(--ink-2)">
                    {t!("Kéo khối để dời, bấm vạch để đổi độ rộng. Mỗi núm trên đầu là một cột.")}
                </p>
            </div>
            <Button label=t!("Về như lúc đầu") kind="plain" on_press=reset />
            <Button label=t!("Xong") on_press=move |_| s.stop_arrange() />
        </header>
    }
}

/// Chưa có khối nào của riêng mình: mời viết khối đầu tiên.
#[component]
fn FirstDay() -> impl IntoView {
    let s = State::here();
    let (margin, pad, size) = if s.phone { ("16px 14px 0", "18px 16px", 23) } else { ("24px 26px 0", "24px 28px", 25) };
    let starts = STARTS.into_iter().map(|(title, kind)| {
        let title = t!(title);
        let (icon, hue) = blocks::look(title);
        view! { <BlockChip title=title icon=icon hue=hue.as_str() on_press=move |_| s.start_block(title, kind) /> }
    });
    let starts = starts.collect_view();
    view! {
        <div style=format!("margin: {margin}; box-sizing: border-box; padding: {pad}; border: 3px dashed var(--line-2); border-radius: 24px; background: var(--paper); display: flex; flex-wrap: wrap; align-items: center; gap: 20px 34px")>
            <div style="flex: 1 1 300px; min-width: 0">
                <h2 style=format!("margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {size}px; line-height: 1.2")>
                    {t!("Kể về bạn ở đây")}
                </h2>
                <p style="margin: 6px 0 16px; font-size: 16px; line-height: 1.5; color: var(--ink-2); text-wrap: pretty">
                    {t!("Đã có file viết về mình thì đưa vào một lần. Chưa có thì chọn một khối rồi viết luôn.")}
                </p>
                <Button label=t!("Đưa file vào") icon="folder-input" on_press=move |_| s.open_myself() />
            </div>
            <div style="flex: 0 1 380px; min-width: 0; display: flex; flex-wrap: wrap; gap: 12px">
                {starts}
            </div>
        </div>
    }
}

/// Bức tường khối: khối nhỏ tự chui vào chỗ trống cạnh khối to.
#[component]
fn Wall() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let gap = if phone { 16 } else { 18 };
    let cols = Memo::new(move |_| match s.w.get() {
        _ if phone => 1_u8,
        w if w >= 900.0 => 3,
        w if w >= 600.0 => 2,
        _ => 1,
    });
    let pad = calc(move || match (phone, s.arrange.get()) {
        (true, _) => "16px 14px 0",
        (_, true) => "22px 26px 124px",
        _ => "22px 26px 0",
    });
    let (page, _) = walls(s);
    let node = NodeRef::<html::Div>::new();
    keep_fit(s, node, move || {
        page.track();
        cols.track();
        s.arrange.track();
    });
    view! {
        <div node_ref=node style=css!("position: relative; padding: {}; display: grid; grid-template-columns: repeat({}, minmax(0, 1fr)); grid-auto-rows: 4px; grid-auto-flow: row dense; column-gap: {gap}px", pad, cols)>
            <Each list=page key=|_, b| b.block.id.clone() let:b>
                {
                    let id = b.with_untracked(|b| b.block.id.clone());
                    let span = calc(move || b.with(|b| b.span).min(cols.get()));
                    view! {
                        <div data-block=id style=css!("grid-column: span {}; min-width: 0", span)>
                            <div data-fit style=format!("padding-bottom: {gap}px")>
                                <OneBlock b=b span=span />
                            </div>
                        </div>
                    }
                }
            </Each>
        </div>
    }
}

#[component]
fn OneBlock(b: Signal<Slot>, span: Signal<u8>) -> impl IntoView {
    let s = State::here();
    let id = b.with_untracked(|b| b.block.id.clone());
    let auto = blocks::is_auto(&id);
    let is_tiles = calc(move || b.with(|b| b.block.kind == BlockKind::Tiles));
    let tiles = hobbies(s, id.clone());
    // Khối nào có trang riêng thì "Xem tất cả" mở trang đó.
    let page = match id.as_str() {
        LEVEL => Some(Area::Levels),
        WINS => Some(Area::Wins),
        RESULTS => Some(Area::Results),
        _ => None,
    };
    let told_any = s.app.memo(|d, _| !blocks::results(d).is_empty());
    let act = calc(move || {
        let text = match page {
            Some(Area::Results) if !told_any.get() => "",
            Some(_) => t!("Xem tất cả"),
            None if is_tiles.get() && tiles.with(|t| t.iter().any(|t| t.habit.is_some())) => t!("Mở Habit"),
            None => "",
        };
        text.to_owned()
    });
    let on_act = move |_: ev::MouseEvent| match page {
        Some(page) => s.go_into(page, None),
        None => s.to_tab.call("habit"),
    };
    let on_edit = if auto {
        On::default()
    } else {
        let id = id.clone();
        On::from(move |_: ev::MouseEvent| s.edit_block(&id))
    };
    let which = id.clone();
    let body = move || match which.as_str() {
        LEVEL => view! { <LevelBody /> }.into_any(),
        WINS => view! { <WinsBody /> }.into_any(),
        RESULTS => view! { <ResultsBody span=span /> }.into_any(),
        PROJECTS => view! { <ProjectsBody span=span /> }.into_any(),
        _ => view! { <MeSection block=sig!(b.block) tiles=tiles on_hobby=move |(h, e): (HobbyLook, ev::MouseEvent)| s.press_hobby(h, &e) /> }.into_any(),
    };
    view! {
        <Block phone=s.phone title=sig!(b.title) icon=calc(move || b.with(|b| b.icon.to_owned())) hue=calc(move || b.with(|b| b.hue.as_str())) span=span
            edit=s.arrange lifted=calc(move || s.drag.with(|d| d.as_ref().is_some_and(|d| b.with(|b| b.block.id == d.block.id))))
            act=act on_act=on_act on_edit=on_edit
            on_size=move |n| s.size_block(&id, n)
            on_hide=move |_| s.hide_block(&b.get_untracked())
            on_grab=move |e| s.grab_block(b.get_untracked(), e)>
            {body()}
        </Block>
    }
}

/// Điện thoại sắp khối bằng một danh sách dòng nhỏ, vì khối thật cao hơn cả màn.
#[component]
fn Rows() -> impl IntoView {
    let s = State::here();
    let (page, _) = walls(s);
    let node = NodeRef::<html::Div>::new();
    keep_fit(s, node, move || page.track());
    view! {
        <div node_ref=node style="position: relative; padding: 14px 14px 240px; display: flex; flex-direction: column; gap: 9px">
            <p style="margin: 0 0 2px; font-size: 15px; line-height: 1.45; color: var(--ink-2)">
                {t!("Kéo tay nắm để đổi thứ tự.")}
            </p>
            <Each list=page key=|_, b| b.block.id.clone() let:b>
                <div data-block=b.with_untracked(|b| b.block.id.clone()) style=move || if s.drag.with(|d| d.as_ref().is_some_and(|d| b.with(|b| b.block.id == d.block.id))) { "opacity: .35" } else { "" }>
                    <BlockChip row=true title=sig!(b.title) icon=calc(move || b.with(|b| b.icon.to_owned())) hue=calc(move || b.with(|b| b.hue.as_str()))
                        on_grab=move |e| s.grab_block(b.get_untracked(), e)
                        on_hide=move |_| s.hide_block(&b.get_untracked()) />
                </div>
            </Each>
        </div>
    }
}

/// Tên một phần nằm dưới các khối.
#[component]
pub(super) fn Head(text: &'static str) -> impl IntoView {
    let size = if State::here().phone { 23 } else { 25 };
    view! {
        <h2 style=format!("margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {size}px; line-height: 1.15")>
            {text}
        </h2>
    }
}

// ---- Ruột của từng khối

#[component]
fn LevelBody() -> impl IntoView {
    let s = State::here();
    let level = s.app.memo(|d, _| progress::level(d));
    let n = calc(move || level.with(|l| l.level));
    let left = calc(move || level.with(|l| t!("Còn {} XP tới Level {}", l.need - l.into, l.level + 1)));
    let part = calc(move || level.with(|l| l.into as f64 * 100.0 / l.need.max(1) as f64));
    let ahead = levels::ahead(s);
    let gift = calc(move || ahead.with(|x| format!("Level {}: {}", x.level, x.names().join(", "))));
    view! {
        <div style="display: flex; align-items: center; gap: 16px">
            <span style="position: relative; flex: none; width: 74px; height: 74px; display: flex; align-items: center; justify-content: center">
                <span aria-hidden="true" style="position: absolute; inset: 0">
                    <Icon icon="star" size=74.0 fill="var(--face)" stroke="var(--edge)" w=1.6 />
                </span>
                <span style="position: relative; padding-top: 5px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 27px; line-height: 1; color: var(--hink)">
                    {txt!(n)}
                </span>
            </span>
            <div style="flex: 1; min-width: 0">
                <div style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 24px; line-height: 1.2">
                    "Level " {txt!(n)}
                </div>
                <div style="margin: 1px 0 8px; font-size: 15px; font-weight: 700; color: var(--ink-2)">
                    {txt!(left)}
                </div>
                <Meter label=left value=part hue="yellow" fill=true />
            </div>
        </div>
        <p style="margin: 14px 0 0; padding: 9px 12px; border-radius: 13px; background: var(--tint); display: flex; align-items: center; gap: 9px; color: var(--tink); font: 800 15px/1.35 Nunito, sans-serif">
            <Icon icon="gift" size=20.0 fill="none" stroke="var(--tink)" w=2.4 />
            <span style="min-width: 0; overflow-wrap: anywhere">{txt!(gift)}</span>
        </p>
    }
}

#[component]
fn ResultsBody(span: Signal<u8>) -> impl IntoView {
    let s = State::here();
    let slim = calc(move || s.phone || span.get() == 1);
    let any = s.app.memo(|d, _| !blocks::results(d).is_empty());
    let shown = s.app.memo(|d, _| blocks::on_main(d).into_iter().cloned().collect::<Vec<_>>());
    let list = Memo::new(move |_| shown.get().into_iter().map(|o| told(s, o)).enumerate().collect::<Vec<(usize, Told)>>());
    let lead = calc(move || {
        if any.get() {
            t!("Việc lớn làm xong thì kể lại bằng một câu. Bấm vào để xem cả câu chuyện.")
        } else {
            t!("Xong một việc lớn, Zét hỏi bạn một câu rồi cất vào đây, để dành cho CV và những lần phải kể về mình.")
        }
    });
    view! {
        <div style="margin: -4px -8px -8px">
            <p style="margin: 0 8px 8px; font-size: 16px; line-height: 1.45; color: var(--ink-2); text-wrap: pretty">
                {txt!(lead)}
            </p>
            <Each list=list key=|_, (_, r)| r.id.clone() let:r>
                <ResultCard phone=slim big=calc(move || r.with(|r| r.0 == 0)) text=calc(move || r.with(|r| r.1.text.clone())) from=calc(move || r.with(|r| r.1.from.clone())) cv=calc(move || r.with(|r| r.1.cv)) look=calc(move || r.with(|r| r.1.look.clone()))
                    on_press=move |_| s.open_result(r.with_untracked(|r| r.1.id.clone())) />
            </Each>
            <div style="padding: 6px 8px 0">
                <Button label=t!("Thêm kết quả") icon="plus" kind="soft" on_press=move |_| s.add_result() />
            </div>
        </div>
    }
}

#[derive(Clone, PartialEq)]
struct ProjectTile {
    id: Id,
    title: String,
    note: String,
    icon: String,
    hue: &'static str,
    cover: Vec<Look>,
}

#[component]
fn ProjectsBody(span: Signal<u8>) -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let gap = if phone { 12 } else { 14 };
    let cols = calc(move || if phone { 2 } else { span.get() });
    let list = Memo::new(move |_| {
        let all = s.app.with(|d| main_projects(d, &s.app.paths.get()));
        all.into_iter()
            .map(|p| ProjectTile {
                note: p.closed.map_or_else(|| s.count_note(&p.id), |day| t!("Xong {}", month_of(day, s.app.clock.get().today()))),
                icon: p.icon().to_owned(),
                hue: p.hue.as_str(),
                cover: s.cover_of(&Place::root(p.id.clone())),
                title: p.name,
                id: p.id,
            })
            .collect::<Vec<_>>()
    });
    let none = calc(move || list.with(Vec::is_empty));
    let hold = move |p: Signal<ProjectTile>, e: ev::PointerEvent| {
        let id = p.with_untracked(|p| p.id.clone());
        s.hold(e, move |at| s.project_menu(&id, at));
    };
    let right = move |p: Signal<ProjectTile>, e: ev::MouseEvent| {
        e.prevent_default();
        if !s.touch {
            s.project_menu(&p.with_untracked(|p| p.id.clone()), Anchor::mouse(&e));
        }
    };
    view! {
        <Show when=yes!(none)>
            <div style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px 18px; color: var(--ink-2); font-size: 16px; line-height: 1.45">
                <span style="flex: 1 1 200px">{t!("Chọn một thư mục trên máy, file trong đó hiện ra ở đây.")}</span>
                <Button label=t!("Thêm project") icon="plus" kind="soft" on_press=move |_| s.start_adding() />
            </div>
        </Show>
        <div style=css!("display: grid; grid-template-columns: repeat({}, minmax(0, 1fr)); gap: {gap}px", cols)>
            <Each list=list key=|_, p| p.id.clone() let:p>
                <ProjectCard phone=phone title=sig!(p.title) note=sig!(p.note) icon=sig!(p.icon) hue=sig!(p.hue) cover=sig!(p.cover)
                    on_press=move |_| s.go_into(Area::Files, Some(Place::root(p.with_untracked(|p| p.id.clone()))))
                    {..} on:pointerdown=move |e| hold(p, e) on:contextmenu=move |e| right(p, e) />
            </Each>
        </div>
    }
}

/// Các ô trong một khối ô nhỏ. Khối kiểu khác thì trống.
fn hobbies(s: State, block: Id) -> Memo<Vec<HobbyLook>> {
    s.app.memo(move |d, clock| {
        if blocks::is_auto(&block) || (block != HOBBIES && d.blocks.get(&block).is_none_or(|b| b.kind != BlockKind::Tiles)) {
            return vec![];
        }
        let look = |h: &blitz_core::Hobby| {
            let habit = blocks::tie(d, h, clock.today()).map(|(x, days)| (x.id.clone(), x.name.clone(), days));
            HobbyLook { id: h.id.clone(), name: h.name.clone(), icon: h.icon.clone(), hue: h.hue.as_str(), habit }
        };
        blocks::hobbies_in(d, &block).into_iter().map(look).collect()
    })
}
