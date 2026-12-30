//! Nói để thêm việc: chữ hiện dần trong ô Add task, ngày giờ và nơi để thành chip ngay lúc đang nói. Nói xong thì sửa tiếp
//! hoặc thêm luôn, như một việc gõ tay. Khung chat cũng nói được, nhưng chỉ đổi thành chữ trong ô gõ.
use super::chat::feel_net;
use super::ear::{Ear, Heard, Piece, Rest, join};
use super::mic::Mic;
use super::spoken::{ask_zet, call_back, in_sight, lay, read};
use crate::prelude::*;
use blitz_core::list::Place;
use blitz_core::wire::{Go, Oops};
use kit::bridge::api;
use std::cell::{Cell, RefCell};

/// Nói lâu hơn thế này thì tự dừng, để quên tắt cũng không thu mãi.
const LONGEST_MS: u64 = 120_000;
/// Chừng này mili giây lại xem micro có lời mới không.
const TICK_MS: u64 = 150;

thread_local! {
    static EAR: RefCell<Option<Ear>> = const { RefCell::new(None) };
    /// Lượt nói thứ mấy. Kết quả của lượt đã đóng tới muộn thì bỏ.
    static TURN: Cell<u32> = const { Cell::new(0) };
    /// Lần dán gần nhất: bản nháp sau khi đọc, và bản nháp còn nguyên chữ đã dán.
    static PASTED: RefCell<Option<(Draft, Draft)>> = const { RefCell::new(None) };
}

fn next_turn() -> u32 {
    EAR.take();
    TURN.set(TURN.get() + 1);
    TURN.get()
}

fn over(turn: u32) -> bool {
    TURN.get() != turn
}

fn with_ear<T>(f: impl FnOnce(&mut Ear) -> T) -> Option<T> {
    EAR.with_borrow_mut(|ear| ear.as_mut().map(f))
}

fn step(s: State) -> Option<VoiceStep> {
    s.voice.with_untracked(|v| v.as_ref().map(|v| v.step))
}

/// Sang bước khác. Nút vừa bấm mất theo bước cũ, nên phải giữ con trỏ lại trong màn thì Escape mới còn chạy.
fn turn_to(s: State, to: VoiceStep) {
    s.voice.update(|v| {
        if let Some(v) = v {
            v.step = to;
        }
    });
    s.stay();
}

/// Chữ hiện trong ô Add task lúc đang nói: những gì đã gõ, rồi tới những gì nghe được. `None` là không nói.
pub fn spoken_so_far(s: State) -> Option<String> {
    s.voice.with(|v| v.as_ref().map(|v| join(&v.base.title, &v.text)))
}

/// Mở micro và nghe ngay trong ô Add task. Đang nghe mà gọi lần nữa là nói xong. Máy chưa nghe được bằng cách nào thì chỉ
/// đường tới Cài đặt.
pub fn listen(s: State) {
    match step(s) {
        Some(VoiceStep::Listen) => return finish_voice(s),
        Some(_) => return,
        None if s.chat_mic.get_untracked() == "think" => return s.app.say(t!("Đợi mình chép xong câu trước đã nhé.")),
        None => {}
    }
    close_voice(s);
    to_the_bar(s);
    let was_open = s.bar.get_untracked();
    batch(|| {
        s.pop.set(Pop::Shut);
        s.zet.set(false);
        s.bare.set(false);
        s.sent.set(false);
        if !was_open {
            s.big.set(false);
            s.deep.set(false);
        }
        s.voice.set(Some(Voice { base: s.draft.get_untracked(), was_open, ..Voice::default() }));
        s.bar.set(true);
    });
    s.stay();
    let turn = next_turn();
    spawn_local(async move {
        let Some(ear) = ear_for(s, turn).await else { return };
        EAR.set(Some(ear));
        turn_to(s, VoiceStep::Listen);
        // Có con trỏ trong ô thì Enter là nói xong. Máy chạm thì thôi, kẻo bàn phím che mất màn.
        if !s.touch {
            s.focus_bar();
        }
        s.later("voice", LONGEST_MS, move || finish_voice(s));
        tick(s, turn);
    });
}

/// Archive, Để sau và Đã thôi không có thanh Add task, nên ở đó thì về Inbox.
pub(super) fn to_the_bar(s: State) {
    if s.place.with_untracked(|p| matches!(p, Place::Archive | Place::Someday | Place::Dropped)) {
        s.go(Place::Inbox);
    }
}

