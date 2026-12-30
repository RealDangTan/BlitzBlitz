//! Phím tắt dùng được ở mọi nơi trên máy, và việc mở cùng Windows.

use crate::{Shell, sandbox, tray, window};
use blitz_core::wire::{Desk, Event, Go};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Phím đóng thẻ nhắc, nằm ngay dưới Esc. Người dùng vẫn cần nó để gõ chữ, nên app chỉ giữ phím này trong lúc thẻ
/// đang hiện trên desktop.
const SHUT: &str = "Backquote";
/// App đang giữ phím ấy. Chỉ luồng desktop giữ và trả, nên không có lúc nào phím bị giữ mà không ai trả.
static HELD: AtomicBool = AtomicBool::new(false);
/// [`set`] vừa trả mọi phím, kể cả phím này, nên nhịp tới phải giữ lại nếu thẻ còn đó.
static LOST: AtomicBool = AtomicBool::new(false);

/// Giữ hoặc trả phím đóng thẻ nhắc. Luồng desktop gọi ở mỗi nhịp, nên thẻ mất đi kiểu nào phím cũng được trả.
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub fn hold_shut(shell: &Arc<Shell>, on: bool) {
    let lost = LOST.swap(false, Ordering::SeqCst);
    let held = HELD.swap(on, Ordering::SeqCst);
    if on && (lost || !held) {
        take_shut(shell);
    } else if held && !on {
        let _ = shell.app.global_shortcut().unregister(SHUT);
    }
}

/// App khác đang giữ phím này thì thôi, thẻ vẫn còn nút đóng.
fn take_shut(shell: &Arc<Shell>) {
    let me = shell.clone();
    let _ = shell.app.global_shortcut().on_shortcut(SHUT, move |_, _, e| {
        if e.state == ShortcutState::Pressed
            && let Some(window) = me.desks.shut()
        {
            me.tell_to(&window, Event::Desk(Desk::Shut));
        }
    });
}

/// Đăng ký lại mọi phím. Trả về những phím mà app khác đang giữ.
pub fn set(shell: &Arc<Shell>) -> Vec<String> {
    let global = shell.app.global_shortcut();
    let _ = global.unregister_all();
    let keys = shell.home().local.keys.clone();
    let mut taken = Vec::new();
    type Do = fn(&Arc<Shell>);
    let all: [(&str, Do); 4] = [
        (&keys.add, tray::add),
        (&keys.voice, |s| window::open_soon(s.clone(), Some(Go::Voice))),
        (&keys.bar, |s| tray::bar(s)),
        (&keys.note, |s| tray::note(s)),
    ];
    for (key, run) in all {
        let Some(combo) = combo(key) else { continue };
        let me = shell.clone();
        let set = global.on_shortcut(combo.as_str(), move |_, _, e| {
            if e.state == ShortcutState::Pressed {
                run(&me);
            }
        });
        if set.is_err() {
            taken.push(key.to_owned());
        }
    }
    LOST.store(true, Ordering::SeqCst);
    taken
}

/// `Ctrl Alt N` thành cách viết của thư viện. Phím không kèm Ctrl, Alt hay Win thì bỏ, vì nó sẽ nuốt mất chữ
/// người dùng đang gõ ở app khác.
fn combo(key: &str) -> Option<String> {
    let mut parts: Vec<&str> = key.split_whitespace().collect();
    let last = parts.pop()?;
    if !parts.iter().any(|p| ["Ctrl", "Alt", "Win"].contains(p)) {
        return None;
    }
    let last = match last {
        "↑" => "Up",
        "↓" => "Down",
        "←" => "Left",
        "→" => "Right",
        "Esc" => "Escape",
        "Del" => "Delete",
        other => other,
    };
    let mut out: Vec<&str> = parts.iter().map(|p| held(p)).collect();
    out.push(last);
    Some(out.join("+"))
}

/// Trên macOS, chỗ của Ctrl là phím Command, xem `kit::keys` ở giao diện.
fn held(key: &str) -> &str {
    match key {
        "Ctrl" if cfg!(target_os = "macos") => "Super",
        "Win" if cfg!(target_os = "macos") => "Control",
        "Win" => "Super",
        other => other,
    }
}

/// Ghi vào máy đúng điều người dùng chọn. Bản thử thì không đụng tới.
pub fn boot(shell: &Shell) {
    if sandbox().is_some() || cfg!(debug_assertions) {
        return;
    }
    let auto = shell.app.autolaunch();
    let want = shell.home().local.boot;
    // Bật lại cả khi đang bật: file chạy có thể đã được dời sang chỗ khác.
    let done = if want { auto.enable() } else if auto.is_enabled().unwrap_or(false) { auto.disable() } else { Ok(()) };
    if let Err(e) = done {
        eprintln!("mở cùng Windows: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri_plugin_global_shortcut::Shortcut;

    #[test]
    fn every_default_key_is_one_windows_understands() {
        let k = blitz_core::wire::Keys::default();
        for key in [k.add, k.voice, k.bar, k.note, "Ctrl Shift ↑".into(), "Win Alt F9".into(), "Ctrl Space".into()] {
            let combo = combo(&key).unwrap();
            assert!(combo.parse::<Shortcut>().is_ok(), "{key} → {combo}");
        }
    }

    #[test]
    fn a_bare_letter_is_never_taken_from_other_apps() {
        assert_eq!(combo("N"), None);
        assert_eq!(combo("Shift N"), None);
        assert_eq!(combo(""), None);
        assert_eq!(combo("`"), None);
    }

    #[test]
    fn windows_understands_the_key_that_shuts_a_reminder() {
        assert!(SHUT.parse::<Shortcut>().is_ok_and(|k| k.mods.is_empty()));
    }
}
