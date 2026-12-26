//! Từ PhotoViewer.dc.html của bản vẽ: xem một ảnh cho to, phủ cả cửa sổ. Lăn chuột hay chụm hai ngón để phóng, kéo để dời,
//! bấm đúp để phóng nhanh, bấm ra ngoài ảnh hay Esc để đóng.

use crate::prelude::*;
use blitz_core::Spot;
use kit::geo::{Camera, wheel_zoom};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

/// Phóng to nhất, phần trăm so với lúc ảnh vừa khung.
const MOST: f64 = 1000.0;
/// Bấm đúp thì phóng tới đây.
const CLOSE_UP: f64 = 250.0;
/// Một lần bấm cộng hay trừ thì nhân hay chia chừng này.
const STEP: f64 = 1.5;
/// Ngón tay hay chuột đi quá chừng này thì là kéo, không phải bấm.
const SLACK: f64 = 6.0;

#[component]
pub fn PhotoViewer(
    #[prop(into)] src: Signal<String>,
    /// Tên ảnh, hiện ở thanh trên.
    #[prop(into, optional)]
    label: Signal<String>,
    #[prop(into, optional)] on_close: On<()>,
    /// Có hàm này thì hiện nút "Bỏ ảnh".
    #[prop(into, optional)]
    on_remove: On,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let stage = NodeRef::<html::Div>::new();
    let shot = NodeRef::<html::Div>::new();
    let ratio = RwSignal::new(1.0);
    let view = RwSignal::new(Camera::default());
    // Các ngón (hay chuột) đang giữ trên khung: id và chỗ hiện tại.
    let fingers = StoredValue::new(Vec::<(i32, f64, f64)>::new());
    let from = StoredValue::new((0.0, 0.0));
    let moved = StoredValue::new(false);

    Effect::new(move |_| {
        if let Some(d) = dialog.get().filter(|d| !d.open()) {
            let _ = d.show_modal();
            // Không để con trỏ rơi vào nút đầu tiên, kẻo một phím Enter là bỏ mất ảnh.
            let _ = d.focus();
        }
    });
    // Khung chỉ báo đóng một lần, dù do nút ở đây hay do trình duyệt tự đóng.
    let told = StoredValue::new(false);
    let tell = move || {
        if told.try_update_value(|t| std::mem::replace(t, true)) == Some(false) {
            on_close.call(());
        }
    };
    // `close` của trình duyệt trả con trỏ về chỗ cũ. `on:close` thì tới trễ một nhịp, đợi nó là khung chớp mất rồi mới
    // chạy đường ra, nên báo luôn ở đây.
    let shut = move || {
        if let Some(d) = dialog.get_untracked() {
            d.close();
        }
        tell();
    };
    back_closes(move |()| shut());

    // Đặt khung nhìn, giữ cho ảnh không trôi khỏi khung.
    let set = move |to: Camera| {
        let (Some(s), Some(p)) = (stage.get_untracked(), shot.get_untracked()) else { return };
        let k = to.zoom / 100.0;
        let limit = |side: i32, room: i32| ((f64::from(side) * k - f64::from(room)) / 2.0).max(0.0);
        let (x, y) = (limit(p.offset_width(), s.client_width()), limit(p.offset_height(), s.client_height()));
        view.set(Camera { zoom: to.zoom, pan: Spot { x: to.pan.x.clamp(-x, x), y: to.pan.y.clamp(-y, y) } });
    };
    // Một chỗ trên màn hình, tính từ giữa khung là gốc của phép phóng.
    let middle = move |x: f64, y: f64| {
        stage.get_untracked().map(|s| s.get_bounding_client_rect()).map_or(Spot::default(), |r| Spot { x: x - r.left() - r.width() / 2.0, y: y - r.top() - r.height() / 2.0 })
    };
    let zoom_at = move |zoom: f64, at: Spot| set(view.get_untracked().zoomed(zoom.clamp(100.0, MOST), at));
    let zoom_by = move |k: f64| zoom_at(view.get_untracked().zoom * k, Spot::default());
    let pan_by = move |dx: f64, dy: f64| {
        let c = view.get_untracked();
        set(Camera { pan: Spot { x: c.pan.x + dx, y: c.pan.y + dy }, ..c });
    };

    // Bánh lăn phải tự gắn, vì trình duyệt chỉ cho chặn cuộn trang khi khai rõ.
    let wheeling = StoredValue::new_local(None::<Closure<dyn Fn(web_sys::WheelEvent)>>);
    Effect::new(move |_| {
        let Some(el) = stage.get() else { return };
        let roll = Closure::<dyn Fn(web_sys::WheelEvent)>::new(move |e: web_sys::WheelEvent| {
            e.prevent_default();
            e.stop_propagation();
            let (x, y) = wheel_step(&e);
            if e.shift_key() || x.abs() > y.abs() {
                pan_by(-x - if e.shift_key() { y } else { 0.0 }, 0.0);
            } else {
                let zoom = view.get_untracked().zoom * wheel_zoom(y, e.ctrl_key() || e.meta_key());
                zoom_at(zoom, middle(e.client_x().into(), e.client_y().into()));
            }
        });
        let how = web_sys::AddEventListenerOptions::new();
        how.set_passive(false);
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options("wheel", roll.as_ref().unchecked_ref(), &how);
        wheeling.set_value(Some(roll));
    });

    let lift = move |e: ev::PointerEvent| fingers.update_value(|f| f.retain(|f| f.0 != e.pointer_id()));
    let down = move |e: ev::PointerEvent| {
        if e.button() != 0 {
            return;
        }
        let (id, x, y) = (e.pointer_id(), f64::from(e.client_x()), f64::from(e.client_y()));
        fingers.update_value(|f| {
            f.retain(|f| f.0 != id);
            f.push((id, x, y));
        });
        if fingers.with_value(Vec::len) == 1 {
            from.set_value((x, y));
            moved.set_value(false);
        }
    };
    let drag = move |e: ev::PointerEvent| {
        // Chuột đã nhả ở ngoài khung mà khung không hay.
        if e.buttons() == 0 {
            lift(e);
            return;
        }
        let (id, x, y) = (e.pointer_id(), f64::from(e.client_x()), f64::from(e.client_y()));
        let old = fingers.get_value();
        let Some(i) = old.iter().position(|f| f.0 == id) else { return };
        if !moved.get_value() {
            let start = from.get_value();
            if old.len() == 1 && (x - start.0).hypot(y - start.1) < SLACK {
                return;
            }
            moved.set_value(true);
            // Giữ lấy ngón, để kéo ra ngoài khung vẫn còn theo được.
            if let Some(s) = stage.get_untracked() {
                let _ = s.set_pointer_capture(id);
            }
        }
        let mut now = old.clone();
        now[i] = (id, x, y);
        match (&old[..], &now[..]) {
            ([_], [_]) => pan_by(x - old[i].1, y - old[i].2),
            // Hai ngón: vừa dời vừa phóng, điểm giữa hai ngón đứng yên trên ảnh.
            ([a, b], [c, d]) => {
                let mid = |p: &(i32, f64, f64), q: &(i32, f64, f64)| ((p.1 + q.1) / 2.0, (p.2 + q.2) / 2.0);
                let wide = |p: &(i32, f64, f64), q: &(i32, f64, f64)| (p.1 - q.1).hypot(p.2 - q.2).max(20.0);
                let (was, is) = (mid(a, b), mid(c, d));
                pan_by(is.0 - was.0, is.1 - was.1);
                zoom_at(view.get_untracked().zoom * wide(c, d) / wide(a, b), middle(is.0, is.1));
            }
            _ => {}
        }
        fingers.set_value(now);
    };
    // Bấm ra ngoài ảnh thì đóng. Trừ lần bấm thứ hai của một cú bấm đúp vào ảnh nhỏ, vừa mở khung này ra.
    let tap = move |e: ev::MouseEvent| {
        if !moved.get_value() && e.detail() < 2 && e.target() == e.current_target() {
            shut();
        }
    };
    let double = move |e: ev::MouseEvent| {
        let to = if view.get_untracked().zoom > 100.0 { 100.0 } else { CLOSE_UP };
        zoom_at(to, middle(e.client_x().into(), e.client_y().into()));
    };
    let keys = move |e: ev::KeyboardEvent| {
        // Phím nào cũng dừng ở đây, để trang và màn bên dưới không làm gì theo.
        e.stop_propagation();
        match e.key().as_str() {
            "Escape" => shut(),
            "+" | "=" => zoom_by(STEP),
            "-" => zoom_by(1.0 / STEP),
            "0" => set(Camera::default()),
            "ArrowLeft" => pan_by(80.0, 0.0),
            "ArrowRight" => pan_by(-80.0, 0.0),
            "ArrowUp" => pan_by(0.0, 80.0),
            "ArrowDown" => pan_by(0.0, -80.0),
            _ => return,
        }
        e.prevent_default();
    };
    // Cú bấm, cú dán, file thả vào cũng vậy: khung này nằm trong trang mô tả.
    let ignore_drag = |e: ev::DragEvent| {
        e.prevent_default();
        e.stop_propagation();
    };

    let percent = calc(move || view.with(|v| v.zoom.round()));
    // Ảnh vừa khung: rộng bằng khung, hoặc hẹp hơn để chiều cao cũng vừa.
    let fitted = move || {
        let (r, c) = (ratio.get(), view.get());
        format!(
            "flex: none; width: min(100cqw, {:.2}cqh); aspect-ratio: {r}; overflow: hidden; transform: translate({}px, {}px) scale({}); color-scheme: light; background: var(--paper)",
            r * 100.0,
            c.pan.x,
            c.pan.y,
            c.zoom / 100.0
        )
    };
    view! {
        <div>
        <dialog
            node_ref=dialog
            tabindex="-1"
            aria-label=t!("Xem ảnh")
            on:close=move |_| tell()
            on:keydown=keys
            on:click=|e: ev::MouseEvent| e.stop_propagation()
            on:pointerdown=|e: ev::PointerEvent| e.stop_propagation()
            on:contextmenu=|e: ev::MouseEvent| e.stop_propagation()
            on:paste=|e: ev::ClipboardEvent| e.stop_propagation()
            on:dragover=ignore_drag
            on:drop=ignore_drag
            style="position: fixed; inset: 0; width: 100%; height: 100%; max-width: none; max-height: none; margin: 0; padding: 0; border: 0; outline: 0; box-sizing: border-box; overflow: hidden; color-scheme: dark; background: var(--dock); color: var(--ink); cursor: default; user-select: none; -webkit-user-select: none; font: 700 15px/1.35 Nunito, sans-serif; animation: bz-fade .18s ease"
        >
            <div style="height: 100%; box-sizing: border-box; padding: var(--safe-top, env(safe-area-inset-top, 0px)) 0 var(--safe-bottom, env(safe-area-inset-bottom, 0px)); display: flex; flex-direction: column">
                <div style="flex: none; min-height: 66px; box-sizing: border-box; padding: 8px 10px 8px 18px; display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 10px">
                    <span style="flex: 1 1 120px; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 800; color: var(--ink-2)">
                        <span>{txt!(label)}</span>
                    </span>
                    <Show when=move || on_remove.is_set()>
                        <Button label=t!("Bỏ ảnh") kind="soft" icon="trash-2" on_press=on_remove />
                    </Show>
                    <ZoomControl zoom=percent on_in=move |_| zoom_by(STEP) on_out=move |_| zoom_by(1.0 / STEP) />
                    <IconButton icon="x" label=t!("Đóng") size=46.0 glyph=22.0 w=2.8 on_press=move |_| shut() />
                </div>
                <div
                    node_ref=stage
                    on:pointerdown=down
                    on:pointermove=drag
                    on:pointerup=lift
                    on:pointercancel=lift
                    on:click=tap
                    on:dblclick=double
                    style="flex: 1; min-height: 0; overflow: hidden; container-type: size; display: flex; align-items: center; justify-content: center; touch-action: none; cursor: grab"
                >
                    <div node_ref=shot style=fitted>
                        <Photo src=src label=label height="100%" contain=true on_ratio=move |r| ratio.set(r) />
                    </div>
                </div>
            </div>
        </dialog>
        </div>
    }
}
