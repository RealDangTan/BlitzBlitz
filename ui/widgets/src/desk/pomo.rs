//! Đồng hồ Pomodoro: chọn việc, chọn độ dài, chọn chuông, và trả lời câu hỏi lúc nghỉ. Dùng chung cho đồng hồ trong
//! thanh và đồng hồ ghim ra desktop.

use super::Feed;
use super::rows;
use super::state::{State, widget};
use crate::prelude::*;
use crate::sound;
use blitz_core::act::pomo_step;
use blitz_core::model::Bell;
use blitz_core::rules::{POMO_LEAST, POMO_MOST, POMO_RESTS, POMO_WORKS};
use blitz_core::wire::WidgetKind;
use blitz_core::{Pomo, PomoKind, Prefs};

/// Người dùng muốn làm gì trong lượt tới.
#[derive(Clone, Debug, PartialEq)]
pub enum Aim {
    /// Chưa chọn: lấy việc đầu tiên chưa xong của hôm nay.
    First,
    /// Không gắn task nào.
    Nothing,
    Task(Id),
}

/// Đồng hồ nào trong cửa sổ này. Các widget ở `more/` cũng dùng nó để biết mình đang nằm trong thanh hay ghim ngoài desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Host {
    Bar,
    Pin,
}

impl Host {
    /// Component đang dựng nằm ở đâu. Thanh thì tự báo, còn lại đều là ghim ngoài desktop.
    pub fn here() -> Host {
        use_context().unwrap_or(Host::Pin)
    }
}

/// Bảng mở ra dưới đồng hồ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Panel {
    Tasks,
    More,
}

/// Đồng hồ ghim cao bao nhiêu: hàng đồng hồ, và từng phần mở ra bên dưới. Chỉ để nhích nó lên khỏi đáy màn, nên không cần
/// đúng từng px.
const MINI: f64 = 92.0;
const TIMES: f64 = 46.0;
const MORE: f64 = 148.0;
const ASK: f64 = 116.0;
/// Bảng chọn việc: ô tìm và viền, rồi danh sách cao nhất và thấp nhất.
const PICK_REST: f64 = 78.0;
const LIST: (f64, f64) = (232.0, 124.0);

impl State {
    fn pomo_now(self) -> Option<Pomo> {
        self.app.peek(|d| d.pomo_now().cloned())
    }

    pub fn working(self) -> bool {
        self.pomo_now().is_some_and(|p| p.kind.is_work() && p.ends.is_some())
    }

    /// Việc sẽ làm trong lượt tới.
    pub fn next_task(self) -> Option<Id> {
        let first = || self.rows_now().iter().find(|t| t.done_at.is_none()).map(|t| t.id.clone());
        match self.aim.get_untracked() {
            Aim::Nothing => None,
            Aim::Task(id) if self.app.peek(|d| rows::can_do(d, &id)) => Some(id),
            Aim::Task(_) | Aim::First => first(),
        }
    }

    /// Độ dài lượt tới: vừa bấm, không thì lần chọn gần nhất.
    fn minutes_now(self) -> u16 {
        self.minutes.get_untracked().unwrap_or_else(|| self.app.peek(|d| d.prefs().pomo_work))
    }

    pub fn play(self) {
        let (action, task) = match self.pomo_now() {
            None => {
                self.stop("minutes");
                let task = self.next_task();
                (Action::PomoStart { task: task.clone(), minutes: Some(self.minutes_now()) }, task)
            }
            Some(p) if p.ends.is_some() => (Action::PomoPause, None),
            Some(p) => (Action::PomoResume, p.task.filter(|_| p.kind.is_work())),
        };
        // Bắt tay vào đúng việc đang được nhắc thì lời nhắc coi như đã trả lời.
        if let Some(id) = task.filter(|id| self.due.with_untracked(|d| d.iter().any(|r| r.id == *id))) {
            self.end_due(&id);
        }
        self.panel.set(None);
        let app = self.app;
        spawn_local(async move {
            if let Err(e) = app.act(action).await {
                app.say(e.0);
            }
            // Độ dài vừa chọn giờ đã nằm trong cài đặt.
            self.minutes.try_set(None);
        });
    }

    /// "Nghỉ luôn" hoặc "Làm tiếp".
    pub fn next_round(self) {
        // Việc của lượt trước đã xong thì lượt mới lấy việc kế tiếp.
        let done = self.pomo_now().filter(|p| !p.kind.is_work()).and_then(|p| p.task).is_some_and(|id| !self.app.peek(|d| rows::can_do(d, &id)));
        let action = if done { Action::PomoStart { task: self.next_task(), minutes: None } } else { Action::PomoNext };
        let app = self.app;
        spawn_local(async move {
            if let Err(e) = app.act(action).await {
                app.say(e.0);
                return;
            }
            let rest = app.peek(|d| d.pomo_now().filter(|p| !p.kind.is_work()).map(rows::rest_text));
            match rest {
                _ if self.gone() => {}
                Some(text) => self.hop(text),
                None => self.game.set(false),
            }
        });
    }

