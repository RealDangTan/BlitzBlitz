//! Các bảng của màn Board: lấy ảnh, lấy hình từ thư viện, đặt một Task xuống, và sửa một Task.
//!
//! | Máy | Ảnh và thư viện hình | Hai bảng về Task |
//! |---|---|---|
//! | Máy tính | Một cột bên phải, [`SideView`] | Ngay trên mặt vẽ, tại chỗ của thẻ, [`OpenCard`] |
//! | Điện thoại | Kéo lên từ đáy, [`SideView`] | Như ảnh, riêng khung sửa Task là cả trang |

use super::bars::sheet_height;
use super::bench::{Bench, TRAY, focus_when_shown};
use super::dock::can_drag;
use super::keys::detail_task;
use super::state::{Shelf, Shot, Side};
use super::task_side::TaskDetail;
use crate::prelude::*;
use ::parts::TaskPop;
use blitz_core::fmt::{self, fold};
use blitz_core::shape;
use blitz_core::wire::{FileKind, Go};
use kit::bridge::api;
use std::cmp::Ordering;

/// Mỗi lần hiện nhiều nhất chừng này ảnh. Thư mục nhiều hơn thì gõ tên để tìm.
const MOST: usize = 120;

/// Bảng nào đang mở. Task đang sửa bị xóa, hoặc thẻ của nó không còn trên board, thì coi như không có bảng nào.
fn open_kind(b: Bench) -> Memo<Option<&'static str>> {
    Memo::new(move |_| match b.side.get()? {
        Side::Image => Some("image"),
        Side::Shapes => Some("shapes"),
        Side::Task => Some("task"),
        Side::Detail(id) => b.card_of(&id).map(|_| "detail"),
    })
}

/// Bảng để lấy đồ ra, có cột riêng trên máy tính.
fn is_shelf(kind: &str) -> bool {
    matches!(kind, "image" | "shapes")
}

#[component]
pub fn SideView() -> impl IntoView {
    let b = Bench::here();
    let open = open_kind(b);
    Effect::new(move |_| {
        if open.with(Option::is_none) && b.side.with(Option::is_some) {
            b.close_side();
        }
    });
    let kind = Memo::new(move |_| open.get().filter(|k| b.phone || is_shelf(k)));
    let shown = calc(move || kind.with(Option::is_some));
    // Cửa sổ nhỏ thì bảng hẹp lại, để mặt vẽ còn đủ chỗ cho khay công cụ.
    let wide = Memo::new(move |_| match b.span.get() {
        0.0 => 440.0,
        all => (all - 620.0).clamp(360.0, 440.0),
    });
    let look = move || if b.phone { "display: contents".to_owned() } else { format!("position: relative; flex: none; width: {}px; animation: bz-slide .24s ease", wide.get()) };
    view! {
        <Show when=yes!(shown)>
            <div style=look>
                {move || kind.get().map(|kind| panel(b, kind))}
            </div>
        </Show>
    }
}

/// Khoảng hở giữa bảng Task và mép mặt vẽ.
const EDGE: f64 = 12.0;

/// Bảng mở ra từ góc của thẻ, và luôn nằm trọn trong mặt vẽ cỡ `w` nhân `h`.
fn unfold(at: Spot, (wide, tall): (f64, f64), (w, h): (f64, f64)) -> Rect {
    let (wide, tall) = (wide.min(w - 2.0 * EDGE), tall.min(h - 2.0 * EDGE));
    Rect { x: near(at.x.min(w - EDGE - wide).max(EDGE)), y: near(at.y.min(h - EDGE - tall).max(EDGE)), w: wide, h: tall }
}

