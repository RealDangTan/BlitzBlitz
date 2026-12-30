//! AI, giọng nói và các hệ thống ngoài. AI chạy bằng công cụ có sẵn trên máy, hoặc bằng máy chủ API khi người dùng tự chọn.
//! Mọi thứ ở đây chỉ đề nghị; giao diện mới gửi lệnh ghi.
//!
//! Điện thoại chỉ có đường API (xem `Home::local_of`), và nghe cũng qua API.

use blitz_core::t;
use crate::commands::{Me, away, raw};
#[cfg(desktop)]
use crate::door;
use crate::{Places, Shell, lock, vault};
use blitz_ai::voice::{Pack, State};
use blitz_ai::{Api, Around, Stop, Tool};
use blitz_core::act::{Action, Draft};
use blitz_core::wire::{
    AiLogin, AiModel, AiState, AiTool, ApiSet, Event, Link, LinkCall, LinkTool, Local, Oops, Plan, Turn, VoicePack, is_near,
    Trace, Tracing, origin, tidy_base,
};
#[cfg(desktop)]
use blitz_core::wire::{Door, DoorFor};
use blitz_core::{Clock, Data, Id};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::ipc::Request;

/// Đợi người dùng đăng nhập trong cửa sổ của công cụ tối đa chừng này.
const LOGIN_WAIT: Duration = Duration::from_secs(300);
/// Số lần gọi AI gần nhất còn giữ cho bảng Tracing. Chỉ nằm trong bộ nhớ, tắt app là hết. Vừa nói vừa chép lời thì một câu
/// đã là vài lần gọi, nên giữ rộng tay.
const TRACES: usize = 100;

pub struct Brain {
    dir: PathBuf,
    pack: Pack,
    asking: Mutex<Stop>,
    /// Nghe có chỗ dừng riêng: nói thêm một việc thì câu Zét đang trả lời trong khung chat vẫn chạy tiếp.
    hearing: Mutex<Stop>,
    loading: Mutex<Option<Stop>>,
    /// Lần mới nhất đứng trước.
    traces: Mutex<VecDeque<Trace>>,
}

impl Brain {
    pub fn new(places: &Places) -> Brain {
        Brain {
            dir: places.cache.join("ai"),
            pack: Pack::new(places.data.join("voice")),
            asking: Mutex::new(Stop::new()),
            hearing: Mutex::new(Stop::new()),
            loading: Mutex::default(),
            traces: Mutex::default(),
        }
    }

    /// Câu hỏi mới thay câu cũ: câu đang chờ thì dừng.
    fn ask(&self) -> Stop {
        renew(&self.asking)
    }
}

/// Dừng việc đang chạy ở chỗ này, và đưa cờ dừng mới cho việc sắp chạy.
fn renew(slot: &Mutex<Stop>) -> Stop {
    let fresh = Stop::new();
    std::mem::replace(&mut *lock(slot), fresh.clone()).stop();
    fresh
}

/// Bản chép của dữ liệu, để AI nghĩ nửa phút mà app vẫn dùng được bình thường.
fn copy(shell: &Shell) -> (Data, Clock, Local) {
    let home = shell.home();
    (home.data().clone(), home.clock(), home.local.clone())
}

/// Tên của khóa trong kho mật khẩu. Khóa đi theo máy chủ, nên đổi địa chỉ thì khóa cũ không bị gửi sang nơi mới.
fn key_of(base: &str) -> Option<String> {
    origin(base).map(|o| format!("api {o}"))
}

fn api(set: &ApiSet) -> Api {
    Api::new(set, key_of(&set.base).and_then(|name| vault::get(&name)))
}

/// Ghi lại số tiền vừa trả. Không ghi được thì bỏ: câu trả lời đáng giá hơn con số.
fn paid(shell: &Shell, api: &Api, heard: f64) {
    if let Err(e) = shell.home().paid(api.spent(), heard) {
        eprintln!("tiền API: {e}");
    }
}

/// Cất những lần gọi vừa xong cho bảng Tracing.
fn note(shell: &Shell, job: &str, calls: Vec<Trace>) {
    let at = crate::home::now().now;
    let mut all = lock(&shell.brain.traces);
    for call in calls {
        all.push_front(Trace { at, job: job.into(), ..call });
    }
    all.truncate(TRACES);
}

