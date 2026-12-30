//! Trạng thái của màn Cài đặt. Khung app giữ nó, nên rời màn rồi quay lại vẫn ở đúng trang.
//!
//! Cài đặt thật nằm ở `App`: phần chung trong `Prefs`, phần riêng của máy trong `Local`. Ở đây chỉ có thứ đang mở
//! và những gì phần nền trả lời khi được hỏi.

use crate::prelude::*;
use blitz_core::wire::WidgetGroup;
use leptos::reactive::owner::WeakOwner;

/// Tên trong `Go::Settings` để mở trang Máy và sao lưu cùng bảng nối máy.
pub const PAIR: &str = "noi-may";

/// Một trang của Cài đặt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    General,
    Remind,
    Widget,
    Keys,
    Ai,
    Devices,
    Bin,
}

impl Tab {
    pub const ALL: [Tab; 7] = [Tab::General, Tab::Remind, Tab::Widget, Tab::Keys, Tab::Ai, Tab::Devices, Tab::Bin];

    /// Tên trong `Go::Settings`, giống bản vẽ.
    pub fn id(self) -> &'static str {
        match self {
            Tab::General => "chung",
            Tab::Remind => "nhac",
            Tab::Widget => "widget",
            Tab::Keys => "phim",
            Tab::Ai => "ai",
            Tab::Devices => "may",
            Tab::Bin => "bin",
        }
    }

    pub fn parse(id: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|p| p.id() == id)
    }

    pub fn title(self) -> &'static str {
        match self {
            Tab::General => t!("Chung"),
            Tab::Remind => t!("Nhắc giờ"),
            Tab::Widget => "Widget",
            Tab::Keys => t!("Phím tắt"),
            Tab::Ai => t!("AI và giọng nói"),
            Tab::Devices => t!("Máy và sao lưu"),
            Tab::Bin => t!("Thùng rác"),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Tab::General => "sliders-horizontal",
            Tab::Remind => "bell",
            Tab::Widget => "blocks",
            Tab::Keys => "keyboard",
            Tab::Ai => "sparkles",
            Tab::Devices => "monitor-smartphone",
            Tab::Bin => "trash-2",
        }
    }

    pub fn hue(self) -> &'static str {
        match self {
            Tab::General => "sky",
            Tab::Remind => "coral",
            Tab::Widget => "grape",
            Tab::Keys => "yellow",
            Tab::Ai => "pink",
            Tab::Devices => "mint",
            Tab::Bin => "gray",
        }
    }
}

/// Phím tắt nào.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Add,
    Voice,
    Bar,
    Note,
    InAdd,
    Find,
}

/// Chỗ của một bảng nổi, px tính từ góc trên trái của màn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub w: f64,
}

/// Danh sách để chọn: menu cạnh nút trên máy tính, tấm trượt trên điện thoại.
#[derive(Clone, Default, PartialEq)]
pub struct Pop {
    pub label: String,
    pub items: Vec<MenuItem>,
    pub at: Spot,
    pub sheet: bool,
}

/// Hỏi lại trước một việc không hoàn tác được.
#[derive(Clone, Default, PartialEq)]
pub struct Ask {
    pub title: String,
    pub text: String,
    /// Chữ và icon trên nút đồng ý.
    pub yes: String,
    pub icon: String,
    pub act: On<()>,
}

/// Bảng mở ngay trong một nhóm cài đặt; trên điện thoại là tấm trượt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    /// Nối thêm máy.
    Pair,
    Rename,
    /// Chọn nơi để bản sao lưu.
    Folder,
    /// Địa chỉ và khóa của AI qua API.
    Api,
    /// Model trả lời, và model nghe.
    Model,
    Ear,
    /// Những tiếng gói nghe trên máy cần hiểu.
    Tongues,
    /// Thêm một hệ thống ngoài cho Zét dùng.
    Link,
    /// Hình nền của màn Tasks.
    Walls,
    /// Icon của app trên máy này.
    Icons,
    /// Mã QR để ủng hộ chủ dự án.
    Support,
}

