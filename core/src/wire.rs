//! Những gì giao diện và phần nền nói với nhau.
//!
//! Hai bên cùng giữ một [`Data`](crate::Data) và cùng gọi các hàm trong crate này, nên chỉ cần gửi các ô đã đổi.

use crate::{Lang, t};
use crate::act::{Action, Refused, Reply};
use crate::ledger::{Stored, Touched};
use crate::model::*;
use crate::time::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Toàn bộ dữ liệu lúc mở cửa sổ.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub device: Id,
    pub stored: Vec<Stored>,
    pub local: Local,
    /// Dữ liệu riêng của máy về từng Project: id và đường dẫn Linked folder.
    pub paths: Vec<(Id, String)>,
    /// Xem [`Done::rev`].
    pub rev: u64,
    /// Điều cần nói ngay lúc mở, ví dụ dữ liệu hỏng nên đã lấy lại bản sao lưu.
    pub note: Option<String>,
}

/// Kết quả của một Action.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Done {
    /// Số thứ tự của lần đổi trên máy này. Câu trả lời và tin báo đi hai đường nên có thể tới sai thứ tự: bản ghi
    /// nào đã nhận ở số lớn hơn thì bỏ qua tin có số nhỏ hơn.
    pub rev: u64,
    pub touched: Vec<Touched>,
    pub reply: Reply,
}

/// Cài đặt chỉ của máy này, không đồng bộ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Local {
    /// Bản lưu này đã nhận những mặc định đổi về sau tới đâu, xem [`Local::upgraded`]. Bản lưu của app cũ không có ô
    /// này nên đọc ra 0.
    #[serde(default)]
    pub version: u8,
    /// Ngôn ngữ ở màn chào, đổi được ngay tại đó. Mặc định là tiếng Anh, vì app cho cả người ngoài Việt Nam. Qua màn chào
    /// rồi thì theo [`Prefs::lang`], chung cho mọi máy. Xem [`crate::Data::lang`].
    pub first_lang: Lang,
    /// Mở cùng Windows.
    pub boot: bool,
    /// Đóng cửa sổ thì vẫn chạy ngầm.
    pub tray: bool,
    /// App được tự bật thứ gì đó lên desktop: thẻ nhắc, câu báo hết Pomodoro, câu báo hũ quà đầy, Zét rủ nghỉ. Tắt thì
    /// thẻ nhắc chỉ hiện trong cửa sổ chính và chỉ còn tiếng, để lúc họp hay chia sẻ màn hình không ai thấy. Mỗi máy một
    /// kiểu, nên không nằm trong Prefs.
    pub popup: bool,
    /// Trên Android: vẫn nối với các máy khác khi app đã đóng, để thông báo và widget không đứng lại ở lúc cũ.
    pub nonstop: bool,
    /// Có bản mới của app thì tự tải về sẵn. Cài thì luôn đợi người dùng bấm.
    pub auto_update: bool,
    /// Trên Android, ở mặt vẽ của Board: chỉ bút mới vẽ, ngón tay để di chuyển. `None` là chưa thấy bút chạm mặt vẽ lần
    /// nào; lần đầu thấy thì app tự bật.
    pub pen_only: Option<bool>,
    /// Người dùng đã kéo thẻ nhắc đang hiện đi đâu: lời nhắc nào (id và giờ tới), và góc trên trái (px thật của màn hình).
    /// Lời nhắc khác thì vẫn nảy lên ở góc phải dưới. Lời nhắc này xong thì phần giao diện xóa đi.
    pub card_at: Option<(Id, Millis, (i32, i32))>,
    /// Icon của app trên máy này, trống là icon gốc. Hỏi qua [`crate::shop::app_icon`], vì món đã trả lại thì không dùng được
    /// nữa.
    pub icon: String,
    pub keys: Keys,
    pub bar: Bar,
    pub widgets: Vec<Widget>,
    /// Widget đang bật từ trước khi nó thành món bán trong Shop. Chúng vẫn là của người dùng, xem [`crate::shop::has_widget`].
    #[serde(default)]
    pub given: Vec<WidgetKind>,
    /// Ghi chú dán nào đang ghim ra desktop, và chỗ đứng của nó (px thật của màn hình).
    pub pins: BTreeMap<Id, (i32, i32)>,
    /// Ghi chú nào trong `pins` đang nép vào mép màn hình, và mép nào. Xem [`Widget::edge`].
    pub edges: BTreeMap<Id, Edge>,
    /// Cỡ của những ghi chú dán đã được kéo đổi cỡ: rộng và cao, px giao diện. Không có ở đây thì tờ giấy tự cao theo chữ.
    /// Cất ghi chú vào thanh thì cỡ vẫn được nhớ.
    pub sizes: BTreeMap<Id, (f64, f64)>,
    pub ai: AiKind,
    pub api: ApiSet,
    /// Cho hệ thống khác trên máy này gọi vào app qua MCP.
    pub mcp: bool,
    /// Những hệ thống ngoài mà Zét dùng được qua MCP.
    pub links: Vec<Link>,
    pub mic: String,
    /// Những tiếng mà gói nghe trên máy này cần hiểu, theo mã trong [`crate::tongue`].
    pub tongues: Vec<String>,
    pub backup: bool,
    /// Trống là thư mục mặc định cạnh dữ liệu của app.
    pub backup_dir: String,
    pub backup_at: Option<Millis>,
    /// Kệ thả file, cái mới thả đứng trước.
    pub shelf: Vec<Shelved>,
    /// Âm nền đang bật những tiếng nào. Widget đó có thể hiện ở nhiều cửa sổ cùng lúc, nên cả máy dùng chung danh sách này.
    /// Mở app lên thì nó được xóa: không tiếng nào tự kêu lại.
    pub airs: Vec<Air>,
    /// Các tài khoản của widget Mã xác thực. Chỉ phần nền đổi danh sách này, vì mỗi dòng đi cùng một khóa trong kho mật
    /// khẩu của máy; cửa sổ nào gửi lên bản khác thì bị bỏ qua.
    pub codes: Vec<CodeAccount>,
}

/// Một tài khoản có mã xác thực hai lớp. Khóa của nó không bao giờ nằm ở đây, xem `docs/adr/0011`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CodeAccount {
    /// Số ngẫu nhiên, cũng là tên của khóa trong kho mật khẩu.
    pub id: Id,
    /// Trang web hay app, như "GitHub". Có thể trống.
    pub issuer: String,
    /// Tên đăng nhập ở nơi đó. Có thể trống.
    pub name: String,
    pub digits: u32,
}

impl CodeAccount {
    /// Dòng chữ to, và dòng chữ nhỏ bên dưới nếu có.
    pub fn title(&self) -> (&str, Option<&str>) {
        match (self.issuer.as_str(), self.name.as_str()) {
            ("", name) => (name, None),
            (issuer, "") => (issuer, None),
            (issuer, name) => (issuer, Some(name)),
        }
    }
}

/// Mã của một tài khoản, vừa tính xong.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct CodeNow {
    pub code: String,
    /// Lúc mã hết hạn, và cả đời của một mã dài bao nhiêu.
    pub until: Millis,
    pub whole: Millis,
    /// Đã chép được vào clipboard chưa.
    pub copied: bool,
}

/// Kết quả một lần thêm tài khoản. Một mã QR chuyển tài khoản có thể mang theo nhiều tài khoản.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CodesAdded {
    pub names: Vec<String>,
    /// Số tài khoản đã có sẵn trong app nên không thêm lần nữa.
    pub had: usize,
    /// Số tài khoản thuộc loại app không tính mã được.
    pub skipped: usize,
    /// Gói chuyển này được chia thành mấy mã QR.
    pub parts: usize,
}

/// Một file nằm trên kệ. App giữ một bản chép của nó, file gốc không bị đụng tới.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shelved {
    pub media: Id,
    pub name: String,
    pub at: Millis,
}

