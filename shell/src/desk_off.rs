//! Linux chưa có lớp trên desktop: Wayland không cho app tự đặt chỗ cửa sổ, nằm trên app khác hay hỏi chuột đang ở đâu.
//! Widget vì vậy không hiện, còn thẻ nhắc và ô thêm nhanh thì nằm trong cửa sổ chính.

use crate::{Shell, lock};
use blitz_core::wire::DeskInfo;
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::WebviewWindow;

#[derive(Default)]
pub struct Desks(Mutex<()>);

impl Desks {
    pub fn refresh(&self) {}

    /// Trên Windows và macOS, giữ khóa này thì lớp widget không nhờ luồng chính việc gì.
    pub fn still(&self) -> MutexGuard<'_, ()> {
        lock(&self.0)
    }

    pub fn info(&self, _: &str) -> DeskInfo {
        DeskInfo { scale: 1.0, ..DeskInfo::default() }
    }

    pub fn hit(&self, _: &str, _: Vec<[f64; 4]>, _: bool) {}

    pub fn bar(&self, _: &str, _: bool) {}

    pub fn card(&self, _: &str, _: bool) {}

    pub fn shut(&self) -> Option<String> {
        None
    }

    pub fn on_top(&self) -> Vec<String> {
        Vec::new()
    }

    pub fn focus(&self, _: &WebviewWindow) {}

    pub fn give_back(&self) {}

    pub fn main(&self) -> Option<String> {
        None
    }

    pub fn at_cursor(&self) -> Option<String> {
        None
    }
}

pub fn text_scale() -> f64 {
    1.0
}

pub fn idle() -> u32 {
    0
}

pub fn start(_: Arc<Shell>) {}
