//! Vòng đời của một kết nối: nối, nhận bù, gửi phần chưa gửi, rồi chờ thay đổi mới từ cả hai phía.

use blitz_core::t;
use crate::backoff::Backoff;
use crate::pair::{Config, random};
use crate::seal::{EXTRA, Keys, Tag};
use crate::wire::{self, Cell, MAX_IDS, PART, Part, ToDevice, ToServer, close};
use crate::{Local, MAX_MEDIA, News, Used};
use blitz_core::Kind;
use blitz_core::ledger::{Change, Stamp, Stored};
use blitz_core::model::Id;
use blitz_core::wire::{DeviceInfo, Oops, SyncState};
use data_encoding::BASE64URL_NOPAD as B64;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::convert::Infallible;
use std::sync::{Arc, mpsc as wait};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, MissedTickBehavior, interval_at, sleep_until, timeout};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::{self, Message};
use tokio_tungstenite::{Connector, MaybeTlsStream, WebSocketStream, connect_async_tls_with_config};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Hai gói "đang kéo" cách nhau ít nhất chừng này.
const LIVE_GAP: Duration = Duration::from_millis(80);

pub struct Client;

/// Tay cầm của đồng bộ đang chạy. Bỏ nó đi thì đồng bộ cũng dừng.
pub struct Handle {
    orders: mpsc::UnboundedSender<Order>,
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

enum Order {
    Nudge,
    Retry,
    Fresh(wait::Sender<()>),
    Live(Value),
    Remove(Id),
}

/// Các khoảng thời gian, để riêng một chỗ cho test chạy nhanh.
#[derive(Clone, Debug)]
pub(crate) struct Pace {
    pub first_wait: Duration,
    pub longest_wait: Duration,
    /// Có thay đổi mới thì nối lại sớm hơn hẹn, nhưng cách lần trước ít nhất chừng này.
    pub soonest: Duration,
    /// Cứ chừng này lại hỏi server còn đó không. Gói hỏi này không đánh thức phòng và không tính tiền.
    pub ping: Duration,
    /// Im lặng lâu hơn thế thì coi như đứt.
    pub silent: Duration,
    /// Có người đang đợi mà hỏi server lâu hơn thế không thấy trả lời thì coi như đứt. Điện thoại vừa thức dậy thì kết nối
    /// cũ hay đã chết từ lâu mà không ai báo.
    pub probe: Duration,
    /// Đang đợi một câu trả lời mà lâu hơn thế thì nối lại.
    pub stuck: Duration,
    /// Giữ được kết nối chừng này thì lần hỏng sau tính lại từ đầu.
    pub steady: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        let s = Duration::from_secs;
        Self {
            first_wait: s(1),
            longest_wait: s(300),
            soonest: s(15),
            ping: s(20),
            silent: s(45),
            probe: s(2),
            stuck: s(90),
            steady: s(60),
        }
    }
}

impl Client {
    /// Chạy đồng bộ trên một luồng riêng. Không cần ở trong một runtime nào.
    pub fn start(config: Config, local: impl Local) -> Handle {
        Client::start_at(Pace::default(), config, local)
    }

    pub(crate) fn start_at(pace: Pace, config: Config, local: impl Local) -> Handle {
        let (orders, inbox) = mpsc::unbounded_channel();
        let (stop, stopped) = oneshot::channel();
        let thread = std::thread::spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(r) => r,
                Err(e) => {
                    return local.news(News::State(SyncState::Failed(t!("Không chạy được phần đồng bộ: {e}", e))));
                }
            };
            let mut engine = Engine {
                keys: Keys::new(&config.secret),
                backoff: Backoff::new(pace.first_wait, pace.longest_wait),
                pace,
                config,
                local: Box::new(local),
                orders: inbox,
                memory: Memory::default(),
            };
            runtime.block_on(async {
                // Mọi lời gọi vào `Local` đều chạy trọn vẹn giữa hai điểm chờ, nên dừng ở đâu cũng không cắt ngang.
                tokio::select! {
                    biased;
                    _ = stopped => {}
                    () = engine.run() => engine.local.news(News::Removed),
                }
            });
            engine.show(SyncState::Off);
        });
        Handle { orders, stop: Some(stop), thread: Some(thread) }
    }
}

