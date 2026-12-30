//! Menu nổi: của board, của thư mục, của món trên mặt vẽ và của mức phóng to.

use super::bench::{Bench, name_of, on_ui};
use super::boards::hue_of;
use super::keys::{Cmd, DEL};
use super::ops::Layer;
use super::state::{Fit, Form, OpenMenu};
use crate::dom::element;
use crate::export::Reach;
use crate::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

const WIDE: f64 = 270.0;
/// Menu có phím tắt ở cuối dòng thì rộng thêm, để tên việc không phải xuống dòng.
const WIDE_KEYS: f64 = 310.0;

/// Menu mọc ra từ đâu: ngay chỗ con trỏ, hoặc dưới một nút.
pub enum Origin {
    Point(f64, f64),
    Under(web_sys::Element),
}

impl Origin {
    /// Bấm chuột phải thì mọc ở con trỏ, bấm nút thì mọc dưới nút.
    pub fn event(e: &ev::MouseEvent) -> Origin {
        e.prevent_default();
        let button = element(e.current_target()).or(element(e.target())).and_then(|t| t.closest("button").ok().flatten().or(Some(t)));
        match button {
            Some(b) if e.type_() != "contextmenu" => Origin::Under(b),
            _ => Origin::Point(e.client_x() as f64, e.client_y() as f64),
        }
    }
}

/// Một mục menu trước khi menu mở. Việc của nó là một hàm thường, để [`Bench::open_menu`] lo chuyện nó sống bao lâu.
pub struct Choice {
    look: MenuItem,
    act: Box<dyn Fn() + Send + Sync>,
    /// Dòng chọn màu thì nhận màu ở đây, thay cho `act`.
    paint: Option<Box<dyn Fn(&'static str) + Send + Sync>>,
}

impl Choice {
    pub fn new(label: impl Into<String>, icon: &str, act: impl Fn() + Send + Sync + 'static) -> Self {
        Choice { look: MenuItem::new(label, icon, On::default()), act: Box::new(act), paint: None }
    }

    pub fn colors(label: impl Into<String>, now: &'static str, paint: impl Fn(&'static str) + Send + Sync + 'static) -> Self {
        Choice { look: MenuItem::colors(label, now, On::default()), act: Box::new(|| {}), paint: Some(Box::new(paint)) }
    }

    pub fn on(self, on: bool) -> Self {
        Choice { look: self.look.on(on), ..self }
    }

    pub fn hue(self, hue: &'static str) -> Self {
        Choice { look: self.look.hue(hue), ..self }
    }

    /// Phím tắt của việc này, nhắc ở cuối dòng.
    pub fn keys(self, keys: &'static str) -> Self {
        Choice { look: self.look.keys(keys), ..self }
    }

    fn danger(self) -> Self {
        Choice { look: self.look.danger(), ..self }
    }
}

impl Bench {
    pub fn open_menu(self, key: &str, from: Origin, label: impl Into<String>, mut items: Vec<Choice>) {
        let Some(root) = self.root.get_untracked() else { return };
        let (r, k) = (root.get_bounding_client_rect(), self.scale(root.unchecked_ref::<HtmlElement>()));
        let (wide, tall) = (root.offset_width() as f64, root.offset_height() as f64);
        if self.touch {
            items.iter_mut().for_each(|c| c.look.keys.clear());
        }
        let own = if items.iter().any(|c| !c.look.keys.is_empty()) { WIDE_KEYS } else { WIDE };
        let high = items.iter().map(|c| if c.look.colors { 100.0 } else { 43.0 }).sum::<f64>() + 24.0;
        let (x, mut y) = match &from {
            Origin::Point(x, y) => ((x - r.left()) / k, (y - r.top()) / k),
            Origin::Under(b) => {
                let b = b.get_bounding_client_rect();
                let below = (b.bottom() - r.top()) / k + 6.0;
                // Trên điện thoại, nút ở gần đáy thì menu mọc lên trên để không bị khay che.
                let up = self.phone && below + high > tall - 100.0;
                ((b.left() - r.left()) / k, if up { ((b.top() - r.top()) / k - 6.0).min(tall - 10.0) - high } else { below })
            }
        };
        let (top, low) = if self.phone { (40.0, 24.0) } else { (10.0, 10.0) };
        y = y.min(tall - high - low).max(top);
        // Menu mở thì nút vừa bấm có thể được vẽ lại, kéo theo mọi hàm tạo ra lúc bấm. Nên hàm của các mục có chủ riêng,
        // sống tới lần mở menu sau.
        let home = Owner::default();
        let items = home.with(|| items.into_iter().map(|c| self.closing(c)).collect());
        self.menu_home.set_value(home);
        self.menu.set(Some(OpenMenu { key: key.to_owned(), label: label.into(), x: x.min(wide - own - 10.0).max(10.0), y, wide: own, items }));
    }