/// Đưa AI mà người dùng đã chọn cho `f`. `job` là tên việc được nhờ, cho bảng Tracing.
fn think<T>(shell: &Shell, local: &Local, job: &str, f: impl FnOnce(&dyn blitz_ai::Brain) -> T) -> T {
    match local.ai.tool() {
        Some(tool) => {
            let tool = Tool::new(tool, &shell.brain.dir);
            // Điền các ô của một câu nói thì cần nhanh hơn cần giỏi.
            let tool = if job == "draft" { tool.light() } else { tool };
            let out = f(&tool);
            note(shell, job, tool.traces());
            out
        }
        None => {
            let api = api(&local.api);
            let out = f(&api);
            note(shell, job, api.traces());
            paid(shell, &api, 0.0);
            out
        }
    }
}

#[tauri::command]
pub async fn ai_state(shell: Me<'_>) -> Result<AiState, Oops> {
    let me = shell.inner().clone();
    away(move || {
        let set = me.home().local.api.clone();
        // Điện thoại không cài được hai công cụ này, nên khỏi tìm.
        let status = |tool| if cfg!(desktop) { blitz_ai::status(tool) } else { AiLogin::Missing };
        let codex = std::thread::spawn(move || status(AiTool::Codex));
        let far = std::thread::spawn(move || api(&set).check(&Stop::new()));
        let claude = status(AiTool::Claude);
        let spent = me.home().spent();
        Ok(AiState { codex: codex.join().unwrap_or_default(), claude, api: far.join().unwrap_or_default(), spent })
    })
    .await
}

/// Cất khóa của một máy chủ API rồi thử xem dùng được không. Khóa trống là bỏ khóa.
#[tauri::command]
pub async fn api_key(base: String, key: String) -> Result<AiLogin, Oops> {
    away(move || {
        let base = tidy_base(&base);
        let name = key_of(&base).ok_or_else(|| Oops(t!("Địa chỉ cần bắt đầu bằng https://. Chỉ địa chỉ ngay trên máy này mới dùng http:// được.").into()))?;
        let key = vault::tidy(&key)?;
        vault::set(&name, Some(key).filter(|k| !k.is_empty()))?;
        Ok(api(&ApiSet::at(&base)).check(&Stop::new()))
    })
    .await
}

#[tauri::command]
pub async fn api_models(base: String) -> Result<Vec<AiModel>, Oops> {
    away(move || api(&ApiSet::at(&base)).models(&Stop::new())).await
}

#[tauri::command]
pub async fn ai_login(shell: Me<'_>, kind: AiTool) -> Result<AiLogin, Oops> {
    let stop = shell.brain.ask();
    away(move || {
        blitz_ai::login(kind)?;
        let since = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let now = blitz_ai::status(kind);
            if matches!(now, AiLogin::In | AiLogin::Paid) || stop.is_on() || since.elapsed() > LOGIN_WAIT {
                return Ok(now);
            }
        }
    })
    .await
}

/// `board` là board đang mở lúc gửi, xem [`Around::board`]. `calls` là những công cụ của hệ thống ngoài mà người dùng vừa đồng ý cho dùng.
#[tauri::command]
pub async fn ai_chat(shell: Me<'_>, turns: Vec<Turn>, board: Option<Id>, calls: Vec<LinkCall>) -> Result<Plan, Oops> {
    let me = shell.inner().clone();
    let stop = me.brain.ask();
    away(move || {
        let (data, clock, local) = copy(&me);
        let links: Vec<Link> = local.links.iter().filter(|l| l.on).cloned().collect();
        let use_tool = |call: &LinkCall| {
            let link = links.iter().find(|l| l.id == call.link);
            let link = link.ok_or_else(|| Oops(t!("Hệ thống này đã tắt hoặc đã bị bỏ.").into()))?;
            blitz_ai::mcp::use_tool(link, vault::get(&secret_of(&link.id, &link.at)).as_deref(), call, &stop)
        };
        let read = |link: &str| blitz_ai::page::read(link, &stop);
        let around = Around { board: board.as_deref(), links: &links, agreed: &calls, use_tool: &use_tool, read: &read };
        think(&me, &local, "chat", |brain| blitz_ai::chat(brain, &turns, &data, &clock, &around, &stop))
    })
    .await
}

