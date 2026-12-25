//! Ghi lại thành tích vừa đạt, và chọn cái nào khoe trên Main. Điều kiện nằm ở `wins.rs`.

use super::*;
use crate::wins;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Winning {
    /// Một bí mật mà chỉ giao diện mới thấy được: [`wins::HELLO`] hoặc [`wins::COVERS`].
    Found { code: String },
    /// Đưa một thành tích lên Main hoặc lấy xuống. Kệ đã đủ thì `instead` là cái nhường chỗ.
    Show { win: Id, on: bool, instead: Option<Id> },
}

/// Bản ghi loại này đổi thì có thể vừa đủ điều kiện cho một thành tích.
const COUNTED: [Kind; 7] = [Kind::Completion, Kind::Habit, Kind::Pick, Kind::Project, Kind::Asked, Kind::Jar, Kind::BoardItem];

impl Run<'_> {
    pub(super) fn winning(&mut self, what: Winning) -> Result<(), Refused> {
        match what {
            Winning::Found { code } => {
                let m = wins::find(&code).filter(|m| [wins::HELLO, wins::COVERS].contains(&m.code)).ok_or(Refused::Missing)?;
                if !self.data().wins.contains_key(m.code) {
                    self.won(m.code, self.today());
                }
                Ok(())
            }
            Winning::Show { win, on, instead } => self.show_win(&win, on, instead),
        }
    }

    /// Chạy sau mỗi thao tác, nên thành tích nằm chung một lần hoàn tác với việc vừa tick.
    pub(super) fn notice(&mut self, always: bool) {
        if always || self.commit.touched.iter().any(|t| COUNTED.contains(&t.kind)) {
            for (code, day) in wins::fresh(self.data(), &self.ctx.clock) {
                self.won(code, day);
            }
        }
    }

    fn won(&mut self, code: &'static str, day: Day) {
        self.put(Win { id: code.into(), created: Some(self.now()), day, main: None });
        self.reply.wins.extend(wins::find(code).map(|m| t!(m.name).to_owned()));
    }

    fn show_win(&mut self, id: &str, on: bool, instead: Option<Id>) -> Result<(), Refused> {
        let w = self.data().wins.get(id).cloned().ok_or(Refused::Missing)?;
        let shown: Vec<Id> = wins::shelf(self.data()).into_iter().map(|m| m.code.into()).filter(|x| instead.as_ref() != Some(x)).collect();
        if on && !shown.contains(&w.id) && shown.len() >= WINS_ON_MAIN {
            return Err(Refused::ShelfFull);
        }
        let leaving = instead.or_else(|| (!on).then(|| w.id.clone()));
        if leaving.is_some() {
            // Lấy một cái xuống thì chỗ đó để trống, không cho cái cũ nào tự nhảy vào.
            let waiting = |x: &&Win| x.main.is_none() && x.id != w.id && !shown.contains(&x.id);
            let rest: Vec<Win> = self.data().wins.values().filter(waiting).cloned().collect();
            for x in rest {
                self.put(Win { main: Some(false), ..x });
            }
        }
        if let Some(old) = leaving.and_then(|old| self.data().wins.get(&old).cloned()) {
            self.put(Win { main: Some(false), ..old });
        }
        if on {
            self.put(Win { main: Some(true), ..w });
        }
        Ok(())
    }
}
