//! Giao thức với server, bản 1. Phía server: `server/src/wire.ts`.

use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;

/// Số ô và số chữ tối đa trong một lần gửi, thấp hơn mức server cho phép.
pub const MAX_CELLS: usize = 300;
pub const MAX_PUSH: usize = 1_000_000;
/// Một ô sau khi mã hóa.
pub const MAX_CELL: usize = 1_500_000;
pub const MAX_IDS: usize = 200;
pub const MAX_LIVE: usize = 60_000;
/// Một khúc của ảnh trước khi mã hóa. Đủ nhỏ để một thay đổi chữ chen vào giữa mà không phải đợi lâu.
pub const PART: usize = 512 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub k: String,
    pub at: String,
    pub v: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ToServer {
    Hello { v: u32, device: String, me: String, born: String, since: i64 },
    Pull { since: i64 },
    Push { n: u64, cells: Vec<Cell> },
    Live { v: String },
    Remove { device: String },
    Has { ids: Vec<String> },
    Get { id: String, part: u16 },
    Del { ids: Vec<String> },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seat {
    pub id: String,
    pub me: String,
    pub seen: i64,
    pub on: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ToDevice {
    Welcome { born: String },
    Cells { cells: Vec<Cell>, seq: i64, more: bool },
    Ack { n: u64 },
    Live { from: String, v: String },
    Room { devices: Vec<Seat>, text: u64, media: u64, cap: u64 },
    Has { lack: Vec<String> },
    Part { id: String, part: u16 },
    Stored { id: String },
    Full { id: String },
    None { id: String },
    /// Gói của bản server mới hơn: bỏ qua.
    #[serde(other)]
    Unknown,
}

/// Mã server dùng khi tự đóng kết nối.
pub mod close {
    pub const REMOVED: u16 = 4403;
    pub const CROWDED: u16 = 4409;
    pub const VERSION: u16 = 4426;
    pub const FULL: u16 = 4507;
}

/// Một khúc của ảnh, đi trong gói nhị phân.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub id: [u8; 32],
    pub part: u16,
    pub parts: u16,
    /// Cỡ của mọi khúc cộng lại, sau khi mã hóa.
    pub total: u32,
    pub body: Vec<u8>,
}

const HEAD: usize = 40;

impl Part {
    pub fn write(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEAD + self.body.len());
        out.extend(self.id);
        out.extend(self.part.to_be_bytes());
        out.extend(self.parts.to_be_bytes());
        out.extend(self.total.to_be_bytes());
        out.extend(&self.body);
        out
    }

    pub fn read(bytes: &[u8]) -> Option<Part> {
        let (id, rest) = bytes.split_first_chunk::<32>()?;
        let (part, rest) = rest.split_first_chunk()?;
        let (parts, rest) = rest.split_first_chunk()?;
        let (total, body) = rest.split_first_chunk()?;
        Some(Part {
            id: *id,
            part: u16::from_be_bytes(*part),
            parts: u16::from_be_bytes(*parts),
            total: u32::from_be_bytes(*total),
            body: body.to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_look_the_way_the_server_reads_them() {
        let hello = ToServer::Hello { v: 1, device: "a".into(), me: "x".into(), born: "".into(), since: 0 };
        assert_eq!(
            serde_json::to_string(&hello).unwrap(),
            r#"{"t":"hello","v":1,"device":"a","me":"x","born":"","since":0}"#
        );
        let cells: ToDevice = serde_json::from_str(r#"{"t":"cells","cells":[],"seq":7,"more":false}"#).unwrap();
        assert_eq!(cells, ToDevice::Cells { cells: vec![], seq: 7, more: false });
        assert_eq!(serde_json::from_str::<ToDevice>(r#"{"t":"later","x":1}"#).unwrap(), ToDevice::Unknown);
    }

    #[test]
    fn a_part_reads_back_as_it_was_written_and_short_ones_are_refused() {
        let p = Part { id: [7; 32], part: 1, parts: 3, total: 1_000_000, body: vec![1, 2, 3] };
        let bytes = p.write();
        assert_eq!(bytes.len(), 43);
        assert_eq!(Part::read(&bytes), Some(p));
        assert_eq!(Part::read(&bytes[..39]), None);
    }
}
