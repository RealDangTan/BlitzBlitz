//! Zét ở góc: vẽ góc đồ nghề, và mọi điều Zét chủ động nói.
use super::dialog::SOFT;
use super::dropped::Drop;
use super::due::{DueCard, corner_card, due_key, wide};
use super::fit;
use super::show::focus_when_shown;
use super::toast::has_bar;
use crate::prelude::*;
use crate::views::{chat_on, close_chat, open_chat};
use blitz_core::act::{Saving, Thaw};
use blitz_core::ask::{self, Question};
use blitz_core::list::Place;
use blitz_core::note::{LineKind, parse};
use blitz_core::{Outcome, jar, today};

const TITLE: &str = vi!("Kết quả là gì?");
const QUESTIONS: [&str; 3] = [vi!("Nó thay đổi được gì?"), vi!("Khó nhất là chỗ nào?"), vi!("Có con số nào không?")];
/// Đợi người dùng tick xong đã rồi mới hỏi.
const QUIET_MS: u64 = 60_000;
/// Ngày đã mời chọn trọng tâm, để cả ngày chỉ mời một lần trên máy này.
const INVITED: &str = "blitz.invited";

impl From<Question> for Talk {
    fn from(q: Question) -> Talk {
        match q {
            Question::Result(id) => Talk::Result(id),
            Question::Again(id) => Talk::Again(id),
            Question::Gift(id) => Talk::Gift(id),
            Question::Cold(id) => Talk::Cold(id),
            Question::Settled(id) => Talk::Settled(id),
        }
    }
}

impl State {
    /// Vừa tick xong: yên 60 giây thì hỏi về kết quả, nếu việc đủ lớn và hôm nay còn được hỏi.
    pub fn wait_to_ask(self) {
        self.later("ask", QUIET_MS, move || self.ask_now());
    }

    /// Đang gõ, đang mở bảng nào đó hay đang nói chuyện: Zét khoan tự lên tiếng.
    fn busy(self) -> bool {
        untrack(|| {
            self.talk.with(Option::is_some) || self.app.due.with(|l| !l.is_empty()) || self.bar.get() || self.sel.with(Option::is_some) || self.ask.with(Option::is_some) || self.voice.with(Option::is_some) || self.zet.get()
        })
    }

    /// Hỏi câu đáng hỏi nhất lúc này. Đang bận thì để lúc khác.
    pub fn ask_now(self) {
        if self.busy() {
            return;
        }
        let clock = self.app.now();
        if let Some(q) = self.app.peek(|d| ask::next(d, &clock)) {
            self.start_talk(q.into(), false);
        }
    }

    /// Mời chọn trọng tâm, mỗi ngày một lần. Đang bận thì một phút sau xem lại, và chưa tính là đã mời.
    fn invite(self) {
        let clock = self.app.now();
        let day = clock.today();
        let ready = self.app.peek(|d| d.me().samples_settled && today::picks_on(d, day).is_empty() && !today::pick_ideas(d, &clock).is_empty());
        let Some(store) = window().local_storage().ok().flatten().filter(|_| ready) else { return };
        let day = day.to_string();
        if store.get_item(INVITED).ok().flatten().as_ref() == Some(&day) {
            return;
        }
        if self.busy() {
            return self.later("invite", QUIET_MS, move || self.invite());
        }
        let _ = store.set_item(INVITED, &day);
        self.start_talk(Talk::Invite, false);
    }

    /// `mine` là chính người dùng bấm để ghi, nên con trỏ vào luôn ô chữ và bỏ ngang cũng không tính là bỏ qua.
    pub fn start_talk(self, what: Talk, mine: bool) {
        batch(|| {
            self.talk_text.set(String::new());
            self.talk_ask.set(0);
            self.talk_focus.set(mine);
            self.zet.set(false);
            self.talk.set(Some(what));
        });
    }
}

