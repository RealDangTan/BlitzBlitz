//! `TasksScreen`: khung của màn Tasks và phần nối vào dữ liệu.
//!
//! | File | Có gì |
//! |---|---|
//! | `ops` | Mở, tick, thêm, dời, xóa. Mỗi hàm là một lần gửi sang phần nền |
//! | `cards` | Đổi dữ liệu thành từng dòng để vẽ |
//! | `dock`, `top`, `board`, `bar`, `panel`, `archive` | Các vùng của màn, từ trái sang phải |
//! | `fit` | Các nấc bề rộng: bảng hẹp tới đâu thì thu gọn thứ gì |
//! | `pick` | Chọn nơi, ngày, Priority, Effort và đính kèm cho một bản nháp |
//! | `pointer`, `drag`, `dropped` | Ngón tay và chuột, kéo một món, và thả vào đâu thì sửa gì |
//! | `section_drag` | Kéo đầu một Section để xếp lại các Section |
//! | `show`, `menus`, `bits` | Cuộn tới một việc, menu nổi, ghi chú và ảnh |
//! | `talk`, `toast`, `today`, `review`, `dialog` | Điều Zét nói, câu báo, và các bảng hỏi |

mod archive;
mod bar;
mod bits;
pub mod board;
pub mod cards;
mod dialog;
mod dock;
mod drag;
mod dropped;
mod due;
pub mod fit;
mod menus;
mod notes;
mod ops;
mod panel;
pub mod pick;
mod pointer;
mod review;
mod section_drag;
mod show;
mod talk;
mod toast;
pub(crate) mod today;
mod top;

pub use board::{Column, SCROLLER, WideRow, fade, room};
pub use cards::Card;
pub use dropped::Drop;
pub use due::{DueCorner, DueFull, listen_due};
pub use menus::Anchor;
pub use pointer::{scroll_by, target_in};
pub use ops::{first_seat, places, seat_lives, seat_name};
pub use today::CarriedLine;

use crate::prelude::*;
use crate::views::*;
use blitz_core::list::Place;
use blitz_core::wire::{Go, Keys};
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;
use show::focus;

#[component]
pub fn TasksScreen() -> impl IntoView {
    let s = use_context::<State>().unwrap_or_else(|| {
        let s = State::new();
        provide_context(s);
        s
    });
    let main = NodeRef::<html::Main>::new();
    measure(s, main);
    hold_the_page(s);
    s.catch_paste();
    toast::hide_in_time(s);
    talk::wake(s);
    // Phím tắt chỉ tới được màn khi con trỏ nằm trong màn.
    Effect::new(move |_| {
        if s.root.get().is_some() {
            s.stay();
        }
    });
    // Widget, thẻ nhắc, phím tắt hay màn khác gọi tới đây.
    Effect::new(move |_| {
        let Some(go) = s.app.go.get() else { return };
        match go {
            Go::Task(id) => s.visit(&id),
            Go::QuickAdd => s.focus_bar(),
            Go::Voice => listen(s),
            Go::Habit(_) | Go::Settings(_) | Go::Board { .. } | Go::Shop(_) | Go::Isle => return,
        }
        s.app.go.set(None);
    });
    let look = move |look: Look| calc(move || s.shown() == Some(look));
    let (is_board, is_list) = (look(Look::Board), look(Look::List));
    // Hình nền: các cột Kanban đã có thẻ che chữ, còn những kiểu xem khác để chữ nằm thẳng trên nền nên phủ mờ bớt.
    let wall = s.app.memo(|d, _| wall_of(&d.prefs().wall).map(|w| w.id.to_owned()).unwrap_or_default());
    let soft = calc(move || !is_board.get());
    let page = calc(move || if wall.with(String::is_empty) { "" } else { "; --page: transparent" });
    let has_bar = calc(move || toast::has_bar(s));
    let alone = calc(move || toast::alone(s));
    let on_top = calc(move || toast::on_top(s));
    let grabbing = calc(move || if s.drag.with(Option::is_some) || s.moving.with(Option::is_some) { "cursor: grabbing" } else { "" }.to_owned());
    view! {
        <Screen tab="tasks" root=s.root cursor=grabbing on_key=move |e| keys(s, e) on_down=move |e: ev::PointerEvent| bar::press_outside(s, &e)>
            <dock::TaskDock />
            <main node_ref=main on:contextmenu=move |e| s.context(e) on:dragover=move |e| s.file_over(&e) on:dragleave=move |e| s.file_out(&e) on:drop=move |e| s.file_drop(&e) style="flex: 1; min-width: 0; display: flex; flex-direction: column">
                <top::TaskTop />
                <div node_ref=s.board data-drop="board" style=css!("flex: 1; min-height: 0; position: relative; isolation: isolate; overflow: hidden; container-type: size; background: var(--page){}", page)>
                    <Wall id=wall soft=soft />
                    <Show when=yes!(is_board)>
                        <board::BoardView />
                    </Show>
                    <Show when=yes!(is_list)>
                        <board::ListView />
                    </Show>
                    <MatrixView />
                    <CalendarView />
                    <talk::Corner />
                    <Show when=yes!(has_bar)>
                        <bar::AddBar />
                    </Show>
                    <talk::NoHit />
                    <archive::Archive />
                    <talk::TalkBox />
                    <ChatPop />
                    <Show when=yes!(alone)>
                        <toast::SaidToast at=toast::ToastSpot::Alone />
                    </Show>
                </div>
            </main>
            <panel::DetailPanel />
            <ChatSheet />
            <bar::PopSheet />
            <Show when=yes!(on_top)>
                <toast::SaidToast at=toast::ToastSpot::Top />
            </Show>
            <FloatMenu />
            <NodaySheet />
            <board::NameSheet />
            <top::TrayBox />
            <menus::IconBox />
            <Ghost />
            <section_drag::SectionGhost />
            <PullTip />
            <today::AskDialog />
            <BackKey />
            {back_escapes(s.root, move || can_escape(s))}
        </Screen>
    }
}

