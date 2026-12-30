//! Màn Board, dịch từ BoardScreen.dc.html của bản vẽ.
//!
//! | File | Phần việc |
//! |---|---|
//! | `state` | Đang mở gì, đang chọn gì. Khung app giữ, nên rời màn rồi quay lại vẫn còn |
//! | `bench` | Trạng thái, dữ liệu và chỗ đứng của mặt vẽ, dùng chung cho mọi file |
//! | `scene`, `history` | Các món đang thấy, bản tạm khi đang kéo hay gõ, hàng đợi ghi và hoàn tác |
//! | `ops`, `boards` | Thao tác trên món, trên board và thư mục |
//! | `gesture`, `draw`, `keys` | Chuột, ngón tay, nét vẽ, bàn phím |
//! | `palm` | Có bút ở gần thì bỏ qua lòng bàn tay; đếm các ngón đang chạm |
//! | `crop` | Cắt ảnh: giữ Ctrl kéo cạnh, hoặc bấm đúp |
//! | `arrow`, `place`, `stamps` | Mũi tên bám vào hình; món mới kéo từ khay ra hay kéo cho đúng cỡ; sticker |
//! | `canvas`, `bars`, `style_card`, `tray`, `dock`, `grid`, `side`, `task_side`, `menus`, `presets`, `export` | Từng vùng của màn hình |

mod arrow;
mod bars;
mod bench;
mod boards;
mod canvas;
mod crop;
mod dock;
mod draw;
mod export;
mod gesture;
mod grid;
mod history;
pub(crate) mod keys;
mod menus;
mod ops;
mod palm;
mod place;
mod presets;
mod scene;
mod side;
mod stamps;
mod state;
mod style_card;
mod task_side;
mod tray;

pub use keys::{KeyGroup, key_guide};
pub use state::{Fit, Form, Lifted, OpenMenu, Options, Page, Shelf, Shot, Side, Size, Sketch, State, Tool, Wheel};

use crate::export::Reach;
use crate::prelude::*;
use bars::ViewTools;
use bench::{Bench, name_of};
use blitz_core::wire::Go;
use keys::Cmd;

const TOAST_MS: u64 = 7000;
/// Mặt vẽ hẹp hơn chừng này thì góc của Zét đứng trên khay công cụ thay vì đứng cạnh.
const BESIDE: f64 = 860.0;

