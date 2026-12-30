//! Bàn làm việc của màn Board: trạng thái, dữ liệu và các khối trên trang, gộp lại để mọi thao tác dùng chung.

use super::gesture::Watch;
use super::history::History;
use super::scene::{One, Scene};
use super::state::{Fit, Page, Side, Size, Sketch, State, Tool, Wheel};
use crate::dom::{element, focus};
use crate::prelude::*;
use blitz_core::id::Ctx;
use std::collections::HashSet;
use std::ops::Deref;
use web_sys::{Element, HtmlElement};

/// Bề cao khay công cụ, thanh trên cùng và phần màn hình mà bảng kéo lên trên điện thoại chiếm.
pub const TRAY: f64 = 84.0;
const TOP: f64 = 90.0;
/// Khung chat với Zét che chừng này ở bên phải mặt vẽ máy tính. Mặt vẽ hẹp hơn `CHAT_ROOM` thì không né được nữa.
const CHAT: f64 = 396.0;
const CHAT_ROOM: f64 = 900.0;
/// Thu nhỏ nhất, để nhìn được cả một board lớn.
pub const LEAST_ZOOM: f64 = 20.0;
pub const HALF: f64 = 0.6;

#[derive(Clone, Copy)]
pub struct Bench {
    pub app: App,
    pub st: State,
    pub phone: bool,
    /// Đang chạy trên Android, ở bố cục nào cũng vậy.
    pub touch: bool,
    pub base: Memo<Scene>,
    pub now: Memo<Option<Board>>,
    pub history: History,
    pub root: NodeRef<html::Div>,
    pub view: NodeRef<html::Div>,
    pub world: NodeRef<html::Div>,
    pub search: NodeRef<html::Input>,
    /// Vừa kéo xong, nên lần bấm ngay sau đó không tính.
    pub moved: StoredValue<bool>,
    pub drag: StoredValue<Option<Watch>>,
    /// Các món đang theo tay, để trả về chỗ cũ khi cử chỉ bị bỏ giữa chừng.
    pub held: StoredValue<HashSet<Id>>,
    /// Đang giữ phím cách để kéo mặt vẽ.
    pub space: StoredValue<bool>,
    /// Bề rộng dành cho mặt vẽ và bảng bên cộng lại.
    pub span: RwSignal<f64>,
    /// Chữ trong ô của món đang gõ. Của riêng ô đó, nên bản ghi về giữa chừng không đè lên.
    pub words: RwSignal<String>,
    /// Gõ vào ô của một món, và rời ô đó. Ô đang có con trỏ mà bị gỡ khỏi trang thì trình duyệt còn báo thêm sau khi khối
    /// chứa nó đã dọn xong, nên các hàm này sống cùng trạng thái chứ không cùng ô.
    pub on_words: On<String>,
    pub on_leave: On<ev::FocusEvent>,
}

impl Deref for Bench {
    type Target = State;
    fn deref(&self) -> &State {
        &self.st
    }
}

impl Bench {
    pub fn new(app: App, st: State, Frame { phone, touch, .. }: Frame) -> Bench {
        let now = Memo::new(move |old: Option<&Option<Board>>| {
            let id = st.board.get();
            let had = old.and_then(Option::as_ref).map_or("", |b| &b.id);
            app.with(|d| opened(d, &id, had).cloned())
        });
        let base = Memo::new(move |old: Option<&Scene>| {
            let id = now.with(|b| b.as_ref().map(|b| b.id.clone()).unwrap_or_default());
            st.real.with(|real| app.with(|d| Scene::read(d, &id, old)).reframed(real, old))
        });
        let mut b = Bench {
            app,
            st,
            phone,
            touch,
            base,
            now,
            history: st.history,
            root: NodeRef::new(),
            view: NodeRef::new(),
            world: NodeRef::new(),
            search: NodeRef::new(),
            moved: StoredValue::new(false),
            drag: StoredValue::new(None),
            held: StoredValue::new(HashSet::new()),
            space: StoredValue::new(false),
            span: RwSignal::new(0.0),
            words: RwSignal::new(String::new()),
            on_words: On::default(),
            on_leave: On::default(),
        };
        let own = b;
        b.on_words = On::from(move |now: String| {
            let id = st.write.get_untracked();
            if !id.is_empty() {
                own.words.set(now.clone());
                own.typed(&id, now);
            }
        });
        b.on_leave = On::from(move |e: ev::FocusEvent| {
            let item = element(e.target()).and_then(|t| t.closest("[data-item]").ok().flatten());
            if let Some(id) = item.and_then(|i| i.get_attribute("data-item")) {
                own.left(&id);
            }
        });
        b
    }

