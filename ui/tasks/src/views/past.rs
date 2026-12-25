//! Lịch sử trò chuyện với Zét, cất trên máy này. Lấy lại một cuộc thì đọc và nói tiếp được, còn đề nghị cũ không bấm được
//! nữa: dữ liệu đã đổi từ lúc đó, bấm hay hoàn tác đều có thể đè lên việc mới.
use super::chat::{HELLO, plan_of};
use super::voice::close_voice;
use crate::parts::{ChatRow, PastLine};
use crate::prelude::*;
use blitz_core::fmt::stamp;
use blitz_core::wire::{ChatSaved, Link};
use kit::bridge::{api, is_native};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

/// Tên của một cuộc lấy chừng này chữ của câu đầu.
const TITLE: usize = 80;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Line {
    me: bool,
    text: String,
    ids: Vec<Id>,
    plan: Option<Closed>,
}

/// Một đề nghị đã khép lại, chỉ còn để xem.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Closed {
    rows: Vec<ChatRow>,
    said: String,
    ok: bool,
}

/// Id cho một tin mới. Không bao giờ trùng tin đã có, kể cả tin của cuộc khác.
pub(super) fn next_id(s: State) -> u32 {
    let id = s.chat_seq.get_value() + 1;
    s.chat_seq.set_value(id);
    id
}

fn line(d: &Data, today: Day, links: &[Link], m: &Msg) -> Line {
    let plan = m.plan.as_ref().map(|p| {
        let shown = plan_of(d, today, links, p);
        let said = if p.state == OfferState::Ask { t!("Chưa làm").into() } else { shown.said };
        Closed { rows: shown.rows, said, ok: p.state == OfferState::Done }
    });
    Line { me: m.me, text: m.text.clone(), ids: m.ids.clone(), plan }
}

fn msg(id: u32, l: Line) -> Msg {
    let plan = l.plan.map(|p| {
        let state = if p.ok { OfferState::Done } else { OfferState::Past };
        Offer { state, rows: p.rows, said: p.said, ..Offer::default() }
    });
    Msg { id, me: l.me, text: l.text, ids: l.ids, plan, ..Msg::default() }
}

/// Cất cuộc đang mở. Người dùng chưa nói gì thì không có gì để cất.
pub(super) fn save(s: State) {
    let all = s.chat.get_untracked();
    let Some(first) = all.iter().find(|m| m.me) else { return };
    let title = first.text.chars().take(TITLE).collect();
    let at = s.app.now().now;
    if s.chat_id.with_value(String::is_empty) {
        s.chat_id.set_value(format!("c{at}"));
    }
    let (today, links) = (s.today(), s.app.local.with_untracked(|l| l.links.clone()));
    let lines: Vec<Line> = s.app.peek(|d| all.iter().filter(|m| m.id != HELLO).map(|m| line(d, today, &links, m)).collect());
    let chat = ChatSaved { id: s.chat_id.get_value(), at, title, lines: serde_json::to_string(&lines).unwrap_or_default() };
    spawn_local(async move {
        // Bản xem trong trình duyệt không có phần nền để cất.
        if let Err(e) = api::chat_keep(&chat).await
            && is_native()
        {
            s.app.say(e.0);
        }
    });
}

/// Bấm một nút trên đầu khung chat: mở bảng đó, bấm lần nữa thì về lại cuộc trò chuyện.
pub(super) fn turn_panel(s: State, to: &'static str) {
    // Bảng che mất ô gõ, nên micro của khung chat cũng phải tắt.
    if !s.chat_mic.get_untracked().is_empty() {
        close_voice(s);
    }
    let to = if s.chat_panel.get_untracked() == to { "" } else { to };
    s.chat_panel.set(to);
    s.stay();
    match to {
        "past" => spawn_local(async move {
            match api::chats().await {
                Ok(mut all) => {
                    all.sort_by_key(|c| Reverse(c.at));
                    s.chat_past.set(all);
                }
                Err(e) if is_native() => s.app.say(e.0),
                Err(_) => {}
            }
        }),
        "trace" => spawn_local(async move {
            match api::ai_traces().await {
                Ok(got) => s.chat_trace.set(got),
                Err(e) if is_native() => s.app.say(e.0),
                Err(_) => {}
            }
        }),
        _ => {}
    }
}

/// Các dòng của bảng lịch sử.
pub(super) fn past_lines(s: State) -> Vec<PastLine> {
    let clock = s.app.clock.get();
    let now = s.chat_id.get_value();
    let line = |c: &ChatSaved| PastLine { id: c.id.clone(), title: c.title.clone(), when: stamp(&clock, c.at), open: c.id == now };
    s.chat_past.with(|all| all.iter().map(line).collect())
}

/// Mở lại một cuộc trong lịch sử. Đang đợi Zét trả lời thì thôi, để câu trả lời không rơi sang cuộc khác.
pub(super) fn open_saved(s: State, id: &str) {
    if s.chat_busy.get_untracked() {
        return;
    }
    let Some(saved) = s.chat_past.with_untracked(|all| all.iter().find(|c| c.id == id).cloned()) else { return };
    let lines: Vec<Line> = serde_json::from_str(&saved.lines).unwrap_or_default();
    // Đọc không ra thì không mở, kẻo câu sau đè mất cuộc đã cất.
    if lines.is_empty() {
        return s.app.say(t!("Mình không đọc được cuộc trò chuyện này."));
    }
    let all: Vec<Msg> = lines.into_iter().map(|l| msg(next_id(s), l)).collect();
    s.chat_id.set_value(saved.id);
    s.chat.set(all);
    s.chat_panel.set("");
    s.stay();
}

/// Bắt đầu một cuộc mới. Cuộc đang mở đã nằm trong lịch sử.
pub(super) fn start_new(s: State) {
    if s.chat_busy.get_untracked() {
        return;
    }
    s.chat_id.set_value(Id::new());
    s.chat.set(Vec::new());
    s.chat_panel.set("");
    s.stay();
}

/// Xóa một cuộc khỏi lịch sử, kèm nút Hoàn tác trong thông báo.
pub(super) fn forget(s: State, id: &str) {
    if s.chat_busy.get_untracked() {
        return;
    }
    let Some(gone) = s.chat_past.with_untracked(|all| all.iter().find(|c| c.id == id).cloned()) else { return };
    s.chat_past.update(|all| all.retain(|c| c.id != gone.id));
    if s.chat_id.with_value(|now| *now == gone.id) {
        s.chat_id.set_value(Id::new());
        s.chat.set(Vec::new());
    }
    s.stay();
    let id = gone.id.clone();
    spawn_local(async move {
        if let Err(e) = api::chat_forget(&id).await
            && is_native()
        {
            s.app.say(e.0);
        }
    });
    s.app.say_button(t!("Đã xóa cuộc trò chuyện"), t!("Hoàn tác"), move |()| {
        let back = gone.clone();
        s.chat_past.update(|all| {
            all.push(back.clone());
            all.sort_by_key(|c| Reverse(c.at));
        });
        spawn_local(async move {
            if let Err(e) = api::chat_keep(&back).await
                && is_native()
            {
                s.app.say(e.0);
            }
        });
    });
}
