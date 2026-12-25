//! Dùng công cụ của hệ thống ngoài qua MCP (ADR 0008).
//!
//! Nói được cả hai đời giao thức: từ 2026-07-28 thì câu hỏi nào cũng mang đủ thông tin, còn các đời trước phải chào
//! `initialize` rồi mới hỏi được. Mỗi lần dùng là một lần nối mới, nên không để lại chương trình nào chạy ngầm.

use crate::Stop;
use crate::names::cut;
use crate::net::{Ask, Cut, Got, send};
use crate::run::{Tree, hide};
use blitz_core::t;
use blitz_core::wire::{Link, LinkCall, LinkTool, Oops, origin};
use data_encoding::BASE64;
use serde_json::{Map, Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

const MODERN: &str = "2026-07-28";
const OLD: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// Nhiều hơn thế thì AI chọn nhầm công cụ, và phần giới thiệu dài hơn cả câu hỏi.
const TOOLS: usize = 60;
/// Kết quả dài hơn thì chỉ đưa AI phần đầu.
const RESULT: usize = 6_000;
/// Phần tham số của một công cụ, tính theo byte.
const SHAPE: usize = 1_500;

const HELLO: Duration = Duration::from_secs(20);
/// Chương trình đời trước có khi lờ câu hỏi đầu tiên, nên không đợi lâu.
const PROBE: Duration = Duration::from_secs(5);
/// Lần đầu `npx` hay `uvx` còn phải tải chương trình về.
const BOOT: Duration = Duration::from_secs(90);
const WORK: Duration = Duration::from_secs(90);

/// Hỏi một hệ thống xem nó có những công cụ nào. `at` là địa chỉ web hoặc lệnh mở một chương trình. `secret` là mã truy
/// cập của địa chỉ web, hoặc các biến môi trường dạng `TÊN=giá trị` cho chương trình.
pub fn tools(at: &str, secret: Option<&str>, stop: &Stop) -> Result<Vec<LinkTool>, Oops> {
    let all = Line::open(at, secret, stop).and_then(|mut line| line.list()).map_err(explain)?;
    Ok(all.iter().filter_map(tool).take(TOOLS).collect())
}

/// Dùng một công cụ và trả về kết quả dạng chữ. Chữ này do hệ thống ngoài viết nên chỉ là dữ liệu.
pub fn use_tool(link: &Link, secret: Option<&str>, call: &LinkCall, stop: &Stop) -> Result<String, Oops> {
    let args: Option<Map<String, Value>> = serde_json::from_str(&call.args).ok();
    let (Some(args), true) = (args, link.tools.iter().any(|t| t.name == call.tool)) else {
        let app = &link.name;
        return Err(Oops(t!("{app} không có công cụ này.", app)));
    };
    let got = Line::open(&link.at, secret, stop).and_then(|mut line| line.call(&call.tool, Value::Object(args)));
    words(&got.map_err(explain)?)
}

#[derive(Debug)]
enum Bad {
    Cut(Cut),
    Address,
    /// Không mở được chương trình, hoặc nó tắt giữa chừng.
    Closed,
    Locked,
    /// Máy chủ web hỏng hoặc quá tải.
    Down,
    /// Trả lời, nhưng không phải kiểu MCP mà app hiểu.
    Odd,
    Said { code: i64, why: String, can: Vec<String> },
}

fn explain(bad: Bad) -> Oops {
    Oops(match bad {
        Bad::Cut(Cut::Stopped) => t!("Đã dừng.").into(),
        Bad::Cut(Cut::Late) => t!("Hệ thống này trả lời lâu quá nên mình dừng lại. Bạn thử lại sau nhé.").into(),
        Bad::Cut(Cut::Offline) => t!("Không nối được tới hệ thống này. Bạn xem lại địa chỉ và mạng nhé.").into(),
        Bad::Cut(Cut::TooBig) => t!("Hệ thống này trả lời dài bất thường nên mình bỏ.").into(),
        Bad::Address => t!("Địa chỉ cần bắt đầu bằng https://. Chỉ địa chỉ ngay trên máy này mới dùng http:// được.").into(),
        Bad::Closed => t!("Không mở được chương trình này. Bạn chạy thử đúng lệnh đó trong cửa sổ dòng lệnh để xem nó báo gì nhé.").into(),
        Bad::Locked => t!("Hệ thống này không nhận mã truy cập. Bạn xem lại mã nhé.").into(),
        Bad::Down => t!("Hệ thống này đang trục trặc. Bạn thử lại sau một lát nhé.").into(),
        Bad::Said { why, .. } if !why.is_empty() => t!("Hệ thống này báo lỗi: {why}", why),
        Bad::Said { .. } | Bad::Odd => t!("Nơi này không nói chuyện theo kiểu MCP mà app hiểu. Bạn xem lại địa chỉ hoặc lệnh nhé.").into(),
    })
}

enum Road {
    Web { url: String, token: Option<String>, session: Option<String> },
    Program(Program),
}

struct Line<'a> {
    road: Road,
    /// Đời giao thức đã chọn. `None` là chưa chào xong.
    version: Option<&'static str>,
    last: u64,
    stop: &'a Stop,
}

