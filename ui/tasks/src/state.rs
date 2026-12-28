//! Trạng thái của màn Tasks: đang xem gì, đang mở bảng nào, đang gõ dở gì. Khung app tạo một lần ở gốc rồi
//! `provide_context`, nên rời màn rồi quay lại vẫn còn nguyên. Dữ liệu thật nằm ở `App`, không có bản sao ở đây.
//!
//! Tên trên bản vẽ khác tên ở đây thì ghi trong ngoặc.

use blitz_core::act::Draft;
use blitz_core::list::{self, Filter, Group, Key, Lane, Place, Sort, View};
use blitz_core::{Day, Hue, Id, Minute, Plan, Spot};
use kit::app::App;
use crate::parts::TaskLine;
use crate::screen::cards::{Card, Seen, cards, loose};
use kit::parts::MenuItem;
use ::parts::TaskPop;
use leptos::html;
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// Kiểu xem (`view`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    List,
    #[default]
    Board,
    Matrix,
    Calendar,
}

impl Look {
    /// Kiểu xem, tên và icon, đúng thứ tự trên thanh.
    pub const ALL: [(Look, &'static str, &'static str); 4] = [
        (Look::List, "List", "list"),
        (Look::Board, "Kanban", "square-kanban"),
        (Look::Matrix, "Priority Matrix", "grid-2x2"),
        (Look::Calendar, "Calendar", "calendar"),
    ];
}

/// Lịch theo ngày, tháng hay năm (`span`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Span {
    Day,
    #[default]
    Month,
    Year,
}

impl Span {
    pub const ALL: [Span; 3] = [Span::Day, Span::Month, Span::Year];

    pub fn word(self) -> &'static str {
        match self {
            Span::Day => "day",
            Span::Month => "month",
            Span::Year => "year",
        }
    }

    pub fn parse(s: &str) -> Span {
        Span::ALL.into_iter().find(|x| x.word() == s).unwrap_or_default()
    }
}

/// Bảng chọn đang mở trên thanh Add task.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pop {
    #[default]
    Shut,
    Date,
    Matrix,
    Place,
    /// Đính kèm.
    Clip,
    /// Ba ô Task, Ghi chú, Media trên điện thoại.
    Add,
}

/// Nơi để một việc. `folder` trống là Inbox.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seat {
    pub folder: Option<Id>,
    pub section: Option<Id>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VoiceStep {
    /// Đang mở micro. Nói lúc này thì chưa nghe được.
    #[default]
    Open,
    Listen,
    /// Đã nói xong, đang đợi nốt phần chữ cuối.
    Think,
}

/// Lượt nói đang mở trên thanh Add task. Nói xong thì hết, còn bản nháp nằm ở `draft` như gõ tay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Voice {
    pub step: VoiceStep,
    /// Chữ nghe được tới lúc này.
    pub text: String,
    /// Bản nháp và thanh Add task trước khi nói. Thôi giữa chừng thì về lại như vậy.
    pub base: Draft,
    pub was_open: bool,
}

/// Câu vừa nói, giữ lại khi nó còn nằm trong thanh Add task.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spoken {
    /// Lần nhờ Zét đọc thứ mấy.
    pub job: u32,
    pub text: String,
    /// Bản nháp trước khi nói.
    pub base: Draft,
    /// Những task khác đã có sẵn trong thanh trước câu này.
    pub kept: Vec<Draft>,
    /// Bản nháp, nơi để và các task khác như app điền lần cuối. Lúc này khác đi là người dùng đã sửa.
    pub draft: Draft,
    pub seat: Option<Seat>,
    pub more: Vec<Draft>,
    /// Zét còn đang đọc.
    pub busy: bool,
}

/// Ô sửa tên và màu Section (`editSec`). Chỉ ghi vào dữ liệu khi sửa xong, để hoàn tác một lần là hết.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NameEdit {
    pub id: Id,
    pub title: String,
    pub hue: Hue,
    /// Section vừa được thêm.
    pub fresh: bool,
}

