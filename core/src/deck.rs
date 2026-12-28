//! Flashcard: hôm nay lật những thẻ nào. Người dùng tự viết thẻ, hoặc app lấy từ mới từ một nguồn có sẵn trên mạng rồi
//! cất vào máy (`blitz_ai::deck`), nên lượt của hôm nay chạy được khi mất mạng.
//!
//! Bỏ vài ngày thì không có gì dồn lại: từ mới vẫn từng ấy mỗi ngày, và thẻ ôn có trần.

use crate::data::Data;
use crate::id;
use crate::model::{Flashcard, Id, Prefs, Tongue, WordLevel};
use crate::rules::{CARD_STEPS, STOCK_FULL, STOCK_LOW, WORDS_LEAST, WORDS_MOST};
use crate::time::{Clock, Day};

/// Lượt của hôm nay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Round<'a> {
    /// Những thẻ còn phải lật, thẻ đầu là thẻ đang hiện.
    pub cards: Vec<&'a Flashcard>,
    /// Hôm nay đã nhớ được mấy thẻ.
    pub knew: usize,
    /// Còn mấy từ chưa học cất trong máy, ngoài những từ của hôm nay.
    pub spare: usize,
}

/// Mặt mà widget đang hiện, ở desktop và ở điện thoại như nhau.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face<'a> {
    /// Chưa chọn học gì.
    Ask,
    Card(&'a Flashcard),
    /// Chỉ dùng thẻ tự viết mà chưa viết thẻ nào.
    Empty,
    /// Chưa lấy được từ nào từ trên mạng.
    Waiting,
    /// Hôm nay hết thẻ rồi.
    Over,
}

/// Id của thẻ cho một từ lấy trên mạng.
pub fn card_id(tongue: Tongue, word: &str) -> Id {
    id::derived(&["flashcard", tongue.as_str(), word])
}

/// Số từ mới mỗi ngày.
pub fn a_day(prefs: &Prefs) -> usize {
    prefs.words_a_day.clamp(WORDS_LEAST, WORDS_MOST).into()
}

/// Thẻ của ngôn ngữ đang học, và mọi thẻ tự viết.
fn mine<'a>(data: &'a Data, tongue: Tongue) -> impl Iterator<Item = &'a Flashcard> {
    data.flashcards.values().filter(move |c| c.is_own() || c.tongue == tongue)
}

/// Những từ đang cất trong máy mà chưa học, từ nào tới trước đứng trước.
fn stock(data: &Data, tongue: Tongue, level: WordLevel) -> Vec<&Flashcard> {
    let fresh = |c: &&Flashcard| !c.is_own() && c.tongue == tongue && c.level == level && c.first.is_none();
    let mut all: Vec<_> = data.flashcards.values().filter(fresh).collect();
    all.sort_by(|a, b| (a.rank, &a.id).cmp(&(b.rank, &b.id)));
    all
}

pub fn round<'a>(data: &'a Data, clock: &Clock) -> Round<'a> {
    let prefs = data.prefs();
    let Some(tongue) = prefs.tongue else { return Round::default() };
    let (today, a_day) = (clock.today(), a_day(&prefs));
    let seen_today = |c: &Flashcard| c.at.is_some_and(|at| clock.day_of(at) == today);
    let (mut learning, mut review, mut knew, mut met, mut reviewed) = (vec![], vec![], 0, 0, 0);
    for card in mine(data, tongue).filter(|c| c.first.is_some()) {
        let new = card.first == Some(today);
        let due = card.due.is_some_and(|d| d <= today);
        met += usize::from(new && !card.is_own());
        if !due && seen_today(card) {
            knew += 1;
            reviewed += usize::from(!new);
        }
        // Thẻ vừa chưa nhớ thì chắc chắn gặp lại trong hôm nay, dù đã chạm trần.
        if due && (new || seen_today(card)) {
            learning.push(card);
            reviewed += usize::from(!new);
        } else if due {
            review.push(card);
        }
    }
    review.sort_by(|a, b| (a.due, a.rank, &a.id).cmp(&(b.due, b.rank, &b.id)));
    review.truncate((CARD_STEPS.len() * a_day).saturating_sub(reviewed));

    let mut fresh = stock(data, tongue, prefs.word_level);
    let spare = fresh.split_off(a_day.saturating_sub(met).min(fresh.len())).len();
    // Thẻ chưa đụng tới đi trước, thẻ vừa chưa nhớ xuống cuối.
    learning.sort_by(|a, b| (a.at.filter(|_| seen_today(a)), a.rank, &a.id).cmp(&(b.at.filter(|_| seen_today(b)), b.rank, &b.id)));
    let again = learning.iter().position(|c| seen_today(c)).unwrap_or(learning.len());
    let missed = learning.split_off(again);
    Round { cards: [review, learning, fresh, missed].concat(), knew, spare }
}

pub fn face<'a>(data: &Data, round: &Round<'a>) -> Face<'a> {
    let Some(tongue) = data.prefs().tongue else { return Face::Ask };
    match round.cards.first() {
        Some(card) => Face::Card(card),
        None if round.knew > 0 || round.spare > 0 => Face::Over,
        None if tongue == Tongue::Own => if mine(data, tongue).next().is_none() { Face::Empty } else { Face::Over },
        None if stock(data, tongue, data.prefs().word_level).is_empty() => Face::Waiting,
        None => Face::Over,
    }
}

/// Những từ mà "Học thêm" sẽ đưa ra.
pub fn more<'a>(data: &'a Data, clock: &Clock) -> Vec<&'a Flashcard> {
    let (prefs, today) = (data.prefs(), clock.today());
    let Some(tongue) = prefs.tongue else { return vec![] };
    let met = mine(data, tongue).filter(|c| c.first == Some(today) && !c.is_own()).count();
    let rest = a_day(&prefs).saturating_sub(met);
    stock(data, tongue, prefs.word_level).into_iter().skip(rest).take(a_day(&prefs)).collect()
}

/// Nhớ được thì lần sau gặp lại ngày nào. `None` là đã thuộc, thôi không hỏi nữa.
pub fn next(step: u8, today: Day) -> Option<Day> {
    CARD_STEPS.get(usize::from(step)).map(|days| crate::time::add_days(today, *days))
}

/// Phải lấy thêm từ từ trên mạng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    pub tongue: Tongue,
    pub level: WordLevel,
    /// Từ kế tiếp trong danh sách của nguồn. `None` là bắt đầu từ đầu của trình độ này.
    pub from: Option<u32>,
    pub count: usize,
}

/// Còn thiếu bao nhiêu từ. Từ cất sẵn cho nhiều ngày, để mất mạng hay chưa mở app thì vẫn có mà học.
pub fn want(data: &Data) -> Option<Want> {
    let prefs = data.prefs();
    let (tongue, level) = (prefs.tongue.filter(|t| *t != Tongue::Own)?, prefs.word_level);
    let have = stock(data, tongue, level).len();
    if have >= a_day(&prefs) * STOCK_LOW {
        return None;
    }
    let from = data.flashcards.values().filter(|c| !c.is_own() && c.tongue == tongue && c.level == level).map(|c| c.rank + 1).max();
    Some(Want { tongue, level, from, count: a_day(&prefs) * STOCK_FULL - have })
}