/// Một câu nói thành các task nháp, nhờ AI đọc. AI không trả lời được thì không có lệnh nào, và giao diện giữ bản của
/// [`spoken`]. Đã nhờ là đọc tới cùng: nói câu mới hay bấm chỗ khác đều không dừng câu đang đọc.
#[tauri::command]
pub async fn ai_draft(shell: Me<'_>, said: String) -> Result<Plan, Oops> {
    let me = shell.inner().clone();
    away(move || {
        let (data, clock, local) = copy(&me);
        let drafts = think(&me, &local, "draft", |brain| blitz_ai::drafts(brain, &said, &data, &clock, &Stop::new()));
        Ok(Plan { actions: drafts.into_iter().flatten().map(Action::Add).collect(), ..Plan::default() })
    })
    .await
}

/// Sắp một file viết về mình theo khung của MYSELF.md. Chỉ trả chữ về, người dùng xem rồi mới đưa vào Main.
#[tauri::command]
pub async fn ai_myself(shell: Me<'_>, text: String) -> Result<String, Oops> {
    let me = shell.inner().clone();
    let stop = me.brain.ask();
    away(move || {
        let local = me.home().local.clone();
        think(&me, &local, "myself", |brain| blitz_ai::myself(brain, &text, &stop))
    })
    .await
}

#[tauri::command]
pub fn ai_stop(shell: Me<'_>) {
    shell.brain.ask();
}

/// Những lần gọi AI gần đây và tiền API đã trả, cho bảng Tracing.
#[tauri::command]
pub fn ai_traces(shell: Me<'_>) -> Tracing {
    let calls = lock(&shell.brain.traces).iter().cloned().collect();
    Tracing { spent: shell.home().spent(), calls }
}

/// Đọc ngày, giờ, tag trong một câu gõ nhanh, không cần AI.
#[tauri::command]
pub fn quick(shell: Me<'_>, text: String) -> Draft {
    let home = shell.home();
    blitz_ai::quick(&text, home.data(), &home.clock())
}

/// Đọc một câu vừa nói ngay tại máy: ngày giờ, mức quan trọng, thư mục và tag. Đủ nhanh để gọi trong lúc còn đang nói.
#[tauri::command]
pub fn spoken(shell: Me<'_>, said: String) -> Draft {
    let home = shell.home();
    blitz_ai::spoken(&said, home.data(), &home.clock())
}

#[tauri::command]
pub async fn voice_pack(shell: Me<'_>) -> Result<VoicePack, Oops> {
    let me = shell.inner().clone();
    away(move || {
        let bytes = size(&me.places.data.join("voice"));
        let set = me.home().local.api.clone();
        let far = set.hears && (is_near(&set.base) || key_of(&set.base).and_then(|name| vault::get(&name)).is_some());
        let state = me.brain.pack.state();
        let part = if let State::Part(p) = state { Some(p) } else { None };
        Ok(VoicePack { ready: state == State::Ready, bytes, part, far })
    })
    .await
}

fn size(dir: &std::path::Path) -> u64 {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries.map(|e| if e.path().is_dir() { size(&e.path()) } else { e.metadata().map_or(0, |m| m.len()) }).sum()
}

#[tauri::command]
pub async fn voice_get(shell: Me<'_>) -> Result<(), Oops> {
    // whisper.cpp không phát hành sẵn chương trình cho macOS và Linux. Giao diện cũng không có nút này ở đó.
    if !cfg!(windows) {
        return Err(Oops(t!("Gói nghe tiếng Việt mới có trên Windows. Bạn bật nghe qua API trong Cài đặt nhé.").into()));
    }
    let me: Arc<Shell> = shell.inner().clone();
    let stop = Stop::new();
    {
        let mut loading = lock(&me.brain.loading);
        if loading.is_some() {
            return Ok(());
        }
        *loading = Some(stop.clone());
    }
    away(move || {
        let done = me.brain.pack.download(&mut |p| me.tell(Event::Voice(Some(p))), &stop);
        *lock(&me.brain.loading) = None;
        me.tell(Event::Voice(None));
        // Người dùng tự bấm dừng thì không phải là lỗi.
        if stop.is_on() { Ok(()) } else { done }
    })
    .await
}

