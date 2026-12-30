//! Bàn phím và bộ nhớ tạm của máy.

use super::bench::Bench;
use super::ops::Layer;
use super::state::{Page, Side, Tool, Wheel};
use crate::dom::{element, focus};
use crate::prelude::*;
use ::parts::TaskPop;
use kit::keys::{is, pressed};
use web_sys::ClipboardEvent;

/// Một việc có phím tắt trên mặt vẽ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Undo,
    Redo,
    Double,
    All,
    Gather,
    Ungroup,
    Tidy,
    Order(Layer),
    /// Thấy trọn mọi món, thấy trọn các món đang chọn, và về cỡ 100%.
    Whole,
    Picked,
    Real,
    In,
    Out,
    Hand,
    Take(Tool),
    /// Cầm luôn một hình, không qua thanh tùy chọn.
    Shape(&'static str),
}

/// Phím của từng việc, theo Figma khi Figma có. Một việc có nhiều phím thì phím đứng đầu là phím được nhắc trên màn hình.
/// Bộ nhớ tạm, Enter, Delete, phím cách và các mũi tên không nằm ở đây, vì chúng còn tùy con trỏ đang ở đâu.
const MAP: [(&str, Cmd); 38] = [
    ("Ctrl Z", Cmd::Undo),
    ("Ctrl Y", Cmd::Redo),
    ("Ctrl Shift Z", Cmd::Redo),
    ("Ctrl D", Cmd::Double),
    ("Ctrl A", Cmd::All),
    ("Ctrl G", Cmd::Gather),
    ("Ctrl Shift G", Cmd::Ungroup),
    ("Shift A", Cmd::Tidy),
    ("Ctrl ]", Cmd::Order(Layer::Up)),
    ("Ctrl [", Cmd::Order(Layer::Down)),
    ("]", Cmd::Order(Layer::Top)),
    ("[", Cmd::Order(Layer::Bottom)),
    ("Shift 1", Cmd::Whole),
    ("Shift 2", Cmd::Picked),
    ("Shift 0", Cmd::Real),
    ("Ctrl 0", Cmd::Real),
    ("+", Cmd::In),
    ("Shift +", Cmd::In),
    ("=", Cmd::In),
    ("Ctrl =", Cmd::In),
    ("Ctrl +", Cmd::In),
    ("Ctrl Shift +", Cmd::In),
    ("-", Cmd::Out),
    ("Ctrl -", Cmd::Out),
    ("H", Cmd::Hand),
    ("V", Cmd::Take(Tool::Select)),
    ("P", Cmd::Take(Tool::Pen)),
    ("N", Cmd::Take(Tool::Note)),
    ("S", Cmd::Take(Tool::Shape)),
    ("T", Cmd::Take(Tool::Text)),
    ("A", Cmd::Take(Tool::Arrow)),
    ("E", Cmd::Take(Tool::Stamp)),
    ("I", Cmd::Take(Tool::Image)),
    ("K", Cmd::Take(Tool::Task)),
    ("R", Cmd::Shape("rect")),
    ("O", Cmd::Shape("oval")),
    ("D", Cmd::Shape("diamond")),
    ("F", Cmd::Shape("frame")),
];

/// Phím xóa, viết như trong Cài đặt.
pub const DEL: &str = "Del";

impl Cmd {
    /// Phím được nhắc trên màn hình. Trống là việc này chưa có phím.
    pub fn keys(self) -> &'static str {
        MAP.iter().find(|(_, cmd)| *cmd == self).map_or("", |(keys, _)| keys)
    }

    /// Đi từng nấc, nên giữ phím là đi tiếp. Việc khác thì giữ phím chỉ tính một lần, kẻo công cụ vừa cầm lên lại bị thả ra.
    fn steps(self) -> bool {
        matches!(self, Cmd::Undo | Cmd::Redo | Cmd::In | Cmd::Out | Cmd::Order(Layer::Up | Layer::Down))
    }

    fn run(self, b: Bench) {
        let picked = b.picked.get_untracked();
        match self {
            Cmd::Undo => b.back(),
            Cmd::Redo => b.forth(),
            Cmd::Double => b.double(),
            Cmd::All => b.select_all(),
            Cmd::Gather if picked.len() > 1 => b.gather(),
            Cmd::Tidy if picked.len() > 1 => b.tidy(),
            Cmd::Gather | Cmd::Tidy => {}
            Cmd::Ungroup => {
                if let Some(frame) = b.peek_sel().and_then(|id| b.peek(&id)).filter(|t| t.what() == What::Frame) {
                    b.unframe(&frame.id);
                }
            }
            Cmd::Order(to) => b.order(&picked, to),
            Cmd::Whole => b.fit_all(),
            Cmd::Picked => b.fit_picked(),
            Cmd::Real => b.zoom_to(100.0, None),
            Cmd::In => b.zoom_step(true),
            Cmd::Out => b.zoom_step(false),
            Cmd::Hand => b.hand.update(|h| *h = !*h),
            Cmd::Take(tool) => b.take_tool(tool),
            Cmd::Shape(look) => b.take_shape(look),
        }
    }
}

