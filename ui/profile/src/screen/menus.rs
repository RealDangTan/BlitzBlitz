//! Menu nổi của Project, thư mục con và file.
use crate::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use web_sys::Element;

pub const WIDE: f64 = 262.0;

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
        let Some(root) = self.root.get_untracked() else { return };
        let (wide, tall) = (root.offset_width() as f64, root.offset_height() as f64);
        let high = items.len() as f64 * 43.0 + 24.0 + items.iter().filter(|i| i.head).count() as f64 * 6.0;
        let (x, y) = match from {
            Anchor::Point(x, y) => self.spot_at(x, y),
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
        };
        let low = tall - high - if self.phone { 96.0 } else { 10.0 };
        let items = items.into_iter().map(|i| self.closing_item(i)).collect();
        self.menu.set(Some(MenuBox { label: label.into(), x: x.min(wide - WIDE - 10.0).max(10.0), y: y.min(low).max(10.0), items }));
    }

    /// Bấm một mục là menu đóng rồi mới làm.
    fn closing_item(self, item: MenuItem) -> MenuItem {
        let press = item.press;
        let press = On::from(move |e| {
            self.menu.set(None);
            press.call(e);
        });
        MenuItem { press, ..item }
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
        items.push(MenuItem::new(t!("Đổi tên, màu, thư mục"), "pencil", move |_| self.edit_project(&edit)));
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
        let to = place.clone();
        let mut items = vec![MenuItem::new(t!("Mở"), "eye", move |_| self.go_into(Area::Files, Some(to.clone())))];
        if !self.touch {
            items.push(MenuItem::new(t!("Mở trong File Explorer"), "folder", move |_| self.open_folder(place.clone())));
        }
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
