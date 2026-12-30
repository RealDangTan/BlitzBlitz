//! Trạng thái của lớp trên desktop, và việc mở đóng thanh. Thứ gì phải nhớ lâu thì nằm trong dữ liệu (`App`) hoặc
//! trong cài đặt của máy (`app.local`), không nằm ở đây. Việc khi bấm ở `acts.rs`, khi kéo và ghi chú ở `hold.rs`.

use super::inbox::Inbox;
use super::place::{BAR, Nook, Stage};
use super::pomo::{Aim, Host, Panel};
use super::tuck;
use crate::prelude::*;
use blitz_core::remind::{self, Card, Reminder, What};
use blitz_core::wire::{Adrift, Drift, Local, Widget, WidgetKind};
use std::collections::HashMap;
use std::time::Duration;
use wasm_bindgen::JsCast;

type Point = (f64, f64);

/// Thứ ghim được ra desktop.
#[derive(Clone, Debug, PartialEq)]
pub enum Thing {
    Widget(WidgetKind),
    Note(Id),
}

impl Thing {
    /// Tên của nó khi báo cho màn hình khác.
    pub(super) fn adrift(&self) -> Adrift {
        match self {
            Thing::Widget(kind) => Adrift::Widget(*kind),
            Thing::Note(id) => Adrift::Note(id.clone()),
        }
    }
}

/// Thứ đang được kéo ở cửa sổ này, hoặc vừa được kéo từ màn hình khác sang. Chưa thả thì chưa ghi vào máy.
#[derive(Clone, Debug, PartialEq)]
pub struct Carry {
    pub thing: Thing,
    pub at: Point,
    /// Thả ra lúc này thì nép vào đây.
    pub nook: Option<Nook>,
    /// Đang cầm cái tai ở mép, chứ không phải cả khối.
    pub tab: bool,
    /// Nhấc từ trong thanh ra, không phải dời chỗ thứ đã ghim.
    pub from_bar: bool,
    /// Đang ở trên thanh: thả ra lúc này thì đứng vào đây.
    pub slot: Option<Slot>,
}

impl Carry {
    /// Vẫn chưa kéo ra khỏi thanh, tức là chỉ đang xếp lại chỗ. Bản đang ghim ngoài desktop, nếu có, thì đứng yên.
    pub fn inside(&self) -> bool {
        self.from_bar && self.slot.is_some()
    }
}

/// Chỗ sắp đứng vào trong thanh, xem [`super::place::slot`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    /// Con chuột.
    pub cursor: Point,
    pub next: Option<WidgetKind>,
    pub line: Option<f64>,
}

/// Thứ đang mở cạnh Zét, hay menu của một widget trong thanh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pop {
    Inbox,
    /// Menu chuột phải, mở ở chỗ con chuột.
    Menu(Point),
    /// Menu chuột phải của một widget trong thanh.
    Order(WidgetKind, Point),
}

/// Zét đang có mặt trên desktop kiểu nào.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    /// Vừa nhảy từ dưới lên.
    Up,
    Here,
    /// Đang nhảy xuống để đi hẳn.
    Down,
}

