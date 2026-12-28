//! Danh sách thư mục và board: cột bên trái, hoặc ngăn kéo trên điện thoại.

use super::bench::{Bench, all_boards, focus_when_shown, name_of};
use super::boards::{Found, hue_of, listed, moved_text};
use super::state::{Form, Page};
use crate::dom::element;
use crate::prelude::*;
use ::parts::IconPick;
use wasm_bindgen::JsCast;

#[derive(Clone, Debug, PartialEq)]
struct Row {
    id: Id,
    title: String,
    icon: String,
    hue: &'static str,
    open: bool,
    cloud: bool,
    boards: Vec<Found>,
}

#[component]
pub fn BoardDock() -> impl IntoView {
    let b = Bench::here();
    let phone = b.phone;
    let folders = Memo::new(move |_| {
        let (q, by_name) = (b.q.get(), b.by_name.get());
        let finding = !q.trim().is_empty();
        b.folded.with(|folded| {
            b.app.with(|d| {
                let row = |f: &BoardFolder| Row { id: f.id.clone(), title: f.name.clone(), icon: f.icon().to_owned(), hue: hue_of(f), open: finding || !folded.contains(&f.id), cloud: f.cloud, boards: listed(d, Some(&f.id), &q, by_name) };
                d.live_board_folders().into_iter().map(row).filter(|r| !finding || !r.boards.is_empty()).collect::<Vec<_>>()
            })
        })
    });
    let lost = calc(move || folders.with(Vec::is_empty) && !b.q.with(|q| q.trim().is_empty()));
    let adding = calc(move || b.form.with(|f| f.as_ref().is_some_and(|f| f.id.is_none())));
    let can_add = calc(move || !adding.get());
    let sorting = calc(move || b.menu_is("sort"));
    let close = move |_| {
        b.nav.set(false);
        b.form.set(None);
    };
    view! {
        <Dock label=t!("Danh sách board") phone=phone open=b.nav on_close=close>
            <DockHeader title="Board" q=b.q on_search=On::from(move |q| b.q.set(q)) keys=calc(move || if b.touch { String::new() } else { b.app.local.with(|l| l.keys.find.clone()) }) search_ref=b.search sort_on=sorting on_sort=move |e| b.sort_menu(&e) />
            <div data-folders style="display: flex; flex-direction: column; gap: 2px">
                <Each list=folders key=|_, f| f.id.clone() let:f>
                    {folder_row(b, folders, f)}
                </Each>
            </div>
            <Show when=yes!(lost)>
                <div style="padding: 0 6px; color: var(--ink-mid)">{t!("Không thấy board nào")}</div>
            </Show>
            <Show when=yes!(adding)>
                <FolderEditor />
            </Show>
            <Show when=yes!(can_add)>
                <div style="display: flex; gap: 8px">
                    <div style="flex: 1; min-width: 0">
                        <AddButton label=t!("Board mới") on_press=move |_| b.new_board_here() />
                    </div>
                    <button type="button" aria-label=t!("Thư mục mới") title=t!("Thư mục mới") on:click=move |_| b.new_folder() style="flex: none; width: 46px; height: 46px; padding: 0; border: 0; border-radius: 14px; background: var(--pick-2); display: flex; align-items: center; justify-content: center; cursor: pointer">
                        <Icon icon="folder-plus" size=22.0 stroke="var(--blue-2)" w=2.6 />
                    </button>
                </div>
            </Show>
        </Dock>
    }
}

/// Đang tìm hay đang sửa một thư mục thì dock không cho kéo.
fn can_sort(b: Bench) -> bool {
    b.q.with_untracked(|q| q.trim().is_empty()) && b.form.with_untracked(Option::is_none)
}

/// Nhấn giữ tên thư mục rồi kéo: cả thư mục đổi chỗ.
fn sort_folder(b: Bench, e: &ev::PointerEvent, id: Id) {
    if !can_sort(b) {
        return;
    }
    sort_in(e, "[data-folders]", "[data-folder]", 0, move |to, seat| {
        let (name, ids) = b.app.peek(|d| {
            let all = d.live_board_folders();
            (all.iter().find(|f| f.id == id).map(|f| f.name.clone()).unwrap_or_default(), all.iter().map(|f| f.id.clone()).collect())
        });
        b.act(Action::Arrange { kind: Kind::BoardFolder, ids: moved_to(ids, &id, to) }, move |b, reply| {
            drop(seat);
            b.say_undo(t!("Đã dời “{}”", name), reply);
        });
    });
}