    pub fn here() -> Bench {
        expect_context()
    }

    // ---- Đọc

    /// Một món đang thấy, vẽ lại khi nó đổi.
    pub fn see(self, id: &str) -> Option<One> {
        match self.shadow.with(|s| s.get(id).cloned()) {
            Some(now) => now,
            None => self.base.with(|b| b.get(id).cloned()),
        }
    }

    pub fn peek(self, id: &str) -> Option<One> {
        match self.shadow.with_untracked(|s| s.get(id).cloned()) {
            Some(now) => now,
            None => self.base.with_untracked(|b| b.get(id).cloned()),
        }
    }

    /// Mọi món đang thấy, từ dưới lên.
    pub fn all(self) -> Vec<One> {
        let board = self.now.with(|b| b.as_ref().map(|b| b.id.clone()).unwrap_or_default());
        self.shadow.with(|s| self.base.with(|b| b.with(s, &board)))
    }

    pub fn peek_all(self) -> Vec<One> {
        untrack(|| self.all())
    }

    /// Thẻ hay ghi chú của Task này trên board. Có nhiều thì ưu tiên món đang chọn. Task đã xóa thì không còn món nào.
    pub fn card_of(self, task: &str) -> Option<One> {
        let mut mine: Vec<One> = self.all().into_iter().filter(|t| t.task.as_ref().is_some_and(|t| t.id == task)).collect();
        let at = self.picked.with(|p| mine.iter().position(|t| p.contains(&t.id))).unwrap_or(0);
        (at < mine.len()).then(|| mine.swap_remove(at))
    }

    pub fn peek_board(self) -> Option<Board> {
        self.now.get_untracked()
    }

    pub fn board_id(self) -> Id {
        self.now.with_untracked(|b| b.as_ref().map(|b| b.id.clone()).unwrap_or_default())
    }

    /// Nơi Task tạo từ board này sẽ vào.
    pub fn dest(self) -> String {
        self.now.with(|b| self.app.with(|d| place_for(d, b.as_ref())))
    }

    pub fn peek_dest(self) -> String {
        untrack(|| self.dest())
    }

    pub fn new_id(self) -> Id {
        Ctx::new(self.app.now(), (js_sys::Math::random() * u64::MAX as f64) as u64).id()
    }

    // ---- Đổi bản tạm

    pub fn show_as(self, t: Thing) {
        self.show_all([t]);
    }

    pub fn show_all(self, all: impl IntoIterator<Item = Thing>) {
        self.shadow.update(|s| s.extend(all.into_iter().map(|t| (t.id.clone(), Some(One::from(t))))));
    }

    /// Bản tạm của một món đang theo tay. Bỏ cử chỉ giữa chừng thì nó về chỗ cũ, hoặc biến mất nếu là món mới.
    pub fn hold(self, t: Thing) {
        self.held.update_value(|h| {
            h.insert(t.id.clone());
        });
        self.show_as(t);
    }

    pub fn hide(self, ids: impl IntoIterator<Item = Id>) {
        self.shadow.update(|s| s.extend(ids.into_iter().map(|id| (id, None))));
    }

    /// Bỏ bản tạm: món về lại như bản ghi.
    pub fn forget(self, id: &str) {
        if self.shadow.with_untracked(|s| s.contains_key(id)) {
            self.shadow.update(|s| drop(s.remove(id)));
        }
    }

    // ---- Vị trí

    /// Khung app đang bị phóng to bao nhiêu so với cỡ thật của nó.
    pub fn scale(self, el: &HtmlElement) -> f64 {
        let k = el.get_bounding_client_rect().width() / el.offset_width() as f64;
        if k.is_finite() && k > 0.0 { k } else { 1.0 }
    }

