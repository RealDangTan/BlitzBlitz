//! Chữ đang gõ trong một ô, dùng cho tên và kết quả của Task. Ô luôn là một dòng chữ, dù được phép xuống hàng cho vừa.
use crate::dom;
use crate::prelude::*;
use std::time::Duration;
use wasm_bindgen::JsCast;
use web_sys::HtmlTextAreaElement;

#[derive(Clone, Copy)]
pub struct Draft {
    pub area: NodeRef<html::Textarea>,
    text: RwSignal<String>,
    /// Bản cuối đã lưu hoặc kho đưa xuống, và các bản đã gửi mà chưa thấy về.
    known: StoredValue<String>,
    sent: StoredValue<Vec<String>>,
    timer: StoredValue<Option<TimeoutHandle>>,
    /// Ô này không được để trống.
    need: bool,
    on_text: On<String>,
}

/// Kho bỏ dấu cách ở hai đầu, nên bản nó trả về không giống từng ký tự bản đã gửi.
fn same(a: &str, b: &str) -> bool {
    a.trim() == b.trim()
}

/// Kho vừa báo một bản. Trả về chữ cần hiện, hoặc `None` khi cứ để nguyên chữ đang gõ.
fn hear(new: &str, now: &str, known: &str, sent: &mut Vec<String>) -> Option<String> {
    if let Some(i) = sent.iter().position(|s| same(s, new)) {
        sent.drain(..=i);
        return None;
    }
    let typing = !same(now, known);
    (!typing && !same(new, now)).then(|| new.to_owned())
}

impl Draft {
    /// `on_text` nhận bản mới 0,4 giây sau lần gõ cuối, hoặc ngay khi rời ô.
    pub fn new(value: Signal<String>, need: bool, on_text: On<String>) -> Draft {
        let first = value.get_untracked();
        let d = Draft {
            area: NodeRef::new(),
            text: RwSignal::new(first.clone()),
            known: StoredValue::new(first),
            sent: StoredValue::default(),
            timer: StoredValue::new(None),
            need,
            on_text,
        };
        Effect::new(move |_| {
            let new = value.get();
            let show = d.sent.try_update_value(|sent| hear(&new, &d.text.get_untracked(), &d.known.get_value(), sent)).flatten();
            if let Some(s) = show {
                d.known.set_value(s.clone());
                d.text.set(s);
            }
        });
        Effect::new(move |_| {
            let (Some(el), text) = (d.area.get(), d.text.get()) else { return };
            put(&el, &text);
        });
        on_cleanup(move || d.save());
        d
    }

    /// Chữ vô hình đặt dưới ô, để ô cao vừa bằng chữ.
    pub fn ghost(self) -> Signal<String> {
        calc(move || self.text.with(|t| format!("{t}\u{200b}")))
    }

    pub fn typed(self, e: ev::Event) {
        let composing = e.dyn_ref::<ev::InputEvent>().is_some_and(|e| e.is_composing());
        self.take(&event_target(&e), composing);
    }

    pub fn composed(self, e: ev::CompositionEvent) {
        self.take(&event_target(&e), false);
    }

    fn take(self, el: &HtmlTextAreaElement, composing: bool) {
        let mut text = el.value();
        // Bộ gõ đang ghép chữ thì không được đụng vào ô.
        if !composing && text.contains('\n') {
            text = text.replace('\n', " ");
            put(el, &text);
        }
        self.text.set(text);
        self.stop();
        self.timer.set_value(set_timeout_with_handle(move || self.save(), Duration::from_millis(400)).ok());
    }

    pub fn leave(self) {
        // Ô cũng mất bàn phím khi cả trang vừa đóng; lúc đó chữ đã lưu xong.
        let Some(blank) = self.text.try_with_untracked(|t| t.trim().is_empty()) else { return };
        self.save();
        if self.need && blank {
            self.text.set(self.known.get_value());
        }
    }

    fn stop(self) {
        if let Some(t) = self.timer.try_update_value(Option::take).flatten() {
            t.clear();
        }
    }

    fn save(self) {
        self.stop();
        let Some(now) = self.text.try_get_untracked() else { return };
        if self.known.with_value(|k| same(k, &now)) || (self.need && now.trim().is_empty()) {
            return;
        }
        self.known.set_value(now.clone());
        self.sent.update_value(|s| {
            s.push(now.clone());
            let old = s.len().saturating_sub(20);
            s.drain(..old);
        });
        self.on_text.call(now);
    }
}

/// Đặt chữ vào ô mà con trỏ đứng yên.
fn put(el: &HtmlTextAreaElement, text: &str) {
    if el.value() != text {
        let (a, b) = dom::caret(el);
        el.set_value(text);
        let _ = el.set_selection_range(a as u32, b as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::hear;

    fn told(new: &str, now: &str, known: &str, sent: &[&str]) -> (Option<String>, usize) {
        let mut sent = sent.iter().map(|s| s.to_string()).collect();
        (hear(new, now, known, &mut sent), sent.len())
    }

    #[test]
    fn an_old_copy_coming_back_never_replaces_newer_typing() {
        assert_eq!(told("Gọi", "Gọi khách A", "Gọi khách", &["Gọi", "Gọi khách"]), (None, 1));
        assert_eq!(told("Gọi khách", "Gọi khách ", "Gọi khách ", &["Gọi khách "]), (None, 0));
    }

    #[test]
    fn a_change_from_another_device_shows_unless_the_person_is_typing() {
        assert_eq!(told("Gọi mẹ", "Gọi", "Gọi", &[]), (Some("Gọi mẹ".into()), 0));
        assert_eq!(told("Gọi mẹ", "Gọi bố", "Gọi", &[]), (None, 0));
    }
}