/// Một nhóm phím tắt: tên nhóm, rồi tên từng việc kèm phím của nó.
pub type KeyGroup = (&'static str, Vec<(&'static str, &'static str)>);

/// Mọi phím tắt của mặt vẽ: công cụ, món đang chọn, mặt vẽ. Trang Phím tắt trong Cài đặt và tấm nhắc khi giữ Alt cùng đọc ở
/// đây.
pub fn key_guide() -> [KeyGroup; 3] {
    let row = |label: &'static str, cmd: Cmd| (label, cmd.keys());
    let mut tools = vec![row(t!("Chọn"), Cmd::Take(Tool::Select))];
    tools.extend(Tool::ALL.map(|(tool, _, label)| row(t!(label), Cmd::Take(tool))));
    tools.extend([
        row(t!("Chữ nhật"), Cmd::Shape("rect")),
        row(t!("Tròn"), Cmd::Shape("oval")),
        row(t!("Hình thoi, để hỏi"), Cmd::Shape("diamond")),
        row(t!("Khung gom đồ"), Cmd::Shape("frame")),
    ]);
    let items = vec![
        (t!("Sửa chữ, cắt ảnh, mở task"), "Enter"),
        row(t!("Nhân đôi"), Cmd::Double),
        (t!("Kéo ra một bản sao"), t!("Alt kéo")),
        row(t!("Đưa lên trên"), Cmd::Order(Layer::Up)),
        row(t!("Đưa xuống dưới"), Cmd::Order(Layer::Down)),
        row(t!("Lên trên cùng"), Cmd::Order(Layer::Top)),
        row(t!("Xuống dưới cùng"), Cmd::Order(Layer::Bottom)),
        row(t!("Gom vào khung"), Cmd::Gather),
        row(t!("Bỏ khung, giữ đồ"), Cmd::Ungroup),
        row(t!("Xếp ngay ngắn"), Cmd::Tidy),
        (t!("Dời từng chút"), "← ↑ ↓ →"),
        (t!("Xóa"), DEL),
    ];
    let ground = vec![
        row(t!("Hoàn tác"), Cmd::Undo),
        row(t!("Làm lại"), Cmd::Redo),
        ("Copy", "Ctrl C"),
        (t!("Cắt"), "Ctrl X"),
        (t!("Dán"), "Ctrl V"),
        row(t!("Chọn tất cả"), Cmd::All),
        row(t!("Xem toàn bộ nội dung"), Cmd::Whole),
        row(t!("Xem món đang chọn"), Cmd::Picked),
        row(t!("Về cỡ 100%"), Cmd::Real),
        row(t!("Phóng to"), Cmd::In),
        row(t!("Thu nhỏ"), Cmd::Out),
        (t!("Dời mặt vẽ"), t!("Space kéo")),
        (t!("Kéo mà không hút thẳng hàng"), t!("Ctrl kéo")),
    ];
    [(t!("Công cụ"), tools), (t!("Món đang chọn"), items), (t!("Mặt vẽ"), ground)]
}

/// Đang gõ vào một ô nào đó.
fn typing(target: Option<web_sys::EventTarget>) -> bool {
    use wasm_bindgen::JsCast;
    element(target).is_some_and(|t| matches!(t.tag_name().as_str(), "INPUT" | "TEXTAREA") || t.dyn_ref::<web_sys::HtmlElement>().is_some_and(|t| t.is_content_editable()))
}

pub fn keys(b: Bench, e: ev::KeyboardEvent) {
    // Phím đang thuộc về bộ gõ tiếng Việt.
    if e.is_composing() || e.key() == "Process" {
        return;
    }
    let key = e.key();
    // Thư viện mẫu che cả màn, nên phím tắt không được chạm tới board bên dưới.
    if b.presets.get_untracked() {
        if key == "Escape" {
            b.presets.set(false);
        }
        return;
    }
    if b.export.with_untracked(Option::is_some) {
        if key == "Escape" {
            b.shut_export();
        }
        return;
    }
    let now = pressed(&e);
    let hit = |keys: &str| now.as_deref().is_some_and(|now| is(now, keys));
    let in_field = typing(e.target());
    let at_root = b.root.get_untracked().is_some_and(|r| element(e.target()).is_some_and(|t| t.is_same_node(Some(&r))));
    // Menu nhắc phím ngay trên từng dòng, nên bấm phím lúc menu đang mở cũng là chọn xong.
    let stop = || {
        e.prevent_default();
        b.shut_menu();
    };
    if b.app.local.with_untracked(|l| hit(&l.keys.find)) {
        stop();
        b.find();
        return;
    }
    if key == "Enter" && b.touch && in_field && !b.write.with_untracked(String::is_empty) && element(e.target()).is_some_and(|t| t.tag_name() == "INPUT") {
        stop();
        b.end_writing();
        return;
    }
    if key == "Escape" {
        escape(b, &e);
        return;
    }
    if in_field || b.page.get_untracked() != Page::Canvas {
        return;
    }
    let cmd = MAP.iter().find(|(keys, _)| hit(keys)).map(|(_, cmd)| *cmd);
    // Đang mở bảng Task trên mặt vẽ thì chỉ còn hoàn tác và làm lại, để Delete không xóa mất thẻ nằm bên dưới.
    if b.has_card() && !matches!(cmd, Some(Cmd::Undo | Cmd::Redo)) {
        return;
    }
    // Phím tắt dùng được ngay với nét vừa viết, như Ctrl A.
    b.dry();
    if let Some(cmd) = cmd {
        stop();
        if !e.repeat() || cmd.steps() {
            cmd.run(b);
        }
        return;
    }
    // Ctrl C, Ctrl X và Ctrl V đi qua bộ nhớ tạm của máy, xem `clipboard`.
    if e.ctrl_key() || e.meta_key() {
        return;
    }
    let picked = b.picked.get_untracked();
    let step = if e.shift_key() { 10.0 } else { 2.0 };
    let arrow = match key.as_str() {
        // Alt kèm mũi tên hay phím cách là phím của Windows.
        _ if e.alt_key() => None,
        "ArrowLeft" => Some((-step, 0.0)),
        "ArrowRight" => Some((step, 0.0)),
        "ArrowUp" => Some((0.0, -step)),
        "ArrowDown" => Some((0.0, step)),
        _ => None,
    };
    match (key.as_str(), arrow) {
        (" ", _) if at_root && !e.alt_key() => {
            stop();
            if !b.hand.get_untracked() {
                b.space.set_value(true);
                b.hand.set(true);
            }
        }
        ("Delete" | "Backspace", _) if !picked.is_empty() => {
            stop();
            b.remove(picked);
        }
        ("Enter", _) if at_root && picked.len() == 1 => {
            if b.is_cropping() {
                b.end_crop();
                stop();
            } else if b.peek(&picked[0]).is_some_and(|t| b.enter(&t)) {
                stop();
            }
        }
        (_, Some((x, y))) if at_root && !picked.is_empty() => {
            stop();
            b.nudge(x, y);
        }
        _ => {}
    }
}

/// Còn thứ gì để Esc đóng không. Menu, thư viện mẫu và bảng xuất file thì đã tự nghe nút Back.
pub fn can_escape(b: Bench) -> bool {
    b.menu.with(Option::is_none)
        && !b.presets.get()
        && b.export.with(Option::is_none)
        && (!b.write.with(String::is_empty)
            || b.naming.with(Option::is_some)
            || b.pop.get() != TaskPop::Shut
            || !b.picked.with(Vec::is_empty)
            || b.tool.get() != Tool::Select
            || b.hand.get()
            || b.side.with(Option::is_some))
}

/// Esc lùi từng bước: menu, ô tìm, ô đang gõ, bảng Task, bảng kiểu, cắt ảnh hay vòng sticker, món đang chọn, rồi tới bảng ảnh.
fn escape(b: Bench, e: &ev::KeyboardEvent) {
    // Đang kéo dở thì Esc bỏ lần kéo đó.
    if b.drag.with_value(Option::is_some) {
        b.drop_drag();
        return;
    }
    let searching = b.search.get_untracked().zip(element(e.target())).is_some_and(|(s, t)| t.is_same_node(Some(&s)));
    if b.menu.with_untracked(Option::is_some) {
        b.menu.set(None);
        b.stay();
    } else if searching {
        b.q.set(String::new());
        if let Some(root) = b.root.get_untracked() {
            focus(&root);
        }
    } else if !b.write.with_untracked(String::is_empty) {
        b.end_writing();
    } else if b.naming.with_untracked(Option::is_some) {
        b.end_naming();
    } else if b.pop.get_untracked() != TaskPop::Shut {
        b.pop.set(TaskPop::Shut);
    } else if b.side.with_untracked(|s| s.as_ref().is_some_and(Side::is_task)) {
        b.close_side();
    } else if b.styling.get_untracked() {
        b.styling.set(false);
    } else if b.is_cropping() {
        b.end_crop();
    } else if b.tool.get_untracked() == Tool::Stamp && b.wheel.get_untracked() != Wheel::Shut {
        b.wheel.set(Wheel::Shut);
    } else if !b.picked.with_untracked(Vec::is_empty) || b.tool.get_untracked() != Tool::Select || b.hand.get_untracked() {
        b.show_hook(None);
        b.let_go();
        b.tool.set(Tool::Select);
        b.hand.set(false);
    } else if b.side.with_untracked(Option::is_some) {
        b.close_side();
    }
}

/// Nhả phím cách, giữ Ctrl để cắt ảnh, và Ctrl C, Ctrl X, Ctrl V. Copy ghi chữ của món vào bộ nhớ tạm của máy, nên lần dán
/// sau biết thứ mới nhất là món trên board hay là ảnh vừa chụp ở app khác.
pub fn clipboard(b: Bench) {
    let release = move || {
        if b.space.get_value() {
            b.space.set_value(false);
            b.hand.set(false);
        }
    };
    let idle = move |e: &ClipboardEvent| b.page.get_untracked() == Page::Canvas && !b.presets.get_untracked() && b.export.with_untracked(Option::is_none) && !b.has_card() && !typing(e.target()) && !typing(document().active_element().map(Into::into));
    let copy = move |e: ClipboardEvent| {
        if !idle(&e) || b.picked.with_untracked(Vec::is_empty) {
            return;
        }
        b.shut_menu();
        b.copy();
        let words = b.clip.with_value(|c| c.0.iter().map(|t| t.words()).filter(|w| !w.trim().is_empty()).collect::<Vec<_>>().join("\n"));
        if let Some(data) = e.clipboard_data() {
            let _ = data.set_data("text/plain", if words.is_empty() { " " } else { &words });
            e.prevent_default();
        }
        if e.type_() == "cut" {
            b.remove(b.picked.get_untracked());
        }
    };
    let paste = move |e: ClipboardEvent| {
        if !idle(&e) {
            return;
        }
        b.shut_menu();
        let files = crate::dom::files_in(e.clipboard_data().and_then(|d| d.files()));
        if !files.is_empty() {
            e.prevent_default();
            b.take_files(files, |b, pics| b.pictures(pics));
        } else if b.has_clip() {
            e.prevent_default();
            b.paste();
        }
    };
    let ctrl = move |key: &str, down: bool| {
        if matches!(key, "Control" | "Meta") && b.ctrl.get_untracked() != down {
            b.ctrl.set(down);
        }
    };
    let live = [
        window_event_listener(ev::keydown, move |e| ctrl(&e.key(), true)),
        window_event_listener(ev::keyup, move |e| {
            ctrl(&e.key(), false);
            if e.key() == " " {
                release();
            }
        }),
        window_event_listener(ev::blur, move |_| {
            ctrl("Control", false);
            release();
        }),
        window_event_listener(ev::copy, copy),
        window_event_listener(ev::cut, copy),
        window_event_listener(ev::paste, paste),
    ];
    on_cleanup(move || live.into_iter().for_each(WindowListenerHandle::remove));
}

/// Task của bảng chi tiết đang mở.
pub fn detail_task(b: Bench) -> Option<Id> {
    b.side.with(|s| match s {
        Some(Side::Detail(id)) => Some(id.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_does_one_thing() {
        for (i, (keys, _)) in MAP.iter().enumerate() {
            assert!(!MAP[..i].iter().any(|(had, _)| had == keys), "{keys} có hai việc");
        }
    }

    #[test]
    fn everything_in_the_guide_has_a_key() {
        for (group, rows) in key_guide() {
            assert!(rows.iter().all(|(label, keys)| !label.is_empty() && !keys.is_empty()), "{group}");
        }
    }
}