    /// Góc trên trái của board nằm ở đâu trên màn hình, và board đang to gấp mấy lần. Đo thẳng từ trang nên đúng ở mọi mức
    /// phóng to của máy.
    pub fn corner(self) -> Option<(Spot, f64)> {
        let el = self.world.get_untracked()?;
        let r = el.get_bounding_client_rect();
        Some((Spot { x: r.left(), y: r.top() }, self.scale(&el)))
    }

    /// Một điểm trên màn hình nằm ở đâu trên board.
    pub fn spot(self, x: f64, y: f64) -> Spot {
        let Some((o, k)) = self.corner() else { return Spot::default() };
        Spot { x: near((x - o.x) / k), y: near((y - o.y) / k) }
    }

    pub fn spot_of(self, e: &web_sys::MouseEvent) -> Spot {
        self.spot(e.client_x() as f64, e.client_y() as f64)
    }

    /// Một điểm trên màn hình, tính từ góc mặt vẽ.
    pub fn in_view(self, x: f64, y: f64) -> Spot {
        let Some(el) = self.view.get_untracked() else { return Spot::default() };
        let (r, k) = (el.get_bounding_client_rect(), self.scale(&el));
        Spot { x: (x - r.left()) / k, y: (y - r.top()) / k }
    }

    /// Món nằm dưới con trỏ.
    pub fn under(self, x: f64, y: f64) -> Option<One> {
        let el = document().element_from_point(x as f32, y as f32)?;
        let id = el.closest("[data-item]").ok().flatten()?.get_attribute("data-item")?;
        self.peek(&id)
    }

    pub fn under_of(self, e: &web_sys::MouseEvent) -> Option<One> {
        self.under(e.client_x() as f64, e.client_y() as f64)
    }

    // ---- Mặt vẽ đứng ở đâu

    /// Bề cao mặt vẽ còn nhìn thấy trên điện thoại: trừ khay, thanh đang mở, hoặc bảng kéo lên từ đáy.
    pub fn room(self) -> f64 {
        let side = self.side.get_untracked();
        self.room_with(side.as_ref(), self.size.get_untracked())
    }

    fn room_with(self, side: Option<&Side>, s: Size) -> f64 {
        if matches!(side, Some(Side::Image | Side::Shapes | Side::Task)) {
            return s.tall + TRAY - near(HALF * (s.tall + TRAY + TOP));
        }
        if !self.write.with_untracked(String::is_empty) {
            return s.h - 8.0;
        }
        let bar = !self.picked.with_untracked(Vec::is_empty) || self.tool.get_untracked().has_options();
        s.h - TRAY - 10.0 - if bar { 112.0 } else { 0.0 }
    }

    /// Khung của mọi món. Mũi tên nối hai món thì nằm gọn giữa chúng nên không tính.
    pub fn solid(self) -> Vec<Rect> {
        self.peek_all().iter().filter(|t| !t.is_tied()).filter_map(|t| untrack(|| self.area(t))).collect()
    }

    /// Chỗ mặt vẽ đứng khi vừa mở board: máy tính giữ yên mép trái và thu nhỏ khi cần, điện thoại thấy trọn mọi món.
    pub fn home_view(self) -> Camera {
        let (s, solid) = (self.size.get_untracked(), self.solid());
        if !self.phone {
            return home(solid, s.w, s.h);
        }
        let low = if self.side.with_untracked(Option::is_some) { 0.0 } else { 50.0 };
        seat(solid, 14.0, s.w, self.room() - low)
    }

    /// Đưa mặt vẽ về chỗ thấy trọn mọi món, kể cả khi đã kéo đi rất xa.
    pub fn fit_all(self) {
        self.dry();
        self.fit.set(Fit::Whole);
        self.refit();
    }

    /// Đặt lại mặt vẽ cho vừa cửa sổ, trừ khi người dùng đã tự dời hoặc phóng.
    pub fn refit(self) {
        let s = self.size.get_untracked();
        match self.fit.get_untracked() {
            Fit::Free => {}
            Fit::Whole if !self.phone => self.camera.set(whole(self.solid(), s.w, s.h - 114.0)),
            Fit::Home | Fit::Whole => self.camera.set(self.home_view()),
            Fit::On(id) => {
                let one = self.peek(&id).and_then(|t| untrack(|| self.area(&t)));
                let (w, room) = match self.phone {
                    true => (s.w, self.room()),
                    false => (if s.w < CHAT_ROOM { s.w } else { s.w - CHAT }, s.h - 114.0),
                };
                self.camera.set(if one.is_some() { seat(one, 26.0, w, room) } else { self.home_view() });
            }
        }
    }