impl Handle {
    /// Máy này vừa lưu một thay đổi hoặc một ảnh mới.
    pub fn nudge(&self) {
        self.order(Order::Nudge);
    }

    /// Nối lại ngay, ví dụ khi máy vừa có mạng, vừa thức dậy, hoặc người dùng bấm "Thử lại".
    pub fn retry(&self) {
        self.order(Order::Retry);
    }

    /// Hỏi server xem còn thay đổi nào chưa nhận. Có tin nhắn về là máy này đã có mọi thứ tính tới lúc hỏi; kênh đóng là
    /// không hỏi được, thường vì mất mạng.
    pub fn fresh(&self) -> wait::Receiver<()> {
        let (tell, told) = wait::channel();
        self.order(Order::Fresh(tell));
        told
    }

    /// Cho máy khác thấy điều đang kéo hoặc đang gõ. Gọi dày cũng được: chỉ cái mới nhất được gửi.
    pub fn live(&self, value: Value) {
        self.order(Order::Live(value));
    }

    /// Gỡ một máy theo `DeviceInfo::id`. Đang mất mạng thì gỡ khi nối lại, miễn là app còn mở.
    pub fn remove(&self, seat: &str) {
        self.order(Order::Remove(seat.to_owned()));
    }

    /// Dừng và đợi luồng đồng bộ kết thúc. Không gọi từ bên trong [`Local`].
    pub fn stop(mut self) {
        self.stop.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }

    fn order(&self, order: Order) {
        // Luồng đã dừng vì máy bị gỡ thì không còn ai nghe, và cũng không còn gì để làm.
        let _ = self.orders.send(order);
    }
}

/// Vì sao một kết nối kết thúc.
#[derive(Debug)]
enum End {
    Removed,
    Offline,
    /// Server quá tải hoặc hết mức miễn phí trong ngày.
    Busy,
    /// Nối lại ngay cũng vô ích. Câu này hiện cho người dùng.
    Refused(String),
}

type Step<T = ()> = Result<T, End>;

impl From<Oops> for End {
    fn from(e: Oops) -> Self {
        End::Refused(e.0)
    }
}

impl From<tungstenite::Error> for End {
    fn from(e: tungstenite::Error) -> Self {
        let tungstenite::Error::Http(reply) = e else { return End::Offline };
        match reply.status().as_u16() {
            401 => End::Refused(t!("Khóa ghép máy không khớp với máy chủ. Bạn thử ghép lại máy này.").into()),
            403 => End::Refused(t!("Máy chủ này chỉ nhận phòng của người khác (biến ROOMS).").into()),
            404 | 426 => End::Refused(t!("Địa chỉ này không phải máy chủ đồng bộ của BlitzBlitz.").into()),
            429 | 500..=599 => End::Busy,
            _ => End::Offline,
        }
    }
}

struct Engine {
    config: Config,
    keys: Keys,
    local: Box<dyn Local>,
    orders: mpsc::UnboundedReceiver<Order>,
    pace: Pace,
    backoff: Backoff,
    memory: Memory,
}

/// Những điều nhớ qua các lần nối lại, để không phải hỏi server lần nữa.
#[derive(Default)]
struct Memory {
    shown: Option<SyncState>,
    /// Những nơi đang đợi biết là đã nhận đủ, xem [`Handle::fresh`].
    waiting: Vec<wait::Sender<()>>,
    /// Máy cần gỡ mà chưa gửi được.
    removals: Vec<Id>,
    /// Ảnh có trên máy này.
    here: HashSet<Id>,
    /// Ảnh chắc chắn đã có trên server, hoặc không bao giờ gửi được.
    sent: HashSet<Id>,
    /// Ảnh đã báo xóa.
    dropped: HashSet<Id>,
    /// Ảnh đang gửi dở và khúc kế tiếp.
    partial: Option<(Id, u16)>,
}