/// Những việc chạy ngầm của Zét. Gọi một lần khi màn được vẽ.
pub fn wake(s: State) {
    // Mỗi phút xem có câu nào đáng hỏi không. Lần chạy đầu bỏ qua, vì vừa mở màn mà hỏi ngay thì vô duyên.
    Effect::new(move |before: Option<()>| {
        s.app.clock.track();
        if before.is_some() {
            s.ask_now();
        }
    });
    // Thẻ nhắc hiện đúng chỗ của khung chat thì khung chat nhường chỗ. Thẻ hiện ngoài desktop thì không ai phải nhường.
    let inside = s.app.due_inside();
    Effect::new(move |_| {
        if s.app.reminder.with(Option::is_some) {
            s.app.reminder.set(None);
            if inside.get_untracked() {
                s.zet.set(false);
            }
        }
    });
    // Lần đầu mở app trong ngày: mời chọn trọng tâm, sau khi mọi thứ đã yên vị.
    s.later("invite", 4_000, move || s.invite());
}

/// Có việc mẫu mà người dùng chưa nói giữ hay xóa.
fn hello(s: State) -> Memo<bool> {
    let fresh = s.app.memo(|d, _| !d.me().samples_settled && d.tasks.values().any(|t| t.sample && t.trashed.is_none()));
    Memo::new(move |_| fresh.get() && s.place.with(|p| *p == Place::Inbox) && s.talk.with(Option::is_none) && !chat_on(s))
}

/// Góc đồ nghề: Zét, Media, Task, Ghi chú.
#[component]
pub fn Corner() -> impl IntoView {
    let s = State::here();
    // Bảng hẹp nhất thì thanh Add đang mở phủ hết chỗ này.
    let shown = calc(move || !s.bare.get() && !(s.bar.get() && fit::top_fit(s) == fit::Fit::Tools));
    let compact = calc(move || fit::narrow(s) || (s.shown() == Some(Look::Calendar) && !fit::calendar_side(s.w.get())) || chat_on(s));
    let tile = move |what: What, title: &'static str, hue: &'static str, icon: &'static str| {
        move |e: ev::PointerEvent| s.grab(Carry { what, id: Id::new(), title: title.into(), hue, icon, from: None, at: None }, e)
    };
    let tap = move |f: fn(State)| {
        move |_: ev::MouseEvent| {
            if !s.skip.get_value() {
                f(s);
            }
        }
    };
    view! {
        <Show when=yes!(shown)>
            <div style="position: absolute; right: 0; bottom: 0; z-index: 2; pointer-events: none">
                <CornerToolbox phone=s.phone compact=compact open=calc(move || chat_on(s)) mood=s.mood
                    on_zet=move |_| if chat_on(s) { close_chat(s) } else { open_chat(s) }
                    on_media=tile(What::NewMedia, "Media", "coral", "image")
                    on_task=tile(What::NewTask, "Task", "mint", "square-check")
                    on_note=tile(What::NewNote, t!("Ghi chú"), "grape", "sticky-note")
                    on_media_tap=tap(|s| s.add_media(Drop::Home))
                    on_task_tap=tap(|s| s.focus_bar())
                    on_note_tap=tap(|s| s.new_note(Drop::Home)) />
            </div>
        </Show>
    }
}