    /// Bấm một mục thì menu đóng trước rồi mới làm.
    fn closing(self, Choice { look, act, paint }: Choice) -> MenuItem {
        let pick = paint.map_or_else(On::default, |paint| {
            On::from(move |hue: &'static str| {
                self.menu.set(None);
                paint(hue);
                self.stay();
            })
        });
        let press = On::from(move |_| {
            self.menu.set(None);
            act();
            self.stay();
        });
        MenuItem { press, pick, ..look }
    }

    pub fn shut_menu(self) {
        if self.menu.with_untracked(Option::is_some) {
            self.menu.set(None);
        }
    }

    pub fn menu_is(self, key: &str) -> bool {
        self.menu.with(|m| m.as_ref().is_some_and(|m| m.key == key))
    }

    // ---- Board và thư mục

    pub fn board_menu(self, id: &str, key: &str, e: &ev::MouseEvent) {
        let read = self.app.peek(|d| {
            let b = d.boards.get(id)?.clone();
            let others: Vec<(Id, String)> = d.live_board_folders().into_iter().filter(|f| f.id != b.folder).map(|f| (f.id.clone(), f.name.clone())).collect();
            Some((b, others, super::bench::all_boards(d).len()))
        });
        let Some((b, others, many)) = read else { return };
        let (name, copy, out, bin) = (b.id.clone(), b.id.clone(), b.id.clone(), b.id.clone());
        let mut items = vec![
            Choice::new(t!("Đổi tên, gắn project"), "pencil", move || self.name_board(&name)),
            self.cloud_choice(Kind::Board, &b.id, b.cloud),
            Choice::new(t!("Nhân đôi"), "copy", move || self.copy_board(&copy)),
        ];
        if self.can_export() {
            items.push(Choice::new(t!("Xuất ra file"), "download", move || self.export_board(&out)));
        }
        items.extend(others.into_iter().map(|(folder, title)| {
            let id = b.id.clone();
            Choice::new(t!("Chuyển sang {title}", title), "folder-input", move || self.move_board(&id, &folder))
        }));
        if many > 1 {
            items.push(Choice::new(t!("Xóa board"), "trash-2", move || self.bin_board(&bin)).danger());
        }
        self.open_menu(key, Origin::event(e), t!("Tùy chọn {}", name_of(&b)), items);
    }

    pub fn folder_menu(self, id: &str, e: &ev::MouseEvent) {
        let read = self.app.peek(|d| d.board_folders.get(id).map(|f| (f.clone(), d.live_board_folders().len())));
        let Some((f, many)) = read else { return };
        let [add, edit, look, paint, bin] = std::array::from_fn(|_| id.to_owned());
        let mut items = vec![
            Choice::new(t!("Board mới"), "plus", move || self.new_board(add.clone())),
            Choice::new(t!("Đổi tên"), "pencil", move || self.edit_folder(&edit, false)),
            Choice::new(t!("Đổi icon"), f.icon(), move || self.edit_folder(&look, true)),
            Choice::colors(t!("Đổi màu"), hue_of(&f), move |hue| self.paint_folder(&paint, hue)),
            self.cloud_choice(Kind::BoardFolder, id, f.cloud),
        ];
        if many > 1 {
            items.push(Choice::new(t!("Xóa thư mục"), "trash-2", move || self.bin_folder(&bin)).danger());
        }
        self.open_menu(&format!("f:{id}"), Origin::event(e), t!("Tùy chọn {}", f.name), items);
    }

    fn cloud_choice(self, kind: Kind, id: &str, now: bool) -> Choice {
        let id = id.to_owned();
        let (label, icon) = if now { (t!("Chỉ để ở máy này"), "monitor") } else { (t!("Đưa lên cloud"), "cloud") };
        Choice::new(label, icon, move || self.to_cloud(kind, &id, !now))
    }

    pub fn sort_menu(self, e: &ev::MouseEvent) {
        let now = self.by_name.get_untracked();
        let item = |by_name: bool, label: &str, icon: &str| Choice::new(label, icon, move || self.by_name.set(by_name)).on(now == by_name);
        self.open_menu("sort", Origin::event(e), t!("Sắp xếp"), vec![item(false, t!("Tự kéo"), "mouse-pointer-2"), item(true, t!("Theo tên"), "list")]);
    }

    pub fn folder_pick(self, e: &ev::MouseEvent) {
        let now = self.peek_board().map(|b| b.folder).unwrap_or_default();
        let items = self.app.peek(|d| {
            let row = |f: &BoardFolder| {
                let id = f.id.clone();
                Choice::new(f.name.clone(), f.icon(), move || self.place_board(|b| b.folder = id.clone())).on(f.id == now).hue(hue_of(f))
            };
            d.live_board_folders().into_iter().map(row).collect()
        });
        self.open_menu("", Origin::event(e), t!("Để trong thư mục"), items);
    }

    pub fn project_pick(self, e: &ev::MouseEvent) {
        let now = self.peek_board().and_then(|b| b.project);
        let mut all: Vec<(Option<Id>, String)> = vec![(None, t!("Chưa gắn").into())];
        all.extend(self.app.peek(|d| d.live_projects().into_iter().map(|p| (Some(p.id.clone()), p.name.clone())).collect::<Vec<_>>()));
        let row = |(id, name): (Option<Id>, String)| {
            let icon = if id.is_some() { "link" } else { "x" };
            let on = id == now;
            Choice::new(name, icon, move || self.place_board(|b| b.project = id.clone())).on(on)
        };
        self.open_menu("", Origin::event(e), t!("Gắn với project"), all.into_iter().map(row).collect());
    }

    // ---- Mặt vẽ

    pub fn zoom_menu(self, e: &ev::MouseEvent) {
        let (whole, zoom) = (self.fit.get_untracked() == Fit::Whole, self.camera.get_untracked().zoom);
        let mut items = vec![self.whole_choice().on(whole)];
        if !self.picked.with_untracked(Vec::is_empty) {
            items.push(Choice::new(t!("Xem món đang chọn"), "square-check", move || self.fit_picked()).keys(Cmd::Picked.keys()));
        }
        let level = |n: f64| Choice::new(format!("{n}%"), "", move || self.zoom_to(n, None)).on(!whole && zoom == n);
        items.extend([level(50.0), level(100.0).keys(Cmd::Real.keys()), level(150.0), level(200.0)]);
        self.open_menu("", Origin::event(e), t!("Thu phóng"), items);
    }

    /// Bấm chuột phải lên mặt vẽ, hoặc giữ yên ngón tay. Vừa kéo bằng chuột phải thì đó là dời mặt vẽ, không mở menu.
    pub fn right_click(self, e: ev::MouseEvent) {
        if on_ui(&e, "") || self.moved.get_value() {
            return;
        }
        e.prevent_default();
        // Giữ ngón tay thì trình duyệt cũng báo chuột phải; cử chỉ của mình đã lo việc đó.
        if self.touch && self.drag.with_value(Option::is_some) {
            return;
        }
        self.context(e.client_x() as f64, e.client_y() as f64);
    }

    pub fn context(self, x: f64, y: f64) {
        self.shut_card();
        match self.under(x, y) {
            Some(t) => self.item_menu(&t.id, Origin::Point(x, y)),
            None => self.ground_menu(x, y),
        }
    }

    fn ground_menu(self, x: f64, y: f64) {
        let p = self.spot(x, y);
        let note = move || self.put(vec![BoardItem { hue: Some(Hue::Yellow), tilt: -1.0, ..self.fresh(ItemKind::Note, p.x - 73.0, p.y - 40.0) }], true);
        let mut items = vec![Choice::new(t!("Ghi chú ở đây"), "sticky-note", note)];
        if self.has_clip() {
            items.push(Choice::new(t!("Dán"), "copy", move || self.paste()).keys("Ctrl V"));
        }
        items.push(Choice::new(t!("Thêm mẫu"), "layout-dashboard", move || self.open_presets()));
        items.push(Choice::new(t!("Chọn tất cả"), "square-check", move || self.select_all()).keys(Cmd::All.keys()));
        items.push(self.whole_choice());
        self.open_menu("", Origin::Point(x, y), "Board", items);
    }

    fn whole_choice(self) -> Choice {
        Choice::new(t!("Xem toàn bộ nội dung"), "maximize-2", move || self.fit_all()).keys(Cmd::Whole.keys())
    }

    /// Bốn dòng đổi lớp của các món này.
    fn layer_choices(self, ids: &[Id]) -> [Choice; 4] {
        let row = |to: Layer, label: &str, icon: &str| {
            let ids = ids.to_vec();
            Choice::new(label, icon, move || self.order(&ids, to)).keys(Cmd::Order(to).keys())
        };
        [
            row(Layer::Up, t!("Đưa lên trên"), "chevron-up"),
            row(Layer::Down, t!("Đưa xuống dưới"), "chevron-down"),
            row(Layer::Top, t!("Lên trên cùng"), "chevrons-up"),
            row(Layer::Bottom, t!("Xuống dưới cùng"), "chevrons-down"),
        ]
    }

    /// Mở bảng kiểu của món đang chọn.
    fn style_choice(self) -> Choice {
        Choice::new(t!("Đổi kiểu"), "palette", move || self.styling.set(true))
    }

    pub fn item_menu(self, id: &str, from: Origin) {
        let Some(t) = self.peek(id) else { return };
        let picked = self.picked.get_untracked();
        let many = picked.len() > 1 && picked.contains(&t.id);
        if !many {
            self.pick(vec![t.id.clone()]);
        }
        let own = t.id.clone();
        let id = move || own.clone();
        let double = Choice::new(t!("Nhân đôi"), "copy", move || self.double()).keys(Cmd::Double.keys());
        let ids = if many { picked } else { vec![id()] };
        let chosen = if t.what() == What::Frame && !many { Reach::Frame(id()) } else { Reach::Picked(ids.clone()) };
        let export = self.can_export().then(|| Choice::new(t!("Xuất ra file"), "download", move || self.open_export(chosen.clone())));
        let layers = self.layer_choices(&ids);
        let bin = Choice::new(t!("Xóa"), "trash-2", move || self.remove(ids.clone())).danger().keys(DEL);
        if many {
            let mut items = vec![
                Choice::new(t!("Gom vào khung"), "group", move || self.gather()).keys(Cmd::Gather.keys()),
                Choice::new(t!("Xếp ngay ngắn"), "layout-grid", move || self.tidy()).keys(Cmd::Tidy.keys()),
                double,
            ];
            items.extend(layers);
            items.extend(export);
            items.push(bin);
            self.open_menu("", from, t!("Các món đang chọn"), items);
            return;
        }
        if t.is_link() {
            let now = t.way();
            let line = |look: &'static str, label: &str| {
                let id = id();
                Choice::new(label, "arrow-right", move || self.alter(std::slice::from_ref(&id), |i| i.look = look.into())).on(now == look)
            };
            let items = vec![line("curve", t!("Đường cong")), line("straight", t!("Đường thẳng")), line("elbow", t!("Gấp khúc")), self.style_choice(), bin];
            self.open_menu("", from, t!("Mũi tên"), items);
            return;
        }
        let mut items = vec![];
        if t.task.is_some() {
            let id = id();
            let open = Choice::new(t!("Mở task"), "link", move || self.open_task(&id));
            // Enter gõ chữ khi món gõ được chữ, còn thẻ task thì mở task.
            items.push(if t.takes_words() { open } else { open.keys("Enter") });
        } else if t.what() == What::Note {
            let id = id();
            items.push(Choice::new(t!("Thành task"), "square-check", move || self.make(std::slice::from_ref(&id))));
        }
        if t.takes_words() {
            let (id, label) = (id(), if t.what() == What::Frame { t!("Đổi tên khung") } else { t!("Sửa chữ") });
            items.push(Choice::new(label, "pencil", move || self.write_on(&id)).keys("Enter"));
        }
        if t.what().has_style() {
            items.push(self.style_choice());
        }
        if t.is_photo() {
            let id = id();
            items.push(Choice::new(t!("Cắt ảnh"), "crop", move || self.start_crop(&id)).keys("Enter"));
        }
        if t.cropped().is_some() {
            let id = id();
            items.push(Choice::new(t!("Lấy lại cả ảnh"), "undo-2", move || self.uncrop(&id)));
        }
        items.push(double);
        items.extend(layers);
        if t.what() == What::Frame {
            let id = id();
            items.push(Choice::new(t!("Bỏ khung, giữ đồ"), "ungroup", move || self.unframe(&id)).keys(Cmd::Ungroup.keys()));
        }
        if self.touch {
            let id = id();
            items.push(Choice::new(t!("Chọn thêm món khác"), "list-checks", move || {
                self.picked.set(vec![id.clone()]);
                self.adding.set(true);
            }));
        }
        items.extend(export);
        items.push(bin);
        self.open_menu("", from, t!("Món này"), items);
    }

    /// Phím “Tìm”: tới ô tìm trong dock.
    pub fn find(self) {
        self.menu.set(None);
        if self.phone {
            self.nav.set(true);
        } else {
            self.dock.set(true);
        }
        request_animation_frame(move || {
            if let Some(el) = self.search.get_untracked() {
                crate::dom::focus(&el);
                el.select();
            }
        });
    }

    pub fn new_folder(self) {
        self.form.set(Some(Form { id: None, title: String::new(), icon: "folder".into(), hue: "mint", icons: false }));
    }
}

