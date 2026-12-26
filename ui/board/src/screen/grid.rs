//! Mọi board của một thư mục, hoặc kết quả tìm, xếp thành lưới thẻ.

use super::bench::{Bench, name_of};
use super::boards::{Found, listed};
use super::dock::{can_drag, grab, let_go};
use crate::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
struct Card {
    board: Board,
    note: &'static str,
    left: usize,
    place: String,
    icon: String,
}

fn card(d: &Data, f: Found, finding: bool) -> Card {
    let b = f.board;
    // Một Task đặt hai lần trên board vẫn chỉ là một việc.
    let tasks: BTreeMap<&str, bool> = d.items_of(&b.id).into_iter().filter_map(|i| d.tasks.get(i.task.as_deref()?)).filter(|t| t.trashed.is_none() && t.is_todo()).map(|t| (t.id.as_str(), t.is_done())).collect();
    let left = tasks.values().filter(|done| !**done).count();
    let project = b.project.as_ref().and_then(|p| d.projects.get(p)).map(|p| p.name.clone()).unwrap_or_default();
    let note = match () {
        _ if left > 0 => "",
        _ if !tasks.is_empty() => t!("Xong hết task"),
        _ if finding || !project.is_empty() => "",
        _ => t!("Chưa có task"),
    };
    let folder = d.board_folders.get(&b.folder).filter(|_| finding);
    let (place, icon) = folder.map_or((project, "link".to_owned()), |f| (f.name.clone(), f.icon().to_owned()));
    Card { board: b, note, left, place, icon }
}

#[component]
pub fn GridView() -> impl IntoView {
    let b = Bench::here();
    let phone = b.phone;
    let finding = calc(move || !b.q.with(|q| q.trim().is_empty()));
    let title = calc(move || {
        if finding.get() {
            return t!("Kết quả tìm").to_owned();
        }
        b.folder.with(|f| b.app.with(|d| d.board_folders.get(f).map(|f| f.name.clone()))).unwrap_or_default()
    });
    let cards = Memo::new(move |_| {
        let (q, folder) = (b.q.get(), b.folder.get());
        let all = !q.trim().is_empty();
        b.app.with(|d| listed(d, (!all).then_some(folder.as_str()), &q, b.by_name.get()).into_iter().map(|f| card(d, f, all)).collect::<Vec<_>>())
    });
    let count = calc(move || t!("{} board", cards.with(Vec::len)));
    let (some, none) = (calc(move || cards.with(|c| !c.is_empty())), calc(move || cards.with(Vec::is_empty)));
    let can_add = calc(move || !finding.get());
    let empty = calc(move || if finding.get() { t!("Không thấy board nào") } else { t!("Chỗ này đang chờ board đầu tiên") });
    let (pad, columns, gap) = if phone { ("14px 12px 32px", "grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px", 14) } else { ("22px 22px 40px", "grid-template-columns: repeat(auto-fill, minmax(250px, 1fr)); gap: 18px", 34) };
    let add = move |_| b.new_board_here();
    view! {
        <div>
            <TopBar title=title compact=true phone=phone on_menu=if phone { On::from(move |_| b.nav.set(true)) } else { On::default() } on_fold=move |_| b.fold_dock()>
                <span aria-live="polite" style="margin-right: 6px; color: var(--ink-3); font-size: 14px; font-weight: 700; white-space: nowrap"><span>{txt!(count)}</span></span>
                {if phone {
                    view! { <IconButton icon="plus" label=t!("Board mới") kind="primary" size=44.0 glyph=22.0 on_press=add /> }.into_any()
                } else {
                    view! { <Button label=t!("Board mới") icon="plus" on_press=add /> }.into_any()
                }}
            </TopBar>
        </div>
        <section data-scroll="" aria-label=at!(title) style=format!("flex: 1; min-height: 0; overflow: auto; box-sizing: border-box; padding: {pad}; background: var(--page); scrollbar-width: thin; scrollbar-color: var(--line-2) transparent")>
            <Show when=yes!(some)>
                <div style=format!("display: grid; {columns}")>
                    <Each list=cards key=|_, c| c.board.id.clone() let:c>
                        {card_view(b, c)}
                    </Each>
                    <Show when=yes!(can_add)>
                        <button type="button" on:click=add style="box-sizing: border-box; padding: 0; border: 3px dashed var(--dash); border-radius: 20px; background: var(--ghost-2); display: flex; flex-direction: column; color: var(--ink-2); cursor: pointer">
                            <span style="width: 100%; aspect-ratio: 16 / 10; display: flex; align-items: flex-end; justify-content: center">
                                <span style=format!("width: 56px; height: 56px; margin-bottom: {gap}px; border-radius: 18px; background: var(--press); display: flex; align-items: center; justify-content: center")>
                                    <Icon icon="plus" size=28.0 stroke="var(--ink-2)" w=3.2 />
                                </span>
                            </span>
                            <span style="width: 100%; height: 68px; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">{t!("Board mới")}</span>
                        </button>
                    </Show>
                </div>
            </Show>
            <Show when=yes!(none)>
                <div style="height: 100%; min-height: 320px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px; text-align: center">
                    <Zet size=120.0 mood="wave" />
                    <div style="font-size: 26px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.2">{txt!(empty)}</div>
                    <Show when=yes!(can_add)>
                        <div style="margin-top: 4px">
                            <Button label=t!("Board mới") icon="plus" on_press=add />
                        </div>
                    </Show>
                </div>
            </Show>
        </section>
    }
}

fn card_view(b: Bench, c: Signal<Card>) -> impl IntoView {
    let id = move || c.with_untracked(|c| c.board.id.clone());
    let is = move |s: RwSignal<Id>| calc(move || s.with(|s| c.with(|c| c.board.id == *s)));
    // Hình nhỏ của board: chỉ đọc lại khi món của chính board đó đổi.
    let items = Memo::new(move |_| {
        let id = c.with(|c| c.board.id.clone());
        b.app.with(|d| d.items_of(&id).into_iter().filter_map(|i| Thing::read(d, i)).collect::<Vec<_>>())
    });
    let note = calc(move || c.with(|c| if c.left > 0 { t!("Còn {} task", c.left) } else { c.note.to_owned() }));
    let menu_open = calc(move || b.menu_is(&c.with(|c| format!("g:{}", c.board.id))));
    let open = move |e: ev::MouseEvent| {
        e.prevent_default();
        b.go(&id());
    };
    let host = if b.phone { "height: 100%" } else { "" };
    view! {
        <div data-card=move || c.with(|c| c.board.id.clone()) draggable=can_drag(b) on:dragstart=move |e| grab(b, &id(), &e) on:dragend=move |_| let_go(b) style="min-width: 0">
            <BoardCard title=calc(move || c.with(|c| name_of(&c.board))) note=note place=sig!(c.place) place_icon=calc(move || c.with(|c| c.icon.clone())) items=items fresh=is(b.newest) lifted=is(b.carry) cloud=sig!(c.board.cloud) phone=b.phone menu_open=menu_open on_open=open on_menu=move |e: ev::MouseEvent| b.board_menu(&id(), &format!("g:{}", id()), &e) {..} style=host />
        </div>
    }
}