#[component]
pub fn TalkBox() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let hello = hello(s);
    let card = corner_card(s.app);
    let due = due_key(card);
    let narrow = calc(move || fit::narrow(s));
    // Lời mời chọn việc thì chờ được: đang mở thanh Add thì Zét khoan nói, đóng thanh mới nói. Các câu hỏi khác chỉ chờ
    // khi chúng sẽ che mất chỗ đang gõ. Lời nhắc tới giờ thì không chờ. Trên điện thoại, lời mời cũng nhường chỗ cho
    // câu báo dài.
    let on = calc(move || match s.talk.get() {
        _ if due.with(Option::is_some) => true,
        Some(Talk::Invite) => !s.bar.get() && !(phone && s.app.said.with(Option::is_some)),
        Some(_) => phone || !s.bar.get() || !(narrow.get() || s.pop.get() != Pop::Shut),
        None => hello.get(),
    });
    let tail = calc(move || match (phone, narrow.get()) {
        (true, _) => 22.0,
        (_, true) => 34.0,
        _ => 40.0,
    });
    let mood = calc(move || s.talk.with(|t| match t {
        _ if due.with(Option::is_some) => "wave",
        Some(Talk::Result(_) | Talk::Again(_) | Talk::Gift(_)) => "happy",
        Some(Talk::Cold(_) | Talk::Settled(_)) => "think",
        _ => "wave",
    }));
    let bubble = calc(move || s.talk.with(|t| match t {
        _ if due.with(Option::is_some) => wide(card),
        Some(Talk::Result(_) | Talk::Cold(_)) => 420,
        _ => 356,
    }).min(s.w.get() as i32 - 36));
    let lift = calc(move || s.app.said.with(Option::is_some) && has_bar(s));
    let on_zet = move |_: ev::MouseEvent| {
        if let Some((id, _)) = due.get_untracked() {
            s.app.end_due(&id);
            return;
        }
        s.talk.set(None);
        s.zet.set(false);
    };
    // Lời nhắc tới giữa chừng thì hiện trước, trả lời xong câu Zét đang nói lại hiện ra.
    let body = move || {
        if due.with(Option::is_some) {
            return view! { <DueCard card=card tail=tail /> }.into_any();
        }
        match s.talk.get() {
            Some(Talk::Result(id)) => view! { <AskResult id=id tail=tail /> }.into_any(),
            Some(Talk::Again(id)) => view! { <AskAgain id=id tail=tail /> }.into_any(),
            Some(Talk::Gift(id)) => view! { <AskGift id=id tail=tail /> }.into_any(),
            Some(Talk::Cold(id)) => view! { <AskCold id=id tail=tail /> }.into_any(),
            Some(Talk::Settled(id)) => view! { <AskSettled id=id tail=tail /> }.into_any(),
            Some(Talk::Invite) => view! { <Invite tail=tail /> }.into_any(),
            None => view! { <Hello tail=tail /> }.into_any(),
        }
    };
    view! {
        <Show when=yes!(on)>
            <div style="position: absolute; right: 0; bottom: 0; z-index: 7; pointer-events: none">
                <ZetTalk phone=phone compact=narrow lift=lift mood=mood bubble=bubble on_zet=on_zet>
                    {body}
                </ZetTalk>
            </div>
        </Show>
    }
}

#[component]
fn Hello(tail: Signal<f64>) -> impl IntoView {
    let s = State::here();
    let clear = move |_: ev::MouseEvent| {
        let n = s.app.peek(|d| d.tasks.values().filter(|t| t.sample && t.trashed.is_none() && t.parent.is_none()).count());
        s.sel.set(None);
        s.app.send_undoable(Action::ClearSamples, move |_| t!("Đã xóa {n} việc mẫu", n));
    };
    let keep = move |_: ev::MouseEvent| {
        s.app.send(Action::KeepSamples);
        s.react("jump");
    };
    view! { <ZetBubble title=t!("Đây là Inbox của bạn") text=t!("Mình để sẵn vài việc mẫu để bạn thử. Không cần thì xóa hết một lần.") ask=false no=t!("Xóa việc mẫu") yes_label=t!("Giữ lại") tail=tail on_no=clear on_yes=keep /> }
}

#[component]
fn Invite(tail: Signal<f64>) -> impl IntoView {
    let s = State::here();
    let go = move |_: ev::MouseEvent| {
        s.talk.set(None);
        s.go(Place::Today);
        s.ask.set(Some(AskBox::Picks));
    };
    view! { <ZetBubble title=t!("Chọn việc hôm nay?") text=t!("Tối đa ba việc quan trọng nhất, xong là yên tâm.") ask=false no=t!("Để sau" @ "nút") yes_label=t!("Chọn") tail=tail on_no=move |_| s.talk.set(None) on_yes=go /> }
}

