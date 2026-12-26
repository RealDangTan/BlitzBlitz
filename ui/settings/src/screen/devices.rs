//! Trang Máy và sao lưu.

use super::ui::{Card, Near, Ui, ago, capital};
use crate::prelude::*;
use blitz_core::fmt::stamp;
use wasm_bindgen_futures::JsFuture;

/// Chỗ chứa của gói miễn phí trên server, tính cả chữ lẫn ảnh.
const FREE: u64 = 5_000_000_000;

/// Hệ điều hành của một máy, đoán từ icon: app chỉ có bản Windows và bản Android.
fn system(icon: &str) -> &'static str {
    if matches!(icon, "smartphone" | "tablet") { "Android" } else { "Windows" }
}

/// Mức đã dùng nói theo GB như gói miễn phí, trừ khi còn quá ít.
fn used(n: u64) -> String {
    if n < 100_000_000 {
        return blitz_core::fmt::bytes(n);
    }
    let gb = format!("{:.1}", n as f64 / 1e9).replace('.', ",");
    format!("{} GB", gb.trim_end_matches(",0"))
}

/// Thư mục chứa file này.
fn folder_of(path: &str) -> &str {
    path.rfind(['\\', '/']).map_or("", |i| &path[..i])
}

impl Ui {
    pub fn load_devices(self) {
        if !bridge::is_native() {
            return;
        }
        self.load_pair();
        spawn_local(async move {
            self.fresh_backups().await;
        });
    }

    pub fn load_pair(self) {
        spawn_local(async move {
            if let Ok(pair) = api::pairing().await {
                self.st.pair.set(pair);
            }
        });
    }

    /// Các bản sao lưu đang có, mới nhất trước. `None` khi không đọc được; lỗi đã hiện ra rồi.
    async fn fresh_backups(self) -> Option<Vec<Backup>> {
        match api::backups().await {
            Ok(list) => {
                self.st.backups.set(list.clone());
                Some(list)
            }
            Err(e) => {
                self.app.say(e.0);
                None
            }
        }
    }

    pub fn devices(self) -> Vec<Card> {
        let pair = self.st.pair.get();
        let mut rows: Vec<Line> = pair.devices.iter().map(|d| self.device_line(d, pair.devices.len())).collect();
        if rows.is_empty() {
            let icon = match (self.touch, kit::screen::is_tablet()) {
                (false, _) => "monitor",
                (_, true) => "tablet",
                _ => "smartphone",
            };
            let me = Line::new(self.this_device(icon), [Ctl::state(t!("Đang dùng"), "mint")]);
            rows.push(me.note(t!("{}, chưa nối với máy nào", system(icon))).icon(icon, "mint"));
        }
        if pair.on {
            let all = pair.text + pair.media;
            let part = (all as f64 / FREE as f64 * 100.0).round().min(100.0);
            let note = t!("Đã dùng {} trong {} miễn phí", used(all), used(FREE));
            rows.push(Line::new(t!("Chỗ chứa để đồng bộ"), [Ctl::meter(t!("Chỗ đã dùng"), part, "mint")]).note(note).icon("hard-drive", "mint"));
        }
        if pair.on && self.touch {
            rows.extend(self.nonstop_lines());
        }
        let open = self.st.panel.get().filter(|_| !self.phone);
        let mine = Card { panel: open.filter(|p| matches!(p, Panel::Pair | Panel::Rename)), ..Card::new(t!("Máy của bạn"), rows) };
        let backup = Card { panel: open.filter(|p| *p == Panel::Folder), ..self.backup_card() };
        vec![mine, backup]
    }

    /// Trên Android: giữ kết nối khi app đã đóng, để thông báo ở đây đi theo việc vừa xong ở máy khác.
    fn nonstop_lines(self) -> Vec<Line> {
        let (name, on) = (t!("Giữ kết nối khi đã đóng app"), self.app.local.with(|l| l.nonstop));
        let note = if on {
            t!("Xong việc ở máy khác thì thông báo ở đây cũng đi. Android hiện một thông báo nhỏ không kêu khi đang nối")
        } else {
            t!("Chỉ khớp với máy khác khi bạn mở app")
        };
        let mut lines = vec![Line::new(name, [Ctl::switch(name, on, self.on_local(|l| l.nonstop = !l.nonstop))]).note(note)];
        if on {
            let open = move |_: ev::MouseEvent| {
                spawn_local(async move {
                    if let Err(e) = api::power_allow().await {
                        self.app.say(e.0);
                    }
                });
            };
            let line = Line::new(t!("Chạy không giới hạn pin"), [Ctl::button(t!("Cho phép"), "soft", "", open)]);
            lines.push(line.note(t!("Chưa cho thì máy để yên lâu Android sẽ cắt mạng, tới khi bạn mở màn hình mới khớp lại")));
        }
        lines
    }

