//! Hai công cụ dòng lệnh mà người dùng đã cài và đã đăng nhập bằng gói tháng: Codex và Claude Code (ADR 0006).
//!
//! App không bao giờ đọc file đăng nhập, và không để hai công cụ này dùng API key. Ai muốn dùng khóa thì chọn API trong Cài
//! đặt, xem [`crate::api`].

use blitz_core::vi;
use blitz_core::t;
use crate::Stop;
use crate::run::{Broke, Ran, run};
use blitz_core::id::derived;
use blitz_core::wire::{AiLogin, AiTool, Oops, Trace};
use serde_json::Value;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

/// Một AI trả lời được theo mẫu JSON: [`Tool`], [`crate::Api`], và bản giả trong test.
pub trait Brain: Send + Sync {
    /// Đợi câu trả lời không quá `limit`.
    fn ask_within(&self, prompt: &str, shape: &Value, limit: Duration, stop: &Stop) -> Result<Value, Oops>;

    /// Câu hỏi thường: đợi tối đa [`THINK`], để AI treo thì app không đợi mãi.
    fn ask(&self, prompt: &str, shape: &Value, stop: &Stop) -> Result<Value, Oops> {
        self.ask_within(prompt, shape, THINK, stop)
    }
}

/// AI trả lời qua một công cụ trên máy này.
#[derive(Debug)]
pub struct Tool {
    kind: AiTool,
    /// Thư mục riêng của app, để đặt file mẫu JSON và một thư mục rỗng cho công cụ đứng làm việc.
    dir: PathBuf,
    /// Xem [`Tool::light`].
    light: bool,
    /// Những lần hỏi từ lúc tạo ra, cho bảng Tracing.
    seen: Mutex<Vec<Trace>>,
}

const CHECK: Duration = Duration::from_secs(20);
const THINK: Duration = Duration::from_secs(120);
/// Cho việc dài không đoán trước được, như xếp cả một file: coi như không có hạn, chỉ nút Dừng mới ngắt. Không dùng
/// [`Duration::MAX`] vì cộng nó vào giờ hiện tại thì tràn số.
pub(crate) const NO_LIMIT: Duration = Duration::from_secs(30 * 24 * 60 * 60);

impl Tool {
    pub fn new(kind: AiTool, dir: impl Into<PathBuf>) -> Self {
        Self { kind, dir: dir.into(), light: false, seen: Mutex::default() }
    }

    /// Cho việc nhỏ mà cần nhanh, như điền các ô của một câu nói: dùng model nhẹ, hoặc cho nghĩ ít.
    pub fn light(self) -> Self {
        Self { light: true, ..self }
    }

