//! Khung chat với Zét. Zét chỉ đề nghị; bấm "Làm đi" thì app mới ghi, và trả lại như cũ được. Riêng trên Board thì Zét vẽ
//! và viết chữ luôn, vì Hoàn tác được ngay trong khung chat.
use super::offer::{asks_today, call_rows, calls_said, due, note_down, rows, said, today_text};
use super::past::{forget, next_id, open_saved, past_lines, save, start_new, turn_panel};
use super::trace::{trace_lines, trace_now, trace_spent};
use super::voice::{dictate, leave_voice};
use crate::prelude::*;
use crate::screen::cards::line;
use blitz_core::act::Action;
use blitz_core::fmt::fold;
use blitz_core::list::Place;
use blitz_core::wire::{Go, Link, LinkCall, Plan as Answer, Turn};
use kit::bridge::{api, is_native};

const HINTS: [&str; 4] = [vi!("Hôm nay làm gì trước?"), vi!("Dời việc hôm nay sang mai"), vi!("Thêm việc: gọi cho Linh chiều mai"), vi!("Tuần này có gì nặng?")];
/// Trên màn Board, nơi Zét biết vẽ sơ đồ.
const DRAW_HINTS: [&str; 2] = [vi!("Vẽ user flow đăng nhập"), vi!("Vẽ quy trình duyệt bài viết")];
/// Tin chào không nằm trong lịch sử, chỉ hiện khi chưa nói gì.
pub(super) const HELLO: u32 = 0;
/// Mỗi tin hiện chừng này việc rồi mới tới "Xem thêm".
const SHOWN: usize = 4;

pub fn chat_on(s: State) -> bool {
    s.zet.get() && s.talk.with(Option::is_none) && (s.place.with(|p| *p != Place::Archive) || s.q.with(|q| !q.is_empty()))
}

pub fn open_chat(s: State) {
    leave_voice(s);
    feel_net(s);
    batch(|| {
        s.talk.set(None);
        s.bar.set(false);
        s.pop.set(Pop::Shut);
        s.chat_panel.set("");
        s.chat_focus.set(true);
        s.zet.set(true);
    });
}

/// Đóng khung chat và trả con trỏ về Zét.
pub fn close_chat(s: State) {
    // Khung đóng thì micro cũng tắt. Chữ của câu vừa nói vẫn vào ô gõ, mở lại là thấy.
    leave_voice(s);
    s.zet.set(false);
    // Tìm trong cả trang, vì khung chat này còn mở trên màn Board.
    s.later("zet", 40, move || {
        if let Ok(Some(zet)) = document().query_selector(&format!("[aria-label=\"{}\"]", t!("Mở Zét"))) {
            crate::parts::dom::focus(leptos::wasm_bindgen::JsCast::unchecked_ref(&zet));
        }
    });
}

/// Mất mạng thì AI không trả lời được. Bản xem thử tự đặt trạng thái này, nên chỉ đọc khi chạy trong app.
pub(super) fn feel_net(s: State) {
    if is_native() {
        s.offline.set(!window().navigator().on_line());
    }
}

/// Id của một tin trong khung chat.
fn key(id: u32) -> Id {
    if id == HELLO { "hello".into() } else { format!("m{}", id - 1) }
}

/// Đang ở màn Board: khung chat không có danh sách việc bên cạnh để chỉ vào.
fn on_board(s: State) -> bool {
    s.app.board.with_untracked(Option::is_some)
}

fn hello(s: State) -> Msg {
    let hint = |h: &'static str| Hint { label: t!(h).into(), ..Hint::default() };
    if s.app.board.with(Option::is_some) && !s.offline.get() {
        let text = t!("Chào bạn! Mình vẽ sơ đồ, điền mẫu hay viết lại chữ trên Board giúp bạn được. Có link thì gửi mình đọc luôn nhé.").into();
        return Msg { id: HELLO, text, hints: DRAW_HINTS.map(hint).into(), ..Msg::default() };
    }
    let (n, first) = s.app.with(|d| {
        let all = due(d, s.app.clock.get().today(), s.sort.get());
        (all.len(), all.first().map(|t| t.id.clone()))
    });
    let text = match first {
        Some(_) => t!("Chào bạn! Hôm nay còn {n} việc, bắt đầu từ việc này nhé?", n),
        None => t!("Chào bạn! Hôm nay xong hết rồi, nghỉ một chút nhé.").into(),
    };
    let known = if s.offline.get() { vec![HINTS[0], HINTS[2]] } else { HINTS.to_vec() };
    let hints = known.into_iter().map(hint).collect();
    Msg { id: HELLO, text, ids: first.into_iter().collect(), hints, ..Msg::default() }
}