#[component]
pub fn MenuLayer() -> impl IntoView {
    let b = Bench::here();
    let (under, over) = if b.phone { (60, 61) } else { (40, 41) };
    let open = calc(move || b.menu.with(Option::is_some));
    let read = move |f: fn(&OpenMenu) -> f64| calc(move || b.menu.with(|m| m.as_ref().map_or(0.0, f)));
    let (x, y, wide) = (read(|m| m.x), read(|m| m.y), read(|m| m.wide));
    let label = calc(move || b.menu.with(|m| m.as_ref().map(|m| m.label.clone()).unwrap_or_default()));
    let items = calc(move || b.menu.with(|m| m.as_ref().map(|m| m.items.clone()).unwrap_or_default()));
    let close = move |_| b.menu.set(None);
    view! {
        <Show when=yes!(open)>
            {back_closes(move |()| b.menu.set(None))}
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng menu") on:click=close style=format!("position: absolute; inset: 0; z-index: {under}; width: 100%; padding: 0; border: 0; background: transparent; cursor: default") />
            <div style=move || format!("position: absolute; left: {}px; top: {}px; z-index: {over}; width: {}px; animation: bz-drop .16s ease", x.get(), y.get(), wide.get())>
                <Menu label=label items=items />
            </div>
        </Show>
    }
}