/// Board `id` vừa đứng vào chỗ thứ `to` của dock, đếm cả tên thư mục lẫn board đang hiện. Trả về thư mục nhận nó và thứ tự
/// mới của các board trong đó. Đứng ngay dưới tên thư mục là đứng đầu thư mục, kể cả khi thư mục đang gập.
fn seat_of(rows: &[Row], id: &str, to: usize) -> Option<(Id, Vec<Id>)> {
    let shown = |r: &Row| r.boards.iter().filter(|_| r.open).map(|x| Some(x.board.id.clone())).collect::<Vec<_>>();
    let line: Vec<(&Row, Option<Id>)> = rows.iter().flat_map(|r| [None].into_iter().chain(shown(r)).map(move |x| (r, x))).filter(|(_, x)| x.as_deref() != Some(id)).collect();
    let (row, above) = line.get(to.checked_sub(1)?)?;
    let rest: Vec<Id> = row.boards.iter().map(|x| x.board.id.clone()).filter(|x| x != id).collect();
    let at = rest.iter().position(|x| Some(x) == above.as_ref()).map_or(0, |i| i + 1);
    Some((row.id.clone(), moved_to(rest, id, at)))
}

/// Nhấn giữ một board rồi kéo: đổi chỗ trong thư mục, hoặc sang hẳn thư mục khác.
fn sort_board(b: Bench, folders: Memo<Vec<Row>>, e: &ev::PointerEvent, id: Id) {
    if !can_sort(b) {
        return;
    }
    let rows = folders.get_untracked();
    sort_in(e, "[data-folders]", "[data-dock-head],[data-board]", 1, move |to, seat| {
        let Some((folder, ids)) = seat_of(&rows, &id, to) else { return };
        let Some((board, place)) = b.app.peek(|d| Some((d.boards.get(&id)?.clone(), d.board_folders.get(&folder)?.clone()))) else { return };
        let mut steps = vec![];
        // Đang xem theo tên: giữ đúng thứ tự đang thấy ở mọi thư mục rồi mới chuyển sang tự kéo.
        if b.by_name.get_untracked() {
            steps.extend(rows.iter().map(|r| Action::Arrange { kind: Kind::Board, ids: r.boards.iter().map(|x| x.board.id.clone()).collect() }));
        }
        let text = if board.folder == folder { t!("Đã dời “{}”", name_of(&board)) } else { moved_text(&board, &place) };
        if board.folder != folder {
            steps.push(Action::Save(vec![Board { folder, ..board }.into()]));
        }
        steps.push(Action::Arrange { kind: Kind::Board, ids });
        b.act(Action::Many(steps), move |b, reply| {
            b.by_name.set(false);
            drop(seat);
            b.say_undo(text, reply);
        });
    });
}

