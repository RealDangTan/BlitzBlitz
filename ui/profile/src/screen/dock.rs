//! Dock: tên và Avatar, Main, rồi các Project.
use super::menus::Anchor;
use crate::prelude::*;
use blitz_core::{Project, or_folder};
use std::sync::Arc;

/// Một dòng dưới tên Project: board, Project con, thư mục con, hay file người dùng đã ghim. File khác thì xem trong lưới.
#[derive(Clone, PartialEq)]
struct Row {
    key: String,
    title: String,
    ext: String,
    icon: String,
    hue: &'static str,
    on: bool,
    to: To,
}

#[derive(Clone, PartialEq)]
enum To {
    Place(Place),
    File(Arc<Item>),
}

#[derive(Clone, PartialEq)]
struct Group {
    id: Id,
    title: String,
    icon: String,
    hue: &'static str,
    rows: Vec<Row>,
    on: bool,
    open: bool,
}

/// Nhấn giữ một Project rồi kéo để xếp lại. Chỉ đổi thứ tự trong app, thư mục trên máy còn nguyên.
fn sort_project(s: State, all: Memo<Vec<Group>>, e: &ev::PointerEvent, id: Id) {
    let (title, ids) = all.with_untracked(|all| (all.iter().find(|g| g.id == id).map(|g| g.title.clone()).unwrap_or_default(), all.iter().map(|g| g.id.clone()).collect::<Vec<_>>()));
    sort_in(e, "[data-groups]", "[data-group]", 0, move |to, seat| {
        s.app.send_undoable(Action::Arrange { kind: Kind::Project, ids: moved_to(ids, &id, to) }, move |_| {
            drop(seat);
            t!("Đã dời “{}”", title)
        });
    });
}

/// Như [`sort_project`], cho một dòng nằm trong Project.
fn sort_row(s: State, g: Signal<Group>, e: &ev::PointerEvent, key: String) {
    let (title, rows, project) = g.with_untracked(|g| {
        let title = g.rows.iter().find(|r| r.key == key).map(|r| r.title.clone()).unwrap_or_default();
        let rows: Vec<String> = g.rows.iter().map(|r| r.key.clone()).collect();
        (title, rows, g.id.clone())
    });
    sort_in(e, "[data-group]", "[data-row]", 0, move |to, seat| {
        let Some(p) = s.app.peek(|d| d.projects.get(&project).cloned()) else { return };
        s.app.send_undoable(Action::Save(vec![Project { rows: woven(&p.rows, moved_to(rows, &key, to)), ..p }.into()]), move |_| {
            drop(seat);
            t!("Đã dời “{}”", title)
        });
    });
}

/// Icon đã nói đây là board, nên chỉ file mới ghi thêm đuôi.
fn item_row(i: Item, on: bool) -> Row {
    let ext = if matches!(i.from, Source::Board(_)) { String::new() } else { i.ext.clone() };
    Row { key: format!("file {}", i.key), title: i.title.clone(), ext, icon: kind_icon(&i.ext).to_owned(), hue: kind_hue(&i.ext), on, to: To::File(Arc::new(i)) }
}

fn groups(s: State) -> Vec<Group> {
    let paths = s.app.paths.get();
    let (place, file) = (s.place.get(), s.file.get());
    let at_files = s.view.get() == Area::Files && s.adding.with(Option::is_none);
    s.app.with(|d| top_projects(d, &paths)).into_iter().map(|p| {
        let here = at_files && place.project == p.id;
        let (kids, sheets) = s.app.with(|d| (kids_of(d, &paths, &p.id), boards(d, &p.id)));
        let pins = s.trees.with(|t| s.app.with(|d| pinned(d, t.get(&p.id).and_then(Shelf::tree), &p.id)));
        // Đang xem một file đã ghim thì dòng của file đó sáng, không phải thư mục chứa nó.
        let seen = |i: &Item| here && file.as_ref() == Some(&i.key);
        let seeing = pins.iter().any(seen);
        let mut rows: Vec<Row> = sheets.into_iter().map(|i| item_row(i, false)).collect();
        for (kid, _) in &kids {
            let to = Place::root(kid.id.clone());
            rows.push(Row { key: kid.id.clone(), title: kid.name.clone(), ext: String::new(), icon: kid.icon().to_owned(), hue: kid.hue.as_str(), on: at_files && place.project == kid.id, to: To::Place(to) });
        }
        for dir in with_tree(s, &p.id, |t| dirs_in(t, "", &kids)).unwrap_or_default() {
            let on = here && !seeing && (place.sub == dir.path || inside(&place.sub, &dir.path).is_some());
            let to = Place { project: p.id.clone(), sub: dir.path.clone() };
            let (icon, hue) = s.app.with(|d| dress_of(d, &to));
            rows.push(Row { key: dir.path, title: dir.name, ext: String::new(), icon, hue: hue.as_str(), on, to: To::Place(to) });
        }
        rows.extend(pins.into_iter().map(|i| {
            let on = seen(&i);
            item_row(i, on)
        }));
        // Dòng đã được kéo xếp thì đứng theo thứ tự đó, dòng mới có thì đứng sau.
        rows.sort_by_key(|r| seat(&p.rows, &r.key));
        Group {
            on: here && !rows.iter().any(|r| r.on),
            open: s.opened.with(|o| o.contains(&p.id)) && !rows.is_empty(),
            icon: p.icon().to_owned(),
            hue: p.hue.as_str(),
            id: p.id,
            title: p.name,
            rows,
        }
    }).collect()
}