impl Default for Local {
    fn default() -> Self {
        Self {
            version: Self::VERSION,
            first_lang: Lang::En,
            boot: true,
            tray: true,
            popup: true,
            nonstop: true,
            auto_update: true,
            pen_only: None,
            card_at: None,
            icon: String::new(),
            keys: Keys::default(),
            bar: Bar::default(),
            widgets: WidgetKind::ALL.map(Widget::new).into(),
            given: Vec::new(),
            pins: BTreeMap::new(),
            edges: BTreeMap::new(),
            sizes: BTreeMap::new(),
            ai: AiKind::Codex,
            api: ApiSet::default(),
            mcp: false,
            links: Vec::new(),
            mic: String::new(),
            tongues: vec![crate::tongue::FIRST.into()],
            backup: true,
            backup_dir: String::new(),
            backup_at: None,
            shelf: Vec::new(),
            airs: Vec::new(),
            codes: Vec::new(),
        }
    }
}

impl Local {
    const VERSION: u8 = 3;

    /// Đưa bản lưu của app cũ về mặc định mới, mỗi thứ đúng một lần. Sau đó người dùng chọn sao thì giữ nguyên vậy. Gọi mỗi
    /// khi mở app, nên ở đây cũng bỏ những gì chỉ đúng cho lần chạy trước.
    pub fn upgraded(mut self) -> Self {
        if self.version < 1 {
            // Trước đây Zét tự đứng sẵn trên desktop chứ không phải do người dùng bật.
            for zet in self.widgets.iter_mut().filter(|w| w.kind == WidgetKind::Zet) {
                *zet = Widget { on: false, at: None, ..zet.clone() };
            }
        }
        // Bản nháp đã có một dạng 2, chỉ tính bốn widget đem bán đầu tiên.
        if self.version < 3 {
            let on = |kind: &WidgetKind| self.widgets.iter().any(|w| w.kind == *kind && w.on);
            self.given = crate::shop::WIDGETS.iter().map(|w| w.0).filter(on).collect();
        }
        self.airs.clear();
        self.version = Self::VERSION;
        self
    }

    /// Đổi một widget, kể cả khi bản lưu của app cũ chưa có loại đó.
    pub fn change(&mut self, kind: WidgetKind, f: impl FnOnce(&mut Widget)) {
        match self.widgets.iter_mut().find(|w| w.kind == kind) {
            Some(w) => f(w),
            None => {
                let mut fresh = Widget::new(kind);
                f(&mut fresh);
                self.widgets.push(fresh);
            }
        }
    }

    /// Cài đặt của một widget. Bản lưu của app cũ chưa có loại đó thì lấy mặc định.
    pub fn widget(&self, kind: WidgetKind) -> Widget {
        self.widgets.iter().find(|w| w.kind == kind).cloned().unwrap_or_else(|| Widget::new(kind))
    }
}

/// Phím tắt, viết kiểu `Ctrl Alt N`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keys {
    pub add: String,
    pub voice: String,
    pub bar: String,
    pub note: String,
    /// Thêm task khi đang ở màn Tasks.
    pub inadd: String,
    pub find: String,
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            add: "Ctrl Alt N".into(),
            voice: "Ctrl Alt M".into(),
            bar: "Ctrl Alt W".into(),
            note: "Ctrl Alt G".into(),
            inadd: "N".into(),
            find: "Ctrl K".into(),
        }
    }
}

/// AI nào trả lời. Chỉ người dùng đổi: app không bao giờ tự xoay sang API, vì API có thể mất tiền.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AiKind {
    /// ChatGPT qua Codex.
    #[default]
    Codex,
    Claude,
    /// Máy chủ trong [`ApiSet`].
    Api,
}

impl AiKind {
    /// Công cụ trên máy đứng sau AI này. `None` là gọi thẳng API.
    pub fn tool(self) -> Option<AiTool> {
        match self {
            AiKind::Codex => Some(AiTool::Codex),
            AiKind::Claude => Some(AiTool::Claude),
            AiKind::Api => None,
        }
    }
}

/// Công cụ dòng lệnh chạy bằng gói tháng của người dùng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AiTool {
    Codex,
    Claude,
}

impl From<AiTool> for AiKind {
    fn from(tool: AiTool) -> AiKind {
        match tool {
            AiTool::Codex => AiKind::Codex,
            AiTool::Claude => AiKind::Claude,
        }
    }
}

/// Máy chủ AI gọi thẳng bằng API kiểu OpenAI, như OpenRouter. Khóa không nằm ở đây mà ở nơi cất khóa của máy
/// (`shell/src/vault.rs`), để không lọt vào bản sao lưu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiSet {
    /// Địa chỉ gốc, phần đứng trước `/chat/completions`.
    pub base: String,
    pub model: AiModel,
    /// Model đổi giọng nói thành chữ.
    pub ear: AiModel,
    /// Nghe bằng máy chủ này thay cho gói nghe trên máy.
    pub hears: bool,
}

impl ApiSet {
    pub const OPENROUTER: &str = "https://openrouter.ai/api/v1";

    /// Model sẵn có khi vừa chọn máy chủ này. OpenRouter thì trả lời bằng model miễn phí, và nghe bằng model đúng nhất với
    /// câu nói lẫn Việt và Anh (ADR 0007). Máy chủ khác thì người dùng tự chọn.
    pub fn at(base: &str) -> ApiSet {
        let base = tidy_base(base);
        if !is_openrouter(&base) {
            return ApiSet { base, model: AiModel::default(), ear: AiModel::default(), hears: false };
        }
        let model = AiModel { id: "openrouter/free".into(), name: "Free Models Router".into(), price: Price::Free };
        ApiSet { base, model, ear: AiModel::ears()[0].clone(), hears: false }
    }

    /// Tên để gọi máy chủ này: "OpenRouter", "api.groq.com".
    pub fn name(&self) -> String {
        if is_openrouter(&self.base) {
            return "OpenRouter".into();
        }
        origin(&self.base).and_then(|o| o.split_once("://").map(|(_, host)| host.to_owned())).unwrap_or_else(|| "API".into())
    }
}

impl Default for ApiSet {
    fn default() -> Self {
        ApiSet::at(Self::OPENROUTER)
    }
}

pub fn is_openrouter(base: &str) -> bool {
    origin(base).as_deref() == Some("https://openrouter.ai")
}

/// Địa chỉ gốc của API từ thứ người dùng dán vào, kể cả khi họ dán cả đường dẫn của một lệnh.
pub fn tidy_base(typed: &str) -> String {
    let base = typed.trim().trim_end_matches('/');
    base.strip_suffix("/chat/completions").unwrap_or(base).trim_end_matches('/').into()
}

/// Gốc của một địa chỉ, như `https://openrouter.ai`. Khóa được cất theo gốc này, nên đổi sang máy chủ khác thì khóa cũ
/// không bao giờ đi theo. `None` là địa chỉ không gửi khóa tới được: không mã hóa mà cũng không ở ngay trên máy này.
pub fn origin(url: &str) -> Option<String> {
    let (scheme, rest) = url.trim().split_once("://")?;
    let (scheme, host) = (scheme.to_lowercase(), rest.split(['/', '?', '#', '\\']).next()?.to_lowercase());
    let clean = host.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '[')
        && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'));
    let safe = scheme == "https" || scheme == "http" && is_here(&host);
    (clean && safe).then(|| format!("{scheme}://{host}"))
}

/// Máy chủ chạy ngay trên máy này, như Ollama hay LM Studio.
pub fn is_near(url: &str) -> bool {
    origin(url).and_then(|o| o.split_once("://").map(|(_, host)| is_here(host))).unwrap_or_default()
}

fn is_here(host: &str) -> bool {
    let name = if host.starts_with('[') { host.split_inclusive(']').next() } else { host.split(':').next() };
    matches!(name, Some("localhost" | "127.0.0.1" | "[::1]"))
}

/// Một model của máy chủ API.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiModel {
    pub id: String,
    pub name: String,
    /// Giá lúc người dùng chọn, để Cài đặt luôn nói rõ thứ đang dùng có tốn tiền không.
    pub price: Price,
}