/// Ô thêm hoặc sửa Task folder ở dock (`form`). `id` trống là thêm mới.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FolderEdit {
    pub id: Option<Id>,
    pub title: String,
    /// Như `Folder::icon`: trống là icon thư mục.
    pub icon: String,
    pub hue: Hue,
    /// Bảng icon đang mở trong ô. Điện thoại thì bảng này là một tấm riêng, theo `Tray::Icon`.
    pub icons: bool,
}

impl FolderEdit {
    pub fn of(f: &blitz_core::Folder) -> FolderEdit {
        FolderEdit { id: Some(f.id.clone()), title: f.name.clone(), icon: f.icon.clone(), hue: f.hue, icons: false }
    }

    /// Icon để vẽ.
    pub fn icon(&self) -> &str {
        if self.icon.is_empty() { blitz_core::Folder::ICON } else { &self.icon }
    }
}

/// Bảng của hai nút trên thanh trên (`menu.tray`), và bảng icon của Task folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tray {
    Group,
    Filter,
    Icon,
}

/// Menu nổi, tính bằng px từ góc trên trái của màn.
#[derive(Clone, Default, PartialEq)]
pub struct MenuBox {
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub items: Vec<MenuItem>,
    pub tray: Option<Tray>,
    /// Task folder đang đổi icon, chỉ dùng với `Tray::Icon`. `None` là ô đang sửa ở dock.
    pub folder: Option<Id>,
    /// Cao tối đa, chỉ dùng với `tray`.
    pub tall: f64,
}

/// Thứ đang nằm dưới tay người dùng (`drag.kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// Việc, ghi chú hoặc đếm ngày.
    Task,
    Media,
    NewTask,
    NewNote,
    NewMedia,
}

impl What {
    /// Là một dòng đang nằm trong nhóm, nên thả vào đâu cũng có thứ tự.
    pub fn is_line(self) -> bool {
        matches!(self, What::Task | What::Media)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Carry {
    pub what: What,
    /// Trống khi là món mới lấy từ góc Zét.
    pub id: Id,
    pub title: String,
    pub hue: &'static str,
    pub icon: &'static str,
    /// Cầm vào ô ngày nào, đếm từ hôm nay. Để việc nhiều ngày dời đúng số ngày đã kéo.
    pub from: Option<i64>,
    /// Cầm vào phút nào trên lịch ngày.
    pub at: Option<i64>,
}

/// Chỗ việc đang kéo sẽ nằm (`gap`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Gap {
    /// Thả ra thì thứ tự không đổi.
    #[default]
    None,
    End,
    Before(Id),
}

/// Section đang được dời.
#[derive(Clone, Debug, PartialEq)]
pub struct Moving {
    pub id: Id,
    pub title: String,
    pub hue: &'static str,
    pub count: String,
    /// Sẽ đứng ngay trước Section này. `None` là xuống cuối.
    pub before: Option<Id>,
    /// Phần chừa thêm ở đầu danh sách, để nhóm đang cầm vẫn nằm dưới tay khi mọi nhóm gập lại.
    pub lead: f64,
}

/// Đang kéo một cạnh của việc trên lịch (`pull`).
#[derive(Clone, Debug, PartialEq)]
pub struct Pull {
    pub id: Id,
    /// Kéo cạnh trên hoặc dưới, tức là đổi giờ. Không thì là đổi ngày.
    pub up: bool,
    pub plan: Option<Plan>,
    pub time: Option<Minute>,
    pub until: Option<Minute>,
    /// Chữ đi theo con trỏ.
    pub text: String,
}

/// Lời Zét đang nói ở góc, mỗi lúc một thứ.
#[derive(Clone, Debug, PartialEq)]
pub enum Talk {
    /// "Kết quả là gì?". Id của Completion.
    Result(Id),
    /// 21 ngày sau một Result. Id của Outcome.
    Again(Id),
    /// Hũ quà đã đầy từ hôm trước. Id của Jar.
    Gift(Id),
    /// Cold task.
    Cold(Id),
    /// Habit có thể đã thành nếp.
    Settled(Id),
    /// Mời chọn Pick trong lần đầu mở app của ngày.
    Invite,
}

/// Bảng hỏi nằm giữa màn, chờ người dùng chọn.
#[derive(Clone, Debug, PartialEq)]
pub enum AskBox {
    /// Để sau một việc có Deadline: có bỏ hạn không.
    Someday(Id),
    /// Đã đủ Pick: đổi việc này với việc nào.
    Swap { task: Id, day: Day },
    /// Xử lý từng việc từ hôm trước.
    Carried,
    /// Việc này xong hôm nào.
    DoneOn(Id),
    /// Chọn Pick cho hôm nay.
    Picks,
    /// Nhìn lại tuần, đang ở bước mấy.
    Review(u8),
}

/// Một câu trong khung chat với Zét.
#[derive(Clone, Default, PartialEq)]
pub struct Msg {
    pub id: u32,
    pub me: bool,
    pub text: String,
    /// Câu của người dùng được gửi từ màn Board nào, cùng nghĩa với [`App::board`]. AI trả lời theo màn đó, dù lúc trả
    /// lời xong người dùng đã sang màn khác.
    pub board: Option<Id>,
    /// Những việc được nhắc tới.
    pub ids: Vec<Id>,
    /// Đã bấm "Xem thêm".
    pub all: bool,
    pub hints: Vec<Hint>,
    pub plan: Option<Offer>,
}

/// Nút gợi ý dưới một câu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hint {
    pub label: String,
    /// Câu gửi đi khi bấm, trống thì gửi `label`.
    pub say: String,
    /// Bấm là đề nghị luôn những thay đổi này, không hỏi AI.
    pub actions: Vec<blitz_core::act::Action>,
}

