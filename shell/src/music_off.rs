//! Hỏi máy đang phát bài gì mới có trên Windows: macOS không mở việc này cho app khác.

use blitz_core::t;
use blitz_core::wire::{Dial, Oops, Song};

pub fn song() -> Option<Song> {
    None
}

pub fn dial(_: Dial) -> Result<(), Oops> {
    Err(Oops(t!("App nghe nhạc chưa nhận nút này.").into()))
}