    pub fn traces(&self) -> Vec<Trace> {
        std::mem::take(&mut *self.seen.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// `off` là những khả năng cần tắt, xem [`idle_features`].
    #[allow(clippy::too_many_arguments)]
    fn ask_with(&self, exe: &Path, off: &[&str], prompt: &str, shape: &Value, limit: Duration, stop: &Stop, trace: &mut Trace) -> Result<Value, Oops> {
        let desk = self.dir.join("trong");
        fs::create_dir_all(&desk).map_err(|_| unwritable())?;
        let mut cmd = command(exe);
        cmd.current_dir(&desk);
        match self.kind {
            AiTool::Codex => {
                cmd.args(["exec", "--json", "--ephemeral", "--ignore-user-config", "--ignore-rules"]);
                cmd.args(["--sandbox", "read-only", "--skip-git-repo-check"]);
                for f in off {
                    cmd.args(["--disable", f]);
                }
                if self.light {
                    cmd.args(["-c", "model_reasoning_effort=low"]);
                }
                cmd.arg("--output-schema").arg(self.shape_file(shape)?).arg("-");
            }
            AiTool::Claude => {
                // Không nạp cài đặt của người dùng, vì trong đó có thể có API key.
                cmd.args(["-p", "--output-format", "json", "--setting-sources", "", "--tools", ""]);
                cmd.args(["--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence"]);
                cmd.args(["--permission-mode", "dontAsk", "--json-schema", &shape.to_string()]);
                if self.light {
                    cmd.args(["--model", "haiku"]);
                }
            }
        }
        let ran = run(cmd, prompt.as_bytes().to_vec(), limit, stop).map_err(|b| broke(self.kind, b))?;
        used(self.kind, &ran.out, trace);
        let answer = match self.kind {
            AiTool::Codex => codex_answer(&ran.out),
            AiTool::Claude => claude_answer(&ran.out),
        };
        match answer {
            Ok(answer) => {
                trace.reply = answer.to_string();
                Ok(answer)
            }
            Err(why) => {
                // Bảng Tracing cần lời gốc của công cụ, người dùng thì nhận câu dễ hiểu.
                trace.error = format!("{why}\n{}", ran.err).trim().chars().take(2000).collect();
                Err(explain(self.kind, &why, &ran))
            }
        }
    }

    fn ready_then_ask(&self, prompt: &str, shape: &Value, limit: Duration, stop: &Stop, trace: &mut Trace) -> Result<Value, Oops> {
        let exe = find(self.kind).ok_or_else(|| refused(self.kind, AiLogin::Missing))?;
        // Hỏi lại trước mỗi lần chạy: người dùng có thể vừa đổi sang API key, và khi đó mỗi câu là mất tiền.
        let (login, off) = thread::scope(|s| {
            let off = s.spawn(|| idle_features(self.kind, &exe, stop));
            (status_of(self.kind, &exe, stop), off.join().unwrap_or_default())
        });
        match login {
            _ if stop.is_on() => Err(broke(self.kind, Broke::Stopped)),
            AiLogin::In => self.ask_with(&exe, &off, prompt, shape, limit, stop, trace),
            other => Err(refused(self.kind, other)),
        }
    }

    /// Tên file đi theo nội dung, nên hai câu hỏi chạy cùng lúc không ghi đè mẫu của nhau.
    fn shape_file(&self, shape: &Value) -> Result<PathBuf, Oops> {
        let text = shape.to_string();
        let file = self.dir.join(format!("mau-{}.json", derived(&[&text])));
        if fs::read_to_string(&file).ok().as_deref() != Some(&text) {
            fs::write(&file, &text).map_err(|_| unwritable())?;
        }
        Ok(file)
    }
}

impl Brain for Tool {
    fn ask_within(&self, prompt: &str, shape: &Value, limit: Duration, stop: &Stop) -> Result<Value, Oops> {
        let since = Instant::now();
        let mut trace = Trace { tool: names(self.kind).1.into(), prompt: prompt.into(), ..Trace::default() };
        let out = self.ready_then_ask(prompt, shape, limit, stop, &mut trace);
        trace.ms = u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX);
        if let Err(why) = &out
            && trace.error.is_empty()
        {
            trace.error = why.0.clone();
        }
        self.seen.lock().unwrap_or_else(PoisonError::into_inner).push(trace);
        out
    }
}

/// Công cụ đã cài chưa và đăng nhập kiểu gì. Mất chừng một giây.
pub fn status(kind: AiTool) -> AiLogin {
    match find(kind) {
        Some(exe) => status_of(kind, &exe, &Stop::new()),
        None => AiLogin::Missing,
    }
}

/// Mở một cửa sổ dòng lệnh để người dùng tự đăng nhập. App không thấy và không giữ gì của lần đăng nhập đó;
/// muốn biết đã xong chưa thì hỏi lại [`status`].
pub fn login(kind: AiTool) -> Result<(), Oops> {
    let exe = find(kind).ok_or_else(|| refused(kind, AiLogin::Missing))?;
    let args: &[&str] = match kind {
        AiTool::Codex => &["login"],
        AiTool::Claude => &["auth", "login", "--claudeai"],
    };
    let mut cmd = in_console(&exe, args).map_err(|_| broke(kind, Broke::Failed))?;
    cmd.spawn().map_err(|_| broke(kind, Broke::Failed))?;
    Ok(())
}

#[cfg(windows)]
fn in_console(exe: &Path, args: &[&str]) -> std::io::Result<Command> {
    use std::os::windows::process::CommandExt;
    let mut cmd = command(exe);
    cmd.args(args).creation_flags(windows_sys::Win32::System::Threading::CREATE_NEW_CONSOLE);
    Ok(cmd)
}

/// Terminal của macOS mở một file `.command` là chạy nó. Đường dẫn nằm trong dấu nháy đơn nên không thành lệnh khác.
#[cfg(target_os = "macos")]
fn in_console(exe: &Path, args: &[&str]) -> std::io::Result<Command> {
    use std::os::unix::fs::PermissionsExt;
    let file = env::temp_dir().join("blitzblitz-dang-nhap.command");
    let exe = exe.to_string_lossy().replace('\'', r"'\''");
    fs::write(&file, format!("#!/bin/sh\nexec '{exe}' {}\n", args.join(" ")))?;
    fs::set_permissions(&file, fs::Permissions::from_mode(0o700))?;
    let mut cmd = Command::new("/usr/bin/open");
    cmd.args(["-a", "Terminal"]).arg(file);
    Ok(cmd)
}

/// Lệnh `x-terminal-emulator` là cửa sổ dòng lệnh mặc định của Debian và Ubuntu. Máy khác thì chạy thẳng: cả hai công cụ đều
/// tự mở trình duyệt.
#[cfg(not(any(windows, target_os = "macos")))]
fn in_console(exe: &Path, args: &[&str]) -> std::io::Result<Command> {
    const TERMINAL: &str = "/usr/bin/x-terminal-emulator";
    if !Path::new(TERMINAL).exists() {
        let mut cmd = command(exe);
        cmd.args(args);
        return Ok(cmd);
    }
    let mut cmd = command(Path::new(TERMINAL));
    cmd.arg("-e").arg(exe).args(args);
    Ok(cmd)
}

/// Những chỗ hay có chương trình cài thêm trên macOS và Linux: Homebrew, npm, bun, cargo.
#[cfg(not(windows))]
pub(crate) fn unix_dirs() -> Vec<PathBuf> {
    let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let own = [".local/bin", ".bun/bin", ".cargo/bin", ".volta/bin", ".npm-global/bin"].map(|dir| home.join(dir));
    ["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from).into_iter().chain(own).filter(|dir| dir.is_absolute()).collect()
}

fn status_of(kind: AiTool, exe: &Path, stop: &Stop) -> AiLogin {
    let mut cmd = command(exe);
    match kind {
        AiTool::Codex => cmd.args(["login", "status"]),
        AiTool::Claude => cmd.args(["auth", "status"]),
    };
    let Ok(ran) = run(cmd, vec![], CHECK, stop) else { return AiLogin::Unknown };
    match kind {
        AiTool::Codex => codex_login(&format!("{}\n{}", ran.out, ran.err)),
        AiTool::Claude => claude_login(&ran.out),
    }
}

/// Chỉ câu nói rõ là ChatGPT mới được coi là gói tháng. Mọi kiểu đăng nhập khác đều có thể mất tiền.
fn codex_login(said: &str) -> AiLogin {
    let line = |start: &str| said.lines().any(|l| l.trim().to_lowercase().starts_with(start));
    if line("not logged in") {
        AiLogin::Out
    } else if line("logged in using chatgpt") {
        AiLogin::In
    } else if line("logged in") {
        AiLogin::Paid
    } else {
        AiLogin::Unknown
    }
}

fn claude_login(said: &str) -> AiLogin {
    let Ok(v) = serde_json::from_str::<Value>(said.trim()) else { return AiLogin::Unknown };
    match v["loggedIn"].as_bool() {
        None => AiLogin::Unknown,
        Some(false) => AiLogin::Out,
        Some(true) => {
            let plan = v["authMethod"] == "claude.ai" && v["apiProvider"] == "firstParty" && v["apiKeySource"].is_null();
            if plan { AiLogin::In } else { AiLogin::Paid }
        }
    }
}

// ---- Tìm và chạy

/// File chạy được của công cụ, trong PATH và ở những chỗ các bộ cài hay đặt. App mở cùng Windows có thể nhận
/// PATH cũ, từ trước khi người dùng cài công cụ.
fn find(kind: AiTool) -> Option<PathBuf> {
    let name = match kind {
        AiTool::Codex => "codex",
        AiTool::Claude => "claude",
    };
    let mut dirs: Vec<PathBuf> = env::var_os("PATH").map(|p| env::split_paths(&p).collect()).unwrap_or_default();
    let mut add = |base: &str, more: &[&str]| {
        if let Some(base) = env::var_os(base) {
            dirs.extend(more.iter().map(|m| Path::new(&base).join(m)));
        }
    };
    add("APPDATA", &["npm"]);
    add("LOCALAPPDATA", &["pnpm", "Volta/bin", "Microsoft/WinGet/Links", "Programs/codex", "Programs/claude"]);
    add("USERPROFILE", &[".local/bin", ".bun/bin", "scoop/shims", ".cargo/bin"]);
    #[cfg(windows)]
    add("HOME", &[".local/bin", ".bun/bin", ".cargo/bin"]);
    add("ProgramFiles", &["nodejs"]);
    #[cfg(not(windows))]
    dirs.extend(unix_dirs());
    find_in(name, &dirs)
}

fn find_in(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    let endings: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
    // Chỗ viết tương đối thì phụ thuộc app đang đứng ở đâu, ai đặt file vào đó cũng chạy được, nên bỏ.
    let all = dirs.iter().filter(|d| d.is_absolute()).flat_map(|d| endings.iter().map(move |e| d.join(format!("{name}{e}"))));
    all.into_iter().find(|f| f.is_file())
}

fn command(exe: &Path) -> Command {
    let mut cmd = Command::new(exe);
    for (key, _) in env::vars_os() {
        if pays(&key) {
            cmd.env_remove(key);
        }
    }
    cmd
}

/// Biến môi trường làm công cụ bỏ qua gói tháng: API key, máy chủ khác, Bedrock, Vertex... Bỏ theo tiền tố vì
/// các bản sau còn thêm biến mới; chỉ giữ những biến nói công cụ được cài và cấu hình ở đâu.
fn pays(key: &OsStr) -> bool {
    const KEEP: [&str; 3] = ["CODEX_HOME", "CLAUDE_CONFIG_DIR", "CLAUDE_CODE_GIT_BASH_PATH"];
    const DROP: [&str; 6] = ["ANTHROPIC", "CLAUDE", "OPENAI", "CODEX", "AZURE_OPENAI", "AWS_BEARER_TOKEN"];
    let key = key.to_string_lossy().to_uppercase();
    !KEEP.contains(&key.as_str()) && DROP.iter().any(|d| key.starts_with(d))
}

/// Những khả năng của Codex mà việc điền mẫu JSON không cần: chạy lệnh, mở trình duyệt, dùng app đã nối với
/// ChatGPT... Tắt đi thì chữ lạ trong tên việc không xúi được nó làm gì. Codex báo lỗi khi gặp tên nó không
/// biết, nên chỉ tắt những tên bản đang cài có liệt kê.
fn idle_features(kind: AiTool, exe: &Path, stop: &Stop) -> Vec<&'static str> {
    const IDLE: [&str; 16] = [
        "apps",
        "browser_use",
        "browser_use_external",
        "computer_use",
        "goals",
        "hooks",
        "image_generation",
        "in_app_browser",
        "multi_agent",
        "plugins",
        "remote_plugin",
        "shell_snapshot",
        "shell_tool",
        "tool_suggest",
        "unified_exec",
        "view_image",
    ];
    if kind != AiTool::Codex {
        return vec![];
    }
    let mut cmd = command(exe);
    cmd.args(["features", "list"]);
    let Ok(ran) = run(cmd, vec![], CHECK, stop) else { return vec![] };
    let known: BTreeSet<&str> = ran.out.lines().filter_map(|l| l.split_whitespace().next()).collect();
    IDLE.into_iter().filter(|f| known.contains(f)).collect()
}

// ---- Đọc câu trả lời

/// Codex in mỗi sự kiện một dòng JSON. Câu trả lời là lời nhắn cuối cùng.
fn codex_answer(out: &str) -> Result<Value, String> {
    let mut last = None;
    let mut wrong = None;
    for v in out.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
        match v["type"].as_str() {
            Some("item.completed") if v["item"]["type"] == "agent_message" => {
                last = v["item"]["text"].as_str().map(str::to_owned);
            }
            Some("turn.failed") => wrong = Some(v["error"]["message"].as_str().unwrap_or_default().to_owned()),
            // Lỗi giữa chừng có thể tự hết, như nối lại mạng, nên chỉ tính khi không có câu trả lời.
            Some("error") if last.is_none() => {
                wrong = wrong.or_else(|| v["message"].as_str().map(str::to_owned));
            }
            Some("turn.completed") => wrong = None,
            _ => {}
        }
    }
    if let Some(wrong) = wrong {
        return Err(wrong);
    }
    object_in(&last.unwrap_or_default())
}

