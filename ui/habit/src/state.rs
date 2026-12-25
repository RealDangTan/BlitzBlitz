//! Trạng thái giao diện của màn Habit. Sống ở gốc app, nên rời màn rồi quay lại vẫn thấy đúng khoảng đang xem,
//! habit đang mở và chỗ canvas đang được kéo tới.

use crate::plan::{Looks, Plan, Xy};
use crate::prelude::*;
use crate::screen::camera::Aim;
use crate::screen::drag::{Grip, What};
use crate::screen::scene::{Scene, ask, scene};
use blitz_core::habits::Span;
use kit::geo::Camera;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Duration;

/// Habit mới đang viết dở.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub step: FormStep,
    pub title: String,
    pub icon: String,
    pub hue: Hue,
    /// Người dùng đã tự chọn màu, nên đổi section không đổi màu theo.
    pub own: bool,
    pub group: Id,
    /// Chỗ người dùng đã chọn cho habit này trên canvas. Trống thì app tự tìm chỗ cạnh section.
    pub at: Option<(f64, f64)>,
    pub goal: Option<u8>,
    pub weekdays: Vec<u8>,
    pub daily: u8,
    pub cue: CueDraft,
    /// "đọc sách mỗi ngày", đứng sau "Mình là người".
    pub who: String,
    pub least: String,
    pub full: String,
    /// Làm xong thì mời kể lại.
    pub journal: bool,
}

/// Menu đang mở và chỗ của nó trong khung màn.
#[derive(Clone, PartialEq)]
pub struct Pop {
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub items: Vec<MenuItem>,
}

/// Ô chữ sửa tại chỗ. Chữ đang gõ giữ ở đây và lưu sau khi ngừng gõ một nhịp.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    Name(Id),
    Least(Id),
    Full(Id),
    Fun(Id),
    Identity(Id),
    Group(Id),
    Pin(Id),
}

#[derive(Clone, Copy)]
pub struct State {
    pub app: App,
    pub phone: bool,
    pub touch: bool,
    /// Bố cục mà `plan` đang xếp theo. Luôn bằng `phone` của màn đang hiện (`turned`).
    stood: RwSignal<bool>,
    pub(crate) span: RwSignal<Span>,
    /// Habit đang mở chi tiết, tháng đang xem trong đó, và có đang đổi icon, màu, section không.
    pub(crate) sel: RwSignal<Option<Id>>,
    pub(crate) month: RwSignal<Day>,
    pub(crate) editing: RwSignal<bool>,
    /// Ngày vừa bấm trên lịch.
    pub(crate) day: RwSignal<Option<Day>>,
    /// Cue đang sửa trong chi tiết.
    pub(crate) cue: RwSignal<Option<CueDraft>>,
    /// Đang mở phần bản nhẹ trong chi tiết, khi habit chưa có bản nào.
    pub(crate) amounts: RwSignal<bool>,
    /// Form tạo habit đang mở.
    pub form: RwSignal<Option<Form>>,
    pub(crate) edit_sec: RwSignal<Option<Id>>,
    pub(crate) edit_item: RwSignal<Option<Id>>,
    pub(crate) hover_item: RwSignal<Option<Id>>,
    /// Habit vừa đụng tới, đứng trên các bong bóng khác.
    pub(crate) last: RwSignal<Option<Id>>,
    /// Section vừa dùng, để habit mới rơi vào đó.
    pub(crate) last_sec: RwSignal<Id>,
    pub(crate) menu: RwSignal<Option<Pop>>,
    /// Đổi số thì bong bóng nảy và bắn giấy.
    pub(crate) burst: RwSignal<BTreeMap<Id, u32>>,
    /// Đang kể lại ngày nào của habit nào.
    pub(crate) log: RwSignal<Option<(Id, Day)>>,
    /// Habit có bản nhẹ vừa được ghi, và số của câu báo nói về lần ghi đó.
    pub(crate) just: RwSignal<Option<(Id, u32)>>,
    pub(crate) typed: RwSignal<BTreeMap<Field, String>>,

