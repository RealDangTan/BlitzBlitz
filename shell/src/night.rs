//! Tiến trình được dựng lại mà chưa ai mở app, và máy này vẫn nối với các máy khác. Người dùng chỉ vuốt bỏ app thì `Shell`
//! còn sống và tự nối tiếp, xem `window::on_run`.
//!
//! `Keep.kt` giữ cho Android không tắt tiến trình. Ở đây giữ dữ liệu mở và đồng bộ nó, để việc vừa tick ở máy tính thì
//! thông báo trên điện thoại cũng đi. Khi app mở thì [`Night::stop`] trả dữ liệu lại cho nó: không bao giờ có hai nơi cùng
//! mở, xem `LIVE` trong `widget/bridge.rs`.

use crate::home::Home;
use crate::peer::{self, Host};
use crate::{lock, widget::bridge};
use blitz_core::wire::{Done, Oops};
use blitz_sync::{Handle, News};
use std::sync::{Arc, Mutex, MutexGuard};

pub struct Night {
    home: Mutex<Home>,
    sync: Mutex<Option<Handle>>,
}

impl Night {
    /// `None` là máy này chưa ghép với máy nào, nên không có gì để giữ.
    pub fn start(home: Home) -> Option<Arc<Night>> {
        let night = Arc::new(Night { home: Mutex::new(home), sync: Mutex::default() });
        let handle = peer::connect(&night)?;
        *lock(&night.sync) = Some(handle);
        Some(night)
    }

    /// Dừng đồng bộ và đóng dữ liệu. Không gọi từ luồng đồng bộ.
    pub fn stop(self: Arc<Self>) {
        let handle = lock(&self.sync).take();
        if let Some(handle) = handle {
            handle.stop();
        }
    }

    pub fn change(&self, f: impl FnOnce(&mut Home) -> Result<Done, Oops>) -> Result<Done, Oops> {
        let done = f(&mut lock(&self.home))?;
        self.changed(&done);
        Ok(done)
    }

    pub fn sync<T>(&self, f: impl FnOnce(&Handle) -> T) -> Option<T> {
        lock(&self.sync).as_ref().map(f)
    }
}

impl Host for Night {
    fn home(&self) -> MutexGuard<'_, Home> {
        lock(&self.home)
    }

    fn changed(&self, done: &Done) {
        if !done.touched.is_empty() {
            self.sync(Handle::nudge);
            bridge::stir();
        }
    }

    fn news(&self, news: News) {
        match news {
            // Có widget khung ảnh.
            News::Media(_) => bridge::stir(),
            News::Removed => {
                peer::unpair(&lock(&self.home));
                bridge::stir();
            }
            News::State(_) | News::Room { .. } | News::TooLong { .. } | News::Live { .. } => {}
        }
    }
}