    /// Mặt vẽ đổi cỡ: cửa sổ đổi, dock mở ra, hoặc bàn phím lên.
    pub fn measured(self, w: f64, h: f64) {
        let old = self.size.get_untracked();
        if w <= 0.0 || (w == old.w && h == old.h) {
            return;
        }
        let keys = self.touch && w == old.w && old.tall - h > 120.0;
        self.size.set(Size { w, h, tall: if keys { old.tall } else { h } });
        let busy = keys || !self.write.with_untracked(String::is_empty) || self.naming.with_untracked(Option::is_some);
        if !(self.touch && busy) {
            self.refit();
        }
    }

    /// Cửa sổ máy tính mà mặt vẽ hẹp hơn chừng này: các thanh dùng dáng gọn của điện thoại.
    pub fn tight(self, than: f64) -> bool {
        !self.phone && self.size.with(|s| s.w > 0.0 && s.w < than)
    }

    /// Như `tight`, cho những thứ trên thanh trên. Máy dùng ngón tay có thêm nút "Chỉ vẽ bằng bút" ở đó, rộng 52.
    pub fn cramped(self, than: f64) -> bool {
        self.tight(if self.touch { than + 52.0 } else { than })
    }

    pub fn zoom_to(self, zoom: f64, at: Option<Spot>) {
        let s = self.size.get_untracked();
        let tall = if self.phone { self.room() } else { s.h - 104.0 };
        let at = at.unwrap_or(Spot { x: s.w / 2.0, y: tall / 2.0 });
        let zoom = zoom.clamp(LEAST_ZOOM, 200.0);
        self.camera.update(|c| *c = c.zoomed(zoom, at));
        self.fit.set(Fit::Free);
    }

    /// Phóng to hay thu nhỏ một nấc, dừng ở số chẵn chục.
    pub fn zoom_step(self, up: bool) {
        let z = self.camera.get_untracked().zoom / 10.0;
        self.zoom_to(if up { z.floor() + 1.0 } else { z.ceil() - 1.0 } * 10.0, None);
    }

    /// Đưa các món đang chọn vào giữa màn, thấy trọn.
    pub fn fit_picked(self) {
        let picked = self.picked.get_untracked();
        let all: Vec<Rect> = picked.iter().filter_map(|id| self.peek(id)).filter_map(|t| untrack(|| self.area(&t))).collect();
        if all.is_empty() {
            return;
        }
        let Window { w, h, .. } = self.window();
        self.camera.set(whole(all, w, h));
        self.fit.set(Fit::Free);
    }

    pub fn pan_by(self, x: f64, y: f64) {
        self.camera.update(|c| c.pan = Spot { x: c.pan.x + x, y: c.pan.y + y });
        self.fit.set(Fit::Free);
    }

    pub fn window(self) -> Window {
        let s = self.size.get_untracked();
        Window { view: self.camera.get_untracked(), w: s.w, h: if self.phone { self.room() } else { s.h - 114.0 } }
    }

    /// Kéo mặt vẽ vừa đủ để thấy món này, không nằm dưới khay hay thanh công cụ.
    pub fn show(self, id: &str) {
        let Some(t) = self.peek(id).filter(|t| !t.is_link()) else { return };
        let (cam, s) = (self.camera.get_untracked(), self.size.get_untracked());
        let (r, z) = (t.bounds(), cam.zoom / 100.0);
        if self.phone {
            // Nút bàn tay và cụm thu phóng nằm ngay trên thanh của món. Món đứng dưới chúng thì ngón tay không với tới góc
            // dưới để kéo cỡ.
            let bare = !self.write.with_untracked(String::is_empty) || self.side.with_untracked(Option::is_some);
            let tall = self.room() - if bare { 0.0 } else { 60.0 };
            let slide = |from: f64, size: f64, most: f64| if from < 14.0 || size > most - 28.0 { 14.0 - from } else { (most - 14.0 - from - size).min(0.0) };
            let x = slide(cam.pan.x + r.x * z, r.w * z, s.w);
            let y = slide(cam.pan.y + r.y * z, r.h * z, tall);
            if x != 0.0 || y != 0.0 {
                self.camera.update(|c| c.pan = Spot { x: near(c.pan.x + x), y: near(c.pan.y + y) });
            }
            return;
        }
        let low = cam.pan.y + r.b() * z - (s.h - 126.0);
        let top = cam.pan.y + r.y * z - 12.0;
        if low > 0.0 {
            self.camera.update(|c| c.pan.y -= low);
        } else if top < 0.0 {
            self.camera.update(|c| c.pan.y -= top);
        }
    }