/// Micro đã mở cho lượt `turn`. `None` là lượt đã bị bỏ, hoặc không mở được và người dùng đã được báo.
async fn ear_for(s: State, turn: u32) -> Option<Ear> {
    let pack = api::voice_pack().await;
    if over(turn) {
        return None;
    }
    let pack = match pack {
        Ok(pack) => pack,
        Err(e) => {
            close_voice(s);
            s.app.say(e.0);
            return None;
        }
    };
    if !pack.ready && !pack.far {
        close_voice(s);
        let text = match pack.part {
            // Android, macOS và Linux không có gói nghe, chỉ có đường API.
            _ if s.touch || bridge::is_mac() || bridge::is_linux() => t!("Muốn nói thì bạn thêm khóa API và bật nghe qua API trong Cài đặt nhé.").into(),
            Some(p) => t!("Gói nghe tiếng Việt đang tải, được {p}%.", p),
            None => t!("Máy chưa nghe được tiếng Việt. Bạn tải gói nghe, hoặc bật nghe qua API trong Cài đặt nhé.").into(),
        };
        s.app.say_button(text, t!("Mở Cài đặt"), move |()| s.app.go.set(Some(Go::Settings("ai".into()))));
        return None;
    }
    let id = s.app.local.with_untracked(|l| l.mic.clone());
    let mic = Mic::open(&id).await;
    // Người dùng đóng trong lúc máy còn hỏi quyền micro thì micro tự tắt ở đây.
    if over(turn) {
        return None;
    }
    match mic {
        Ok(mic) => Some(Ear::new(mic, pack.far)),
        Err(e) => {
            close_voice(s);
            s.app.say(e.0);
            None
        }
    }
}

/// Trong lúc nghe: có lời mới thì gửi đi để chữ hiện dần.
fn tick(s: State, turn: u32) {
    if over(turn) {
        return;
    }
    if let Some(piece) = with_ear(Ear::next).flatten() {
        send(s, turn, piece);
    }
    s.later("ear", TICK_MS, move || tick(s, turn));
}

fn send(s: State, turn: u32, piece: Piece) {
    spawn_local(async move {
        let heard = api::voice_hear(&piece.wav).await;
        if over(turn) {
            return;
        }
        match with_ear(|ear| ear.got(piece.end, heard)).flatten() {
            None => {}
            Some(Heard::SoFar(text)) => show(s, turn, text),
            Some(Heard::Whole(text, trouble)) => settle(s, turn, text, trouble),
            Some(Heard::Again) => wrap_up(s, turn),
        }
    });
}

/// Nói xong. Chữ thường đã có gần đủ, nên chỉ còn đợi phần cuối.
pub fn finish_voice(s: State) {
    if step(s) != Some(VoiceStep::Listen) {
        return;
    }
    s.never("voice");
    s.never("ear");
    turn_to(s, VoiceStep::Think);
    s.never("mood");
    s.mood.set("dance");
    wrap_up(s, TURN.get());
}

fn wrap_up(s: State, turn: u32) {
    match with_ear(Ear::finish) {
        None => close_voice(s),
        Some(Rest::Ready(text)) => settle(s, turn, text, None),
        Some(Rest::Wait) => {}
        Some(Rest::Send(piece)) => send(s, turn, piece),
    }
}

/// Chữ tới lúc này: hiện trong ô, và điền trước những chip đã đọc được.
fn show(s: State, turn: u32, text: String) {
    if s.voice.with_untracked(|v| v.as_ref().is_none_or(|v| v.text == text)) {
        return;
    }
    s.voice.update(|v| {
        if let Some(v) = v {
            v.text = text.clone();
        }
    });
    // Câu dài hơn ô thì cho thấy phần vừa nói.
    request_animation_frame(move || {
        if let Some(el) = s.bar_in.get_untracked() {
            el.set_scroll_left(el.scroll_width());
        }
    });
    spawn_local(async move {
        let heard = read(&text).await;
        let base = s.voice.with_untracked(|v| v.as_ref().filter(|v| v.text == text).map(|v| v.base.clone()));
        if let Some(base) = base.filter(|_| !over(turn)) {
            fill_in(s, lay(&base, heard));
        }
    });
}

