//! Trạng thái của màn Board. Khung app tạo một lần ở gốc nên rời màn rồi quay lại vẫn còn nguyên.
//! Dữ liệu thật nằm ở `App`; ở đây chỉ có thứ đang mở, đang chọn, đang kéo và đang gõ dở.

use super::bench::Bench;
use super::history::History;
use super::scene::One;
use crate::export::Reach;
use crate::prelude::*;
use crate::snap::Guide;
use ::parts::TaskPop;
use blitz_core::{shape, stamp};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// Công cụ đang cầm. Không cầm gì (`Select`) thì bấm và kéo là chọn và dời món, nên khay không có món nào cho nó.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Select,
    Pen,
    Note,
    Shape,
    Text,
    Arrow,
    Stamp,
    Image,
    Task,
}

impl Tool {
    /// Tám món trong khay.
    pub const ALL: [(Tool, &'static str, &'static str); 8] = [
        (Tool::Pen, "pen", vi!("Bút")),
        (Tool::Note, "note", vi!("Ghi chú")),
        (Tool::Shape, "shape", vi!("Hình")),
        (Tool::Text, "text", vi!("Chữ")),
        (Tool::Arrow, "arrow", vi!("Mũi tên")),
        (Tool::Stamp, "stamp", "Sticker"),
        (Tool::Image, "image", vi!("Ảnh")),
        (Tool::Task, "task", "Task"),
    ];

    pub fn parse(word: &str) -> Tool {
        Tool::ALL.into_iter().find(|(_, w, _)| *w == word).map_or(Tool::Select, |(t, ..)| t)
    }

    /// Công cụ có thanh tùy chọn: bút, ghi chú, hình, chữ, mũi tên, sticker.
    pub fn has_options(self) -> bool {
        !matches!(self, Tool::Select | Tool::Image | Tool::Task)
    }
}

/// Tùy chọn của từng công cụ, nhớ tới khi tắt app.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// `pen`, `marker` hoặc `eraser`.
    pub pen: &'static str,
    pub pen_ink: String,
    pub thick: f64,
    /// Màu ghi chú. Trống là đổi màu lần lượt.
    pub note: &'static str,
    /// Màu tự chọn của ghi chú, thay cho `note`.
    pub note_own: String,
    /// Hình, chữ và mũi tên sắp đặt xuống sẽ mặc kiểu của ba món mẫu này, xem [`dress`]. Hình có `look` là `frame` thì đặt
    /// xuống một khung gom đồ.
    pub shape: BoardItem,
    pub text: BoardItem,
    pub arrow: BoardItem,
    /// Sticker đang cầm.
    pub stamp: &'static str,
}

impl Options {
    /// Món mẫu của công cụ này.
    pub fn sample(&self, tool: Tool) -> Option<&BoardItem> {
        match tool {
            Tool::Shape => Some(&self.shape),
            Tool::Text => Some(&self.text),
            Tool::Arrow => Some(&self.arrow),
            _ => None,
        }
    }

    pub fn sample_mut(&mut self, tool: Tool) -> Option<&mut BoardItem> {
        match tool {
            Tool::Shape => Some(&mut self.shape),
            Tool::Text => Some(&mut self.text),
            Tool::Arrow => Some(&mut self.arrow),
            _ => None,
        }
    }
}

impl Default for Options {
    fn default() -> Self {
        Options {
            pen: "pen",
            pen_ink: INK.into(),
            thick: 3.5,
            note: "",
            note_own: String::new(),
            shape: BoardItem { kind: ItemKind::Shape, look: shape::PLAIN.into(), ..BoardItem::default() },
            text: BoardItem { kind: ItemKind::Text, size: HEADINGS[1].0, ink: INK.into(), ..BoardItem::default() },
            arrow: BoardItem { kind: ItemKind::Arrow, look: "curve".into(), ink: WIRE_INK.into(), ..BoardItem::default() },
            stamp: stamp::ALL[0].look,
        }
    }
}

/// Vòng chọn sticker: chưa mở, tám cái hay dùng xếp thành vòng, hay đủ cả bộ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wheel {
    #[default]
    Shut,
    Ring,
    All,
}

/// Bảng đang mở. Điện thoại kéo nó lên từ đáy. Máy tính để ảnh và thư viện hình ở bên phải, còn hai bảng về Task mở ngay
/// trên mặt vẽ, xem `side::OpenCard`.
#[derive(Clone, Debug, PartialEq)]
pub enum Side {
    Image,
    /// Thư viện hình.
    Shapes,
    /// Gõ tên Task mới, hoặc chọn Task có sẵn, để đặt lên board.
    Task,
    /// Sửa Task có id này.
    Detail(Id),
}

impl Side {
    pub fn is_task(&self) -> bool {
        !self.is_shelf()
    }

