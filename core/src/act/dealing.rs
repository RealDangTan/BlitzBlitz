//! Flashcard: trả lời một thẻ, tự viết thẻ, và cất những từ vừa lấy trên mạng.

use super::*;
use crate::deck;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dealing {
    /// Vừa lật thẻ này xong, nhớ hay chưa nhớ.
    Answer { card: Id, knew: bool },
    /// Học thêm một lượt từ mới trong hôm nay.
    More,
    /// Tự viết một thẻ. Xóa thẻ thì dùng [`Action::Remove`].
    Write { front: String, back: String },
    /// Cất những từ vừa lấy trên mạng.
    Stock(Vec<Flashcard>),
}

impl Run<'_> {
    pub(super) fn dealing(&mut self, what: Dealing) -> Result<(), Refused> {
        let (now, today) = (self.now(), self.today());
        match what {
            Dealing::Answer { card, knew } => {
                let card = self.data().flashcards.get(&card).cloned().ok_or(Refused::Missing)?;
                // Bấm hai lần liền, hay máy kia đã trả lời rồi: thẻ này không còn tới lượt hôm nay nữa.
                if card.first.is_some() && card.due.is_none_or(|d| d > today) {
                    return Ok(());
                }
                let first = card.first.or(Some(today));
                let (due, step) = if knew { (deck::next(card.step, today), card.step + 1) } else { (Some(today), 0) };
                self.put(Flashcard { first, due, step, at: Some(now), ..card });
            }
            Dealing::More => {
                let clock = self.ctx.clock;
                let more: Vec<Flashcard> = deck::more(self.data(), &clock).into_iter().cloned().collect();
                self.write(more.into_iter().map(|c| Write::put(Flashcard { first: Some(today), due: Some(today), ..c })).collect());
            }
            Dealing::Write { front, back } => {
                let (front, back) = (front.trim().to_owned(), back.trim().to_owned());
                if front.is_empty() || back.is_empty() {
                    return Err(Refused::NoTitle);
                }
                let id = self.made();
                self.put(Flashcard { id, created: Some(now), front, back, first: Some(today), due: Some(today), ..Flashcard::default() });
            }
            Dealing::Stock(cards) => {
                let have = &self.data().flashcards;
                let new = cards.into_iter().filter(|c| !c.is_own() && !c.front.is_empty() && !c.back.is_empty() && !have.contains_key(&c.id));
                // Nguồn chỉ được đưa từ vào kho, không được nói là đã học tới đâu.
                let fresh = |c: Flashcard| Write::put(Flashcard { created: Some(now), first: None, due: None, step: 0, at: None, ..c });
                let writes = new.map(fresh).collect();
                self.write(writes);
            }
        }
        Ok(())
    }
}