/// Đủ chữ rồi: thành bản nháp trong ô Add task, dùng được ngay. Zét đọc lại ở phía sau cho kỹ hơn.
fn settle(s: State, turn: u32, text: String, trouble: Option<Oops>) {
    if text.is_empty() {
        let seen = in_sight(s);
        close_voice(s);
        match trouble {
            Some(e) => s.app.say(e.0),
            // Mở micro rồi bỏ đi mà chưa nói gì thì thôi.
            None if !seen => {}
            None => s.app.say_button(t!("Mình chưa nghe rõ câu nào."), t!("Nói lại"), move |()| listen(s)),
        }
        return;
    }
    if let Some(e) = trouble {
        s.app.say(e.0);
    }
    feel_net(s);
    spawn_local(async move {
        let heard = read(&text).await;
        if over(turn) {
            return;
        }
        let Some(base) = s.voice.with_untracked(|v| v.as_ref().map(|v| v.base.clone())) else { return };
        EAR.take();
        let (seat, more) = (s.seat.get_untracked(), s.more.get_untracked());
        let before = s.spoken.get_untracked().filter(|x| x.is_untouched(&base, seat.as_ref(), &more));
        batch(|| {
            s.voice.set(None);
            fill_in(s, lay(&base, heard));
            s.mood.set("idle");
        });
        // Xem lại thấy đúng thì Enter là thêm.
        if hands_free(s) {
            if s.touch { s.stay() } else { s.focus_bar() }
        }
        if s.offline.get_untracked() {
            s.spoken.set(None);
            return call_back(s);
        }
        match before {
            // Câu trước còn nguyên trong thanh thì Zét đọc cả hai, để "à không, 9 giờ" sửa được câu trước.
            Some(x) => ask_zet(s, format!("{}. {text}", x.text), x.base, x.kept),
            None => ask_zet(s, text, base, more),
        }
    });
}

/// Con trỏ không ở chỗ nào khác ngoài thanh Add task. Đang gõ dở ở nơi khác thì đừng giành con trỏ.
fn hands_free(s: State) -> bool {
    let Some(bar) = s.bar_box.get_untracked().filter(|_| in_sight(s)) else { return false };
    document().active_element().is_none_or(|at| {
        at.tag_name() == "BODY" || bar.contains(Some(&at)) || s.root.get_untracked().is_some_and(|r| r.is_same_node(Some(&at)))
    })
}

/// Ghi vào bản nháp của thanh. Mô tả thì giữ nguyên: lời nói không đụng tới nó, mà ảnh đang cất dở vẫn có thể vào đó.
fn fill_in(s: State, new: Draft) {
    s.draft.update(|d| {
        let note = std::mem::take(&mut d.note);
        *d = Draft { note, ..new };
    });
}

/// Người dùng còn đang nói, hoặc sắp nói được. Nói xong rồi thì câu nói không còn bị Escape hay nút Back bỏ mất.
pub fn speaking(s: State) -> bool {
    s.voice.with(|v| v.as_ref().is_some_and(|v| v.step != VoiceStep::Think))
}

/// Rời chỗ đang nói: bấm chỗ khác, thu thanh lại, đóng khung chat hay sang màn khác. Micro tắt, nhưng những gì đã nói vẫn
/// được chép và đọc nốt.
pub fn leave_voice(s: State) {
    match s.chat_mic.get_untracked() {
        "open" => close_voice(s),
        "listen" => write_down(s),
        _ => {}
    }
    match step(s) {
        Some(VoiceStep::Open) => close_voice(s),
        Some(VoiceStep::Listen) => finish_voice(s),
        Some(VoiceStep::Think) | None => {}
    }
}

/// Bỏ hẳn lượt nói: chỉ khi người dùng bấm Bỏ hoặc Escape. Micro tắt theo, bản nháp về như trước khi nói. Câu mà Zét đang
/// đọc thì không liên quan.
pub fn close_voice(s: State) {
    next_turn();
    s.never("voice");
    s.never("ear");
    drop_dictation(s);
    let Some(v) = s.voice.get_untracked() else { return };
    batch(|| {
        s.voice.set(None);
        fill_in(s, v.base);
        s.mood.set("idle");
        if !v.was_open {
            s.bar.set(false);
        }
    });
    if !v.was_open {
        s.blur_bar();
    }
    s.stay();
    if v.step != VoiceStep::Open {
        quiet();
    }
}

/// Báo app thôi nghe câu đang dở.
fn quiet() {
    spawn_local(async {
        let _ = api::voice_quiet().await;
    });
}

// ---- Chữ dán vào ô tên