/// Tối đa năm gợi ý, lấy từ việc nhỏ đã xong, ảnh và file của chính việc đó.
fn ideas(d: &Data, task: &str) -> Vec<String> {
    let subs = d.subs(task).filter(|t| t.done_at.is_some()).map(|t| t.title.clone());
    let files = d.tasks.get(task).map(|t| parse(&t.note)).unwrap_or_default().into_iter().filter_map(|l| match l.kind {
        LineKind::Image { .. } | LineKind::File { .. } => Some(l.body),
        _ => None,
    });
    let mut out: Vec<String> = vec![];
    for x in subs.chain(files).filter(|x| !x.trim().is_empty()) {
        if out.len() < 5 && !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

#[component]
fn AskResult(id: Id, tail: Signal<f64>) -> impl IntoView {
    let s = State::here();
    let (title, hints) = s.app.peek(|d| match d.completions.get(&id) {
        Some(c) => (c.title.clone(), ideas(d, &c.of)),
        None => Default::default(),
    });
    let text = t!("Bạn đã xong “{title}”. Ghi lại một dòng, sau này đưa vào CV.", title);
    let cv = RwSignal::new(true);
    let input = NodeRef::<html::Input>::new();
    if s.talk_focus.get_untracked() {
        focus_when_shown(input);
    }
    let id = StoredValue::new(id);
    let end = move |save: bool| {
        let text = if save { s.talk_text.get_untracked().trim().to_owned() } else { String::new() };
        let mine = s.talk_focus.get_untracked();
        s.talk.set(None);
        s.talk_text.set(String::new());
        if text.is_empty() && mine {
            return;
        }
        let question = s.talk_ask.get_untracked().checked_sub(1).map_or(t!(TITLE), |i| t!(QUESTIONS[i]));
        let saved = !text.is_empty();
        let action = Action::Answer { completion: id.get_value(), question: question.into(), text, cv: cv.get_untracked() };
        s.app.send_undoable(action, move |_| if saved { t!("Đã lưu kết quả").into() } else { String::new() });
    };
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            end(true);
        }
    };
    let on_focus = move |_: ev::FocusEvent| {
        if s.phone {
            s.app.said.set(None);
        }
    };
    let hint = calc(move || if s.talk_ask.get() > 0 { t!("Trả lời một dòng").to_owned() } else { t!("Một dòng là đủ").into() });
    let ask = move |i: usize| {
        let on = calc(move || s.talk_ask.get() == i + 1);
        view! { <Chip label=t!(QUESTIONS[i]) icon="" hue="yellow" on=on on_press=move |_| s.talk_ask.update(|n| *n = if *n == i + 1 { 0 } else { i + 1 }) /> }
    };
    let put = move |x: String| {
        let label = x.clone();
        let press = move |_: ev::MouseEvent| {
            s.talk_text.update(|t| {
                if !t.trim().is_empty() {
                    t.push_str(", ");
                }
                t.push_str(&x);
            });
            if let Some(el) = input.get_untracked() {
                super::show::focus(&el);
            }
        };
        view! { <Chip label=label icon="plus" hue="sky" on_press=press /> }
    };
    let more = !hints.is_empty();
    let hints = StoredValue::new(hints);
    let row = "display: flex; flex-wrap: wrap; gap: 6px";
    view! {
        <ZetBubble title=TITLE text=text ask=true hint=hint value=s.talk_text input_ref=input tail=tail on_text=On::from(move |t| s.talk_text.set(t)) on_focus=on_focus on_key=on_key on_no=move |_| end(false) on_yes=move |_| end(true)>
            // Cửa sổ thấp thì phần chọn này cuộn bên trong, để tên thẻ, ô chữ và nút Lưu luôn thấy được.
            <div style="max-height: max(82px, calc(100cqh - 432px)); overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; display: flex; flex-direction: column; gap: 12px">
                <div style=row>{(0..3).map(ask).collect_view()}</div>
                <Show when=move || more>
                    <div style=row>{hints.get_value().into_iter().map(put).collect_view()}</div>
                </Show>
                <div style=row>
                    <Chip label=t!("Đưa vào CV") icon="star" hue="mint" on=cv on_press=move |_| cv.update(|c| *c = !*c) />
                </div>
            </div>
        </ZetBubble>
    }
}

