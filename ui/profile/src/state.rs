//! Trạng thái giao diện của màn Profile. Sống ở gốc app, nên rời màn rồi quay lại vẫn thấy đúng chỗ cũ.
//! Dữ liệu thật nằm trong [`App`]; ở đây chỉ có thứ đang mở, đang gõ, và cây thư mục đã đọc.

use crate::prelude::*;
use blitz_core::Outcome;
use blitz_core::blocks::Slot;
use blitz_core::wire::{DirInfo, Root, Tree};
use leptos::leptos_dom::helpers::TimeoutHandle;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Area {
    #[default]
    Main,
    Files,
    /// Trang Kết quả nổi bật, mở ra từ Main.
    Results,
    /// Trang Thành tích, cũng mở ra từ Main.
    Wins,
    /// Trang Quà lên Level, cũng mở ra từ Main.
    Levels,
    Shop,
}

/// Điện thoại: mở sâu vào từ một thẻ thì có nút quay lại đúng chỗ cũ.
#[derive(Clone, Debug, PartialEq)]
pub struct Back {
    pub view: Area,
    pub place: Place,
    pub scroll: i32,
}

/// Cây của một Linked folder, đọc tới đâu rồi.
#[derive(Clone, Debug, PartialEq)]
pub enum Shelf {
    Loading,
    Ready(Arc<Tree>),
    /// Câu lỗi của phần nền, như lúc ổ rời chưa cắm. Liên kết vẫn giữ nguyên.
    Failed(String),
}

impl Shelf {
    pub fn tree(&self) -> Option<&Tree> {
        match self {
            Shelf::Ready(tree) => Some(tree),
            _ => None,
        }
    }
}

/// Đang chọn thư mục cho một Project mới, hoặc sửa một Project đang có.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Adding {
    /// Đang đứng trong thư mục nào.
    pub at: String,
    /// Thư mục đang được chọn. Trống là chưa.
    pub pick: String,
    pub title: String,
    /// Trống là icon thư mục.
    pub icon: String,
    /// Bảng icon đang mở.
    pub icons: bool,
    pub hue: Hue,
    pub edit: Option<Id>,
}

/// Bốn dòng ghi lại khi khép một Project.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Closing {
    pub project: Id,
    pub did: String,
    pub outcome: String,
    pub hard: String,
    pub with: String,
}

#[derive(Clone, Default, PartialEq)]
pub struct MenuBox {
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub items: Vec<MenuItem>,
    /// Đang chọn icon cho chỗ này, thay cho các mục menu.
    pub icons: Option<Place>,
}

/// Đang kéo một thư mục trong lưới: khóa của nó, và của thư mục đang nằm dưới con trỏ. Trống là chưa ở trên thư mục nào.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carry {
    pub key: String,
    pub over: String,
}

#[derive(Clone, Copy)]
pub struct State {
    pub app: App,
    pub phone: bool,
    pub touch: bool,
    /// Sang màn khác.
    pub to_tab: On<&'static str>,
    pub root: NodeRef<html::Div>,
    pub main: NodeRef<html::Main>,

    pub view: RwSignal<Area>,
    pub place: RwSignal<Place>,
    /// Khóa của file đang xem.
    pub file: RwSignal<Option<String>>,
    pub back: RwSignal<Vec<Back>>,
    /// Những nhóm đang mở ở dock.
    pub opened: RwSignal<BTreeSet<String>>,
    /// Xem thư mục dạng danh sách thay cho lưới.
    pub as_list: RwSignal<bool>,
    /// Đang hiện bao nhiêu file của thư mục này.
    pub shown: RwSignal<usize>,
    pub zoom: RwSignal<f64>,
    /// File vừa chép vào, để thẻ của nó nhún một cái.
    pub fresh: RwSignal<Vec<String>>,
    pub dropping: RwSignal<bool>,
    pub nav: RwSignal<bool>,

    /// File đang phát, đã phát bao nhiêu phần trăm, và dài mấy giây.
    pub play: RwSignal<Option<String>>,
    pub part: RwSignal<f64>,
    pub secs: RwSignal<f64>,
    /// Thứ đang phát thật: thẻ video của trang, hoặc một đoạn âm thanh không có mặt trên trang.
    pub(crate) tape: StoredValue<Option<web_sys::HtmlMediaElement>, LocalStorage>,

    pub trees: RwSignal<BTreeMap<Id, Shelf>>,
    /// Lần đọc nào đã cho ra cây đang có: đường dẫn và số lần thư mục đổi.
    pub(crate) read: StoredValue<BTreeMap<Id, (String, u32)>>,
    /// Chữ của các file ghi chú đã đọc, theo [`note_key`], và những file đã nhờ đọc.
    pub texts: RwSignal<BTreeMap<String, Note>>,
    pub(crate) asked: StoredValue<BTreeSet<String>>,