    /// Điện thoại, đang gõ vào một món: phóng to cho đọc được.
    pub fn readable(self, id: &str) {
        let Some(t) = self.peek(id) else { return };
        let (cam, s) = (self.camera.get_untracked(), self.size.get_untracked());
        let r = t.rect();
        let (y, h) = if t.what() == What::Frame { (r.y - 26.0, 90.0) } else { (r.y, r.h) };
        let want = (100.0 * (s.w - 40.0) / r.w).floor().min(100.0);
        if cam.zoom >= want - 10.0 {
            self.show(id);
            return;
        }
        let z = want / 100.0;
        let pan = Spot { x: near(s.w / 2.0 - r.cx() * z), y: near(((self.room() - h * z) / 2.0).max(16.0) - y * z) };
        self.camera.set(Camera { zoom: want, pan });
        self.fit.set(Fit::Free);
    }

    // ---- Đi lại

    /// Mở một board, với mặt vẽ vừa màn hình.
    pub fn go(self, id: &str) {
        self.end_writing();
        self.flush();
        self.let_go();
        let (here, grid) = (self.is_open(id), self.page.get_untracked() == Page::Folder);
        let id = id.to_owned();
        let turn = move || {
            self.page.set(Page::Canvas);
            self.naming.set(None);
            self.menu.set(None);
            if self.phone {
                self.nav.set(false);
                self.side.set(None);
            } else {
                self.shut_card();
            }
            self.board.set(id);
            self.fit.set(Fit::Home);
            self.refit();
        };
        if here { turn() } else { scene(if grid { Way::In } else { Way::Swap }, turn) }
    }

    /// Board này đang hiện trên mặt vẽ.
    pub fn is_open(self, id: &str) -> bool {
        self.page.get_untracked() == Page::Canvas && self.board_id() == id
    }

    /// Mở một board và đưa món `show` vào giữa màn. Board không có món đó thì mở như thường.
    pub fn go_see(self, id: &str, show: &str) {
        let here = self.is_open(id);
        let (id, show) = (id.to_owned(), show.to_owned());
        let see = move || {
            self.go(&id);
            if self.peek(&show).is_some() {
                self.fit.set(Fit::On(show));
                self.refit();
            }
        };
        if here { see() } else { scene(Way::Swap, see) }
    }

    pub fn open_side(self, side: Side) {
        self.end_writing();
        self.flush();
        self.pop.set(::parts::TaskPop::Shut);
        self.menu.set(None);
        self.side_q.set(String::new());
        self.side_project.set(Id::new());
        self.aimed.set((side == Side::Task && !self.phone).then(|| self.open_spots(&[CARD])[0]));
        if self.phone {
            let s = self.size.get_untracked();
            let old = self.side.get_untracked();
            // Bảng che nửa dưới, nên mặt vẽ dời lên để vẫn thấy chỗ đang làm.
            let up = match side {
                Side::Detail(_) => 0.0,
                _ => (self.room_with(old.as_ref(), s) - self.room_with(Some(&side), s)) / 2.0,
            };
            if old.is_none() {
                self.was.set(Some(self.camera.get_untracked().pan));
            }
            self.nav.set(false);
            self.camera.update(|c| c.pan.y = near(c.pan.y - up));
            if side == Side::Image {
                self.later("chip", 60, move || super::side::see_chip(self));
            }
            self.side.set(Some(side));
            return;
        }
        // Bảng ảnh và thư viện hình chiếm một cột, nên danh sách board nhường chỗ. Bảng Task nằm trên mặt vẽ nên không cần.
        match (self.has_shelf(), side.is_shelf()) {
            (false, true) => {
                self.had_dock.set(self.dock.get_untracked());
                self.dock.set(false);
            }
            (true, false) => self.dock.set(self.had_dock.get_untracked()),
            _ => {}
        }
        self.side.set(Some(side));
    }