#[derive(Clone, Copy)]
pub struct State {
    pub app: App,
    pub stage: RwSignal<Stage>,
    /// Chân Zét cách đáy cửa sổ bao nhiêu.
    pub floor: RwSignal<f64>,
    pub root: NodeRef<html::Div>,
    pub bar: NodeRef<html::Div>,
    // ---- Thanh
    pub open: RwSignal<bool>,
    pub dwell: RwSignal<bool>,
    /// Vừa đóng bằng Esc: chuột phải ra khỏi góc rồi vào lại mới mở nữa.
    shut: StoredValue<bool>,
    /// Chuột đã vào thanh lần nào từ lúc mở chưa. Mở bằng phím tắt thì chuột còn ở nơi khác, chưa tính là rời.
    entered: StoredValue<bool>,
    pub game: RwSignal<bool>,
    /// Người dùng đã đóng trò chơi, cho tới khi thanh khép lại.
    pub no_game: RwSignal<bool>,
    // ---- Thứ đang ghim
    pub carry: RwSignal<Option<Carry>>,
    /// Thứ đang kéo ở cửa sổ này mà con chuột đã sang màn hình khác. Bên đó vẽ nó, nên ở đây thì ẩn đi.
    pub away: RwSignal<Option<Adrift>>,
    /// Tin chưa gửi cho màn hình kia, và có tin nào đang trên đường không, xem [`State::drift`].
    pub(super) ferry: StoredValue<(Option<Option<Drift>>, bool)>,
    /// Đang giữ chuột trên một thứ kéo được, kể cả khi chưa nhúc nhích.
    pub held: RwSignal<bool>,
    pub(super) moved: StoredValue<bool>,
    /// Ghi chú đang được kéo đổi cỡ, và cỡ của nó lúc này. Thả ra mới ghi vào máy.
    pub sizing: RwSignal<Option<(Id, Point)>>,
    pub top: RwSignal<Option<Thing>>,
    /// Mọi thứ đang nép vào mép ở cửa sổ này, và thứ nào đang trượt hẳn ra.
    pub nooks: Memo<Vec<(Thing, Nook)>>,
    pub out: RwSignal<Option<Thing>>,
    pub picked: RwSignal<Option<Id>>,
    /// Ghi chú vừa tạo, đợi hiện ra để đặt con trỏ vào.
    pub fresh: StoredValue<Option<Id>>,
    /// Chữ đang gõ trong một ghi chú, trước khi được lưu.
    pub typing: RwSignal<Option<(Id, String)>>,
    /// Ô thêm việc trong thanh và trên desktop.
    pub text: RwSignal<String>,
    pub text2: RwSignal<String>,
    // ---- Pomodoro
    /// Việc chọn sẵn khi chưa chạy lượt nào.
    pub aim: RwSignal<Aim>,
    /// Độ dài vừa bấm, trước khi được lưu.
    pub minutes: RwSignal<Option<u16>>,
    /// Bảng đang mở trong đồng hồ, và chữ đang tìm trong bảng chọn việc.
    pub panel: RwSignal<Option<(Host, Panel)>>,
    pub find: RwSignal<String>,
    /// Giờ nghỉ mà người dùng đã trả lời "xong việc này chưa".
    pub asked: RwSignal<Option<Id>>,
    pub second: RwSignal<u32>,
    // ---- Zét
    pub mood: RwSignal<Option<&'static str>>,
    pub say: RwSignal<String>,
    /// Chỗ đứng khi đang bị kéo hoặc sau khi đi dạo. Trống thì theo chỗ đã cất, xem [`State::feet`].
    pub zet: RwSignal<Option<Point>>,
    pub walk: RwSignal<Option<u32>>,
    /// Bước chân đang chạy khi đi dạo.
    pub(super) steps: StoredValue<Option<web_sys::Animation>, LocalStorage>,
    pub stand: RwSignal<Option<Stand>>,
    pub pop: RwSignal<Option<Pop>>,
    pub inbox: Inbox,
    pub due: RwSignal<Vec<Reminder>>,
    /// Thẻ nhắc đang hiện ở cửa sổ này.
    pub card: Memo<Option<Card>>,
    /// Lời nhắc của việc đặt "Nhắc to", phủ cả màn hình thay cho thẻ nhắc.
    pub loud: Memo<Option<Card>>,
    /// Ô thêm nhanh đang mở, và lần mở thứ mấy.
    pub quick: RwSignal<Option<u32>>,
    /// Đang kéo một file của Kệ sang app khác. Nó đi ngang qua kệ thì không phải là file mới.
    pub giving: StoredValue<bool>,
    /// Đổi mỗi khi một widget hiện, ẩn hay dời chỗ mà không có dữ liệu nào đổi, để đo lại vùng nhận chuột.
    pub drawn: RwSignal<u32>,
    pub(super) turn: StoredValue<usize>,
    timers: StoredValue<HashMap<&'static str, TimeoutHandle>>,
}