impl<'a> Line<'a> {
    fn open(at: &str, secret: Option<&str>, stop: &'a Stop) -> Result<Self, Bad> {
        let road = if at.contains("://") {
            origin(at).ok_or(Bad::Address)?;
            Road::Web { url: at.trim().into(), token: secret.map(str::to_owned), session: None }
        } else {
            Road::Program(Program::open(at, secret.unwrap_or_default())?)
        };
        let mut line = Line { road, version: Some(MODERN), last: 0, stop };
        line.greet()?;
        Ok(line)
    }

    /// Tìm xem bên kia nói đời nào: hỏi theo đời mới trước, không hiểu thì chào theo đời cũ.
    fn greet(&mut self) -> Result<(), Bad> {
        let near = matches!(self.road, Road::Program(_));
        let can = match self.ask("server/discover", json!({}), &[], if near { PROBE } else { HELLO }) {
            Ok(v) => versions(&v["supportedVersions"]),
            Err(Bad::Said { code: -32022, can, .. }) => can,
            Err(Bad::Cut(Cut::Late)) if near => vec![],
            Err(Bad::Said { code, .. }) if !(-32021..=-32020).contains(&code) => vec![],
            // Máy chủ đời cũ gặp câu lạ thì có nơi trả trang lỗi, có nơi hỏng luôn câu đó.
            Err(Bad::Odd | Bad::Down) => vec![],
            Err(bad) => return Err(bad),
        };
        if can.iter().any(|v| v == MODERN) {
            return Ok(());
        }
        if !can.is_empty() && !can.iter().any(|v| OLD.contains(&v.as_str())) {
            return Err(Bad::Odd);
        }

        self.version = None;
        let hello = json!({"protocolVersion": OLD[0], "capabilities": {}, "clientInfo": me()});
        let v = self.ask("initialize", hello, &[], if near { BOOT } else { HELLO })?;
        // Chương trình đời mới mở chậm: câu trả lời cho lần hỏi đầu tới bây giờ mới tới.
        if versions(&v["supportedVersions"]).iter().any(|v| v == MODERN) {
            self.version = Some(MODERN);
            return Ok(());
        }
        self.version = Some(OLD.into_iter().find(|o| v["protocolVersion"] == *o).ok_or(Bad::Odd)?);
        self.tell("notifications/initialized")
    }

    fn is_modern(&self) -> bool {
        self.version == Some(MODERN)
    }