fn folder_row(b: Bench, folders: Memo<Vec<Row>>, f: Signal<Row>) -> impl IntoView {
    let id = move || f.with_untracked(|f| f.id.clone());
    let here = move |s: RwSignal<Id>| calc(move || s.with(|s| !s.is_empty() && f.with(|f| f.id == *s)));
    let over = here(b.over);
    let on = calc(move || b.page.get() == Page::Folder && b.q.with(|q| q.trim().is_empty()) && here(b.folder).get());
    let editing = calc(move || b.form.with(|e| e.as_ref().is_some_and(|e| f.with(|f| e.id.as_ref() == Some(&f.id)))));
    let menu_open = calc(move || b.menu_is(&f.with(|f| format!("f:{}", f.id))));
    let fold = move |_| {
        b.folded.update(|all| {
            let id = id();
            if !all.remove(&id) {
                all.insert(id);
            }
        })
    };
    // Thả một board lên thư mục khác là chuyển nó sang đó.
    let takes = move || {
        let carried = b.carry.get_untracked();
        (!carried.is_empty() && b.app.peek(|d| d.boards.get(&carried).is_some_and(|c| c.folder != id()))).then_some(carried)
    };
    let drag_over = move |e: ev::DragEvent| {
        if takes().is_none() {
            return;
        }
        e.prevent_default();
        if let Some(d) = e.data_transfer() {
            d.set_drop_effect("move");
        }
        if b.over.with_untracked(|o| *o != id()) {
            b.over.set(id());
        }
    };
    let drag_out = move |e: ev::DragEvent| {
        let inside = element(e.current_target()).zip(e.related_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok())).is_some_and(|(row, to)| row.contains(Some(&to)));
        // Thư mục có thể vừa bị gỡ ngay dưới con trỏ.
        let Some(id) = f.try_with_untracked(|f| f.id.clone()) else { return };
        if !inside && b.over.with_untracked(|o| *o == id) {
            b.over.set(Id::new());
        }
    };
    let dropped = move |e: ev::DragEvent| {
        if let Some(board) = takes() {
            e.prevent_default();
            let_go(b);
            b.move_board(&board, &id());
        }
    };
    let menu = move |e: ev::MouseEvent| b.folder_menu(&id(), &e);
    view! {
        <div data-folder=move || f.with(|f| f.id.clone()) on:pointerdown=move |e| sort_folder(b, &e, id()) on:dragover=drag_over on:dragleave=drag_out on:drop=dropped>
            <Show when=yes!(editing)>
                <div style="padding: 4px 0">
                    <FolderEditor />
                </div>
            </Show>
            <FolderGroup title=sig!(f.title) icon=sig!(f.icon) hue=sig!(f.hue) open=sig!(f.open) bare=editing selected=on over=over menu_open=menu_open cloud=sig!(f.cloud) phone=b.phone on_press=move |_| b.show_folder(&id()) on_fold=fold on_menu=menu on_more=menu>
                <Each list=sig!(f.boards) key=|_, x| x.board.id.clone() let:x>
                    {board_row(b, folders, x, sig!(f.hue))}
                </Each>
            </FolderGroup>
        </div>
    }
}

fn board_row(b: Bench, folders: Memo<Vec<Row>>, x: Signal<Found>, hue: Signal<&'static str>) -> impl IntoView {
    let id = move || x.with_untracked(|x| x.board.id.clone());
    let on = calc(move || b.page.get() == Page::Canvas && b.now.with(|now| now.as_ref().is_some_and(|n| x.with(|x| n.id == x.board.id))));
    let menu_open = calc(move || b.menu_is(&x.with(|x| format!("d:{}", x.board.id))));
    let title = calc(move || x.with(|x| name_of(&x.board)));
    let press = move |e: ev::MouseEvent| {
        e.prevent_default();
        b.go(&id());
    };
    view! {
        <div data-board=move || x.with(|x| x.board.id.clone()) on:pointerdown=move |e| sort_board(b, folders, &e, id())>
            <FileRow title=title ext="" sub=sig!(x.words) hue=hue selected=on menu_open=menu_open cloud=sig!(x.board.cloud) phone=b.phone on_press=press on_menu=move |e: ev::MouseEvent| b.board_menu(&id(), &format!("d:{}", id()), &e) />
        </div>
    }
}

/// Dùng ngón tay thì kéo là cuộn trang.
pub fn can_drag(b: Bench) -> &'static str {
    if b.touch { "false" } else { "true" }
}

/// Bắt đầu kéo một board. Hình đi theo chuột là một nhãn nhỏ, để không che thư mục sắp thả vào.
pub fn grab(b: Bench, id: &str, e: &ev::DragEvent) {
    let (Some(data), Some(root)) = (e.data_transfer(), b.root.get_untracked()) else { return };
    let title = b.app.peek(|d| d.boards.get(id).map(name_of)).unwrap_or_default();
    data.set_effect_allowed("move");
    let _ = data.set_data("text/plain", &title);
    let id = id.to_owned();
    let tag = document().create_element("div").ok().inspect(|tag| {
        tag.set_text_content(Some(&title));
        let _ = tag.set_attribute("style", "position: absolute; left: -2000px; top: 0; padding: 9px 14px; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 14px; color: var(--ink); font: 800 15px/1.3 Nunito, sans-serif; white-space: nowrap");
        let _ = root.append_child(tag);
        data.set_drag_image(tag, 18, 18);
    });
    // Trình duyệt chụp hình sau khi hàm này xong, nên chờ một nhịp mới gỡ nhãn và làm mờ thẻ.
    set_timeout(
        move || {
            if let Some(tag) = tag {
                tag.remove();
            }
            b.carry.set(id);
        },
        std::time::Duration::ZERO,
    );
}