/// Bảng Task của máy tính. Nó mở ngay tại thẻ và đi theo thẻ khi mặt vẽ dời, nhưng chữ luôn to bằng ở các màn khác, dù
/// mặt vẽ đang phóng to hay thu nhỏ.
#[component]
pub fn OpenCard() -> impl IntoView {
    let b = Bench::here();
    let open = open_kind(b);
    let kind = Memo::new(move |_| open.get().filter(|k| !b.phone && !is_shelf(k)));
    let shown = calc(move || kind.with(Option::is_some));
    // Task mới đang được ghi thì chưa có thẻ. Trong lúc đó bảng đứng yên chỗ cũ.
    let corner = Memo::new(move |old: Option<&Spot>| {
        let now = match b.side.get() {
            Some(Side::Detail(id)) => b.card_of(&id).map(|t| Spot { x: t.x, y: t.y }),
            _ => b.aimed.get(),
        };
        now.or(old.copied()).unwrap_or_default()
    });
    let look = move || {
        let (cam, at, view) = (b.camera.get(), corner.get(), b.size.get());
        let z = cam.zoom / 100.0;
        let size = if kind.get() == Some("task") { (380.0, 440.0) } else { (440.0, 680.0) };
        let r = unfold(Spot { x: cam.pan.x + at.x * z, y: cam.pan.y + at.y * z }, size, (view.w, view.h));
        // `--panel-h` để các bảng chọn bên trong không dài quá bảng này.
        format!("position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; --panel-h: {}px; z-index: 5; box-sizing: border-box; overflow: hidden; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 22px; box-shadow: 0 14px 34px rgba(35, 40, 74, .18); cursor: default; animation: bz-drop .16s ease", r.x, r.y, r.w, r.h, r.h - 8.0)
    };
    view! {
        <Show when=yes!(shown)>
            <div data-ui="" data-task-open="" style=look>
                {move || kind.get().map(|kind| panel(b, kind))}
            </div>
        </Show>
    }
}

fn panel(b: Bench, kind: &'static str) -> impl IntoView {
    let phone = b.phone;
    let title = match kind {
        "image" => t!("Thêm ảnh"),
        "shapes" => t!("Thư viện hình"),
        "task" => t!("Đặt task lên board"),
        _ => t!("Task trên board"),
    };
    let foot = match (kind, phone) {
        ("image", true) => t!("Chạm để đặt lên board, file trên máy vẫn ở chỗ cũ"),
        ("image", false) => t!("Bấm hoặc kéo lên board, file trên máy vẫn ở chỗ cũ"),
        ("shapes", true) => t!("Chạm để đặt hình lên board"),
        ("shapes", false) => t!("Bấm hoặc kéo hình lên board"),
        ("task", true) => t!("Chạm để đặt task lên board"),
        ("task", false) => t!("Gõ tên rồi Enter để tạo task mới, hoặc bấm một task có sẵn"),
        _ => "",
    };
    // Bàn phím điện thoại đang lên, hoặc đang mở bảng chọn, thì bỏ dòng dưới cùng cho rộng.
    let link = calc(move || {
        let tight = phone && (b.pop.get() != TaskPop::Shut || b.size.with(|s| s.tall - s.h > 120.0));
        if kind == "detail" && !tight { t!("Mở trong Tasks") } else { "" }.to_owned()
    });
    let visit = move |_: ev::MouseEvent| {
        if let Some(id) = untrack(|| detail_task(b)) {
            b.app.go.set(Some(Go::Task(id)));
        }
    };
    let body = move || match kind {
        "image" => view! { <ImageSide /> }.into_any(),
        "shapes" => view! { <ShapesSide /> }.into_any(),
        "task" => view! { <TaskSide /> }.into_any(),
        _ => view! { <TaskDetail /> }.into_any(),
    };
    // Trên mặt vẽ thì bảng đã có viền quanh, nên vạch bên trái của nó giấu dưới viền đó.
    let look = if phone || is_shelf(kind) { "height: 100%" } else { "height: 100%; margin-left: -2px" };
    view! {
        <SidePanel phone=phone tall=if phone { sheet_height() } else { String::new() } title=title bare=kind == "detail" foot=foot link=link on_link=visit on_close=move |_| b.close_side() {..} style=look>
            {body()}
        </SidePanel>
    }
}