    /// Bảng để lấy đồ ra đặt lên board. Máy tính dành cho nó một cột bên phải.
    pub fn is_shelf(&self) -> bool {
        matches!(self, Side::Image | Side::Shapes)
    }
}

/// Thứ đang vẽ dở, chưa thành món nào.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Sketch {
    #[default]
    None,
    /// Khung quét để chọn.
    Sweep(Rect),
    /// Mũi tên đang kéo ra, đầu nào ở gần món khác thì đã bám sẵn.
    Wire(One),
    Ink { d: String, ink: String, thick: f64, fade: f64 },
}

/// Món đang được kéo từ khay ra. Còn trên khay thì hình công cụ đi theo con trỏ, ra tới mặt vẽ thì thấy luôn món thật.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lifted {
    pub tool: Tool,
    /// Con trỏ, tính từ góc mặt vẽ.
    pub at: Spot,
    /// Đang hiện hình công cụ.
    pub art: bool,
}

/// Màn đang hiện mặt vẽ hay lưới board của một thư mục.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Canvas,
    Folder,
}

/// Mặt vẽ đang đứng theo cửa sổ thế nào.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Fit {
    /// Người dùng đã tự dời hoặc phóng, nên để yên.
    Free,
    /// Như lúc vừa mở board.
    #[default]
    Home,
    /// Đã bấm xem toàn bộ nội dung.
    Whole,
    /// Đang nhìn vào đúng một món, như sơ đồ Zét vừa vẽ.
    On(Id),
}

#[derive(Clone)]
pub struct OpenMenu {
    /// Menu này của ai: `d:<board>` trong dock, `g:<board>` trong lưới, `f:<thư mục>`, `sort`.
    pub key: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub wide: f64,
    pub items: Vec<MenuItem>,
}

/// Ô thêm hoặc sửa thư mục. `id` trống là thư mục mới.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub id: Option<Id>,
    pub title: String,
    pub icon: String,
    pub hue: &'static str,
    /// Bảng icon đang mở.
    pub icons: bool,
}

/// Ảnh của một Project, đọc từ Linked folder trên máy này.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shelf {
    pub id: Id,
    pub name: String,
    pub shots: Vec<Shot>,
    /// Vì sao chưa có ảnh: đang đọc, hoặc đọc không được.
    pub note: String,
    /// Đã đọc ở lần đổi thứ mấy của thư mục. `None` là chưa đọc.
    pub rev: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shot {
    pub title: String,
    /// `file:<project>/<đường dẫn>`, hoặc tên ảnh vẽ sẵn.
    pub art: String,
    /// Bề cao chia bề ngang.
    pub ratio: f64,
}

/// Cỡ của phần mặt vẽ. `tall` là bề cao khi bàn phím chưa lên.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub w: f64,
    pub h: f64,
    pub tall: f64,
}

#[derive(Clone, Copy)]
pub struct State {
    pub page: RwSignal<Page>,
    /// Board đang mở. Trống hoặc đã bị xóa thì lấy board đầu tiên.
    pub board: RwSignal<Id>,
    /// Thư mục đang xem trong lưới.
    pub folder: RwSignal<Id>,
    pub folded: RwSignal<HashSet<Id>>,
    pub by_name: RwSignal<bool>,
    pub q: RwSignal<String>,
    pub dock: RwSignal<bool>,
    /// Dock có đang mở trước khi bảng bên phải mở ra không.
    pub had_dock: RwSignal<bool>,
    /// Ngăn kéo của điện thoại.
    pub nav: RwSignal<bool>,
    pub form: RwSignal<Option<Form>>,
    /// Board đang được kéo, và thư mục nó đang nằm trên.
    pub carry: RwSignal<Id>,
    pub over: RwSignal<Id>,
    /// Board vừa nhân đôi, để thẻ của nó hiện ra có hoạt ảnh.
    pub newest: RwSignal<Id>,

