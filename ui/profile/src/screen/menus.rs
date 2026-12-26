//! Menu nổi của Project, thư mục con và file.
use crate::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use web_sys::Element;

pub const WIDE: f64 = 262.0;
/// Bảng chọn icon, cả viền.
pub const ICONS: (f64, f64) = (336.0, 344.0);

/// Menu mọc ra từ đâu, theo toạ độ của cửa sổ.
#[derive(Clone)]
pub enum Anchor {
    /// Ngay dưới con trỏ, hoặc dưới ngón tay vừa nhấn giữ.
    Point(f64, f64),
    /// Dưới một nút.
    Under(Element),
    /// Trên một nút nằm ở đáy màn.
    Over(Element),
}

impl Anchor {
    pub fn mouse(e: &ev::MouseEvent) -> Anchor {
        e.prevent_default();
        Anchor::Point(e.client_x() as f64, e.client_y() as f64)
    }

    /// Bấm chuột phải thì mọc ở con trỏ, bấm nút thì mọc dưới nút.
    pub fn event(e: &ev::MouseEvent) -> Anchor {
        if e.type_() == "contextmenu" { Anchor::mouse(e) } else { Anchor::button(e) }
    }

    pub fn button(e: &ev::MouseEvent) -> Anchor {
        let el = e.current_target().or(e.target()).and_then(|t| t.dyn_into::<Element>().ok());
        match el.and_then(|el| el.closest("button").ok().flatten().or(Some(el))) {
            Some(el) => Anchor::Under(el),
            None => Anchor::mouse(e),
        }
    }
}

impl State {
    /// Đổi một điểm trên cửa sổ sang toạ độ của màn.
    pub fn spot_at(self, x: f64, y: f64) -> (f64, f64) {
        let Some(root) = self.root.get_untracked() else { return (x, y) };
        let (r, k) = (root.get_bounding_client_rect(), crate::dom::scale_of(&root));
        ((x - r.left()) / k, (y - r.top()) / k)
    }

    pub fn menu_at(self, from: Anchor, label: impl Into<String>, items: Vec<MenuItem>) {
        let high = items.iter().map(|i| if i.colors { 100.0 } else if i.head { 49.0 } else { 43.0 }).sum::<f64>() + 24.0;
        let Some((x, y)) = self.room_at(self.corner(&from, high), WIDE, high) else { return };
        let items = items.into_iter().map(|i| self.closing_item(i)).collect();
        self.menu.set(Some(MenuBox { label: label.into(), x, y, items, icons: None }));
    }

    /// Góc trên bên trái của một hộp cao `high` mọc ra từ `from`, theo toạ độ của màn.
    fn corner(self, from: &Anchor, high: f64) -> (f64, f64) {
        match from {
            Anchor::Point(x, y) => self.spot_at(*x, *y),
            Anchor::Under(el) => {
                let r = el.get_bounding_client_rect();
                let p = self.spot_at(r.left(), r.bottom());
                (p.0, p.1 + 6.0)
            }
            Anchor::Over(el) => {
                let r = el.get_bounding_client_rect();
                let p = self.spot_at(r.left(), r.top());
                (p.0, p.1 - high - 6.0)
            }
        }
    }

    /// Đẩy hộp vào cho nằm trọn trong màn.
    fn room_at(self, (x, y): (f64, f64), w: f64, high: f64) -> Option<(f64, f64)> {
        let root = self.root.get_untracked()?;
        let (wide, tall) = (root.offset_width() as f64, root.offset_height() as f64);
        let low = tall - high - if self.phone { 96.0 } else { 10.0 };
        Some((x.min(wide - w - 10.0).max(10.0), y.min(low).max(10.0)))
    }