fn say_none(text: Signal<String>, pad: &'static str) -> impl IntoView {
    view! {
        <Show when=yes!(text)>
            <div style=format!("padding: {pad}; color: var(--ink-3)")>{txt!(text)}</div>
        </Show>
    }
}

// ---- Ảnh

/// Project nào có thư mục trên máy này thì có một ngăn ảnh.
fn line_up(b: Bench) {
    let linked: Vec<(Id, String)> = b.app.paths.with(|paths| b.app.with(|d| d.live_projects().into_iter().filter(|p| paths.contains_key(&p.id)).map(|p| (p.id.clone(), p.name.clone())).collect()));
    let next = b.shelves.with_untracked(|old| {
        let had = |id: &Id| old.iter().find(|s| s.id == *id).cloned();
        linked.into_iter().map(|(id, name)| Shelf { name, ..had(&id).unwrap_or(Shelf { id, ..Shelf::default() }) }).collect::<Vec<_>>()
    });
    if b.shelves.with_untracked(|old| *old != next) {
        b.shelves.set(next);
    }
}

/// Đọc các ngăn này nếu chưa đọc, hoặc nếu thư mục vừa đổi.
fn fill(b: Bench, ids: Vec<Id>) {
    for id in ids {
        let rev = b.app.folder_rev.with(|r| r.get(&id).copied().unwrap_or(0));
        let known = b.shelves.with_untracked(|s| s.iter().find(|s| s.id == id).is_none_or(|s| s.rev == Some(rev)));
        if known {
            continue;
        }
        let put = move |id: &Id, f: &dyn Fn(&mut Shelf)| b.shelves.update(|all| all.iter_mut().filter(|s| s.id == *id).for_each(f));
        put(&id, &|s| {
            s.rev = Some(rev);
            if s.shots.is_empty() {
                s.note = t!("Đang đọc thư mục…").into();
            }
        });
        spawn_local(async move {
            let (shots, note) = match api::tree(&id).await {
                Ok(tree) => (tree.files.iter().filter(|f| f.kind == FileKind::Image).map(|f| shot(&id, &f.path, &f.name, f.size)).collect::<Vec<_>>(), String::new()),
                Err(e) => (vec![], e.0),
            };
            put(&id, &|s| (s.shots, s.note) = (shots.clone(), note.clone()));
        });
    }
}

fn shot(project: &str, path: &str, name: &str, size: Option<(u32, u32)>) -> Shot {
    let title = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let ratio = size.filter(|(w, _)| *w > 0).map_or(0.75, |(w, h)| h as f64 / w as f64);
    Shot { title: title.to_owned(), art: format!("file:{project}/{path}"), ratio: ratio.clamp(0.3, 3.0) }
}

