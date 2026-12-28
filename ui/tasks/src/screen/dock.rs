//! Dock bên trái: các nơi để việc, và Archive cùng hai chỗ cất ở đáy.
use super::menus::Anchor;
use super::show::{focus, focus_when_shown};
use crate::prelude::*;
use blitz_core::list::Place;
use blitz_core::{Folder, Status, today};
use leptos::wasm_bindgen::JsCast;

#[derive(Clone, PartialEq)]
struct Row {
    id: Id,
    title: String,
    icon: String,
    hue: &'static str,
    n: String,
}

/// Đếm việc chưa xong ở từng nơi.
#[derive(Clone, Default, PartialEq)]
struct Counts {
    all: usize,
    inbox: usize,
    today: usize,
    someday: usize,
    dropped: usize,
}

#[component]
pub fn TaskDock() -> impl IntoView {
    let s = State::here();
    let app = s.app;
    let phone = s.phone;
    let counts = app.memo(|d, clock| {
        let shelf = |status| d.live_tasks().filter(|t| t.parent.is_none() && t.done_at.is_none() && t.status == status).count();
        let open: Vec<_> = d.open_tasks().filter(|t| t.parent.is_none()).collect();
        Counts {
            all: open.len(),
            inbox: open.iter().filter(|t| d.folder_of(t).is_none()).count(),
            today: today::today(d, clock).count(),
            someday: shelf(Status::Someday),
            dropped: shelf(Status::Dropped),
        }
    });
    let folders = app.memo(|d, _| {
        let count = |id: &str| d.open_tasks().filter(|t| t.parent.is_none() && d.folder_of(t) == Some(id)).count().to_string();
        d.live_folders().iter().map(|f| Row { id: f.id.clone(), title: f.name.clone(), icon: f.icon().into(), hue: f.hue.as_str(), n: count(&f.id) }).collect::<Vec<_>>()
    });
    let at = move |p: Place| calc(move || s.place.with(|now| *now == p) && !s.searching());
    let over = move |key: &'static str| calc(move || s.over.with(|o| o == key));
    let to = move |p: Place| On::from(move |_| s.go(p.clone()));
    let n = move |f: fn(&Counts) -> usize| calc(move || counts.with(f).to_string());
    let has_someday = calc(move || counts.with(|c| c.someday > 0) || s.place.with(|p| *p == Place::Someday));
    let has_dropped = calc(move || counts.with(|c| c.dropped > 0) || s.place.with(|p| *p == Place::Dropped));
    let close = move |_| {
        s.nav.set(false);
        s.form.set(None);
        s.menu.set(None);
    };
    // Điện thoại: chạm vào ô tìm trong ngăn kéo thì sang thanh tìm ở trên.
    if phone {
        Effect::new(move |_| {
            let Some(el) = s.search.get() else { return };
            let begin = leptos::wasm_bindgen::closure::Closure::<dyn Fn()>::new(move || {
                s.nav.set(false);
                s.form.set(None);
                s.find.set(true);
            });
            let _ = el.add_event_listener_with_callback("focus", begin.as_ref().unchecked_ref());
            begin.forget();
        });
    }
    let adding = calc(move || s.form.with(|f| f.as_ref().is_some_and(|f| f.id.is_none())));
    let can_add = calc(move || !adding.get());
    let list = NodeRef::<html::Div>::new();
    let new_folder = move |_| {
        s.form.set(Some(FolderEdit { hue: Hue::Mint, ..FolderEdit::default() }));
        s.see_form();
        s.later("dock", 40, move || {
            if let Some(el) = list.try_get_untracked().flatten() {
                el.set_scroll_top(el.scroll_height());
            }
        });
    };
    let top = "display: flex; flex-direction: column; gap: 8px";
    view! {
        <Dock label=t!("Thư mục task") phone=phone open=s.nav on_close=close>
            <DockHeader title="Tasks" q=s.q on_search=On::from(move |q| s.q.set(q)) keys=calc(move || if s.touch { String::new() } else { app.local.with(|l| l.keys.find.clone()) }) search_ref=s.search />
            <div data-dock-list node_ref=list style="flex: 1; min-height: 0; overflow: auto; margin: -8px -14px 0; padding: 8px 14px 14px; display: flex; flex-direction: column; gap: 14px; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent">
                <div style=top>
                    <div>
                        <DockItem title="All" icon="layers" hue="grape" count=n(|c| c.all) selected=at(Place::All) pinned=true on_press=to(Place::All) />
                    </div>
                    <div data-drop="folder:inbox">
                        <DockItem title="Inbox" icon="inbox" hue="sky" count=n(|c| c.inbox) selected=at(Place::Inbox) pinned=true over=over("folder:inbox") on_press=to(Place::Inbox) />
                    </div>
                    <div data-drop="folder:today">
                        <DockItem title=t!("Hôm nay") icon="sun" hue="yellow" count=n(|c| c.today) selected=at(Place::Today) pinned=true over=over("folder:today") on_press=to(Place::Today) />
                    </div>
                </div>
                <hr style="width: 100%; margin: 2px 0 0; border: 0; border-top: 2px solid var(--line-3)" />
                <div data-folders style="display: flex; flex-direction: column; gap: 2px">
                    <Each list=folders key=|_, f| f.id.clone() let:f>
                        {folder_row(s, f)}
                    </Each>
                </div>
                <Show when=yes!(adding)>
                    <FolderEditor />
                </Show>
                <Show when=yes!(can_add)>
                    <AddButton on_press=new_folder />
                </Show>
            </div>
            <div style="flex: none; margin-top: -14px; padding-top: 14px; border-top: 2px solid var(--line-3)">
                <Show when=yes!(has_someday)>
                    <div style="padding-bottom: 8px">
                        <DockItem title=t!("Để sau") icon="hourglass" hue="sky" count=n(|c| c.someday) selected=at(Place::Someday) pinned=true on_press=to(Place::Someday) />
                    </div>
                </Show>
                <Show when=yes!(has_dropped)>
                    <div style="padding-bottom: 8px">
                        <DockItem title=t!("Thôi") icon="ban" hue="gray" count=n(|c| c.dropped) selected=at(Place::Dropped) pinned=true on_press=to(Place::Dropped) />
                    </div>
                </Show>
                <DockItem title="Archive" icon="archive" hue="mint" count="" selected=at(Place::Archive) pinned=true on_press=to(Place::Archive) />
            </div>
        </Dock>
    }
}