impl AiModel {
    /// Những model nghe trên OpenRouter đáng chọn cho người nói lẫn Việt và Anh, nên dùng trước đứng trước. OpenRouter ghi giá của loại
    /// này không cùng một đơn vị, nên giá mỗi giờ ở đây được đổi tay (ADR 0007).
    pub fn ears() -> Vec<AiModel> {
        let ear = |id: &str, name: &str, hour: f64| AiModel { id: id.into(), name: name.into(), price: Price::Hour(hour) };
        vec![
            ear("microsoft/mai-transcribe-2.5", "MAI-Transcribe 2.5", 0.1),
            ear("cohere/transcribe-2", "Cohere Transcribe 2", 0.09),
            ear("qwen/qwen3-asr-1.7b", "Qwen3-ASR 1.7B", 0.027),
        ]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Price {
    /// Máy chủ không nói giá, nên coi như có thể mất tiền.
    #[default]
    Unknown,
    Free,
    /// Đô la cho một triệu token gửi đi, và một triệu token nhận về.
    Tokens(f64, f64),
    /// Đô la cho một giờ nói.
    Hour(f64),
}

/// Tiền đã trả cho API trong một tháng, theo số mà máy chủ báo sau mỗi lần gọi. Chỉ tính những lần gọi từ máy này.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spent {
    /// `2026-12`.
    pub month: String,
    pub dollars: f64,
    /// Số giây đã nghe.
    pub heard: f64,
}

/// Một hệ thống ngoài nói chuyện được qua MCP. Mã truy cập của nó cũng nằm ở kho mật khẩu của Windows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Link {
    pub id: Id,
    pub name: String,
    /// Địa chỉ web, hoặc lệnh mở một chương trình trên máy này.
    pub at: String,
    pub on: bool,
    /// Chép lại lúc người dùng thêm hoặc bấm "Đọc lại", nên hệ thống kia không lặng lẽ đổi được lời giới thiệu.
    pub tools: Vec<LinkTool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LinkTool {
    pub name: String,
    pub note: String,
    /// JSON Schema của phần tham số, để nguyên dạng chữ.
    pub shape: String,
    /// Hệ thống kia nói công cụ này chỉ đọc. Công cụ khác thì Zét phải hỏi trước mỗi lần dùng.
    pub reads: bool,
}

/// Một lần dùng công cụ của hệ thống ngoài.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LinkCall {
    /// Id của [`Link`].
    pub link: Id,
    pub tool: String,
    /// Tham số, một object JSON ở dạng chữ.
    pub args: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Corner {
    #[default]
    Tl,
    Tr,
    Bl,
    Br,
}

impl Corner {
    pub fn is_right(self) -> bool {
        matches!(self, Corner::Tr | Corner::Br)
    }

    pub fn is_bottom(self) -> bool {
        matches!(self, Corner::Bl | Corner::Br)
    }
}

/// Một mép của màn hình.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

impl Edge {
    pub const ALL: [Edge; 4] = [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom];

    pub fn as_str(self) -> &'static str {
        match self {
            Edge::Left => "left",
            Edge::Right => "right",
            Edge::Top => "top",
            Edge::Bottom => "bottom",
        }
    }

    /// Mép dựng đứng: thứ nép vào đó dời lên xuống được.
    pub fn is_side(self) -> bool {
        matches!(self, Edge::Left | Edge::Right)
    }
}

/// Thanh widget mở từ góc màn hình.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub on: bool,
    pub corner: Corner,
    /// Giữ chuột ở góc bao lâu thì mở.
    pub wait: Millis,
    pub all_screens: bool,
    /// Không mở khi có app toàn màn hình.
    pub skip_full: bool,
    /// Đang khóa để giữ mở.
    pub keep: bool,
    /// Thứ tự các widget trong thanh sau khi người dùng xếp lại. Trống là thứ tự gốc. Đọc qua [`Bar::line`].
    pub order: Vec<WidgetKind>,
}

impl Default for Bar {
    fn default() -> Self {
        Self { on: true, corner: Corner::Tl, wait: 300, all_screens: true, skip_full: true, keep: false, order: Vec::new() }
    }
}

impl Bar {
    /// Mọi widget nằm được trong thanh, từ trên xuống, kể cả cái đang tắt: bật lại thì nó về đúng chỗ cũ. Widget chưa có
    /// trong lần xếp gần nhất thì đứng ngay sau hàng xóm của nó ở thứ tự gốc.
    pub fn line(&self) -> Vec<WidgetKind> {
        let mut line = self.order.clone();
        let mut next = 0;
        for kind in WidgetKind::bar_line() {
            let at = line.iter().position(|k| *k == kind).unwrap_or_else(|| {
                line.insert(next, kind);
                next
            });
            next = at + 1;
        }
        line
    }

    /// Đưa một widget tới ngay trước `next`, hoặc xuống cuối thanh.
    pub fn arrange(&mut self, kind: WidgetKind, next: Option<WidgetKind>) {
        let mut line = self.line();
        line.retain(|k| *k != kind);
        let at = next.and_then(|next| line.iter().position(|k| *k == next)).unwrap_or(line.len());
        line.insert(at, kind);
        self.order = line;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WidgetKind {
    Note,
    Today,
    Pomo,
    Habit,
    Zet,
    Game,
    /// Đảo nhỏ, trò nuôi thú.
    Isle,

    // ---- Giữ việc trước mắt
    /// Việc đang làm.
    Now,
    /// Dừng ở đâu rồi?
    Resume,
    /// Chồng việc.
    Pile,
    /// Ba việc hôm nay.
    Three,
    /// Bạn còn bao lâu?
    Free,
    /// Bốc một việc.
    Dice,

    // ---- Nhìn thấy thời gian
    /// Vạch thời gian ở mép trên màn hình.
    Line,
    /// Đếm xuôi.
    Flow,
    /// Vạch của ngày.
    Day,
    /// Sắp tới giờ.
    Soon,
    /// Đếm ngày.
    Days,
    /// Nhịp tuần này.
    Pace,
    /// Bảy ngày của tuần này.
    Week,
    /// Nhắc to.
    Loud,

    // ---- Bắt ý nghĩ và tài liệu
    /// Thêm nhanh.
    Quick,
    /// Chợt nghĩ ra gì à?
    Park,
    /// Nhật ký công việc.
    Log,
    /// Kệ thả file.
    Shelf,
    /// Tháng này.
    Month,
    /// Board gần đây.
    Board,
    /// Mã xác thực hai lớp.
    Codes,

    // ---- Sức khỏe và không khí
    /// Zét nhắc nghỉ.
    Break,
    /// Zét ngồi làm cùng.
    Mate,
    /// Âm nền.
    Sound,
    /// Nút nhạc.
    Music,

    // ---- Thấy mình đã làm được gì
    /// Đã xong hôm nay.
    Done,
    /// Hũ quà.
    Jar,
    /// Còn muốn làm không?
    Old,
    /// Khép ngày.
    Close,
    /// Năm của tôi.
    Year,
    /// Đời theo tuần.
    Weeks,

    // ---- Cho vui
    /// Đảo nhỏ ở mép dưới màn hình.
    Strip,
    /// Khung ảnh.
    Photo,
    /// Flashcard học từ mỗi ngày.
    Flash,
}

/// Nhóm của widget trong Cài đặt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetGroup {
    /// Những widget có từ đầu, ai cũng dùng tới.
    Main,
    Focus,
    Time,
    Catch,
    Calm,
    Proud,
    Fun,
}

impl WidgetGroup {
    pub const ALL: [WidgetGroup; 7] = [
        WidgetGroup::Main,
        WidgetGroup::Focus,
        WidgetGroup::Time,
        WidgetGroup::Catch,
        WidgetGroup::Calm,
        WidgetGroup::Proud,
        WidgetGroup::Fun,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WidgetGroup::Main => t!("Cơ bản"),
            WidgetGroup::Focus => t!("Giữ việc trước mắt"),
            WidgetGroup::Time => t!("Nhìn thấy thời gian"),
            WidgetGroup::Catch => t!("Bắt ý nghĩ và tài liệu"),
            WidgetGroup::Calm => t!("Sức khỏe và không khí"),
            WidgetGroup::Proud => t!("Thấy mình đã làm được gì"),
            WidgetGroup::Fun => t!("Cho vui"),
        }
    }
}

