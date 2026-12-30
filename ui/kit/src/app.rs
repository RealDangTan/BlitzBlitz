//! Kho dữ liệu của giao diện, đặt trong context: `let app = App::here();`
//!
//! Đọc bằng [`App::memo`], [`App::with`]. Đổi bằng [`App::act`] hoặc [`App::send`]. Giao diện không tự sửa dữ liệu:
//! nó gửi `Action`, phần nền áp luật, ghi vào máy rồi trả về những bản ghi đã đổi.

use blitz_core::t;
use crate::bridge;
use crate::on::On;
use blitz_core::act::{Action, Reply};
use blitz_core::ledger::{Stored, Touched};
use blitz_core::model::PomoKind;
use blitz_core::remind::{self, Reminder};
use blitz_core::wire::{self, Desk, Done, Drift, Event, Go, Local, Oops, Snapshot, SyncState};
use blitz_core::{Clock, Data, Id, Kind, Lang, Millis};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::json;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::time::Duration;

/// Một câu thông báo ở góc dưới.
#[derive(Clone, PartialEq)]
pub struct Said {
    pub text: String,
    /// Nút bên phải và việc nó làm, thường là "Hoàn tác".
    pub button: Option<(String, On<()>)>,
    /// Tăng dần, để câu mới giống câu cũ vẫn tính giờ lại từ đầu.
    pub no: u32,
}

/// Một lần đổi: số thứ tự (xem `Done::rev`) và bản mới của những bản ghi đã đổi.
type News = (u64, Vec<Touched>);

#[derive(Clone, Copy)]
pub struct App {
    data: StoredValue<Data>,
    rev: RwSignal<u32>,
    /// Lần đổi cuối đã nhận của từng bản ghi, và lần đổi của bản chụp lúc mở. Xem `Done::rev`.
    seen: StoredValue<HashMap<(Kind, Id), u64>>,
    base: StoredValue<u64>,
    /// Những lần đổi đang chờ, xem [`App::hold`]. `None` là không ai giữ.
    held: StoredValue<Option<Vec<News>>>,
    /// Lượt Pomodoro vừa hết giờ, kèm số đếm để hai lần giống nhau vẫn là hai tin.
    pub pomo: RwSignal<Option<(u32, PomoKind)>>,
    /// Tin riêng cho cửa sổ desktop.
    pub desk: RwSignal<Option<(u32, Desk)>>,
    /// Thứ đang được kéo từ màn hình khác sang cửa sổ desktop này.
    pub drift: RwSignal<Option<Drift>>,
    pub clock: RwSignal<Clock>,
    pub local: RwSignal<Local>,
    /// Linked folder của từng Project trên máy này.
    pub paths: RwSignal<BTreeMap<Id, String>>,
    pub said: RwSignal<Option<Said>>,
    /// Nơi phần nền muốn mở. Màn nào nhận thì đặt lại `None`.
    pub go: RwSignal<Option<Go>>,
    /// Board đang mở, để Zét biết người dùng đang nhìn vào đâu. `Some("")` là đang ở màn Board mà chưa mở board nào.
    pub board: RwSignal<Option<Id>>,
    pub sync: RwSignal<SyncState>,
    /// Tiến độ tải gói nghe.
    pub voice: RwSignal<Option<u8>>,
    /// Bản đang chạy và bản mới nếu có.
    pub update: RwSignal<wire::Update>,
    /// Tăng khi file trong một Linked folder đổi.
    pub folder_rev: RwSignal<BTreeMap<Id, u32>>,
    /// Lời nhắc vừa tới, để rung chuông. Nơi nào nhận thì đặt lại `None`.
    pub reminder: RwSignal<Option<Reminder>>,
    /// Mọi lời nhắc cửa sổ này đang chờ người dùng trả lời, cái tới trước đứng trước.
    pub due: RwSignal<Vec<Reminder>>,
    /// Thẻ của Habit vừa ghi xong ở cửa sổ này. Lời nhắc hết hạn ngay khi ghi, nhưng thẻ còn ở lại để ăn mừng và để kể
    /// nhật ký. Xem [`HabitDue`](crate::due::HabitDue).
    pub won: RwSignal<Option<remind::Card>>,
    /// Lần gần nhất người dùng rời app rồi quay lại. Lời nhắc tới trước lúc này thì có thể họ vừa bấm thông báo của nó.
    pub back: RwSignal<Millis>,
    frozen: StoredValue<bool>,
    /// Chủ của những hàm sống lâu hơn chỗ tạo ra chúng.
    root: StoredValue<Owner>,
}