/// Chữ vừa dán vào cuối ô tên: đọc như một câu nói, vì các app chép giọng nói đưa chữ vào bằng cách dán. `before` là chữ
/// đứng trước chỗ dán. Chỉ đọc trên máy, không nhờ AI: người dùng có thể dán thứ riêng tư.
pub fn read_pasted(s: State, before: String, said: String) {
    // Một từ trơ trọi, như một đường link hay một mã số, thì không phải câu nói.
    if said.split_whitespace().nth(1).is_none() {
        return;
    }
    let base = Draft { title: before, ..s.draft.get_untracked() };
    // Đợi trình duyệt đặt chữ vào ô rồi mới biết bản nháp trước khi đọc trông thế nào.
    s.later("pasted", 0, move || {
        let Some(raw) = s.draft.try_get_untracked() else { return };
        spawn_local(async move {
            let heard = read(&said).await;
            let untouched = s.draft.try_with_untracked(|d| *d == raw) == Some(true);
            if !untouched || !tells(&heard) {
                return;
            }
            fill_in(s, lay(&base, heard));
            PASTED.set(Some((s.draft.get_untracked(), raw)));
        });
    });
}

/// Ctrl+Z ngay sau khi dán: trả lại nguyên chữ đã dán. `false` là không có gì để trả lại.
pub fn undo_pasted(s: State) -> bool {
    let raw = PASTED.with_borrow(|p| p.as_ref().filter(|(read, _)| s.draft.with_untracked(|d| d == read)).map(|(_, raw)| raw.clone()));
    let Some(raw) = raw else { return false };
    s.draft.set(raw);
    true
}

/// Câu này có nói thêm điều gì ngoài tên việc không.
fn tells(heard: &Draft) -> bool {
    Draft { title: String::new(), ..heard.clone() } != Draft::default()
}

// ---- Khung chat

/// Nút micro của khung chat: bấm để nói, bấm nữa là xong. Chữ nghe được vào ô gõ, người dùng đọc lại rồi mới gửi.
pub(super) fn dictate(s: State) {
    match s.chat_mic.get_untracked() {
        "listen" => write_down(s),
        // Đang đợi Zét trả lời thì chưa gửi thêm được, nên cũng chưa nói.
        "" if s.chat_busy.get_untracked() => {}
        "" if step(s) == Some(VoiceStep::Think) => s.app.say(t!("Đợi mình chép xong câu trước đã nhé.")),
        "" => {
            close_voice(s);
            let turn = TURN.get();
            s.chat_mic.set("open");
            spawn_local(async move {
                let Some(ear) = ear_for(s, turn).await else { return };
                EAR.set(Some(ear));
                s.chat_mic.set("listen");
                s.later("voice", LONGEST_MS, move || write_down(s));
            });
        }
        // Bấm lúc còn đang mở micro hay đang đổi tiếng thành chữ là thôi.
        _ => close_voice(s),
    }
}

/// Đổi đoạn vừa nói thành chữ, nối vào sau những gì đã gõ.
fn write_down(s: State) {
    let Some(sound) = EAR.take().map(Ear::whole) else { return };
    let turn = next_turn();
    s.never("voice");
    s.chat_mic.set("think");
    s.never("mood");
    s.mood.set("dance");
    feel_net(s);
    spawn_local(async move {
        let heard = api::voice_hear(&sound).await;
        if over(turn) {
            return;
        }
        s.chat_mic.set("");
        s.mood.set("idle");
        match heard.map(|t| t.trim().to_owned()) {
            // Đóng khung chat khi chưa nói gì thì thôi.
            Ok(said) if said.is_empty() && !s.zet.get_untracked() => {}
            Ok(said) if said.is_empty() => s.app.say(t!("Mình chưa nghe rõ câu nào.")),
            Ok(said) => s.chat_text.update(|typed| {
                if !typed.is_empty() && !typed.ends_with(char::is_whitespace) {
                    typed.push(' ');
                }
                typed.push_str(&said);
            }),
            Err(e) => s.app.say(e.0),
        }
    });
}

/// Bỏ lượt nói của khung chat, nếu đang có.
fn drop_dictation(s: State) {
    let was = s.chat_mic.get_untracked();
    if was.is_empty() {
        return;
    }
    s.chat_mic.set("");
    if was == "think" {
        s.mood.set("idle");
        quiet();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_left_as_it_was_pasted() {
        assert!(!tells(&Draft { title: "Gọi khách.".into(), ..Draft::default() }));
        assert!(tells(&Draft { title: "Gọi khách".into(), folder: Some("viec".into()), ..Draft::default() }));
        assert!(tells(&Draft { title: "Gọi khách".into(), tags: vec!["a".into()], ..Draft::default() }));
    }
}