/// Bản ghi của một ảnh lấy từ bảng này.
fn picture(art: &str) -> BoardItem {
    match art.strip_prefix("file:").and_then(|f| f.split_once('/')) {
        Some((project, path)) => BoardItem { file: Some((project.into(), path.into())), ..BoardItem::default() },
        None => BoardItem { look: art.into(), ..BoardItem::default() },
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Found {
    shot: Shot,
    /// Tên Project, chỉ hiện khi đang tìm trong mọi Project.
    note: String,
    on: bool,
}

/// Chia ảnh vào hai cột, ảnh kế tiếp luôn vào cột đang ngắn hơn.
fn columns(all: Vec<Found>) -> [Vec<Found>; 2] {
    let (mut cols, mut tall) = ([vec![], vec![]], [0.0, 0.0]);
    for f in all {
        let i = usize::from(tall[1] < tall[0]);
        tall[i] += f.shot.ratio * 181.0 + if f.note.is_empty() { 50.0 } else { 68.0 };
        cols[i].push(f);
    }
    cols
}

#[component]
fn ImageSide() -> impl IntoView {
    let b = Bench::here();
    let q = calc(move || b.side_q.with(|q| fold(q.trim())));
    Effect::new(move |_| line_up(b));
    // Ngăn đang xem: ngăn vừa bấm, ngăn của Project gắn với board, ngăn trùng tên board, rồi tới ngăn đầu.
    let now = Memo::new(move |_| {
        let (chosen, board) = (b.side_project.get(), b.now.get().unwrap_or_default());
        b.shelves.with(|all| {
            let by = |f: &dyn Fn(&Shelf) -> bool| all.iter().find(|s| f(s)).map(|s| s.id.clone());
            by(&|s| s.id == chosen).or_else(|| by(&|s| Some(&s.id) == board.project.as_ref())).or_else(|| by(&|s| s.name == board.name)).or_else(|| by(&|_| true)).unwrap_or_default()
        })
    });
    let ids = Memo::new(move |_| b.shelves.with(|all| all.iter().map(|s| s.id.clone()).collect::<Vec<_>>()));
    Effect::new(move |_| fill(b, if q.get().is_empty() { vec![now.get()] } else { ids.get() }));

    let slot = Memo::new(move |_| b.slot().is_some());
    let used = Memo::new(move |_| b.all().iter().filter(|t| t.kind == ItemKind::Image).map(|t| t.art()).collect::<Vec<_>>());
    let found = Memo::new(move |_| {
        let (q, now) = (q.get(), now.get());
        used.with(|used| {
            b.shelves.with(|all| {
                let rows = all.iter().filter(|s| !q.is_empty() || s.id == now).flat_map(|s| s.shots.iter().map(move |x| (s, x)));
                rows.filter(|(_, x)| q.is_empty() || fold(&x.title).contains(&q))
                    .map(|(s, x)| Found { shot: x.clone(), note: if q.is_empty() { String::new() } else { s.name.clone() }, on: used.contains(&x.art) })
                    .collect::<Vec<_>>()
            })
        })
    });
    let cols = Memo::new(move |_| columns(found.with(|f| f.iter().take(MOST).cloned().collect())));
    let none = calc(move || {
        let now = now.get();
        let (many, raw) = (found.with(Vec::len), b.side_q.with(|q| q.trim().to_owned()));
        let note = b.shelves.with(|all| all.iter().find(|s| s.id == now).map(|s| s.note.clone()));
        match note {
            _ if many > MOST => t!("Đang hiện {MOST} ảnh mới nhất trong {many} ảnh. Gõ tên để tìm ảnh khác", MOST, many),
            _ if many > 0 => String::new(),
            None => t!("Chưa có project nào gắn với thư mục trên máy này. Gắn thư mục ở Profile thì ảnh của nó hiện ở đây").into(),
            Some(_) if !raw.is_empty() => t!("Không thấy ảnh nào tên “{raw}”", raw),
            Some(note) if !note.is_empty() => note,
            Some(_) => t!("Thư mục này chưa có ảnh nào").into(),
        }
    });
    let flow = if b.phone { "gap: 6px; overflow-x: auto; scrollbar-width: none; margin: 0 -16px; padding: 0 16px" } else { "flex-wrap: wrap; gap: 8px 6px" };
    let on_files = move |files: Vec<web_sys::File>| b.take_files(files, |b, pics| b.pictures(pics));
    view! {
        <Show when=yes!(slot)>
            <div role="status" data-hue="mint" style="padding: 11px 14px; border-radius: 14px; background: var(--halo); display: flex; align-items: center; gap: 10px; color: var(--tink); font-size: 15px; line-height: 1.35; font-weight: 800">
                <Icon icon="image" size=22.0 stroke="var(--tink)" />
                {t!("Ảnh bạn chọn sẽ vào ô trống đang chọn")}
            </div>
        </Show>
        <PhotoDrop phone=b.touch on_files=on_files />
        <h3 style="margin: 6px 0 -4px; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.2">{t!("Từ project trong Profile")}</h3>
        <SearchField hint=t!("Tìm ảnh trong mọi project") value=b.side_q on_text=move |q: String| b.side_q.set(q) />
        <div role="group" data-picks aria-label=t!("Chọn project") style=format!("display: flex; {flow}")>
            <Each list=ids key=|_, id| id.clone() let:id>
                <div style="flex: none; max-width: 100%">
                    <Chip label=calc(move || b.shelves.with(|all| all.iter().find(|s| s.id == id.get()).map(|s| s.name.clone()).unwrap_or_default())) icon="" hue="grape" on=calc(move || q.get().is_empty() && now.get() == id.get()) on_press=move |_| {
                        b.side_q.set(String::new());
                        b.side_project.set(id.get_untracked());
                    } />
                </div>
            </Each>
        </div>
        {say_none(none, "6px 2px")}
        <div style="display: flex; align-items: flex-start; gap: 12px">
            {[0, 1].map(|i| view! {
                <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 12px">
                    <Each list=calc(move || cols.with(|c| c[i].clone())) key=|_, f| f.shot.art.clone() let:f>
                        {pick_view(b, f)}
                    </Each>
                </div>
            }).collect_view()}
        </div>
    }
}

fn pick_view(b: Bench, f: Signal<Found>) -> impl IntoView {
    let art = move || f.with_untracked(|f| f.shot.art.clone());
    view! {
        <div data-pick=move || f.with(|f| f.shot.title.clone()) draggable=can_drag(b) on:dragstart=move |e| carry(b, &e, picture(&art())) on:dragend=move |_| b.dragged.set_value(None)>
            <PicPick title=sig!(f.shot.title) art=sig!(f.shot.art) note=sig!(f.note) on=sig!(f.on) on_press=move |_| b.pictures(vec![picture(&art())]) />
        </div>
    }
}

/// Bắt đầu kéo một món từ bảng ra mặt vẽ.
fn carry(b: Bench, e: &ev::DragEvent, item: BoardItem) {
    b.dragged.set_value(Some(item));
    if let Some(data) = e.data_transfer() {
        data.set_effect_allowed("copy");
        let _ = data.set_data("text/plain", "");
    }
}

/// Điện thoại: cuộn hàng chip tới Project đang xem.
pub fn see_chip(b: Bench) {
    let Some(chip) = b.find_in("[data-picks] [aria-pressed=\"true\"]") else { return };
    if let Some(row) = chip.closest("[role=group]").ok().flatten() {
        let by = chip.get_bounding_client_rect().left() - row.get_bounding_client_rect().left();
        row.set_scroll_left(row.scroll_left() + by as i32 - 40);
    }
}

// ---- Thư viện hình

/// Những ngăn còn hình khớp với chữ đang tìm. Tên ngăn cũng tính, để gõ "sơ đồ" thì ra cả ngăn đó.
fn shelves(q: &str) -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let fits = |name: &'static str| fold(t!(name)).contains(q);
    let pick = |(shelf, rows): &(&'static str, &'static [(&'static str, &'static str)])| {
        let all = fits(shelf);
        (*shelf, rows.iter().copied().filter(|(_, name)| all || fits(name)).collect::<Vec<_>>())
    };
    shape::LIBRARY.iter().map(pick).filter(|(_, rows)| !rows.is_empty()).collect()
}

#[component]
fn ShapesSide() -> impl IntoView {
    let b = Bench::here();
    let q = calc(move || b.side_q.with(|q| q.trim().to_owned()));
    let found = Memo::new(move |_| shelves(&fold(&q.get())));
    let none = calc(move || if found.with(Vec::is_empty) { t!("Không có hình nào tên “{}”", q.get()) } else { String::new() });
    let tile = move |(look, name): (&'static str, &'static str)| {
        let on = calc(move || b.options.with(|o| o.shape.look == look));
        let skin = move || if on.get() { "background: var(--sky); border-color: #4cc3ff" } else { "background: var(--paper); border-color: var(--line-2)" };
        let grab = move |e: ev::DragEvent| carry(b, &e, BoardItem { kind: ItemKind::Shape, look: look.into(), ..BoardItem::default() });
        view! {
            <button type="button" data-pick=look draggable=can_drag(b) aria-pressed=at!(on) on:click=move |_| b.add_shape(look, None) on:dragstart=grab on:dragend=move |_| b.dragged.set_value(None)
                style=move || format!("min-width: 0; min-height: 92px; padding: 10px 4px 8px; box-sizing: border-box; border: 2px solid; border-bottom-width: 4px; border-radius: 16px; {}; display: flex; flex-direction: column; align-items: center; justify-content: space-between; gap: 6px; color: var(--ink-2); font: inherit; font-size: 13px; font-weight: 800; line-height: 1.2; text-align: center; overflow-wrap: anywhere; cursor: pointer", skin())>
                <ShapeArt look=look />
                <span>{t!(name)}</span>
            </button>
        }
    };
    let shelf = move |(name, rows): (&'static str, Vec<(&'static str, &'static str)>)| {
        view! {
            <section aria-label=t!(name)>
                <h3 style="margin: 4px 0 8px; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.2">{t!(name)}</h3>
                <div style="display: grid; grid-template-columns: repeat(auto-fill, minmax(88px, 1fr)); gap: 8px">
                    {rows.into_iter().map(tile).collect_view()}
                </div>
            </section>
        }
    };
    view! {
        <SearchField hint=t!("Tìm hình") value=b.side_q on_text=move |q: String| b.side_q.set(q) />
        {say_none(none, "6px 2px")}
        {move || found.get().into_iter().map(shelf).collect_view()}
    }
}

// ---- Task

#[derive(Clone, Debug, PartialEq)]
struct Group {
    id: Id,
    title: String,
    icon: String,
    hue: &'static str,
    rows: Vec<TaskRow>,
}

#[derive(Clone, Debug, PartialEq)]
struct TaskRow {
    id: Id,
    title: String,
    priority: &'static str,
    date: String,
}

/// Priority cao trước, rồi tới việc có ngày gần hơn, rồi tới giờ.
fn nearer(a: &Task, b: &Task) -> Ordering {
    let day = |t: &Task| t.plan.map_or(Day::MAX, |p| p.start);
    b.priority.cmp(&a.priority).then(day(a).cmp(&day(b))).then_with(|| blitz_core::today::by_priority(a, b))
}

fn groups(d: &Data, today: Day, q: &str) -> Vec<Group> {
    let folders = std::iter::once(None).chain(d.live_folders().into_iter().map(|f| Some(f.id.as_str())));
    let fits = |t: &&Task| !t.title.trim().is_empty() && (q.is_empty() || fold(&t.title).contains(q));
    let open: Vec<&Task> = d.open_tasks().filter(fits).collect();
    folders
        .map(|id| {
            let (icon, hue) = d.folder_look(id);
            let mut list: Vec<&Task> = open.iter().copied().filter(|t| d.folder_of(t) == id).collect();
            list.sort_by(|a, b| nearer(a, b));
            let row = |t: &Task| TaskRow { id: t.id.clone(), title: t.title.clone(), priority: t.priority.as_str(), date: fmt::when(t, today) };
            Group { id: id.unwrap_or_default().to_owned(), title: d.folder_name(id), icon: icon.into(), hue: hue.as_str(), rows: list.into_iter().map(row).collect() }
        })
        .filter(|g| !g.rows.is_empty())
        .collect()
}

#[component]
fn TaskSide() -> impl IntoView {
    let b = Bench::here();
    let raw = calc(move || b.side_q.with(|q| q.trim().to_owned()));
    let all = b.app.memo(move |d, clock| groups(d, clock.today(), &fold(&raw.get())));
    let named = calc(move || !raw.with(String::is_empty));
    let none = calc(move || if named.get() && all.with(Vec::is_empty) { t!("Không thấy task nào tên “{}”", raw.get()) } else { String::new() });
    // Một ô cho cả hai việc: gõ tên để tạo Task mới, và chữ đó cũng lọc các Task có sẵn ở dưới.
    let add_label = calc(move || t!("Tạo task “{}” trong {}", raw.get(), b.dest()));
    let make = move || {
        let title = raw.get_untracked();
        if !title.is_empty() {
            b.side_q.set(String::new());
            b.new_task(&title);
        }
    };
    let key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() && e.key_code() != 229 {
            e.prevent_default();
            make();
        }
    };
    let input = NodeRef::<html::Input>::new();
    // Trên điện thoại thì bàn phím sẽ che mất danh sách, nên đợi người dùng chạm vào ô.
    if !b.phone {
        focus_when_shown(input);
    }
    // Task nào đã nằm trên board, và nằm ở món nào.
    let placed = Memo::new(move |_| b.all().iter().filter_map(|t| t.task.as_ref().map(|k| (k.id.clone(), t.id.clone()))).collect::<Vec<_>>());
    view! {
        <SearchField hint=t!("Tên task mới, hoặc tìm task có sẵn") value=b.side_q input_ref=input on_text=move |q: String| b.side_q.set(q) on_key=key />
        <Show when=yes!(named)>
            <AddButton label=add_label on_press=move |_| make() />
        </Show>
        {say_none(none, "0 2px")}
        <Each list=all key=|_, g| g.id.clone() let:g>
            {group_view(b, g, placed)}
        </Each>
    }
}