/// Bề ngang của vùng chính quyết định cột, chữ trên nút và chỗ đứng của Zét.
fn measure(s: State, main: NodeRef<html::Main>) {
    Effect::new(move |_| {
        let (Some(main), Some(root)) = (main.get(), s.root.get()) else { return };
        let (a, b) = (main.clone(), root.clone());
        let read = Closure::<dyn Fn()>::new(move || {
            let (w, rw) = (a.offset_width() as f64, b.offset_width() as f64);
            if w > 0.0 && w != s.w.get_untracked() {
                s.w.set(w);
            }
            if rw > 0.0 && rw != s.rw.get_untracked() {
                s.rw.set(rw);
            }
        });
        let Ok(watch) = web_sys::ResizeObserver::new(read.as_ref().unchecked_ref()) else { return };
        watch.observe(&main);
        watch.observe(&root);
        read.forget();
        on_cleanup(move || watch.disconnect());
    });
}

/// Android: đang nhấc một việc thì ngón tay không cuộn trang và không bật menu của máy.
fn hold_the_page(s: State) {
    if !s.touch {
        return;
    }
    Effect::new(move |_| {
        let Some(root) = s.root.get() else { return };
        let hush = Closure::<dyn Fn(web_sys::Event)>::new(move |e: web_sys::Event| {
            if s.drag.with_untracked(Option::is_some) || s.pull.with_untracked(Option::is_some) || s.carrying.get_value() {
                e.prevent_default();
            }
        });
        let how = web_sys::AddEventListenerOptions::new();
        how.set_passive(false);
        let f = hush.as_ref().unchecked_ref();
        let _ = root.add_event_listener_with_callback_and_add_event_listener_options("touchmove", f, &how);
        let _ = root.add_event_listener_with_callback("contextmenu", f);
        hush.forget();
    });
}

/// Phím tắt của màn. Esc đóng từng thứ một, thứ mở sau đóng trước.
pub fn keys(s: State, e: ev::KeyboardEvent) {
    let key = e.key();
    let now = kit::keys::pressed(&e);
    // Phím do người dùng chọn trong Cài đặt.
    let hit = |of: fn(&Keys) -> &str| now.as_deref().is_some_and(|now| s.app.local.with_untracked(|l| kit::keys::is(now, of(&l.keys))));
    if hit(|k| &k.find) {
        e.prevent_default();
        dock::find(s);
        return;
    }
    let at = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
    if key == "Escape" {
        let search = s.search.get_untracked().map(|i| -> web_sys::Element { i.unchecked_into() });
        escape(s, at.is_some() && at == search);
        return;
    }
    let typing = at.is_some_and(|a| matches!(a.tag_name().as_str(), "INPUT" | "TEXTAREA"));
    if !typing && hit(|k| &k.inadd) && s.ask.with_untracked(Option::is_none) {
        e.prevent_default();
        s.focus_bar();
    }
}

