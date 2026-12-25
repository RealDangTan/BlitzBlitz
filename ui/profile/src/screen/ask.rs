//! Tick một việc đã xong, và Zét hỏi kết quả sau một việc lớn.
use super::ops::gains_text;
use crate::dom::typing;
use crate::prelude::*;
use blitz_core::{ask, fmt};

/// Chờ người dùng tick xong đã rồi mới hỏi kết quả.
const QUIET_MS: u64 = 60_000;
const QUESTIONS: [&str; 3] = [vi!("Nó thay đổi được gì?"), vi!("Khó nhất là chỗ nào?"), vi!("Có con số nào không?")];

impl State {
    /// Tick xong, hoặc bỏ tick một việc trong Archive.
    pub fn tick(self, id: &str) {
        let Some(t) = self.app.peek(|d| d.tasks.get(id).cloned()) else { return };
        if t.done_at.is_some() {
            if self.ask.with_untracked(|a| a.as_ref().is_some_and(|c| self.app.peek(|d| d.completions.get(c).is_some_and(|c| c.of == t.id)))) {
                self.ask.set(None);
            }
            return self.app.send_undoable(Action::Undone { id: t.id }, |_| t!("Đã đưa về việc đang làm").into());
        }
        self.react("jump");
        let today = self.today();
        spawn_local(async move {
            match self.app.act(Action::Done { id: t.id.clone(), on: None }).await {
                Ok(r) => {
                    let next = r.next.map(|d| t!(". Lần tới: {}", fmt::day(d, today))).unwrap_or_default();
                    self.app.say_undo(t!("Xong rồi, đã cất vào Archive{}{next}", gains_text(&r), next), r.batch);
                    let no = self.app.said.with_untracked(|x| x.as_ref().map(|x| x.no));
                    self.just.set(no.filter(|_| !t.effort_chosen).map(|no| (no, t.id)));
                    self.ask_soon();
                }
                Err(e) => self.app.say(e.0),
            }
        });
    }

    pub fn ask_soon(self) {
        self.later("ask", QUIET_MS, move || self.ask_now());
    }

    /// Hỏi "Kết quả là gì?" nếu vừa xong một việc lớn và hôm nay còn được hỏi. Đang gõ dở gì đó thì để lúc khác.
    pub fn ask_now(self) {
        let busy = untrack(|| self.ask.with(Option::is_some) || self.adding.with(Option::is_some) || self.closing.with(Option::is_some));
        let clock = self.app.now();
        if let (false, Some(ask::Question::Result(id))) = (busy, self.app.peek(|d| ask::next(d, &clock))) {
            batch(|| {
                self.ask_text.set(String::new());
                self.ask_kind.set(0);
                self.ask.set(Some(id));
            });
        }
    }

    fn answer(self, save: bool) {
        let Some(Some(completion)) = self.ask.try_update(Option::take) else { return };
        let text = if save { self.ask_text.with_untracked(|t| t.trim().to_owned()) } else { String::new() };
        let saved = !text.is_empty();
        let question = self.ask_kind.get_untracked().checked_sub(1).map(|i| t!(QUESTIONS[i]).to_owned()).unwrap_or_default();
        self.ask_text.set(String::new());
        let answer = Action::Answer { completion, question, text, cv: true };
        if saved {
            self.app.send_undoable(answer, |_| t!("Đã lưu vào Kết quả nổi bật").into());
        } else {
            self.app.send(answer);
        }
    }
}

/// Zét hỏi kết quả của việc lớn vừa xong.
#[component]
pub fn AskBox() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let on = calc(move || s.ask.with(Option::is_some) && s.file.with(Option::is_none) && s.adding.with(Option::is_none));
    let (at, zet_at, size) = if phone { ("left: 12px; right: 12px; bottom: 100px", "right: 14px; bottom: 6px", 84.0) } else { ("right: 24px; bottom: 150px; width: 340px", "right: 26px; bottom: 26px", 108.0) };
    let title = calc(move || s.ask.get().and_then(|id| s.app.with(|d| d.completions.get(&id).map(|c| c.title.clone()))).unwrap_or_default());
    let input = NodeRef::<html::Input>::new();
    if !phone {
        crate::dom::focus_input(input);
    }
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !typing(&e) {
            s.answer(true);
        }
    };
    let chips = move |i: usize| {
        view! { <Chip label=t!(QUESTIONS[i]) icon="" hue="yellow" on=calc(move || s.ask_kind.get() == i + 1) on_press=move |_| s.ask_kind.update(|n| *n = if *n == i + 1 { 0 } else { i + 1 }) /> }
    };
    view! {
        <Show when=yes!(on)>
            <div style=format!("position: absolute; {at}; z-index: 7; animation: bz-rise .22s ease")>
                <ZetBubble title=t!("Xong việc lớn rồi! Kết quả là gì?") text=title ask=true value=s.ask_text input_ref=input on_text=move |t| s.ask_text.set(t) on_key=on_key on_no=move |_| s.answer(false) on_yes=move |_| s.answer(true)>
                    <div style="margin-top: 10px; display: flex; flex-wrap: wrap; gap: 6px">{(0..QUESTIONS.len()).map(chips).collect_view()}</div>
                </ZetBubble>
            </div>
            <div style=format!("position: absolute; {zet_at}; z-index: 7")>
                <Zet size=size mood=s.mood />
            </div>
        </Show>
    }
}
