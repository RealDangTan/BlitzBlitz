//! D24. Hũ quà: đặt, sửa, nhận và thôi. Phần đã tích không ghi ở đâu, `jar.rs` tính lại từ XP.

use super::*;
use crate::jar::{self, JAR_HOURS_MOST};

/// Một việc làm với hũ quà.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Saving {
    /// Đặt một món. Mỗi lúc chỉ có một hũ, nên đang có hũ thì đây là đổi món của hũ đó, phần đã tích giữ nguyên.
    Set { name: String, hours: u16 },
    /// Đã nhận món quà. XP và Level không đổi.
    Take { jar: Id },
    /// Trả lời câu "Bạn đã nhận quà chưa?". `got` là đã nhận; không thì hôm khác hỏi lại.
    Answer { jar: Id, got: bool },
    /// Thôi không để dành cho món này nữa.
    Drop { jar: Id },
}

impl Run<'_> {
    pub(super) fn saving(&mut self, what: Saving) -> Result<(), Refused> {
        let now = self.now();
        let open = jar::open(self.data());
        match what {
            Saving::Set { name, hours } => {
                let name = name.trim().to_owned();
                if name.is_empty() {
                    return Err(Refused::NoTitle);
                }
                let old = match open {
                    Some(s) => s.jar,
                    None => Jar { id: self.made(), created: Some(now), ..Jar::default() },
                };
                self.put(Jar { name, hours: hours.clamp(1, JAR_HOURS_MOST), ..old });
            }
            Saving::Take { jar } => self.take_gift(open, &jar)?,
            Saving::Answer { jar, got } => {
                self.asked(AskKind::Gift, &jar, !got);
                if got {
                    self.take_gift(open, &jar)?;
                }
            }
            Saving::Drop { jar } => {
                let s = open.filter(|s| s.jar.id == jar).ok_or(Refused::Missing)?;
                self.put(Jar { dropped: Some(now), ..s.jar });
            }
        }
        Ok(())
    }

    fn take_gift(&mut self, open: Option<jar::Saved>, id: &str) -> Result<(), Refused> {
        let full = open.filter(|s| s.jar.id == id && s.is_full()).ok_or(Refused::Missing)?;
        self.put(Jar { got: Some(self.now()), ..full.jar });
        Ok(())
    }
}
