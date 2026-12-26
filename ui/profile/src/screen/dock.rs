//! Dock: tên và Avatar, Main, rồi các Project.
use super::menus::Anchor;
use crate::prelude::*;
use blitz_core::{Project, or_folder};
use std::sync::Arc;

/// Một dòng dưới tên Project: Project con, thư mục con, hay một file.
#[derive(Clone, PartialEq)]
struct Row {
    key: String,
    title: String,
    ext: String,
    /// Chỉ thư mục có.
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

/// Bao nhiêu file hiện sẵn dưới một Project chưa ghim gì.
const PEEK: usize = 2;
/// Dòng "và 5 file nữa" luôn đứng cuối.
const MORE: &str = "more";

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

/// Như [`sort_project`], cho một dòng nằm trong Project: thư mục con hay file.
fn sort_row(s: State, g: Signal<Group>, e: &ev::PointerEvent, key: String) {
    let (title, rows, project) = g.with_untracked(|g| {
        let title = g.rows.iter().find(|r| r.key == key).map(|r| r.title.clone()).unwrap_or_default();
        let rows: Vec<String> = g.rows.iter().map(|r| r.key.clone()).filter(|k| k != MORE).collect();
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

fn groups(s: State) -> Vec<Group> {
    let paths = s.app.paths.get();
    let (place, file) = (s.place.get(), s.file.get());
    let at_files = s.view.get() == Area::Files && s.adding.with(Option::is_none);
    s.app.with(|d| top_projects(d, &paths)).into_iter().map(|p| {
        let hue = p.hue.as_str();
        let (kids, pins) = s.app.with(|d| {
            let pins: Vec<String> = d.file_marks.values().filter(|m| m.project == p.id && m.pinned).map(|m| m.path.clone()).collect();
            (kids_of(d, &paths, &p.id), pins)
        });
        let root = Place::root(p.id.clone());
        let mut rows: Vec<Row> = vec![];
        for (kid, _) in &kids {
            let to = Place::root(kid.id.clone());
            rows.push(Row { key: kid.id.clone(), title: kid.name.clone(), ext: String::new(), icon: kid.icon().to_owned(), hue: kid.hue.as_str(), on: at_files && place.project == kid.id, to: To::Place(to) });
        }
        for dir in with_tree(s, &p.id, |t| dirs_in(t, "", &kids)).unwrap_or_default() {
            let on = at_files && place.project == p.id && (place.sub == dir.path || inside(&place.sub, &dir.path).is_some());
            let to = Place { project: p.id.clone(), sub: dir.path.clone() };
            let (icon, hue) = s.app.with(|d| dress_of(d, &to));
            rows.push(Row { key: dir.path, title: dir.name, ext: String::new(), icon, hue: hue.as_str(), on, to: To::Place(to) });
        }
        let nested = !rows.is_empty();
        let here = at_files && place == root;
        let items = s.items(&root);
        let mut peek: Vec<Item> = pins.iter().filter_map(|path| items.iter().find(|i| i.path() == Some(path)).cloned()).collect();
        peek.sort_by_key(|i| std::cmp::Reverse(i.modified));
        if peek.is_empty() && !nested {
            peek = items.iter().take(PEEK).cloned().collect();
        }
        let seen = here && peek.iter().any(|i| Some(&i.key) == file.as_ref());
        let left = items.len() - peek.len();
        for i in peek {
            rows.push(Row { key: format!("file {}", i.key), title: i.title.clone(), ext: i.ext.clone(), icon: String::new(), hue, on: here && file.as_ref() == Some(&i.key), to: To::File(Arc::new(i)) });
        }
        if left > 0 && !nested {
            rows.push(Row { key: MORE.into(), title: t!("và {left} file nữa", left), ext: String::new(), icon: String::new(), hue, on: false, to: To::Place(root) });
        }
        // Dòng đã được kéo xếp thì đứng theo thứ tự đó, dòng mới có thì đứng sau.
        rows.sort_by_key(|r| (r.key == MORE, seat(&p.rows, &r.key)));
        let below = rows.iter().any(|r| r.on);
        Group {
            on: (here && !seen) || (at_files && place.project == p.id && !below && !seen),
            open: s.opened.with(|o| o.contains(&p.id)) && !rows.is_empty(),
            icon: p.icon().to_owned(),
            id: p.id,
            title: p.name,
            hue,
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
    let fold = if s.phone { On::from(move |_: ev::MouseEvent| s.unfold(&id(), !g.with_untracked(|g| g.open))) } else { On::default() };
    let (phone, has_rows) = (s.phone, calc(move || g.with(|g| !g.rows.is_empty())));
    let menu = move |e: ev::MouseEvent| s.project_menu(&id(), Anchor::event(&e));
    let group = move |fold: On| {
        view! {
            <FolderGroup title=sig!(g.title) icon=sig!(g.icon) hue=sig!(g.hue) open=sig!(g.open) selected=sig!(g.on) on_press=press on_fold=fold on_menu=menu on_more=menu phone=phone>
                <Each list=sig!(g.rows) key=|_, r| r.key.clone() let:r>
                    <div data-row=move || r.with(|r| (r.key != MORE).then_some("")) on:pointerdown=move |e| sort_row(s, g, &e, r.with_untracked(|r| r.key.clone()))>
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
    };
    // Nút gập riêng chỉ có trên điện thoại, và chỉ khi có gì để gập.
    move || if s.phone && has_rows.get() { group(fold).into_any() } else { group(On::default()).into_any() }
}
