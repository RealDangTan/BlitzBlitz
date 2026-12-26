//! Các file của một Project: lưới Pinterest hoặc danh sách, và lời nói khi chưa có gì để xem.
use super::menus::Anchor;
use super::project::ProjectHead;
use crate::prelude::*;
use blitz_core::fmt;
use kit::sort::{far, point};
use std::sync::Arc;

/// Chuột đi quá chừng này mới tính là kéo, để cú bấm run tay vẫn là bấm.
const START: f64 = 6.0;

/// Một thẻ trong lưới.
#[derive(Clone, PartialEq)]
struct Card {
    key: String,
    what: What,
    title: String,
    kind: String,
    /// "Mở bằng Figma", khi app không tự xem được.
    outside: String,
    look: Look,
    // Của thẻ Project và thẻ thư mục.
    hue: &'static str,
    icon: String,
    note: String,
    cover: Vec<Look>,
    fresh: bool,
    playing: bool,
    high: f64,
}

#[derive(Clone, PartialEq)]
enum What {
    File(Arc<Item>),
    Place(Place),
}

/// Vì sao chỗ này chưa có file nào để xem.
#[derive(Clone, PartialEq)]
enum Bare {
    No,
    Empty,
    /// Câu lỗi phần nền trả về, như lúc ổ rời chưa cắm.
    Failed(String),
    /// Project này có thư mục ở máy khác.
    Unlinked,
}

fn sizes(s: State) -> (usize, f64, f64) {
    let w = s.w.get();
    if s.phone {
        return (2, (w - 36.0) / 2.0, 12.0);
    }
    let n = ((w - 44.0 + 18.0) / 250.0).floor().clamp(1.0, 5.0);
    (n as usize, (w - 44.0 - 18.0 * (n - 1.0)) / n, 18.0)
}

/// Chiều cao một thẻ, đoán trước để chia cột.
fn high_of(s: State, i: &Item, look: &Look, w: f64) -> f64 {
    let ratio = i.size.filter(|z| z.0 > 0).map(|z| z.1 as f64 / z.0 as f64);
    let body = match ratio {
        Some(r) if !look.art.is_empty() => w * r,
        Some(r) if !look.src.is_empty() => (w * r).min(420.0),
        _ if !look.src.is_empty() || !look.art.is_empty() => w,
        _ if look.sound => 86.0,
        _ if look.page => 128.0,
        _ if !look.md.is_empty() => note_height(&look.md, w),
        _ => 118.0,
    };
    let len = (i.title.encode_utf16().count() + i.ext.len()) as f64;
    body + if s.phone && len * 8.4 > w - 46.0 { 74.0 } else { 50.0 }
}

fn cards(s: State, w: f64) -> Vec<Card> {
    let place = s.place.get();
    let paths = s.app.paths.get();
    let folder = |key: String, to: Place, title: String, hue: &'static str, icon: String, note: String| Card {
        key,
        cover: s.cover_of(&to),
        what: What::Place(to),
        title,
        kind: String::new(),
        outside: String::new(),
        look: Look::default(),
        hue,
        icon,
        note,
        fresh: false,
        playing: false,
        high: 190.0,
    };
    let nooks = s.app.with(|d| s.trees.with(|t| nooks(d, &paths, t.get(&place.project).and_then(Shelf::tree), &place)));
    let mut all: Vec<Card> = nooks
        .into_iter()
        .map(|(to, name)| {
            let note = if to.sub.is_empty() {
                s.count_note(&to.project)
            } else {
                let n = with_tree(s, &to.project, |t| count_in(t, &to.sub)).unwrap_or_default();
                t!("{n} file", n)
            };
            let (icon, hue) = s.app.with(|d| dress_of(d, &to));
            folder(format!("dir {}", to.key()), to, name, hue.as_str(), icon, note)
        })
        .collect();
    let (fresh, play) = (s.fresh.get(), s.play.get());
    let items: Vec<Item> = s.items(&place).into_iter().take(s.shown.get()).collect();
    s.read_notes(items.iter());
    all.extend(items.into_iter().map(|i| {
        let look = s.look(&i);
        let app = app_of(&i.ext, s.touch);
        Card {
            key: i.key.clone(),
            title: i.title.clone(),
            kind: i.ext.clone(),
            outside: if i.in_app() { String::new() } else { t!("Mở bằng {app}", app) },
            high: high_of(s, &i, &look, w),
            look,
            hue: "",
            icon: String::new(),
            note: String::new(),
            cover: vec![],
            fresh: fresh.contains(&i.key),
            playing: play.as_ref() == Some(&i.key),
            what: What::File(Arc::new(i)),
        }
    }));
    all
}

