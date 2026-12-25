//! Ý chợt nghĩ ra lúc đang làm, và nhật ký công việc.

use super::*;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Jot {
    /// Đậu một ý lại, để làm tiếp việc đang làm.
    Idea(String),
    /// Ý này thành một Task trong Inbox.
    Keep { id: Id },
    /// Thôi không cần ý này nữa.
    Drop { id: Id },
    /// Thêm một dòng nhật ký vào lúc này. Xóa một dòng thì dùng [`Action::Remove`].
    Log { text: String, project: Option<Id> },
}

impl Run<'_> {
    pub(super) fn jot(&mut self, what: Jot) -> Result<(), Refused> {
        let now = self.now();
        match what {
            Jot::Idea(text) => {
                let text = said(&text)?;
                let id = self.made();
                self.put(Idea { id, created: Some(now), text, ..Idea::default() });
            }
            Jot::Keep { id } => {
                // Bấm hai lần, hay hai máy cùng trả lời, thì vẫn chỉ có một Task.
                let Some(idea) = self.open_idea(&id)? else { return Ok(()) };
                let task = self.add(draft_from_text(&idea.text))?;
                self.put(Idea { settled: Some(now), task: Some(task), ..idea });
            }
            Jot::Drop { id } => {
                let Some(idea) = self.open_idea(&id)? else { return Ok(()) };
                self.put(Idea { settled: Some(now), ..idea });
            }
            Jot::Log { text, project } => {
                let text = said(&text)?;
                let (tz, day) = (self.ctx.clock.tz, self.today());
                let id = self.made();
                self.put(LogLine { id, created: Some(now), at: now, tz, day, text, project });
            }
        }
        Ok(())
    }

    /// Ý này, nếu nó còn đang đợi câu trả lời.
    fn open_idea(&self, id: &str) -> Result<Option<Idea>, Refused> {
        let idea = self.data().ideas.get(id).ok_or(Refused::Missing)?;
        Ok(Some(idea.clone()).filter(|i| i.settled.is_none()))
    }
}

fn said(text: &str) -> Result<String, Refused> {
    let text = text.trim();
    if text.is_empty() { Err(Refused::NoTitle) } else { Ok(text.to_owned()) }
}