/// Cài đặt của một widget.
pub fn widget(local: &Local, kind: WidgetKind) -> Widget {
    local.widget(kind)
}

/// Việc này đặt "Nhắc to", và người dùng không tắt kiểu nhắc đó.
fn is_loud(app: App, d: &Data, r: &Reminder) -> bool {
    r.what == What::Task && d.tasks.get(&r.id).is_some_and(|t| t.loud) && app.local.with(|l| widget(l, WidgetKind::Loud).on)
}

/// Chỗ người dùng đã kéo thẻ của lời nhắc này tới, nếu có.
pub(super) fn card_spot(l: &Local, c: &Card) -> Option<(i32, i32)> {
    l.card_at.as_ref().filter(|(id, at, _)| *id == c.id && *at == c.at).map(|(.., spot)| *spot)
}

/// Cửa sổ này có phải chỗ của Zét không. Zét đang tắt thì là màn hình chính. Thẻ nhắc chưa ai kéo cũng hiện ở đây.
pub(super) fn hosts(app: App, stage: RwSignal<Stage>) -> bool {
    let zet = app.local.with(|l| widget(l, WidgetKind::Zet));
    stage.with(|s| !s.low && s.owns(zet.at.filter(|_| zet.on && zet.desk)))
}

/// Người dùng có cho app tự bật thứ gì đó lên desktop không, xem [`Local::popup`].
pub(super) fn pops(app: App) -> bool {
    app.local.with(|l| l.popup)
}

pub fn pinned_name(kind: WidgetKind) -> &'static str {
    match kind {
        WidgetKind::Today => t!("Hôm nay"),
        WidgetKind::Habit => t!("Habit hôm nay"),
        WidgetKind::Pomo => t!("đồng hồ Pomodoro"),
        WidgetKind::Note => t!("ghi chú"),
        WidgetKind::Zet => t!("Zét"),
        WidgetKind::Game => t!("trò Zét nhảy"),
        _ => kind.label(),
    }
}

impl State {
    pub fn new(app: App, stage: RwSignal<Stage>, floor: f64) -> State {
        let carry = RwSignal::new(None);
        let waiting = move |d: &Data, loud: bool| app.due.with(|l| l.iter().filter(|r| is_loud(app, d, r) == loud).cloned().collect::<Vec<_>>());
        // Người dùng không cho hiện ra desktop thì lời nhắc nào cũng chỉ nằm trong cửa sổ chính, kể cả "Nhắc to".
        let shown = move || pops(app) && hosts(app, stage);
        let card = app.memo(move |d, clock| {
            // Habit vừa ghi xong ở cửa sổ này: thẻ ở lại đây tới khi ăn mừng và kể xong.
            if let Some(c) = app.won.get() {
                return Some(c);
            }
            let c = remind::card(d, clock, &waiting(d, false))?;
            // Thẻ đang được kéo từ màn hình khác sang đây, hoặc đã bị kéo đi: theo chỗ đó.
            let coming = app.drift.with(|d| d.as_ref().is_some_and(|d| d.what == Adrift::Card));
            let here = coming || match app.local.with(|l| card_spot(l, &c)) {
                Some(spot) => pops(app) && stage.with(|s| !s.low && s.owns(Some(spot))),
                None => shown(),
            };
            here.then_some(c)
        });
        let loud = app.memo(move |d, clock| if shown() { remind::card(d, clock, &waiting(d, true)) } else { None });
        State {
            app,
            stage,
            floor: RwSignal::new(floor),
            root: NodeRef::new(),
            bar: NodeRef::new(),
            open: RwSignal::new(false),
            dwell: RwSignal::new(false),
            shut: StoredValue::new(false),
            entered: StoredValue::new(false),
            game: RwSignal::new(false),
            no_game: RwSignal::new(false),
            carry,
            away: RwSignal::new(None),
            ferry: StoredValue::new((None, false)),
            held: RwSignal::new(false),
            moved: StoredValue::new(false),
            sizing: RwSignal::new(None),
            top: RwSignal::new(None),
            nooks: tuck::row(app, stage, carry),
            out: RwSignal::new(None),
            picked: RwSignal::new(None),
            fresh: StoredValue::new(None),
            typing: RwSignal::new(None),
            text: RwSignal::new(String::new()),
            text2: RwSignal::new(String::new()),
            aim: RwSignal::new(Aim::First),
            minutes: RwSignal::new(None),
            panel: RwSignal::new(None),
            find: RwSignal::new(String::new()),
            asked: RwSignal::new(None),
            second: RwSignal::new(0),
            mood: RwSignal::new(None),
            say: RwSignal::new(String::new()),
            zet: RwSignal::new(None),
            walk: RwSignal::new(None),
            steps: StoredValue::new_local(None),
            stand: RwSignal::new(None),
            pop: RwSignal::new(None),
            inbox: Inbox::default(),
            due: app.due,
            card,
            loud,
            quick: RwSignal::new(None),
            giving: StoredValue::new(false),
            drawn: RwSignal::new(0),
            turn: StoredValue::new(0),
            timers: StoredValue::new(HashMap::new()),
        }
    }