#[component]
fn AskAgain(id: Id, tail: Signal<f64>) -> impl IntoView {
    let s = State::here();
    let old: Outcome = s.app.peek(|d| d.outcomes.get(&id).cloned()).unwrap_or_default();
    let title = s.app.peek(|d| old.completion.as_ref().and_then(|c| d.completions.get(c)).map(|c| c.title.clone())).unwrap_or_default();
    let text = t!("Trước đây bạn ghi cho “{title}”: {}", old.text, title);
    let end = move |save: bool| {
        let text = if save { s.talk_text.get_untracked() } else { String::new() };
        s.talk.set(None);
        let saved = !text.trim().is_empty();
        s.app.send_undoable(Action::AnswerAgain { outcome: id.clone(), text }, move |_| if saved { t!("Đã lưu kết quả").into() } else { String::new() });
    };
    let end = StoredValue::new(end);
    let run = move |save| end.with_value(|f| f(save));
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            run(true);
        }
    };
    view! { <ZetBubble title=t!("Có kết quả gì thêm không?") text=text ask=true value=s.talk_text tail=tail on_text=On::from(move |t| s.talk_text.set(t)) on_key=on_key on_no=move |_| run(false) on_yes=move |_| run(true) /> }
}

#[component]
fn AskGift(id: Id, tail: Signal<f64>) -> impl IntoView {
    let s = State::here();
    let name = s.app.peek(|d| d.jars.get(&id).map(|j| j.name.clone())).unwrap_or_default();
    // Nhận bằng nút trên widget Hũ quà, hay bỏ tick làm hũ vơi đi, thì câu này không còn đúng nữa.
    let about = id.clone();
    let over = s.app.memo(move |d, _| !jar::open(d).is_some_and(|j| j.jar.id == about && j.is_full()));
    Effect::new(move |_| {
        if over.get() {
            s.talk.set(None);
        }
    });
    let text = t!("Hũ “{}” đầy rồi. Món này bạn tự kiếm được đấy.", name);
    let answer = StoredValue::new(move |got: bool| {
        s.talk.set(None);
        let name = name.clone();
        s.app.send_undoable(Action::Jar(Saving::Answer { jar: id.clone(), got }), move |_| if got { t!("Quà của bạn đây: {}", name) } else { String::new() });
        if got {
            s.react("jump");
        }
    });
    view! { <ZetBubble title=t!("Bạn đã nhận quà chưa?") text=text ask=false no=t!("Để sau" @ "nút") yes_label=t!("Nhận rồi") tail=tail on_no=move |_| answer.with_value(|f| f(false)) on_yes=move |_| answer.with_value(|f| f(true)) /> }
}

/// Bốn cách xử lý một Cold task. Dùng cả ở góc Zét lẫn trong buổi nhìn lại tuần.
#[component]
pub fn ColdButtons(id: Id, #[prop(into)] done: On<()>) -> impl IntoView {
    let s = State::here();
    let id = StoredValue::new(id);
    let run = move |how: Thaw| {
        let id = id.get_value();
        let title = s.task(&id).map(|t| t.title).unwrap_or_default();
        let said = match how {
            Thaw::Try => t!("Đã thêm một bước 15 phút cho hôm nay").to_owned(),
            Thaw::Today => t!("Đã đưa “{title}” vào hôm nay", title),
            Thaw::Someday => t!("Đã để “{title}” sang Để sau", title),
            Thaw::Drop => t!("Thôi không làm “{title}”", title),
            Thaw::Split | Thaw::Skip => String::new(),
        };
        let split = how == Thaw::Split;
        s.app.send_undoable(Action::Thaw { task: id.clone(), how }, move |_| said);
        done.call(());
        if split {
            s.ask.set(None);
            s.open(id);
        }
    };
    view! {
        <div style="display: flex; flex-wrap: wrap; gap: 8px">
            <Chip label=t!("Làm thử 15 phút") icon="play" hue="mint" on_press=move |_| run(Thaw::Try) />
            <Chip label=t!("Cắt nhỏ") icon="scissors" hue="yellow" on_press=move |_| run(Thaw::Split) />
            <Chip label=t!("Để sau") icon="hourglass" hue="sky" on_press=move |_| run(Thaw::Someday) />
            <Chip label=t!("Thôi" @ "làm") icon="ban" hue="gray" on_press=move |_| run(Thaw::Drop) />
        </div>
    }
}

