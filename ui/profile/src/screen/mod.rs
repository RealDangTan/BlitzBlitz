//! Màn Profile.
mod add;
mod arrange;
mod ask;
mod cover;
mod dock;
mod done;
mod file;
mod form;
mod gifts;
mod grid;
mod levels;
mod main_page;
mod me;
mod menus;
mod myself;
mod ops;
mod project;
mod results;
mod shop;
mod tape;
mod toast;
mod wins;

use crate::dom::{near, watch_width};
use crate::prelude::*;
use leptos::wasm_bindgen::JsCast;
use menus::Anchor;
use web_sys::{DragEvent, File, FileList, HtmlInputElement};

#[component]
pub fn ProfileScreen() -> impl IntoView {
    let s = State::here();
    provide_context(s);
    let phone = s.phone;
    s.keep_trees();
    watch_width(s.main, s.w);
    menus::hush_the_phone(s);
    toast::hide_in_time(s);
    keep_place(s);
    s.watch_shop_calls();
    if !phone {
        keep_keys(s);
    }
    on_cleanup(move || s.leave());
    let idle = calc(move || s.adding.with(Option::is_none) || phone);
    let look = move |v: Area| calc(move || idle.get() && s.view.get() == v);
    let (main, files, shop) = (look(Area::Main), look(Area::Files), look(Area::Shop));
    let (results, wins, levels) = (look(Area::Results), look(Area::Wins), look(Area::Levels));
    let grid = calc(move || files.get() && (phone || s.file.with(Option::is_none)));
    let desk = !phone;
    // Những thứ mà `keys` đóng bằng Esc. Phần đang viết lúc khép Project thì được lưu lại.
    let can_escape = move || {
        let some = [s.menu.with(Option::is_some), s.face.get(), s.adding.with(Option::is_some)];
        let more = [s.draft.with(Option::is_some), s.cover_open.get(), s.arrange.get(), s.myself.with(Option::is_some)];
        let deep = [s.shop_got.with(Option::is_some), matches!(s.view.get(), Area::Results | Area::Wins | Area::Levels)];
        some.contains(&true) || more.contains(&true) || deep.contains(&true) || s.file.with(Option::is_some) || s.closing.with(Option::is_some)
    };
    let can_add = calc(move || desk && s.touch && grid.get() && s.project(&s.place.with(|p| p.project.clone())).is_some());
    view! {
        <Screen tab="profile" root=s.root on_key=move |e| keys(s, e) cursor=calc(move || if s.drag.with(Option::is_some) { "cursor: grabbing" } else { "" }.to_owned())>
            <dock::ProfileDock />
            <me::FaceBox />
            <main node_ref=s.main aria-label="Profile" on:focusin=move |e| if phone { crate::dom::keep_in_sight(s, &e) }
                on:dragenter=move |e| drag_on(s, &e) on:dragover=move |e| drag_on(s, &e) on:dragleave=move |e| drag_off(s, &e) on:drop=move |e| drop_in(s, &e)
                style="flex: 1; min-width: 0; position: relative; overflow: hidden; background: var(--page)">
                <Top />
                <Show when=yes!(grid)>
                    <grid::FileGrid />
                </Show>
                <Show when=yes!(main)>
                    <main_page::MainPage />
                </Show>
                <Show when=yes!(results)>
                    <results::ResultsPage />
                </Show>
                <Show when=yes!(wins)>
                    <wins::WinsPage />
                </Show>
                <Show when=yes!(levels)>
                    <levels::LevelsPage />
                </Show>
                <Show when=yes!(shop)>
                    <shop::ShopPage />
                </Show>
                <arrange::Tray />
                <Show when=move || desk>
                    <file::FileDesk />
                    <add::AddDesk />
                </Show>
                <Show when=yes!(can_add)>
                    <div style="position: absolute; right: 22px; bottom: 22px; z-index: 3">
                        <CopyIn size=56.0 />
                    </div>
                </Show>
                <Veil />
                <ask::AskBox />
                <toast::SaidToast phone=false />
            </main>
            <Show when=move || phone>
                <file::FilePage />
                <add::AddPage />
            </Show>
            <results::ResultPage />
            <wins::WinSheet />
            <me::FaceSheet />
            <cover::CoverSheet />
            <form::FormBox />
            <myself::MyselfDialog />
            <toast::SaidToast phone=true />
            <FloatMenu />
            <arrange::Ghost />
            {back_escapes(s.root, can_escape)}
        </Screen>
    }
}