    /// Bấm một mục hay một màu là menu đóng rồi mới làm.
    fn closing_item(self, item: MenuItem) -> MenuItem {
        let (press, pick) = (item.press, item.pick);
        let press = On::from(move |e| {
            self.menu.set(None);
            press.call(e);
        });
        let pick = On::from(move |hue: &'static str| {
            self.menu.set(None);
            pick.call(hue);
        });
        MenuItem { press, pick, ..item }
    }

    /// Các mục "Đổi icon", "Đổi màu" và đổi chỗ, giống nhau cho Project và thư mục con.
    fn look_items(self, at: &Place, from: &Anchor) -> Vec<MenuItem> {
        let (icon, hue) = self.app.peek(|d| dress_of(d, at));
        let spot = self.corner(from, ICONS.1);
        let (look, paint) = (at.clone(), at.clone());
        let mut items = vec![
            MenuItem::new(t!("Đổi icon"), icon, move |_| {
                if let Some((x, y)) = self.room_at(spot, ICONS.0, ICONS.1) {
                    self.menu.set(Some(MenuBox { label: t!("Đổi icon").into(), x, y, items: vec![], icons: Some(look.clone()) }));
                }
            }),
            MenuItem::colors(t!("Đổi màu"), hue.as_str(), move |to: &'static str| self.dress(&paint, None, Hue::parse(to))),
        ];
        let (_, line) = self.line_of(at);
        let mine = line.iter().position(|(x, _)| x == at);
        if let Some(i) = mine.filter(|i| *i > 0) {
            let at = at.clone();
            items.push(MenuItem::new(t!("Đưa lên trước"), "chevron-up", move |_| self.seat_at(&at, i - 1)));
        }
        if let Some(i) = mine.filter(|i| *i + 1 < line.len()) {
            let at = at.clone();
            items.push(MenuItem::new(t!("Đưa ra sau"), "chevron-down", move |_| self.seat_at(&at, i + 1)));
        }
        items
    }

    pub fn dress(self, at: &Place, icon: Option<String>, hue: Option<Hue>) {
        if let Some(new) = self.app.peek(|d| dressed(d, at, icon, hue)) {
            self.app.send(Action::Save(vec![new]));
        }
    }

    /// Dãy mà một thư mục đang đứng trong đó, và chỗ chứa cả dãy. `None` là dãy Project ở dock.
    fn line_of(self, at: &Place) -> (Option<Place>, Vec<(Place, String)>) {
        let paths = self.app.paths.get_untracked();
        self.app.peek(|d| match up_of(d, &paths, at) {
            Some(up) => {
                let line = self.trees.with_untracked(|t| nooks(d, &paths, t.get(&up.project).and_then(Shelf::tree), &up));
                (Some(up), line)
            }
            None => (None, top_projects(d, &paths).into_iter().map(|p| (Place::root(p.id), p.name)).collect()),
        })
    }

    /// Đưa một thư mục tới chỗ thứ `to` trong dãy của nó. Chỉ đổi thứ tự trong app, thư mục trên máy còn nguyên.
    pub fn seat_at(self, at: &Place, to: usize) {
        let (up, line) = self.line_of(at);
        let Some((_, name)) = line.iter().find(|(x, _)| x == at) else { return };
        let keys = moved_to(line.iter().map(|(x, _)| x.key().to_owned()).collect(), at.key(), to);
        let step = match up {
            None => Action::Arrange { kind: Kind::Project, ids: keys },
            Some(up) => {
                let Some(p) = self.app.peek(|d| d.projects.get(&up.project).cloned()) else { return };
                Action::Save(vec![blitz_core::Project { rows: woven(&p.rows, keys), ..p }.into()])
            }
        };
        let text = t!("Đã dời “{}”", name);
        self.app.send_undoable(step, move |_| text);
    }

    pub fn place_menu(self, at: Place, from: Anchor) {
        if at.sub.is_empty() { self.project_menu(&at.project, from) } else { self.dir_menu(at, from) }
    }

    pub fn project_menu(self, id: &str, from: Anchor) {
        let Some(p) = self.app.peek(|d| d.projects.get(id).cloned()) else { return };
        let (open, edit, done, drop) = (Place::root(id), p.id.clone(), p.clone(), p.id.clone());
        let linked = self.app.paths.with_untracked(|x| x.contains_key(id));
        let mut items = vec![];
        if linked && !self.touch {
            items.push(MenuItem::new(t!("Mở trong File Explorer"), "folder", move |_| self.open_folder(open.clone())));
        }
        items.push(self.look_item());
        items.push(MenuItem::new(t!("Đổi tên, thư mục"), "pencil", move |_| self.edit_project(&edit)));
        items.extend(self.look_items(&Place::root(id), &from));
        items.push(match p.closed {
            None => MenuItem::new(t!("Xong project"), "check", move |_| self.start_closing(&done.id)),
            Some(_) => MenuItem::new(t!("Mở lại project"), "refresh-cw", move |_| self.reopen_project(&done.id)),
        });
        items.push(MenuItem::new(t!("Gỡ khỏi Profile"), "x", move |_| self.drop_project(&drop)));
        self.menu_at(from, p.name, items);
    }

    /// Menu của một thư mục con trong Linked folder. Không có mục nào đổi tên hay xóa nó.
    pub fn dir_menu(self, place: Place, from: Anchor) {
        let label = last_of(&place.sub).to_owned();
        let (at, to) = (place.clone(), place.clone());
        let mut items = vec![MenuItem::new(t!("Mở"), "eye", move |_| self.go_into(Area::Files, Some(to.clone())))];
        if !self.touch {
            items.push(MenuItem::new(t!("Mở trong File Explorer"), "folder", move |_| self.open_folder(place.clone())));
        }
        items.extend(self.look_items(&at, &from));
        self.menu_at(from, label, items);
    }

    fn look_item(self) -> MenuItem {
        let list = self.as_list.get_untracked();
        let (label, icon) = if list { (t!("Xem dạng lưới"), "layout-grid") } else { (t!("Xem dạng danh sách"), "list") };
        MenuItem::new(label, icon, move |_| self.as_list.set(!list))
    }

    pub fn item_menu(self, i: &Item, from: Anchor) {
        let app = app_of(&i.ext, self.touch);
        let mut items = vec![];
        if i.in_app() {
            let i = i.clone();
            items.push(MenuItem::new(t!("Xem"), "eye", move |_| self.open_item(&i)));
        }
        if !matches!(i.from, Source::Copy(..)) {
            let label = t!("Mở bằng {app}", app);
            let i = i.clone();
            items.push(MenuItem::new(label, "maximize-2", move |_| self.open_out(&i)));
        }
        if i.path().is_some() {
            if !self.touch {
                let i = i.clone();
                items.push(MenuItem::new(t!("Hiện trong File Explorer"), "folder", move |_| self.reveal(&i)));
            }
            let i = i.clone();
            let label = if self.is_pinned(&i) { t!("Bỏ ghim") } else { t!("Ghim dưới tên project") };
            items.push(MenuItem::new(label, "pin", move |_| self.toggle_pin(&i)));
        }
        if let Source::Copy(mark, _) = &i.from {
            let (mark, title) = (mark.clone(), i.title.clone());
            items.push(MenuItem::new(t!("Bỏ bản sao này"), "x", move |_| {
                let text = t!("Đã bỏ bản sao {title}. File gốc còn nguyên", title);
                self.app.send_undoable(Action::Remove { items: vec![(Kind::FileMark, mark.clone())] }, move |_| text);
            }));
        }
        self.menu_at(from, i.title.clone(), items);
    }

    /// Android: nhấn giữ một nhịp thay cho bấm chuột phải.
    pub fn hold(self, e: ev::PointerEvent, open: impl FnOnce(Anchor) + 'static) {
        if !self.touch || e.button() != 0 {
            return;
        }
        let at = (e.client_x() as f64, e.client_y() as f64);
        let moved = move |e: ev::PointerEvent| {
            if (e.client_x() as f64 - at.0).hypot(e.client_y() as f64 - at.1) >= 9.0 {
                self.never("hold");
            }
        };
        let lifted = move |_: ev::PointerEvent| {
            self.never("hold");
            if self.skip.get_value() {
                self.eat_click();
            }
        };
        Drag::start(moved, lifted);
        self.later("hold", 450, move || {
            // Tay còn đang nhấn: cú bấm lúc nhấc tay không được mở luôn file.
            self.skip.set_value(true);
            open(Anchor::Point(at.0, at.1));
        });
    }
}

/// Android: đang nhấn giữ một thẻ thì menu của máy không bật lên.
pub fn hush_the_phone(s: State) {
    if !s.touch {
        return;
    }
    Effect::new(move |_| {
        let Some(root) = s.root.get() else { return };
        let hush = Closure::<dyn Fn(web_sys::Event)>::new(|e: web_sys::Event| e.prevent_default());
        let _ = root.add_event_listener_with_callback("contextmenu", hush.as_ref().unchecked_ref());
        hush.forget();
    });
}
