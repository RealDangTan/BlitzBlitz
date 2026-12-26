//! Máy thật nói chuyện với một server giả biết hỏng theo ý muốn.

#[path = "../tests/common/mod.rs"]
mod common;

use crate::client::{Client, Handle, Pace};
use crate::pair::Config;
use crate::seal::{Keys, Tag};
use crate::wire::{Cell, Part, Seat, ToDevice, ToServer};
use crate::{MAX_MEDIA, News, Used};
use blitz_core::Priority;
use blitz_core::ledger::Write;
use blitz_core::model::Media;
use blitz_core::wire::SyncState;
use common::{Machine, wait};
use data_encoding::BASE64URL_NOPAD;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot};
use tokio_tungstenite::accept_hdr_async;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::protocol::CloseFrame;

/// Một phòng trong bộ nhớ và những chỗ hỏng đang bật.
#[derive(Default)]
struct Room {
    born: String,
    seq: i64,
    cells: BTreeMap<String, (i64, Cell)>,
    seats: BTreeMap<u32, (String, mpsc::UnboundedSender<Message>)>,
    /// Mọi gói chữ đã nhận.
    heard: Vec<String>,
    visits: u32,
    /// Trả mã HTTP này thay vì mở kết nối.
    refuse: Option<u16>,
    /// Lưu xong thì cắt kết nối thay vì báo đã nhận.
    lose_acks: u32,
    /// Vẫn giữ kết nối nhưng không trả lời gì nữa.
    mute: bool,
    /// Đóng ngay sau lời chào bằng mã này.
    close: Option<u16>,
    /// Số thứ tự các khúc ảnh đã nhận.
    parts: Vec<u16>,
    /// Cắt kết nối một lần khi nhận khúc này.
    cut_at: Option<u16>,
    no_space: bool,
}

struct Fake {
    port: u16,
    room: Arc<Mutex<Room>>,
    _stop: oneshot::Sender<()>,
}

impl Fake {
    fn start() -> Fake {
        let room = Arc::new(Mutex::new(Room { born: "phong1".into(), ..Room::default() }));
        let (stop, stopped) = oneshot::channel::<()>();
        let (tell, port) = std::sync::mpsc::channel();
        let shared = room.clone();
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            runtime.block_on(async {
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                tell.send(listener.local_addr().unwrap().port()).unwrap();
                let serve = async {
                    loop {
                        let (tcp, _) = listener.accept().await.unwrap();
                        tokio::spawn(serve(tcp, shared.clone()));
                    }
                };
                tokio::select! { () = serve => {}, _ = stopped => {} }
            });
        });
        Fake { port: port.recv().unwrap(), room, _stop: stop }
    }

    fn look(&self) -> MutexGuard<'_, Room> {
        self.room.lock().unwrap()
    }

    fn config(&self) -> Config {
        Config::first(&format!("127.0.0.1:{}", self.port), "PC", "monitor").unwrap()
    }

    fn join(&self, config: &Config) -> Config {
        Config::join(&config.pair_text(), "Điện thoại", "smartphone").unwrap()
    }

    /// Đặt thẳng một ô vào phòng, như thể máy khác vừa gửi.
    fn plant(&self, k: &str, at: &str, v: &str) {
        let mut room = self.look();
        room.lay(vec![Cell { k: k.into(), at: at.into(), v: v.into() }]);
    }
}

impl Room {
    fn lay(&mut self, cells: Vec<Cell>) -> Vec<Cell> {
        let mut won = Vec::new();
        for c in cells {
            if self.cells.get(&c.k).is_none_or(|(_, have)| have.at < c.at) {
                self.seq += 1;
                self.cells.insert(c.k.clone(), (self.seq, c.clone()));
                won.push(c);
            }
        }
        won
    }

