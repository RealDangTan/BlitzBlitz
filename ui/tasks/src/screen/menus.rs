//! Menu nổi: của Section, của Task folder, của một việc.
use crate::prelude::*;
use blitz_core::list::Place;
use blitz_core::{Folder, Form, Status};
use leptos::wasm_bindgen::JsCast;
use web_sys::Element;

/// Cỡ của bảng icon khi nổi cạnh dock.
const ICONS: (f64, f64) = (336.0, 344.0);

/// Menu mọc ra từ đâu.
pub enum Anchor {
    /// Ngay dưới con trỏ, khi bấm chuột phải.
    Mouse(f64, f64),
    /// Dưới một nút. `left` là thẳng mép trái của nút, không thì thẳng mép phải.
    Button { el: Element, left: bool },
}

impl Anchor {
    pub fn mouse(e: &ev::MouseEvent) -> Anchor {
        e.prevent_default();
        Anchor::Mouse(e.client_x() as f64, e.client_y() as f64)
    }

    /// Nút vừa được bấm.
    pub fn button(e: &ev::MouseEvent, left: bool) -> Anchor {
        let el = e.current_target().or(e.target()).and_then(|t| t.dyn_into::<Element>().ok());
        let button = el.as_ref().and_then(|el| el.closest("button").ok().flatten()).or(el);
        match button {
            Some(el) => Anchor::Button { el, left },
            None => Anchor::Mouse(e.client_x() as f64, e.client_y() as f64),
        }
    }
}

impl State {
    pub fn menu_at(self, from: Anchor, label: impl Into<String>, width: f64, items: Vec<MenuItem>) {
        let rows = items.len() as f64 * 43.0 + 24.0 + items.iter().filter(|i| i.head).count() as f64 * 6.0;
        let Some((x, y)) = self.room_at(&from, width, rows) else { return };
        let items = items.into_iter().map(|i| self.closing(i)).collect();
        self.menu.set(Some(MenuBox { label: label.into(), x, y, w: width, items, ..MenuBox::default() }));
    }

    /// Góc trên trái cho một khung mọc ra từ `from` mà vẫn nằm trọn trong màn.
    fn room_at(self, from: &Anchor, width: f64, rows: f64) -> Option<(f64, f64)> {
        let root = self.root.get_untracked()?;
        let (wide, tall) = (root.offset_width() as f64, root.offset_height() as f64);
        let (x, mut y, above) = match from {
            Anchor::Mouse(x, y) => {
                let p = self.spot_at(*x, *y);
                (p.0, p.1, tall - rows - 10.0)
            }
            Anchor::Button { el, left } => {
                let r = el.get_bounding_client_rect();
                let (a, b) = (self.spot_at(r.left(), r.top()), self.spot_at(r.right(), r.bottom()));
                (if *left { a.0 } else { b.0 - width }, b.1 + 6.0, (a.1 - 6.0 - rows).max(10.0))
            }
        };
        if y + rows > tall - 10.0 {
            y = above;
        }
        Some((x.min(wide - width - 10.0).max(10.0), y))
    }

    /// Bấm một mục là menu đóng rồi mới làm.
    fn closing(self, item: MenuItem) -> MenuItem {
        let (press, pick) = (item.press, item.pick);
        MenuItem {
            press: On::from(move |e| {
                self.menu.set(None);
                press.call(e);
            }),
            pick: On::from(move |hue| {
                self.menu.set(None);
                pick.call(hue);
            }),
            ..item
        }
    }

    pub fn section_menu(self, id: &str, e: ev::MouseEvent) {
        let (name, drop) = (id.to_owned(), id.to_owned());
        let items = vec![
            MenuItem::new(t!("Đổi tên, đổi màu"), "pencil", move |_| self.name_section(&name)),
            MenuItem::new(t!("Xóa section"), "trash-2", move |_| self.drop_section(&drop)).danger(),
        ];
        self.menu_at(Anchor::button(&e, false), t!("Tùy chọn section"), 250.0, items);
    }

    /// Nhóm có nút cộng ở đầu: mọi Section, và nhóm "Chưa có section".
    pub fn can_write_in(self, id: &str) -> bool {
        matches!(self.lane_at(id), Some(Key::Section(_) | Key::Loose(_)))
    }

    /// Nút cộng ở đầu một nhóm.
    pub fn write_in_lane(self, id: &str) {
        let Some(key) = self.lane_at(id) else { return };
        self.folded.update(|f| {
            f.remove(id);
        });
        self.write_in(key);
        let css = format!("[data-sec=\"{id}\"] input");
        let see = move || self.show(self.find_in_board(&css));
        if self.touch {
            // Bàn phím lên làm khung nhỏ lại, nên cuộn một lần rồi cuộn lại khi nó đã đứng yên.
            let again = see.clone();
            self.later("show", 420, move || {
                see();
                self.later("show", 400, again);
            });
        } else {
            // Đầu cột dính lại khi cuộn, nên ô gõ ở đầu danh sách có thể đang nằm khuất phía trên.
            self.later("show", 40, see);
        }
    }