    fn ask(&mut self, method: &str, mut params: Value, more: &[(String, String)], limit: Duration) -> Result<Value, Bad> {
        self.last += 1;
        if self.is_modern() {
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": MODERN,
                "io.modelcontextprotocol/clientInfo": me(),
                "io.modelcontextprotocol/clientCapabilities": {},
            });
        }
        let id = self.last;
        let body = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let headers = self.heads(method, more);
        match &mut self.road {
            Road::Program(p) => p.ask(&body, id, limit, self.stop),
            Road::Web { url, session, .. } => {
                let ask = Ask { url: url.clone(), headers, body: Some(body.to_string().into_bytes()), limit };
                // Có máy chủ trả lời xong mà vẫn giữ dòng sự kiện mở.
                let done = |part: &[u8]| (part.ends_with(b"\n\n") || part.ends_with(b"\r\n\r\n")) && in_events(part, id).is_some();
                let got = send(ask, self.stop, &done).map_err(Bad::Cut)?;
                if let Some(new) = got.header("mcp-session-id") {
                    *session = Some(new.into());
                }
                read(&got, id)
            }
        }
    }

    fn tell(&mut self, method: &str) -> Result<(), Bad> {
        let body = json!({"jsonrpc": "2.0", "method": method});
        let heads = self.heads(method, &[]);
        match &mut self.road {
            Road::Program(p) => p.write(&body),
            Road::Web { url, .. } => {
                let ask = Ask { url: url.clone(), headers: heads, body: Some(body.to_string().into_bytes()), limit: HELLO };
                send(ask, self.stop, &|_| true).map(drop).map_err(Bad::Cut)
            }
        }
    }

    fn heads(&self, method: &str, more: &[(String, String)]) -> Vec<(String, String)> {
        let Road::Web { token, session, .. } = &self.road else { return vec![] };
        let mut out: Vec<(String, String)> = vec![
            ("Content-Type".into(), "application/json".into()),
            ("Accept".into(), "application/json, text/event-stream".into()),
        ];
        out.extend(token.iter().map(|t| ("Authorization".into(), format!("Bearer {t}"))));
        out.extend(self.version.iter().map(|v| ("MCP-Protocol-Version".into(), v.to_string())));
        if self.is_modern() {
            out.push(("Mcp-Method".into(), method.into()));
            out.extend(more.iter().cloned());
        } else {
            out.extend(session.iter().map(|s| ("Mcp-Session-Id".into(), s.clone())));
        }
        out
    }

    fn list(&mut self) -> Result<Vec<Value>, Bad> {
        let mut out: Vec<Value> = vec![];
        let mut next = Value::Null;
        // Có hệ thống trả trang nối trang không dứt.
        for _ in 0..10 {
            let params = if next.is_null() { json!({}) } else { json!({"cursor": next}) };
            let mut v = self.ask("tools/list", params, &[], HELLO)?;
            let Value::Array(page) = v["tools"].take() else { return Err(Bad::Odd) };
            out.extend(page);
            next = v["nextCursor"].take();
            if !next.is_string() {
                break;
            }
        }
        // Qua web thì công cụ nào đòi header sai luật phải bị bỏ, theo giao thức.
        if matches!(self.road, Road::Web { .. }) {
            out.retain(|t| marks(&t["inputSchema"]).is_some());
        }
        Ok(out)
    }

    fn call(&mut self, name: &str, args: Value) -> Result<Value, Bad> {
        let mut more = vec![];
        if self.is_modern() && matches!(self.road, Road::Web { .. }) {
            // Vài tham số phải chép thêm ra header, và chỉ bản giới thiệu đầy đủ mới nói là tham số nào.
            let all = self.list()?;
            let tool = all.iter().find(|t| t["name"] == name).ok_or_else(gone)?;
            more.push(("Mcp-Name".into(), plain(name)));
            for (path, head) in marks(&tool["inputSchema"]).unwrap_or_default() {
                let value = match args.pointer(&path) {
                    Some(Value::String(s)) => plain(s),
                    Some(v @ (Value::Bool(_) | Value::Number(_))) => v.to_string(),
                    _ => continue,
                };
                more.push((format!("Mcp-Param-{head}"), value));
            }
        }
        self.ask("tools/call", json!({"name": name, "arguments": args}), &more, WORK)
    }
}