#[component]
fn AskCold(id: Id, tail: Signal<f64>) -> impl IntoView {
    let s = State::here();
    let title = s.task(&id).map(|t| t.title).unwrap_or_default();
    let task = id.clone();
    let skip = move |_: ev::MouseEvent| {
        s.talk.set(None);
        s.app.send(Action::Thaw { task: task.clone(), how: Thaw::Skip });
    };
    // Widget "Còn muốn làm không?" trên desktop hỏi cùng câu này. Trả lời ở đó rồi thì câu ở đây cũng đóng.
    let about = id.clone();
    let answered = s.app.memo(move |d, clock| d.asked.values().any(|a| a.about == about && a.day == clock.today()));
    Effect::new(move |_| {
        if answered.get() {
            s.talk.set(None);
        }
    });
    let text = t!("“{title}” đã dời vài lần rồi. Không sao cả, mình chỉ hỏi cho gọn danh sách.", title);
    let id = StoredValue::new(id);
    view! {
        <ZetBubble title=t!("Còn muốn làm việc này không?") text=text ask=false no=t!("Cứ để đó") yes_label="" tail=tail on_no=skip>
            <ColdButtons id=id.get_value() done=On::from(move |()| s.talk.set(None)) />
        </ZetBubble>
    }
}

#[component]
fn AskSettled(id: Id, tail: Signal<f64>) -> impl IntoView {
    let s = State::here();
    let (name, days) = s.app.peek(|d| d.habits.get(&id).map(|h| (h.name.clone(), blitz_core::habits::days_done(d, h, s.app.now().today())))).unwrap_or_default();
    let answer = move |yes: bool| {
        s.talk.set(None);
        let name = s.app.peek(|d| d.habits.get(&id).map(|h| h.name.clone())).unwrap_or_default();
        s.app.send_undoable(Action::Settle { habit: id.clone(), yes }, move |_| if yes { t!("“{name}” đã thành nếp", name) } else { String::new() });
    };
    let answer = StoredValue::new(answer);
    view! { <ZetBubble title=t!("Bạn có làm việc này mà không cần nghĩ không?") text=t!("“{name}”, đã làm {days} ngày.", name, days) ask=false no=t!("Chưa") yes_label=t!("Có, thành nếp rồi") tail=tail on_no=move |_| answer.with_value(|f| f(false)) on_yes=move |_| answer.with_value(|f| f(true)) /> }
}

/// Lọc mà không còn việc nào thì mời bỏ lọc.
#[component]
pub fn NoHit() -> impl IntoView {
    let s = State::here();
    let on = calc(move || {
        let some = |s: State| s.lanes.with(|all| all.iter().any(|l| !l.tasks.is_empty()));
        s.shown().is_some() && s.filter.with(|f| f.count() > 0) && !some(s)
    });
    view! {
        <Show when=yes!(on)>
            <div role="status" style="position: absolute; left: 22px; right: 22px; top: 110px; z-index: 4; display: flex; justify-content: center; pointer-events: none">
                <div style="box-sizing: border-box; padding: 20px 26px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 20px; background: var(--paper); display: flex; flex-direction: column; align-items: center; gap: 14px; pointer-events: auto; animation: bz-rise .22s ease">
                    <span style="font-size: 17px; font-weight: 800; line-height: 1.35; text-align: center">{t!("Chưa có việc nào khớp")}</span>
                    <Button label=t!("Bỏ lọc") kind="soft" on_press=move |_| s.filter.set(Default::default()) />
                </div>
            </div>
        </Show>
    }
}

/// Dòng dẫn trong các buổi hỏi dài.
#[component]
pub fn Lead(#[prop(into)] text: String) -> impl IntoView {
    view! { <div style=format!("{SOFT}; margin-bottom: 14px")>{text}</div> }
}