pub fn let_go(b: Bench) {
    b.carry.set(Id::new());
    b.over.set(Id::new());
}

/// Ô thêm hoặc sửa một thư mục board.
#[component]
fn FolderEditor() -> impl IntoView {
    let b = Bench::here();
    let read = move |f: fn(&Form) -> String| calc(move || b.form.with(|x| x.as_ref().map(f).unwrap_or_default()));
    let hue = calc(move || b.form.with(|f| f.as_ref().map_or("mint", |f| f.hue)));
    let icon = read(|f| f.icon.clone());
    let icons = calc(move || b.form.with(|f| f.as_ref().is_some_and(|f| f.icons)));
    let phone = b.phone;
    let picker = ViewFn::from(move || view! { <IconPick icon=icon hue=hue phone=phone tall="280px" on_pick=move |i: String| b.form.update(|f| f.iter_mut().for_each(|f| f.icon = i.clone())) /> });
    let save = read(|f| if f.id.is_some() { t!("Lưu") } else { t!("Thêm") }.to_owned());
    let input = NodeRef::<html::Input>::new();
    focus_when_shown(input);
    if b.touch {
        // Chờ bàn phím lên xong rồi cuộn cho cả ô nằm trên nó.
        b.later("form", 140, move || {
            if let Some(el) = input.try_get_untracked().flatten() {
                let how = web_sys::ScrollIntoViewOptions::new();
                how.set_block(web_sys::ScrollLogicalPosition::Center);
                el.scroll_into_view_with_scroll_into_view_options(&how);
            }
        });
    }
    let key = move |e: ev::KeyboardEvent| match e.key().as_str() {
        _ if e.is_composing() => {}
        "Escape" => {
            e.stop_propagation();
            b.form.set(None);
            b.stay();
        }
        "Enter" => b.save_form(),
        _ => {}
    };
    view! {
        <FolderForm title=read(|f| f.title.clone()) hue=hue save=save input_ref=input icon=icon icons=icons picker=picker
            on_icon=move |_| b.form.update(|f| f.iter_mut().for_each(|f| f.icons = !f.icons))
            on_text=move |t: String| b.form.update(|f| f.iter_mut().for_each(|f| f.title = t.clone()))
            on_hue=move |h: &'static str| b.form.update(|f| f.iter_mut().for_each(|f| f.hue = h))
            on_key=key on_save=move |_| b.save_form() on_cancel=move |_| b.form.set(None) />
    }
}

/// Chưa có board nào thì mặt vẽ mời tạo board đầu tiên.
#[component]
pub fn NoBoard() -> impl IntoView {
    let b = Bench::here();
    let none = Memo::new(move |_| b.app.with(|d| all_boards(d).is_empty()));
    view! {
        <Show when=yes!(none)>
            <div data-ui="" style="position: absolute; inset: 0; bottom: 112px; z-index: 4; background: var(--page); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px; text-align: center; animation: bz-fade .2s ease">
                <Zet size=120.0 mood="wave" />
                <div style="font-size: 26px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.2">{t!("Chỗ này đang chờ board đầu tiên")}</div>
                <Button label=t!("Board mới") icon="plus" on_press=move |_| b.new_board_here() />
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_board_lands_under_the_line_above_it() {
        let found = |id: &str| Found { board: Board { id: id.into(), ..Board::default() }, words: String::new() };
        let row = |id: &str, open, boards: &[&str]| Row { id: id.into(), title: String::new(), icon: String::new(), hue: "mint", open, cloud: false, boards: boards.iter().map(|x| found(x)).collect() };
        // Dock đang hiện: f, a, b, g (đang gập, có c), h, d.
        let rows = [row("f", true, &["a", "b"]), row("g", false, &["c"]), row("h", true, &["d"])];
        let at = |id: &str, to| seat_of(&rows, id, to).map(|(f, ids)| format!("{f} {}", ids.concat()));
        let is = |s: &str| Some(s.to_owned());
        assert_eq!([at("a", 2), at("a", 3), at("a", 4), at("a", 5)], [is("f ba"), is("g ac"), is("h ad"), is("h da")]);
        assert_eq!([at("d", 1), at("d", 2), at("d", 3)], [is("f dab"), is("f adb"), is("f abd")]);
        assert_eq!(at("a", 0), None);
    }
}