fn group_view(b: Bench, g: Signal<Group>, placed: Memo<Vec<(Id, Id)>>) -> impl IntoView {
    let open = calc(move || !b.side_q.with(|q| q.trim().is_empty()) || !b.side_shut.with(|s| g.with(|g| s.contains(&g.id))));
    let fold = move |_| {
        b.side_shut.update(|s| {
            let id = g.with_untracked(|g| g.id.clone());
            if !s.remove(&id) {
                s.insert(id);
            }
        })
    };
    view! {
        <section aria-label=move || g.with(|g| g.title.clone()) style="margin: 0 0 -4px">
            <DockItem title=sig!(g.title) icon=sig!(g.icon) hue=sig!(g.hue) count=calc(move || g.with(|g| g.rows.len().to_string())) chevron=calc(move || if open.get() { "open" } else { "closed" }) on_press=fold />
            <Show when=yes!(open)>
                <div style="padding-top: 6px; display: flex; flex-direction: column; gap: 8px">
                    <Each list=sig!(g.rows) key=|_, t| t.id.clone() let:t>
                        {task_view(b, t, placed)}
                    </Each>
                </div>
            </Show>
        </section>
    }
}

fn task_view(b: Bench, t: Signal<TaskRow>, placed: Memo<Vec<(Id, Id)>>) -> impl IntoView {
    let id = move || t.with_untracked(|t| t.id.clone());
    let at = Memo::new(move |_| t.with(|t| placed.with(|p| p.iter().find(|(task, _)| *task == t.id).map(|(_, item)| item.clone()))));
    let on = calc(move || at.with(Option::is_some));
    let here = calc(move || at.get().is_some_and(|id| b.sel().is_some_and(|sel| sel == id)));
    let free = move || if on.get() { "false" } else { can_drag(b) };
    let grab = move |e: ev::DragEvent| carry(b, &e, BoardItem { task: Some(id()), ..BoardItem::default() });
    view! {
        <div data-pick=move || t.with(|t| t.title.clone()) draggable=free on:dragstart=grab on:dragend=move |_| b.dragged.set_value(None)>
            <TaskPick title=sig!(t.title) priority=sig!(t.priority) date=sig!(t.date) on=on selected=here on_press=move |_| b.place_task(&id(), None) />
        </div>
    }
}