    /// Đang kéo gì. Món đã có trên canvas thì `lift` giữ tiếp tới khi lưu xong, để nó không chạy về chỗ cũ rồi mới tới.
    pub(crate) drag: RwSignal<Option<What>>,
    pub(crate) lift: RwSignal<Option<What>>,
    /// Thứ đang kéo đã đi bao xa trên canvas, hoặc món từ khay đang ở đâu trên màn.
    pub(crate) pull: RwSignal<Xy>,
    /// Section đang nằm dưới thứ được kéo.
    pub(crate) over: RwSignal<Option<Id>>,
    /// Bản tạm của ghi chú hay ảnh đang được kéo cỡ.
    pub(crate) size: RwSignal<Option<(Id, f64, f64)>>,
    pub(crate) grip: StoredValue<Option<Grip>>,
    pub(crate) hand: StoredValue<Option<Drag>>,
    /// Các ngón đang chạm canvas, và đã có hai ngón kể từ lúc ngón đầu chạm xuống chưa.
    pub(crate) fingers: StoredValue<Vec<(i32, Xy)>>,
    pub(crate) pinched: StoredValue<bool>,
    /// Vừa kéo xong, nên cú bấm tới ngay sau đó không tính.
    pub(crate) skip: StoredValue<bool>,

    pub(crate) camera: RwSignal<Camera>,
    /// Đang bay, nên canvas trượt tới. Lúc khác thì camera đổi là canvas theo ngay.
    pub(crate) fly: RwSignal<bool>,
    /// Người dùng đã tự dời hoặc thu phóng. Chưa thì camera luôn cho thấy trọn mọi thứ.
    pub(crate) own: StoredValue<bool>,
    /// Đang nhìn vào một thứ, và camera với `own` trước lúc đó, để xong thì trở về.
    pub(crate) aim: StoredValue<Option<Aim>>,
    pub(crate) back: StoredValue<Option<(Camera, bool)>>,
    /// Nút bàn tay đang bật: kéo ở đâu cũng là dời canvas.
    pub(crate) palm: RwSignal<bool>,

    /// Cỡ của cả màn, và của phần canvas hiện ra.
    pub(crate) w: RwSignal<f64>,
    pub(crate) h: RwSignal<f64>,
    pub(crate) room: RwSignal<Xy>,
    pub(crate) form_h: RwSignal<f64>,
    /// Bề cao chia bề ngang của những ảnh đã tải xong.
    pub(crate) ratios: RwSignal<BTreeMap<String, f64>>,
    /// Đã xếp chỗ lần đầu xong, từ giờ camera bay tới nơi và bong bóng lớn dần chứ không nhảy ngay.
    pub(crate) glide: RwSignal<bool>,
    pub(crate) main: NodeRef<html::Main>,
    pub(crate) view: NodeRef<html::Div>,
    pub(crate) world: NodeRef<html::Div>,
    pub(crate) name_in: NodeRef<html::Input>,
    /// Nút đã mở menu, để Esc trả con trỏ về đó.
    pub(crate) opener: StoredValue<Option<web_sys::HtmlElement>, LocalStorage>,

    pub(crate) scene: Memo<Scene>,
    pub(crate) plan: Memo<Plan>,
    pub(crate) ranks: StoredValue<BTreeMap<String, BTreeMap<Id, u32>>>,
    /// Các lần ghi xếp hàng ở đây.
    pub(crate) line: StoredValue<Arc<futures::lock::Mutex<()>>>,
    timers: StoredValue<HashMap<String, TimeoutHandle>>,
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
        let stood = RwSignal::new(phone);
        let span = RwSignal::new(Span::default());
        let form = RwSignal::new(None);
        let typed = RwSignal::new(BTreeMap::new());
        let (w, h) = (RwSignal::new(if phone { 412.0 } else { 1366.0 }), RwSignal::new(if phone { 774.0 } else { 900.0 }));
        let ratios = RwSignal::new(BTreeMap::new());
        let ranks = StoredValue::default();
        let looks = StoredValue::new(Looks::new());