#[tauri::command]
pub fn voice_stop(shell: Me<'_>) {
    if let Some(stop) = lock(&shell.brain.loading).as_ref() {
        stop.stop();
    }
}

#[tauri::command]
pub async fn voice_remove(shell: Me<'_>) -> Result<(), Oops> {
    let me = shell.inner().clone();
    away(move || me.brain.pack.remove()).await
}

/// Bỏ câu đang nghe, vì người dùng không cần nữa.
#[tauri::command]
pub fn voice_quiet(shell: Me<'_>) {
    renew(&shell.brain.hearing);
}

#[tauri::command]
pub async fn voice_hear(shell: Me<'_>, request: Request<'_>) -> Result<String, Oops> {
    let (_, wav) = raw(&request)?;
    let me = shell.inner().clone();
    let stop = renew(&me.brain.hearing);
    away(move || {
        let set = me.home().local.api.clone();
        if set.hears {
            let api = api(&set);
            let heard = blitz_ai::voice::hear(&api, &wav, &stop);
            note(&me, "hear", api.traces());
            paid(&me, &api, heard.as_ref().map_or(0.0, |h| h.1));
            match heard {
                // Mất mạng hay hết tiền mà máy có gói nghe thì nghe bằng gói đó, để người dùng khỏi phải nói lại.
                Err(_) if !stop.is_on() && me.brain.pack.state() == State::Ready => {}
                done => return done.map(|h| h.0),
            }
        }
        let dir = me.places.cache.join("noi");
        let odd = |e: std::io::Error| Oops(t!("App không ghi được đoạn vừa nói: {e}", e));
        std::fs::create_dir_all(&dir).map_err(odd)?;
        let file = dir.join(format!("{}.wav", crate::home::now().now));
        std::fs::write(&file, wav).map_err(odd)?;
        let since = Instant::now();
        let text = me.brain.pack.transcribe(&file, &stop);
        // Giọng nói của người dùng không nằm lại trên máy.
        let _ = std::fs::remove_file(&file);
        let (reply, error) = match &text {
            Ok(heard) => (heard.clone(), String::new()),
            Err(why) => (String::new(), why.0.clone()),
        };
        let ms = u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX);
        let here = Trace { tool: t!("Whisper trên máy").into(), model: "ggml-small".into(), ms, dollars: Some(0.0), reply, error, ..Trace::default() };
        note(&me, "hear", vec![here]);
        text
    })
    .await
}

// ---- Hệ thống ngoài mà Zét dùng được

/// Mã truy cập đi theo cả địa chỉ, nên sửa địa chỉ thì mã cũ không bị gửi sang nơi mới.
fn secret_of(id: &str, at: &str) -> String {
    let at = origin(at).unwrap_or_else(|| blitz_core::id::derived(&[at.trim()]));
    format!("mcp {id} {at}")
}

/// Hỏi một hệ thống xem có những công cụ nào. Hỏi được thì mới cất mã. `secret` là `None` thì dùng mã đã cất.
#[tauri::command]
pub async fn link_read(id: Id, at: String, secret: Option<String>) -> Result<Vec<LinkTool>, Oops> {
    away(move || {
        let name = secret_of(&id, &at);
        let new = secret.as_deref().map(vault::tidy).transpose()?;
        let old = if new.is_none() { vault::get(&name) } else { None };
        let tools = blitz_ai::mcp::tools(&at, new.or(old.as_deref()).filter(|s| !s.is_empty()), &Stop::new())?;
        if new.is_some() {
            vault::set(&name, new)?;
        }
        Ok(tools)
    })
    .await
}

/// Bỏ mã truy cập của một hệ thống.
#[tauri::command]
pub async fn link_forget(id: Id, at: String) -> Result<(), Oops> {
    away(move || vault::set(&secret_of(&id, &at), None)).await
}

// ---- Cửa cho hệ thống ngoài gọi vào app

#[cfg(desktop)]
#[tauri::command]
pub fn door(shell: Me<'_>) -> Door {
    door::look(&shell)
}

#[cfg(desktop)]
#[tauri::command]
pub fn door_words(how: DoorFor) -> Result<String, Oops> {
    door::words(how)
}

#[cfg(desktop)]
#[tauri::command]
pub fn door_renew() -> Result<(), Oops> {
    door::renew()
}