impl WidgetKind {
    pub const ALL: [WidgetKind; 41] = [
        WidgetKind::Note,
        WidgetKind::Today,
        WidgetKind::Pomo,
        WidgetKind::Habit,
        WidgetKind::Zet,
        WidgetKind::Game,
        WidgetKind::Isle,
        WidgetKind::Now,
        WidgetKind::Resume,
        WidgetKind::Pile,
        WidgetKind::Three,
        WidgetKind::Free,
        WidgetKind::Line,
        WidgetKind::Flow,
        WidgetKind::Day,
        WidgetKind::Soon,
        WidgetKind::Days,
        WidgetKind::Pace,
        WidgetKind::Loud,
        WidgetKind::Quick,
        WidgetKind::Park,
        WidgetKind::Log,
        WidgetKind::Shelf,
        WidgetKind::Month,
        WidgetKind::Board,
        WidgetKind::Break,
        WidgetKind::Mate,
        WidgetKind::Sound,
        WidgetKind::Music,
        WidgetKind::Done,
        WidgetKind::Jar,
        WidgetKind::Old,
        WidgetKind::Close,
        WidgetKind::Year,
        WidgetKind::Weeks,
        WidgetKind::Strip,
        WidgetKind::Photo,
        // Thêm sau thì đứng cuối: chỗ mặc định trên desktop tính theo thứ tự ở đây.
        WidgetKind::Week,
        WidgetKind::Dice,
        WidgetKind::Flash,
        WidgetKind::Codes,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            WidgetKind::Note => "note",
            WidgetKind::Today => "today",
            WidgetKind::Pomo => "pomo",
            WidgetKind::Habit => "habit",
            WidgetKind::Zet => "zet",
            WidgetKind::Game => "game",
            WidgetKind::Isle => "isle",
            WidgetKind::Now => "now",
            WidgetKind::Resume => "resume",
            WidgetKind::Pile => "pile",
            WidgetKind::Three => "three",
            WidgetKind::Free => "free",
            WidgetKind::Dice => "dice",
            WidgetKind::Line => "line",
            WidgetKind::Flow => "flow",
            WidgetKind::Day => "day",
            WidgetKind::Soon => "soon",
            WidgetKind::Days => "days",
            WidgetKind::Pace => "pace",
            WidgetKind::Week => "week",
            WidgetKind::Loud => "loud",
            WidgetKind::Quick => "quick",
            WidgetKind::Park => "park",
            WidgetKind::Log => "log",
            WidgetKind::Shelf => "shelf",
            WidgetKind::Month => "month",
            WidgetKind::Board => "board",
            WidgetKind::Break => "break",
            WidgetKind::Mate => "mate",
            WidgetKind::Sound => "sound",
            WidgetKind::Music => "music",
            WidgetKind::Done => "done",
            WidgetKind::Jar => "jar",
            WidgetKind::Old => "old",
            WidgetKind::Close => "close",
            WidgetKind::Year => "year",
            WidgetKind::Weeks => "weeks",
            WidgetKind::Strip => "strip",
            WidgetKind::Photo => "photo",
            WidgetKind::Flash => "flash",
            WidgetKind::Codes => "codes",
        }
    }

    /// Tên trong Cài đặt và trong câu báo.
    pub fn label(self) -> &'static str {
        match self {
            WidgetKind::Note => t!("Ghi chú dán"),
            WidgetKind::Today => t!("Hôm nay"),
            WidgetKind::Pomo => "Pomodoro",
            WidgetKind::Habit => t!("Habit hôm nay"),
            WidgetKind::Zet => t!("Zét"),
            WidgetKind::Game => t!("Zét nhảy"),
            WidgetKind::Isle => t!("Đảo nhỏ"),
            WidgetKind::Now => t!("Việc đang làm"),
            WidgetKind::Resume => t!("Dừng ở đâu rồi?"),
            WidgetKind::Pile => t!("Chồng việc"),
            WidgetKind::Three => t!("Ba việc hôm nay"),
            WidgetKind::Free => t!("Bạn còn bao lâu?"),
            WidgetKind::Dice => t!("Bốc một việc"),
            WidgetKind::Line => t!("Vạch thời gian"),
            WidgetKind::Flow => t!("Đếm xuôi"),
            WidgetKind::Day => t!("Vạch của ngày"),
            WidgetKind::Soon => t!("Sắp tới giờ"),
            WidgetKind::Days => t!("Đếm ngày"),
            WidgetKind::Pace => t!("Nhịp tuần này"),
            WidgetKind::Week => t!("Tuần này"),
            WidgetKind::Loud => t!("Nhắc to"),
            WidgetKind::Quick => t!("Thêm nhanh"),
            WidgetKind::Park => t!("Chợt nghĩ ra gì à?"),
            WidgetKind::Log => t!("Nhật ký công việc"),
            WidgetKind::Shelf => t!("Kệ thả file"),
            WidgetKind::Month => t!("Lịch tháng"),
            WidgetKind::Board => t!("Board gần đây"),
            WidgetKind::Break => t!("Zét rủ nghỉ"),
            WidgetKind::Mate => t!("Zét ngồi làm cùng"),
            WidgetKind::Sound => t!("Âm nền"),
            WidgetKind::Music => t!("Nút nhạc"),
            WidgetKind::Done => t!("Đã xong hôm nay"),
            WidgetKind::Jar => t!("Hũ quà"),
            WidgetKind::Old => t!("Còn muốn làm không?"),
            WidgetKind::Close => t!("Khép ngày"),
            WidgetKind::Year => t!("Năm của tôi"),
            WidgetKind::Weeks => t!("Đời theo tuần"),
            WidgetKind::Strip => t!("Đảo nhỏ ở mép dưới"),
            WidgetKind::Photo => t!("Khung ảnh"),
            WidgetKind::Flash => "Flashcard",
            WidgetKind::Codes => t!("Mã xác thực"),
        }
    }

    /// Icon và màu quen của widget.
    pub fn look(self) -> (&'static str, Hue) {
        match self {
            WidgetKind::Note => ("sticky-note", Hue::Sky),
            WidgetKind::Today => ("sun", Hue::Yellow),
            WidgetKind::Pomo => ("timer", Hue::Pink),
            WidgetKind::Habit => ("flame", Hue::Coral),
            WidgetKind::Zet => ("face-slightly-smiling", Hue::Grape),
            WidgetKind::Game => ("gamepad-2", Hue::Mint),
            WidgetKind::Isle => ("tree-palm", Hue::Mint),
            WidgetKind::Now => ("play", Hue::Pink),
            WidgetKind::Resume => ("pause", Hue::Sky),
            WidgetKind::Pile => ("layers", Hue::Mint),
            WidgetKind::Three => ("star", Hue::Yellow),
            WidgetKind::Free => ("hourglass", Hue::Sky),
            WidgetKind::Dice => ("dices", Hue::Sky),
            WidgetKind::Line => ("timer", Hue::Pink),
            WidgetKind::Flow => ("timer", Hue::Mint),
            WidgetKind::Day => ("sun", Hue::Yellow),
            WidgetKind::Soon => ("clock", Hue::Coral),
            WidgetKind::Days => ("calendar-heart", Hue::Pink),
            WidgetKind::Pace => ("flame", Hue::Coral),
            WidgetKind::Week => ("calendar-days", Hue::Coral),
            WidgetKind::Loud => ("bell", Hue::Yellow),
            WidgetKind::Quick => ("plus", Hue::Sky),
            WidgetKind::Park => ("lightbulb", Hue::Yellow),
            WidgetKind::Log => ("notebook-pen", Hue::Grape),
            WidgetKind::Shelf => ("package", Hue::Sky),
            WidgetKind::Month => ("calendar", Hue::Sky),
            WidgetKind::Board => ("presentation", Hue::Mint),
            WidgetKind::Break => ("coffee", Hue::Mint),
            WidgetKind::Mate => ("laptop", Hue::Grape),
            WidgetKind::Sound => ("headphones", Hue::Sky),
            WidgetKind::Music => ("eighth-notes", Hue::Pink),
            WidgetKind::Done => ("list-checks", Hue::Mint),
            WidgetKind::Jar => ("gift", Hue::Grape),
            WidgetKind::Old => ("sprout", Hue::Mint),
            WidgetKind::Close => ("moon", Hue::Grape),
            WidgetKind::Year => ("calendar-days", Hue::Sky),
            WidgetKind::Weeks => ("layers", Hue::Coral),
            WidgetKind::Strip => ("tree-palm", Hue::Mint),
            WidgetKind::Photo => ("image", Hue::Yellow),
            WidgetKind::Flash => ("languages", Hue::Mint),
            WidgetKind::Codes => ("shield-check", Hue::Sky),
        }
    }

    pub fn group(self) -> WidgetGroup {
        match self {
            WidgetKind::Note
            | WidgetKind::Today
            | WidgetKind::Pomo
            | WidgetKind::Habit
            | WidgetKind::Zet
            | WidgetKind::Game
            | WidgetKind::Isle => WidgetGroup::Main,
            WidgetKind::Now
            | WidgetKind::Resume
            | WidgetKind::Pile
            | WidgetKind::Three
            | WidgetKind::Free
            | WidgetKind::Dice => WidgetGroup::Focus,
            WidgetKind::Line
            | WidgetKind::Flow
            | WidgetKind::Day
            | WidgetKind::Soon
            | WidgetKind::Days
            | WidgetKind::Pace
            | WidgetKind::Week
            | WidgetKind::Loud => WidgetGroup::Time,
            WidgetKind::Quick
            | WidgetKind::Park
            | WidgetKind::Log
            | WidgetKind::Shelf
            | WidgetKind::Month
            | WidgetKind::Board
            | WidgetKind::Codes => WidgetGroup::Catch,
            WidgetKind::Break | WidgetKind::Mate | WidgetKind::Sound | WidgetKind::Music => WidgetGroup::Calm,
            WidgetKind::Done
            | WidgetKind::Jar
            | WidgetKind::Old
            | WidgetKind::Close
            | WidgetKind::Year
            | WidgetKind::Weeks => WidgetGroup::Proud,
            WidgetKind::Strip | WidgetKind::Photo | WidgetKind::Flash => WidgetGroup::Fun,
        }
    }

    pub fn parse(s: &str) -> Option<WidgetKind> {
        WidgetKind::ALL.into_iter().find(|k| k.as_str() == s)
    }

    /// Có chỗ trên thanh widget không, và có ghim ra desktop được không.
    pub fn places(self) -> (bool, bool) {
        // Năm của tôi và Đời theo tuần có mấy trăm ô: thu vào bề ngang của thanh thì mỗi ô còn vài px, không đọc được.
        let desk_only = self.is_fixed() || matches!(self, WidgetKind::Zet | WidgetKind::Year | WidgetKind::Weeks);
        (!desk_only, self != WidgetKind::Game)
    }

    /// Thứ tự gốc trong thanh: các widget có từ đầu, các widget thêm sau, rồi tới ghi chú dán.
    fn bar_line() -> impl Iterator<Item = WidgetKind> {
        let first = [WidgetKind::Isle, WidgetKind::Today, WidgetKind::Pomo, WidgetKind::Game, WidgetKind::Habit];
        let more = WidgetKind::ALL.into_iter().filter(|k| k.places().0 && k.group() != WidgetGroup::Main);
        first.into_iter().chain(more).chain([WidgetKind::Note])
    }

    /// Bật lần đầu thì nằm trong thanh, không phải ngoài desktop. Các widget thêm sau thì hiện ngay ngoài desktop, ai muốn
    /// cất vào thanh thì tự chọn.
    fn starts_in_bar(self) -> bool {
        self.group() == WidgetGroup::Main && self.places().0
    }

    /// Tự chọn chỗ hiện, người dùng không kéo đi được: vạch ở mép trên, thẻ nhắc to, ô thêm nhanh, Zét rủ nghỉ, dải đảo.
    pub fn is_fixed(self) -> bool {
        matches!(self, WidgetKind::Line | WidgetKind::Loud | WidgetKind::Quick | WidgetKind::Break | WidgetKind::Strip)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Widget {
    pub kind: WidgetKind,
    pub on: bool,
    pub bar: bool,
    pub desk: bool,
    /// Chỗ đứng trên desktop, px thật của màn hình.
    #[serde(default)]
    pub at: Option<(i32, i32)>,
    /// Đang nép vào mép này của màn hình, chỉ ló ra một cái tai nhỏ. Khi đó `at` cho biết là màn hình nào và ở đâu dọc mép.
    #[serde(default)]
    pub edge: Option<Edge>,
    /// Đang thu nhỏ thành một thẻ con.
    #[serde(default)]
    pub fold: bool,
    #[serde(default)]
    pub options: WidgetOptions,
}

impl Widget {
    /// Bật lên. Nó chưa nằm ở đâu thì đưa về chỗ quen của nó.
    pub fn turn_on(&mut self) {
        self.on = true;
        if !self.bar && !self.desk {
            *if self.kind.starts_in_bar() { &mut self.bar } else { &mut self.desk } = true;
        }
    }

    pub fn new(kind: WidgetKind) -> Self {
        let bar = kind.starts_in_bar();
        let on = match kind {
            WidgetKind::Note | WidgetKind::Today | WidgetKind::Pomo | WidgetKind::Habit => true,
            // Hai thứ này không nằm sẵn trên màn: một cái đợi phím tắt, một cái đợi việc được đặt "Nhắc to".
            WidgetKind::Quick | WidgetKind::Loud => true,
            _ => false,
        };
        Self { kind, on, bar, desk: !bar, at: None, edge: None, fold: false, options: WidgetOptions::default() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

/// Âm nền. Máy tự tạo ra tiếng, không có file nào phải tải.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Air {
    #[default]
    Rain,
    Cafe,
    Sea,
    Fire,
    Forest,
    Fan,
}

impl Air {
    pub const ALL: [Air; 6] = [Air::Rain, Air::Cafe, Air::Sea, Air::Fire, Air::Forest, Air::Fan];

    pub fn label(self) -> &'static str {
        match self {
            Air::Rain => t!("Mưa"),
            Air::Cafe => t!("Quán cà phê"),
            Air::Sea => t!("Sóng biển"),
            Air::Fire => t!("Lửa trại"),
            Air::Forest => t!("Rừng cây"),
            Air::Fan => t!("Quạt máy"),
        }
    }
}

/// Bài đang phát ở app nghe nhạc của máy.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Song {
    pub title: String,
    pub artist: String,
    /// Đang phát, không phải đang dừng.
    pub on: bool,
    pub can_prev: bool,
    pub can_next: bool,
    /// Ảnh bìa, viết thành `data:`. Trống khi không có.
    pub cover: String,
}

/// Bấm gì ở app nghe nhạc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dial {
    Toggle,
    Prev,
    Next,
}