    fn pushes(&self) -> usize {
        self.heard.iter().filter(|t| t.contains(r#""t":"push""#)).count()
    }

    fn answer(&mut self, me: u32, m: ToServer) -> Vec<ToDevice> {
        match m {
            ToServer::Hello { device, born, since, .. } => {
                self.seats.get_mut(&me).unwrap().0 = device;
                let since = if born == self.born { since } else { 0 };
                let mut found: Vec<_> = self.cells.values().filter(|(seq, _)| *seq > since).cloned().collect();
                found.sort_by_key(|(seq, _)| *seq);
                let cells = found.into_iter().map(|(_, c)| c).collect();
                let devices = self.seats.values().map(|(id, _)| Seat { id: id.clone(), me: String::new(), seen: 1, on: true });
                vec![
                    ToDevice::Welcome { born: self.born.clone() },
                    ToDevice::Cells { cells, seq: self.seq, more: false },
                    ToDevice::Room { devices: devices.collect(), text: 1, media: 2, cap: 3 },
                ]
            }
            ToServer::Push { n, cells } => {
                let won = self.lay(cells);
                let text = json(&ToDevice::Cells { cells: won, seq: self.seq, more: false });
                for (id, (_, out)) in &self.seats {
                    if *id != me {
                        let _ = out.send(text.clone());
                    }
                }
                vec![ToDevice::Ack { n }]
            }
            ToServer::Has { ids } => vec![ToDevice::Has { lack: ids }],
            _ => vec![],
        }
    }
}

impl Room {
    /// `None` là cắt kết nối.
    fn take(&mut self, p: Part) -> Option<ToDevice> {
        self.parts.push(p.part);
        if self.cut_at.take_if(|n| *n == p.part).is_some() {
            return None;
        }
        let id = BASE64URL_NOPAD.encode(&p.id);
        Some(match p.part + 1 == p.parts {
            _ if self.no_space => ToDevice::Full { id },
            true => ToDevice::Stored { id },
            false => ToDevice::Part { id, part: p.part },
        })
    }
}

fn json(m: &ToDevice) -> Message {
    Message::text(serde_json::to_string(m).unwrap())
}

async fn serve(tcp: TcpStream, room: Arc<Mutex<Room>>) {
    let refuse = {
        let mut r = room.lock().unwrap();
        r.visits += 1;
        r.refuse
    };
    let check = |request: &Request, response: Response| match refuse {
        Some(code) => {
            let mut e = ErrorResponse::new(None);
            *e.status_mut() = code.try_into().unwrap();
            Err(e)
        }
        None => {
            let auth = request.headers()["Authorization"].to_str().unwrap();
            assert!(auth.starts_with("Bearer ") && !request.uri().path().contains(&auth[7..]));
            Ok(response)
        }
    };
    let Ok(mut ws) = accept_hdr_async(tcp, check).await else { return };
    let (out, mut inbox) = mpsc::unbounded_channel();
    let me = {
        let mut r = room.lock().unwrap();
        let me = r.visits;
        r.seats.insert(me, (String::new(), out));
        me
    };
    loop {
        tokio::select! {
            m = inbox.recv() => { let _ = ws.send(m.unwrap()).await; }
            m = ws.next() => {
                let Some(Ok(m)) = m else { break };
                while room.lock().unwrap().mute {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                if let Message::Binary(bytes) = &m {
                    let reply = room.lock().unwrap().take(Part::read(bytes).unwrap());
                    let Some(reply) = reply else { break };
                    let _ = ws.send(json(&reply)).await;
                    continue;
                }
                let Message::Text(text) = m else { continue };
                let (replies, close) = {
                    let mut r = room.lock().unwrap();
                    r.heard.push(text.to_string());
                    let m: ToServer = serde_json::from_str(&text).unwrap();
                    let lost = matches!(m, ToServer::Push { .. }) && r.lose_acks > 0;
                    let replies = r.answer(me, m);
                    if lost {
                        r.lose_acks -= 1;
                        break;
                    }
                    (replies, r.close)
                };
                if let Some(code) = close {
                    let _ = ws.close(Some(CloseFrame { code: code.into(), reason: "".into() })).await;
                    break;
                }
                for m in replies {
                    let _ = ws.send(json(&m)).await;
                }
            }
        }
    }
    room.lock().unwrap().seats.remove(&me);
}

fn fast() -> Pace {
    let ms = Duration::from_millis;
    Pace {
        first_wait: ms(20),
        longest_wait: ms(100),
        soonest: ms(20),
        ping: ms(50),
        silent: ms(300),
        probe: ms(80),
        stuck: ms(300),
        steady: ms(1_000),
    }
}

fn start(config: &Config, m: &Machine) -> Handle {
    Client::start_at(fast(), config.clone(), m.clone())
}

#[test]
fn a_change_whose_ack_was_lost_is_sent_again_and_not_doubled() {
    let fake = Fake::start();
    fake.look().lose_acks = 2;
    let pc = Machine::new("pc");
    let _run = start(&fake.config(), &pc);
    wait("nối lần đầu", || pc.settled());
    fake.look().lose_acks = 2;
    pc.add("t", "Gọi mẹ");
    _run.nudge();
    wait("gửi xong", || pc.settled());
    let room = fake.look();
    assert_eq!(room.cells.len(), 2, "tên và ngày tạo, mỗi ô một lần");
    assert_eq!((room.seq, room.pushes()), (2, 3));
}

#[test]
fn out_of_quota_looks_like_being_offline_and_loses_nothing() {
    let fake = Fake::start();
    fake.look().refuse = Some(429);
    let pc = Machine::new("pc");
    pc.add("t", "Gọi mẹ");
    let run = start(&fake.config(), &pc);
    wait("báo mất mạng", || pc.state() == Some(SyncState::Offline));
    let visits = fake.look().visits;
    pc.edit("t", |t| t.priority = Priority::High);
    run.nudge();
    wait("vẫn thử lại", || fake.look().visits > visits + 2);
    assert_eq!(pc.look().outbox.len(), 3);
    fake.look().refuse = None;
    wait("gửi bù", || pc.settled());
    assert_eq!(fake.look().cells.len(), 3);
}

#[test]
fn a_connection_that_went_silent_is_dropped_and_made_again() {
    let fake = Fake::start();
    let pc = Machine::new("pc");
    let _run = start(&fake.config(), &pc);
    wait("nối", || pc.settled());
    fake.look().mute = true;
    wait("nhận ra đã đứt", || pc.state() == Some(SyncState::Offline));
    fake.look().mute = false;
    wait("nối lại", || pc.settled());
}

#[test]
fn many_edits_of_one_field_while_offline_travel_as_one() {
    let fake = Fake::start();
    let pc = Machine::new("pc");
    let config = fake.config();
    let run = start(&config, &pc);
    wait("nối", || pc.settled());
    run.stop();
    assert_eq!(pc.state(), Some(SyncState::Off));
    pc.add("t", "a");
    for i in 0..50 {
        pc.edit("t", |t| t.title = format!("bản {i}"));
    }
    let phone = Machine::new("phone");
    let _b = start(&fake.join(&config), &phone);
    wait("điện thoại nối", || phone.settled());
    let before = fake.look().seq;
    let _a = start(&config, &pc);
    wait("gửi", || pc.settled());
    wait("nhận", || phone.title("t").as_deref() == Some("bản 49"));
    assert_eq!(fake.look().seq - before, 2);
    assert_eq!(pc.data(), phone.data());
}

#[test]
fn a_room_that_was_wiped_gets_everything_again() {
    let fake = Fake::start();
    let pc = Machine::new("pc");
    pc.add("t", "Gọi mẹ");
    let config = fake.config();
    let run = start(&config, &pc);
    wait("gửi", || pc.settled());
    run.stop();
    *fake.look() = Room { born: "phong2".into(), ..Room::default() };
    let _run = start(&config, &pc);
    wait("gửi lại", || pc.look().room == "phong2");
    assert_eq!(fake.look().cells.len(), 2);
}

#[test]
fn joining_keeps_edits_made_meanwhile_and_does_not_send_back_what_it_got() {
    let fake = Fake::start();
    let config = fake.config();
    let pc = Machine::new("pc");
    for i in 0..1_000 {
        pc.add(&format!("t{i}"), "việc");
    }
    let run = start(&config, &pc);
    wait("đang gửi", || fake.look().pushes() > 0);
    pc.edit("t0", |t| t.title = "sửa trong lúc ghép".into());
    run.nudge();
    wait("gửi xong", || pc.settled());

    let phone = Machine::new("phone");
    phone.add("p", "việc có sẵn trên điện thoại");
    let before = fake.look().heard.len();
    let _b = start(&fake.join(&config), &phone);
    wait("điện thoại xong", || phone.settled());
    assert_eq!(phone.title("t0").as_deref(), Some("sửa trong lúc ghép"));
    wait("máy kia nhận", || pc.title("p").is_some());
    assert_eq!(pc.data(), phone.data());
    let sent: usize = fake.look().heard[before..].iter().map(String::len).sum();
    assert!(sent < 3_000, "gửi ngược lại {sent} chữ");
}

#[test]
fn a_cell_from_a_newer_app_is_left_for_later_without_blocking_the_rest() {
    let fake = Fake::start();
    let config = fake.config();
    let keys = Keys::new(&config.secret);
    let at = |n: i64| format!("{n:013}-00000-xx");
    let seal = |k: &str, at: &str, body: serde_json::Value| keys.seal_json(Tag::Cell { key: k, at }, &body).unwrap();
    let body = |kind: &str, field: &str, at: &str, value: serde_json::Value| {
        json!({"at": at, "kind": kind, "id": "t", "field": field, "value": value})
    };
    fake.plant("a", &at(1), &seal("a", &at(1), body("task", "created", &at(1), json!(1))));
    fake.plant("b", &at(2), &seal("b", &at(2), body("giac_mo", "title", &at(2), json!("?"))));
    fake.plant("c", &at(3), &seal("c", &at(3), body("task", "title", &at(3), json!("đọc được"))));
    let pc = Machine::new("pc");
    let _run = start(&config, &pc);
    wait("nhận", || pc.settled());
    assert_eq!(pc.title("t").as_deref(), Some("đọc được"));
    assert_eq!(pc.look().seq, 0, "phải nhận lại ô lạ sau khi app được cập nhật");
}

#[test]
fn a_value_too_long_to_send_stays_here_and_the_rest_goes_on() {
    let fake = Fake::start();
    let pc = Machine::new("pc");
    let run = start(&fake.config(), &pc);
    wait("nối", || pc.settled());
    pc.add("dai", &"x".repeat(1_300_000));
    pc.add("t", "Gọi mẹ");
    run.nudge();
    wait("gửi phần còn lại", || pc.settled());
    assert_eq!(fake.look().cells.len(), 3);
    let field = pc.look().news.iter().find_map(|n| if let News::TooLong { id, field, .. } = n { Some((id.clone(), field.clone())) } else { None });
    assert_eq!(field, Some(("dai".into(), "title".into())));
}

#[test]
fn the_server_never_sees_names_or_text() {
    let fake = Fake::start();
    let pc = Machine::new("pc");
    pc.add("viecbimat", "Gọi mẹ");
    // Chữ phải dài: chuỗi mã hóa đủ dài thì "PC" tự hiện ra trong đó.
    let config = Config { name: "maytinhbimat".into(), icon: "bieutuongbimat".into(), ..fake.config() };
    let _run = start(&config, &pc);
    wait("gửi", || pc.settled());
    let heard = fake.look().heard.join("\n");
    assert!(heard.len() > 200, "chưa nghe được gì thì chưa chứng minh được gì");
    for word in ["viecbimat", "title", "Gọi mẹ", "maytinhbimat", "bieutuongbimat"] {
        assert!(!heard.contains(word), "lộ chữ {word}");
    }
}

#[test]
fn a_removed_device_stops_for_good() {
    let fake = Fake::start();
    fake.look().close = Some(4403);
    let pc = Machine::new("pc");
    let run = start(&fake.config(), &pc);
    wait("biết mình bị gỡ", || pc.look().news.contains(&News::Removed));
    wait("dừng", || pc.state() == Some(SyncState::Off));
    run.nudge();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(fake.look().visits, 1);
}

#[test]
fn a_refusal_is_told_in_words_and_retried_only_on_schedule() {
    let fake = Fake::start();
    fake.look().close = Some(4409);
    let pc = Machine::new("pc");
    let slow = Pace { first_wait: Duration::from_secs(60), longest_wait: Duration::from_secs(60), ..fast() };
    let run = Client::start_at(slow, fake.config(), pc.clone());
    wait("báo đủ máy", || matches!(pc.state(), Some(SyncState::Failed(why)) if why.contains("10 máy")));
    run.nudge();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(fake.look().visits, 1);
    fake.look().close = None;
    run.retry();
    wait("người dùng bấm thử lại", || pc.settled());
}

#[test]
fn asking_for_fresh_data_answers_after_a_reconnect_and_gives_up_when_offline() {
    let fake = Fake::start();
    let pc = Machine::new("pc");
    let calm = Pace { ping: Duration::from_secs(60), silent: Duration::from_secs(60), steady: Duration::ZERO, ..fast() };
    let run = Client::start_at(calm, fake.config(), pc.clone());
    wait("nối", || pc.settled());
    let long = Duration::from_secs(5);
    assert!(run.fresh().recv_timeout(long).is_ok());
    // Kết nối còn đó mà server im: nối lại ngay chứ không đợi hết hạn im lặng.
    let visits = fake.look().visits;
    fake.look().mute = true;
    let asked = run.fresh();
    std::thread::sleep(Duration::from_millis(400));
    fake.look().mute = false;
    assert!(asked.recv_timeout(long).is_ok());
    assert!(fake.look().visits > visits);

    let config = fake.config();
    drop(fake);
    let alone = Client::start_at(Pace { steady: Duration::from_secs(60), ..fast() }, config, Machine::new("phone"));
    let begun = Instant::now();
    assert!(alone.fresh().recv_timeout(long).is_err());
    assert!(begun.elapsed() < long);
}

#[test]
fn dragging_is_shown_to_others_only_when_someone_is_there() {
    let fake = Fake::start();
    let config = fake.config();
    let (pc, phone) = (Machine::new("pc"), Machine::new("phone"));
    let a = start(&config, &pc);
    wait("nối", || pc.settled());
    a.live(json!({"x": 1}));
    std::thread::sleep(Duration::from_millis(150));
    assert!(!fake.look().heard.iter().any(|t| t.contains("live")));

    let b = start(&fake.join(&config), &phone);
    wait("điện thoại nối", || phone.look().news.iter().any(|n| matches!(n, News::Room { .. })));
    let used = phone.look().news.iter().find_map(|n| if let News::Room { used, .. } = n { Some(*used) } else { None });
    assert_eq!(used, Some(Used { text: 1, media: 2, media_cap: 3 }));
    let start = Instant::now();
    for x in 0..1_000 {
        b.live(json!({"x": x}));
    }
    wait("gửi vị trí", || fake.look().heard.iter().any(|t| t.contains("live")));
    std::thread::sleep(Duration::from_millis(200));
    let sent = fake.look().heard.iter().filter(|t| t.contains("live")).count() as u128;
    assert!(sent <= 1 + start.elapsed().as_millis() / 80, "{sent} gói");
}

fn add_file(m: &Machine, id: &str, size: usize) {
    m.look().files.insert(id.into(), vec![7; size]);
    m.write(vec![Write::put(Media { id: id.into(), created: Some(1), ..Media::default() })]);
}

#[test]
fn an_upload_cut_halfway_goes_on_from_where_it_stopped() {
    let fake = Fake::start();
    fake.look().cut_at = Some(2);
    let pc = Machine::new("pc");
    add_file(&pc, "anh", 2_000_000);
    let _run = start(&fake.config(), &pc);
    wait("gửi xong", || pc.settled() && fake.look().parts.len() >= 5);
    assert_eq!(fake.look().parts, [0, 1, 2, 2, 3]);
}

#[test]
fn when_there_is_no_space_for_pictures_text_still_travels() {
    let fake = Fake::start();
    fake.look().no_space = true;
    let pc = Machine::new("pc");
    add_file(&pc, "anh", 10);
    let run = start(&fake.config(), &pc);
    let told = || matches!(pc.state(), Some(SyncState::Failed(why)) if why.contains("đã đầy"));
    wait("báo kho đầy", told);
    pc.add("t", "Gọi mẹ");
    run.nudge();
    wait("chữ vẫn đi", || pc.look().outbox.is_empty() && told());
    assert_eq!(fake.look().parts, [0], "không gửi lại mãi khi đã đầy");
}

#[test]
fn a_file_over_the_limit_is_never_sent() {
    let fake = Fake::start();
    let pc = Machine::new("pc");
    add_file(&pc, "phim", MAX_MEDIA as usize + 1);
    add_file(&pc, "vua", MAX_MEDIA as usize);
    let _run = start(&fake.config(), &pc);
    wait("gửi file vừa", || pc.settled() && !fake.look().parts.is_empty());
    assert_eq!(fake.look().parts, (0..16).collect::<Vec<_>>());
}
