//! Inbox mở từ Zét: thêm, tick, sửa và xóa ngay ngoài desktop, không cần mở app.

use super::place::Beside;
use super::rows;
use super::state::{Pop, State};
use super::zet::near;
use crate::prelude::*;
use blitz_core::time::add_days;
use blitz_core::{Plan, Task, fmt};

/// Bề ngang của khung, và khung muốn cao bao nhiêu khi còn chỗ.
const WIDE: f64 = 328.0;
const WANT: f64 = 440.0;

/// Trạng thái của khung Inbox.
#[derive(Clone, Copy, Default)]
pub struct Inbox {
    /// Chữ đang gõ trong ô thêm việc.
    text: RwSignal<String>,
    /// Việc đang mở để sửa, và tên đang gõ của nó.
    open: RwSignal<Option<Id>>,
    name: RwSignal<String>,
    /// Việc vừa tick còn đứng lại một nhịp cho kịp thấy.
    hold: RwSignal<Vec<Id>>,
}

impl State {
    pub fn toggle_inbox(self) {
        let open = self.pop.get_untracked() == Some(Pop::Inbox);
        self.close_pop();
        if !open {
            self.pop.set(Some(Pop::Inbox));
            self.wake();
        }
    }

    /// Đóng khung hay menu đang mở cạnh Zét, lưu nốt tên đang sửa.
    pub fn close_pop(self) {
        self.shut_row(true);
        if self.pop.with_untracked(Option::is_some) {
            self.pop.set(None);
        }
    }

    /// Chỗ của khung Inbox khi nó đang mở.
    pub fn inbox_at(self) -> Option<(Beside, f64)> {
        let at = || self.stage.get().beside(self.feet(), self.zet_size(), (WIDE, WANT));
        (self.pop.get() == Some(Pop::Inbox)).then(|| (at(), WIDE))
    }

    fn open_row(self, t: &Task) {
        self.shut_row(true);
        self.inbox.name.set(t.title.clone());
        self.inbox.open.set(Some(t.id.clone()));
    }

    fn shut_row(self, save: bool) {
        if save {
            self.save_name();
        }
        if self.inbox.open.with_untracked(Option::is_some) {
            self.inbox.open.set(None);
        }
    }

    /// Tên trống thì giữ tên cũ.
    fn save_name(self) {
        let Some(id) = self.inbox.open.get_untracked() else { return };
        let name = self.inbox.name.get_untracked().trim().to_owned();
        let same = self.app.peek(|d| d.tasks.get(&id).is_none_or(|t| t.title == name));
        if !name.is_empty() && !same {
            self.app.send(Action::Edit { ids: vec![id], edits: vec![Edit::Title(name)] });
        }
    }

    fn add_to_inbox(self, e: ev::KeyboardEvent) {
        if e.key() != "Enter" || e.is_composing() {
            return;
        }
        let title = self.inbox.text.get_untracked().trim().to_owned();
        if title.is_empty() {
            return;
        }
        e.prevent_default();
        self.inbox.text.set(String::new());
        let app = self.app;
        spawn_local(async move {
            match app.act(Action::Add(Draft { title, ..Draft::default() })).await {
                Ok(reply) => {
                    if let Some(id) = reply.made.into_iter().next() {
                        self.show_row(id);
                    }
                }
                Err(e) => app.say(e.0),
            }
        });
    }

    /// Danh sách dài thì cuộn tới việc vừa thêm.
    fn show_row(self, id: Id) {
        request_animation_frame(move || {
            let Some(root) = self.root.try_get_untracked().flatten() else { return };
            if let Ok(Some(row)) = root.query_selector(&format!("[data-pop] [data-task=\"{id}\"]")) {
                let to = web_sys::ScrollIntoViewOptions::new();
                to.set_block(web_sys::ScrollLogicalPosition::Nearest);
                row.scroll_into_view_with_scroll_into_view_options(&to);
            }
        });
    }