    pub tool: RwSignal<Tool>,
    pub hand: RwSignal<bool>,
    pub options: RwSignal<Options>,
    /// Khay công cụ trên điện thoại đang cuộn bao xa.
    pub slide: RwSignal<f64>,
    /// Các món đang chọn.
    pub picked: RwSignal<Vec<Id>>,
    /// Điện thoại: đang chọn thêm, chạm món nào là thêm hoặc bớt món đó.
    pub adding: RwSignal<bool>,
    /// Món đang được gõ chữ.
    pub write: RwSignal<Id>,
    /// Tên board đang gõ. `None` là không sửa tên.
    pub naming: RwSignal<Option<String>>,
    /// Thanh của món đang chọn đang mở bảng màu.
    pub picking: RwSignal<bool>,
    /// Bảng "Kiểu" của món đang chọn, hoặc của công cụ đang cầm, đang mở.
    pub styling: RwSignal<bool>,
    /// Ảnh đang ở chế độ cắt. Hỏi qua `Bench::in_crop`, vì chỉ tính khi ảnh đó còn đang được chọn.
    pub(super) cropping: RwSignal<Id>,
    /// Đang giữ phím Ctrl (hoặc ⌘).
    pub(super) ctrl: RwSignal<bool>,
    pub wheel: RwSignal<Wheel>,
    /// Con trỏ trên mặt vẽ khi đang cầm sticker, tính từ góc mặt vẽ.
    pub aim: RwSignal<Option<Spot>>,
    /// Sticker vừa dán, để nó nảy lên một cái.
    pub dabbed: RwSignal<Id>,
    pub sketch: RwSignal<Sketch>,
    /// Chỗ đầu mũi tên đang kéo sẽ bám vào nếu thả tay lúc này.
    pub hook: RwSignal<Option<Hook>>,
    /// Những đường canh đang hiện khi kéo một món tới chỗ thẳng hàng.
    pub guides: RwSignal<Vec<Guide>>,
    pub lifted: RwSignal<Option<Lifted>>,
    /// Đang kéo mặt vẽ.
    pub panning: RwSignal<bool>,
    /// Góc trên trái của thẻ Task sắp đặt xuống. Trên máy tính, bảng chọn Task mở ra ở đúng chỗ này.
    pub aimed: RwSignal<Option<Spot>>,

    pub camera: RwSignal<Camera>,
    /// Mặt vẽ còn tự đứng lại cho vừa khi cửa sổ đổi cỡ không.
    pub fit: RwSignal<Fit>,
    pub size: RwSignal<Size>,
    /// Điện thoại: chỗ mặt vẽ đứng trước khi bảng dưới kéo lên.
    pub was: RwSignal<Option<Spot>>,

    pub side: RwSignal<Option<Side>>,
    pub side_q: RwSignal<String>,
    pub side_project: RwSignal<Id>,
    pub side_shut: RwSignal<HashSet<Id>>,
    pub shelves: RwSignal<Vec<Shelf>>,
    /// Món đang được kéo từ bảng bên ra mặt vẽ.
    pub dragged: StoredValue<Option<BoardItem>>,
    /// Bề ngang và bề cao thật của ảnh, theo nguồn ảnh. Chỉ đọc cho ảnh đang chọn, để cắt, và cho ảnh cũ đang nằm trong
    /// khung không đúng tỉ lệ.
    pub(super) real: RwSignal<HashMap<String, (f64, f64)>>,

    /// Bảng chọn đang mở trong bảng chi tiết của Task, và Task đó vừa được sửa.
    pub pop: RwSignal<TaskPop>,
    pub task_saved: RwSignal<bool>,

    pub menu: RwSignal<Option<OpenMenu>>,
    /// Thư viện mẫu đang mở.
    pub presets: RwSignal<bool>,
    /// Bảng xuất file đang mở, và phạm vi đang chọn trong bảng.
    pub(super) export: RwSignal<Option<Reach>>,
    /// "Đang lưu", "Đã lưu", hoặc trống khi chưa đổi gì.
    pub saved: RwSignal<&'static str>,
    /// Còn bước để hoàn tác, còn bước để làm lại.
    pub can: RwSignal<(bool, bool)>,