fn why_bare(s: State) -> Bare {
    let place = s.place.get();
    if s.trees.with(|t| matches!(t.get(&place.project), Some(Shelf::Loading))) {
        return Bare::No;
    }
    if let Some(why) = s.trees.with(|t| match t.get(&place.project) {
        Some(Shelf::Failed(why)) => Some(why.clone()),
        _ => None,
    }) {
        return Bare::Failed(why);
    }
    let paths = s.app.paths.get();
    if !s.items(&place).is_empty() || s.app.with(|d| !kids_of(d, &paths, &place.project).is_empty()) {
        return Bare::No;
    }
    if with_tree(s, &place.project, |t| !dirs_in(t, &place.sub, &[]).is_empty()) == Some(true) {
        return Bare::No;
    }
    if !paths.contains_key(&place.project) && !s.touch { Bare::Unlinked } else { Bare::Empty }
}

#[component]
pub fn FileGrid() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let (room, pad, gap) = match (phone, s.touch) {
        (true, _) => ("56px 0 0", "12px 12px 24px", 12),
        // Chừa chỗ cho nút chép file ở góc dưới.
        (_, true) => ("0", "22px 22px 96px", 18),
        _ => ("0", "22px", 18),
    };
    let label = calc(move || s.project(&s.place.with(|p| p.project.clone())).map_or(t!("Chưa có project").to_owned(), |p| t!("File trong {}", p.name)));
    let all = Memo::new(move |_| cards(s, sizes(s).1));
    let cols = Memo::new(move |_| {
        let (n, _, gap) = sizes(s);
        all.with(|all| {
            let high: Vec<f64> = all.iter().map(|c| c.high).collect();
            columns(&high, n, gap).into_iter().map(|c| c.into_iter().map(|i| all[i].clone()).collect::<Vec<Card>>()).collect::<Vec<_>>()
        })
    });
    let bare = Memo::new(move |_| why_bare(s));
    let is_bare = calc(move || bare.get() != Bare::No);
    let grid = calc(move || !s.as_list.get());
    let list = calc(move || s.as_list.get() && !is_bare.get());
    let more = calc(move || s.items(&s.place.get()).len().saturating_sub(s.shown.get()));
    // Thư mục quá lớn hoặc có chỗ không được phép đọc: nói ra, để không ai tưởng file bị mất.
    let cut = calc(move || {
        with_tree(s, &s.place.with(|p| p.project.clone()), |t| match (&t.cut, t.unread) {
            (Some(why), _) => why.clone(),
            (_, 0) => String::new(),
            (_, n) => t!("Có {n} thư mục máy không cho app đọc", n),
        })
        .unwrap_or_default()
    });
    let more_text = calc(move || t!("Hiện thêm {} file", more.get().min(STEP)));
    view! {
        <section data-scroll aria-label=at!(label) style=format!("position: absolute; inset: {room}; overflow: auto; padding: {pad}; box-sizing: border-box")>
            <ProjectHead />
            <Show when=yes!(grid)>
                <div style=format!("display: flex; align-items: flex-start; gap: {gap}px")>
                    <Each list=cols key=|i, _| i let:c>
                        <div style=format!("flex: 1 1 0; min-width: 0; display: flex; flex-direction: column; gap: {gap}px")>
                            <Each list=c key=|_, x| x.key.clone() let:x>
                                <OneCard x=x all=all />
                            </Each>
                        </div>
                    </Each>
                </div>
            </Show>
            <Show when=yes!(list)>
                <div role="list" style="display: flex; flex-direction: column; gap: 8px">
                    <Each list=all key=|_, x| x.key.clone() let:x>
                        <OneLine x=x />
                    </Each>
                </div>
            </Show>
            <Show when=yes!(more)>
                <div style="padding: 22px 0 6px; display: flex; justify-content: center">
                    <Button label=more_text kind="soft" icon="chevron-down" on_press=move |_| s.shown.update(|n| *n += STEP) />
                </div>
            </Show>
            <Show when=yes!(cut)>
                <div style="padding: 14px 0 4px; text-align: center; color: var(--ink-2); font-size: 15px">{txt!(cut)}</div>
            </Show>
            <Show when=yes!(is_bare)>
                <Nothing why=bare.into() />
            </Show>
        </section>
    }
}

fn press(s: State, x: Signal<Card>) {
    match x.with_untracked(|x| x.what.clone()) {
        What::File(i) => s.open_item(&i),
        What::Place(p) => s.go_into(Area::Files, Some(p)),
    }
}

/// Nhấn giữ thì chạy sau một nhịp, lúc đó thẻ có thể đã bị gỡ khỏi lưới.
fn menu(s: State, x: Signal<Card>, from: Anchor) {
    match x.try_with_untracked(|x| x.what.clone()) {
        Some(What::File(i)) => s.item_menu(&i, from),
        Some(What::Place(p)) if p.sub.is_empty() => s.project_menu(&p.project, from),
        Some(What::Place(p)) => s.dir_menu(p, from),
        None => {}
    }
}

