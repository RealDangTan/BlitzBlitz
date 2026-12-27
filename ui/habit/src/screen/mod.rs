//! `HabitScreen`: khung của màn Habit và phần nối vào dữ liệu.
//!
//! | File | Có gì |
//! |---|---|
//! | `scene` | Những gì canvas cần vẽ, lấy từ kho dữ liệu |
//! | `ops` | Ghi, tạo, sửa, xóa. Mỗi hàm là một lần gửi sang phần nền |
//! | `camera` | Dời, thu phóng, và bay tới thứ cần thấy |
//! | `drag` | Chuột và ngón tay trên canvas |
//! | `canvas` | Mặt canvas và những gì nằm trên nó, và bóng của món đang kéo từ khay |
//! | `links` | Đường nối các habit trong một Stack |
//! | `top` | Thanh trên với nút xem và khoảng thời gian, khay công cụ, menu, câu báo |
//! | `make`, `detail` | Form tạo habit và bảng chi tiết |
//! | `log` | Kể lại một ngày làm habit |

pub mod camera;
mod canvas;
mod detail;
pub mod drag;
mod links;
mod log;
mod make;
mod ops;
pub mod scene;
mod top;

use crate::prelude::*;
use blitz_core::wire::Go;

/// Cửa sổ thấp hoặc hẹp hơn khung của bản vẽ: phần dài cuộn bên trong, nút cuối form luôn thấy được, menu không tràn.
const SMALL: &str = "\
.habit-form form{max-height:calc(100vh - 196px);overflow:auto;overscroll-behavior:contain;scrollbar-width:thin}\
.habit-form .habit-form-foot{position:sticky;bottom:-14px;z-index:2;margin:0 -16px -14px;padding:8px 16px 12px;background:var(--paper)}\
.habit-menu{max-height:calc(100% - 20px);overflow:auto;border-radius:20px}\
.habit-panel aside{min-height:0!important}";

/// Đang kéo thì mọi thứ trên canvas đứng yên: không trượt, không nhún theo nhịp riêng.
const STILL: &str = "[data-dragging] *{transition:none!important;animation-play-state:paused!important}";

#[component]
pub fn HabitScreen() -> impl IntoView {
    let s = use_context::<State>().unwrap_or_else(|| {
        let s = State::new();
        provide_context(s);
        s
    });
    s.freshen();
    measure(s);
    s.feel();
    s.catch_paste();
    s.guide();
    top::hide_in_time(s);
    follow_edits(s);
    on_cleanup(move || {
        s.let_go();
        s.keep_all_text();
    });
    // Màn khác, widget hay thẻ nhắc gọi tới một habit.
    Effect::new(move |_| {
        let Some(Go::Habit(id)) = s.app.go.get() else { return };
        s.open(id.clone());
        s.show_habit(id);
        s.app.go.set(None);
        // Bấm từ màn khác sang thì chưa có gì đang được chọn: chọn màn này để phím Esc ăn ngay.
        s.later("look", 60, move || {
            if let Some(main) = s.main.get_untracked() {
                focus_screen(&main);
            }
        });
    });
    // Habit đang mở vừa bị xóa ở máy khác thì đóng bảng.
    let gone = s.app.memo(move |d, _| s.sel.with(|id| id.as_ref().is_some_and(|id| d.habits.get(id).is_none_or(|h| h.trashed.is_some()))));
    Effect::new(move |_| {
        if gone.get() {
            s.sel.set(None);
        }
    });

    let grabbing = calc(move || if s.drag.with(Option::is_some) { "cursor: grabbing" } else { "" }.to_owned());
    let phone = move || s.phone;
    let root = NodeRef::new();
    // Những thứ mà `keys` đóng bằng Esc.
    let can_escape = move || s.log.with(Option::is_some) || s.menu.with(Option::is_some) || s.writing() || s.form.with(Option::is_some) || s.sel.with(Option::is_some);
    let desk = move || !s.phone;
    view! {
        <Screen tab="habit" root=root cursor=grabbing on_key=move |e| keys(s, &e)>
            <style>{SMALL}{STILL}</style>
            <main node_ref=s.main style="flex: 1; min-width: 0; position: relative; overflow: hidden; display: flex; flex-direction: column">
                <Show when=phone>
                    <top::PhoneTop />
                </Show>
                <Show when=desk>
                    <top::DeskTop />
                </Show>
                <canvas::Canvas />
                <top::Tray />
                <Show when=phone>
                    <top::PhoneTools />
                </Show>
                <make::DeskForm />
                <top::SaidToast />
                <top::PopMenu />
                <canvas::Lifted />
            </main>
            <detail::Detail />
            <make::PhoneForm />
            <log::LogCard />
            <top::ToastAbove />
            {back_escapes(root, can_escape)}
            <BackKey />
        </Screen>
    }
}