/// Điều Zét đề nghị (`plan`). Chỉ làm khi người dùng bấm "Làm đi", trừ hình vẽ trên Board thì tới đây đã vẽ xong.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offer {
    pub state: OfferState,
    pub actions: Vec<blitz_core::act::Action>,
    /// Công cụ của hệ thống ngoài mà Zét xin dùng. Đồng ý thì app dùng, rồi Zét trả lời tiếp.
    pub calls: Vec<blitz_core::wire::LinkCall>,
    /// Bảng "trước → sau" chụp lại lúc bấm Làm đi, vì sau đó dữ liệu đã đổi.
    pub rows: Vec<crate::parts::ChatRow>,
    /// Câu báo sau khi làm xong.
    pub said: String,
    /// Lần đổi đã ghi, để hoàn tác ngay trong khung chat.
    pub batch: Id,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OfferState {
    #[default]
    Ask,
    Done,
    No,
    Undone,
    /// Đề nghị chưa làm của một cuộc lấy lại từ lịch sử: chỉ để xem, vì dữ liệu đã đổi từ lúc đó.
    Past,
}

#[derive(Clone, Copy)]
pub struct State {
    pub app: App,
    /// Đang chạy trên điện thoại. Không đổi trong lúc chạy.
    /// Bố cục điện thoại, và đang chạy trên Android hay không. Xem `Frame`.
    pub phone: bool,
    pub touch: bool,
    /// Các nhóm việc của nơi đang mở, đã lọc, xếp và chia. Mọi kiểu xem đọc chung chỗ này.
    pub lanes: Memo<Vec<Lane>>,
    /// Như `lanes`, đã đổi thành từng dòng để vẽ.
    pub cards: Memo<Vec<Card>>,
    /// Ảnh nằm tự do trên bảng.
    pub loose: Memo<Vec<TaskLine>>,

    // ---- Các khối trên màn, để đo chỗ và đặt con trỏ
    pub root: NodeRef<html::Div>,
    /// Vùng chứa các kiểu xem (`boardRef`).
    pub board: NodeRef<html::Div>,
    pub bar_box: NodeRef<html::Div>,
    pub bar_in: NodeRef<html::Input>,
    pub search: NodeRef<html::Input>,
    pub ghost_box: NodeRef<html::Div>,