    // ---- Các bảng chọn

    pub fn toggle_panel(self, host: Host, panel: Panel) {
        let now = Some((host, panel));
        self.find.set(String::new());
        self.panel.update(|p| *p = if *p == now { None } else { now });
    }

    pub fn close_panel(self, host: Host) {
        if self.panel.with_untracked(|p| p.is_some_and(|(at, _)| at == host)) {
            self.panel.set(None);
        }
    }

    fn pick_task(self, task: Option<Id>) {
        self.panel.set(None);
        self.aim.set(task.clone().map_or(Aim::Nothing, Aim::Task));
        if self.pomo_now().is_some_and(|p| p.kind.is_work()) {
            self.app.send(Action::PomoTask { task });
        }
    }

    /// Bấm liên tiếp nhiều cái thì đợi ngừng tay rồi mới lưu.
    fn set_minutes(self, minutes: u16) {
        self.minutes.set(Some(minutes));
        self.later("minutes", 500, move || {
            let app = self.app;
            spawn_local(async move {
                let prefs = Prefs { pomo_work: minutes, ..app.peek(|d| d.prefs()) };
                if let Err(e) = app.act(Action::Save(vec![prefs.into()])).await {
                    app.say(e.0);
                }
                if self.minutes.try_get_untracked().flatten() == Some(minutes) {
                    self.minutes.set(None);
                }
            });
        });
    }

    /// Đồng hồ ghim đang cao bao nhiêu.
    pub(super) fn pomo_tall(self) -> f64 {
        let (idle, asks) = {
            let now = self.app.with(|d| rows::pomo(d, &self.app.now(), None));
            (now.mode == "idle", self.asks(now.offer))
        };
        let panel = self.panel.get().filter(|(host, _)| *host == Host::Pin).map(|(_, p)| p);
        let tasks = panel == Some(Panel::Tasks);
        let parts = [(asks, ASK), (idle && !tasks, TIMES), (panel == Some(Panel::More), MORE), (tasks, PICK_REST + LIST.0)];
        MINI + parts.iter().filter(|(on, _)| *on).map(|(_, h)| h).sum::<f64>()
    }

    /// Như [`State::pomo_tall`], khi danh sách việc đã thu lại hết mức vì khối xuống gần đáy màn.
    pub(super) fn pomo_least(self) -> f64 {
        let tasks = self.panel.get() == Some((Host::Pin, Panel::Tasks));
        self.pomo_tall() - if tasks { LIST.0 - LIST.1 } else { 0.0 }
    }

    /// Còn phải hỏi "xong việc này chưa" không.
    fn asks(self, offer: Option<(Id, Id)>) -> bool {
        offer.is_some_and(|(round, _)| self.asked.with(|a| *a != Some(round)))
    }
}

/// Phần bên dưới đồng hồ: câu hỏi lúc nghỉ, độ dài khi chưa chạy, và bảng đang mở. `room` là cả khối được cao tới đâu.
#[component]
pub fn PomoPanel(host: Host, #[prop(into)] room: Signal<f64>) -> impl IntoView {
    let (s, f) = (State::here(), Feed::here());
    let shown = Memo::new(move |_| s.panel.get().filter(|(at, _)| *at == host).map(|(_, p)| p));
    let (tasks, more) = (calc(move || shown.get() == Some(Panel::Tasks)), calc(move || shown.get() == Some(Panel::More)));
    let times = calc(move || f.pomo.with(|p| p.mode == "idle") && !tasks.get());
    view! {
        <Ask />
        <Show when=yes!(times)>
            <Times />
        </Show>
        <Show when=yes!(more)>
            <More />
        </Show>
        <Show when=yes!(tasks)>
            <Tasks host=host room=room />
        </Show>
    }
}

/// "Xong việc này chưa?", hỏi ngay trong giờ nghỉ sau lượt làm.
#[component]
fn Ask() -> impl IntoView {
    let (s, f) = (State::here(), Feed::here());
    let offer = Memo::new(move |_| f.pomo.with(|p| p.offer.clone()).filter(|o| s.asks(Some(o.clone()))));
    let title = s.app.memo(move |d, _| offer.get().and_then(|(_, id)| d.tasks.get(&id).map(|t| t.title.clone())).unwrap_or_default());
    let on = calc(move || offer.with(Option::is_some));
    // Việc lặp lại thì tick xong vẫn còn đó cho lần sau, nên phải nhớ là đã trả lời.
    let answer = move |done: bool| {
        let Some((round, id)) = offer.get_untracked() else { return };
        s.asked.set(Some(round));
        if done {
            s.flip(&id);
        }
    };
    view! {
        <Show when=yes!(on)>
            <PomoAsk task=title on_done=move |_| answer(true) on_not_yet=move |_| answer(false) />
        </Show>
    }
}