    pub fn here() -> State {
        expect_context()
    }

    pub(super) fn offer_undo(self, text: impl Into<String>, undo: impl Fn() + Send + Sync + 'static) {
        self.app.say_button(text, t!("Hoàn tác"), move |()| {
            self.app.said.set(None);
            undo();
        });
    }

    // ---- Hẹn giờ

    /// Lớp này đã bị gỡ. Hỏi trước khi đọc bất cứ thứ gì ở đây sau một lần đợi, vì đọc thứ đã gỡ thì sập cả trang.
    pub(super) fn gone(self) -> bool {
        self.timers.is_disposed()
    }

    /// Làm sau `ms`. Hẹn lại cùng tên thì lần hẹn trước bị bỏ.
    pub fn later(self, name: &'static str, ms: u64, f: impl FnOnce() + 'static) {
        self.stop(name);
        let run = move || {
            if self.timers.try_update_value(|t| t.remove(name)).is_some() {
                f();
            }
        };
        if let Ok(h) = set_timeout_with_handle(run, Duration::from_millis(ms)) {
            self.timers.update_value(|t| {
                t.insert(name, h);
            });
        }
    }

    pub fn stop(self, name: &'static str) {
        if let Some(h) = self.timers.try_update_value(|t| t.remove(name)).flatten() {
            h.clear();
        }
    }

    // ---- Ô thêm nhanh

    pub fn open_quick(self) {
        self.quick.update(|n| *n = Some(n.unwrap_or(0) + 1));
        // Cửa sổ này có thể đang ẩn: đợi phần nền hiện nó ra rồi mới xin bàn phím.
        self.later("quick", 90, move || self.wake());
    }

    /// Đóng ô thêm nhanh và trả bàn phím về app người dùng đang dùng dở.
    pub fn close_quick(self) {
        if self.quick.with_untracked(Option::is_none) {
            return;
        }
        self.quick.set(None);
        if bridge::is_native() {
            spawn_local(async {
                let _ = api::give_back().await;
            });
        }
    }

    pub(super) fn waiting(self, name: &'static str) -> bool {
        self.timers.with_value(|t| t.contains_key(name))
    }

    pub fn stop_all(self) {
        self.timers.try_update_value(|t| t.drain().for_each(|(_, h)| h.clear()));
    }

    // ---- Cài đặt của máy

    pub fn widget(self, kind: WidgetKind) -> Widget {
        self.app.local.with(|l| widget(l, kind))
    }