impl App {
    pub fn here() -> App {
        expect_context()
    }

    /// Dựng kho từ dữ liệu phần nền đưa lúc mở cửa sổ.
    pub fn new(open: Snapshot, clock: Clock, frozen: bool) -> App {
        let mut data = Data::default();
        for Stored { kind, id, fields, .. } in &open.stored {
            data.set(*kind, id, fields);
        }
        let clock = clock.starting_at(data.prefs().day_start);
        App {
            data: StoredValue::new(data),
            rev: RwSignal::new(0),
            seen: StoredValue::new(HashMap::new()),
            base: StoredValue::new(open.rev),
            held: StoredValue::new(None),
            pomo: RwSignal::new(None),
            desk: RwSignal::new(None),
            drift: RwSignal::new(None),
            clock: RwSignal::new(clock),
            local: RwSignal::new(open.local),
            paths: RwSignal::new(open.paths.into_iter().collect()),
            said: RwSignal::new(None),
            go: RwSignal::new(None),
            board: RwSignal::new(None),
            sync: RwSignal::new(SyncState::Off),
            voice: RwSignal::new(None),
            update: RwSignal::new(wire::Update::default()),
            folder_rev: RwSignal::new(BTreeMap::new()),
            reminder: RwSignal::new(None),
            due: RwSignal::new(Vec::new()),
            won: RwSignal::new(None),
            back: RwSignal::new(0),
            frozen: StoredValue::new(frozen),
            root: StoredValue::new(Owner::new()),
        }
    }

    /// Mở dữ liệu, nghe phần nền và giữ đồng hồ chạy.
    pub async fn open() -> Result<App, Oops> {
        // Nghe trước rồi mới lấy dữ liệu, để không lọt mất lần đổi nào xảy ra ở giữa.
        let early = Rc::new(RefCell::new(Some(Vec::new())));
        let ready: Rc<Cell<Option<App>>> = Rc::default();
        bridge::listen({
            let (early, ready) = (early.clone(), ready.clone());
            move |e| match (ready.get(), early.borrow_mut().as_mut()) {
                (Some(app), _) => app.hear(e),
                (None, Some(wait)) => wait.push(e),
                (None, None) => {}
            }
        })
        .await;
        let open: Snapshot = bridge::call("open", json!({})).await?;
        let note = open.note.clone();
        let app = App::new(open, bridge::web::clock(), false);
        ready.set(Some(app));
        let waited = early.take();
        waited.into_iter().flatten().for_each(|e| app.hear(e));
        if let Some(note) = note {
            app.say(note);
        }
        set_interval(move || app.tick(), Duration::from_secs(1));
        Ok(app)
    }

    fn hear(self, event: Event) {
        match event {
            Event::Changed { rev, touched } => self.apply(rev, touched),
            Event::Local(local) => self.local.set(*local),
            Event::Remind(r) => self.remind(r),
            Event::Answered(id) => self.forget_due(&id),
            Event::Pomo(kind) => self.pomo.update(|now| *now = Some((now.map_or(0, |n| n.0) + 1, kind))),
            Event::NewDay => self.tick(),
            Event::Folder(id) => self.folder_rev.update(|m| *m.entry(id).or_default() += 1),
            Event::Sync(s) => self.sync.set(s),
            Event::Outside { said, batch } => self.say_undo(said, batch),
            Event::Voice(v) => self.voice.set(v),
            Event::Update(u) => self.update.set(*u),
            Event::Go(go) => self.go.set(Some(go)),
            Event::Desk(d) => self.desk.update(|now| *now = Some((now.map_or(0, |n| n.0) + 1, d))),
            Event::Drift(d) => self.drift.set(d.map(|d| *d)),
        }
    }

