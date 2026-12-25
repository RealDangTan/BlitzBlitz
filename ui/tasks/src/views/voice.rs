//! Nói để thêm việc: thu tiếng, đổi thành chữ, tách thành bản nháp, rồi cho xem lại trước khi thêm. Khung chat cũng nói
//! được, nhưng chỉ đổi thành chữ trong ô gõ.
use super::chat::feel_net;
use super::mic::Mic;
use crate::prelude::*;
use crate::screen::pick::{PickChips, PickDate, PickLevel, PickPlace, Sketch};
use blitz_core::act::Action;
use blitz_core::wire::Go;
use kit::bridge::{api, is_native};
use std::cell::{Cell, RefCell};

/// Nói lâu hơn thế này thì tự dừng, để quên tắt cũng không thu mãi.
const LONGEST_MS: u64 = 120_000;

thread_local! {
    static MIC: RefCell<Option<Mic>> = const { RefCell::new(None) };
    /// Lượt nói thứ mấy. Kết quả của lượt đã đóng tới muộn thì bỏ.
    static TURN: Cell<u32> = const { Cell::new(0) };
}

fn next_turn() -> u32 {
    MIC.take();
    TURN.set(TURN.get() + 1);
    TURN.get()
}

fn over(turn: u32) -> bool {
    TURN.get() != turn
}

/// Đổi nội dung thẻ. Nút vừa bấm mất theo bước cũ, nên phải giữ con trỏ lại trong màn thì Escape mới còn chạy.
fn turn_to(s: State, card: Option<Voice>) {
    s.voice.set(card);
    s.stay();
}

/// Mở micro và bắt đầu nghe. Chưa có gói nghe và cũng chưa bật nghe qua API thì chỉ đường tới Cài đặt.
pub fn listen(s: State) {
    batch(|| {
        s.pop.set(Pop::Shut);
        s.bar.set(false);
        s.zet.set(false);
    });
    if s.touch && is_native() {
        s.app.say(t!("Trên {} bạn gõ bằng nút micro của bàn phím nhé.", kit::screen::handheld()));
        s.focus_bar();
        return;
    }
    let turn = next_turn();
    drop_dictation(s);
    spawn_local(async move {
        let Some(mic) = mic_for(s, turn).await else { return };
        MIC.set(Some(mic));
        turn_to(s, Some(Voice::default()));
        s.later("voice", LONGEST_MS, move || think(s));
    });
}

/// Micro đã mở cho lượt `turn`. `None` là lượt đã bị bỏ, hoặc không mở được và người dùng đã được báo.
async fn mic_for(s: State, turn: u32) -> Option<Mic> {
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
        Ok(mic) => Some(mic),
        Err(e) => {
            close_voice(s);
            s.app.say(e.0);
            None
        }
    }
}