fn escape(s: State, in_search: bool) {
    let some = |x: bool, f: &dyn Fn()| {
        if x {
            f();
        }
        x
    };
    let chatting = untrack(|| chat_on(s));
    let _ = some(s.moving.with_untracked(Option::is_some), &|| s.leave_sections())
        || some(s.drag.with_untracked(Option::is_some), &|| s.let_go())
        || some(s.menu.with_untracked(Option::is_some), &|| s.menu.set(None))
        || some(s.ask.with_untracked(Option::is_some), &|| s.ask.set(None))
        || some(in_search, &|| {
            s.q.set(String::new());
            if let Some(root) = s.root.get_untracked() {
                focus(&root);
            }
        })
        || some(s.pop.get_untracked() != Pop::Shut, &|| {
            s.pop.set(Pop::Shut);
            s.resume();
        })
        || some(untrack(|| speaking(s)), &|| close_voice(s))
        || some(s.inline.with_untracked(Option::is_some), &|| s.inline.set(None))
        || some(s.form.with_untracked(|f| f.as_ref().is_some_and(|f| f.icons)), &|| s.form.update(|f| f.iter_mut().for_each(|f| f.icons = false)))
        || some(s.form.with_untracked(Option::is_some), &|| s.form.set(None))
        || some(s.nav.get_untracked(), &|| s.nav.set(false))
        || some(s.bar.get_untracked() && s.big.get_untracked(), &|| s.big.set(false))
        || some(s.bar.get_untracked(), &|| {
            s.bar.set(false);
            s.blur_bar();
            s.stay();
        })
        || some(chatting, &|| close_chat(s))
        || some(s.panel_pop.get_untracked() != TaskPop::Shut, &|| s.panel_pop.set(TaskPop::Shut))
        || some(s.sel.with_untracked(Option::is_some), &|| s.sel.set(None))
        || some(s.q.with_untracked(|q| !q.is_empty()) || s.find.get_untracked(), &|| {
            s.find.set(false);
            s.q.set(String::new());
        });
}

/// Còn thứ gì để Esc đóng không. Chữ trong ô tìm và thư mục đang xem thì không tính.
fn can_escape(s: State) -> bool {
    s.moving.with(Option::is_some)
        || s.drag.with(Option::is_some)
        || s.menu.with(Option::is_some)
        || s.ask.with(Option::is_some)
        || s.pop.get() != Pop::Shut
        || speaking(s)
        || s.inline.with(Option::is_some)
        || s.form.with(Option::is_some)
        || s.bar.get()
        || chat_on(s)
        || s.sel.with(Option::is_some)
}

/// Nút Back của Android đóng những thứ mở đè lên màn mà không phải tấm trượt hay trang của kit.
#[component]
fn BackKey() -> impl IntoView {
    let s = State::here();
    if !s.phone {
        return ().into_any();
    }
    let bar = move || {
        s.bar.set(false);
        s.blur_bar();
    };
    let find = move || {
        s.find.set(false);
        s.q.set(String::new());
    };
    // Trong danh sách thì tên Section sửa ở một tấm trượt, đã tự lo nút Back.
    let naming = move || s.naming.with(Option::is_some) && s.shown() != Some(Look::List);
    view! {
        <Show when=move || s.bar.get()>{back_closes(move |()| bar())}</Show>
        <Show when=move || s.inline.with(Option::is_some)>{back_closes(move |()| board::save_inline(s, false))}</Show>
        <Show when=naming>{back_closes(move |()| s.end_naming())}</Show>
        <Show when=move || speaking(s)>{back_closes(move |()| close_voice(s))}</Show>
        <Show when=move || s.find.get()>{back_closes(move |()| find())}</Show>
        <Show when=move || s.menu.with(|m| m.as_ref().is_some_and(|m| m.tray.is_none()))>{back_closes(move |()| s.menu.set(None))}</Show>
        <Show when=move || s.moving.with(Option::is_some)>{back_closes(move |()| s.leave_sections())}</Show>
        <Show when=move || s.drag.with(Option::is_some)>{back_closes(move |()| s.let_go())}</Show>
    }
    .into_any()
}