/// `corner` là góc của Zét, do khung app đưa vào vì khung chat nằm ở crate khác. Nó nhận bề cao phải nhường cho khay.
#[component]
pub fn BoardScreen(#[prop(optional)] corner: Option<fn(Signal<f64>) -> AnyView>) -> impl IntoView {
    // Không có khung app giữ trạng thái thì nó tự đứng riêng, để hẹn giờ và việc đang ghi vẫn chạy nốt sau khi rời màn.
    let st = use_context::<State>().unwrap_or_else(|| Owner::default().with(State::new));
    let b = st.bench(App::here(), Frame::here());
    provide_context(b);
    keys::clipboard(b);
    b.refit();
    hide_toast_in_time(b);
    // Nút hay ô vừa dùng có thể biến mất vì chính việc nó làm. Con trỏ rơi ra ngoài thì trả về màn, để phím tắt vẫn chạy.
    Effect::new(move |_| {
        b.page.track();
        b.side.track();
        b.menu.track();
        b.presets.track();
        b.export.track();
        b.naming.track();
        b.picked.track();
        b.write.track();
        b.tool.track();
        b.stay();
    });
    // Nơi khác gọi tới đúng một board, như widget "Board gần đây", hay Zét vừa vẽ xong một sơ đồ.
    Effect::new(move |_| {
        let Some(Go::Board { id, show }) = b.app.go.get() else { return };
        b.app.go.set(None);
        if b.app.peek(|d| d.boards.get(&id).is_some_and(|x| x.trashed.is_none())) {
            b.go_see(&id, &show);
        }
    });
    // Nhờ Zét vẽ mà không nói board nào thì là board đang mở.
    Effect::new(move |_| {
        let open = if b.page.get() == Page::Canvas { b.now.with(|n| n.as_ref().map(|n| n.id.clone())) } else { None };
        b.app.board.set(Some(open.unwrap_or_default()));
    });
    // Rời màn giữa lúc đang gõ hay đang kéo thì vẫn giữ chữ vừa gõ.
    on_cleanup(move || {
        b.drop_drag();
        b.end_writing();
        b.end_naming();
        b.flush();
        b.menu.set(None);
        b.presets.set(false);
        b.export.set(None);
        b.app.board.set(None);
    });
    let canvas = calc(move || b.page.get() == Page::Canvas);
    let grid = calc(move || !canvas.get());
    let dock = calc(move || b.phone || b.dock.get());
    let lift = calc(move || if canvas.get() && b.tight(BESIDE) { 114.0 } else { 0.0 });
    // Màn điện thoại không đủ chỗ cho khung chat cạnh board. Phím gõ trong khung chat không được thành phím tắt của Board.
    let corner = corner.filter(|_| !b.phone).map(|corner| {
        view! {
            <div data-ui="" on:keydown=|e: ev::KeyboardEvent| e.stop_propagation()>
                {corner(lift)}
            </div>
        }
    });
    view! {
        <Screen tab="board" root=b.root on_key=move |e| keys::keys(b, e)>
            <Show when=yes!(dock)>
                <dock::BoardDock />
            </Show>
            <main style="position: relative; flex: 1; min-width: 0; display: flex; flex-direction: column">
                <Show when=yes!(canvas)>
                    <CanvasTop />
                    <canvas::CanvasView />
                </Show>
                <Show when=yes!(grid)>
                    <grid::GridView />
                </Show>
                <dock::NoBoard />
                <SaidToast />
                {corner}
            </main>
            <side::SideView />
            <menus::MenuLayer />
            <presets::PresetLayer />
            <export::ExportLayer />
            {back_escapes(b.root, move || keys::can_escape(b))}
        </Screen>
    }
}

/// Thanh trên của mặt vẽ: tên board, đã lưu chưa, hoàn tác, làm lại và phóng to.
#[component]
fn CanvasTop() -> impl IntoView {
    let b = Bench::here();
    let phone = b.phone;
    let title = calc(move || b.now.with(|n| n.as_ref().map(name_of).unwrap_or_default()));
    let naming = calc(move || b.naming.with(Option::is_some));
    // Mặt vẽ hẹp thì chữ "Đã lưu" chỉ còn dấu tích, nhường chỗ cho tên board.
    let wordy = calc(move || !b.cramped(700.0));
    let saved = calc(move || b.saved.get() == t!("Đã lưu"));
    let any = calc(move || saved.get() || wordy.get() && !b.saved.with(|s| s.is_empty()));
    let (steps, some) = (b.can, calc(move || b.now.with(Option::is_some)));
    let dim = |on: bool| if on { "opacity: 1" } else { "opacity: 0.38" };
    let (size, glyph, join) = if phone { (44.0, 23.0, "") } else { (42.0, 21.0, "margin-left: -8px; ") };
    let undo = move || {
        view! {
            <span style=move || format!("display: flex; {}", dim(steps.get().0))>
                <IconButton icon="undo-2" label=t!("Hoàn tác") kind="plain" size=size glyph=glyph on_press=move |_| b.back() {..} data-keys=Cmd::Undo.keys() />
            </span>
            <span style=move || format!("display: flex; {join}{}", dim(steps.get().1))>
                <IconButton icon="redo-2" label=t!("Làm lại") kind="plain" size=size glyph=glyph on_press=move |_| b.forth() {..} data-keys=Cmd::Redo.keys() />
            </span>
        }
    };
    let body = move || {
        if phone {
            return view! {
                <Show when=yes!(saved)>
                    <span role="status" aria-label=t!("Đã lưu") title=t!("Đã lưu") style="flex: none; display: flex">
                        <Icon icon="check" size=18.0 stroke="var(--green)" w=3.4 />
                    </span>
                </Show>
                <Show when=yes!(some)>
                    <IconButton icon="layout-dashboard" label=t!("Thêm mẫu") kind="plain" size=size glyph=glyph on_press=move |_| b.open_presets() />
                </Show>
                <span style="flex: none; display: flex">{undo()}</span>
            }
            .into_any();
        }
        view! {
            <Show when=yes!(any)>
                <span role="status" aria-label=move || b.saved.get() style="display: flex; align-items: center; gap: 6px; margin-right: 6px; color: var(--ink-3); font-size: 14px; font-weight: 700">
                    <Show when=yes!(saved)>
                        <Icon icon="check" size=16.0 stroke="var(--green)" w=3.4 />
                    </Show>
                    <Show when=yes!(wordy)>
                        <span>{move || b.saved.get()}</span>
                    </Show>
                </span>
            </Show>
            {undo()}
            <BarLine />
            <Show when=move || some.get() && !b.cramped(650.0)>
                <IconButton icon="layout-dashboard" label=t!("Thêm mẫu") kind="box" size=44.0 glyph=20.0 on_press=move |_| b.open_presets() />
            </Show>
            <Show when=move || some.get() && b.can_export() && !b.cramped(760.0)>
                <IconButton icon="download" label=t!("Xuất ra file") kind="box" size=44.0 glyph=20.0 on_press=move |_| b.open_export(Reach::All) />
            </Show>
            <ViewTools />
        }
        .into_any()
    };
    view! {
        <div>
            <TopBar title=title title_on=naming on_title=move |_| b.press_name() compact=true phone=phone on_menu=if phone { On::from(move |_| b.nav.set(true)) } else { On::default() } on_fold=move |_| b.fold_dock()>
                {body()}
            </TopBar>
        </div>
    }
}