/// Chừa cho thông báo trên điện thoại: ngay trên khay, và trên thanh đang mở nếu có.
pub fn toast_up(b: Bench) -> f64 {
    if b.nav.get() || !b.write.with(String::is_empty) {
        return 20.0;
    }
    if b.side.with(Option::is_some) {
        return 24.0;
    }
    let bar = !b.picked.with(Vec::is_empty) || b.tool.get().has_options();
    TRAY + 64.0 + if b.naming.with(Option::is_some) { -52.0 } else if bar { 118.0 } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::{Plan, Priority};

    #[test]
    fn pictures_go_to_the_shorter_column() {
        let f = |title: &str, ratio: f64| Found { shot: Shot { title: title.into(), art: title.into(), ratio }, note: String::new(), on: false };
        let [a, b] = columns(vec![f("cao", 1.0), f("thấp", 0.5), f("vừa", 0.5), f("cuối", 0.5)]);
        let names = |l: Vec<Found>| l.into_iter().map(|f| f.shot.title).collect::<Vec<_>>();
        assert_eq!((names(a), names(b)), (vec!["cao".into(), "cuối".into()], vec!["thấp".into(), "vừa".into()]) as (Vec<String>, Vec<String>));
    }

    #[test]
    fn an_open_card_grows_from_its_corner_and_stays_inside() {
        let seat = |x: f64, y: f64, view| unfold(Spot { x, y }, (440.0, 680.0), view);
        let r = |x: f64, y: f64, w: f64, h: f64| Rect { x, y, w, h };
        assert_eq!(seat(100.0, 50.0, (1092.0, 838.0)), r(100.0, 50.0, 440.0, 680.0));
        // Thẻ sát góc dưới phải, hoặc đã bị kéo ra ngoài: bảng lùi vào cho vừa.
        assert_eq!(seat(1000.0, 800.0, (1092.0, 838.0)), r(640.0, 146.0, 440.0, 680.0));
        assert_eq!(seat(-900.0, -900.0, (1092.0, 838.0)), r(12.0, 12.0, 440.0, 680.0));
        assert_eq!(seat(100.0, 50.0, (400.0, 500.0)), r(12.0, 12.0, 376.0, 476.0));
    }

    #[test]
    fn tasks_are_listed_by_priority_then_day() {
        let mut d = Data::default();
        let on = |day: u32| Day::from_ymd_opt(2026, 12, day).unwrap();
        let task = |id: &str, priority, day: Option<u32>| Task { id: id.into(), created: Some(1), title: id.into(), priority, plan: day.map(|n| Plan::on(on(n))), ..Task::default() };
        for t in [task("thấp", Priority::Low, Some(1)), task("sau", Priority::High, Some(9)), task("chưa có ngày", Priority::High, None), task("trước", Priority::High, Some(2))] {
            d.put(t.into());
        }
        let list = groups(&d, on(1), "");
        assert_eq!(list[0].rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(), ["trước", "sau", "chưa có ngày", "thấp"]);
        assert!(groups(&d, on(1), "khong co").is_empty());
        assert_eq!(groups(&d, on(1), "thap")[0].rows.len(), 1);
    }

    #[test]
    fn shapes_are_found_by_name_or_by_shelf() {
        assert_eq!(shelves("").len(), shape::LIBRARY.len());
        let (shelf, rows) = &shape::LIBRARY[0];
        assert_eq!(shelves(&fold(rows[1].1))[0].1.iter().filter(|r| r.0 == rows[1].0).count(), 1);
        assert_eq!(shelves(&fold(shelf))[0].1.len(), rows.len());
        assert!(shelves("khong co hinh nay").is_empty());
    }

    #[test]
    fn a_file_keeps_its_whole_path() {
        let s = shot("p1", "ảnh/quán/góc.jpg", "góc.jpg", Some((400, 300)));
        assert_eq!((s.title.as_str(), s.ratio), ("góc", 0.75));
        assert_eq!(picture(&s.art).file, Some(("p1".into(), "ảnh/quán/góc.jpg".into())));
        assert_eq!(picture("sea").look, "sea");
    }
}