/// Project đang mở vừa bị gỡ, từ đây hay từ máy khác: chuyển sang Project đầu tiên.
fn keep_place(s: State) {
    let gone = Memo::new(move |_| s.view.get() == Area::Files && s.project(&s.place.with(|p| p.project.clone())).is_none());
    Effect::new(move |_| {
        if gone.get() && s.adding.with_untracked(Option::is_none) {
            s.go_first();
        }
    });
}

/// Thẻ, ô nhập hay menu vừa bấm biến mất thì trả con trỏ về màn, để Esc và phím mũi tên vẫn chạy.
fn keep_keys(s: State) {
    Effect::new(move |_| {
        s.view.track();
        s.place.track();
        s.file.track();
        s.adding.track();
        s.menu.track();
        s.face.track();
        s.draft.track();
        s.result.track();
        s.win.track();
        s.win_swap.track();
        s.shop_got.track();
        s.myself.track();
        s.arrange.track();
        s.cover_open.track();
        s.closing.track();
        s.ask.track();
        request_animation_frame(move || {
            let Some(root) = s.root.try_get_untracked().flatten() else { return };
            if document().active_element().is_none_or(|a| a.tag_name() == "BODY") {
                crate::dom::focus(&root);
            }
        });
    });
}

/// Dấu cộng mở chỗ chọn file của máy, để chép vào Project đang mở. Trên PC thì kéo file vào nên không cần nút này.
#[component]
fn CopyIn(size: f64) -> impl IntoView {
    let s = State::here();
    let name = calc(move || s.project(&s.place.with(|p| p.project.clone())).map(|p| p.name).unwrap_or_default());
    let say = calc(move || t!("Chép file vào {}", name.get()));
    let picked = move |e: ev::Event| {
        let input = event_target::<HtmlInputElement>(&e);
        let files = list(input.files());
        // Chọn lại đúng file đó lần nữa thì vẫn phải báo.
        input.set_value("");
        s.copy_in(files);
    };
    view! {
        <div style="position: relative">
            <IconButton icon="plus" label=say size=size glyph=22.0 w=3.0 />
            <input type="file" multiple tabindex="-1" aria-label=at!(say) on:change=picked style="position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; font-size: 0; cursor: pointer" />
        </div>
    }
}

/// Thanh trên cùng của điện thoại.
#[component]
fn Top() -> impl IntoView {
    let s = State::here();
    let project = Memo::new(move |_| s.project(&s.place.with(|p| p.project.clone())));
    let name = calc(move || project.with(|p| p.as_ref().map(|p| p.name.clone()).unwrap_or_default()));
    let title = calc(move || match s.view.get() {
        Area::Main => "Main".into(),
        Area::Results => t!("Kết quả nổi bật").into(),
        Area::Wins => t!("Thành tích").into(),
        Area::Levels => t!("Quà lên Level").into(),
        Area::Shop => "Shop".into(),
        Area::Files => name.with(|n| if n.is_empty() { "Profile".into() } else { n.clone() }),
    });
    let can_copy = calc(move || s.view.get() == Area::Files && project.with(Option::is_some));
    let arrange = calc(move || s.arrange.get());
    let in_results = calc(move || s.view.get() == Area::Results);
    let dir_say = calc(move || t!("Tùy chọn {}", name.get()));
    let menu = move |e: ev::MouseEvent| s.project_menu(&s.place.with_untracked(|p| p.project.clone()), Anchor::button(&e));
    let bar = move |back: On| {
        view! {
            <TopBar phone=true title=title on_menu=move |_| s.nav.set(true) on_back=back>
                <Show when=yes!(can_copy)>
                    <CopyIn size=46.0 />
                    <IconButton icon="ellipsis" label=dir_say size=46.0 glyph=22.0 on_press=menu />
                </Show>
                <Show when=yes!(arrange)>
                    <Button label=t!("Xong") on_press=move |_| s.stop_arrange() />
                </Show>
                <Show when=yes!(in_results)>
                    <IconButton icon="plus" label=t!("Thêm kết quả") size=46.0 glyph=22.0 w=3.0 on_press=move |_| s.add_result() />
                </Show>
            </TopBar>
        }
    };
    let deep = calc(move || s.back.with(|b| !b.is_empty()));
    s.phone.then(|| {
        view! {
            <div style="position: absolute; left: 0; right: 0; top: 0; z-index: 3">
                {move || if deep.get() {
                    let go = On::from(move |_: ev::MouseEvent| s.go_back());
                    back_presses(go);
                    bar(go).into_any()
                } else {
                    bar(On::default()).into_any()
                }}
            </div>
        }
    })
}