    pub adding: RwSignal<Option<Adding>>,
    pub roots: RwSignal<Option<Vec<Root>>>,
    pub dirs: RwSignal<Option<Result<Vec<DirInfo>, String>>>,
    pub(crate) turn: StoredValue<u32>,

    pub face: RwSignal<bool>,
    /// Bảng chọn ảnh bìa đang mở, ảnh vừa đưa vào từ máy, và phần ảnh đang kéo dở.
    pub cover_open: RwSignal<bool>,
    pub cover_new: RwSignal<String>,
    pub cover_y: RwSignal<Option<f64>>,
    /// Khối đang viết dở, và lúc mới mở ô sửa thì nó ra sao.
    pub draft: RwSignal<Option<BlockDraft>>,
    pub(crate) draft_was: StoredValue<Option<BlockDraft>>,
    pub(crate) saving: StoredValue<bool>,
    /// Đang sắp khối trên Main.
    pub arrange: RwSignal<bool>,
    /// Những khối trên trang trong lúc đang kéo, và cho tới khi thứ tự mới đã được ghi lại.
    pub lay: RwSignal<Option<Vec<Id>>>,
    pub drag: RwSignal<Option<Slot>>,
    pub drag_at: RwSignal<(f64, f64)>,
    pub over_tray: RwSignal<bool>,
    /// Result đang mở, và những gì đang gõ dở trong nó.
    pub result: RwSignal<Option<Id>>,
    pub typed: RwSignal<Option<Outcome>>,
    pub result_tab: RwSignal<usize>,
    /// Thành tích đang xem, và cái đang đợi chỗ trên kệ đã đủ.
    pub win: RwSignal<Option<Id>>,
    pub win_swap: RwSignal<Option<Id>>,
    /// Shop: đang xem loại nào, món nào đứng trên bục, và món vừa mua xong.
    pub shop_tab: RwSignal<&'static str>,
    pub shop_pick: RwSignal<&'static str>,
    pub shop_got: RwSignal<Option<&'static str>>,
    /// Bảng đưa MYSELF.md vào và xuất ra.
    pub myself: RwSignal<Option<MyselfBox>>,
    /// Lượt nhờ Zét gần nhất, để bỏ câu trả lời của lượt đã dừng.
    pub(crate) zet_turn: StoredValue<u32>,
    /// Danh sách việc đã xong: gom theo Project thay vì theo tuần, và những nhóm đang mở.
    pub by_project: RwSignal<bool>,
    pub done_open: RwSignal<BTreeSet<String>>,

    /// Việc vừa tick mà chưa ai chọn Effort, kèm số của câu báo. Câu báo đó có nút "Đổi Effort".
    pub just: RwSignal<Option<(u32, Id)>>,

    pub closing: RwSignal<Option<Closing>>,
    /// Trang Project đang mở phần kết quả.
    pub told: RwSignal<bool>,

    /// Completion mà Zét đang hỏi kết quả, câu hỏi đã chọn (0 là chưa chọn), và câu trả lời đang gõ.
    pub ask: RwSignal<Option<Id>>,
    pub ask_kind: RwSignal<usize>,
    pub ask_text: RwSignal<String>,
    pub mood: RwSignal<&'static str>,
    pub menu: RwSignal<Option<MenuBox>>,
    pub carry: RwSignal<Option<Carry>>,
    /// Bề ngang của vùng chính, quyết định số cột.
    pub w: RwSignal<f64>,