/// Bấm chuột phải. Android nhấn giữ, nên ở đó chỉ chặn menu của máy.
fn right(s: State, x: Signal<Card>, e: ev::MouseEvent) {
    e.prevent_default();
    if !s.touch {
        menu(s, x, Anchor::mouse(&e));
    }
}

/// Khóa của thư mục mà thẻ này vẽ. File thì trống.
fn dir_key(x: &Card) -> String {
    if let What::Place(p) = &x.what { p.key().to_owned() } else { String::new() }
}

/// Chuột kéo thẻ thư mục trong lưới: thả lên thư mục nào thì đứng vào chỗ của thư mục đó. Ngón tay thì đổi chỗ bằng menu,
/// vì nhấn giữ ở đây là mở menu.
fn carry(s: State, x: Signal<Card>, all: Memo<Vec<Card>>, e: &ev::PointerEvent) {
    let What::Place(at) = x.with_untracked(|x| x.what.clone()) else { return };
    if s.touch || e.button() != 0 {
        return;
    }
    let start = point(e);
    let line: Vec<String> = all.with_untracked(|all| all.iter().map(dir_key).filter(|k| !k.is_empty()).collect());
    let moved = {
        let key = at.key().to_owned();
        move |e: ev::PointerEvent| {
            if s.carry.with_untracked(Option::is_none) && far(point(&e), start) < START {
                return;
            }
            let hit = document().element_from_point(e.client_x() as f32, e.client_y() as f32);
            let over = hit.and_then(|el| el.closest("[data-dir]").ok().flatten()).and_then(|el| el.get_attribute("data-dir")).unwrap_or_default();
            let now = Some(Carry { key: key.clone(), over: if over == key { String::new() } else { over } });
            if s.carry.with_untracked(|c| *c != now) {
                s.carry.set(now);
            }
        }
    };
    Drag::start(moved, move |e| {
        let Some(c) = s.carry.get_untracked() else { return };
        s.carry.set(None);
        s.eat_click();
        if let Some(to) = line.iter().position(|k| *k == c.over).filter(|_| e.type_() != "pointercancel") {
            s.seat_at(&at, to);
        }
    });
}

/// Danh sách: nhấn giữ một thư mục rồi kéo lên xuống, như ở dock.
fn sort_line(s: State, x: Signal<Card>, e: &ev::PointerEvent) {
    let What::Place(at) = x.with_untracked(|x| x.what.clone()) else { return };
    sort_in(e, "[role=list]", "[data-dir]", 0, move |to, seat| {
        s.seat_at(&at, to);
        drop(seat);
    });
}

#[component]
fn OneCard(x: Signal<Card>, all: Memo<Vec<Card>>) -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let is_file = x.with_untracked(|x| matches!(x.what, What::File(_)));
    let play = move |_: ev::MouseEvent| {
        if let What::File(i) = x.with_untracked(|x| x.what.clone()) {
            s.play_item(&i);
        }
    };
    let hold = move |e: ev::PointerEvent| s.hold(e, move |at| menu(s, x, at));
    let look: Signal<Look> = sig!(x.look);
    let card = if is_file {
        view! { <FileCard phone=phone title=sig!(x.title) kind=sig!(x.kind) f=look outside=sig!(x.outside) fresh=sig!(x.fresh) playing=sig!(x.playing) on_play=play on_open=move |_| press(s, x) on_menu=move |e| right(s, x, e) /> }.into_any()
    } else {
        view! { <ProjectCard phone=phone title=sig!(x.title) note=sig!(x.note) icon=sig!(x.icon) hue=sig!(x.hue) cover=sig!(x.cover) on_press=move |_| press(s, x) /> }.into_any()
    };
    let context = move |e: ev::MouseEvent| {
        if !is_file {
            right(s, x, e);
        }
    };
    let down = move |e: ev::PointerEvent| {
        carry(s, x, all, &e);
        hold(e);
    };
    let dir = calc(move || x.with(|x| Some(dir_key(x)).filter(|k| !k.is_empty())));
    let look = move || {
        let key = dir.get();
        s.carry.with(|c| match c {
            Some(c) if Some(&c.key) == key.as_ref() => "opacity: .45",
            Some(c) if Some(&c.over) == key.as_ref() => "border-radius: 22px; outline: 3px dashed var(--blue); outline-offset: 2px",
            _ => "",
        })
    };
    view! { <div data-dir=move || dir.get() on:pointerdown=down on:contextmenu=context style=look>{card}</div> }
}