    /// Đồng hồ chỉ báo khi sang phút mới, để màn hình không vẽ lại mỗi giây.
    fn tick(self) {
        if self.frozen.get_value() {
            return;
        }
        let now = bridge::web::clock().starting_at(self.peek(|d| d.prefs().day_start));
        let old = self.clock.get_untracked();
        if now.now / 60_000 != old.now / 60_000 || now.tz != old.tz || now.day_start != old.day_start {
            self.clock.set(now);
        }
    }

    /// Nhận bản mới của những bản ghi vừa đổi. Đang [`App::hold`] thì chúng chờ.
    fn apply(self, rev: u64, touched: Vec<Touched>) {
        let news = (rev, touched);
        let now = self.held.try_update_value(|held| match held {
            Some(wait) => {
                wait.push(news);
                None
            }
            None => Some(news),
        });
        if let Some(news) = now.flatten() {
            self.take_in(vec![news]);
        }
    }

    /// Đưa các lần đổi vào kho, bỏ qua tin cũ tới muộn. Bao nhiêu lần thì màn hình cũng chỉ tính lại một lượt.
    fn take_in(self, all: Vec<News>) {
        let base = self.base.get_value();
        let mut fresh = false;
        self.data.update_value(|d| {
            self.seen.update_value(|seen| {
                for (rev, touched) in all {
                    for Touched { kind, id, now } in touched {
                        let last = seen.entry((kind, id.clone())).or_insert(base);
                        if rev <= *last {
                            continue;
                        }
                        *last = rev;
                        fresh = true;
                        match now {
                            Some(record) => d.put(record),
                            None => d.remove(kind, &id),
                        }
                    }
                }
            });
        });
        if fresh {
            self.rev.update(|r| *r += 1);
            self.tick();
        }
    }

    /// Từ giờ dữ liệu đổi thì vẫn được ghi, nhưng màn hình chưa nhận: mỗi lần nhận là mọi thứ đang hiện phải tính lại, đủ
    /// để làm khựng một nét đang vẽ. Ai gọi thì phải gọi [`App::release`] khi tay đã nghỉ.
    pub fn hold(self) {
        if !self.is_held() {
            self.held.set_value(Some(vec![]));
        }
    }

    pub fn is_held(self) -> bool {
        self.held.with_value(Option::is_some)
    }

    /// Nhận một lượt mọi thứ đã đổi từ lúc [`App::hold`].
    pub fn release(self) {
        if let Some(all) = self.held.try_update_value(Option::take).flatten() {
            self.take_in(all);
        }
    }

    /// Nhận kết quả của việc vừa làm. Người gọi sẽ đọc nó ngay, nên không chờ nữa.
    fn land(self, rev: u64, touched: Vec<Touched>) {
        self.release();
        self.apply(rev, touched);
    }

    /// Đọc dữ liệu và vẽ lại khi dữ liệu đổi.
    pub fn with<T>(self, f: impl FnOnce(&Data) -> T) -> T {
        self.rev.track();
        self.data.with_value(f)
    }

    /// Đọc một lần, thường dùng trong hàm xử lý khi bấm.
    pub fn peek<T>(self, f: impl FnOnce(&Data) -> T) -> T {
        self.data.with_value(f)
    }