    pub fn tune(self, kind: WidgetKind, f: impl FnOnce(&mut Widget)) {
        self.app.set_local(|l| match l.widgets.iter_mut().find(|w| w.kind == kind) {
            Some(w) => f(w),
            None => {
                let mut w = Widget::new(kind);
                f(&mut w);
                l.widgets.push(w);
            }
        });
    }

    /// Một widget vừa hiện, ẩn hay dời chỗ mà dữ liệu không đổi.
    pub fn redraw(self) {
        self.drawn.update(|n| *n += 1);
    }

    pub(super) fn corner(self) -> blitz_core::wire::Corner {
        self.app.local.with_untracked(|l| l.bar.corner)
    }

    // ---- Mở và đóng thanh

    /// Chuột đang ở `p`. Trong app thì phần nền báo, vì cửa sổ này cho chuột đi xuyên qua.
    pub fn cursor(self, p: Point) {
        if self.held.get_untracked() {
            return;
        }
        self.follow_out(p);
        let (stage, corner) = (self.stage.get_untracked(), self.corner());
        if !self.open.get_untracked() {
            if !stage.in_corner(corner, p) {
                self.shut.set_value(false);
                if self.dwell.get_untracked() {
                    self.stop("dwell");
                    self.dwell.set(false);
                }
            } else if !self.dwell.get_untracked() && !self.shut.get_value() {
                self.dwell.set(true);
                let wait = self.app.local.with_untracked(|l| l.bar.wait).max(0) as u64;
                self.later("dwell", wait, move || self.show(true));
            }
        } else if !stage.left_bar(corner, p) {
            self.entered.set_value(true);
            self.stop("leave");
        } else if self.entered.get_value() && !self.waiting("leave") {
            self.later("leave", 450, move || self.leave());
        }
    }

    /// `by_mouse` là mở từ góc nóng, tức là chuột đang ở trong thanh.
    pub fn show(self, by_mouse: bool) {
        self.stop("leave");
        self.stop("dwell");
        self.entered.set_value(by_mouse);
        self.dwell.set(false);
        self.open.set(true);
        self.take_focus();
    }

    pub fn hide(self) {
        self.stop("leave");
        self.close_panel(Host::Bar);
        if self.ordering() {
            self.close_pop();
        }
        self.open.set(false);
        let bar = self.bar.get_untracked();
        if let Some(el) = active().filter(|a| bar.is_some_and(|b| b.contains(Some(a)))) {
            let _ = el.blur();
        }
    }

    pub fn toggle(self) {
        if self.open.get_untracked() {
            self.hide();
            return;
        }
        self.wake();
        self.show(false);
    }

    /// Xin bàn phím từ app đang dùng. Chỉ gọi khi người dùng vừa tự làm một việc cần gõ.
    pub fn wake(self) {
        if bridge::is_native() {
            spawn_local(async {
                let _ = api::focus().await;
            });
        }
    }

    /// Không có gì đang được chọn thì khung nhận phím, để Esc còn tác dụng.
    pub(super) fn take_focus(self) {
        request_animation_frame(move || {
            let idle = active().is_none_or(|a| a.tag_name() == "BODY");
            if let Some(root) = self.root.try_get_untracked().flatten().filter(|_| idle) {
                super::focus(&root);
            }
        });
    }

    /// Bàn phím vừa sang app khác. Thanh mở bằng phím tắt mà chuột chưa từng vào thì không có lúc "chuột rời thanh",
    /// nên đóng ở đây. Khối đang trượt ra từ mép và bảng đang mở trong đồng hồ ghim cũng vậy.
    pub fn left_app(self) {
        self.close_panel(Host::Pin);
        self.slide_in();
        if self.open.get_untracked() && !self.entered.get_value() {
            self.leave();
        }
    }

    fn leave(self) {
        if !self.busy() {
            self.hide();
        }
    }

    /// Menu của một widget trong thanh đang mở.
    fn ordering(self) -> bool {
        self.pop.with_untracked(|p| matches!(p, Some(Pop::Order(..))))
    }

