//! Trang Phím tắt.

use super::ui::{Card, Ui};
use crate::prelude::*;
use blitz_core::wire::Keys;
use kit::keys::pressed;

/// Những phím dùng được cả khi đang ở app khác.
const EVERYWHERE: [Key; 4] = [Key::Add, Key::Voice, Key::Bar, Key::Note];
const ALL: [Key; 6] = [Key::Add, Key::Voice, Key::Bar, Key::Note, Key::InAdd, Key::Find];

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
        let far = EVERYWHERE.into_iter().filter(|k| !(bridge::is_linux() && matches!(k, Key::Bar | Key::Note)));
        vec![
            Card::new(t!("Dùng được cả khi đang ở app khác"), far.map(line).collect::<Vec<_>>()),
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
        if e.key() == "Escape" {
            self.st.listen.set(None);
            return;
        }
        let Some(now) = pressed(e) else { return };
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