#[component]
fn OneLine(x: Signal<Card>) -> impl IntoView {
    let s = State::here();
    let over = RwSignal::new(false);
    let edge = calc(move || if over.get() || x.with(|x| x.fresh) { "var(--line-2)" } else { "var(--line)" });
    let look: Signal<Look> = sig!(x.look);
    let note = calc(move || x.with(|x| match &x.what {
        What::Place(_) => x.note.clone(),
        What::File(i) if i.bytes == 0 => ago(s.app.clock.get().day_of(i.modified), s.app.clock.get().today()),
        What::File(i) => t!("{}, sửa {}", fmt::bytes(i.bytes), ago(s.app.clock.get().day_of(i.modified), s.app.clock.get().today())),
    }));
    let kind = calc(move || x.with(|x| x.kind.clone()));
    let is_dir = x.with_untracked(|x| matches!(x.what, What::Place(_)));
    // Thư mục thì nhấn giữ là nhấc lên để kéo, thả ngay tại chỗ mới mở menu. File thì nhấn giữ mở menu luôn.
    let down = move |e: ev::PointerEvent| if is_dir { sort_line(s, x, &e) } else { s.hold(e, move |at| menu(s, x, at)) };
    let context = move |e: ev::MouseEvent| if is_dir { menu(s, x, Anchor::mouse(&e)) } else { right(s, x, e) };
    let face = move || {
        if is_dir {
            view! {
                <span data-hue=at!(x.hue) style="width: 100%; height: 100%; background: var(--tint); display: flex; align-items: center; justify-content: center">
                    <Icon icon=sig!(x.icon) size=27.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                </span>
            }.into_any()
        } else {
            view! { <FileThumb f=look mark=26.0 {..} style="height: 100%" /> }.into_any()
        }
    };
    view! {
        <div role="listitem" data-dir=move || x.with(|x| Some(dir_key(x)).filter(|k| !k.is_empty())) on:pointerdown=down on:contextmenu=context>
            <button type="button" on:click=move |_| press(s, x) on:mouseenter=move |_| over.set(true) on:mouseleave=move |_| over.set(false)
                style=css!("width: 100%; min-height: 66px; box-sizing: border-box; padding: 7px 14px 7px 8px; background: var(--paper); border: 2px solid {}; border-bottom-width: 5px; border-radius: 18px; display: flex; align-items: center; gap: 14px; color: var(--ink); font: 800 16px/1.3 Nunito, sans-serif; text-align: left; cursor: pointer", edge)>
                <span style="flex: none; width: 48px; height: 48px; border-radius: 12px; overflow: hidden">
                    {face()}
                </span>
                <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">{txt!(x.title)}</span>
                <span style="flex: none; color: var(--ink-2); font-size: 14px; font-weight: 700">{txt!(note)}</span>
                <Show when=yes!(kind)>
                    <FileTag kind=kind />
                </Show>
            </button>
        </div>
    }
}

/// Chưa có gì để xem: nói vì sao, và làm gì tiếp.
#[component]
fn Nothing(why: Signal<Bare>) -> impl IntoView {
    let s = State::here();
    let title = calc(move || match why.get() {
        Bare::Failed(_) => t!("Chưa mở được thư mục này"),
        Bare::Unlinked => t!("Project này chưa có thư mục trên máy này"),
        _ => t!("Thư mục này đang trống"),
    });
    let text = calc(move || match why.get() {
        Bare::Failed(why) => why,
        Bare::Unlinked => t!("Chọn thư mục để xem file ngay tại chỗ.").into(),
        _ if s.touch => t!("Bấm dấu cộng để chép file vào thư mục.").into(),
        _ => t!("Kéo file vào đây để chép vào thư mục.").into(),
    });
    let retry = calc(move || matches!(why.get(), Bare::Failed(_)));
    let pick = calc(move || !s.touch && matches!(why.get(), Bare::Failed(_) | Bare::Unlinked));
    let buttons = calc(move || retry.get() || pick.get());
    let id = move || s.place.with_untracked(|p| p.project.clone());
    view! {
        <div style="height: 100%; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; text-align: center">
            <Zet size=120.0 mood="idle" />
            <div style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 26px; line-height: 1.2">{txt!(title)}</div>
            <div style="max-width: 560px; color: var(--ink-2); font-size: 16px; overflow-wrap: anywhere">
                <span>{txt!(text)}</span>
            </div>
            <Show when=yes!(buttons)>
                <div style="margin-top: 8px; display: flex; flex-wrap: wrap; justify-content: center; gap: 10px">
                    <Show when=yes!(retry)>
                        <Button label=t!("Thử lại") icon="refresh-cw" on_press=move |_| s.read_again(&id()) />
                    </Show>
                    <Show when=yes!(pick)>
                        <Button label=t!("Chọn thư mục") icon="folder" kind="soft" on_press=move |_| s.edit_project(&id()) />
                    </Show>
                </div>
            </Show>
        </div>
    }
}
