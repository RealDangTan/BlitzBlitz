//! Phần nền giả, để mở giao diện trong trình duyệt thường. Cùng một `Ledger` như app thật, cất trong localStorage.

use blitz_core::t;
use blitz_core::act::{self, Later, Reply};
use blitz_core::id::Ctx;
use blitz_core::ledger::{Change, Ledger, Stored, Write};
use blitz_core::model::Media;
use blitz_core::wire::{Done, Event, Local, Oops, Snapshot};
use blitz_core::{Clock, Id, Lang, lang};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::BTreeMap;

#[cfg(feature = "demo")]
pub mod disk;
#[cfg(feature = "demo")]
pub mod shell;

const KEY: &str = "blitz";

struct Fake {
    ledger: Ledger,
    ctx: Ctx,
    local: Local,
    paths: BTreeMap<Id, String>,
    batches: BTreeMap<Id, Vec<Change>>,
    media: BTreeMap<Id, String>,
    rev: u64,
    /// Trang mẫu không cất gì, để lần nào mở cũng như nhau.
    keep: bool,
    /// Trang mẫu mà đồng hồ vẫn chạy, xem `shell::run`.
    live: bool,
}

/// Một chỗ đang nghe tin của phần nền.
type Ear = Box<dyn Fn(Event)>;

