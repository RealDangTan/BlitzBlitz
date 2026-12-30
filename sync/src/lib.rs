//! Đồng bộ với phòng chung trên Cloudflare (thư mục `server/`) qua một WebSocket (ADR 0003).
//!
//! Máy luôn lưu tại chỗ trước; crate này chỉ gửi đi những gì máy đã lưu và đưa về những gì máy khác gửi.
//! Nội dung được mã hóa trước khi rời máy, nên server chỉ thấy băm của tên ô, dấu thời gian và id kết nối.
//!
//! Vỏ app làm bốn việc: cất [`Config`], viết [`Local`] trên `store` và `Ledger`, gọi [`Client::start`], rồi
//! [`Handle::nudge`] mỗi khi máy này vừa lưu một thay đổi.

// Để `tests/common` gọi crate này bằng cùng một tên ở cả hai nơi.
#[cfg(test)]
extern crate self as blitz_sync;

mod backoff;
mod client;
mod pair;
mod seal;
#[cfg(test)]
mod tests;
mod wire;

pub use client::{Client, Handle};
pub use pair::{Config, Secret, parse_pair, qr_svg};

use blitz_core::Kind;
use blitz_core::ledger::{Change, Stamp, Stored};
use blitz_core::model::Id;
use blitz_core::wire::{DeviceInfo, Oops, SyncState};
use serde_json::Value;

/// File lớn hơn chừng này thì không đồng bộ được và ở lại máy (PC-only).
pub const MAX_MEDIA: u64 = 8_000_000;

/// Những gì đồng bộ cần từ máy. Mọi hàm được gọi từ một luồng riêng, nên cứ đọc ghi đĩa thẳng trong đó.
pub trait Local: Send + 'static {
    /// Tên phòng đã nhận trọn dữ liệu của máy này (xem [`Local::joined`]) và số thứ tự đã đọc tới. Ghép mới thì
    /// để trống và 0.
    fn place(&self) -> Result<(String, i64), Oops>;

    /// Nhớ tên phòng, sau khi mọi thứ máy này đang có đã nằm trên phòng đó.
    fn joined(&self, room: &str) -> Result<(), Oops>;

    /// Gộp thay đổi từ máy khác rồi cất cùng với `seq`, cả hai hoặc không gì cả. `changes` có thể trống.
    fn receive(&self, changes: Vec<Change>, seq: i64) -> Result<(), Oops>;

    /// Thay đổi chưa gửi và được phép gửi, cũ trước.
    fn outbox(&self, limit: usize) -> Result<Vec<Change>, Oops>;

    fn mark_sent(&self, stamps: &[Stamp]) -> Result<(), Oops>;

    /// Mọi ô được phép rời máy này, để đưa lên một phòng mới. Chỉ gọi khi máy này đã nhận hết những gì phòng đó đang có.
    fn everything(&self) -> Result<Vec<Stored>, Oops>;

    /// Ảnh và file cần có ở cả hai bên, và những cái đã xóa hẳn. Được gọi sau mỗi thay đổi, nên chỉ liệt kê id
    /// từ dữ liệu trong bộ nhớ, không dò ổ đĩa.
    fn media(&self) -> Result<MediaList, Oops>;

    fn media_has(&self, id: &str) -> bool;

    fn media_get(&self, id: &str) -> Result<Option<Vec<u8>>, Oops>;

    fn media_put(&self, id: &str, bytes: Vec<u8>) -> Result<(), Oops>;

    fn news(&self, news: News);
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaList {
    /// Máy đang có thì gửi lên, chưa có thì tải về. Máy ít chỗ có thể bỏ ra những cái chưa cần tải.
    pub keep: Vec<Id>,
    /// Đã xóa hẳn: xóa luôn trên server để lấy lại chỗ.
    pub gone: Vec<Id>,
}

/// Điều đồng bộ báo cho vỏ app.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    State(SyncState),
    /// Các máy đang ghép và chỗ đã dùng, cho màn Cài đặt. `DeviceInfo::id` là [`Config::seat`] của máy đó.
    Room { devices: Vec<DeviceInfo>, used: Used },
    /// Máy khác đang kéo hoặc đang gõ. Chỉ để vẽ, không lưu.
    Live { from: Id, value: Value },
    /// Vừa tải xong một ảnh hoặc file.
    Media(Id),
    /// Ô này quá dài nên chỉ nằm trên máy đang dùng.
    TooLong { kind: Kind, id: Id, field: String },
    /// Máy này đã bị gỡ. Đồng bộ dừng hẳn; muốn nối lại thì ghép lại để có [`Config`] mới.
    Removed,
}

/// Số byte đã dùng trên server.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Used {
    pub text: u64,
    pub media: u64,
    /// Mức tối đa cho ảnh và file.
    pub media_cap: u64,
}