impl Engine {
    /// Chỉ kết thúc khi máy này bị gỡ.
    async fn run(&mut self) {
        self.show(SyncState::Working);
        loop {
            let began = Instant::now();
            let end = match self.session().await {
                Ok(never) => match never {},
                Err(end) => end,
            };
            if began.elapsed() >= self.pace.steady {
                self.backoff.reset();
            } else {
                // Vừa nối lại mà cũng không được thì đừng bắt ai đợi nữa.
                self.memory.waiting.clear();
            }
            let hurry = matches!(end, End::Offline);
            match end {
                End::Removed => return,
                End::Offline | End::Busy => self.show(SyncState::Offline),
                End::Refused(why) => self.show(SyncState::Failed(why)),
            }
            let chance = random().map_or(u32::MAX, u32::from_le_bytes);
            let mut until = Instant::now() + self.backoff.next(chance);
            loop {
                tokio::select! {
                    () = sleep_until(until) => break,
                    order = self.orders.recv() => match order {
                        Some(Order::Retry) => break,
                        Some(Order::Fresh(tell)) => {
                            self.memory.waiting.push(tell);
                            break;
                        }
                        Some(Order::Nudge) if hurry => until = until.min(began + self.pace.soonest),
                        Some(Order::Remove(seat)) => self.memory.removals.push(seat),
                        Some(_) => {}
                        // Tay cầm đã mất; `start_at` sẽ dừng vòng này ngay sau đó.
                        None => std::future::pending().await,
                    },
                }
            }
        }
    }

    async fn session(&mut self) -> Step<Infallible> {
        let ws = timeout(Duration::from_secs(20), self.connect()).await.map_err(|_| End::Offline)??;
        self.show(SyncState::Working);
        let (room, since) = self.local.place()?;
        let now = Instant::now();
        let session = Session {
            e: self,
            ws,
            room,
            since,
            held: false,
            caught_up: false,
            joining: None,
            push: None,
            n: 0,
            media_stale: true,
            ask: VecDeque::new(),
            asked: HashMap::new(),
            uploads: VecDeque::new(),
            wanted: VecDeque::new(),
            up: None,
            down: None,
            skip: HashSet::new(),
            full: false,
            media_used: 0,
            others: false,
            live: None,
            live_at: now,
            heard: now,
            talked: now,
            probe: None,
        };
        session.run().await
    }

    async fn connect(&self) -> Step<Socket> {
        let mut request = self.config.url(&self.keys.room).into_client_request()?;
        let auth = HeaderValue::from_str(&format!("Bearer {}", self.keys.auth))
            .map_err(|_| End::Refused(t!("Khóa ghép máy không đúng.").into()))?;
        request.headers_mut().insert("Authorization", auth);
        let roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.into() };
        #[expect(deprecated, reason = "ring thiếu phần chống máy tính lượng tử, nhưng nội dung đã được mã hóa riêng rồi")]
        let provider = rustls::crypto::ring::default_provider();
        let tls = rustls::ClientConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()
            .map_err(|e| End::Refused(t!("Không mở được kết nối bảo mật: {e}", e)))?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let connector = Connector::Rustls(Arc::new(tls));
        Ok(connect_async_tls_with_config(request, None, true, Some(connector)).await?.0)
    }

    fn show(&mut self, state: SyncState) {
        let same = match (&self.memory.shown, &state) {
            // Giờ đồng bộ đổi liên tục; báo mỗi giây một lần là đủ.
            (Some(SyncState::Synced(a)), SyncState::Synced(b)) => b - a < 1_000,
            (shown, state) => shown.as_ref() == Some(state),
        };
        if !same {
            self.memory.shown = Some(state.clone());
            self.local.news(News::State(state));
        }
    }
}

/// Tên và icon của máy, gửi đi dưới dạng mã hóa.
#[derive(Serialize, Deserialize)]
struct Me {
    name: String,
    icon: String,
}

struct Push {
    n: u64,
    /// Các dấu sẽ được đánh là đã gửi khi server nhận xong. Trống khi đang đưa dữ liệu lên phòng mới.
    stamps: Vec<Stamp>,
}

/// Đang đưa mọi thứ của máy lên một phòng chưa có chúng.
#[derive(Default)]
struct Joining {
    /// Những ô phòng đã có sẵn, để khỏi gửi ngược lại.
    seen: HashMap<String, Stamp>,
    cells: Vec<Change>,
    sent: usize,
}

struct Upload {
    id: Id,
    blind: [u8; 32],
    bytes: Vec<u8>,
    part: u16,
}