    pub fn folder_items(self, id: &str) -> Vec<MenuItem> {
        let Some(f) = self.app.peek(|d| d.folders.get(id).cloned()) else { return vec![] };
        let (name, look, drop) = (f.clone(), f.id.clone(), f.id.clone());
        vec![
            MenuItem::new(t!("Đổi tên"), "pencil", move |_| {
                self.form.set(Some(FolderEdit::of(&name)));
                if self.phone {
                    self.nav.set(true);
                }
                self.see_form();
            }),
            MenuItem::new(t!("Đổi icon"), f.icon(), move |_| self.open_icons(Some(&look))),
            MenuItem::colors(t!("Đổi màu"), f.hue.as_str(), move |to: &'static str| {
                let now = self.app.peek(|d| d.folders.get(&f.id).cloned());
                if let (Some(now), Some(hue)) = (now, Hue::parse(to)) {
                    self.app.send(Action::Save(vec![Folder { hue, ..now }.into()]));
                }
            }),
            MenuItem::new(t!("Xóa thư mục"), "trash-2", move |_| self.drop_folder(&drop)).danger(),
        ]
    }

    pub fn folder_menu(self, id: &str, from: Anchor) {
        let name = self.app.peek(|d| d.folder_name(Some(id)));
        self.menu_at(from, t!("Tùy chọn {name}", name), 250.0, self.folder_items(id));
    }

    /// Mở bảng icon cho một Task folder, hoặc cho ô đang sửa ở dock khi `id` là `None`.
    pub fn open_icons(self, id: Option<&str>) {
        let row = self.root.get_untracked().and_then(|r| {
            let row = r.query_selector(&format!("[data-drop=\"folder:{}\"]", id.unwrap_or_default())).ok().flatten();
            row.or_else(|| r.query_selector("[data-dock-list]").ok().flatten())
        });
        // Điện thoại thì bảng này là một tấm ở đáy, không cần chỗ đứng.
        let (x, y) = row.and_then(|el| self.room_at(&Anchor::Button { el, left: true }, ICONS.0, ICONS.1)).unwrap_or_default();
        self.menu.set(Some(MenuBox { label: t!("Đổi icon").into(), x, y, w: ICONS.0, tray: Some(Tray::Icon), folder: id.map(str::to_owned), tall: ICONS.1, ..MenuBox::default() }));
    }

    /// Android: bàn phím lên rồi thì cuộn cho thấy hết ô sửa thư mục.
    pub fn see_form(self) {
        if !self.touch {
            return;
        }
        self.later("form", 480, move || {
            let Some(root) = self.root.get_untracked() else { return };
            let find = |css: &str| root.query_selector(css).ok().flatten();
            if let (Some(list), Some(input)) = (find("[data-dock-list]"), find("[data-dock-list] input")) {
                let low = input.get_bounding_client_rect().bottom() - list.get_bounding_client_rect().bottom() + 124.0;
                if low > 0.0 {
                    super::pointer::scroll_by(&list, 0.0, low);
                }
            }
        });
    }

    /// Bấm chuột phải vào một việc.
    pub fn task_menu(self, id: &str, from: Anchor) {
        let Some(t) = self.task(id) else { return };
        let today = self.today();
        let id = t.id.clone();
        let run = move |f: fn(State, &str)| {
            let id = id.clone();
            move |_| f(self, &id)
        };
        let mut items = vec![];
        if !t.is_todo() {
            if t.status != Status::Open {
                items.push(MenuItem::new(t!("Đưa về danh sách"), "undo-2", run(State::reopen)));
            }
            if t.form == Form::Note {
                let id = t.id.clone();
                items.push(MenuItem::colors(t!("Đổi màu"), t.paper().as_str(), move |to: &'static str| self.edit(&id, vec![Edit::Hue(Hue::parse(to))])));
                if t.plan != Some(Plan::on(today)) {
                    items.push(MenuItem::new(t!("Hôm nay"), "sun", run(State::to_today)));
                }
            }
            items.push(MenuItem::new(t!("Đổi thành task"), "square-check", run(|s, id| s.turn(id, Form::Todo))));
        } else if t.is_open() {
            let picked = self.app.peek(|d| blitz_core::today::picks_on(d, today).iter().any(|p| p.task == t.id));
            let label = if picked { t!("Bỏ khỏi trọng tâm") } else { t!("Trọng tâm hôm nay") };
            items.push(MenuItem::new(label, "target", run(State::pick)).on(picked));
            if t.plan != Some(Plan::on(today)) {
                items.push(MenuItem::new(t!("Hôm nay"), "sun", run(State::to_today)));
            }
            items.push(MenuItem::new(t!("Để sau"), "hourglass", run(State::someday)));
            items.push(MenuItem::new(t!("Thôi không làm"), "ban", run(|s, id| s.shelve(id, false))));
            if !t.is_sub() {
                items.push(MenuItem::new(t!("Đổi thành ghi chú"), "sticky-note", run(|s, id| s.turn(id, Form::Note))));
            }
        } else if t.done_at.is_none() {
            items.push(MenuItem::new(t!("Đưa về danh sách"), "undo-2", run(State::reopen)));
            if self.place.with_untracked(|p| *p == Place::Someday) {
                items.push(MenuItem::new(t!("Thôi không làm"), "ban", run(|s, id| s.shelve(id, false))));
            }
        } else {
            items.push(MenuItem::new(t!("Chưa xong"), "undo-2", run(State::toggle)));
        }
        let kind = t.form.label().to_lowercase();
        items.push(MenuItem::new(t!("Xóa {kind}", kind), "trash-2", run(State::trash)).danger());
        self.menu_at(from, t!("Tùy chọn {kind}", kind), 250.0, items);
    }

    /// Bấm chuột phải ở bất cứ đâu trên bảng: trúng một việc thì mở menu của nó.
    /// Trên Android thì giữ tay là nhấc việc lên, nên menu không mở.
    pub fn context(self, e: ev::MouseEvent) {
        if self.touch {
            e.prevent_default();
            return;
        }
        let hit = e.target().and_then(|t| t.dyn_into::<Element>().ok()).filter(|el| !matches!(el.closest("input,textarea"), Ok(Some(_))));
        let id = hit.and_then(|el| el.closest("[data-task]").ok().flatten()).and_then(|el| el.get_attribute("data-task"));
        if let Some(id) = id {
            self.task_menu(&id, Anchor::mouse(&e));
        }
    }
}

/// Bảng "Đổi icon" của Task folder: nổi cạnh thư mục đó trên máy tính, là một tấm ở đáy trên điện thoại.
/// Chọn xong là đổi ngay, như Đổi màu.
#[component]
pub fn IconBox() -> impl IntoView {
    let s = State::here();
    let on = Memo::new(move |_| s.menu.with(|m| m.as_ref().is_some_and(|m| m.tray == Some(Tray::Icon))));
    let folder = move || s.menu.with(|m| m.as_ref().and_then(|m| m.folder.clone()));
    let look = Memo::new(move |_| match folder() {
        Some(id) => s.app.with(|d| {
            let (icon, hue) = d.folder_look(Some(&id));
            (icon.to_owned(), hue.as_str())
        }),
        None => s.form.with(|f| f.as_ref().map(|f| (f.icon().to_owned(), f.hue.as_str()))).unwrap_or_default(),
    });
    let (icon, hue) = (calc(move || look.get().0), calc(move || look.get().1));
    let close = move |_: ev::MouseEvent| s.menu.set(None);
    let pick = move |icon: String| {
        let id = untrack(folder);
        s.menu.set(None);
        match id {
            Some(id) => {
                if let Some(now) = s.app.peek(|d| d.folders.get(&id).cloned()) {
                    s.app.send(Action::Save(vec![Folder { icon, ..now }.into()]));
                }
            }
            None => s.form.update(|f| {
                if let Some(f) = f {
                    f.icon = icon;
                }
            }),
        }
        s.stay();
    };
    if s.phone {
        return view! {
            <Show when=yes!(on)>
                <Sheet title=t!("Đổi icon") on_close=close>
                    <IconPick phone=true icon=icon hue=hue tall="clamp(320px, 52vh, 420px)" on_pick=pick />
                </Sheet>
            </Show>
        }
        .into_any();
    }
    let bx = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(el) = bx.get() {
            request_animation_frame(move || super::show::focus(&el));
        }
    });
    let spot = move || s.menu.with(|m| m.as_ref().map(|m| format!("position: absolute; left: {}px; top: {}px; z-index: 41; width: {}px; animation: bz-drop .16s ease", m.x, m.y, m.w)));
    let skin = format!("outline: 0; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 8px; height: {}px", ICONS.1);
    view! {
        <Show when=yes!(on)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng bảng") on:click=close style="position: absolute; inset: 0; z-index: 40; width: 100%; padding: 0; border: 0; background: transparent; cursor: default" />
            <div style=spot>
                <div role="dialog" aria-label=t!("Đổi icon") tabindex="-1" node_ref=bx style=skin.clone()>
                    <IconPick icon=icon hue=hue tall=format!("{}px", ICONS.1 - 24.0) on_pick=pick />
                </div>
            </div>
        </Show>
    }
    .into_any()
}