fn gone() -> Bad {
    Bad::Said { code: -32602, why: t!("công cụ này không còn nữa").into(), can: vec![] }
}

fn me() -> Value {
    json!({"name": "BlitzBlitz", "version": env!("CARGO_PKG_VERSION")})
}

fn versions(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect()
}

/// Kết quả hoặc lỗi nằm trong một câu JSON-RPC.
fn verdict(v: &mut Value) -> Result<Value, Bad> {
    let wrong = &v["error"];
    if wrong.is_object() {
        let why = wrong["message"].as_str().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
        return Err(Bad::Said { code: wrong["code"].as_i64().unwrap_or_default(), why: cut(&why, 160), can: versions(&wrong["data"]["supported"]) });
    }
    match v["result"].take() {
        found @ Value::Object(_) => Ok(found),
        _ => Err(Bad::Odd),
    }
}

fn read(got: &Got, id: u64) -> Result<Value, Bad> {
    if matches!(got.status, 401 | 403) {
        return Err(Bad::Locked);
    }
    let fine = (200..300).contains(&got.status);
    let one = in_events(&got.body, id).or_else(|| serde_json::from_slice::<Value>(&got.body).ok());
    // Câu lỗi có thể không mang số, khi bên kia chưa đọc nổi câu hỏi.
    match one.filter(|v| v["id"] == id || !fine && v["error"].is_object()) {
        Some(mut v) => verdict(&mut v),
        None if got.status >= 500 => Err(Bad::Down),
        None => Err(Bad::Odd),
    }
}

/// Câu trả lời số `id` trong một dòng sự kiện (SSE).
fn in_events(body: &[u8], id: u64) -> Option<Value> {
    let text = String::from_utf8_lossy(body).replace("\r\n", "\n");
    text.split("\n\n").find_map(|event| {
        let data: Vec<&str> = event.lines().filter_map(|l| l.strip_prefix("data:")).map(|l| l.strip_prefix(' ').unwrap_or(l)).collect();
        serde_json::from_str::<Value>(&data.join("\n")).ok().filter(|v| v["id"] == id && v["method"].is_null())
    })
}

/// Chữ đặt được vào header. Chữ có dấu, hay có dấu cách ở hai đầu, thì gói lại theo cách của giao thức.
fn plain(s: &str) -> String {
    let safe = s.bytes().all(|b| (b' '..=b'~').contains(&b)) && s.trim() == s && !(s.starts_with("=?base64?") && s.ends_with("?="));
    if safe { s.into() } else { format!("=?base64?{}?=", BASE64.encode(s.as_bytes())) }
}

/// Những tham số phải chép ra header: chỗ của nó trong phần tham số (JSON Pointer), và tên header. `None` là ghi sai luật.
fn marks(shape: &Value) -> Option<Vec<(String, String)>> {
    const KEY: &str = "x-mcp-header";
    fn all(v: &Value) -> usize {
        match v {
            Value::Object(o) => o.iter().map(|(k, v)| usize::from(k == KEY) + all(v)).sum(),
            Value::Array(a) => a.iter().map(all).sum(),
            _ => 0,
        }
    }
    fn walk(v: &Value, at: &str, out: &mut Vec<(String, String)>) -> bool {
        v["properties"].as_object().into_iter().flatten().all(|(name, v)| {
            let at = format!("{at}/{}", name.replace('~', "~0").replace('/', "~1"));
            if let Some(head) = v.get(KEY) {
                let token = |c: char| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c);
                let Some(head) = head.as_str().filter(|h| !h.is_empty() && h.chars().all(token)) else { return false };
                let simple = matches!(v["type"].as_str(), Some("string" | "integer" | "boolean"));
                if !simple || out.iter().any(|(_, h)| h.eq_ignore_ascii_case(head)) {
                    return false;
                }
                out.push((at.clone(), head.to_owned()));
            }
            walk(v, &at, out)
        })
    }
    let mut out = vec![];
    (walk(shape, "", &mut out) && all(shape) == out.len()).then_some(out)
}

