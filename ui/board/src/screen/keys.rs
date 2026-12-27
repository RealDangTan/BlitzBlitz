//! Bàn phím và bộ nhớ tạm của máy.

use super::bench::Bench;
use super::state::{Page, Side, Tool, Wheel};
use crate::dom::{element, focus};
use crate::prelude::*;
use ::parts::TaskPop;
use web_sys::ClipboardEvent;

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
    let k = key.to_lowercase();
    let cmd = e.ctrl_key() || e.meta_key();
    let in_field = typing(e.target());
    let at_root = b.root.get_untracked().is_some_and(|r| element(e.target()).is_some_and(|t| t.is_same_node(Some(&r))));
    let stop = || e.prevent_default();
    if cmd && k == "k" && !e.shift_key() && !e.alt_key() {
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
    // Đang mở bảng Task trên mặt vẽ thì chỉ còn hoàn tác và làm lại, để Delete không xóa mất thẻ nằm bên dưới.
    if b.has_card() && !(cmd && matches!(k.as_str(), "z" | "y")) {
        return;
    }
    let picked = b.picked.get_untracked();
    if cmd {
        match k.as_str() {
            "z" if e.shift_key() => b.forth(),
            "z" => b.back(),
            "y" => b.forth(),
            "d" => b.double(),
            "a" => b.select_all(),
            // Ctrl C và Ctrl V đi qua bộ nhớ tạm của máy, xem `clipboard`.
            _ => return,
        }
        stop();
        return;
    }
    if e.alt_key() {
        return;
    }
    let step = if e.shift_key() { 10.0 } else { 2.0 };
    let arrow = match key.as_str() {
        "ArrowLeft" => Some((-step, 0.0)),
        "ArrowRight" => Some((step, 0.0)),
        "ArrowUp" => Some((0.0, -step)),
        "ArrowDown" => Some((0.0, step)),
        _ => None,
    };
    match (key.as_str(), arrow) {
        (" ", _) if at_root => {
            stop();
            if !b.hand.get_untracked() {
                b.space.set_value(true);
                b.hand.set(true);
            }
            return;
        }
        ("Delete" | "Backspace", _) if !picked.is_empty() => {
            stop();
            b.remove(picked);
            return;
        }
        ("Enter", _) if at_root && picked.len() == 1 => {
            if b.peek(&picked[0]).is_some_and(|t| b.enter(&t)) {
                stop();
            }
            return;
        }
        (_, Some((x, y))) if at_root && !picked.is_empty() => {
            stop();
            b.nudge(x, y);
            return;
        }
        _ => {}
    }
    // Bấm lại công cụ đang cầm là thả nó ra, nên giữ phím không được tính là bấm nhiều lần.
    if e.repeat() {
        return;
    }
    let tool = match k.as_str() {
        "v" => Tool::Select,
        "p" => Tool::Pen,
        "n" => Tool::Note,
        "s" => Tool::Shape,
        "t" => Tool::Text,
        "a" => Tool::Arrow,
        "e" => Tool::Stamp,
        "i" => Tool::Image,
        "k" => Tool::Task,
        _ => return,
    };
    stop();
    b.take_tool(tool);
}

/// Còn thứ gì để Esc đóng không. Menu và thư viện mẫu thì đã tự nghe nút Back.
pub fn can_escape(b: Bench) -> bool {
    b.menu.with(Option::is_none)
        && !b.presets.get()
        && (!b.write.with(String::is_empty)
            || b.naming.with(Option::is_some)
            || b.pop.get() != TaskPop::Shut
            || !b.picked.with(Vec::is_empty)
            || b.tool.get() != Tool::Select
            || b.hand.get()
            || b.side.with(Option::is_some))
}

/// Esc lùi từng bước: menu, ô tìm, ô đang gõ, bảng Task, bảng kiểu hay vòng sticker, món đang chọn, rồi tới bảng ảnh.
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

/// Nhả phím cách, và Ctrl C, Ctrl V. Copy ghi chữ của món vào bộ nhớ tạm của máy, nên lần dán sau biết thứ mới nhất
/// là món trên board hay là ảnh vừa chụp ở app khác.
pub fn clipboard(b: Bench) {
    let release = move || {
        if b.space.get_value() {
            b.space.set_value(false);
            b.hand.set(false);
        }
    };
    let idle = move |e: &ClipboardEvent| b.page.get_untracked() == Page::Canvas && !b.presets.get_untracked() && !b.has_card() && !typing(e.target()) && !typing(document().active_element().map(Into::into));
    let copy = move |e: ClipboardEvent| {
        if !idle(&e) || b.picked.with_untracked(Vec::is_empty) {
            return;
        }
        b.copy();
        let words = b.clip.with_value(|c| c.0.iter().map(|t| t.words()).filter(|w| !w.trim().is_empty()).collect::<Vec<_>>().join("\n"));
        if let Some(data) = e.clipboard_data() {
            let _ = data.set_data("text/plain", if words.is_empty() { " " } else { &words });
            e.prevent_default();
        }
    };
    let paste = move |e: ClipboardEvent| {
        if !idle(&e) {
            return;
        }
        let files = crate::dom::files_in(e.clipboard_data().and_then(|d| d.files()));
        if !files.is_empty() {
            e.prevent_default();
            b.take_files(files, |b, pics| b.pictures(pics));
        } else if b.has_clip() {
            e.prevent_default();
            b.paste();
        }
    };
    let live = [
        window_event_listener(ev::keyup, move |e| {
            if e.key() == " " {
                release();
            }
        }),
        window_event_listener(ev::blur, move |_| release()),
        window_event_listener(ev::copy, copy),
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