        let scene = app.memo(move |d, clock| typed.with(|t| ratios.with(|r| scene(d, clock, span.get(), t, r))));
        let plan = Memo::new(move |_| {
            let wide = if stood.get() { w.get() } else { 0.0 };
            let about = span.get().label();
            let ask = scene.with(|s| form.with(|f| ask(s, f.as_ref(), wide, about, ranks)));
            looks.try_update_value(|l| ask.plan(l, about)).unwrap_or_default()
        });
        State {
            app,
            phone,
            touch,
            stood,
            span,
            sel: RwSignal::new(None),
            month: RwSignal::new(app.now().today()),
            editing: RwSignal::new(false),
            cue: RwSignal::new(None),
            amounts: RwSignal::new(false),
            day: RwSignal::new(None),
            form,
            edit_sec: RwSignal::new(None),
            edit_item: RwSignal::new(None),
            hover_item: RwSignal::new(None),
            last: RwSignal::new(None),
            last_sec: RwSignal::new(Id::new()),
            menu: RwSignal::new(None),
            burst: RwSignal::new(BTreeMap::new()),
            log: RwSignal::new(None),
            just: RwSignal::new(None),
            typed,
            drag: RwSignal::new(None),
            lift: RwSignal::new(None),
            pull: RwSignal::new((0.0, 0.0)),
            over: RwSignal::new(None),
            size: RwSignal::new(None),
            grip: StoredValue::new(None),
            hand: StoredValue::new(None),
            fingers: StoredValue::default(),
            pinched: StoredValue::new(false),
            skip: StoredValue::new(false),
            camera: RwSignal::new(Camera::default()),
            fly: RwSignal::new(false),
            own: StoredValue::new(false),
            aim: StoredValue::new(None),
            back: StoredValue::new(None),
            palm: RwSignal::new(false),
            w,
            h,
            room: RwSignal::new((0.0, 0.0)),
            form_h: RwSignal::new(474.0),
            ratios,
            glide: RwSignal::new(false),
            main: NodeRef::new(),
            view: NodeRef::new(),
            world: NodeRef::new(),
            name_in: NodeRef::new(),
            opener: StoredValue::new_local(None),
            scene,
            plan,
            ranks,
            line: StoredValue::default(),
            timers: StoredValue::default(),
        }
    }

    /// Lấy từ context, hoặc tạo mới khi màn được vẽ riêng.
    pub fn here() -> State {
        use_context().unwrap_or_else(State::new)
    }

    /// Vẫn trạng thái này, cho bố cục kia. Dùng khi xoay tablet.
    pub fn turned(self, phone: bool) -> State {
        if self.stood.get_untracked() != phone {
            self.stood.set(phone);
            self.own.set_value(false);
            self.back.set_value(None);
        }
        State { phone, ..self }
    }

    /// Hẹn giờ có tên: hẹn lại cùng tên thì bỏ lần hẹn trước.
    pub(crate) fn later(self, name: impl Into<String>, ms: u64, f: impl FnOnce() + 'static) {
        let name = name.into();
        self.never(&name);
        if let Ok(t) = set_timeout_with_handle(f, Duration::from_millis(ms)) {
            self.timers.update_value(|all| {
                all.insert(name, t);
            });
        }
    }

    pub(crate) fn never(self, name: &str) {
        let old = self.timers.try_update_value(|all| all.remove(name)).flatten();
        old.iter().for_each(TimeoutHandle::clear);
    }

    /// Đang gõ ngay trên canvas. Điện thoại khi đó cất khay công cụ.
    pub(crate) fn writing(self) -> bool {
        self.edit_item.with(Option::is_some) || self.edit_sec.with(Option::is_some)
    }

    /// Bỏ những gì chỉ có nghĩa trong lúc màn đang mở, và xếp lại hạng theo số lần mới nhất.
    pub(crate) fn freshen(self) {
        self.glide.set(false);
        self.menu.set(None);
        self.log.set(None);
        self.drag.set(None);
        self.lift.set(None);
        self.over.set(None);
        self.size.set(None);
        self.fly.set(false);
        self.palm.set(false);
        self.hover_item.set(None);
        self.edit_item.set(None);
        self.edit_sec.set(None);
        self.ranks.set_value(BTreeMap::new());
    }
}