// ---- Công cụ và kết quả, rút gọn cho AI

fn tool(v: &Value) -> Option<LinkTool> {
    let name = v["name"].as_str().filter(|n| !n.is_empty() && n.len() <= 128)?;
    let note = v["description"].as_str().or(v["title"].as_str()).unwrap_or_default();
    let shape = &v["inputSchema"];
    // Bớt dần cho tới khi đủ ngắn: bỏ lời giải thích, rồi bỏ những tầng bên trong.
    let small = [(true, 5), (false, 5), (false, 1)].map(|(notes, deep)| slim(shape, shape, notes, deep).to_string());
    Some(LinkTool {
        name: name.into(),
        note: cut(&note.split_whitespace().collect::<Vec<_>>().join(" "), 300),
        shape: small.into_iter().find(|s| s.len() <= SHAPE).unwrap_or_else(|| r#"{"type":"object"}"#.into()),
        reads: v["annotations"]["readOnlyHint"] == true,
    })
}

/// Phần của JSON Schema mà AI cần để điền tham số.
fn slim(v: &Value, root: &Value, notes: bool, deep: usize) -> Value {
    let v = v["$ref"].as_str().and_then(|r| root.pointer(r.strip_prefix('#')?)).unwrap_or(v);
    let mut out = Map::new();
    for key in ["type", "enum", "const", "format", "required"] {
        out.extend(v.get(key).map(|x| (key.to_owned(), x.clone())));
    }
    if notes && let Some(note) = v["description"].as_str() {
        out.insert("description".into(), json!(cut(note, 120)));
    }
    if deep > 0 {
        let next = |v: &Value| slim(v, root, notes, deep - 1);
        if let Some(props) = v["properties"].as_object() {
            out.insert("properties".into(), props.iter().map(|(k, v)| (k.clone(), next(v))).collect());
        }
        out.extend(v.get("items").map(|x| ("items".to_owned(), next(x))));
        for key in ["anyOf", "oneOf", "allOf"] {
            out.extend(v[key].as_array().map(|all| (key.to_owned(), all.iter().map(next).collect())));
        }
    }
    Value::Object(out)
}

fn words(v: &Value) -> Result<String, Oops> {
    if v["resultType"] == "input_required" {
        return Err(Oops(t!("Công cụ này còn hỏi thêm thông tin, mà app chưa trả lời giúp bạn được.").into()));
    }
    let parts = v["content"].as_array().into_iter().flatten().filter_map(|c| match c["type"].as_str()? {
        "text" => c["text"].as_str().map(str::to_owned),
        "resource" => c["resource"]["text"].as_str().or(c["resource"]["uri"].as_str()).map(str::to_owned),
        "resource_link" => c["uri"].as_str().map(str::to_owned),
        other => Some(format!("[{other}]")),
    });
    let mut text = parts.collect::<Vec<_>>().join("\n");
    if text.trim().is_empty() && !v["structuredContent"].is_null() {
        text = v["structuredContent"].to_string();
    }
    if v["isError"] == true {
        let why = cut(text.trim(), 300);
        return Err(Oops(t!("Hệ thống này báo lỗi: {why}", why)));
    }
    Ok(cut(text.trim(), RESULT))
}

// ---- Chương trình trên máy này, nói chuyện qua stdin và stdout, mỗi dòng một câu

struct Program {
    child: Child,
    tree: Option<Tree>,
    to: Option<Sender<Vec<u8>>>,
    from: Receiver<Vec<u8>>,
}

impl Program {
    fn open(line: &str, env: &str) -> Result<Self, Bad> {
        let mut cmd = shell(line.trim());
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).current_dir(std::env::temp_dir());
        cmd.envs(env.split_whitespace().filter_map(|pair| pair.split_once('=')).filter(|(name, _)| !name.is_empty()));
        hide(&mut cmd);
        let mut child = cmd.spawn().map_err(|_| Bad::Closed)?;
        let tree = Some(Tree::of(&child));
        let (stdin, stdout) = (child.stdin.take(), child.stdout.take());

        // Ghi ở luồng riêng: chương trình không chịu đọc thì app cũng không đứng theo. Hết người gửi thì stdin đóng.
        let (to, inbox) = channel::<Vec<u8>>();
        thread::spawn(move || {
            let Some(mut stdin) = stdin else { return };
            for line in inbox {
                if stdin.write_all(&line).and_then(|()| stdin.flush()).is_err() {
                    return;
                }
            }
        });
        let (outbox, from) = sync_channel(64);
        thread::spawn(move || {
            let Some(mut stdout) = stdout.map(BufReader::new) else { return };
            loop {
                let mut line = vec![];
                match stdout.by_ref().take(8 << 20).read_until(b'\n', &mut line) {
                    Ok(1..) if outbox.send(line).is_ok() => {}
                    _ => return,
                }
            }
        });
        Ok(Program { child, tree, to: Some(to), from })
    }

    fn write(&self, body: &Value) -> Result<(), Bad> {
        let line = format!("{body}\n").into_bytes();
        self.to.as_ref().and_then(|to| to.send(line).ok()).ok_or(Bad::Closed)
    }

    fn ask(&self, body: &Value, id: u64, limit: Duration, stop: &Stop) -> Result<Value, Bad> {
        self.write(body)?;
        let end = Instant::now() + limit;
        loop {
            if stop.is_on() {
                return Err(Bad::Cut(Cut::Stopped));
            }
            if Instant::now() > end {
                return Err(Bad::Cut(Cut::Late));
            }
            let line = match self.from.recv_timeout(Duration::from_millis(50)) {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return Err(Bad::Closed),
            };
            // Vài chương trình lỡ in chữ khác ra stdout: bỏ qua.
            let Ok(mut v) = serde_json::from_slice::<Value>(&line) else { continue };
            if v["method"].is_string() {
                // Đời cũ được hỏi ngược lại app. App chỉ biết trả lời là vẫn còn đây.
                let answer = match v["method"] == "ping" {
                    true => json!({"jsonrpc": "2.0", "id": v["id"], "result": {}}),
                    false => json!({"jsonrpc": "2.0", "id": v["id"], "error": {"code": -32601, "message": "Method not found"}}),
                };
                if !v["id"].is_null() {
                    self.write(&answer)?;
                }
            } else if v["id"] == id || v["result"]["supportedVersions"].is_array() {
                return verdict(&mut v);
            }
        }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        // Đóng stdin là lời mời tắt. Chương trình không tự tắt thì dừng nó, cùng mọi thứ nó đã mở.
        self.to = None;
        let end = Instant::now() + Duration::from_millis(500);
        while Instant::now() < end && matches!(self.child.try_wait(), Ok(None)) {
            thread::sleep(Duration::from_millis(20));
        }
        if let Some(tree) = self.tree.take() {
            tree.end(&mut self.child);
        }
    }
}