    // ---- Đang xem gì
    /// (`folder`)
    pub place: RwSignal<Place>,
    /// (`view`)
    pub look: RwSignal<Look>,
    pub span: RwSignal<Span>,
    /// Ngày đang xem trên lịch (`calDay`). `None` là hôm nay, nên qua nửa đêm vẫn đúng.
    pub day: RwSignal<Option<Day>>,
    /// Cách sắp xếp của nơi đang mở. Mỗi nơi tự nhớ, nằm trong dữ liệu nên hai máy như nhau.
    pub sort: Memo<Sort>,
    pub group: RwSignal<Group>,
    pub filter: RwSignal<Filter>,
    /// Chữ trong ô tìm.
    pub q: RwSignal<String>,
    /// Nhóm nào đang gập, theo `lane_id`.
    pub folded: RwSignal<HashSet<String>>,
    /// Ẩn thanh Add task và góc Zét.
    pub bare: RwSignal<bool>,
    /// Archive chỉ hiện việc có Result (`arc`).
    pub only_results: RwSignal<bool>,

    // ---- Thanh Add task
    pub draft: RwSignal<Draft>,
    /// Nơi để đã chọn cho việc đang gõ (`draft.s`). `None` là theo nơi đang mở.
    pub seat: RwSignal<Option<Seat>>,
    /// (`barOpen`)
    pub bar: RwSignal<bool>,
    pub big: RwSignal<bool>,
    /// Con trỏ đang ở ô mô tả.
    pub deep: RwSignal<bool>,
    /// Vừa thêm xong một việc và thanh vẫn mở.
    pub sent: RwSignal<bool>,
    pub pop: RwSignal<Pop>,

    // ---- Sửa ngay trên bảng
    /// Ô thêm việc ngay trong nhóm nào.
    pub inline: RwSignal<Option<Key>>,
    pub inline_text: RwSignal<String>,
    pub naming: RwSignal<Option<NameEdit>>,
    pub form: RwSignal<Option<FolderEdit>>,

    // ---- Bảng chi tiết
    pub sel: RwSignal<Option<Id>>,
    /// Ghi chú vừa tạo: bảng chi tiết mở ra là con trỏ vào thẳng tên.
    pub fresh: RwSignal<Option<Id>>,
    /// Bảng đang mở trong bảng chi tiết (`pp`).
    pub panel_pop: RwSignal<TaskPop>,
    /// Vừa ghi xong một thay đổi, bảng chi tiết hiện "Đã lưu" trong 1,5 giây.
    pub saved: RwSignal<bool>,
    /// Việc vừa tick mà Effort còn là mặc định: thông báo có thêm nút chọn lại.
    pub just: RwSignal<Option<Id>>,

    // ---- Zét
    pub talk: RwSignal<Option<Talk>>,
    /// Chữ đang gõ trong ô trả lời của Zét, và câu đang chọn trong ba câu hỏi Result.
    pub talk_text: RwSignal<String>,
    pub talk_ask: RwSignal<usize>,
    /// Đặt con trỏ vào ô trả lời khi vừa hiện (`askFocus`).
    pub talk_focus: RwSignal<bool>,
    pub ask: RwSignal<Option<AskBox>>,
    /// `idle`, `jump-a`, `jump-b`, `wave`, `think`, `happy`.
    pub mood: RwSignal<&'static str>,

