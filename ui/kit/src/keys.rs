//! Phím tắt: đọc tổ hợp vừa bấm, và nhắc phím trên màn hình khi giữ Alt.

use leptos::ev;
use leptos::prelude::*;

/// Phím vừa bấm, tách khỏi trình duyệt để thử được.
#[derive(Clone, Copy, Default)]
struct Hit<'a> {
    key: &'a str,
    code: &'a str,
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
}

/// Tổ hợp vừa bấm, viết như trong Cài đặt: `Ctrl Alt N`. `None` khi mới giữ phím phụ, hoặc phím đang thuộc về bộ gõ.
pub fn pressed(e: &ev::KeyboardEvent) -> Option<String> {
    let (key, code) = (e.key(), e.code());
    // Người dùng Mac bấm Command ở chỗ người khác bấm Ctrl. Phần nền cũng hiểu như vậy (`shell/src/keys.rs`).
    let mac = crate::bridge::is_mac();
    let (ctrl, win) = if mac { (e.ctrl_key() || e.meta_key(), false) } else { (e.ctrl_key(), e.meta_key()) };
    combo(Hit { key: &key, code: &code, ctrl, alt: e.alt_key(), shift: e.shift_key(), win })
}

/// Tên của phím như in trên bàn phím của máy này.
pub fn cap(name: &str) -> &str {
    match name {
        "Ctrl" if crate::bridge::is_mac() => "⌘",
        "Alt" if crate::bridge::is_mac() => "⌥",
        other => other,
    }
}

/// `now` có phải là phím tắt `keys` không. Đang giữ Alt để xem phím mà bấm luôn thì cũng tính.
pub fn is(now: &str, keys: &str) -> bool {
    now == keys || now.strip_prefix("Alt ") == Some(keys)
}

fn combo(hit: Hit) -> Option<String> {
    if matches!(hit.key, "Control" | "Alt" | "AltGraph" | "Shift" | "Meta" | "Tab" | "Dead" | "Process" | "Unidentified") {
        return None;
    }
    // Chữ, số và ngoặc vuông lấy theo vị trí phím: bàn phím tiếng Việt gõ ra ký tự khác với chữ in trên phím.
    let on_cap = match hit.code {
        "BracketLeft" => Some("["),
        "BracketRight" => Some("]"),
        code => code.strip_prefix("Key").or_else(|| code.strip_prefix("Digit")).filter(|c| c.len() == 1),
    };
    let name = match hit.key {
        _ if on_cap.is_some() => on_cap.unwrap_or_default().to_owned(),
        " " => "Space".into(),
        "ArrowUp" => "↑".into(),
        "ArrowDown" => "↓".into(),
        "ArrowLeft" => "←".into(),
        "ArrowRight" => "→".into(),
        "Delete" => "Del".into(),
        k if k.chars().count() == 1 => k.to_uppercase(),
        k => k.to_owned(),
    };
    let held = [(hit.ctrl, "Ctrl"), (hit.alt, "Alt"), (hit.shift, "Shift"), (hit.win, "Win")];
    let mut parts: Vec<&str> = held.into_iter().filter(|(on, _)| *on).map(|(_, name)| name).collect();
    parts.push(&name);
    Some(parts.join(" "))
}

/// Giữ Alt thì mọi nút có `data-keys` hiện phím tắt của nó; hình của mẩu nhắc nằm trong `app.css`. Khung app gọi một lần, ở
/// máy có bàn phím.
///
/// Trạng thái là `data-alt` trên trang: trống là đang nhắc, `used` là Alt vẫn giữ nhưng tay đã làm việc khác, như kéo để
/// nhân đôi.
pub fn watch_alt() {
    let mark = |to: Option<&str>| {
        if let Some(root) = document().document_element() {
            let _ = match to {
                Some(to) => root.set_attribute("data-alt", to),
                None => root.remove_attribute("data-alt"),
            };
        }
    };
    let used = move || {
        if document().document_element().is_some_and(|r| r.has_attribute("data-alt")) {
            mark(Some("used"));
        }
    };
    let down = window_event_listener(ev::keydown, move |e| {
        if e.key() != "Alt" {
            used();
            return;
        }
        // Không chặn thì nhấn rồi thả Alt là Windows đưa bàn phím sang menu của cửa sổ, và phím bấm sau đó bị mất.
        e.prevent_default();
        if !(e.repeat() || e.ctrl_key() || e.shift_key() || e.meta_key()) {
            mark(Some(""));
        }
    });
    let up = window_event_listener(ev::keyup, move |e| {
        if e.key() == "Alt" {
            e.prevent_default();
            mark(None);
        }
    });
    // Alt Tab sang app khác thì không có lần thả phím nào báo về.
    let away = window_event_listener(ev::blur, move |_| mark(None));
    let press = window_event_listener(ev::pointerdown, move |_| used());
    // App sống tới đâu thì nghe tới đó.
    std::mem::forget((down, up, away, press));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_combo_reads_like_the_keys_on_the_board() {
        let held = Hit { ctrl: true, alt: true, ..Hit::default() };
        assert_eq!(combo(Hit { key: "n", code: "KeyN", ..held }).as_deref(), Some("Ctrl Alt N"));
        // Bàn phím tiếng Việt: phím số 1 gõ ra "ă", phím ] gõ ra "ơ".
        assert_eq!(combo(Hit { key: "ă", code: "Digit1", ctrl: true, ..Hit::default() }).as_deref(), Some("Ctrl 1"));
        assert_eq!(combo(Hit { key: "ơ", code: "BracketRight", ctrl: true, ..Hit::default() }).as_deref(), Some("Ctrl ]"));
        assert_eq!(combo(Hit { key: "ArrowUp", code: "ArrowUp", shift: true, ..held }).as_deref(), Some("Ctrl Alt Shift ↑"));
        assert_eq!(combo(Hit { key: " ", code: "Space", ctrl: true, ..Hit::default() }).as_deref(), Some("Ctrl Space"));
        assert_eq!(combo(Hit { key: "F9", code: "F9", win: true, ..Hit::default() }).as_deref(), Some("Win F9"));
        assert_eq!(combo(Hit { key: "/", code: "Slash", ctrl: true, ..Hit::default() }).as_deref(), Some("Ctrl /"));
    }

    #[test]
    fn holding_only_ctrl_waits_for_the_rest() {
        assert_eq!(combo(Hit { key: "Control", code: "ControlLeft", ctrl: true, ..Hit::default() }), None);
        assert_eq!(combo(Hit { key: "Process", code: "KeyA", ..Hit::default() }), None);
    }

    #[test]
    fn a_key_still_works_while_alt_shows_the_hints() {
        assert!(is("S", "S") && is("Alt S", "S") && is("Alt Shift 1", "Shift 1"));
        assert!(!is("Ctrl S", "S") && !is("Ctrl Alt S", "S"));
    }
}