fn log(s: State) -> Vec<Msg> {
    let log = s.chat.get();
    if log.is_empty() { vec![hello(s)] } else { log }
}

/// Ghi lại cuộc trò chuyện. Nút vừa bấm có thể mất theo, nên giữ con trỏ lại trong màn cho Escape còn chạy.
fn keep(s: State, all: Vec<Msg>) {
    s.chat.set(all);
    save(s);
    s.stay();
}

/// Thêm một tin vào cuối, giữ lại tin chào nếu đây là tin đầu tiên.
fn push(s: State, msg: Msg) {
    let mut all = untrack(|| log(s));
    all.push(Msg { id: next_id(s), ..msg });
    keep(s, all);
}

fn reply(s: State, text: impl Into<String>) {
    push(s, Msg { text: text.into(), ..Msg::default() });
}

fn change(s: State, id: u32, f: impl FnOnce(&mut Msg)) {
    let mut all = untrack(|| log(s));
    if let Some(m) = all.iter_mut().find(|m| m.id == id) {
        f(m);
        keep(s, all);
    }
}

fn answer_plan(s: State, id: u32, to: OfferState) {
    change(s, id, |m| {
        if let Some(p) = &mut m.plan {
            p.state = to;
        }
    });
}

/// Kèm bản nháp chờ đồng ý, nếu có gì để đổi.
fn offer(s: State, text: String, ids: Vec<Id>, actions: Vec<Action>, calls: Vec<LinkCall>) {
    let plan = (!actions.is_empty() || !calls.is_empty()).then(|| {
        let said = if actions.is_empty() {
            s.app.local.with_untracked(|l| calls_said(&l.links, &calls))
        } else {
            s.app.peek(|d| said(d, s.today(), &actions))
        };
        Offer { actions, calls, said, ..Offer::default() }
    });
    push(s, Msg { text, ids, plan, ..Msg::default() });
}

fn starts(text: &str, words: &[&str]) -> bool {
    let s = fold(text);
    let s = s.trim();
    s.chars().count() < 16 && words.iter().any(|w| s.strip_prefix(w).is_some_and(|r| !r.starts_with(char::is_alphanumeric)))
}

/// Người dùng nói một câu. Đang có bản nháp chờ thì "ok" và "thôi" là câu trả lời cho nó.
fn tell(s: State, text: String, hint: Option<Hint>) {
    let said = text.trim().to_owned();
    if said.is_empty() || s.chat_busy.get_untracked() || !s.chat_mic.get_untracked().is_empty() {
        return;
    }
    feel_net(s);
    let wait = s.chat.with_untracked(|l| l.iter().rev().find(|m| m.plan.as_ref().is_some_and(|p| p.state == OfferState::Ask)).map(|m| m.id));
    push(s, Msg { me: true, text: said.clone(), board: s.app.board.get_untracked(), ..Msg::default() });
    if hint.is_none() {
        s.chat_text.set(String::new());
    }
    if let Some(id) = wait {
        if starts(&said, &["ok", "oke", "okay", "u", "uh", "uhm", "co", "dong y", "duoc", "lam di", "lam luon", "chot", "yes", "yeah", "yep", "sure", "go ahead", "do it"]) {
            agree(s, id);
            return;
        }
        if starts(&said, &["thoi", "khong", "huy", "dung", "no", "nope", "cancel", "stop", "never mind"]) {
            answer_plan(s, id, OfferState::No);
            reply(s, t!("Ok, mình để nguyên."));
            return;
        }
    }
    let hint = hint.unwrap_or_default();
    if !hint.actions.is_empty() {
        offer(s, t!("{} nhé?", hint.label), vec![], hint.actions, vec![]);
        return;
    }
    let asked = if hint.say.is_empty() { said } else { hint.say };
    if s.offline.get_untracked() {
        answer_alone(s, &asked);
        return;
    }
    let mut turns = turns_to(s, u32::MAX);
    if let Some(last) = turns.last_mut() {
        last.text = asked;
    }
    ask(s, turns, sent_from(s, u32::MAX), vec![]);
}

