//! Phát video và ghi âm. Mỗi lúc chỉ có một thứ phát.
use crate::prelude::*;
use blitz_core::wire::FileKind;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::HtmlMediaElement;

/// Bao lâu thì xem lại đã phát tới đâu.
const LOOK_MS: u64 = 250;
const CANT: &str = vi!("App chưa phát được file này. Bạn mở nó bằng phần mềm gốc nhé.");

impl State {
    pub(crate) fn stop_tape(self) {
        self.never("tape");
        if let Some(Some(old)) = self.tape.try_update_value(Option::take) {
            let _ = old.pause();
        }
        if self.play.with_untracked(Option::is_some) || self.part.get_untracked() > 0.0 {
            self.play.set(None);
            self.part.set(0.0);
        }
        self.secs.set(0.0);
    }

    /// Chuẩn bị một thứ để phát, và hỏi nó dài bao lâu.
    pub(crate) fn load_tape(self, tape: HtmlMediaElement) {
        self.stop_tape();
        self.tape.set_value(Some(tape));
        self.follow(24);
    }

    pub(crate) fn load_sound(self, i: &Item) {
        let Ok(sound) = web_sys::HtmlAudioElement::new() else { return };
        sound.set_preload("metadata");
        sound.set_src(&file_url(i));
        self.load_tape(sound.unchecked_into());
    }

    /// Bấm nút phát của một file: đang phát thì dừng, đang dừng thì phát tiếp.
    pub fn play_item(self, i: &Item) {
        if self.skip.get_value() {
            return;
        }
        if self.play.with_untracked(|p| p.as_ref() == Some(&i.key)) {
            self.tape.with_value(|t| t.iter().for_each(|t| {
                let _ = t.pause();
            }));
            self.play.set(None);
            return;
        }
        let open = self.file.with_untracked(|f| f.as_ref() == Some(&i.key));
        if !open {
            // Trên thẻ chỉ phát được âm thanh; video thì mở ra xem.
            match i.kind {
                FileKind::Audio => self.load_sound(i),
                _ => return self.open_item(i),
            }
        }
        let Some(tape) = self.tape.get_value() else { return self.app.say(t!(CANT)) };
        self.play.set(Some(i.key.clone()));
        spawn_local(async move {
            let Ok(started) = tape.play() else { return };
            if let Err(why) = JsFuture::from(started).await {
                let name = js_sys::Reflect::get(&why, &"name".into()).ok().and_then(|n| n.as_string());
                // Dừng ngay sau khi bấm phát cũng ra lỗi này, nhưng đó là ý người dùng.
                if name.as_deref() != Some("AbortError") && self.play.try_get_untracked().is_some() {
                    self.play.set(None);
                    self.app.say(t!(CANT));
                }
            }
        });
        self.follow(0);
    }

    /// Nhìn xem đã phát tới đâu. `tries` là số lần còn đợi file cho biết nó dài bao lâu.
    fn follow(self, tries: u32) {
        let Some(Some(tape)) = self.tape.try_get_value() else { return };
        let (secs, now) = (tape.duration(), tape.current_time());
        let known = secs.is_finite() && secs > 0.0;
        if known {
            self.secs.set(secs);
            self.part.set((now / secs * 100.0).clamp(0.0, 100.0));
        }
        let on = self.play.with_untracked(Option::is_some);
        if on && tape.ended() {
            tape.set_current_time(0.0);
            self.play.set(None);
            self.part.set(0.0);
        } else if on || (!known && tries > 0) {
            self.later("tape", LOOK_MS, move || self.follow(tries.saturating_sub(1)));
        }
    }

    pub fn seek(self, part: f64) {
        let Some(tape) = self.tape.get_value() else { return };
        let secs = self.secs.get_untracked();
        if secs > 0.0 {
            tape.set_current_time(secs * part.min(99.0) / 100.0);
            self.part.set(part.min(99.0));
        }
    }
}