thread_local! {
    static FAKE: RefCell<Option<Fake>> = const { RefCell::new(None) };
    static EARS: RefCell<Vec<Ear>> = const { RefCell::new(Vec::new()) };
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn search() -> String {
    web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default()
}

pub fn clock() -> Clock {
    let date = js_sys::Date::new_0();
    Clock::new(date.get_time() as i64, -date.get_timezone_offset() as i32)
}

fn with<T>(f: impl FnOnce(&mut Fake) -> T) -> T {
    FAKE.with_borrow_mut(|slot| {
        f(slot.get_or_insert_with(|| {
            let mut ledger = Ledger::new("web");
            let saved = storage().and_then(|s| s.get_item(KEY).ok()?).and_then(|s| serde_json::from_str::<Vec<Stored>>(&s).ok());
            ledger.load(saved.unwrap_or_default());
            Fake {
                ledger,
                ctx: Ctx::new(clock(), (js_sys::Math::random() * u64::MAX as f64) as u64),
                // Trình duyệt không cất Local, nhưng `look.js` nhớ ngôn ngữ và lúc này nó đã được đặt.
                local: Local { first_lang: if lang::english() { Lang::En } else { Lang::Vi }, ..Local::default() },
                paths: BTreeMap::new(),
                batches: BTreeMap::new(),
                media: BTreeMap::new(),
                rev: 0,
                keep: true,
                live: false,
            }
        }))
    })
}

/// Bắt đầu từ một bộ dữ liệu cho sẵn, ở một thời điểm cho sẵn.
pub fn seed(clock: Clock, stored: Vec<Stored>, local: Local, paths: BTreeMap<Id, String>) {
    let mut ledger = Ledger::new("web");
    ledger.load(stored);
    FAKE.set(Some(Fake {
        ledger,
        ctx: Ctx::new(clock, 7),
        local,
        paths,
        batches: BTreeMap::new(),
        media: BTreeMap::new(),
        rev: 0,
        keep: false,
        live: false,
    }));
}

pub fn listen(f: Box<dyn Fn(Event)>) {
    EARS.with_borrow_mut(|e| e.push(f));
}

/// Giả một tin từ phần nền.
pub fn say(event: Event) {
    EARS.with_borrow(|ears| ears.iter().for_each(|f| f(event.clone())));
}

fn field<T: serde::de::DeserializeOwned>(args: &Value, key: &str) -> Result<T, Oops> {
    serde_json::from_value(args[key].clone()).map_err(|e| Oops(format!("{key}: {e}")))
}

fn json_of(v: impl serde::Serialize) -> Result<Value, Oops> {
    serde_json::to_value(v).map_err(|e| Oops(e.to_string()))
}

/// Bài thử nghe `blitz-call` để biết giao diện vừa nhờ phần nền làm gì.
#[cfg(feature = "demo")]
fn tell_test(command: &str, args: &Value) {
    let init = web_sys::CustomEventInit::new();
    init.set_detail(&json!([command, args]).to_string().into());
    if let (Some(win), Ok(e)) = (web_sys::window(), web_sys::CustomEvent::new_with_event_init_dict("blitz-call", &init)) {
        let _ = win.dispatch_event(&e);
    }
}

pub async fn call(command: &str, args: Value) -> Result<Value, Oops> {
    #[cfg(feature = "demo")]
    tell_test(command, &args);
    with(|f| {
        if f.keep || f.live {
            let hour = f.ledger.data().prefs().day_start;
            f.ctx.clock = clock().starting_at(hour);
        }
        #[cfg(feature = "demo")]
        if let Some(out) = shell::call(f, command, &args).or_else(|| disk::call(f, command, &args)) {
            return out;
        }
        let out = match command {
            "open" => json_of(Snapshot {
                device: "web".into(),
                stored: f.ledger.all_stored().collect(),
                local: f.local.clone(),
                paths: f.paths.clone().into_iter().collect(),
                rev: f.rev,
                note: None,
            }),
            "act" => {
                let (commit, reply) = act::run(&mut f.ledger, &mut f.ctx, field(&args, "action")?)?;
                f.batches.insert(commit.batch.clone(), commit.changes);
                f.rev += 1;
                json_of(Done { rev: f.rev, touched: commit.touched, reply })
            }
            "undo" => {
                let batch: Id = field(&args, "batch")?;
                let changes = f.batches.remove(&batch).unwrap_or_default();
                let touched = act::undo(&mut f.ledger, &mut f.ctx, &changes).touched;
                f.rev += 1;
                json_of(Done { rev: f.rev, touched, reply: Reply::default() })
            }
            "set_local" => {
                f.local = field(&args, "local")?;
                Ok(json!([]))
            }
            "habit_later" => {
                let to: Later = field(&args, "to")?;
                json_of(to.at(&f.ledger.data().prefs(), &f.ctx.clock))
            }
            "quick" => {
                let text: String = field(&args, "text")?;
                json_of(act::Draft { title: text.trim().into(), ..act::Draft::default() })
            }
            // Trình duyệt không biết người dùng có đang chạm máy không, cũng không thấy app nghe nhạc.
            "idle" => Ok(json!(0)),
            "due_close" | "ring_allow" | "power_allow" | "card" | "open_main" | "give_back" | "song" | "dial" | "drag_out" => Ok(Value::Null),
            _ => Err(Oops(t!("Chỗ này chỉ chạy trong app trên máy.").into())),
        }?;
        if f.keep && matches!(command, "act" | "undo") {
            let all: Vec<Stored> = f.ledger.all_stored().collect();
            if let (Some(s), Ok(text)) = (storage(), serde_json::to_string(&all)) {
                let _ = s.set_item(KEY, &text);
            }
        }
        Ok(out)
    })
}

pub async fn bytes(command: &str, name: &str, bytes: &[u8]) -> Result<Value, Oops> {
    #[cfg(feature = "demo")]
    if let Some(out) = (command == "import_piece").then(|| disk::piece(name, bytes)).flatten() {
        return out;
    }
    match command {
        "media_add" => with(|f| {
            let id = f.ctx.id();
            let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
            let url = web_sys::Blob::new_with_u8_array_sequence(&parts)
                .and_then(|b| web_sys::Url::create_object_url_with_blob(&b))
                .map_err(|_| Oops(t!("Không đọc được {name}", name)))?;
            f.media.insert(id.clone(), url);
            let media = Media { id: id.clone(), name: name.into(), bytes: bytes.len() as u64, ..Media::default() };
            let batch = f.ctx.id();
            f.ledger.commit(f.ctx.clock.now, batch, vec![Write::put(media)]);
            Ok(json!(id))
        }),
        _ => Err(Oops(t!("Chỗ này chỉ chạy trong app trên máy.").into())),
    }
}

pub fn url(path: &str) -> String {
    #[cfg(feature = "demo")]
    if let Some(url) = with(|f| disk::url(f, path)) {
        return url;
    }
    with(|f| path.strip_prefix("media/").and_then(|id| f.media.get(id).cloned()).unwrap_or_default())
}