    /// Bảng ảnh hay thư viện hình đang mở.
    fn has_shelf(self) -> bool {
        self.side.with_untracked(|s| s.as_ref().is_some_and(Side::is_shelf))
    }

    /// Máy tính đang mở bảng Task ngay trên mặt vẽ.
    pub fn has_card(self) -> bool {
        !self.phone && self.side.with_untracked(|s| s.as_ref().is_some_and(Side::is_task))
    }

    /// Bấm ra ngoài thì bảng Task trên mặt vẽ đóng lại.
    pub fn shut_card(self) {
        if self.has_card() {
            self.close_side();
        }
    }

    pub fn close_side(self) {
        let shelf = self.has_shelf();
        self.side.set(None);
        self.aimed.set(None);
        if !self.phone {
            if shelf {
                self.dock.set(self.had_dock.get_untracked());
            }
            self.stay();
            return;
        }
        match self.was.get_untracked() {
            Some(pan) => self.camera.update(|c| c.pan = pan),
            None => self.camera.set(self.home_view()),
        }
        self.was.set(None);
        if let Some(id) = self.peek_sel() {
            self.show(&id);
        }
    }

    /// Cầm một công cụ. Bấm lại đúng công cụ đang cầm thì thả nó ra. Bàn tay đang bật thì tắt đi, và công cụ vừa bấm được cầm lên.
    pub fn take_tool(self, tool: Tool) {
        self.end_writing();
        self.flush();
        self.show_hook(None);
        let again = self.tool.get_untracked() == tool && !self.hand.get_untracked();
        let tool = if again { Tool::Select } else { tool };
        self.hand.set(false);
        self.end_naming();
        self.shut_cards();
        self.aim.set(None);
        let panel = match tool {
            Tool::Image => Some(Side::Image),
            Tool::Task => Some(Side::Task),
            _ => None,
        };
        let open = self.side.get_untracked();
        if let Some(panel) = panel {
            self.tool.set(Tool::Select);
            if open.as_ref() == Some(&panel) { self.close_side() } else { self.open_side(panel) }
            return;
        }
        self.tool.set(tool);
        if tool == Tool::Stamp {
            self.wheel.set(Wheel::Ring);
        }
        if open.is_some() {
            self.close_side();
        }
        if tool != Tool::Select {
            self.picked.set(vec![]);
        }
    }

    /// Cầm công cụ Hình với đúng hình này. Đang cầm hình khác thì chỉ đổi hình; bấm lại đúng hình đang cầm là thả ra.
    pub fn take_shape(self, look: &'static str) {
        let holding = self.tool.get_untracked() == Tool::Shape && !self.hand.get_untracked();
        let same = self.options.with_untracked(|o| o.shape.look == look);
        self.options.update(|o| o.shape.look = look.into());
        if !holding || same {
            self.take_tool(Tool::Shape);
        }
    }

    pub fn pick(self, ids: Vec<Id>) {
        self.flush();
        // Kéo hay bấm lại đúng món đang chọn thì bảng kiểu của nó vẫn mở.
        let same = self.tool.get_untracked() == Tool::Select && self.picked.with_untracked(|p| *p == ids);
        if !same {
            self.shut_cards();
        }
        self.picking.set(false);
        self.picked.set(ids);
        self.adding.set(false);
        self.tool.set(Tool::Select);
    }

    /// Bắt đầu gõ vào một món.
    pub fn write_on(self, id: &str) {
        self.end_writing();
        self.picked.set(vec![id.to_owned()]);
        self.adding.set(false);
        self.shut_cards();
        self.tool.set(Tool::Select);
        self.write.set(id.to_owned());
    }

    /// Gõ xong: ghi lại, và bỏ món chữ còn trống.
    pub fn end_writing(self) {
        let id = self.write.get_untracked();
        if !id.is_empty() {
            self.left(&id);
            self.stay();
        }
    }

    /// Ô vừa gõ hay nút vừa bấm biến mất thì trả con trỏ về màn, để phím tắt vẫn chạy.
    pub fn stay(self) {
        request_animation_frame(move || {
            let Some(root) = self.root.try_get_untracked().flatten() else { return };
            if document().active_element().is_none_or(|a| a.tag_name() == "BODY") {
                focus(&root);
            }
        });
    }