/// Cuộc trò chuyện từ đầu tới tin `id`, không kể tin chào.
fn turns_to(s: State, id: u32) -> Vec<Turn> {
    let turn = |m: &Msg| Turn { mine: m.me, text: m.text.clone() };
    s.chat.with_untracked(|l| l.iter().filter(|m| m.id != HELLO && m.id <= id).map(turn).collect())
}

/// Màn Board nơi người dùng gửi câu gần nhất tính tới tin `id`.
fn sent_from(s: State, id: u32) -> Option<Id> {
    s.chat.with_untracked(|l| l.iter().rev().find(|m| m.me && m.id <= id).and_then(|m| m.board.clone()))
}

/// Gửi cho AI. `board` là nơi câu này được gửi, `calls` là những lần dùng công cụ ngoài mà người dùng vừa cho phép.
fn ask(s: State, turns: Vec<Turn>, board: Option<Id>, calls: Vec<LinkCall>) {
    s.chat_busy.set(true);
    // Cú nhảy đang dở không được cắt ngang điệu chờ.
    s.never("mood");
    s.mood.set("dance");
    spawn_local(async move {
        let got = api::ai_chat(&turns, board.as_deref(), &calls).await;
        s.mood.set("idle");
        match got {
            Ok(answer) => take(s, answer, board.is_some()).await,
            Err(e) => reply(s, e.0),
        }
        // Còn bận cho tới khi câu trả lời nằm trong khung, kẻo đổi cuộc giữa chừng thì nó rơi sang cuộc khác.
        s.chat_busy.set(false);
    });
}

/// Nhận câu trả lời. Hình vẽ và chữ trên Board thì ghi ngay rồi mới báo; việc khác và công cụ ngoài thì đợi "Làm đi". `from_board` là câu hỏi
/// được gửi từ màn Board.
async fn take(s: State, answer: Answer, from_board: bool) {
    let Answer { say, actions, now, calls, tasks } = answer;
    if now.is_empty() {
        return offer(s, say, tasks, actions, calls);
    }
    let drew = now.iter().any(|a| matches!(a, Action::Draw { .. }));
    let (rows, said) = s.app.peek(|d| (rows(d, s.today(), &now), said(d, s.today(), &now)));
    let done = match s.app.act(Action::Many(now.clone())).await {
        Ok(done) => done,
        Err(e) => return reply(s, e.0),
    };
    let made = Offer { state: OfferState::Done, actions: now, rows, said, batch: done.batch, ..Offer::default() };
    push(s, Msg { text: say, ids: tasks, plan: Some(made), ..Msg::default() });
    if !actions.is_empty() || !calls.is_empty() {
        offer(s, t!("Còn phần này bạn xem rồi bấm Làm đi nhé.").into(), vec![], actions, calls);
    }
    s.react("jump");
    if let Some((id, show)) = done.drawn.last().cloned() {
        let here = s.app.board.with_untracked(|b| b.as_ref() == Some(&id));
        let go = Go::Board { id, show };
        if !drew && here {
            // Chữ đổi ngay trước mắt, nên mặt vẽ đứng yên.
        } else if from_board && (!drew || !on_board(s)) {
            // Đã rời đi trong lúc đợi thì không kéo người dùng về, họ bấm Xem khi muốn.
            let text = if drew { t!("Mình vẽ xong rồi, bạn xem trên Board nhé.") } else { t!("Mình viết xong rồi, bạn xem trên Board nhé.") };
            s.app.say_button(text, t!("Xem"), move |()| s.app.go.set(Some(go.clone())));
        } else {
            s.app.go.set(Some(go));
        }
    }
}

/// Mất mạng: chỉ xem việc hôm nay và ghi lại thành việc.
fn answer_alone(s: State, said: &str) {
    if asks_today(said) {
        let (text, ids) = s.app.peek(|d| today_text(d, s.today()));
        push(s, Msg { text, ids, ..Msg::default() });
        return;
    }
    let actions = note_down(said, &untrack(|| s.home()));
    let text = match actions.len() {
        0 => t!("Bạn muốn thêm việc gì? Gõ tên việc là được.").into(),
        1 => t!("Thêm việc này nhé?").into(),
        n => t!("Thêm {n} việc này nhé?", n),
    };
    offer(s, text, vec![], actions, vec![]);
}