struct Download {
    id: Id,
    blind: [u8; 32],
    bytes: Vec<u8>,
    part: u16,
}

struct Session<'a> {
    e: &'a mut Engine,
    ws: Socket,
    room: String,
    /// Số thứ tự đã cất trên máy.
    since: i64,
    /// Có ô không đọc được, thường vì máy khác chạy bản app mới hơn. Từ đó không cất số thứ tự nữa, để sau khi
    /// app được cập nhật thì các ô đó được nhận lại.
    held: bool,
    caught_up: bool,
    joining: Option<Joining>,
    push: Option<Push>,
    n: u64,
    media_stale: bool,
    ask: VecDeque<Id>,
    asked: HashMap<String, Id>,
    uploads: VecDeque<Id>,
    wanted: VecDeque<Id>,
    up: Option<Upload>,
    down: Option<Download>,
    /// Ảnh không gửi hoặc không tải được trong lần nối này.
    skip: HashSet<Id>,
    full: bool,
    media_used: u64,
    /// Có máy khác đang mở app.
    others: bool,
    live: Option<Value>,
    live_at: Instant,
    /// Lần cuối nghe thấy bất cứ gì từ server, kể cả trả lời ping.
    heard: Instant,
    /// Lần cuối hỏi hoặc được trả lời.
    talked: Instant,
    /// Quá lúc này mà server vẫn im thì kết nối đã chết.
    probe: Option<Instant>,
}