#[component]
fn FloatMenu() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.menu.with(|m| m.as_ref().is_some_and(|m| m.tray.is_none())));
    let z = if s.phone { 60 } else { 40 };
    let look = move || s.menu.with(|m| m.as_ref().map(|m| format!("position: absolute; left: {}px; top: {}px; z-index: {z}; width: {}px; animation: bz-drop .16s ease", m.x, m.y, m.w)));
    let label = calc(move || s.menu.with(|m| m.as_ref().map(|m| m.label.clone()).unwrap_or_default()));
    let items = calc(move || s.menu.with(|m| m.as_ref().map(|m| m.items.clone()).unwrap_or_default()));
    view! {
        <Show when=yes!(on)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng menu") on:click=move |_| s.menu.set(None) style=format!("position: absolute; inset: 0; z-index: {z}; width: 100%; padding: 0; border: 0; background: transparent; cursor: default") />
            <div style=look>
                <Menu label=label items=items />
            </div>
        </Show>
    }
}

/// Bóng của món đang kéo, đi theo con trỏ.
#[component]
fn Ghost() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.drag.with(Option::is_some));
    let icon = calc(move || s.drag.with(|d| d.as_ref().map_or("square-check", |d| d.icon)).to_owned());
    let held = calc(move || s.drag.with(|d| d.as_ref().is_some_and(|d| d.what.is_line())));
    let paper = calc(move || held.get() && icon.get() == "sticky-note");
    let card = calc(move || held.get() && !paper.get());
    let tile = calc(move || on.get() && !held.get());
    let title = calc(move || s.drag.with(|d| d.as_ref().map(|d| d.title.clone()).unwrap_or_default()));
    let hue = calc(move || s.drag.with(|d| d.as_ref().map_or("mint", |d| d.hue)));
    let priority = calc(move || s.drag.with(|d| d.as_ref().and_then(|d| s.task(&d.id)).map_or("none", |t| t.priority.as_str())));
    // Đếm ngày, ảnh và file không có ô tick, nên bóng đi theo con trỏ là chính tấm thẻ của nó.
    let line = Memo::new(move |_| {
        let id = s.drag.with(|d| d.as_ref().filter(|d| d.what.is_line()).map(|d| d.id.clone()))?;
        let today = s.app.clock.get().today();
        s.app.with(|d| {
            let count = d.tasks.get(&id).filter(|t| t.counting().is_some()).map(|t| cards::line(d, today, t, "", &Place::All));
            count.or_else(|| d.memos.get(&id).map(cards::media))
        })
    });
    let look = move || {
        let (x, y) = s.ghost.get();
        let turn = if calm_motion() { 0 } else { -4 };
        // Trên bản đồ ưu tiên đã có hình tròn đi theo, nên bóng ẩn đi.
        let hide = if s.over.with(|o| o == "cell:map") { "; opacity: 0" } else { "" };
        format!("position: absolute; left: 0; top: 0; z-index: 60; pointer-events: none; transform: translate({x}px, {y}px) rotate({turn}deg){hide}")
    };
    view! {
        <Show when=yes!(on)>
            <div node_ref=s.ghost_box aria-hidden="true" style=look>
                <Show when=yes!(card)>
                    <div style="width: 240px; filter: drop-shadow(0 10px 12px rgba(35, 40, 74, .22))">
                        {move || match line.get() {
                            Some(t) => view! { <TaskItem t=t /> }.into_any(),
                            None => view! { <TaskChip title=title priority=priority /> }.into_any(),
                        }}
                    </div>
                </Show>
                <Show when=yes!(paper)>
                    <div style="width: 240px; filter: drop-shadow(0 10px 12px rgba(35, 40, 74, .22))">
                        <NoteChip title=title hue=hue icon=icon />
                    </div>
                </Show>
                <Show when=yes!(tile)>
                    <DragTile label=title icon=icon hue=hue />
                </Show>
            </div>
        </Show>
    }
}
