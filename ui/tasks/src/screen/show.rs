//! Cuộn cho thấy và đặt con trỏ.
use super::pointer::scroll_by;
use crate::prelude::*;
use leptos::wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

fn near(el: &Element, css: &str) -> Option<Element> {
    el.closest(css).ok().flatten()
}

fn scale_of(r: &web_sys::DomRect, el: &Element) -> f64 {
    let k = r.width() / el.dyn_ref::<HtmlElement>().map_or(1.0, |e| e.offset_width() as f64);
    if k.is_finite() && k > 0.0 { k } else { 1.0 }
}

/// Đặt con trỏ mà không làm trang nhảy.
pub fn focus(el: &HtmlElement) {
    let how = web_sys::FocusOptions::new();
    how.set_prevent_scroll(true);
    let _ = el.focus_with_options(&how);
}

/// Ô nhập vừa hiện ra thì con trỏ vào luôn.
pub fn focus_when_shown(input: NodeRef<html::Input>) {
    Effect::new(move |_| {
        if let Some(el) = input.get() {
            // Chờ ô được gắn vào trang rồi mới đặt con trỏ được.
            request_animation_frame(move || focus(&el));
        }
    });
}

impl State {
    pub fn find_in_board(self, css: &str) -> Option<Element> {
        self.board.get_untracked()?.query_selector(css).ok().flatten()
    }

    /// Cuộn tới một việc.
    pub fn reveal(self, id: &str) {
        self.show(self.find_in_board(&format!("[data-task=\"{id}\"]")));
    }

    /// Cuộn cho thấy hẳn `el`: không nằm dưới đầu cột, thanh Add hay góc Zét.
    pub fn show(self, el: Option<Element>) {
        let Some(el) = el else { return };
        if untrack(|| self.shown()) == Some(Look::Board) {
            self.show_col(&el);
            return;
        }
        let Some(area) = near(&el, "[data-scroll]") else { return };
        let (a, b) = (el.get_bounding_client_rect(), area.get_bounding_client_rect());
        let k = scale_of(&b, &area);
        let left = if a.left() < b.left() + 22.0 * k {
            a.left() - b.left() - 22.0 * k
        } else if a.right() > b.right() - 22.0 * k {
            a.right() - b.right() + 22.0 * k
        } else {
            0.0
        };
        let top = b.top() + 70.0 * k;
        let under_zet = !self.phone && a.right() - left > b.right() - 236.0 * k;
        let room = if self.bare.get_untracked() { 24.0 } else if under_zet { 236.0 } else { 104.0 };
        let mut low = b.bottom() - room * k;
        if self.bar.get_untracked()
            && let Some(bar) = self.bar_box.get_untracked().map(|b| b.get_bounding_client_rect())
            && a.left() - left < bar.right()
        {
            low = low.min(bar.top() - 14.0 * k);
        }
        let down = if a.top() < top {
            a.top() - top
        } else if a.bottom() > low {
            (a.bottom() - low).min(a.top() - top)
        } else {
            0.0
        };
        scroll_by(&area, left / k, down / k);
    }

    /// Kanban: cột tự cuộn dọc, khung ngoài chỉ cuộn ngang. Điện thoại thì dừng đúng một cột.
    fn show_col(self, el: &Element) {
        let (Some(area), Some(sec)) = (near(el, "[data-scroll]"), near(el, "[data-sec]")) else { return };
        let (a, b) = (el.get_bounding_client_rect(), area.get_bounding_client_rect());
        let k = scale_of(&b, &area);
        let mut down = 0.0;
        if let Some(col) = near(el, "[data-col]") {
            let c = col.get_bounding_client_rect();
            down = if a.top() < c.top() + 8.0 * k {
                a.top() - c.top() - 8.0 * k
            } else if a.bottom() > c.bottom() - 8.0 * k {
                a.bottom() - c.bottom() + 8.0 * k
            } else {
                0.0
            };
            if down != 0.0 {
                scroll_by(&col, 0.0, down / k);
            }
        }
        let c = sec.get_bounding_client_rect();
        if self.phone {
            scroll_by(&area, (c.left() - b.left()) / k - 12.0, 0.0);
            return;
        }
        // Góc Zét đè lên đáy bên phải: món nằm thấp tới đó thì cột phải đứng hẳn sang bên trái góc.
        let under_zet = !self.bare.get_untracked() && a.bottom() - down > b.bottom() - 236.0 * k;
        let room = if under_zet { 236.0 } else { 22.0 };
        let (start, end) = (b.left() + 22.0 * k, b.right() - room * k);
        let left = if c.left() < start {
            c.left() - start
        } else if c.right() > end {
            (c.right() - end).min(c.left() - start)
        } else {
            0.0
        };
        if left != 0.0 {
            scroll_by(&area, left / k, 0.0);
        }
    }

    /// Đặt con trỏ vào thanh Add task. Thanh đang ẩn thì hiện lại rồi mới đặt.
    pub fn focus_bar(self) {
        let into = move || {
            if let Some(el) = self.bar_in.get_untracked() {
                focus(&el);
            }
        };
        if self.bare.get_untracked() {
            self.bare.set(false);
            self.later("bar", 30, into);
        } else {
            into();
        }
    }

    pub fn blur_bar(self) {
        if let Some(el) = self.bar_in.get_untracked() {
            let _ = el.blur();
        }
    }

    /// Nút vừa bấm bị thay mất thì trả con trỏ về màn, để Esc vẫn chạy.
    pub fn stay(self) {
        request_animation_frame(move || {
            let Some(root) = self.root.get_untracked() else { return };
            let lost = document().active_element().is_none_or(|a| a.tag_name() == "BODY");
            if lost {
                focus(&root);
            }
        });
    }

    /// Đóng bảng chọn xong: điện thoại thì gõ tiếp ở tên việc.
    pub fn resume(self) {
        if self.phone && self.bar.get_untracked() { self.focus_bar() } else { self.stay() }
    }
}