fn folder_row(s: State, f: Signal<Row>) -> impl IntoView {
    let key = calc(move || f.with(|f| format!("folder:{}", f.id)));
    let editing = calc(move || s.form.with(|e| e.as_ref().is_some_and(|e| f.with(|f| e.id.as_ref() == Some(&f.id)))));
    let row = calc(move || !editing.get());
    let over = calc(move || s.over.with(|o| !o.is_empty() && *o == key.get()));
    let on = calc(move || !s.searching() && s.place.with(|p| f.with(|f| p.folder() == Some(&f.id))));
    let menu_open = calc(move || s.menu.with(|m| m.as_ref().is_some_and(|m| f.with(|f| m.folder.as_ref() == Some(&f.id) || m.label == t!("Tùy chọn {}", f.title)))));
    let id = move || f.with_untracked(|f| f.id.clone());
    // Nhấn giữ rồi kéo để xếp lại thư mục. Đang tìm hay đang sửa một thư mục thì thôi.
    let sort = move |e: ev::PointerEvent| {
        if s.q.with_untracked(|q| !q.trim().is_empty()) || s.form.with_untracked(Option::is_some) {
            return;
        }
        let (id, title) = f.with_untracked(|f| (f.id.clone(), f.title.clone()));
        sort_in(&e, "[data-folders]", "[data-drop]", 0, move |to, seat| {
            let ids = s.app.peek(|d| d.live_folders().iter().map(|f| f.id.clone()).collect());
            s.app.send_undoable(Action::Arrange { kind: Kind::Folder, ids: moved_to(ids, &id, to) }, move |_| {
                drop(seat);
                t!("Đã dời “{}”", title)
            });
        });
    };
    view! {
        <div data-drop=at!(key) on:pointerdown=sort>
            <Show when=yes!(row)>
                <DockItem title=sig!(f.title) icon=sig!(f.icon) hue=sig!(f.hue) count=sig!(f.n) selected=on over=over menu_open=menu_open phone=s.phone on_press=move |_| s.go(Place::Folder(id())) on_menu=move |e: ev::MouseEvent| s.folder_menu(&id(), Anchor::mouse(&e)) on_more=move |e: ev::MouseEvent| s.folder_menu(&id(), Anchor::button(&e, !s.phone)) />
            </Show>
            <Show when=yes!(editing)>
                <div style="padding: 4px 0">
                    <FolderEditor />
                </div>
            </Show>
        </div>
    }
}