/// "Làm đi": tới đây app mới ghi.
fn agree(s: State, id: u32) {
    let plan = s.chat.with_untracked(|l| l.iter().find(|m| m.id == id).and_then(|m| m.plan.clone()));
    let Some(plan) = plan.filter(|p| p.state == OfferState::Ask) else { return };
    if !plan.calls.is_empty() {
        feel_net(s);
        if s.chat_busy.get_untracked() || s.offline.get_untracked() {
            let why = if s.offline.get_untracked() { t!("Đang mất mạng nên chưa gửi được. Có mạng thì bấm lại nhé.") } else { t!("Đợi mình trả lời xong câu này đã nhé.") };
            return s.app.say(why);
        }
        // Đổi tiếng thành chữ cũng là một câu hỏi cho AI, hai câu cùng lúc thì câu sau cắt câu trước.
        if !s.chat_mic.get_untracked().is_empty() {
            return s.app.say(t!("Đợi mình nghe xong câu này đã nhé."));
        }
    }
    let links = s.app.local.with_untracked(|l| l.links.clone());
    let before = s.app.peek(|d| rows_of(d, s.today(), &links, &plan));
    let first = plan.actions.iter().find_map(|a| match a {
        Action::Edit { ids, .. } => ids.first().cloned(),
        _ => None,
    });
    // Đánh dấu ngay để bấm hai lần không ghi hai lần.
    answer_plan(s, id, OfferState::Done);
    change(s, id, |m| {
        if let Some(p) = &mut m.plan {
            p.rows = before;
        }
    });
    if plan.actions.is_empty() {
        return ask(s, turns_to(s, id), sent_from(s, id), plan.calls);
    }
    spawn_local(async move {
        let reply = match s.app.act(Action::Many(plan.actions)).await {
            Ok(reply) => reply,
            Err(e) => {
                answer_plan(s, id, OfferState::Ask);
                return s.app.say(e.0);
            }
        };
        change(s, id, |m| {
            if let Some(p) = &mut m.plan {
                p.batch = reply.batch.clone();
            }
        });
        // Đã sang cuộc khác thì tin không còn, nhưng lần ghi này vẫn trả lại được.
        let batch = reply.batch.clone();
        s.app.say_button(plan.said, t!("Hoàn tác"), move |()| take_back(s, id, batch.clone()));
        s.react("jump");
        if !plan.calls.is_empty() && s.chat.with_untracked(|l| l.iter().any(|m| m.id == id)) {
            ask(s, turns_to(s, id), sent_from(s, id), plan.calls);
        }
        if let Some(task) = reply.made.first().cloned().or(first).filter(|_| !on_board(s)) {
            s.light(task.clone());
            s.later("show", 60, move || s.reveal(&task));
        }
    });
}

fn undo(s: State, id: u32) {
    let batch = s.chat.with_untracked(|l| l.iter().find(|m| m.id == id).and_then(|m| m.plan.as_ref()).filter(|p| p.state == OfferState::Done).map(|p| p.batch.clone()));
    if let Some(batch) = batch.filter(|b| !b.is_empty()) {
        take_back(s, id, batch);
    }
}

fn take_back(s: State, id: u32, batch: Id) {
    s.app.said.set(None);
    spawn_local(async move {
        match s.app.undo_seen(&batch).await {
            Ok(_) => answer_plan(s, id, OfferState::Undone),
            Err(e) => s.app.say(e.0),
        }
    });
}

fn rows_of(d: &Data, today: Day, links: &[Link], p: &Offer) -> Vec<ChatRow> {
    rows(d, today, &p.actions).into_iter().chain(call_rows(links, &p.calls)).collect()
}