/// Nút micro của khung chat: bấm để nói, bấm nữa là xong. Chữ nghe được vào ô gõ, người dùng đọc lại rồi mới gửi.
pub(super) fn dictate(s: State) {
    match s.chat_mic.get_untracked() {
        "listen" => write_down(s),
        // Đang đợi Zét trả lời thì chưa nói được: hai câu hỏi cùng lúc thì câu sau cắt câu trước.
        "" if s.chat_busy.get_untracked() => {}
        "" => {
            let turn = next_turn();
            s.chat_mic.set("open");
            spawn_local(async move {
                let Some(mic) = mic_for(s, turn).await else { return };
                MIC.set(Some(mic));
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
    let Some(sound) = MIC.take().map(Mic::finish) else { return };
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
        stop_ai();
    }
}

fn stop_ai() {
    spawn_local(async {
        let _ = api::ai_stop().await;
    });
}

/// Nói xong: đổi tiếng thành chữ, rồi thành bản nháp.
fn think(s: State) {
    let Some(sound) = MIC.take().map(Mic::finish) else { return };
    let turn = next_turn();
    s.never("voice");
    turn_to(s, Some(Voice { step: VoiceStep::Think, ..Voice::default() }));
    s.never("mood");
    s.mood.set("dance");
    feel_net(s);
    spawn_local(async move {
        let text = match api::voice_hear(&sound).await {
            _ if over(turn) => return,
            Ok(text) => text.trim().to_owned(),
            Err(e) => {
                close_voice(s);
                return s.app.say(e.0);
            }
        };
        if text.is_empty() {
            close_voice(s);
            s.app.say_button(t!("Mình chưa nghe rõ câu nào."), t!("Nói lại"), move |()| listen(s));
            return;
        }
        s.voice.update(|v| {
            if let Some(v) = v {
                v.text = text.clone();
            }
        });
        let draft = if s.offline.get_untracked() { None } else { draft_of(&text).await };
        if over(turn) {
            return;
        }
        let draft = draft.unwrap_or_else(|| Draft { title: text.clone(), ..Draft::default() });
        let seat = (draft.folder.is_some() || draft.section.is_some()).then(|| Seat { folder: draft.folder.clone(), section: draft.section.clone() });
        turn_to(s, Some(Voice { step: VoiceStep::Review, text, draft, seat, open: Pop::Shut }));
        s.mood.set("idle");
    });
}

async fn draft_of(said: &str) -> Option<Draft> {
    let plan = api::ai_draft(said).await.ok()?;
    plan.actions.into_iter().find_map(|a| if let Action::Add(d) = a { Some(d) } else { None })
}

/// Đóng thẻ. Micro tắt theo, và câu đang tách dở thì bỏ.
pub fn close_voice(s: State) {
    next_turn();
    s.never("voice");
    drop_dictation(s);
    let Some(v) = s.voice.get_untracked() else { return };
    turn_to(s, None);
    s.mood.set("idle");
    if v.step == VoiceStep::Think {
        stop_ai();
    }
}

fn sketch(s: State) -> Sketch {
    let change = move |f: Box<dyn FnOnce(&mut Voice)>| s.voice.update(|v| if let Some(v) = v { f(v) });
    Sketch {
        draft: calc(move || s.voice.with(|v| v.as_ref().map(|v| v.draft.clone()).unwrap_or_default())),
        seat: calc(move || s.voice.with(|v| v.as_ref().and_then(|v| v.seat.clone()))),
        set: Callback::new(move |d| change(Box::new(move |v| v.draft = d))),
        sit: Callback::new(move |to| change(Box::new(move |v| v.seat = to))),
    }
}

fn open(s: State, to: Pop) {
    s.voice.update(|v| {
        if let Some(v) = v {
            v.open = if v.open == to { Pop::Shut } else { to };
        }
    });
}

fn opened(s: State) -> Memo<Pop> {
    Memo::new(move |_| s.voice.with(|v| v.as_ref().filter(|v| v.step == VoiceStep::Review).map_or(Pop::Shut, |v| v.open)))
}

fn add(s: State) {
    let draft = sketch(s).draft.get_untracked();
    if !draft.is_ready() {
        return;
    }
    let home = untrack(|| sketch(s).home(s));
    close_voice(s);
    s.add(Draft { folder: home.folder, section: home.section, ..draft }, move |_| s.react("jump"));
}

#[component]
fn Card() -> impl IntoView {
    let s = State::here();
    let (phone, x, open_now) = (s.phone, sketch(s), opened(s));
    // Sang tab khác lúc đang nghe: thẻ không còn trên màn thì micro cũng phải tắt.
    on_cleanup(move || {
        if s.voice.with_untracked(|v| v.as_ref().is_some_and(|v| v.step == VoiceStep::Listen)) {
            close_voice(s);
        }
    });
    let data = calc(move || {
        let v = s.voice.get().unwrap_or_default();
        let empty = v.text.is_empty();
        let text = match v.step {
            VoiceStep::Listen if empty => t!("Bạn nói đi…").into(),
            VoiceStep::Think if empty => t!("Đang đổi giọng nói thành chữ…").into(),
            _ => v.text,
        };
        let row = if phone { 32 } else { 48 };
        let name_rows = v.draft.title.chars().count().div_ceil(row).max(1);
        VoiceData { step: v.step, text, quiet: empty, offline: s.offline.get(), name: v.draft.title, name_rows }
    });
    let shut = On::from(move |()| open(s, Pop::Shut));
    view! {
        <VoiceCard data=data phone=phone picking=calc(move || !phone && open_now.get() != Pop::Shut)
            chips=move || view! { <PickChips x=x all=true open=move |p| open(s, p) /> }
            on_cancel=move |_| close_voice(s) on_stop=move |_| think(s) on_again=move |_| listen(s)
            on_name=move |t: String| x.change(|d| d.title = t) on_add=move |()| add(s)>
            {move || match open_now.get() {
                _ if phone => ().into_any(),
                Pop::Date => view! { <PickDate x=x /> }.into_any(),
                Pop::Matrix => view! { <PickLevel x=x done=On::default() /> }.into_any(),
                Pop::Place => view! { <PickPlace x=x tall=330.0 done=shut /> }.into_any(),
                _ => ().into_any(),
            }}
        </VoiceCard>
    }
}

/// Máy tính: thẻ mọc lên từ thanh Add task.
#[component]
pub fn VoicePop() -> impl IntoView {
    let s = State::here();
    let on = Memo::new(move |_| !s.phone && s.voice.with(Option::is_some));
    view! {
        <Show when=yes!(on)>
            <div style="width: min(620px, 100cqw - 44px); pointer-events: auto; filter: drop-shadow(0 8px 14px rgba(35, 40, 74, .13)); animation: bz-rise .22s ease">
                <Card />
            </div>
        </Show>
    }
}

/// Điện thoại: thẻ là một tấm ở đáy, bảng chọn là tấm thứ hai đè lên nó.
#[component]
pub fn VoiceSheet() -> impl IntoView {
    let s = State::here();
    let on = Memo::new(move |_| s.phone && s.voice.with(Option::is_some));
    let (x, pop) = (sketch(s), opened(s));
    let shut = On::from(move |()| open(s, Pop::Shut));
    let picker = move || {
        let (title, body) = match pop.get() {
            _ if !s.phone => return None,
            Pop::Date => (t!("Ngày"), view! { <PickDate x=x phone=true /> }.into_any()),
            Pop::Matrix => (t!("Mức quan trọng và effort"), view! { <PickLevel x=x phone=true done=shut /> }.into_any()),
            Pop::Place => (t!("Để vào đâu"), view! { <PickPlace x=x phone=true done=shut /> }.into_any()),
            _ => return None,
        };
        Some(view! { <Sheet title=title z=54.0 on_close=move |_| shut.call(())>{body}</Sheet> })
    };
    view! {
        <Show when=yes!(on)>
            <Sheet title="" label=t!("Nói để thêm task") on_close=move |_| close_voice(s)>
                <Card />
            </Sheet>
        </Show>
        {picker}
    }
}