fn claude_answer(out: &str) -> Result<Value, String> {
    let v: Value = serde_json::from_str(out.trim()).map_err(|_| String::new())?;
    let text = v["result"].as_str().unwrap_or_default();
    if v["is_error"] == true || v["subtype"].as_str().is_some_and(|s| s != "success") {
        return Err(text.to_owned());
    }
    match &v["structured_output"] {
        Value::Object(o) => Ok(Value::Object(o.clone())),
        _ => object_in(text),
    }
}

/// Số token, model và giá mà công cụ báo về, cho bảng Tracing. Codex không nói model. Claude báo giá quy đổi, gói tháng
/// không bị trừ.
fn used(kind: AiTool, out: &str, t: &mut Trace) {
    match kind {
        AiTool::Codex => {
            let mut events = out.lines().rev().filter_map(|l| serde_json::from_str::<Value>(l).ok());
            if let Some(v) = events.find(|v| v["type"] == "turn.completed") {
                let n = |key: &str| v["usage"][key].as_u64();
                (t.tokens_in, t.tokens_out, t.cached) = (n("input_tokens"), n("output_tokens"), n("cached_input_tokens"));
            }
        }
        AiTool::Claude => {
            let v: Value = serde_json::from_str(out.trim()).unwrap_or_default();
            let n = |key: &str| v["usage"][key].as_u64();
            t.cached = n("cache_read_input_tokens");
            t.tokens_in = n("input_tokens").map(|new| new + n("cache_creation_input_tokens").unwrap_or(0) + t.cached.unwrap_or(0));
            t.tokens_out = n("output_tokens");
            t.dollars = v["total_cost_usd"].as_f64();
            t.estimate = t.dollars.is_some();
            t.model = v["modelUsage"].as_object().map(|m| m.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default();
        }
    }
}

/// Object JSON nằm trong câu trả lời, kể cả khi AI bọc nó trong khối ```json.
pub(crate) fn object_in(text: &str) -> Result<Value, String> {
    let from = text.find('{').ok_or_else(String::new)?;
    let to = text.rfind('}').ok_or_else(String::new)?;
    let found = text.get(from..=to).and_then(|t| serde_json::from_str::<Value>(t).ok());
    found.ok_or_else(String::new)
}

// ---- Nói với người dùng

/// Tên gói mà người dùng thấy trong Cài đặt, và tên công cụ.
fn names(kind: AiTool) -> (&'static str, &'static str) {
    match kind {
        AiTool::Codex => ("ChatGPT", "Codex"),
        AiTool::Claude => ("Claude", "Claude Code"),
    }
}

pub(crate) const PLACE: &str = vi!("Cài đặt, mục AI và giọng nói");

fn refused(kind: AiTool, login: AiLogin) -> Oops {
    let ((plan, tool), place) = (names(kind), t!(PLACE));
    Oops(match login {
        AiLogin::Missing => t!("Máy này chưa có {tool}. Cài {tool} rồi đăng nhập ở {place} nhé.", tool, place),
        AiLogin::Out => t!("{plan} chưa đăng nhập. Mở {place} để đăng nhập nhé.", plan, place),
        AiLogin::Paid => t!(
            "{tool} đang đăng nhập kiểu có thể mất thêm tiền nên mình không dùng. Đăng nhập lại bằng gói {plan} ở {place} nhé."
        , tool, plan, place),
        AiLogin::Unknown | AiLogin::In => t!("Chưa kiểm tra được {tool}. Bạn thử lại sau một lát nhé.", tool),
    })
}

fn broke(kind: AiTool, b: Broke) -> Oops {
    let (_, tool) = names(kind);
    Oops(match b {
        Broke::Stopped => t!("Đã dừng.").into(),
        Broke::Late => t!("Mình nghĩ lâu quá nên dừng lại rồi. Bạn thử lại, hoặc hỏi ngắn hơn nhé.").into(),
        Broke::Failed => t!("Không mở được {tool}. Bạn thử cập nhật hoặc cài lại {tool} nhé.", tool),
    })
}

fn explain(kind: AiTool, why: &str, ran: &Ran) -> Oops {
    let ((plan, _), place) = (names(kind), t!(PLACE));
    let all = format!("{why}\n{}", ran.err).to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| all.contains(w));
    if has(&["usage limit", "hit your limit", "limit reached", "rate limit", "too many requests", "quota"]) {
        return Oops(t!("Gói {plan} đang hết lượt. Bạn thử lại sau, hoặc chọn AI khác ở {place} nhé.", plan, place));
    }
    if has(&["not logged in", "please run /login", "unauthorized", "log in again", "token expired", "invalid api key"]) {
        return refused(kind, AiLogin::Out);
    }
    if has(&["error sending request", "dns", "enotfound", "network", "connection", "connect to", "offline"]) {
        return Oops(t!("Không nối được mạng. Bạn kiểm tra mạng rồi thử lại nhé.").into());
    }
    Oops(t!("Mình chưa trả lời được. Bạn thử lại sau một lát nhé.").into())
}