pub(super) fn plan_of(d: &Data, today: Day, links: &[Link], p: &Offer) -> ChatPlan {
    let adds = p.calls.is_empty() && p.actions.iter().all(|a| matches!(a, Action::Add(_)));
    let said = match p.state {
        OfferState::No if adds => t!("Không thêm nữa").into(),
        OfferState::No => t!("Giữ nguyên như cũ").into(),
        OfferState::Undone => t!("Đã trả lại như cũ").into(),
        OfferState::Ask | OfferState::Done | OfferState::Past => p.said.clone(),
    };
    let done = p.state == OfferState::Done;
    let kept = matches!(p.state, OfferState::Done | OfferState::Undone | OfferState::Past);
    ChatPlan {
        rows: if kept { p.rows.clone() } else { rows_of(d, today, links, p) },
        open: p.state == OfferState::Ask,
        ok: done,
        said,
        undo: done && !p.batch.is_empty(),
    }
}

#[component]
fn Chat() -> impl IntoView {
    let s = State::here();
    // Khung không còn trên màn thì micro cũng phải tắt.
    on_cleanup(move || {
        if s.chat_mic.try_get_untracked().is_some_and(|m| !m.is_empty()) {
            leave_voice(s);
        }
    });
    let lines = calc(move || {
        let (all, today, sel, busy) = (log(s), s.app.clock.get().today(), s.sel.get(), s.chat_busy.get());
        let end = all.last().map(|m| m.id);
        let links = s.app.local.with(|l| l.links.clone());
        s.app.with(|d| {
            let one = |m: Msg| {
                let list: Vec<_> = m.ids.iter().filter_map(|id| d.tasks.get(id)).filter(|t| t.trashed.is_none()).collect();
                let more = if m.all { 0 } else { list.len().saturating_sub(SHOWN) };
                let chip = |t: &&blitz_core::Task| TaskLine { selected: sel.as_ref() == Some(&t.id), ..line(d, today, t, "", &Place::All) };
                ChatLine {
                    id: key(m.id),
                    me: m.me,
                    text: m.text,
                    tasks: list.iter().take(list.len() - more).map(chip).collect(),
                    more: if more > 0 { t!("Xem thêm {more} việc", more) } else { String::new() },
                    plan: m.plan.as_ref().map(|p| plan_of(d, today, &links, p)),
                    hints: if Some(m.id) == end && !busy { m.hints.into_iter().map(|h| h.label).collect() } else { vec![] },
                }
            };
            all.into_iter().map(one).collect::<Vec<_>>()
        })
    });
    let find = move |id: &str| untrack(|| log(s)).into_iter().find(|m| key(m.id) == id);
    let on = move |f: fn(State, u32)| On::from(move |id: Id| if let Some(m) = find(&id) { f(s, m.id) });
    let hint = move |(id, at): (Id, usize)| {
        let found = find(&id).and_then(|m| m.hints.into_iter().nth(at));
        if let Some(h) = found {
            tell(s, h.label.clone(), Some(h));
        }
    };
    let note = calc(move || if s.offline.get() { t!("Mất mạng rồi. Mình vẫn thêm việc và xem việc hôm nay cho bạn được.") } else { "" }.to_owned());
    let side = move || match s.chat_panel.get() {
        "past" => view! { <ChatPast lines=calc(move || past_lines(s)) on_open=move |id: Id| open_saved(s, &id) on_forget=move |id: Id| forget(s, &id) on_new=move |()| start_new(s) /> }.into_any(),
        "trace" => view! { <ChatTrace now=calc(move || trace_now(s)) spent=calc(move || trace_spent(s)) calls=calc(move || trace_lines(s)) /> }.into_any(),
        _ => ().into_any(),
    };
    view! {
        <ZetChat log=lines phone=s.phone busy=s.chat_busy note=note value=s.chat_text focused=calc(move || s.chat_focus.get() && !s.touch)
            panel=s.chat_panel on_panel=move |to| turn_panel(s, to) side=side
            tracing=true voice=true mic=s.chat_mic on_mic=move |()| dictate(s)
            on_text=move |t: String| s.chat_text.set(t)
            on_send=move |()| tell(s, s.chat_text.get_untracked(), None)
            on_close=move |()| close_chat(s)
            on_more=on(|s, id| change(s, id, |m| m.all = true))
            on_yes=on(agree)
            on_no=on(|s, id| answer_plan(s, id, OfferState::No))
            on_undo=on(undo)
            on_hint=hint
            on_toggle=move |id: Id| s.toggle(&id)
            on_open=move |id: Id| if on_board(s) { s.app.go.set(Some(Go::Task(id))) } else { s.open(id) }
            on_grab=move |(id, e): (Id, ev::PointerEvent)| if !on_board(s) { s.grab_task(&id, e) }
            {..} style="height: 100%" />
    }
}