// ---- Kéo file từ ngoài vào

fn list(files: Option<FileList>) -> Vec<File> {
    files.map(|f| (0..f.length()).filter_map(|i| f.get(i)).collect()).unwrap_or_default()
}

/// Đang kéo file thật vào một Project, không phải kéo chữ hay một việc.
fn has_files(s: State, e: &DragEvent) -> bool {
    let ready = s.view.get_untracked() == Area::Files && s.adding.with_untracked(Option::is_none) && s.place.with_untracked(|p| !p.project.is_empty());
    ready && e.data_transfer().is_some_and(|d| d.types().includes(&"Files".into(), 0))
}

fn drag_on(s: State, e: &DragEvent) {
    if !has_files(s, e) {
        return;
    }
    e.prevent_default();
    if let Some(d) = e.data_transfer() {
        d.set_drop_effect("copy");
    }
    if !s.dropping.get_untracked() {
        s.dropping.set(true);
    }
}

fn drag_off(s: State, e: &DragEvent) {
    let to = e.related_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
    let still = to.is_some_and(|t| s.main.get_untracked().is_some_and(|m| m.contains(Some(&t))));
    if s.dropping.get_untracked() && !still {
        s.dropping.set(false);
    }
}

fn drop_in(s: State, e: &DragEvent) {
    if has_files(s, e) {
        e.prevent_default();
        s.copy_in(list(e.data_transfer().and_then(|d| d.files())));
    }
}

#[component]
fn Veil() -> impl IntoView {
    let s = State::here();
    let folder = calc(move || s.project(&s.place.with(|p| p.project.clone())).map(|p| p.name).unwrap_or_default());
    // File luôn được chép vào gốc của Linked folder.
    let path = calc(move || s.app.paths.with(|p| s.place.with(|x| p.get(&x.project).cloned())).unwrap_or_else(|| t!("Cất một bản trong app").into()));
    view! {
        <Show when=move || s.dropping.get()>
            <div style="position: absolute; inset: 14px; z-index: 6; pointer-events: none; animation: bz-rise .18s ease">
                <DropVeil folder=folder path={path} {..} style="height: 100%" />
            </div>
        </Show>
    }
}

// ---- Bàn phím và menu

/// Esc đóng từng thứ một, thứ mở sau đóng trước. Mũi tên để sang file kế.
fn keys(s: State, e: ev::KeyboardEvent) {
    if crate::dom::typing(&e) {
        return;
    }
    let shown = s.file.with_untracked(Option::is_some);
    match e.key().as_str() {
        "Escape" => {
            if s.menu.with_untracked(Option::is_some) {
                s.menu.set(None);
            } else if s.face.get_untracked() {
                s.face.set(false);
            } else if s.draft.with_untracked(Option::is_some) {
                s.close_form();
            } else if s.myself.with_untracked(Option::is_some) {
                s.close_myself();
            } else if s.shop_got.with_untracked(Option::is_some) {
                s.shop_got.set(None);
            } else if s.win_swap.with_untracked(Option::is_some) {
                s.win_swap.set(None);
            } else if s.cover_open.get_untracked() {
                s.cover_open.set(false);
            } else if s.adding.with_untracked(Option::is_some) || shown {
                s.go(s.view.get_untracked(), None);
            } else if s.drag.with_untracked(Option::is_some) {
                s.drop_drag();
            } else if s.arrange.get_untracked() {
                s.stop_arrange();
            } else if s.closing.with_untracked(Option::is_some) {
                s.save_closing();
            } else if let Some(area) = near(&e, "[data-result] textarea") {
                // Đang gõ thì Esc mới chỉ là gõ xong. Chữ được cất lúc ô mất con trỏ.
                let _ = area.unchecked_into::<web_sys::HtmlElement>().blur();
            } else if matches!(s.view.get_untracked(), Area::Results | Area::Wins | Area::Levels) {
                s.go(Area::Main, None);
            }
        }
        key @ ("ArrowRight" | "ArrowLeft") if shown && near(&e, "input, textarea, video").is_none() => {
            e.prevent_default();
            s.step(if key == "ArrowRight" { 1 } else { -1 });
        }
        _ => {}
    }
}