    /// Đang khóa, đang chọn việc, đang gõ, đang điền một form (`data-form`) hoặc đang chơi thì thanh không tự đóng.
    fn busy(self) -> bool {
        if self.app.local.with_untracked(|l| l.bar.keep) || self.ordering() || self.panel.with_untracked(|p| p.is_some_and(|(host, _)| host == Host::Bar)) {
            return true;
        }
        // Người dùng đã sang app khác thì con trỏ còn nằm trong ô cũng không phải là đang gõ.
        if !document().has_focus().unwrap_or(true) {
            return false;
        }
        let bar = self.bar.get_untracked();
        active().filter(|a| bar.is_some_and(|b| b.contains(Some(a)))).is_some_and(|a| {
            matches!(a.tag_name().as_str(), "INPUT" | "TEXTAREA")
                || a.closest("[data-form]").ok().flatten().is_some()
                || (self.game.get_untracked() && a.closest(&format!("[data-widget=\"{}\"]", t!("Zét nhảy"))).ok().flatten().is_some())
        })
    }

    pub fn on_key(self, e: ev::KeyboardEvent) {
        // Phần nền thường giữ phím ` rồi. Phím chỉ tới được đây khi app khác đã giữ nó trước.
        if e.code() == "Backquote" && !(e.ctrl_key() || e.alt_key() || e.shift_key() || e.meta_key()) && self.shut_card() {
            e.prevent_default();
            return;
        }
        if e.key() != "Escape" {
            return;
        }
        if self.quick.with_untracked(Option::is_some) {
            self.close_quick();
            return;
        }
        if self.pop.with_untracked(Option::is_some) {
            self.close_pop();
            self.take_focus();
        } else if self.panel.with_untracked(Option::is_some) {
            self.panel.set(None);
        } else if self.picked.with_untracked(Option::is_some) {
            self.unpick();
            if let Some(a) = active() {
                let _ = a.blur();
            }
            self.take_focus();
        } else if self.out.with_untracked(Option::is_some) {
            self.slide_in();
        } else if self.open.get_untracked() {
            self.shut.set_value(true);
            self.hide();
        }
    }

    pub fn on_down(self, e: ev::PointerEvent) {
        let Some(t) = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let inside = |what: &str| t.closest(what).ok().flatten().is_some();
        if inside("input, textarea") {
            self.wake();
        }
        if !inside("[data-note]") {
            self.unpick();
        }
        if !inside("[data-clock]") {
            self.panel.set(None);
        }
        // Bấm vào chính Zét thì cú bấm đó tự lo việc mở hay đóng.
        if !inside("[data-pop]") && !inside(".zet") {
            self.close_pop();
        }
        if !inside("[data-out],[data-tab]") {
            self.slide_in();
        }
        // Menu của một widget trong thanh có thể chìa ra ngoài, bấm vào đó vẫn là đang dùng thanh.
        let on_bar = self.bar.get_untracked().is_some_and(|b| b.contains(Some(&t))) || (self.ordering() && inside("[data-pop]"));
        if self.open.get_untracked() && !on_bar && !self.app.local.with_untracked(|l| l.bar.keep) {
            self.later("leave", 200, move || {
                if !self.held.get_untracked() {
                    self.hide();
                }
            });
        }
    }

    /// Vùng thanh đang chiếm.
    pub fn bar_zone(self) -> [f64; 4] {
        let stage = self.stage.get_untracked();
        let left = if self.corner().is_right() { stage.w() - BAR } else { 0.0 };
        [left, 0.0, BAR, stage.h()]
    }
}

/// Con chuột đang ở đâu trong cửa sổ.
pub(super) fn point(e: &ev::PointerEvent) -> Point {
    (e.client_x() as f64, e.client_y() as f64)
}

/// Ô hay nút đang nhận bàn phím.
pub(super) fn active() -> Option<web_sys::HtmlElement> {
    document().active_element()?.dyn_into().ok()
}