fn unwritable() -> Oops {
    Oops(t!("Không ghi được vào thư mục của app. Bạn xem ổ đĩa còn chỗ trống không nhé.").into())
}

#[cfg(test)]
pub(crate) mod fake {
    use super::*;
    use std::sync::Mutex;

    /// AI giả: trả lần lượt từng câu, hết thì lặp lại câu cuối, và nhớ lần cuối bị hỏi gì.
    pub struct Fake {
        answers: Mutex<Vec<Result<Value, Oops>>>,
        asked: Mutex<String>,
        limit: Mutex<Duration>,
    }

    impl Fake {
        pub fn says(answer: Value) -> Self {
            Self::each(vec![answer])
        }

        pub fn each(answers: Vec<Value>) -> Self {
            Self { answers: Mutex::new(answers.into_iter().rev().map(Ok).collect()), asked: Mutex::default(), limit: Mutex::default() }
        }

        pub fn fails(why: &str) -> Self {
            Self { answers: Mutex::new(vec![Err(Oops(why.into()))]), asked: Mutex::default(), limit: Mutex::default() }
        }

        pub fn asked(&self) -> String {
            self.asked.lock().unwrap().clone()
        }

        /// Lần cuối được cho đợi bao lâu.
        pub fn limit(&self) -> Duration {
            *self.limit.lock().unwrap()
        }
    }