/// Lượt tới dài bao lâu.
#[component]
fn Times() -> impl IntoView {
    let (s, f) = (State::here(), Feed::here());
    let now = calc(move || f.pomo.with(|p| p.minutes));
    let list = calc(move || pills(POMO_WORKS.to_vec(), now.get(), move |m| s.set_minutes(m)));
    let step = move |up: bool| move |_: ev::MouseEvent| s.set_minutes(pomo_step(now.get_untracked(), up));
    view! {
        <PomoChips say=t!("Lượt làm dài bao lâu") list=list steps=true can_less=calc(move || now.get() > POMO_LEAST) can_more=calc(move || now.get() < POMO_MOST)
            on_less=step(false) on_more=step(true) />
    }
}

/// Nghỉ bao lâu, và chuông kêu thế nào.
#[component]
fn More() -> impl IntoView {
    let s = State::here();
    let rest = s.app.memo(|d, _| d.prefs().pomo_rest);
    let rests = calc(move || {
        let now = rest.get();
        let mut all = POMO_RESTS.to_vec();
        // Đặt trong Cài đặt thì có thể là số khác; vẫn phải thấy nó.
        if !all.contains(&now) {
            all.push(now);
            all.sort_unstable();
        }
        pills(all, now, move |m| s.app.send(Action::Save(vec![Prefs { pomo_rest: m, ..s.app.peek(|d| d.prefs()) }.into()])))
    });
    let bells = calc(move || {
        let now = s.app.local.with(|l| widget(l, WidgetKind::Pomo).options.bell);
        let pill = |bell: Bell| {
            let press = move |_: ev::MouseEvent| {
                s.tune(WidgetKind::Pomo, |w| w.options.bell = bell);
                sound::chime(bell, PomoKind::Work);
            };
            Pill { label: bell.label().into(), say: bell.label().into(), on: bell == now, press: On::from(press) }
        };
        Bell::ALL.map(pill).to_vec()
    });
    view! {
        <PomoChips label=t!("Nghỉ") say=t!("Nghỉ bao lâu") list=rests />
        <PomoChips label=t!("Chuông") say=t!("Chuông khi hết lượt") list=bells cols=2.0 />
    }
}

fn pills(all: Vec<u16>, now: u16, set: impl Fn(u16) + Copy + Send + Sync + 'static) -> Vec<Pill> {
    let pill = |m: u16| Pill { label: m.to_string(), say: t!("{m} phút", m), on: m == now, press: On::from(move |_: ev::MouseEvent| set(m)) };
    all.into_iter().map(pill).collect()
}

/// Chọn việc cho lượt đang chạy hoặc lượt tới.
#[component]
fn Tasks(host: Host, #[prop(into)] room: Signal<f64>) -> impl IntoView {
    let (s, f) = (State::here(), Feed::here());
    let groups = s.app.memo(move |d, clock| {
        let late = s.widget(WidgetKind::Today).options.late;
        s.find.with(|find| rows::choices(d, clock, late, find))
    });
    let long = s.app.memo(move |d, clock| rows::is_long(&rows::choices(d, clock, s.widget(WidgetKind::Today).options.late, "")));
    let chosen = Memo::new(move |_| {
        f.tasks.track();
        s.aim.track();
        f.pomo.with(|p| if p.mode == "idle" { s.next_task() } else { p.task.clone() })
    });
    let list = calc(move || {
        let now = chosen.get();
        let row = |t: blitz_core::Task| {
            let id = t.id.clone();
            PickRow { on: now.as_ref() == Some(&t.id), press: On::from(move |_| s.pick_task(Some(id.clone()))), title: t.title, id: t.id, head: false }
        };
        let block = |(name, tasks): (&'static str, Vec<blitz_core::Task>)| {
            std::iter::once(PickRow { id: name.into(), title: name.into(), head: true, ..PickRow::default() }).chain(tasks.into_iter().map(row))
        };
        groups.get().into_iter().flat_map(block).collect::<Vec<_>>()
    });
    let first = move || list.with_untracked(|l| l.iter().find(|r| !r.head).map(|r| r.id.clone()));
    let enter = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            e.prevent_default();
            if let Some(id) = first() {
                s.pick_task(Some(id));
            }
        }
    };
    let tall = calc(move || (room.get() - MINI - PICK_REST).clamp(LIST.1, LIST.0));
    let node = NodeRef::<html::Div>::new();
    // Trong thanh thì cuộn cho thấy trọn bảng vừa mở.
    Effect::new(move |_| {
        if node.get().is_some() && host == Host::Bar {
            super::bar::peek(s, "[data-clock]");
        }
    });
    view! {
        <div node_ref=node>
            <PomoPick rows=list tall=tall free=calc(move || chosen.with(Option::is_none)) can_find=long find=s.find on_find=On::from(move |t| s.find.set(t))
                on_key=enter on_free=move |_| s.pick_task(None) />
        </div>
    }
}