    /// Giá trị tính từ dữ liệu và đồng hồ, chỉ báo khi kết quả thật sự khác.
    pub fn memo<T: PartialEq + Send + Sync + 'static>(
        self,
        f: impl Fn(&Data, &Clock) -> T + Send + Sync + 'static,
    ) -> Memo<T> {
        Memo::new(move |_| {
            let clock = self.clock.get();
            self.with(|d| f(d, &clock))
        })
    }

    /// Đồng hồ lúc này, chính xác tới mili giây.
    pub fn now(self) -> Clock {
        let clock = self.clock.get_untracked();
        if self.frozen.get_value() { clock } else { Clock { now: bridge::web::clock().now, ..clock } }
    }

    /// Làm một việc và chờ kết quả.
    pub async fn act(self, action: Action) -> Result<Reply, Oops> {
        let done: Done = bridge::call("act", json!({ "action": action })).await?;
        self.land(done.rev, done.touched);
        Ok(done.reply)
    }

    /// Như [`App::act`], kèm bản mới của những bản ghi vừa đổi. Dùng cho màn tự giữ lịch sử hoàn tác và làm lại.
    pub async fn act_seen(self, action: Action) -> Result<(Reply, Vec<Touched>), Oops> {
        let done: Done = bridge::call("act", json!({ "action": action })).await?;
        self.land(done.rev, done.touched.clone());
        Ok((done.reply, done.touched))
    }

    /// Như [`App::act_seen`], nhưng đang [`App::hold`] thì kết quả cũng chờ cùng những lần đổi khác.
    pub async fn act_quiet(self, action: Action) -> Result<(Reply, Vec<Touched>), Oops> {
        let done: Done = bridge::call("act", json!({ "action": action })).await?;
        self.apply(done.rev, done.touched.clone());
        Ok((done.reply, done.touched))
    }

    /// Hoàn tác lần đổi `batch`, trả về những bản ghi vừa quay lại như cũ.
    pub async fn undo_seen(self, batch: &str) -> Result<Vec<Touched>, Oops> {
        let done: Done = bridge::call("undo", json!({ "batch": batch })).await?;
        self.land(done.rev, done.touched.clone());
        Ok(done.touched)
    }

    /// Làm một việc, không cần kết quả. Lỗi thì hiện thành thông báo.
    pub fn send(self, action: Action) {
        spawn_local(async move {
            if let Err(e) = self.act(action).await {
                self.say(e.0);
            }
        });
    }

    /// Làm một việc rồi báo kèm nút Hoàn tác. `text` nhận kết quả; trả về chuỗi trống thì không báo.
    pub fn send_undoable(self, action: Action, text: impl FnOnce(&Reply) -> String + 'static) {
        spawn_local(async move {
            match self.act(action).await {
                Ok(reply) => {
                    let text = text(&reply);
                    if !text.is_empty() {
                        self.say_undo(text, reply.batch);
                    }
                }
                Err(e) => self.say(e.0),
            }
        });
    }

    pub fn undo(self, batch: Id) {
        spawn_local(async move {
            match bridge::call::<Done>("undo", json!({ "batch": batch })).await {
                Ok(done) => self.land(done.rev, done.touched),
                Err(e) => self.say(e.0),
            }
        });
    }

    // ---- Lời nhắc

    /// Một lời nhắc vừa tới. Việc này đang được nhắc rồi thì lấy lần mới.
    pub fn remind(self, r: Reminder) {
        self.due.update(|l| {
            l.retain(|old| old.id != r.id);
            l.push(r.clone());
        });
        self.reminder.set(Some(r));
    }

    /// Thẻ nhắc có hiện ngay trong cửa sổ chính không. Trên PC thì nó hiện ngoài desktop, cho tới khi người dùng tắt việc
    /// đó trong Cài đặt.
    pub fn due_inside(self) -> Memo<bool> {
        let always = !bridge::is_native() || bridge::is_android();
        Memo::new(move |_| always || self.local.with(|l| !l.popup))
    }

    /// Thẻ nhắc đang hiện trong cửa sổ chính.
    pub fn due_card(self) -> Memo<Option<remind::Card>> {
        let inside = self.due_inside();
        self.memo(move |d, clock| {
            let next = || if inside.get() { self.due.with(|l| remind::card(d, clock, l)) } else { None };
            self.won.get().or_else(next)
        })
    }

    /// Lấy những lời nhắc đã tới trước khi cửa sổ này mở mà chưa ai trả lời. Android cũng cần: bấm cả nhóm thông báo thì
    /// máy gỡ hết thông báo rồi mở app, mà trang có thể vừa được dựng lại.
    pub fn fetch_due(self) {
        if !bridge::is_native() {
            return;
        }
        spawn_local(async move {
            let Ok(old) = bridge::api::due().await else { return };
            self.due.update(|now| {
                let fresh: Vec<Reminder> = old.into_iter().filter(|r| !now.iter().any(|n| n.id == r.id)).collect();
                now.splice(0..0, fresh);
            });
        });
    }

    /// Người dùng đã trả lời hoặc đóng lời nhắc này. Phần nền báo cho các cửa sổ khác.
    pub fn end_due(self, id: &str) {
        if self.won.with_untracked(|c| c.as_ref().is_some_and(|c| c.id == id)) {
            self.won.set(None);
        }
        self.forget_due(id);
        let id = id.to_owned();
        spawn_local(async move {
            let _ = bridge::api::due_close(&id).await;
        });
    }

    fn forget_due(self, id: &str) {
        if self.due.with_untracked(|l| l.iter().any(|r| r.id == id)) {
            self.due.update(|l| l.retain(|r| r.id != id));
        }
    }

    /// Việc đã xong ở nơi khác thì lời nhắc của nó hết tác dụng, kể cả ở phần nền. Gọi một lần ở nơi hiện thẻ nhắc.
    pub fn watch_due(self) {
        Effect::new(move |_| {
            let clock = self.clock.get();
            let gone = self.due.with(|l| self.with(|d| l.iter().find(|r| !r.still_due(d, &clock)).map(|r| r.id.clone())));
            if let Some(id) = gone {
                self.end_due(&id);
            }
        });
    }

    pub fn say(self, text: impl Into<String>) {
        self.tell(text.into(), None);
    }

    /// Báo kèm nút Hoàn tác cho lần đổi `batch`.
    pub fn say_undo(self, text: impl Into<String>, batch: Id) {
        let undo = (!batch.is_empty()).then(|| {
            let press = move |()| {
                self.said.set(None);
                self.undo(batch.clone());
            };
            (t!("Hoàn tác").to_owned(), self.lasting(press))
        });
        self.tell(text.into(), undo);
    }

    /// Báo kèm một nút tự đặt. Bấm nút là đã trả lời, nên thông báo tắt luôn.
    pub fn say_button(self, text: impl Into<String>, button: impl Into<String>, press: impl Into<On<()>>) {
        let run = self.lasting(press);
        let press = move |()| {
            self.said.set(None);
            run.call(());
        };
        self.tell(text.into(), Some((button.into(), self.lasting(press))));
    }

    /// Thông báo còn nằm đó sau khi nút vừa bấm đã biến mất, nên việc của nó không được mất theo nút ấy.
    fn lasting(self, press: impl Into<On<()>>) -> On<()> {
        self.root.with_value(|root| root.with(|| press.into()))
    }

    fn tell(self, text: String, button: Option<(String, On<()>)>) {
        let no = self.said.with_untracked(|s| s.as_ref().map_or(0, |s| s.no)) + 1;
        self.said.set(Some(Said { text, button, no }));
    }

    /// Đổi ngôn ngữ ở màn chào. Đổi xong là trang tải lại, nên phải đợi phần nền cất rồi mới báo cho giao diện.
    pub async fn greet_in(self, lang: Lang) -> Result<(), Oops> {
        let local = Local { first_lang: lang, ..self.local.get_untracked() };
        bridge::call::<Vec<String>>("set_local", json!({ "local": local })).await?;
        self.local.set(local);
        Ok(())
    }

    /// Đổi cài đặt riêng của máy này.
    pub fn set_local(self, f: impl FnOnce(&mut Local)) {
        self.local.update(f);
        let local = self.local.get_untracked();
        spawn_local(async move {
            match bridge::call::<Vec<String>>("set_local", json!({ "local": local })).await {
                Ok(taken) if !taken.is_empty() => {
                    self.say(t!("App khác đang dùng phím {}. Bạn chọn phím khác nhé.", taken.join(", ")));
                }
                Ok(_) => {}
                Err(e) => self.say(e.0),
            }
        });
    }
}