    // ---- Khung chat và giọng nói, do `views/` dùng
    /// Khung chat đang mở.
    pub zet: RwSignal<bool>,
    pub chat: RwSignal<Vec<Msg>>,
    pub chat_text: RwSignal<String>,
    pub chat_busy: RwSignal<bool>,
    pub chat_focus: RwSignal<bool>,
    /// Id trong lịch sử của cuộc trò chuyện đang mở. Trống là chưa cất lần nào.
    pub chat_id: StoredValue<Id>,
    /// Id đã cấp cho tin gần nhất. Không quay lại khi đổi cuộc, nên câu trả lời tới muộn không sửa nhầm tin của cuộc khác.
    pub chat_seq: StoredValue<u32>,
    /// Bảng đang đè lên khung chat: `""` là không, `past` là lịch sử, `trace` là Tracing.
    pub chat_panel: RwSignal<&'static str>,
    pub chat_past: RwSignal<Vec<blitz_core::wire::ChatSaved>>,
    pub chat_trace: RwSignal<blitz_core::wire::Tracing>,
    /// Micro của khung chat: `""` là nghỉ, `open` đang xin micro, `listen` đang nghe, `think` đang đổi thành chữ.
    pub chat_mic: RwSignal<&'static str>,
    pub voice: RwSignal<Option<Voice>>,
    /// Câu vừa nói mà thanh Add task đang giữ.
    pub spoken: RwSignal<Option<Spoken>>,
    /// Những task khác tách ra từ câu đó, sẽ được thêm cùng lúc với `draft`.
    pub more: RwSignal<Vec<Draft>>,
    /// Không gọi được AI (mất mạng hoặc chưa đăng nhập). Khung chat và giọng nói khi đó chỉ ghi lại thành việc.
    pub offline: RwSignal<bool>,

    // ---- Menu, kéo thả
    pub menu: RwSignal<Option<MenuBox>>,
    pub drag: RwSignal<Option<Carry>>,
    /// Đang ở trên chỗ thả nào, đúng chữ trong `data-drop`.
    pub over: RwSignal<String>,
    pub gap: RwSignal<Gap>,
    /// Section đang được dời.
    pub moving: RwSignal<Option<Moving>>,
    pub pull: RwSignal<Option<Pull>>,
    /// Chỗ của bóng đang kéo, trước khi con trỏ di lần đầu (`ghostAt`).
    pub ghost: RwSignal<(f64, f64)>,
    /// Điểm đang chỉ trên bản đồ ưu tiên (`aim`), do bản đồ báo.
    pub aim: StoredValue<Option<Spot>>,

    // ---- Chỉ trên điện thoại
    /// Ngăn kéo thư mục đang mở.
    pub nav: RwSignal<bool>,
    /// Ô tìm đang thay thanh trên.
    pub find: RwSignal<bool>,
    /// Tấm "Chưa có ngày" đang mở.
    pub noday: RwSignal<bool>,
    /// Việc vừa được thả, đang chờ kéo cạnh (`pick`).
    pub held: RwSignal<Option<Id>>,

    // ---- Vài thứ chỉ sống một nhịp
    /// Việc vừa đổi, sáng lên 1,4 giây.
    pub flash: RwSignal<Option<Id>>,
    /// Việc và Habit vừa tick, còn đứng lại 0,9 giây.
    pub hold: RwSignal<Vec<Id>>,
    /// Vừa kéo xong: cú bấm trình duyệt gửi theo sau thì bỏ qua.
    pub skip: StoredValue<bool>,
    /// Đang dời một Section, nên vuốt không được cuộn bảng (`carry`).
    pub carrying: StoredValue<bool>,
    /// Đang cất mấy lượt file cho việc đang soạn, và có phải thêm việc đó ngay khi cất xong không.
    pub taking: StoredValue<(u32, bool)>,
    /// Bề ngang của vùng chính (`w`) và của cả màn (`rw`).
    pub w: RwSignal<f64>,
    pub rw: RwSignal<f64>,
    /// Bố cục của lần dựng trước, để biết máy vừa xoay (`turned`).
    stood: StoredValue<bool>,
    timers: StoredValue<HashMap<String, TimeoutHandle>>,
}