    /// Bản tạm của những món vừa đổi mà phần nền chưa ghi xong. `None` là món vừa bị xóa.
    pub(super) shadow: RwSignal<HashMap<Id, Option<One>>>,
    /// Các nét bút của lượt viết này, chưa vào danh sách món của board. Xem `Bench::dry`.
    pub(super) wet: RwSignal<Vec<One>>,
    pub(super) history: History,
    /// Món đã copy và số lần đã dán, để mỗi lần dán lệch đi một chút.
    pub(super) clip: StoredValue<(Vec<Thing>, u32)>,
    timers: StoredValue<HashMap<&'static str, TimeoutHandle>>,
    owner: StoredValue<Owner>,
    /// Chủ của các hàm trong menu đang mở.
    pub(super) menu_home: StoredValue<Owner>,
    bench: StoredValue<Option<Bench>>,
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    pub fn new() -> State {
        State {
            page: RwSignal::new(Page::Canvas),
            board: RwSignal::new(Id::new()),
            folder: RwSignal::new(Id::new()),
            folded: RwSignal::new(HashSet::new()),
            by_name: RwSignal::new(false),
            q: RwSignal::new(String::new()),
            dock: RwSignal::new(true),
            had_dock: RwSignal::new(true),
            nav: RwSignal::new(false),
            form: RwSignal::new(None),
            carry: RwSignal::new(Id::new()),
            over: RwSignal::new(Id::new()),
            newest: RwSignal::new(Id::new()),
            tool: RwSignal::new(Tool::Select),
            hand: RwSignal::new(false),
            options: RwSignal::new(Options::default()),
            slide: RwSignal::new(0.0),
            picked: RwSignal::new(vec![]),
            adding: RwSignal::new(false),
            write: RwSignal::new(Id::new()),
            naming: RwSignal::new(None),
            picking: RwSignal::new(false),
            styling: RwSignal::new(false),
            cropping: RwSignal::new(Id::new()),
            ctrl: RwSignal::new(false),
            wheel: RwSignal::new(Wheel::Shut),
            aim: RwSignal::new(None),
            dabbed: RwSignal::new(Id::new()),
            sketch: RwSignal::new(Sketch::None),
            hook: RwSignal::new(None),
            guides: RwSignal::new(vec![]),
            lifted: RwSignal::new(None),
            panning: RwSignal::new(false),
            aimed: RwSignal::new(None),
            camera: RwSignal::new(Camera::default()),
            fit: RwSignal::new(Fit::Home),
            size: RwSignal::new(Size { w: 1092.0, h: 838.0, tall: 838.0 }),
            was: RwSignal::new(None),
            side: RwSignal::new(None),
            side_q: RwSignal::new(String::new()),
            side_project: RwSignal::new(Id::new()),
            side_shut: RwSignal::new(HashSet::new()),
            shelves: RwSignal::new(vec![]),
            dragged: StoredValue::new(None),
            real: RwSignal::new(HashMap::new()),
            pop: RwSignal::new(TaskPop::Shut),
            task_saved: RwSignal::new(false),
            menu: RwSignal::new(None),
            presets: RwSignal::new(false),
            export: RwSignal::new(None),
            saved: RwSignal::new(""),
            can: RwSignal::new((false, false)),
            shadow: RwSignal::new(HashMap::new()),
            wet: RwSignal::new(vec![]),
            history: History::new(),
            clip: StoredValue::new((vec![], 0)),
            timers: StoredValue::new(HashMap::new()),
            owner: StoredValue::new(Owner::current().unwrap_or_default()),
            menu_home: StoredValue::new(Owner::default()),
            bench: StoredValue::new(None),
        }
    }

    /// Bàn làm việc sống cùng trạng thái chứ không cùng màn hình: việc đang ghi dở lúc rời màn vẫn chạy tới cùng.
    pub(super) fn bench(self, app: App, frame: Frame) -> Bench {
        if let Some(had) = self.bench.get_value() {
            // Tablet có thể vừa xoay, tức là đổi giữa bố cục máy tính và điện thoại. Chỗ vẽ khác hẳn, nên hiện lại trọn board.
            let phone = frame.phone;
            if had.phone != phone {
                self.nav.set(false);
                self.was.set(None);
                self.fit.set(Fit::Home);
                self.bench.set_value(Some(Bench { phone, ..had }));
            }
            return Bench { phone, ..had };
        }
        let new = self.owner.get_value().with(|| Bench::new(app, self, frame));
        self.bench.set_value(Some(new));
        new
    }

    /// Làm một việc sau `ms` mili giây. Hẹn lại cùng tên thì bỏ lần hẹn trước.
    pub fn later(self, name: &'static str, ms: u64, f: impl FnOnce() + 'static) {
        self.never_mind(name);
        if let Ok(timer) = set_timeout_with_handle(f, Duration::from_millis(ms)) {
            self.timers.update_value(|t| {
                t.insert(name, timer);
            });
        }
    }

    pub fn never_mind(self, name: &'static str) {
        let old = self.timers.try_update_value(|t| t.remove(name)).flatten();
        if let Some(old) = old {
            old.clear();
        }
    }

    /// Món duy nhất đang chọn.
    pub fn sel(self) -> Option<Id> {
        self.picked.with(|p| only(p))
    }

    pub fn peek_sel(self) -> Option<Id> {
        self.picked.with_untracked(|p| only(p))
    }

    /// Thôi chọn, thôi gõ, đóng mọi thứ đang mở quanh món.
    pub fn let_go(self) {
        self.picked.set(vec![]);
        self.write.set(Id::new());
        self.shut_cards();
        self.adding.set(false);
        self.sketch.set(Sketch::None);
    }

    /// Đóng bảng màu, bảng kiểu và vòng sticker, thôi cắt ảnh.
    pub fn shut_cards(self) {
        self.picking.set(false);
        self.styling.set(false);
        self.cropping.set(Id::new());
        self.wheel.set(Wheel::Shut);
    }
}

fn only(p: &[Id]) -> Option<Id> {
    match p {
        [one] => Some(one.clone()),
        _ => None,
    }
}