/// Ô thêm hoặc sửa một Task folder.
#[component]
fn FolderEditor() -> impl IntoView {
    let s = State::here();
    let title = calc(move || s.form.with(|f| f.as_ref().map(|f| f.title.clone()).unwrap_or_default()));
    let hue = calc(move || s.form.with(|f| f.as_ref().map_or("mint", |f| f.hue.as_str())));
    let icon = calc(move || s.form.with(|f| f.as_ref().map_or(Folder::ICON, |f| f.icon()).to_owned()));
    let icons = calc(move || !s.phone && s.form.with(|f| f.as_ref().is_some_and(|f| f.icons)));
    let save = calc(move || if s.form.with(|f| f.as_ref().is_some_and(|f| f.id.is_some())) { t!("Lưu") } else { t!("Thêm") }.to_owned());
    let change = move |f: Box<dyn FnOnce(&mut FolderEdit)>| {
        s.form.update(|now| {
            if let Some(now) = now {
                f(now);
            }
        })
    };
    let input = NodeRef::<html::Input>::new();
    focus_when_shown(input);
    let key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            s.save_form();
        }
    };
    let on_icon = move |_: ev::MouseEvent| {
        if s.phone {
            s.open_icons(None);
            return;
        }
        change(Box::new(|f| f.icons = !f.icons));
        // Bảng icon vừa mở có thể tụt xuống dưới mép dock.
        s.later("form", 40, move || {
            let form = input.try_get_untracked().flatten().and_then(|el| el.closest("[data-drop^=\"folder:\"], [data-dock-list] > div").ok().flatten());
            if let Some(form) = form {
                let how = web_sys::ScrollIntoViewOptions::new();
                how.set_block(web_sys::ScrollLogicalPosition::Nearest);
                form.scroll_into_view_with_scroll_into_view_options(&how);
            }
        });
    };
    let pick = move |i: String| change(Box::new(move |f| f.icon = i));
    let picker = ViewFn::from(move || view! { <IconPick icon=icon hue=hue on_pick=pick /> });
    view! {
        <FolderForm title=title hue=hue save=save input_ref=input icon=icon icons=icons on_icon=on_icon picker=picker
            on_text=move |t: String| change(Box::new(move |f| f.title = t))
            on_key=key
            on_hue=move |h: &'static str| change(Box::new(move |f| f.hue = Hue::parse(h).unwrap_or(f.hue)))
            on_save=move |_| s.save_form()
            on_cancel=move |_| s.form.set(None) />
    }
}

/// Phím “Tìm”: tới ô tìm.
pub fn find(s: State) {
    s.menu.set(None);
    s.pop.set(Pop::Shut);
    if s.draft.with_untracked(|d| d.title.is_empty() && d.note.is_empty()) {
        s.bar.set(false);
        s.deep.set(false);
    }
    if let Some(el) = s.search.get_untracked() {
        focus(&el);
        el.select();
    }
}