#[component]
fn FloatMenu() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.menu.with(|m| m.as_ref().is_some_and(|m| m.icons.is_none())));
    let z = if s.phone { 61 } else { 40 };
    let label = calc(move || s.menu.with(|m| m.as_ref().map(|m| m.label.clone()).unwrap_or_default()));
    let items = calc(move || s.menu.with(|m| m.as_ref().map(|m| m.items.clone()).unwrap_or_default()));
    let look = move || s.menu.with(|m| m.as_ref().map(|m| format!("position: absolute; left: {}px; top: {}px; z-index: {z}; width: {}px; animation: bz-drop .16s ease", m.x, m.y, menus::WIDE)));
    view! {
        <Show when=yes!(on)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng menu") on:click=move |_| s.menu.set(None) style=format!("position: absolute; inset: 0; z-index: {z}; width: 100%; padding: 0; border: 0; background: transparent; cursor: default") />
            <div style=look>
                <Menu label=label items=items />
            </div>
        </Show>
        <IconBox />
    }
}

/// Bảng "Đổi icon" của một Project hay thư mục con: nổi ngay chỗ vừa bấm trên máy tính, là một tấm ở đáy trên điện thoại.
/// Chọn xong là đổi ngay, như Đổi màu.
#[component]
fn IconBox() -> impl IntoView {
    let s = State::here();
    let at = Memo::new(move |_| s.menu.with(|m| m.as_ref().and_then(|m| m.icons.clone())));
    let on = calc(move || at.with(Option::is_some));
    let look = Memo::new(move |_| at.with(|at| at.as_ref().map(|at| s.app.with(|d| dress_of(d, at)))).unwrap_or_default());
    let (icon, hue) = (calc(move || look.get().0), calc(move || look.get().1.as_str()));
    let close = move |_: ev::MouseEvent| s.menu.set(None);
    let pick = move |icon: String| {
        let at = at.get_untracked();
        s.menu.set(None);
        if let Some(at) = at {
            s.dress(&at, Some(icon), None);
        }
    };
    if s.phone {
        return view! {
            <Show when=yes!(on)>
                <Sheet title=t!("Đổi icon") on_close=close>
                    <IconPick phone=true icon=icon hue=hue tall="clamp(320px, 52vh, 420px)" on_pick=pick />
                </Sheet>
            </Show>
        }
        .into_any();
    }
    let esc = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.stop_propagation();
            s.menu.set(None);
        }
    };
    let (w, high) = menus::ICONS;
    let spot = move || s.menu.with(|m| m.as_ref().map(|m| format!("position: absolute; left: {}px; top: {}px; z-index: 41; width: {w}px; animation: bz-drop .16s ease", m.x, m.y)));
    view! {
        <Show when=yes!(on)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng bảng") on:click=close style="position: absolute; inset: 0; z-index: 40; width: 100%; padding: 0; border: 0; background: transparent; cursor: default" />
            <div style=spot>
                <div role="dialog" aria-label=t!("Đổi icon") on:keydown=esc style=format!("box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 8px; height: {high}px")>
                    <IconPick icon=icon hue=hue tall=format!("{}px", high - 24.0) on_pick=pick />
                </div>
            </div>
        </Show>
    }
    .into_any()
}