impl Panel {
    pub fn title(self) -> &'static str {
        match self {
            Panel::Pair => t!("Nối thêm một máy"),
            Panel::Rename => t!("Đổi tên máy này"),
            Panel::Folder => t!("Chọn nơi lưu"),
            Panel::Api => t!("AI qua API"),
            Panel::Model => t!("Chọn model trả lời"),
            Panel::Ear => t!("Chọn model nghe"),
            Panel::Tongues => t!("Chọn tiếng bạn nói"),
            Panel::Link => t!("Nối Zét với một hệ thống"),
            Panel::Walls => t!("Chọn hình nền"),
            Panel::Icons => t!("Chọn icon app"),
            Panel::Support => t!("Ủng hộ tác giả"),
        }
    }
}

/// Chip lọc ở khu "Có sẵn" của trang Widget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WidgetPick {
    #[default]
    All,
    /// Chỉ những widget đang bật.
    On,
    Group(WidgetGroup),
}

#[derive(Clone, Copy)]
pub struct State {
    /// `None` là danh sách trang của điện thoại; trên máy tính thì hiện trang Chung.
    pub page: RwSignal<Option<Tab>>,
    pub menu: RwSignal<Option<Pop>>,
    /// Phím đang đợi tổ hợp mới.
    pub listen: RwSignal<Option<Key>>,
    /// Widget đang mở bảng tùy chỉnh.
    pub setup: RwSignal<Option<(WidgetKind, Spot)>>,
    /// Chữ trong ô tìm widget, và chip lọc đang chọn.
    pub widget_q: RwSignal<String>,
    pub widget_pick: RwSignal<WidgetPick>,
    pub ask: RwSignal<Option<Ask>>,
    pub panel: RwSignal<Option<Panel>>,

    pub ai: RwSignal<AiState>,
    /// Đang hỏi máy xem công cụ nào đã đăng nhập.
    pub ai_busy: RwSignal<bool>,
    /// Đang đợi người dùng đăng nhập trong cửa sổ của công cụ.
    pub login: RwSignal<Option<AiTool>>,
    pub pack: RwSignal<VoicePack>,
    /// Id và tên của từng micro.
    pub mics: RwSignal<Vec<(String, String)>>,
    /// Cửa cho hệ thống khác gọi vào app.
    pub door: RwSignal<Door>,

    pub pair: RwSignal<Pairing>,
    pub code: RwSignal<PairCode>,
    pub backups: RwSignal<Vec<Backup>>,
    /// Đang có một lệnh ghép máy hay sao lưu chạy dở, nên nút đợi.
    pub busy: RwSignal<bool>,

    /// Phạm vi của cả app, cho những hàm được bấm sau khi nút tạo ra chúng đã biến mất.
    pub root: StoredValue<Option<WeakOwner>>,
    /// Giờ và mức vừa tắt, để bật lại thì về đúng như cũ.
    pub hush: StoredValue<(u8, u8)>,
    pub from: StoredValue<Effort>,
}

impl Default for State {
    fn default() -> State {
        State::new()
    }
}

impl State {
    pub fn new() -> State {
        State {
            page: RwSignal::new(None),
            menu: RwSignal::new(None),
            listen: RwSignal::new(None),
            setup: RwSignal::new(None),
            widget_q: RwSignal::new(String::new()),
            widget_pick: RwSignal::new(WidgetPick::All),
            ask: RwSignal::new(None),
            panel: RwSignal::new(None),
            ai: RwSignal::new(AiState::default()),
            ai_busy: RwSignal::new(false),
            login: RwSignal::new(None),
            pack: RwSignal::new(VoicePack::default()),
            mics: RwSignal::new(Vec::new()),
            door: RwSignal::new(Door::default()),
            pair: RwSignal::new(Pairing::default()),
            code: RwSignal::new(PairCode::default()),
            backups: RwSignal::new(Vec::new()),
            busy: RwSignal::new(false),
            root: StoredValue::new(Owner::current().map(|o| o.downgrade())),
            hush: StoredValue::new((23, 7)),
            from: StoredValue::new(Effort::HalfDay),
        }
    }

    /// Đóng mọi thứ đang mở trên trang.
    pub fn close_all(self) {
        self.menu.set(None);
        self.setup.set(None);
        self.listen.set(None);
        self.ask.set(None);
        self.panel.set(None);
    }

    /// Sang trang khác. `way` là trang mới tới từ phía nào.
    pub fn open(self, way: Way, page: Option<Tab>) {
        self.close_all();
        self.widget_q.set(String::new());
        scene(way, move || self.page.set(page));
    }
}