    impl Brain for Fake {
        fn ask_within(&self, prompt: &str, _: &Value, limit: Duration, _: &Stop) -> Result<Value, Oops> {
            *self.asked.lock().unwrap() = prompt.to_owned();
            *self.limit.lock().unwrap() = limit;
            let mut left = self.answers.lock().unwrap();
            if left.len() > 1 { left.pop().unwrap() } else { left[0].clone() }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ran(err: &str) -> Ran {
        Ran { code: Some(1), out: String::new(), err: err.into() }
    }

    #[test]
    fn only_a_monthly_plan_counts_as_logged_in() {
        assert_eq!(codex_login("\nLogged in using ChatGPT\n"), AiLogin::In);
        assert_eq!(codex_login("WARNING: gì đó\nLogged in using an API key - sk-***"), AiLogin::Paid);
        assert_eq!(codex_login("Logged in using một kiểu mới"), AiLogin::Paid);
        assert_eq!(codex_login("Not logged in"), AiLogin::Out);
        assert_eq!(codex_login("lỗi lạ"), AiLogin::Unknown);

        let claude = |v: Value| claude_login(&v.to_string());
        let plan = json!({"loggedIn": true, "authMethod": "claude.ai", "apiProvider": "firstParty"});
        assert_eq!(claude(plan.clone()), AiLogin::In);
        assert_eq!(claude(json!({"loggedIn": false, "authMethod": "none"})), AiLogin::Out);
        for (key, value) in [("authMethod", "api_key"), ("apiProvider", "bedrock"), ("apiKeySource", "ANTHROPIC_API_KEY")] {
            let mut other = plan.clone();
            other[key] = json!(value);
            assert_eq!(claude(other), AiLogin::Paid, "{key}");
        }
        assert_eq!(claude_login("không phải JSON"), AiLogin::Unknown);
    }

    #[test]
    fn variables_that_cost_money_never_reach_the_tool() {
        for bad in [
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_AUTH_TOKEN",
            "ANTHROPIC_BASE_URL",
            "OPENAI_API_KEY",
            "openai_base_url",
            "CODEX_API_KEY",
            "CLAUDE_CODE_USE_BEDROCK",
            "CLAUDE_CODE_USE_VERTEX",
            "AWS_BEARER_TOKEN_BEDROCK",
        ] {
            assert!(pays(OsStr::new(bad)), "{bad}");
        }
        for fine in ["PATH", "CODEX_HOME", "CLAUDE_CONFIG_DIR", "APPDATA", "HTTPS_PROXY"] {
            assert!(!pays(OsStr::new(fine)), "{fine}");
        }
    }

    #[test]
    fn the_last_codex_message_is_the_answer() {
        let out = r#"{"type":"thread.started","thread_id":"x"}
không phải JSON
{"type":"error","message":"Reconnecting... 1/5"}
{"type":"item.completed","item":{"id":"0","type":"reasoning","text":"{}"}}
{"type":"item.completed","item":{"id":"1","type":"agent_message","text":"{\"say\":\"nháp\"}"}}
{"type":"item.completed","item":{"id":"2","type":"agent_message","text":"{\"say\":\"chào\"}"}}
{"type":"turn.completed","usage":{}}"#;
        assert_eq!(codex_answer(out), Ok(json!({"say": "chào"})));
        let failed = r#"{"type":"turn.failed","error":{"message":"You've hit your usage limit."}}"#;
        assert_eq!(codex_answer(failed), Err("You've hit your usage limit.".into()));
        assert!(codex_answer("").is_err());
    }

    #[test]
    fn tokens_and_price_are_read_for_tracing() {
        let seen = |kind: AiTool, out: &str| {
            let mut t = Trace::default();
            used(kind, out, &mut t);
            t
        };
        let codex = seen(AiTool::Codex, r#"{"type":"turn.completed","usage":{"input_tokens":900,"cached_input_tokens":400,"output_tokens":50}}"#);
        assert_eq!((codex.tokens_in, codex.tokens_out, codex.cached, codex.dollars), (Some(900), Some(50), Some(400), None));
        let out = json!({"total_cost_usd": 0.01, "modelUsage": {"claude-x": {}},
            "usage": {"input_tokens": 3, "cache_creation_input_tokens": 10, "cache_read_input_tokens": 20, "output_tokens": 7}});
        let claude = seen(AiTool::Claude, &out.to_string());
        assert_eq!((claude.tokens_in, claude.tokens_out, claude.cached), (Some(33), Some(7), Some(20)));
        assert_eq!((claude.model.as_str(), claude.dollars, claude.estimate), ("claude-x", Some(0.01), true));
    }

    #[test]
    fn claude_answers_are_read_from_either_place() {
        let read = |v: Value| claude_answer(&v.to_string());
        let ok = json!({"type": "result", "subtype": "success", "is_error": false, "result": "", "structured_output": {"a": 1}});
        assert_eq!(read(ok), Ok(json!({"a": 1})));
        let text = json!({"subtype": "success", "is_error": false, "result": "Đây:\n```json\n{\"a\": 2}\n```"});
        assert_eq!(read(text), Ok(json!({"a": 2})));
        let bad = json!({"subtype": "success", "is_error": true, "result": "Not logged in · Please run /login"});
        assert_eq!(read(bad), Err("Not logged in · Please run /login".into()));
    }

    #[test]
    fn every_failure_tells_the_user_what_to_do_next() {
        let say = |why: &str, err: &str| explain(AiTool::Codex, why, &ran(err)).0;
        assert!(say("You've hit your usage limit.", "").contains("hết lượt"));
        assert!(say("", "error sending request for url").contains("mạng"));
        assert!(say("Not logged in", "").contains("đăng nhập"));
        assert!(say("", "").contains("thử lại"));
        assert!(refused(AiTool::Claude, AiLogin::Paid).0.contains("mất thêm tiền"));
    }

    #[test]
    fn relative_search_paths_are_ignored() {
        let dir = crate::temp("find");
        let file = dir.join(if cfg!(windows) { "codex.cmd" } else { "codex" });
        fs::write(&file, "").unwrap();
        assert_eq!(find_in("codex", &[PathBuf::from("."), dir.clone()]), Some(file));
        assert_eq!(find_in("claude", &[dir]), None);
    }

    /// Chạy trọn đường dây với một `codex.cmd` giả.
    #[cfg(windows)]
    #[test]
    fn the_whole_path_works_with_a_stand_in_program() {
        let dir = crate::temp("tool");
        let exe = dir.join("codex.cmd");
        let event = r#"{"type":"item.completed","item":{"type":"agent_message","text":"{\"say\":\"xin chào\"}"}}"#;
        fs::write(dir.join("answer.txt"), event).unwrap();
        let body = "@echo off\r\nif \"%1\"==\"features\" (echo shell_tool stable true& exit /b 0)\r\n\
                    echo %*> \"%~dp0args.txt\"\r\nfindstr \"^\" > \"%~dp0in.txt\"\r\ntype \"%~dp0answer.txt\"\r\n";
        fs::write(&exe, body).unwrap();

        let tool = Tool::new(AiTool::Codex, &dir);
        let off = idle_features(AiTool::Codex, &exe, &Stop::new());
        let got = tool.ask_with(&exe, &off, "Chào \"bạn\" & %PATH%\n", &json!({"type": "object"}), THINK, &Stop::new(), &mut Trace::default());
        assert_eq!(got, Ok(json!({"say": "xin chào"})));
        let args = fs::read_to_string(dir.join("args.txt")).unwrap();
        assert!(args.contains("--disable shell_tool") && !args.contains("--disable apps"), "{args}");
        assert!(!args.contains("Chào"));
        assert!(fs::read_to_string(dir.join("in.txt")).unwrap().starts_with("Chào \"bạn\" & %PATH%"));
    }
}