/// Mỗi câu báo hiện 7 giây.
fn hide_toast_in_time(b: Bench) {
    Effect::new(move |_| match b.app.said.with(|x| x.as_ref().map(|x| x.no)) {
        Some(no) => b.later("toast", TOAST_MS, move || {
            if b.app.said.with_untracked(|x| x.as_ref().is_some_and(|x| x.no == no)) {
                b.app.said.set(None);
            }
        }),
        None => b.never_mind("toast"),
    });
}

#[component]
fn SaidToast() -> impl IntoView {
    let b = Bench::here();
    let phone = b.phone;
    let shown = calc(move || b.app.said.with(Option::is_some));
    let text = calc(move || b.app.said.with(|x| x.as_ref().map(|x| x.text.clone()).unwrap_or_default()));
    let button = calc(move || b.app.said.with(|x| x.as_ref().and_then(|x| x.button.clone())));
    let undo = calc(move || button.with(|x| x.as_ref().is_some_and(|x| x.0 == t!("Hoàn tác"))));
    let more = calc(move || button.get().map(|x| x.0).filter(|label| label != t!("Hoàn tác")).unwrap_or_default());
    let press = move |_: ev::MouseEvent| {
        if let Some((_, run)) = button.get_untracked() {
            run.call(());
        }
    };
    let place = move || {
        let canvas = b.page.get() == Page::Canvas;
        let (side, z) = if phone { (10, 62) } else { (0, 6) };
        let low = match (phone, canvas) {
            (true, true) => side::toast_up(b),
            (true, false) => 20.0,
            (false, false) => 28.0,
            (false, true) if b.tool.get().has_options() => 196.0,
            (false, true) => 122.0,
        };
        format!("position: absolute; left: {side}px; right: {side}px; bottom: {low}px; z-index: {z}; display: flex; justify-content: center; pointer-events: none")
    };
    view! {
        <Show when=yes!(shown)>
            <div data-ui="" style=place>
                <div style="min-width: 0; max-width: 620px; pointer-events: auto; animation: bz-rise .22s ease">
                    <Toast phone=phone text=text undo=undo more=more on_undo=press on_more=press on_close=move |_| b.app.said.set(None) />
                </div>
            </div>
        </Show>
    }
}