/// Bố cục điện thoại: nút Back của Android đóng những thứ mở đè lên canvas mà không phải tấm trượt hay trang của kit.
/// Bố cục máy tính thì `back_escapes` đã lo.
#[component]
fn BackKey() -> impl IntoView {
    let s = State::here();
    s.phone.then(|| {
        view! {
            <Show when=move || s.edit_sec.with(Option::is_some)>{back_closes(move |()| s.end_section())}</Show>
            <Show when=move || s.edit_item.with(Option::is_some)>{back_closes(move |()| s.end_item())}</Show>
            <Show when=move || s.menu.with(Option::is_some)>{back_closes(move |()| s.menu.set(None))}</Show>
        }
    })
}

/// Theo dõi cỡ của cả màn và của khung nhìn vào canvas.
fn measure(s: State) {
    let size = |el: &web_sys::HtmlElement| Some((f64::from(el.offset_width()), f64::from(el.offset_height()))).filter(|(w, h)| *w > 0.0 && *h > 0.0);
    let set = |to: RwSignal<f64>, now: f64| {
        if to.get_untracked() != now {
            to.set(now);
        }
    };
    let read = move || {
        if let Some((w, h)) = s.main.get_untracked().and_then(|m| size(&m)) {
            set(s.w, w);
            set(s.h, h);
        }
    };
    let look = move || {
        if let Some(now) = s.view.get_untracked().and_then(|v| size(&v)).filter(|now| s.room.get_untracked() != *now) {
            s.room.set(now);
        }
    };
    Effect::new(move |_| {
        if let (Some(main), Some(view)) = (s.main.get(), s.view.get()) {
            read();
            look();
            on_resize(&main, read);
            on_resize(&view, look);
        }
    });
    // Lần xếp đầu tiên hiện ngay; từ lần sau camera mới bay và bong bóng mới lớn dần.
    s.later("glide", 1000, move || s.glide.set(true));
}

/// Vừa bắt đầu sửa tên section, ghi chú hay chú thích ảnh thì gõ được ngay.
fn follow_edits(s: State) {
    Effect::new(move |_| {
        let find = match (s.edit_item.get(), s.edit_sec.get()) {
            (Some(id), _) => format!("[data-thing=\"{id}\"] :is(textarea,input)"),
            (_, Some(_)) => "[data-keep] input[data-section-name]".to_owned(),
            _ => return,
        };
        s.later("type", 60, move || {
            if let Some(el) = s.main.get_untracked().and_then(|m| m.query_selector(&find).ok().flatten()) {
                focus_end(&el);
            }
        });
    });
}

/// Esc đóng từng thứ một, thứ mở sau đóng trước.
fn keys(s: State, e: &ev::KeyboardEvent) {
    if e.key() != "Escape" || half_typed(e) {
        return;
    }
    if s.log.with_untracked(Option::is_some) {
        s.end_log();
    } else if s.menu.with_untracked(Option::is_some) {
        s.menu.set(None);
        if let Some(from) = s.opener.try_update_value(Option::take).flatten() {
            focus_still(&from);
        }
    } else if s.edit_sec.with_untracked(Option::is_some) {
        s.end_section();
    } else if s.edit_item.with_untracked(Option::is_some) {
        s.end_item();
    } else if s.form.with_untracked(Option::is_some) {
        s.form.set(None);
    } else if s.sel.with_untracked(Option::is_some) {
        s.close();
    }
}