/// Tùy chọn của mọi widget gộp một chỗ; mỗi widget chỉ đọc ô của nó.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetOptions {
    pub hue: Hue,
    pub size: Size,
    /// Nằm trên mọi app.
    pub top: bool,
    /// Hôm nay: hiện cả việc từ hôm trước.
    pub late: bool,
    /// Pomodoro: tiếng kêu khi hết lượt.
    pub bell: Bell,
    /// Habit: chỉ hiện habit chưa làm.
    pub left: bool,
    /// Zét: nói khi tới giờ nhắc, đi dạo trên taskbar.
    pub talk: bool,
    pub walk: bool,
    /// Zét nhảy: chỉ mở trong giờ nghỉ, có tiếng.
    pub rest_only: bool,
    pub sound: bool,
    /// Âm nền: tiếng chọn gần nhất, và tự tắt khi hết lượt Pomodoro.
    pub air: Air,
    pub hush: bool,
    /// Khung ảnh: treo thành dây ba tấm thay vì một tấm.
    pub row: bool,
}

impl Default for WidgetOptions {
    fn default() -> Self {
        Self {
            hue: Hue::Yellow,
            size: Size::Medium,
            top: true,
            late: true,
            bell: Bell::Soft,
            left: false,
            talk: true,
            walk: true,
            rest_only: true,
            sound: false,
            air: Air::Rain,
            hush: true,
            row: false,
        }
    }
}

