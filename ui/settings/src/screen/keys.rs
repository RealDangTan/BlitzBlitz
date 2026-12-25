//! Trang Phím tắt.

use super::ui::{Card, Ui};
use crate::prelude::*;
use blitz_core::wire::Keys;

/// Những phím dùng được cả khi đang ở app khác.
const EVERYWHERE: [Key; 4] = [Key::Add, Key::Voice, Key::Bar, Key::Note];
const ALL: [Key; 6] = [Key::Add, Key::Voice, Key::Bar, Key::Note, Key::InAdd, Key::Find];

/// Phím của các bút trên Board. Chỉ để xem.
pub const ON_BOARD: [(&str, &str); 8] = [
    (vi!("Chọn"), "V"),
    (vi!("Bút"), "P"),
    (vi!("Ghi chú"), "N"),
    (vi!("Hình"), "S"),
    (vi!("Chữ"), "T"),
    (vi!("Mũi tên"), "A"),
    (vi!("Ảnh"), "I"),
    ("Task", "K"),
];

impl Key {
    fn name(self) -> &'static str {
        match self {
            Key::Add => t!("Thêm task"),
            Key::Voice => t!("Nói để thêm task"),
            Key::Bar => t!("Mở thanh widget"),
            Key::Note => t!("Ghi chú dán mới"),
            Key::InAdd => t!("Thêm task khi đang ở màn Tasks"),
            Key::Find => t!("Tìm trong Tasks và Board"),
        }
    }

    fn note(self) -> &'static str {
        match self {
            Key::Add => t!("Ô thêm nhanh hiện ra giữa màn hình"),
            Key::Bar => t!("Thay cho việc đưa chuột vào góc"),
            _ => "",
        }
    }

    fn of(self, keys: &Keys) -> &str {
        match self {
            Key::Add => &keys.add,
            Key::Voice => &keys.voice,
            Key::Bar => &keys.bar,
            Key::Note => &keys.note,
            Key::InAdd => &keys.inadd,
            Key::Find => &keys.find,
        }
    }

    fn set(self, keys: &mut Keys, combo: String) {
        *match self {
            Key::Add => &mut keys.add,
            Key::Voice => &mut keys.voice,
            Key::Bar => &mut keys.bar,
            Key::Note => &mut keys.note,
            Key::InAdd => &mut keys.inadd,
            Key::Find => &mut keys.find,
        } = combo;
    }
}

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

/// `Ctrl Alt N`, viết như phần nền đọc. `None` khi mới giữ phím phụ.
fn combo(hit: Hit) -> Option<String> {
    if matches!(hit.key, "Control" | "Alt" | "AltGraph" | "Shift" | "Meta" | "Tab" | "Dead" | "Process" | "Unidentified") {
        return None;
    }
    // Chữ và số lấy theo vị trí phím: Ctrl Alt làm bàn phím tiếng Việt gõ ra ký tự khác với chữ in trên phím.
    let on_cap = hit.code.strip_prefix("Key").or_else(|| hit.code.strip_prefix("Digit")).filter(|c| c.len() == 1);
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

/// Vì sao chưa dùng được tổ hợp này.
fn refuse(keys: &Keys, key: Key, now: &str) -> Option<String> {
    let used = ALL.into_iter().find(|k| *k != key && k.of(keys) == now);
    if let Some(used) = used {
        return Some(t!("{} đang dùng cho “{}”. Thử phím khác nhé", now.replace(' ', " + "), used.name()));
    }
    let held = now.split(' ').any(|p| ["Ctrl", "Alt", "Win"].contains(&p));
    (key != Key::InAdd && !held).then(|| t!("Phím dùng ở mọi nơi cần có Ctrl hoặc Alt").into())
}

impl Ui {
    pub fn keys(self) -> Vec<Card> {
        let line = |k: Key| Line::new(k.name(), [self.key(k)]).note(k.note());
        let esc = Ctl { kind: "keys", what: t!("Đóng bảng đang mở").into(), keys: "Esc".into(), fixed: true, ..Ctl::default() };
        vec![
            Card::new(t!("Dùng được cả khi đang ở app khác"), EVERYWHERE.map(line)),
            Card::new(t!("Trong BlitzBlitz"), [line(Key::InAdd), line(Key::Find), Line::new(t!("Đóng bảng đang mở"), [esc])]),
        ]
    }

    fn key(self, k: Key) -> Ctl {
        let listening = self.st.listen.get() == Some(k);
        let press = move |_: ev::MouseEvent| self.st.listen.set((!listening).then_some(k));
        Ctl {
            kind: "keys",
            what: k.name().into(),
            keys: self.app.local.with(|l| k.of(&l.keys).to_owned()),
            listening,
            grab: true,
            press: press.into(),
            on_key: On::from(move |e| self.hear(k, &e)),
            ..Ctl::default()
        }
    }

    fn hear(self, k: Key, e: &ev::KeyboardEvent) {
        e.prevent_default();
        e.stop_propagation();
        let (key, code) = (e.key(), e.code());
        if key == "Escape" {
            self.st.listen.set(None);
            return;
        }
        let hit = Hit { key: &key, code: &code, ctrl: e.ctrl_key(), alt: e.alt_key(), shift: e.shift_key(), win: e.meta_key() };
        let Some(now) = combo(hit) else { return };
        let old = self.app.local.with_untracked(|l| l.keys.clone());
        if let Some(why) = refuse(&old, k, &now) {
            self.app.say(why);
            return;
        }
        self.st.listen.set(None);
        self.say_keys(t!("Đã đổi phím {}", k.name()), old);
        // Windows không cho dùng phím này thì `set_local` báo thay cho câu trên.
        self.app.set_local(|l| k.set(&mut l.keys, now));
    }

    pub fn can_reset(self) -> bool {
        self.st.page.get() == Some(Tab::Keys) && self.app.local.with(|l| l.keys != Keys::default())
    }

    pub fn reset_keys(self) {
        let old = self.app.local.with_untracked(|l| l.keys.clone());
        self.st.listen.set(None);
        self.say_keys(t!("Đã đưa phím tắt về như lúc đầu").into(), old);
        self.app.set_local(|l| l.keys = Keys::default());
    }

    fn say_keys(self, said: String, old: Keys) {
        self.say_back(said, move || self.app.set_local(|l| l.keys = old.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_combo_reads_like_the_keys_on_the_board() {
        let held = Hit { ctrl: true, alt: true, ..Hit::default() };
        assert_eq!(combo(Hit { key: "n", code: "KeyN", ..held }).as_deref(), Some("Ctrl Alt N"));
        // Bàn phím tiếng Việt: phím số 1 gõ ra "ă".
        assert_eq!(combo(Hit { key: "ă", code: "Digit1", ctrl: true, ..Hit::default() }).as_deref(), Some("Ctrl 1"));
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
    fn a_key_in_use_or_too_bare_is_refused_with_a_reason() {
        let keys = Keys::default();
        let why = refuse(&keys, Key::Add, "Ctrl Alt M").unwrap();
        assert_eq!(why, "Ctrl + Alt + M đang dùng cho “Nói để thêm task”. Thử phím khác nhé");
        assert_eq!(refuse(&keys, Key::Voice, "Shift M").unwrap(), "Phím dùng ở mọi nơi cần có Ctrl hoặc Alt");
        assert_eq!(refuse(&keys, Key::InAdd, "B"), None);
        // Bấm lại đúng phím đang có thì không phải là trùng.
        assert_eq!(refuse(&keys, Key::Add, "Ctrl Alt N"), None);
    }
}