/// Chạy đúng dòng lệnh người dùng đã gõ, như trong cửa sổ dòng lệnh: `npx` và `uvx` trên Windows là file .cmd.
#[cfg(windows)]
fn shell(line: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("cmd");
    cmd.raw_arg(format!("/d /s /c \"{line}\""));
    cmd
}

#[cfg(not(windows))]
fn shell(line: &str) -> Command {
    let mut cmd = Command::new("sh");
    cmd.args(["-c", line]);
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::stand_in::serve;

    const TOOL: &str = r#"{"name":"tìm","description":"Tìm  một thẻ","annotations":{"readOnlyHint":true},
        "inputSchema":{"type":"object","properties":{"q":{"type":"string","x-mcp-header":"Tu-Khoa"}},"required":["q"]}}"#;

    fn said(id: u64, result: &str) -> String {
        format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)
    }

    fn list(id: u64) -> String {
        said(id, &format!(r#"{{"tools":[{TOOL}]}}"#))
    }

    fn link(at: &str) -> Link {
        let tools = vec![LinkTool { name: "tìm".into(), ..LinkTool::default() }];
        Link { id: "l".into(), name: "Kho thẻ".into(), at: at.into(), on: true, tools }
    }

    fn call(args: &str) -> LinkCall {
        LinkCall { link: "l".into(), tool: "tìm".into(), args: args.into() }
    }

    #[test]
    fn a_new_server_gets_everything_in_each_question() {
        let hello = said(1, r#"{"resultType":"complete","supportedVersions":["2026-07-28"],"capabilities":{"tools":{}}}"#);
        let done = format!("event: message\ndata: {}\n\n", said(3, r#"{"content":[{"type":"text","text":"Thẻ số 1"}]}"#));
        let s = serve(&[(200, "", &hello), (200, "", &list(2)), (200, "Content-Type: text/event-stream\r\n", &done)]);
        let got = use_tool(&link(&s.url), Some("ma-thu"), &call(r#"{"q":"cà phê"}"#), &Stop::new());
        assert_eq!(got, Ok("Thẻ số 1".into()));
        assert_eq!(s.count(), 3);
        for n in 0..3 {
            let heard = s.nth(n);
            assert!(heard.head.contains("mcp-protocol-version: 2026-07-28") && heard.head.contains("authorization: bearer ma-thu"));
            assert!(heard.body.contains("io.modelcontextprotocol/protocolVersion"));
        }
        let head = s.nth(2).head;
        assert!(head.contains("mcp-method: tools/call") && head.contains("mcp-name: =?base64?") && head.contains("mcp-param-tu-khoa: =?base64?"));
    }

    #[test]
    fn an_old_server_is_greeted_first_and_its_session_is_kept() {
        let hello = said(2, r#"{"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"x","version":"1"}}"#);
        let s = serve(&[(400, "", "Bad Request: no session"), (200, "Mcp-Session-Id: phien-1\r\n", &hello), (202, "", ""), (200, "", &list(3))]);
        let got = tools(&s.url, None, &Stop::new()).unwrap();
        assert_eq!((got[0].name.as_str(), got[0].note.as_str(), got[0].reads), ("tìm", "Tìm một thẻ", true));
        assert!(got[0].shape.contains(r#""q""#) && !got[0].shape.contains("x-mcp-header"));
        assert!(s.nth(1).body.contains("initialize") && s.nth(2).body.contains("notifications/initialized"));
        assert!(s.nth(3).head.contains("mcp-session-id: phien-1") && s.nth(3).head.contains("mcp-protocol-version: 2025-06-18"));
        assert!(!s.nth(3).body.contains("_meta"));
    }

    #[test]
    fn what_goes_wrong_is_said_in_words() {
        let why = |at: &str| tools(at, None, &Stop::new()).unwrap_err().0;
        assert!(why("http://example.com/mcp").contains("https://"));
        assert!(why(&serve(&[(401, "", "")]).url).contains("mã truy cập"));
        assert!(why(&serve(&[(200, "", "<html>chào</html>")]).url).contains("MCP"));
        let refused = r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32022,"message":"x","data":{"supported":["2030-01-01"]}}}"#;
        let s = serve(&[(400, "", refused)]);
        assert!(why(&s.url).contains("MCP"));
        assert_eq!(s.count(), 1);
        // Công cụ không có trong danh sách người dùng đã xem thì không được gọi.
        let other = LinkCall { tool: "xóa hết".into(), ..call("{}") };
        assert!(use_tool(&link("https://example.com"), None, &other, &Stop::new()).is_err());
        assert!(use_tool(&link("https://example.com"), None, &call("[]"), &Stop::new()).is_err());
    }

    #[test]
    fn header_marks_follow_the_rules() {
        let shape = |props: Value| json!({"type": "object", "properties": props});
        let deep = shape(json!({"a": {"type": "object", "properties": {"b/c": {"type": "integer", "x-mcp-header": "B"}}}}));
        assert_eq!(marks(&deep), Some(vec![("/a/b~1c".into(), "B".into())]));
        assert_eq!(marks(&json!({"type": "object"})), Some(vec![]));
        for bad in [
            shape(json!({"a": {"type": "number", "x-mcp-header": "A"}})),
            shape(json!({"a": {"type": "string", "x-mcp-header": "A b"}})),
            shape(json!({"a": {"type": "string", "x-mcp-header": "A"}, "b": {"type": "string", "x-mcp-header": "a"}})),
            shape(json!({"a": {"type": "array", "items": {"type": "string", "x-mcp-header": "A"}}})),
        ] {
            assert_eq!(marks(&bad), None, "{bad}");
        }
        assert_eq!((plain("us-west1"), plain(" x ")), ("us-west1".into(), "=?base64?IHgg?=".into()));
    }

    #[test]
    fn long_shapes_are_cut_but_stay_real_json() {
        let props: Map<String, Value> = (0..30).map(|n| (format!("o{n}"), json!({"type": "string", "description": "dài ".repeat(40)}))).collect();
        let got = tool(&json!({"name": "a", "description": "x ".repeat(400), "inputSchema": {"type": "object", "properties": props}})).unwrap();
        assert!(got.shape.len() <= SHAPE && got.note.chars().count() == 300 && !got.reads);
        assert!(serde_json::from_str::<Value>(&got.shape).unwrap()["properties"]["o29"]["type"] == "string");
        let link = json!({"type": "object", "properties": {"p": {"$ref": "#/$defs/P"}}, "$defs": {"P": {"type": "integer"}}});
        assert_eq!(slim(&link, &link, true, 5)["properties"]["p"], json!({"type": "integer"}));
    }

    #[test]
    fn results_become_words() {
        let all = json!({"content": [{"type": "text", "text": "một"}, {"type": "image", "data": "…"}, {"type": "resource_link", "uri": "file:///a"}]});
        assert_eq!(words(&all).unwrap(), "một\n[image]\nfile:///a");
        assert_eq!(words(&json!({"content": [], "structuredContent": {"n": 1}})).unwrap(), r#"{"n":1}"#);
        assert!(words(&json!({"content": [{"type": "text", "text": "hết chỗ"}], "isError": true})).unwrap_err().0.contains("hết chỗ"));
        assert!(words(&json!({"resultType": "input_required"})).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn a_program_on_this_machine_is_spoken_to_line_by_line() {
        let file = crate::temp("mcp").join("may.ps1");
        let script = [
            "$in = [Console]::In",
            "[void]$in.ReadLine()",
            "'chu lac'",
            r#"'{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"khong biet"}}'"#,
            "[void]$in.ReadLine()",
            r#"'{"jsonrpc":"2.0","id":2,"result":{"protocolVersion":"2024-11-05"}}'"#,
            "[void]$in.ReadLine()",
            "[void]$in.ReadLine()",
            r#"'{"jsonrpc":"2.0","id":3,"result":{"tools":[{"name":"' + $env:TEN_THU + '"}]}}'"#,
            "[void]$in.ReadLine()",
        ];
        std::fs::write(&file, script.join("\r\n")).unwrap();
        let line = format!("powershell -NoProfile -ExecutionPolicy Bypass -File \"{}\"", file.display());
        let got = tools(&line, Some("TEN_THU=doc"), &Stop::new()).unwrap();
        assert_eq!(got.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["doc"]);
        assert!(tools("khong-co-lenh-nay-dau", None, &Stop::new()).unwrap_err().0.contains("Không mở được"));
    }
}