    fn tick_row(self, t: &Task) {
        self.shut_row(true);
        if t.done_at.is_some() {
            self.app.send(Action::Undone { id: t.id.clone() });
            return;
        }
        self.inbox.hold.update(|l| l.push(t.id.clone()));
        self.later("inbox", 1400, move || self.inbox.hold.set(Vec::new()));
        let title = t.title.clone();
        self.app.send_undoable(Action::Done { id: t.id.clone(), on: None }, move |r| format!("Xong “{title}”{}", self.done_more(r)));
    }

    fn act_on_row(self, what: InboxAct) {
        let Some(id) = self.inbox.open.get_untracked() else { return };
        let today = self.app.now().today();
        let plan = |day: Option<Day>| {
            self.app.send(Action::Edit { ids: vec![id.clone()], edits: vec![Edit::Plan(day.map(Plan::on))] });
        };
        match what {
            InboxAct::Today => plan(Some(today)),
            InboxAct::Tomorrow => plan(Some(add_days(today, 1))),
            InboxAct::NoDate => plan(None),
            InboxAct::Trash => {
                self.shut_row(false);
                let title = self.app.peek(|d| d.tasks.get(&id).map(|t| t.title.clone())).unwrap_or_default();
                self.app.send_undoable(Action::Trash { kind: Kind::Task, id }, move |_| t!("Đã xóa “{title}”", title));
            }
            InboxAct::Show => {
                self.close_pop();
                self.open_task(id);
            }
        }
    }
}

/// Khung Inbox cạnh Zét.
#[component]
pub fn InboxBeside(#[prop(into)] at: Signal<Beside>) -> impl IntoView {
    let s = State::here();
    let Inbox { text, open, name, hold } = s.inbox;
    let tasks = s.app.memo(move |d, clock| hold.with(|hold| rows::inbox(d, clock, hold)));
    let row = move |t: Task| {
        let (tick, press) = (t.clone(), t.clone());
        InboxItem {
            title: t.title.clone(),
            pr: t.priority.as_str(),
            date: fmt::when(&t, s.app.clock.get().today()),
            done: t.done_at.is_some(),
            open: open.with(|o| o.as_ref() == Some(&t.id)),
            tick: On::from(move |_| s.tick_row(&tick)),
            press: On::from(move |_| {
                if press.done_at.is_none() {
                    s.open_row(&press);
                }
            }),
            id: t.id,
        }
    };
    let items = calc(move || tasks.get().into_iter().map(row).collect::<Vec<_>>());
    let tall = calc(move || at.get().room.min(WANT));
    let look = calc(move || format!("{}; animation: {} .2s ease", near(s, at.get(), WIDE), if at.get().under { "bz-drop" } else { "bz-rise" }));
    let (input, title) = (NodeRef::<html::Input>::new(), NodeRef::<html::Input>::new());
    // Mở ra là gõ được ngay; mở một việc thì con trỏ vào tên của nó.
    Effect::new(move |_| {
        let on_title = open.with(Option::is_some);
        request_animation_frame(move || {
            if let Some(el) = if on_title { title } else { input }.try_get_untracked().flatten() {
                super::focus(&el);
            }
        });
    });
    let name_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            s.shut_row(true);
        } else if e.key() == "Escape" {
            // Bỏ tên vừa gõ, khung Inbox vẫn mở.
            e.stop_propagation();
            s.shut_row(false);
        }
    };
    view! {
        <div class="hit" data-pop style=look>
            <InboxPop tasks=items tall=tall tail=calc(move || at.get().tail) under=calc(move || at.get().under) value=text input_ref=input on_text=On::from(move |t| text.set(t)) on_key=On::from(move |e| s.add_to_inbox(e))
                name=name name_ref=title on_name=On::from(move |t| name.set(t)) on_name_key=On::from(name_key) on_name_blur=On::from(move |_| s.save_name()) on_act=On::from(move |a| s.act_on_row(a)) on_close=move |_| s.close_pop() />
        </div>
    }
}