impl Session<'_> {
    async fn run(mut self) -> Step<Infallible> {
        let Config { seat, name, icon, .. } = &self.e.config;
        let me = self.e.keys.seal_json(Tag::Me { seat }, &Me { name: name.clone(), icon: icon.clone() })?;
        let hello = ToServer::Hello {
            v: wire::VERSION,
            device: seat.clone(),
            me,
            born: self.room.clone(),
            since: self.since,
        };
        self.send(&hello).await?;
        for device in std::mem::take(&mut self.e.memory.removals) {
            self.send(&ToServer::Remove { device }).await?;
        }
        let ping = self.e.pace.ping;
        let mut tick = interval_at(Instant::now() + ping, ping);
        tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                message = self.ws.next() => {
                    self.hear(message).await?;
                    if self.caught_up {
                        for tell in self.e.memory.waiting.drain(..) {
                            let _ = tell.send(());
                        }
                    }
                }
                order = self.e.orders.recv() => match order {
                    Some(Order::Nudge) => {
                        self.media_stale = true;
                        self.advance().await?;
                    }
                    Some(Order::Live(value)) => self.live = Some(value),
                    Some(Order::Remove(device)) => self.send(&ToServer::Remove { device }).await?,
                    // Máy vừa thức dậy thì kết nối cũ thường đã chết: xem ngay thay vì đợi nhịp kế tiếp.
                    Some(Order::Retry) => self.probe().await?,
                    Some(Order::Fresh(tell)) => {
                        self.e.memory.waiting.push(tell);
                        self.probe().await?;
                    }
                    None => std::future::pending().await,
                },
                _ = tick.tick() => self.check().await?,
                () = sleep_until(self.probe.unwrap_or(self.heard)), if self.probe.is_some() => return Err(End::Offline),
                () = sleep_until(self.live_at + LIVE_GAP), if self.live.is_some() => self.send_live().await?,
            }
        }
    }

    async fn hear(&mut self, message: Option<Result<Message, tungstenite::Error>>) -> Step {
        self.heard = Instant::now();
        self.probe = None;
        match message.ok_or(End::Offline)?? {
            Message::Text(text) => {
                self.talked = self.heard;
                // Gói lạ là của bản server mới hơn: bỏ qua, vì phần chính đã được số phiên bản bảo đảm.
                if let Ok(m) = serde_json::from_str(&text) { self.told(m).await } else { Ok(()) }
            }
            Message::Binary(bytes) => {
                self.talked = self.heard;
                match Part::read(&bytes) {
                    Some(part) => self.got_part(part).await,
                    None => Ok(()),
                }
            }
            Message::Close(frame) => Err(match frame.map(|f| u16::from(f.code)) {
                Some(close::REMOVED) => End::Removed,
                Some(close::CROWDED) => End::Refused(t!("Đã đủ 10 máy. Gỡ bớt một máy rồi thử lại nhé.").into()),
                Some(close::VERSION) => {
                    End::Refused(t!("App và máy chủ khác phiên bản. Bạn cập nhật máy chủ (hoặc app) rồi thử lại.").into())
                }
                Some(close::FULL) => End::Refused(t!("Máy chủ đã hết chỗ chứa. Mọi thứ vẫn lưu trên máy này.").into()),
                Some(1011) => End::Busy,
                _ => End::Offline,
            }),
            _ => Ok(()),
        }
    }

    async fn told(&mut self, m: ToDevice) -> Step {
        match m {
            ToDevice::Welcome { born } => {
                if born != self.room {
                    self.room = born;
                    self.since = 0;
                    self.joining = Some(Joining::default());
                    // Phòng khác thì ảnh đã gửi cho phòng cũ không còn nghĩa.
                    self.e.memory.sent.clear();
                    self.e.memory.dropped.clear();
                    self.e.memory.partial = None;
                }
            }
            ToDevice::Cells { cells, seq, more } => return self.received(cells, seq, more).await,
            ToDevice::Ack { n } => {
                if self.push.as_ref().is_some_and(|p| p.n == n) {
                    let push = self.push.take().map(|p| p.stamps).unwrap_or_default();
                    if !push.is_empty() {
                        self.e.local.mark_sent(&push)?;
                    }
                    self.e.backoff.reset();
                    return self.advance().await;
                }
            }
            ToDevice::Live { from, v } => {
                if let Some(value) = self.e.keys.open_json(Tag::Live, &v) {
                    self.e.local.news(News::Live { from, value });
                }
            }
            ToDevice::Room { devices, text, media, cap } => {
                let me = &self.e.config.seat;
                self.others = devices.iter().any(|d| d.on && d.id != *me);
                if media < self.media_used {
                    self.full = false;
                }
                self.media_used = media;
                let devices = devices.into_iter().map(|d| {
                    let who = self.e.keys.open_json(Tag::Me { seat: &d.id }, &d.me);
                    let who = who.unwrap_or(Me { name: t!("Máy khác").into(), icon: "monitor".into() });
                    DeviceInfo { me: d.id == *me, id: d.id, name: who.name, icon: who.icon, seen: Some(d.seen) }
                });
                let used = Used { text, media, media_cap: cap };
                self.e.local.news(News::Room { devices: devices.collect(), used });
            }
            ToDevice::Has { lack } => {
                let lack: HashSet<String> = lack.into_iter().collect();
                for (blind, id) in std::mem::take(&mut self.asked) {
                    if lack.contains(&blind) {
                        self.uploads.push_back(id);
                    } else {
                        self.e.memory.sent.insert(id);
                    }
                }
                return self.advance().await;
            }
            ToDevice::Part { id, part } => {
                if let Some(up) = self.up.as_mut().filter(|up| B64.encode(&up.blind) == id && up.part == part) {
                    up.part += 1;
                    if usize::from(up.part) >= parts(&up.bytes) {
                        // Server vẫn thiếu khúc nào đó: gửi lại từ đầu.
                        up.part = 0;
                    }
                    self.e.memory.partial = Some((up.id.clone(), up.part));
                    return self.send_part().await;
                }
            }
            ToDevice::Stored { id } => {
                if let Some(up) = self.up.take_if(|up| B64.encode(&up.blind) == id) {
                    self.e.memory.partial = None;
                    self.e.memory.sent.insert(up.id);
                } else {
                    // Máy khác vừa gửi xong một ảnh, có thể là ảnh máy này đang đợi.
                    self.skip.clear();
                    self.media_stale = true;
                }
                return self.advance().await;
            }
            ToDevice::Full { id } => {
                if self.up.take_if(|up| B64.encode(&up.blind) == id).is_some() {
                    self.full = true;
                    self.uploads.clear();
                }
                return self.advance().await;
            }
            ToDevice::None { id } => {
                if let Some(down) = self.down.take_if(|d| B64.encode(&d.blind) == id) {
                    self.skip.insert(down.id);
                }
                return self.advance().await;
            }
            ToDevice::Unknown => {}
        }
        Ok(())
    }

    async fn received(&mut self, cells: Vec<Cell>, seq: i64, more: bool) -> Step {
        let mut changes = Vec::with_capacity(cells.len());
        for c in cells {
            match self.e.keys.open_json::<Change>(Tag::Cell { key: &c.k, at: &c.at }, &c.v) {
                Some(change) => changes.push(change),
                None => self.held = true,
            }
            if let Some(j) = &mut self.joining {
                j.seen.insert(c.k, c.at);
            }
        }
        let keep = if self.held { self.since } else { seq };
        if !changes.is_empty() || keep != self.since {
            self.e.local.receive(changes, keep)?;
            self.since = keep;
            self.media_stale = true;
        }
        if more {
            return self.send(&ToServer::Pull { since: seq }).await;
        }
        if !self.caught_up {
            self.caught_up = true;
            if let Some(mut j) = self.joining.take() {
                let all = self.e.local.everything()?.into_iter().flat_map(Stored::changes);
                j.cells = all.filter(|c| j.seen.get(&self.e.keys.cell(c)).is_none_or(|at| *at < c.at)).collect();
                self.joining = Some(j);
            }
        }
        self.advance().await
    }

    /// Làm việc kế tiếp nếu đang rảnh: chữ trước, ảnh sau.
    async fn advance(&mut self) -> Step {
        if !self.caught_up {
            return Ok(());
        }
        if self.push.is_none() {
            self.push_next().await?;
        }
        if self.push.is_none() {
            self.media_next().await?;
        }
        let state = if self.busy() {
            SyncState::Working
        } else if self.full {
            SyncState::Failed(t!("Chữ vẫn đồng bộ, nhưng kho ảnh chung đã đầy. Xóa bớt ảnh để gửi tiếp.").into())
        } else {
            SyncState::Synced(now())
        };
        self.e.show(state);
        Ok(())
    }

    fn busy(&self) -> bool {
        !self.caught_up || self.push.is_some() || self.up.is_some() || self.down.is_some() || !self.asked.is_empty()
    }

    async fn push_next(&mut self) -> Step {
        while let Some(j) = &mut self.joining {
            let rest = &j.cells[j.sent..];
            if rest.is_empty() {
                self.finish_joining()?;
                break;
            }
            let (cells, taken) = self.e.pack(&rest[..rest.len().min(wire::MAX_CELLS)])?;
            j.sent += taken;
            if !cells.is_empty() {
                return self.push(cells, Vec::new()).await;
            }
        }
        loop {
            let outbox = self.e.local.outbox(wire::MAX_CELLS)?;
            if outbox.is_empty() {
                return Ok(());
            }
            let (cells, taken) = self.e.pack(&outbox)?;
            let stamps: Vec<Stamp> = outbox.into_iter().take(taken).map(|c| c.at).collect();
            if !cells.is_empty() {
                return self.push(cells, stamps).await;
            }
            self.e.local.mark_sent(&stamps)?;
        }
    }

    async fn push(&mut self, cells: Vec<Cell>, stamps: Vec<Stamp>) -> Step {
        self.n += 1;
        self.push = Some(Push { n: self.n, stamps });
        self.send(&ToServer::Push { n: self.n, cells }).await
    }

    /// Phòng đã có mọi thứ của máy này. Bỏ khỏi hộp gửi những thay đổi đã nằm trong đó, nhưng giữ lại những gì
    /// người dùng vừa sửa trong lúc đang gửi.
    fn finish_joining(&mut self) -> Step {
        let Some(j) = self.joining.take() else { return Ok(()) };
        let mut covered = j.seen;
        covered.extend(j.cells.iter().map(|c| (self.e.keys.cell(c), c.at.clone())));
        loop {
            let outbox = self.e.local.outbox(1_000)?;
            let done: Vec<Stamp> = outbox
                .iter()
                .filter(|c| covered.get(&self.e.keys.cell(c)).is_some_and(|at| *at >= c.at))
                .map(|c| c.at.clone())
                .collect();
            self.e.local.mark_sent(&done)?;
            if done.is_empty() || done.len() < outbox.len() {
                break;
            }
        }
        Ok(self.e.local.joined(&self.room)?)
    }

    async fn media_next(&mut self) -> Step {
        if std::mem::take(&mut self.media_stale) {
            self.list_media().await?;
        }
        if self.asked.is_empty() && !self.ask.is_empty() {
            let ids = self.ask.drain(..self.ask.len().min(MAX_IDS));
            self.asked = ids.map(|id| (B64.encode(&self.e.keys.media(&id)), id)).collect();
            self.send(&ToServer::Has { ids: self.asked.keys().cloned().collect() }).await?;
        }
        while self.up.is_none() && !self.full {
            let Some(id) = self.uploads.pop_front() else { break };
            // Một file không đọc được thì để lần nối sau thử lại, không chặn các file khác.
            match self.e.local.media_get(&id) {
                Ok(Some(bytes)) if bytes.len() as u64 <= MAX_MEDIA && !bytes.is_empty() => {
                    let part = match &self.e.memory.partial {
                        Some((half, part)) if *half == id => *part,
                        _ => 0,
                    };
                    self.up = Some(Upload { blind: self.e.keys.media(&id), id, bytes, part });
                    self.send_part().await?;
                }
                Ok(_) => {
                    self.e.memory.sent.insert(id);
                }
                Err(_) => {
                    self.skip.insert(id);
                }
            }
        }
        if self.down.is_none()
            && let Some(id) = self.wanted.pop_front()
        {
            self.down = Some(Download { blind: self.e.keys.media(&id), id, bytes: Vec::new(), part: 0 });
            self.get_part().await?;
        }
        Ok(())
    }

    /// So danh sách ảnh của máy với những gì đã biết về server.
    async fn list_media(&mut self) -> Step {
        let list = self.e.local.media()?;
        let memory = &mut self.e.memory;
        let gone: Vec<Id> = list.gone.into_iter().filter(|id| memory.dropped.insert(id.clone())).collect();
        for id in &gone {
            memory.sent.remove(id);
        }
        let busy_up: HashSet<&Id> =
            self.uploads.iter().chain(self.asked.values()).chain(self.up.iter().map(|u| &u.id)).collect();
        let busy_down = self.down.as_ref().map(|d| d.id.clone());
        let (mut ask, mut wanted) = (VecDeque::new(), VecDeque::new());
        for id in list.keep {
            memory.dropped.remove(&id);
            if self.skip.contains(&id) {
                continue;
            }
            if memory.here.contains(&id) || self.e.local.media_has(&id) {
                if !memory.sent.contains(&id) && !busy_up.contains(&id) && !self.full {
                    ask.push_back(id.clone());
                }
                memory.here.insert(id);
            } else if busy_down.as_ref() != Some(&id) {
                wanted.push_back(id);
            }
        }
        (self.ask, self.wanted) = (ask, wanted);
        for ids in gone.chunks(MAX_IDS) {
            let ids = ids.iter().map(|id| B64.encode(&self.e.keys.media(id))).collect();
            self.send(&ToServer::Del { ids }).await?;
        }
        Ok(())
    }

    async fn send_part(&mut self) -> Step {
        let Some(up) = &self.up else { return Ok(()) };
        let parts = parts(&up.bytes);
        let start = usize::from(up.part) * PART;
        let plain = &up.bytes[start..up.bytes.len().min(start + PART)];
        // Cỡ file bị chặn ở MAX_MEDIA nên các phép đổi kiểu bên dưới không tràn.
        let tag = Tag::Part { id: &up.blind, part: up.part, parts: parts as u16 };
        let part = Part {
            id: up.blind,
            part: up.part,
            parts: parts as u16,
            total: (up.bytes.len() + parts * EXTRA) as u32,
            body: self.e.keys.seal(tag, plain)?,
        };
        self.write(Message::binary(part.write())).await
    }

    async fn get_part(&mut self) -> Step {
        let Some(down) = &self.down else { return Ok(()) };
        self.send(&ToServer::Get { id: B64.encode(&down.blind), part: down.part }).await
    }

    async fn got_part(&mut self, p: Part) -> Step {
        let Some(mut down) = self.down.take_if(|d| d.blind == p.id && d.part == p.part) else { return Ok(()) };
        let tag = Tag::Part { id: &p.id, part: p.part, parts: p.parts };
        match self.e.keys.open(tag, &p.body) {
            Some(plain) if (down.bytes.len() + plain.len()) as u64 <= MAX_MEDIA => down.bytes.extend(plain),
            _ => {
                self.skip.insert(down.id);
                return self.advance().await;
            }
        }
        down.part += 1;
        if down.part < p.parts {
            self.down = Some(down);
            return self.get_part().await;
        }
        self.e.local.media_put(&down.id, down.bytes)?;
        self.e.memory.here.insert(down.id.clone());
        self.e.memory.sent.insert(down.id.clone());
        self.e.local.news(News::Media(down.id));
        self.advance().await
    }

    async fn send_live(&mut self) -> Step {
        let Some(value) = self.live.take() else { return Ok(()) };
        self.live_at = Instant::now();
        // Không có ai xem thì không gửi, để phòng được ngủ và đỡ tốn mức miễn phí.
        if !self.others || !self.caught_up {
            return Ok(());
        }
        let v = self.e.keys.seal_json(Tag::Live, &value)?;
        if v.len() > wire::MAX_LIVE {
            return Ok(());
        }
        self.send(&ToServer::Live { v }).await
    }

    async fn check(&mut self) -> Step {
        let pace = &self.e.pace;
        // Đang gửi một khúc ảnh qua mạng chậm thì trả lời ping cũng phải xếp hàng, nên cho hạn dài hơn.
        let dead = if self.busy() { self.talked.elapsed() > pace.stuck } else { self.heard.elapsed() > pace.silent };
        if dead {
            return Err(End::Offline);
        }
        self.write(Message::Ping(Default::default())).await
    }

    /// Như [`Self::check`], nhưng không đợi được lâu. Đang gửi dở thì trả lời phải xếp hàng, nên khi đó để nhịp thường lo.
    async fn probe(&mut self) -> Step {
        self.check().await?;
        if !self.busy() {
            self.probe = self.probe.or(Some(Instant::now() + self.e.pace.probe));
        }
        Ok(())
    }

    async fn send(&mut self, m: &ToServer) -> Step {
        let text = serde_json::to_string(m).map_err(|e| End::Refused(t!("Không đóng gói được dữ liệu: {e}", e)))?;
        self.write(Message::text(text)).await
    }

    async fn write(&mut self, m: Message) -> Step {
        let ask = !m.is_ping();
        timeout(self.e.pace.stuck, self.ws.send(m)).await.map_err(|_| End::Offline)??;
        if ask {
            self.talked = Instant::now();
        }
        Ok(())
    }
}