    fn this_device(self, icon: &str) -> &'static str {
        match icon {
            "tablet" => t!("Tablet này"),
            "smartphone" => t!("Điện thoại này"),
            _ => t!("PC này"),
        }
    }

    fn device_line(self, d: &DeviceInfo, count: usize) -> Line {
        let os = system(&d.icon);
        if d.me {
            let (state, note) = match self.app.sync.get() {
                SyncState::Off | SyncState::Synced(_) => (Ctl::state(t!("Đang dùng"), "mint"), None),
                SyncState::Working => (Ctl::state(t!("Đang khớp"), "sky"), None),
                SyncState::Offline => (Ctl::state(t!("Đang mất mạng"), "gray"), Some(t!("Mọi thứ vẫn lưu trên máy này, có mạng thì tự khớp").to_owned())),
                SyncState::Failed(why) => (Ctl::state(t!("Chưa khớp được"), "coral"), Some(why)),
            };
            let plain = if d.name.is_empty() { os.to_owned() } else { format!("{os}, {}", d.name) };
            let (id, name, alone) = (d.id.clone(), d.name.clone(), count < 2);
            let more = Ctl::more(t!("Tùy chọn máy này"), move |e: ev::MouseEvent| self.my_menu(&e, id.clone(), &name, alone));
            return Line::new(self.this_device(&d.icon), [state, more]).note(note.unwrap_or(plain)).icon(&d.icon, "mint");
        }
        let clock = self.app.clock.get();
        let seen = d.seen.map_or(t!("chưa khớp lần nào").into(), |at| t!("khớp {}", ago(&clock, at)));
        let (id, name) = (d.id.clone(), d.name.clone());
        let more = Ctl::more(t!("Tùy chọn {name}", name), move |e: ev::MouseEvent| {
            let (id, gone) = (id.clone(), name.clone());
            let remove = move |_: ev::MouseEvent| {
                let (id, gone) = (id.clone(), gone.clone());
                self.ask(|| Ask {
                    title: t!("Gỡ {gone}", gone),
                    text: t!("Gỡ {gone}? Dữ liệu trên máy đó vẫn còn. Muốn nối lại thì quét mã lần nữa.", gone),
                    yes: t!("Gỡ máy").into(),
                    icon: "x".into(),
                    act: On::from(move |()| self.remove(id.clone(), t!("Đã gỡ {gone}", gone))),
                });
            };
            self.menu(self.near(&e), name.clone(), || vec![MenuItem::new(t!("Gỡ máy này"), "x", remove).danger()]);
        });
        Line::new(&d.name, [more]).note(format!("{os}, {seen}")).icon(&d.icon, "mint")
    }

    fn my_menu(self, e: &ev::MouseEvent, id: Id, name: &str, alone: bool) {
        let last = match self.app.sync.get_untracked() {
            SyncState::Synced(at) => t!("Lần cuối: {}", ago(&self.app.now(), at)),
            _ => String::new(),
        };
        let now = move |_: ev::MouseEvent| {
            spawn_local(async move {
                if let Err(e) = api::sync_now().await {
                    self.app.say(e.0);
                }
            });
        };
        let leave = move |_: ev::MouseEvent| {
            let id = id.clone();
            let mut text = String::from(t!("Thôi đồng bộ trên máy này? Dữ liệu ở đây vẫn còn, chỉ là không khớp với máy khác nữa."));
            if alone {
                text.push_str(t!(" Chưa có máy nào khác giữ mã ghép, nên lần sau sẽ bắt đầu lại từ đầu."));
            }
            self.ask(|| Ask {
                title: t!("Thôi đồng bộ").into(),
                text,
                yes: t!("Thôi đồng bộ").into(),
                icon: "x".into(),
                act: On::from(move |()| self.remove(id.clone(), t!("Máy này đã thôi đồng bộ").into())),
            });
        };
        let label = if name.is_empty() { t!("Máy này") } else { name };
        self.menu(self.near(e), label, || {
            vec![
                MenuItem::new(t!("Khớp ngay"), "refresh-cw", now).with_sub(last),
                MenuItem::new(t!("Đổi tên máy này"), "pencil", move |_| self.st.panel.set(Some(Panel::Rename))),
                MenuItem::new(t!("Thôi đồng bộ"), "x", leave).danger(),
            ]
        });
    }

    fn remove(self, id: Id, said: String) {
        self.run(async move { api::pair_remove(&id).await }, move |()| {
            self.load_pair();
            self.app.say(said);
        });
    }

    // ---- Nối máy

    pub fn open_pair(self) {
        self.st.code.set(PairCode::default());
        self.st.panel.set(Some(Panel::Pair));
        if self.st.pair.with_untracked(|p| p.on) {
            self.load_code();
        }
    }

    fn load_code(self) {
        spawn_local(async move {
            match api::pair_code().await {
                Ok(code) => self.st.code.set(code),
                Err(e) => {
                    // Không có mã thì đóng bảng, còn hơn để lại một khung QR trống.
                    self.st.panel.set(None);
                    self.app.say(e.0);
                }
            }
        });
    }

    /// Bật đồng bộ trên máy đầu tiên, rồi đưa ra mã để nối máy thứ hai.
    pub fn start_sync(self, server: String) {
        self.run(async move { api::pair_first(&server).await }, move |()| {
            self.load_code();
            self.load_pair();
        });
    }

    /// Đã nối vào nhóm máy có sẵn.
    pub fn joined(self) {
        self.st.panel.set(None);
        self.load_pair();
        self.app.say(t!("Đã nối. Dữ liệu từ máy kia đang về"));
    }

    pub fn rename(self, name: String) {
        self.run(async move { api::pair_rename(&name).await }, move |()| {
            self.st.panel.set(None);
            self.load_pair();
            self.app.say(t!("Đã đổi tên máy"));
        });
    }

    pub fn copy_code(self) {
        let text = self.st.code.with_untracked(|c| c.text.clone());
        spawn_local(async move {
            let done = JsFuture::from(window().navigator().clipboard().write_text(&text)).await;
            self.app.say(if done.is_ok() { t!("Đã chép mã ghép máy") } else { t!("Chưa chép được. Bạn bôi đen mã rồi chép giúp mình nhé") });
        });
    }

    // ---- Sao lưu

    fn backup_card(self) -> Card {
        let clock = self.app.clock.get();
        let (on, last, dir) = self.app.local.with(|l| (l.backup, l.backup_at, l.backup_dir.clone()));
        let last = last.map_or(t!("Chưa có bản nào").into(), |at| {
            let when = if (clock.now - at) / 60_000 < 1 { t!("vừa xong").into() } else { stamp(&clock, at) };
            t!("Lần gần nhất: {when}", when)
        });
        let daily = t!("Tự sao lưu mỗi ngày");
        let switch = Ctl::switch(daily, on, self.on_local(|l| l.backup = !l.backup));
        let now = (!self.touch).then(|| Ctl::button(t!("Sao lưu ngay"), "soft", "", move |_: ev::MouseEvent| self.back_up()));
        let mut rows =
            vec![Line::new(daily, now.into_iter().chain([switch]).collect::<Vec<_>>()).note(t!("{last}. Không gồm file gốc trong máy", last))];
        if self.touch {
            // Mỗi máy tự sao lưu phần của nó, nên máy Android không bật tắt được bản sao lưu của PC.
            return Card::new(t!("Sao lưu trên máy này"), rows);
        }
        let backups = self.st.backups.get();
        let place = match dir.trim() {
            "" => backups.first().map_or(t!("Thư mục của app"), |b| folder_of(&b.path)).to_owned(),
            dir => dir.to_owned(),
        };
        let own = !dir.trim().is_empty();
        let change = Ctl::button(t!("Đổi"), "soft", "", move |e: ev::MouseEvent| self.place_menu(&e, own));
        rows.push(Line::new(t!("Nơi lưu"), [change]).note(place));
        let old = move |e: ev::MouseEvent| {
            let near = self.near(&e);
            spawn_local(async move {
                // Có thể vừa có bản mới hay vừa đổi chỗ, nên hỏi lại đúng lúc cần. Trên trình duyệt thì dùng cái đang có.
                let list = if bridge::is_native() { self.fresh_backups().await } else { Some(self.st.backups.get_untracked()) };
                if let Some(list) = list {
                    self.old_menu(near, &list);
                }
            });
        };
        let pick = Ctl { kind: "pick", what: t!("Lấy lại bản cũ").into(), label: t!("Chọn ngày").into(), press: old.into(), ..Ctl::default() };
        rows.push(Line::new(t!("Lấy lại bản cũ"), [pick]).note(t!("Dữ liệu đang có được giữ thành một bản riêng trước khi thay")));
        Card::new(t!("Sao lưu trên PC"), rows)
    }

    fn old_menu(self, near: Near, list: &[Backup]) {
        const MOST: usize = 12;
        if list.is_empty() {
            self.app.say(t!("Chưa có bản sao lưu nào để lấy lại"));
            return;
        }
        let clock = self.app.now();
        let item = |b: &Backup| {
            let (path, when) = (b.path.clone(), stamp(&clock, b.at));
            let label = capital(&when);
            let back = MenuItem::new(label, "rotate-ccw", move |_| self.bring_back(path.clone(), t!("Đã lấy lại bản {when}", when), true));
            if b.before_restore { back.with_sub(t!("Có trước một lần lấy lại")) } else { back }
        };
        self.menu(near, t!("Lấy lại bản cũ"), || {
            let mut items: Vec<_> = list.iter().take(MOST).map(item).collect();
            if list.len() > MOST {
                items.push(MenuItem::new(t!("Xem hết trong thư mục"), "folder", move |_| self.open_backups()));
            }
            items
        });
    }

    fn back_up(self) {
        self.run(api::backup_now(), move |_| self.app.say(t!("Đã sao lưu")));
    }

    fn open_backups(self) {
        spawn_local(async move {
            if let Err(e) = api::open_backups().await {
                self.app.say(e.0);
            }
        });
    }

    fn place_menu(self, e: &ev::MouseEvent, own: bool) {
        self.menu(self.near(e), t!("Nơi lưu"), || {
            let mut items = vec![
                MenuItem::new(t!("Mở thư mục"), "folder", move |_| self.open_backups()),
                MenuItem::new(t!("Chọn chỗ khác"), "folder-input", move |_| self.st.panel.set(Some(Panel::Folder))),
            ];
            if own {
                items.push(MenuItem::new(t!("Về chỗ mặc định"), "rotate-ccw", move |_| self.keep_in(String::new())));
            }
            items
        });
    }

    /// Đổi nơi để bản sao lưu. Bản cũ vẫn nằm ở chỗ cũ.
    pub fn keep_in(self, dir: String) {
        let old = self.app.local.with_untracked(|l| l.backup_dir.clone());
        self.st.panel.set(None);
        self.say_back(t!("Bản sao lưu mới sẽ nằm ở chỗ này. Bản cũ vẫn ở chỗ cũ"), move || self.app.set_local(|l| l.backup_dir = old.clone()));
        self.app.set_local(|l| l.backup_dir = dir);
    }

    /// Thay dữ liệu bằng một bản cũ. Phần nền cất bản đang có trước, nên hoàn tác là lấy lại bản đó.
    fn bring_back(self, path: String, said: String, can_undo: bool) {
        self.run(async move { api::restore(&path).await }, move |()| {
            spawn_local(async move {
                let list = self.fresh_backups().await.unwrap_or_default();
                let kept = list.into_iter().filter(|b| b.before_restore).max_by_key(|b| b.at).filter(|_| can_undo);
                match kept.map(|b| b.path) {
                    Some(kept) => self.say_back(said, move || self.bring_back(kept.clone(), t!("Đã quay về như trước").into(), false)),
                    None => self.app.say(said),
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_is_told_in_the_unit_of_the_free_plan() {
        assert_eq!(used(800_000_000), "0,8 GB");
        assert_eq!(used(FREE), "5 GB");
        assert_eq!(used(3_200_000), "3,2 MB");
    }

    #[test]
    fn the_folder_of_a_backup_reads_both_kinds_of_slash() {
        assert_eq!(folder_of(r"D:\BlitzBlitz\Sao lưu\2026-12-24.db"), r"D:\BlitzBlitz\Sao lưu");
        assert_eq!(folder_of("a.db"), "");
    }
}