#[component]
pub fn ProfileDock() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let me = my_face(s.app);
    let name = calc(move || s.my_name());
    let main = calc(move || !matches!(s.view.get(), Area::Files | Area::Shop) && s.adding.with(Option::is_none));
    let shop = calc(move || s.view.get() == Area::Shop && s.adding.with(Option::is_none));
    let all = Memo::new(move |_| groups(s));
    let can_add = calc(move || s.adding.with(Option::is_none));
    // Đang chọn thư mục: cho thấy trước nó sẽ đứng ở đâu trong dock.
    let pending = calc(move || s.adding.with(|a| a.as_ref().is_some_and(|a| !a.pick.is_empty() && a.edit.is_none())));
    let pend_title = calc(move || s.adding.with(|a| a.as_ref().map(|a| a.title.clone()).unwrap_or_default()));
    let pend_icon = calc(move || s.adding.with(|a| or_folder(a.as_ref().map_or("", |a| &a.icon)).to_owned()));
    let pend_hue = calc(move || s.adding.with(|a| a.as_ref().map_or("mint", |a| a.hue.as_str())));
    let pend = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        let Some(el) = pend.get() else { return };
        s.later("pend", 80, move || {
            if let Some(dock) = el.closest("aside").ok().flatten() {
                dock.set_scroll_top(dock.scroll_height());
            }
        });
    });
    view! {
        <Dock label=t!("Thư mục") phone=phone open=s.nav on_close=move |_| s.nav.set(false)>
            <NameCard title=name me=me on_avatar=move |_| s.face.update(|f| *f = !*f) />
            <DockItem title="Main" icon="star" hue="yellow" count="" pinned=true selected=main on_press=move |_| s.go(Area::Main, None) />
            <DockItem title="Shop" icon="store" hue="coral" count="" pinned=true selected=shop on_press=move |_| s.go(Area::Shop, None) />
            <hr style="width: 100%; margin: 0; border: 0; border-top: 2px solid var(--line)" />
            <div data-groups style="display: flex; flex-direction: column; gap: 2px">
                <Each list=all key=|_, g| g.id.clone() let:g>
                    <div data-group on:pointerdown=move |e| sort_project(s, all, &e, g.with_untracked(|g| g.id.clone()))>
                        <OneGroup g=g />
                    </div>
                </Each>
                <Show when=yes!(pending)>
                    <div node_ref=pend aria-label=t!("Project sắp thêm") style="margin-top: 6px; border-radius: 14px; outline: 3px dashed var(--ink-4); outline-offset: -2px">
                        <DockItem title=pend_title icon=pend_icon hue=pend_hue count="" chevron="closed" />
                    </div>
                </Show>
            </div>
            <Show when=yes!(can_add)>
                <AddButton on_press=move |_| s.start_adding() />
            </Show>
        </Dock>
    }
}

#[component]
fn OneGroup(g: Signal<Group>) -> impl IntoView {
    let s = State::here();
    let id = move || g.with_untracked(|g| g.id.clone());
    let press = move |_: ev::MouseEvent| {
        let (id, open) = g.with_untracked(|g| (g.id.clone(), g.open));
        let here = s.view.get_untracked() == Area::Files && s.adding.with_untracked(Option::is_none) && s.place.with_untracked(|p| *p == Place::root(id.clone()));
        if here && s.file.with_untracked(Option::is_none) && !s.phone {
            s.unfold(&id, !open);
        } else {
            s.unfold(&id, true);
            s.go_place(Place::root(id));
        }
    };
    // Nút gập riêng chỉ có trên điện thoại.
    let fold = if s.phone { On::from(move |_: ev::MouseEvent| s.unfold(&id(), !g.with_untracked(|g| g.open))) } else { On::default() };
    let (phone, leaf) = (s.phone, calc(move || g.with(|g| g.rows.is_empty())));
    let menu = move |e: ev::MouseEvent| s.project_menu(&id(), Anchor::event(&e));
    view! {
        <FolderGroup title=sig!(g.title) icon=sig!(g.icon) hue=sig!(g.hue) open=sig!(g.open) leaf=leaf selected=sig!(g.on) on_press=press on_fold=fold on_menu=menu on_more=menu phone=phone>
            <Each list=sig!(g.rows) key=|_, r| r.key.clone() let:r>
                <div data-row on:pointerdown=move |e| sort_row(s, g, &e, r.with_untracked(|r| r.key.clone()))>
                    <FileRow title=sig!(r.title) ext=sig!(r.ext) icon=sig!(r.icon) hue=sig!(r.hue) selected=sig!(r.on) phone=phone
                        on_press=move |_| match r.with_untracked(|r| r.to.clone()) {
                            To::Place(place) => s.go_place(place),
                            To::File(i) => s.open_item(&i),
                        }
                        on_menu=move |e: ev::MouseEvent| match r.with_untracked(|r| r.to.clone()) {
                            To::File(i) => s.item_menu(&i, Anchor::event(&e)),
                            To::Place(p) => s.place_menu(p, Anchor::event(&e)),
                        } />
                </div>
            </Each>
        </FolderGroup>
    }
}