/// Phần nền báo cho mọi cửa sổ.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "event", content = "body")]
pub enum Event {
    /// Dữ liệu vừa đổi, từ cửa sổ khác hoặc từ máy khác.
    Changed { rev: u64, touched: Vec<Touched> },
    Local(Box<Local>),
    /// Tới giờ nhắc.
    Remind(crate::remind::Reminder),
    /// Lời nhắc của việc hay Habit này đã được trả lời ở một cửa sổ: thẻ ở mọi nơi khác cũng đóng.
    Answered(Id),
    /// Một lượt Pomodoro vừa chạy hết giờ. Dữ liệu của lượt sau tới bằng `Changed`.
    Pomo(PomoKind),
    /// Sang ngày mới.
    NewDay,
    /// Nội dung một Linked folder vừa đổi trên máy.
    Folder(Id),
    Sync(SyncState),
    /// Hệ thống ngoài vừa đổi dữ liệu qua MCP: câu để báo, và lần đổi để hoàn tác.
    Outside { said: String, batch: Id },
    /// Tiến độ tải gói nghe, từ 0 tới 100. `None` là đã dừng.
    Voice(Option<u8>),
    /// Việc tìm, tải và cài bản mới của app vừa sang bước khác.
    Update(Box<Update>),
    /// Mở một chỗ trong cửa sổ chính.
    Go(Go),
    /// Chỉ gửi cho một cửa sổ desktop.
    Desk(Desk),
    /// Thứ đang được kéo từ màn hình khác sang cửa sổ desktop này. `None` là nó đã đi, hoặc đã được thả.
    Drift(Option<Box<Drift>>),
}

/// Bản đang chạy, và bản mới nếu có. Phần làm việc ở `shell/src/update.rs`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Update {
    /// Số của bản đang chạy. Trống là đang mở trong trình duyệt.
    pub now: String,
    pub fresh: Option<Fresh>,
    pub stage: Stage,
    /// Bản chạy thẳng không cần cài thì không tự cài đè lên mình được: nút Cập nhật mở trang tải.
    pub by_hand: bool,
    /// Người dùng đã bấm Cập nhật, nên tải xong là cài luôn.
    pub asked: bool,
    /// Người dùng đã bấm "Để sau": thẻ báo không hiện nữa cho tới lần chạy app sau.
    pub later: bool,
}

impl Update {
    /// Có nên hiện thẻ báo không. Đang tự tải thì chưa: người dùng chưa phải làm gì.
    pub fn is_news(&self) -> bool {
        self.fresh.is_some() && !self.later && (self.asked || matches!(self.stage, Stage::Found | Stage::Ready))
    }
}

/// Bản mới.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fresh {
    pub version: String,
    pub notes: Vec<News>,
    /// File cài nặng bao nhiêu.
    pub bytes: u64,
    /// Trang của bản này trên GitHub.
    pub page: String,
}

/// Một dòng "có gì mới", viết sẵn ở cả hai ngôn ngữ vì bảng dịch của bản đang chạy chưa có nó.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct News {
    pub vi: String,
    pub en: String,
}

impl News {
    pub fn text(&self) -> &str {
        if crate::lang::english() { &self.en } else { &self.vi }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Chưa thấy bản mới.
    #[default]
    Idle,
    Asking,
    /// Có bản mới mà chưa tải: đã tắt tự tải, điện thoại không có Wi-Fi, hoặc tải bị đứt.
    Found,
    /// Đang tải, từ 0 tới 99 phần trăm.
    Getting(u8),
    /// Đã tải xong.
    Ready,
    Installing,
}

/// Tin cho cửa sổ trong suốt phủ một màn hình, nơi có thanh widget và các widget ghim.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Desk {
    /// Chuột đang ở đây, px của giao diện tính từ góc trên trái cửa sổ. Chỉ gửi khi chuột ở gần góc nóng hoặc khi
    /// thanh đang mở, vì lúc khác cửa sổ này cho chuột đi xuyên qua.
    Cursor { x: f64, y: f64 },
    /// Phím tắt mở hoặc đóng thanh.
    Bar,
    /// Phím tắt thêm ghi chú dán.
    Note,
    /// Phím ` khi thẻ nhắc đang hiện: đóng thẻ, không đổi gì ở việc đó.
    Shut,
    /// Phím tắt thêm việc: mở ô thêm nhanh ngay trên app đang dùng.
    Add,
}

/// Một màn hình đang cắm. Mọi chỗ là px thật.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeskScreen {
    /// Cả khung của nó, kể cả phần taskbar: trái, trên, rộng, cao.
    pub whole: [i32; 4],
    /// Góc trên trái và cỡ của phần không bị taskbar che. Cửa sổ desktop phủ đúng phần này.
    pub at: (i32, i32),
    pub size: (u32, u32),
    /// Một px giao diện bằng bao nhiêu px thật.
    pub scale: f64,
    /// Màn hình chính: chỗ của Zét và thẻ nhắc.
    pub primary: bool,
}

impl From<[i32; 4]> for DeskScreen {
    /// Một màn hình không có taskbar, phóng 100%.
    fn from(whole: [i32; 4]) -> DeskScreen {
        let [x, y, w, h] = whole;
        DeskScreen { whole, at: (x, y), size: (w.max(0) as u32, h.max(0) as u32), scale: 1.0, primary: false }
    }
}

/// Cửa sổ desktop đang gọi nằm ở đâu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeskInfo {
    #[serde(flatten)]
    pub here: DeskScreen,
    /// Lớp nằm dưới mọi app, cho widget tắt "Nằm trên mọi app".
    pub low: bool,
    /// Các màn hình khác.
    #[serde(default)]
    pub others: Vec<DeskScreen>,
}

