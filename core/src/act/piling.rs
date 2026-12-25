//! Chồng việc: đang làm thì có thứ khác chen vào, xong thì quay lại đúng việc đang chờ.

use super::*;
use crate::focus::{self, Pile};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Piling {
    /// Có thứ chen vào, để trống tên cũng được. `from` là việc đang làm dở, dùng khi chưa có lượt nào chạy để tự biết.
    Halt { title: String, from: Option<Id> },
    /// Xong thứ đang làm, quay lại việc chờ gần nhất.
    Back,
}

impl Run<'_> {
    pub(super) fn piling(&mut self, what: Piling) -> Result<(), Refused> {
        let pile = focus::pile(self.data());
        match what {
            Piling::Halt { title, from } => self.halt(pile, title, from),
            Piling::Back => self.back(pile),
        }
    }

    fn halt(&mut self, pile: Pile, title: String, from: Option<Id>) -> Result<(), Refused> {
        self.sweep(&pile.waiting, pile.now.as_ref());
        let round = focus::round(self.data()).cloned();
        let old = match (pile.now, &round) {
            (Some(h), _) => h,
            (None, Some(p)) => self.floor(p.task.clone()),
            (None, None) => self.floor(Some(from.ok_or(Refused::Missing)?)),
        };
        // Đồng hồ là của việc cũ, nên nó dừng lại chờ cùng việc đó.
        if round.is_some_and(|p| p.ends.is_some()) {
            self.act(Action::PomoPause)?;
        }
        self.put(Halt { at: Some(self.now()), ..old });
        let new = self.floor(None);
        self.put(Halt { title: title.trim().to_owned(), ..new });
        Ok(())
    }

    fn back(&mut self, pile: Pile) -> Result<(), Refused> {
        let Pile { mut waiting, now } = pile;
        let next = waiting.pop();
        if next.is_none() && now.is_none() {
            return Err(Refused::Missing);
        }
        // Về tới việc đầu tiên thì chồng đã hết, không còn gì để nhớ.
        let last = waiting.is_empty();
        let on = next.clone().filter(|_| !last).map(|h| Halt { at: None, ..h });
        self.sweep(&waiting, on.as_ref());
        if let Some(h) = on {
            self.put(h);
        }
        let Some(next) = next else { return Ok(()) };
        // Lượt không gắn việc nào chỉ có thể là của việc nằm dưới cùng: những thứ chen vào sau không có lượt riêng.
        let own = |p: &Pomo| p.ends.is_none() && p.task == next.task && (last || next.task.is_some());
        if focus::round(self.data()).is_some_and(own) {
            self.act(Action::PomoResume)?;
        }
        Ok(())
    }

    /// Một tầng mới cho việc đang làm.
    fn floor(&mut self, task: Option<Id>) -> Halt {
        let title = task.as_ref().and_then(|id| self.data().tasks.get(id)).map(|t| t.title.clone()).unwrap_or_default();
        Halt { id: self.made(), created: Some(self.now()), title, task, at: None, ended: None }
    }

    /// Khép những tầng không còn trong chồng: vừa làm xong, hoặc việc của nó đã xong ở nơi khác.
    fn sweep(&mut self, waiting: &[Halt], now: Option<&Halt>) {
        let kept = |id: &str| waiting.iter().chain(now).any(|h| h.id == id);
        let gone: Vec<Halt> = self.data().halts.values().filter(|h| h.ended.is_none() && !kept(&h.id)).cloned().collect();
        let ended = Some(self.now());
        for h in gone {
            self.put(Halt { ended, ..h });
        }
    }
}