/// Máy tính: khung chat nằm trên đầu Zét.
#[component]
pub fn ChatPop() -> impl IntoView {
    let s = State::here();
    let on = Memo::new(move |_| !s.phone && chat_on(s));
    // Màn hẹp thì câu báo nằm ngay dưới khung chat, nên khung nhường chỗ.
    let low = calc(move || if s.app.said.with(Option::is_some) && s.w.get() < 1040.0 { 164 } else { 102 });
    view! {
        <Show when=yes!(on)>
            <div style=css!("position: absolute; right: 16px; top: 12px; bottom: {}px; z-index: 7; width: 380px; display: flex; flex-direction: column; justify-content: flex-end; pointer-events: none", low)>
                <div style="height: 100%; max-height: 520px; pointer-events: auto; transform-origin: 90% 100%; animation: bz-rise .22s ease">
                    <Chat />
                </div>
            </div>
        </Show>
    }
}

/// Zét và khung chat ở góc màn Board, do khung app đặt vào. `lift` là bề cao phải nhường cho khay công cụ, 0 khi hai bên
/// đứng cạnh nhau vừa.
#[component]
pub fn BoardZet(#[prop(into)] lift: Signal<f64>) -> impl IntoView {
    let s = State::here();
    let due = s.app.due_card();
    // Thẻ nhắc cũng hiện ở góc này, nên Zét nhường chỗ cho tới khi lời nhắc được trả lời.
    let free = Memo::new(move |_| due.with(Option::is_none));
    let on = Memo::new(move |_| free.get() && s.zet.get());
    let beside = Memo::new(move |_| free.get() && lift.get() == 0.0);
    let above = Memo::new(move |_| free.get() && lift.get() > 0.0);
    // Câu báo của Board nằm ngang đáy khung chat, nên khung chat lùi lên khi có câu báo.
    let low = calc(move || (if s.app.said.with(Option::is_some) { 186.0_f64 } else { 102.0 }).max(if lift.get() > 0.0 { lift.get() + 72.0 } else { 0.0 }));
    let press = On::from(move |_: ev::MouseEvent| if s.zet.get_untracked() { close_chat(s) } else { open_chat(s) });
    let (open, mood) = (s.zet, s.mood);
    let label = calc(move || if open.get() { t!("Đóng Zét") } else { t!("Mở Zét") }.to_owned());
    view! {
        <Show when=yes!(beside)>
            <div style="position: absolute; right: 0; bottom: 0; z-index: 4; pointer-events: none">
                <CornerToolbox compact=true open=open mood=mood on_zet=press />
            </div>
        </Show>
        <Show when=yes!(above)>
            <button type="button" on:click=fire!(press) aria-label=at!(label) aria-expanded=at!(open) style=css!("position: absolute; right: 8px; bottom: {}px; z-index: 4; width: 64px; height: 64px; padding: 0; background: transparent; border: 0; cursor: pointer", lift)>
                <Zet size=60.0 mood=mood />
            </button>
        </Show>
        <Show when=yes!(on)>
            <div style=css!("position: absolute; right: 16px; top: 84px; bottom: {}px; z-index: 7; width: 380px; max-width: calc(100% - 32px); display: flex; flex-direction: column; justify-content: flex-end; pointer-events: none", low)>
                <div style="height: 100%; max-height: 520px; pointer-events: auto; transform-origin: 90% 100%; animation: bz-rise .22s ease">
                    <Chat />
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn ChatSheet() -> impl IntoView {
    let s = State::here();
    let on = Memo::new(move |_| s.phone && chat_on(s) && s.sel.with(Option::is_none));
    view! {
        <Show when=yes!(on)>
            <Sheet title="" label=t!("Hỏi Zét") tall="min(620px, calc(100% - var(--kb, 0px) - 46px))" pad="0" on_close=move |_| close_chat(s)>
                <Chat />
            </Sheet>
        </Show>
    }
}