impl Engine {
    /// Mã hóa một loạt thay đổi, bỏ những cái đã có thay đổi mới hơn cho cùng ô. Trả về số thay đổi đã xét, vì
    /// một gói đầy thì phải để phần còn lại cho gói sau.
    fn pack(&self, changes: &[Change]) -> Step<(Vec<Cell>, usize)> {
        let mut latest: HashMap<(Kind, &str, &str), &Stamp> = HashMap::new();
        for c in changes {
            let at = latest.entry((c.kind, &c.id, &c.field)).or_insert(&c.at);
            *at = (*at).max(&c.at);
        }
        let mut cells = Vec::new();
        let mut size = 0;
        for (i, c) in changes.iter().enumerate() {
            if latest[&(c.kind, c.id.as_str(), c.field.as_str())] != &c.at {
                continue;
            }
            let k = self.keys.cell(c);
            let tag = Tag::Cell { key: &k, at: &c.at };
            let mut v = self.keys.seal_json(tag, c)?;
            if v.len() > wire::MAX_CELL {
                // Giá trị cũ chỉ để xem lịch sử, nên bỏ nó trước.
                v = self.keys.seal_json(tag, &Change { prev: Value::Null, ..c.clone() })?;
            }
            if v.len() > wire::MAX_CELL {
                self.local.news(News::TooLong { kind: c.kind, id: c.id.clone(), field: c.field.clone() });
                continue;
            }
            size += v.len();
            cells.push(Cell { k, at: c.at.clone(), v });
            if size >= wire::MAX_PUSH {
                return Ok((cells, i + 1));
            }
        }
        Ok((cells, changes.len()))
    }
}

fn parts(bytes: &[u8]) -> usize {
    bytes.len().div_ceil(PART)
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}