    /// Dừng cử chỉ đang dở.
    pub fn stop_drag(self) {
        self.unwatch();
        self.never_mind("swell");
        self.sketch.set(Sketch::None);
        self.lifted.set(None);
        self.show_hook(None);
        self.guides.set(vec![]);
    }

    /// Dừng cử chỉ đang dở, và trả các món đang theo tay về chỗ cũ.
    pub fn drop_drag(self) {
        self.stop_drag();
        self.put_back();
    }

    /// Các món đang theo tay về lại như trước khi kéo. Món mới thì biến mất.
    pub fn put_back(self) {
        let held = self.held.try_update_value(std::mem::take).unwrap_or_default();
        held.iter().for_each(|id| self.forget(id));
    }

    pub fn unwatch(self) {
        if self.panning.get_untracked() {
            self.panning.set(false);
        }
        if let Some(watch) = self.drag.try_update_value(Option::take).flatten() {
            watch.stop();
        }
    }

    pub fn find_in(self, css: &str) -> Option<Element> {
        self.root.get_untracked()?.query_selector(css).ok().flatten()
    }

    /// Thu gọn hoặc mở danh sách. Cửa sổ hẹp thì bảng bên phải nhường chỗ, để mặt vẽ và khay còn đủ rộng.
    pub fn fold_dock(self) {
        scene(Way::Fold, move || {
            let open = !self.dock.get_untracked();
            if open && self.has_shelf() && self.size.with_untracked(|s| s.w) < 700.0 {
                self.side.set(None);
            }
            self.dock.set(open);
        });
    }
}

/// Board đang mở. Chưa chọn board nào thì là board đầu tiên, và từ đó giữ nguyên board ấy (`had`): xếp lại thư mục không
/// làm màn nhảy sang board khác.
pub fn opened<'a>(d: &'a Data, id: &str, had: &str) -> Option<&'a Board> {
    let live = |id: &str| d.boards.get(id).filter(|b| b.trashed.is_none());
    live(id).or_else(|| live(had)).or_else(|| all_boards(d).into_iter().next())
}

/// Mọi board đang có, theo thứ tự thư mục rồi thứ tự trong thư mục.
pub fn all_boards(d: &Data) -> Vec<&Board> {
    d.live_board_folders().into_iter().flat_map(|f| d.boards_in(&f.id)).collect()
}

pub fn place_for(d: &Data, board: Option<&Board>) -> String {
    d.folder_name(board.and_then(|b| d.folder_for(b)).map(|f| f.id.as_str()))
}

/// Tên board, hoặc tên tạm khi chưa đặt.
pub fn name_of(b: &Board) -> String {
    if b.name.trim().is_empty() { t!("Board mới").to_owned() } else { b.name.clone() }
}

/// Con trỏ vào ô nhập vừa hiện ra, đứng ở cuối chữ.
pub fn focus_when_shown<E>(node: NodeRef<E>)
where
    E: html::ElementType + 'static,
    E::Output: wasm_bindgen::JsCast + Clone + 'static,
{
    use wasm_bindgen::JsCast;
    Effect::new(move |_| {
        let Some(el) = node.get() else { return };
        // Ô chỉ nhận con trỏ khi đã nằm trong trang.
        request_animation_frame(move || {
            let el: &wasm_bindgen::JsValue = el.unchecked_ref();
            if let Some(input) = el.dyn_ref::<web_sys::HtmlTextAreaElement>() {
                focus(input);
                let end = input.value().encode_utf16().count() as u32;
                let _ = input.set_selection_range(end, end);
            } else if let Some(input) = el.dyn_ref::<web_sys::HtmlInputElement>() {
                focus(input);
                let end = input.value().encode_utf16().count() as u32;
                let _ = input.set_selection_range(end, end);
            }
        });
    });
}

/// Khối `[data-ui]`, ô nhập và nút nằm trên mặt vẽ: bấm vào đó không phải là bấm vào mặt vẽ.
pub fn on_ui(e: &web_sys::Event, more: &str) -> bool {
    element(e.target()).and_then(|t| t.closest(&format!("[data-ui],input,textarea{more}")).ok().flatten()).is_some()
}