/// Điện thoại mở ra ở kiểu List, máy tính ở Kanban.
fn first_look(phone: bool) -> Look {
    if phone { Look::List } else { Look::Board }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    /// Gọi ở gốc app, sau khi đã có `App` và `Frame`.
    pub fn new() -> State {
        let app = App::here();
        let kit::screen::Frame { phone, touch, .. } = kit::screen::Frame::here();
        let (place, group) = (RwSignal::<Place>::default(), RwSignal::<Group>::default());
        let (filter, q) = (RwSignal::<Filter>::default(), RwSignal::<String>::default());
        let look = RwSignal::new(first_look(phone));
        let (hold, flash) = (RwSignal::<Vec<Id>>::default(), RwSignal::<Option<Id>>::default());
        let view = move || View {
            place: place.get(),
            group: group.get(),
            filter: filter.get(),
            search: q.get(),
            hold: hold.get().into_iter().chain(flash.get()).collect(),
        };
        let seen = Memo::new(move |_| Seen {
            place: place.get(),
            searching: q.with(|q| !q.trim().is_empty()),
            group: group.get(),
            lit: filter.with(|f| f.count() > 0),
        });
        let lanes = app.memo(move |d, clock| list::lanes(d, clock, &view()));
        State {
            app,
            phone,
            touch,
            stood: StoredValue::new(phone),
            lanes,
            cards: app.memo(move |d, clock| lanes.with(|l| seen.with(|s| cards(d, clock.today(), l, s)))),
            loose: app.memo(move |d, _| seen.with(|s| loose(d, s))),
            root: NodeRef::new(),
            board: NodeRef::new(),
            bar_box: NodeRef::new(),
            bar_in: NodeRef::new(),
            search: NodeRef::new(),
            ghost_box: NodeRef::new(),
            place,
            look,
            span: RwSignal::default(),
            day: RwSignal::default(),
            sort: app.memo(move |d, _| place.with(|p| list::sort_of(d, p))),
            group,
            filter,
            q,
            folded: RwSignal::default(),
            bare: RwSignal::default(),
            only_results: RwSignal::default(),
            draft: RwSignal::default(),
            seat: RwSignal::default(),
            bar: RwSignal::default(),
            big: RwSignal::default(),
            deep: RwSignal::default(),
            sent: RwSignal::default(),
            pop: RwSignal::default(),
            inline: RwSignal::default(),
            inline_text: RwSignal::default(),
            naming: RwSignal::default(),
            form: RwSignal::default(),
            sel: RwSignal::default(),
            fresh: RwSignal::default(),
            panel_pop: RwSignal::default(),
            saved: RwSignal::default(),
            just: RwSignal::default(),
            talk: RwSignal::default(),
            talk_text: RwSignal::default(),
            talk_ask: RwSignal::default(),
            talk_focus: RwSignal::default(),
            ask: RwSignal::default(),
            mood: RwSignal::new("idle"),
            zet: RwSignal::default(),
            chat: RwSignal::default(),
            chat_text: RwSignal::default(),
            chat_busy: RwSignal::default(),
            chat_focus: RwSignal::default(),
            chat_id: StoredValue::default(),
            chat_seq: StoredValue::default(),
            chat_panel: RwSignal::default(),
            chat_past: RwSignal::default(),
            chat_trace: RwSignal::default(),
            chat_mic: RwSignal::default(),
            voice: RwSignal::default(),
            spoken: RwSignal::default(),
            more: RwSignal::default(),
            offline: RwSignal::default(),
            menu: RwSignal::default(),
            drag: RwSignal::default(),
            over: RwSignal::default(),
            gap: RwSignal::default(),
            moving: RwSignal::default(),
            pull: RwSignal::default(),
            ghost: RwSignal::new((-400.0, -400.0)),
            aim: StoredValue::new(None),
            nav: RwSignal::default(),
            find: RwSignal::default(),
            noday: RwSignal::default(),
            held: RwSignal::default(),
            flash,
            hold,
            skip: StoredValue::new(false),
            carrying: StoredValue::new(false),
            taking: StoredValue::default(),
            w: RwSignal::new(if phone { 412.0 } else { 1092.0 }),
            rw: RwSignal::new(if phone { 412.0 } else { 1440.0 }),
            timers: StoredValue::default(),
        }
    }

    /// Lấy từ context, hoặc tạo mới khi màn được vẽ riêng.
    pub fn here() -> State {
        use_context().unwrap_or_else(State::new)
    }

    /// Vẫn trạng thái này, cho bố cục kia: xoay tablet thì chỗ đang đứng, việc đang mở và chữ đang gõ còn nguyên.
    /// Chỉ kiểu xem đổi theo, nếu nó đang là kiểu mặc định của bố cục cũ.
    pub fn turned(self, phone: bool) -> State {
        if self.stood.get_value() != phone {
            self.stood.set_value(phone);
            batch(|| {
                self.nav.set(false);
                self.menu.set(None);
                self.pop.set(Pop::Shut);
                if self.look.get_untracked() == first_look(!phone) {
                    self.look.set(first_look(phone));
                }
            });
        }
        State { phone, ..self }
    }

    /// Ô tìm đang có chữ.
    pub fn searching(self) -> bool {
        self.q.with(|q| !q.trim().is_empty())
    }

    /// Hẹn giờ có tên: hẹn lại cùng tên thì bỏ lần hẹn trước.
    pub fn later(self, name: impl Into<String>, ms: u64, f: impl FnOnce() + 'static) {
        let name = name.into();
        self.never(&name);
        if let Ok(t) = set_timeout_with_handle(f, Duration::from_millis(ms)) {
            self.timers.update_value(|all| {
                all.insert(name, t);
            });
        }
    }

    pub fn never(self, name: &str) {
        let old = self.timers.try_update_value(|all| all.remove(name)).flatten();
        old.iter().for_each(TimeoutHandle::clear);
    }

    /// Làm sáng một việc trong 1,4 giây.
    pub fn light(self, id: impl Into<Id>) {
        self.flash.set(Some(id.into()));
        self.later("flash", 1400, move || self.flash.set(None));
    }

    /// Giữ một việc hoặc Habit vừa tick đứng lại 0,9 giây.
    pub fn keep(self, id: impl Into<Id>) {
        let id: Id = id.into();
        self.hold.update(|h| {
            if !h.contains(&id) {
                h.push(id.clone());
            }
        });
        self.later(format!("hold:{id}"), 900, move || self.hold.update(|h| h.retain(|x| *x != id)));
    }

    /// Zét phản ứng: `jump`, `wave`, `think`...
    pub fn react(self, how: &'static str) {
        let jump = if self.mood.get_untracked() == "jump-a" { "jump-b" } else { "jump-a" };
        self.mood.set(if how == "jump" { jump } else { how });
        self.later("mood", if how == "wave" { 2300 } else { 760 }, move || self.mood.set("idle"));
    }
}

/// Khóa của một nhóm, đúng chữ bản vẽ đặt trong `data-sec` và `data-drop="section:..."`.
pub fn lane_id(key: &Key, today: Day) -> String {
    let opt = |o: &Option<Id>| o.clone().unwrap_or_default();
    match key {
        Key::Section(id) => id.clone(),
        Key::Loose(f) => format!("v:loose:{}", opt(f)),
        Key::Folder(f) => format!("v:at:{}", f.as_deref().unwrap_or(blitz_core::INBOX)),
        Key::Picks => "v:pick".into(),
        Key::Due => "v:due".into(),
        Key::Today => "v:today".into(),
        Key::Carried => "v:old".into(),
        Key::Habits => "v:habit".into(),
        Key::Priority(p) => format!("v:pr:{}", p.as_str()),
        Key::Effort(e) => format!("v:ef:{}", *e as usize),
        Key::Tag(t) => format!("v:tag:{}", opt(t)),
        Key::Day(d) => format!("v:day:{}", d.map(|d| (d - today).num_days().to_string()).unwrap_or_default()),
        Key::Before => "v:day:old".into(),
        Key::Found => "v:q".into(),
        Key::Done(n) => format!("v:a{n}"),
        Key::Everything => "v:none:".into(),
    }
}