    /// Đang làm liền tay việc gì, và được mấy lần. Để gặp hai thành tích bí mật.
    pub(crate) in_a_row: StoredValue<(&'static str, u32)>,
    /// Vừa kéo hoặc nhấn giữ xong: cú bấm theo sau không tính.
    pub(crate) skip: StoredValue<bool>,
    /// Bố cục của lần dựng trước, để biết máy vừa xoay (`turned`).
    stood: StoredValue<bool>,
    timers: StoredValue<HashMap<String, TimeoutHandle>>,
}

impl Default for State {
    fn default() -> State {
        State::new()
    }
}

impl State {
    /// Gọi ở gốc app, sau khi đã có `App` và `Frame`. Có Project rồi thì mở ra ở Project đầu tiên, chưa có thì ở Main.
    pub fn new() -> State {
        let app = App::here();
        let Frame { phone, touch, go: to_tab, .. } = Frame::here();
        let first = app.peek(|d| top_projects(d, &app.paths.get_untracked()).into_iter().next().map(|p| p.id));
        let view = if first.is_some() { Area::Files } else { Area::Main };
        let place = Place::root(first.unwrap_or_default());
        State {
            app,
            phone,
            touch,
            stood: StoredValue::new(phone),
            to_tab,
            root: NodeRef::new(),
            main: NodeRef::new(),
            view: RwSignal::new(view),
            opened: RwSignal::new(BTreeSet::from([place.project.clone()])),
            place: RwSignal::new(place),
            file: RwSignal::default(),
            back: RwSignal::default(),
            as_list: RwSignal::default(),
            shown: RwSignal::new(STEP),
            zoom: RwSignal::new(100.0),
            fresh: RwSignal::default(),
            dropping: RwSignal::default(),
            nav: RwSignal::default(),
            play: RwSignal::default(),
            part: RwSignal::default(),
            secs: RwSignal::default(),
            tape: StoredValue::new_local(None),
            trees: RwSignal::default(),
            read: StoredValue::default(),
            texts: RwSignal::default(),
            asked: StoredValue::default(),
            adding: RwSignal::default(),
            roots: RwSignal::default(),
            dirs: RwSignal::default(),
            turn: StoredValue::default(),
            face: RwSignal::default(),
            cover_open: RwSignal::default(),
            cover_new: RwSignal::default(),
            cover_y: RwSignal::default(),
            draft: RwSignal::default(),
            draft_was: StoredValue::default(),
            saving: StoredValue::new(false),
            arrange: RwSignal::default(),
            lay: RwSignal::default(),
            drag: RwSignal::default(),
            drag_at: RwSignal::default(),
            over_tray: RwSignal::default(),
            result: RwSignal::default(),
            typed: RwSignal::default(),
            result_tab: RwSignal::default(),
            win: RwSignal::default(),
            win_swap: RwSignal::default(),
            shop_tab: RwSignal::new("all"),
            shop_pick: RwSignal::new("cay-tao"),
            shop_got: RwSignal::default(),
            myself: RwSignal::default(),
            zet_turn: StoredValue::default(),
            by_project: RwSignal::default(),
            done_open: RwSignal::default(),
            just: RwSignal::default(),
            closing: RwSignal::default(),
            told: RwSignal::default(),
            ask: RwSignal::default(),
            ask_kind: RwSignal::default(),
            ask_text: RwSignal::default(),
            mood: RwSignal::new("idle"),
            menu: RwSignal::default(),
            carry: RwSignal::default(),
            w: RwSignal::new(if phone { 412.0 } else { 1092.0 }),
            in_a_row: StoredValue::default(),
            skip: StoredValue::new(false),
            timers: StoredValue::default(),
        }
    }

    /// Lấy từ context, hoặc tạo mới khi màn được vẽ riêng.
    pub fn here() -> State {
        use_context().unwrap_or_else(State::new)
    }

    /// Vẫn trạng thái này, cho bố cục kia: xoay tablet thì chỗ đang đứng và file đang xem còn nguyên. Đường quay lại chỉ
    /// bố cục điện thoại mới dùng.
    pub fn turned(self, phone: bool) -> State {
        if self.stood.get_value() != phone {
            self.stood.set_value(phone);
            batch(|| {
                self.nav.set(false);
                self.menu.set(None);
                self.arrange.set(false);
                // Các trang này chỉ mở ra từ Main, nên quay lại luôn là về đó.
                let main = Back { view: Area::Main, place: self.place.get_untracked(), scroll: 0 };
                self.back.set(if phone && matches!(self.view.get_untracked(), Area::Results | Area::Wins | Area::Levels) { vec![main] } else { vec![] });
            });
        }
        State { phone, ..self }
    }

    pub fn today(self) -> Day {
        self.app.now().today()
    }

    pub fn project(self, id: &str) -> Option<blitz_core::Project> {
        self.app.with(|d| d.projects.get(id).filter(|p| p.trashed.is_none()).cloned())
    }

    /// Hẹn giờ có tên: hẹn lại cùng tên thì bỏ lần hẹn trước.
    pub fn later(self, name: &str, ms: u64, f: impl FnOnce() + 'static) {
        self.never(name);
        if let Ok(t) = set_timeout_with_handle(f, Duration::from_millis(ms)) {
            self.timers.update_value(|all| {
                all.insert(name.to_owned(), t);
            });
        }
    }

    pub fn never(self, name: &str) {
        let old = self.timers.try_update_value(|all| all.remove(name)).flatten();
        old.iter().for_each(TimeoutHandle::clear);
    }

    /// Zét nhún hoặc vẫy một cái rồi thôi.
    pub fn react(self, how: &'static str) {
        let now = self.mood.get_untracked();
        self.mood.set(match how {
            "jump" if now == "jump-a" => "jump-b",
            "jump" => "jump-a",
            how => how,
        });
        self.later("mood", if how == "wave" { 2300 } else { 760 }, move || self.mood.set("idle"));
    }

    /// Bỏ qua cú bấm mà trình duyệt gửi ngay sau khi thả tay.
    pub(crate) fn eat_click(self) {
        self.skip.set_value(true);
        self.later("skip", 30, move || self.skip.set_value(false));
    }
}

/// Mỗi lần hiện thêm bấy nhiêu file, để thư mục vài nghìn ảnh vẫn mở nhanh.
pub const STEP: usize = 120;
