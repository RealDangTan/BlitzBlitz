//! Cất sẵn từ mới cho Flashcard. Sắp hết thì tự lấy thêm từ trên mạng (`blitz_ai::deck`), đủ dùng nhiều ngày, nên lúc mất
//! mạng hay lúc chỉ có widget trên điện thoại chạy thì vẫn có từ mà học.
//!
//! Bản thử (`BLITZ_DATA`) không tự lấy. Muốn thử cả phần này thì đặt thêm `BLITZ_WORDS`: `net` là các nguồn thật, còn lại là
//! địa chỉ của một thư mục web, xem `blitz_ai::deck::Source::at`.

use crate::{Shell, lock, sandbox};
use blitz_ai::Stop;
use blitz_ai::deck::Source;
use blitz_core::act::{Action, Dealing};
use blitz_core::deck::{self, Want};
use blitz_core::model::{Tongue, WordLevel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::Manager;

/// Lấy được bấy nhiêu từ thì cất ngay, để người vừa chọn ngôn ngữ không phải đợi cả đợt.
const BATCH: usize = 5;
/// Nghỉ giữa hai lần hỏi: máy chủ từ điển là của cộng đồng.
const PAUSE: Duration = Duration::from_millis(150);
/// Lấy hỏng, như lúc mất mạng, thì bấy lâu sau thử lại.
const RETRY: Duration = Duration::from_secs(3 * 60);
/// Danh sách không còn từ nào mới, hoặc đang lấy dở: bấy lâu nữa mới hỏi.
const LONG: Duration = Duration::from_secs(6 * 3600);

/// Tới lúc này mới hỏi lại cho ngôn ngữ và trình độ đó.
#[derive(Default)]
pub struct Words(Mutex<Option<(Tongue, WordLevel, Instant)>>);

/// Xem còn đủ từ không, thiếu thì lấy ở một luồng riêng. Gọi từ nhịp chạy nền.
pub fn look(shell: &Shell) {
    let other = std::env::var("BLITZ_WORDS").ok().filter(|v| !v.is_empty());
    if sandbox().is_some() && other.is_none() {
        return;
    }
    #[cfg(target_os = "android")]
    if crate::phone::is_closed(shell) {
        return;
    }
    let Some(want) = deck::want(shell.home().data()) else { return };
    {
        let mut wait = lock(&shell.words.0);
        if wait.is_some_and(|(tongue, level, at)| (tongue, level) == (want.tongue, want.level) && Instant::now() < at) {
            return;
        }
        *wait = Some((want.tongue, want.level, Instant::now() + LONG));
    }
    let shell = shell.app.state::<Arc<Shell>>().inner().clone();
    std::thread::spawn(move || {
        let source = other.filter(|at| at != "net").map_or_else(Source::default, |at| Source::at(&at));
        let wait = match fill(&shell, source, want) {
            Ok(true) => None,
            Ok(false) => Some(LONG),
            Err(e) => {
                eprintln!("lấy từ mới: {e}");
                Some(RETRY)
            }
        };
        let mut now = lock(&shell.words.0);
        // Trong lúc đó người dùng có thể đã đổi ngôn ngữ, và lượt lấy cho ngôn ngữ mới đang chạy.
        if now.is_some_and(|(tongue, level, _)| (tongue, level) == (want.tongue, want.level)) {
            *now = wait.map(|wait| (want.tongue, want.level, Instant::now() + wait));
        }
    });
}

/// Trả về đã lấy đủ hay chưa. Chưa đủ là danh sách của nguồn đã hết.
fn fill(shell: &Shell, source: Source, want: Want) -> Result<bool, String> {
    let stop = Stop::new();
    let shelf = source.open(want.tongue, &stop)?;
    let mut rank = want.from.unwrap_or_else(|| shelf.start(want.level));
    let mut left = want.count;
    while left > 0 {
        let mut cards = vec![];
        while cards.len() < BATCH.min(left) {
            let Some(id) = shelf.id(rank) else { break };
            if !shell.home().data().flashcards.contains_key(&id) {
                cards.extend(shelf.card(rank, want.level, &stop)?);
                std::thread::sleep(PAUSE);
            }
            rank += 1;
        }
        let over = cards.len() < BATCH.min(left);
        left -= cards.len();
        let prefs = shell.home().data().prefs();
        if (prefs.tongue, prefs.word_level) != (Some(want.tongue), want.level) {
            return Ok(true);
        }
        if !cards.is_empty() {
            shell.change(|h| h.act(Action::Deck(Dealing::Stock(cards)))).map_err(|e| e.0)?;
        }
        if over {
            return Ok(false);
        }
    }
    Ok(true)
}