/// Thứ đang được kéo mà con chuột đã sang màn hình khác, và chỗ nó sẽ đứng nếu thả ra lúc này. Mỗi màn hình là một cửa sổ
/// riêng, nên cửa sổ đang cầm nó phải nhờ cửa sổ bên kia vẽ. Mọi chỗ là px thật.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drift {
    pub what: Adrift,
    /// Góc trên trái. Với Zét thì là chỗ hai bàn chân.
    pub at: (i32, i32),
    /// Sắp nép vào mép này, và chỗ sẽ cất đi khi đó.
    pub tuck: Option<(Edge, (i32, i32))>,
    /// Đang cầm cái tai ở mép, chứ không phải cả khối.
    pub tab: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Adrift {
    Widget(WidgetKind),
    Note(Id),
    /// Thẻ nhắc.
    Card,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Go {
    Task(Id),
    Habit(Id),
    QuickAdd,
    Voice,
    /// Mở một board, và đưa món này vào giữa màn. `show` trống thì chỉ mở board.
    Board { id: Id, show: Id },
    Settings(String),
    /// Mở Shop trong Profile, đứng sẵn ở món này.
    Shop(String),
    /// Mở Đảo nhỏ ngay trong app. Chỉ có trên điện thoại và tablet: ở PC nó là một widget ngoài desktop.
    Isle,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncState {
    /// Chưa ghép với máy nào.
    #[default]
    Off,
    /// Mất mạng hoặc máy chủ chưa trả lời. Mọi thứ vẫn lưu trên máy.
    Offline,
    Working,
    Synced(Millis),
    Failed(String),
}

/// Một file trong Linked folder, để vẽ khung file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileInfo {
    /// Đường dẫn tính từ gốc Linked folder, dùng dấu `/`.
    pub path: String,
    pub name: String,
    /// Đuôi file viết hoa: `PNG`, `MD`. File không có đuôi thì trống.
    pub ext: String,
    pub kind: FileKind,
    pub bytes: u64,
    pub modified: Millis,
    /// Kích thước ảnh, khi đọc được.
    #[serde(default)]
    pub size: Option<(u32, u32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileKind {
    Image,
    Video,
    Audio,
    Text,
    Pdf,
    /// Chỉ mở được bằng app khác.
    Other,
}

/// Cả cây của một Linked folder.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tree {
    /// Mọi thư mục con, `path` tính từ gốc.
    pub dirs: Vec<DirInfo>,
    /// Mọi file, mới sửa trước.
    pub files: Vec<FileInfo>,
    pub skipped: Vec<String>,
    pub unread: u32,
    /// Vì sao danh sách này chưa đủ.
    pub cut: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TextFile {
    pub text: String,
    /// Đây chỉ là phần đầu của một file dài.
    pub cut: bool,
}

/// Gói nghe trên máy, tính theo những tiếng đang chọn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VoicePack {
    /// Nghe được rồi, dù có thể mới chỉ một trong các tiếng đã chọn.
    pub ready: bool,
    /// Đã có đủ mọi tiếng đã chọn.
    pub full: bool,
    /// Còn phải tải bao nhiêu byte cho đủ.
    pub left: u64,
    /// Đang tải hoặc tải dở, từ 0 tới 99.
    pub part: Option<u8>,
    /// Mã của mọi tiếng đã có trên máy, kể cả tiếng không chọn.
    pub have: Vec<String>,
    /// Nghe được bằng máy chủ API: người dùng đã bật, và đã có khóa.
    #[serde(default)]
    pub far: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pairing {
    /// Địa chỉ máy chủ của người dùng. Trống là chưa đặt.
    pub server: String,
    pub on: bool,
    pub devices: Vec<DeviceInfo>,
    /// Byte chữ và byte ảnh đang cất trên máy chủ, và mức ảnh tối đa.
    pub text: u64,
    pub media: u64,
    pub media_cap: u64,
}

/// Mã để máy khác quét hoặc dán vào.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PairCode {
    pub text: String,
    pub svg: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Backup {
    pub path: String,
    pub at: Millis,
    /// Bản tự cất ngay trước một lần lấy lại.
    pub before_restore: bool,
}

/// Điều khiển cửa sổ đang gọi lệnh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Win {
    Minimize,
    Maximize,
    /// Cửa sổ chính thì xuống khay hệ thống nếu người dùng để vậy.
    Close,
    Drag,
}

/// Thư mục trên máy, để chọn làm Linked folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DirInfo {
    pub path: String,
    pub name: String,
    pub modified: Millis,
    /// Có thư mục con không.
    pub deep: bool,
    /// Số thư mục con và số file nằm ngay trong đó.
    pub dirs: u32,
    pub files: u32,
}

/// Nơi bắt đầu tìm thư mục: các ổ đĩa, Desktop, Documents.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Root {
    pub path: String,
    pub name: String,
    pub icon: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: Id,
    pub name: String,
    /// `monitor`, `smartphone` hoặc `tablet`.
    pub icon: String,
    pub seen: Option<Millis>,
    pub me: bool,
}

/// Tình trạng của AI trên máy này.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AiState {
    pub codex: AiLogin,
    pub claude: AiLogin,
    /// Với API: `Missing` là chưa có khóa, `Out` là máy chủ không nhận khóa đó.
    #[serde(default)]
    pub api: AiLogin,
    #[serde(default)]
    pub spent: Spent,
}

/// Cửa MCP của app, để hệ thống khác trên máy này gọi vào.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Door {
    pub url: String,
    /// Vì sao cửa chưa mở được, khi đáng ra phải mở.
    pub trouble: Option<String>,
}

/// Cách ghi địa chỉ và mã của [`Door`] cho từng nơi nhận.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DoorFor {
    /// Một lệnh dán vào cửa sổ dòng lệnh.
    Claude,
    /// Đoạn cấu hình của Codex.
    Codex,
    /// Đoạn JSON mà phần lớn app khác nhận.
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiLogin {
    /// Chưa kiểm tra xong.
    #[default]
    Unknown,
    /// Máy chưa cài công cụ.
    Missing,
    Out,
    In,
    /// Đang đăng nhập bằng API key, có thể mất tiền, nên app không dùng.
    Paid,
}

/// Một lượt nói chuyện với Zét.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    /// `true` là người dùng nói.
    pub mine: bool,
    pub text: String,
}

/// Một cuộc trò chuyện với Zét, cất riêng trên máy này, không đồng bộ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatSaved {
    pub id: Id,
    /// Lần cuối có tin mới.
    pub at: Millis,
    /// Câu đầu tiên người dùng nói.
    pub title: String,
    /// Các tin, do giao diện viết và đọc lại. Phần nền chỉ cất.
    pub lines: String,
}

/// Một lần gọi AI hoặc nghe giọng nói, để người lập trình soát lỗi. Chỉ giữ trong bộ nhớ, tắt app là mất.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Trace {
    pub at: Millis,
    /// Việc được nhờ: `chat`, `draft` hay `hear`.
    pub job: String,
    /// Đi đường nào: "Codex", "Claude Code", tên máy chủ API, hoặc gói nghe trên máy.
    pub tool: String,
    /// Model đã trả lời. Trống là công cụ không nói.
    pub model: String,
    pub ms: u64,
    /// Token gửi đi, kể cả phần lấy từ bộ nhớ đệm.
    pub tokens_in: Option<u64>,
    /// Token nhận về.
    pub tokens_out: Option<u64>,
    /// Phần của `tokens_in` lấy từ bộ nhớ đệm.
    pub cached: Option<u64>,
    /// Số giây tiếng đã nghe.
    pub seconds: Option<f64>,
    /// Số đô la công cụ báo. `None` là không biết.
    pub dollars: Option<f64>,
    /// `dollars` chỉ là giá quy đổi theo bảng giá, vì đang dùng gói tháng nên không bị trừ.
    pub estimate: bool,
    /// Vì sao hỏng. Trống là xong.
    pub error: String,
    pub prompt: String,
    pub reply: String,
}

/// Những gì nút Tracing xem.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tracing {
    /// Tiền API tháng này.
    pub spent: Spent,
    /// Lần mới nhất đứng trước.
    pub calls: Vec<Trace>,
}

/// Điều AI đề nghị. App chỉ làm khi người dùng bấm đồng ý, trừ phần `now`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    pub say: String,
    pub actions: Vec<Action>,
    /// Làm luôn rồi mới báo, kèm nút Hoàn tác. Chỉ có hình vẽ và chữ trên Board, nơi người dùng thấy ngay thứ vừa đổi.
    pub now: Vec<Action>,
    /// Công cụ của hệ thống ngoài mà Zét muốn dùng, cũng đợi đồng ý.
    pub calls: Vec<LinkCall>,
    /// Những việc được nhắc tới, để hiện thành thẻ.
    pub tasks: Vec<Id>,
}

/// Lỗi nói được cho người dùng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("{0}")]
pub struct Oops(pub String);

impl From<Refused> for Oops {
    fn from(r: Refused) -> Self {
        Oops(r.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_saved_before_edges_existed_still_read() {
        let old = r#"{"widgets":[{"kind":"pomo","on":true,"bar":true,"desk":true,"at":[900,200],"options":{"ring":true,"top":true}}],"pins":{"n1":[40,60]}}"#;
        let local: Local = serde_json::from_str(old).unwrap();
        assert_eq!((local.widgets[0].at, local.widgets[0].edge), (Some((900, 200)), None));
        assert_eq!(local.widgets[0].options.bell, Bell::Soft);
        assert_eq!((local.pins.len(), local.edges.len(), local.sizes.len()), (1, 0, 0));
    }

    #[test]
    fn a_desktop_window_reads_back_where_it_is() {
        let here = DeskScreen { whole: [-1920, 273, 1920, 1080], at: (-1920, 273), size: (1920, 1032), scale: 1.0, primary: false };
        let info = DeskInfo { here, low: true, others: vec![[0, 0, 2560, 1440].into()] };
        // Trình duyệt viết 1.0 thành 1.
        let text = serde_json::to_string(&info).unwrap().replace(":1.0", ":1");
        assert!(text.starts_with(r#"{"whole":[-1920,273,1920,1080],"at":[-1920,273],"#), "{text}");
        assert_eq!(serde_json::from_str::<DeskInfo>(&text).unwrap(), info);
    }

    #[test]
    fn a_tucked_widget_survives_a_restart() {
        let mut local = Local::default();
        local.widgets[2].edge = Some(Edge::Right);
        local.edges.insert("n1".into(), Edge::Top);
        local.sizes.insert("n1".into(), (320.0, 240.0));
        let back: Local = serde_json::from_str(&serde_json::to_string(&local).unwrap()).unwrap();
        assert_eq!(back, local);
    }

    #[test]
    fn a_key_only_goes_to_a_safe_address() {
        let at = |url: &str| origin(url);
        assert_eq!(at(" HTTPS://OpenRouter.ai/api/v1 ").as_deref(), Some("https://openrouter.ai"));
        assert_eq!(at("http://localhost:11434/v1").as_deref(), Some("http://localhost:11434"));
        assert_eq!(at("http://[::1]:1234").as_deref(), Some("http://[::1]:1234"));
        for bad in ["http://openrouter.ai/api/v1", "openrouter.ai", "https://", "https://openrouter.ai@evil.example/v1", "ftp://a.b", "http://localhost.evil.example"] {
            assert_eq!(at(bad), None, "{bad}");
        }
        assert!(is_near("http://127.0.0.1:1234/v1") && !is_near("https://api.groq.com"));
        assert!(!is_openrouter("https://openrouter.ai.evil.example/api/v1"));
    }

    #[test]
    fn a_new_api_starts_free_and_a_saved_one_keeps_its_choice() {
        let set = ApiSet::default();
        assert_eq!((set.model.price, set.hears, set.name().as_str()), (Price::Free, false, "OpenRouter"));
        let other = ApiSet::at("https://api.groq.com/openai/v1/chat/completions/");
        assert_eq!((other.base.as_str(), other.model.id.as_str()), ("https://api.groq.com/openai/v1", ""));
        let old: Local = serde_json::from_str(r#"{"ai":"claude"}"#).unwrap();
        assert_eq!((old.ai, old.api, old.mcp, old.links.len()), (AiKind::Claude, ApiSet::default(), false, 0));
        let mine = Local { ai: AiKind::Api, api: ApiSet { ear: AiModel::ears()[2].clone(), hears: true, ..set }, ..Local::default() };
        let back: Local = serde_json::from_str(&serde_json::to_string(&mine).unwrap()).unwrap();
        assert_eq!(back, mine);
    }

    fn zet(local: &Local) -> &Widget {
        local.widgets.iter().find(|w| w.kind == WidgetKind::Zet).unwrap()
    }

    #[test]
    fn zet_stays_off_the_desktop_until_the_user_wants_him() {
        let local = Local::default();
        assert!(!zet(&local).on && zet(&local).desk);
        let on = |kind| local.widgets.iter().any(|w| w.kind == kind && w.on);
        assert!(on(WidgetKind::Note) && on(WidgetKind::Today) && on(WidgetKind::Pomo) && on(WidgetKind::Habit));
    }

    #[test]
    fn a_new_widget_waits_for_the_user_and_starts_on_the_desktop() {
        let local = Local::default();
        assert_eq!(local.widgets.len(), WidgetKind::ALL.len());
        for w in local.widgets.iter().filter(|w| w.kind.group() != WidgetGroup::Main) {
            // Hai thứ bật sẵn này không chiếm chỗ: chúng chỉ hiện khi bấm phím tắt, hoặc khi có việc đặt "Nhắc to".
            let hidden = matches!(w.kind, WidgetKind::Quick | WidgetKind::Loud);
            assert_eq!((w.on, w.bar, w.desk), (hidden, false, true), "{:?}", w.kind);
        }
    }

    #[test]
    fn most_widgets_fit_in_the_bar() {
        let out: Vec<_> = WidgetKind::ALL.into_iter().filter(|k| !k.places().0).collect();
        let fixed = [WidgetKind::Line, WidgetKind::Loud, WidgetKind::Quick, WidgetKind::Break, WidgetKind::Strip];
        assert!(fixed.iter().all(|k| out.contains(k)));
        let rest: Vec<_> = out.into_iter().filter(|k| !fixed.contains(k)).collect();
        assert_eq!(rest, [WidgetKind::Zet, WidgetKind::Year, WidgetKind::Weeks]);
    }

    #[test]
    fn the_bar_keeps_the_order_the_user_gave_it() {
        use WidgetKind::{Game, Habit, Isle, Jar, Note, Now, Pomo, Today};
        let mut bar = Bar::default();
        let usual = bar.line();
        assert_eq!((&usual[..5], usual.last()), (&[Isle, Today, Pomo, Game, Habit][..], Some(&Note)));
        // Mỗi widget nằm được trong thanh có đúng một chỗ.
        let mut fits: Vec<_> = WidgetKind::ALL.into_iter().filter(|k| k.places().0).collect();
        let mut all = usual.clone();
        fits.sort_by_key(|k| k.as_str());
        all.sort_by_key(|k| k.as_str());
        assert_eq!(all, fits);

        bar.arrange(Pomo, Some(Isle));
        bar.arrange(Isle, None);
        let line = bar.line();
        assert_eq!((&line[..3], line.last()), (&[Pomo, Today, Game][..], Some(&Isle)));
        assert_eq!(line.len(), usual.len());
        let back: Bar = serde_json::from_str(&serde_json::to_string(&bar).unwrap()).unwrap();
        assert_eq!(back.line(), line);

        // Bản lưu từ trước khi xếp được, và bản lưu chưa biết những widget thêm sau.
        assert_eq!(serde_json::from_str::<Bar>(r#"{"on":true}"#).unwrap().line(), usual);
        let old = Bar { order: vec![Habit, Note, Today], ..Bar::default() }.line();
        let at = |kind| old.iter().position(|k| *k == kind).unwrap();
        assert!(at(Isle) < at(Habit) && at(Habit) < at(Note) && at(Note) < at(Today));
        assert!(at(Pomo) == at(Today) + 1 && at(Now) == at(Habit) + 1 && at(Jar) < at(Note));
    }

    #[test]
    fn every_widget_keeps_its_own_name() {
        let names: std::collections::BTreeSet<_> = WidgetKind::ALL.iter().map(|k| k.as_str()).collect();
        assert_eq!(names.len(), WidgetKind::ALL.len());
        for kind in WidgetKind::ALL {
            assert_eq!(WidgetKind::parse(kind.as_str()), Some(kind));
            assert_eq!(serde_json::to_value(kind).unwrap(), kind.as_str());
        }
    }

    #[test]
    fn a_save_from_before_the_new_widgets_still_answers_for_them() {
        let old: Local = serde_json::from_str(r#"{"version":1,"widgets":[]}"#).unwrap();
        assert_eq!(old.widget(WidgetKind::Quick), Widget::new(WidgetKind::Quick));
        assert!(old.shelf.is_empty() && old.widget(WidgetKind::Sound).options.hush);
    }

    #[test]
    fn no_sound_plays_by_itself_when_the_app_opens() {
        let playing = Local { airs: vec![Air::Rain], ..Local::default() };
        assert!(playing.upgraded().airs.is_empty());
    }

    #[test]
    fn an_old_save_loses_zet_once_and_nothing_else() {
        // App cũ lưu Zét đang bật và không có ô `version`.
        let mut old = Local::default();
        for w in &mut old.widgets {
            *w = Widget { on: true, desk: true, at: Some((100, 900)), ..w.clone() };
        }
        old.widgets.iter_mut().for_each(|w| w.options.size = Size::Large);
        let mut saved = serde_json::to_value(&old).unwrap();
        saved.as_object_mut().unwrap().remove("version");

        let new = serde_json::from_value::<Local>(saved).unwrap().upgraded();
        assert_eq!((zet(&new).on, zet(&new).at, zet(&new).options.size), (false, None, Size::Large));
        let others = |l: &Local| l.widgets.iter().filter(|w| w.kind != WidgetKind::Zet).cloned().collect::<Vec<_>>();
        assert_eq!(others(&new), others(&old));

        // Người dùng tự bật lại thì lần mở sau vẫn còn.
        let mut mine = new;
        mine.widgets.iter_mut().filter(|w| w.kind == WidgetKind::Zet).for_each(|w| w.on = true);
        let again: Local = serde_json::from_value(serde_json::to_value(&mine).unwrap()).unwrap();
        assert_eq!(again.upgraded(), mine);
    }
}
