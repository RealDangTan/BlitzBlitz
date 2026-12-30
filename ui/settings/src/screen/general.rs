//! Trang Chung và trang Nhắc giờ.

use super::ui::{Card, Ui, hour, seg};
use crate::prelude::*;
use blitz_core::{Bell, Lang, Theme, shop};

/// Nhắc trước bao nhiêu phút.
const LEADS: [(Option<u16>, &str); 4] =
    [(Some(0), vi!("Đúng giờ")), (Some(10), vi!("Trước 10 phút")), (Some(60), vi!("Trước 1 tiếng")), (None, vi!("Không nhắc"))];
const EFFORTS: [(Effort, &str); 3] = [(Effort::Hour, vi!("1 tiếng")), (Effort::HalfDay, vi!("Nửa ngày")), (Effort::FullDay, vi!("Cả ngày"))];

impl Ui {
    pub fn general(self) -> Vec<Card> {
        let p = self.app.with(|d| d.prefs());
        let mut cards = Vec::new();
        if !self.touch {
            let (boot, tray) = self.app.local.with(|l| (l.boot, l.tray));
            let note = if tray {
                t!("Nhờ vậy app vẫn nhắc giờ và vẫn có widget")
            } else {
                t!("Khi đóng cửa sổ, app sẽ không nhắc giờ và không có widget")
            };
            let other = bridge::is_mac() || bridge::is_linux();
            let boot_name = if other { t!("Mở khi bật máy") } else { t!("Mở cùng Windows") };
            let tray_name = t!("Đóng cửa sổ thì vẫn chạy ngầm");
            cards.push(Card::new(
                t!("Khởi động"),
                [
                    Line::new(boot_name, [Ctl::switch(boot_name, boot, self.on_local(|l| l.boot = !l.boot))]),
                    Line::new(tray_name, [Ctl::switch(tray_name, tray, self.on_local(|l| l.tray = !l.tray))]).note(note),
                ],
            ));
        }
        let theme = seg(
            t!("Giao diện"),
            &[(Theme::Light, t!("Sáng")), (Theme::Dark, t!("Tối")), (Theme::Auto, t!("Theo máy"))],
            p.theme,
            move |theme| self.prefs(|p| p.theme = theme),
        );
        // Tên ngôn ngữ viết bằng chính ngôn ngữ đó, để lỡ chọn nhầm vẫn tìm được đường về.
        let lang = seg(t!("Ngôn ngữ"), &[(Lang::Vi, "Tiếng Việt"), (Lang::En, "English")], p.lang, move |lang| {
            self.prefs(|p| p.lang = lang);
        });
        let wall = ::parts::wall_of(&p.wall).map_or(t!("Nền trơn"), |w| t!(w.name));
        let icon = self.app.with(|d| self.app.local.with(|l| ::parts::app_icon_of(shop::app_icon(d, l))));
        let pick = |icon, panel| Ctl::button(t!("Chọn"), "soft", icon, move |_: ev::MouseEvent| self.st.panel.set(Some(panel)));
        let icon_note = if self.touch {
            t!("Icon mới hiện ra khi bạn rời app. Nếu icon ngoài màn hình chính mất thì kéo lại từ danh sách app")
        } else if bridge::is_mac() {
            t!("Đổi ở Dock và menu bar lúc app đang mở, chỉ trên máy này")
        } else if bridge::is_linux() {
            t!("Đổi ở khay, chỉ trên máy này")
        } else {
            t!("Đổi ở cửa sổ, thanh tác vụ, khay và lối tắt, chỉ trên máy này")
        };
        let looks = [
            Line::new(t!("Giao diện"), [theme]),
            Line::new(t!("Hình nền"), [Ctl::text(wall), pick("image", Panel::Walls)]).note(t!("Nằm sau các cột của màn Tasks. Lên Level và ghé Shop thì có thêm")),
            Line::new(t!("Icon app"), [Ctl::text(t!(icon.name)), pick("sparkles", Panel::Icons)]).note(icon_note),
            Line::new(t!("Ngôn ngữ"), [lang]),
        ];
        let open = self.st.panel.get().filter(|p| !self.phone && matches!(p, Panel::Walls | Panel::Icons));
        cards.push(Card { panel: open, ..Card::new(t!("Giao diện và ngôn ngữ"), looks) });
        let start = self.pick_hour(t!("Ngày mới bắt đầu lúc"), 0..=6, p.day_start, |p, h| p.day_start = h);
        let week = seg(t!("Tuần bắt đầu từ"), &[(false, t!("Thứ Hai")), (true, t!("Chủ nhật"))], p.sunday_first, move |sunday| {
            self.prefs(|p| p.sunday_first = sunday);
        });
        cards.push(Card::new(
            t!("Ngày và tuần"),
            [
                Line::new(t!("Ngày mới bắt đầu lúc"), [start]).note(t!("Hay thức khuya thì chọn muộn hơn, để việc làm lúc đó vẫn tính cho hôm trước")),
                Line::new(t!("Tuần bắt đầu từ"), [week]),
            ],
        ));
        let (cheer, sound, calm) = (t!("Zét nhảy mừng khi xong việc"), t!("Có tiếng khi tick"), t!("Giảm chuyển động"));
        cards.push(Card::new(
            t!("Hình và tiếng"),
            [
                Line::new(cheer, [Ctl::switch(cheer, p.cheer, self.on_prefs(|p| p.cheer = !p.cheer))]),
                Line::new(sound, [Ctl::switch(sound, p.sound, self.on_prefs(|p| p.sound = !p.sound))]),
                Line::new(calm, [Ctl::switch(calm, p.calm, self.on_prefs(|p| p.calm = !p.calm))])
                    .note(t!("Icon và bảng hiện ra ngay, không trượt hay nảy")),
            ],
        ));
        let update = crate::update::lines(self.app, self.touch);
        if !update.is_empty() {
            cards.push(Card::new(t!("Bản cập nhật"), update));
        }
        let support = self.support_lines();
        if !support.is_empty() {
            let open = self.st.panel.get().filter(|p| !self.phone && *p == Panel::Support);
            cards.push(Card { panel: open, ..Card::new(t!("Ủng hộ tác giả"), support) });
        }
        cards
    }

    pub fn reminders(self) -> Vec<Card> {
        let p = self.app.with(|d| d.prefs());
        let popup = self.app.local.with(|l| l.popup);
        let card = if self.touch {
            let name = t!("Hiện thông báo trên màn hình khóa");
            let note = t!("Thẻ nhắc trượt lên từ đáy màn hình, kể cả khi máy đang tắt màn hình. Tắt đi thì chỉ còn thông báo thường");
            Line::new(name, [Ctl::switch(name, p.card, self.on_prefs(|p| p.card = !p.card))]).note(note)
        } else {
            let name = t!("Hiện thẻ nhắc ra ngoài desktop");
            let note = if popup {
                t!("Tắt khi họp hay chia sẻ màn hình. Phím ` đóng thẻ ngay, dù bạn đang ở app nào")
            } else {
                t!("Không có gì tự bật lên desktop. Thẻ nhắc chỉ hiện trong app, tiếng nhắc vẫn kêu")
            };
            Line::new(name, [Ctl::switch(name, popup, self.on_local(|l| l.popup = !l.popup))]).note(note)
        };
        let bells = Bell::ALL.map(|b| (b, b.label().to_owned())).into();
        let ring = move |bell| {
            self.prefs(|p| p.bell = bell);
            widgets::sound::bell(bell);
        };
        let leads = LEADS.map(|(m, label)| (m, t!(label).to_owned())).into();

        let night = t!("Im lặng ban đêm");
        let toggle = move |_: ev::MouseEvent| {
            let keep = self.st.hush;
            self.prefs(|p| {
                p.hush = match p.hush {
                    Some(now) => {
                        keep.set_value(now);
                        None
                    }
                    None => Some(keep.get_value()),
                }
            });
        };
        let mut hush = Vec::new();
        if let Some((from, to)) = p.hush {
            hush.push(self.pick_hour(t!("Im lặng từ"), [21, 22, 23, 0], from, |p, h| p.hush = p.hush.map(|(_, to)| (h, to))));
            hush.push(Ctl::text(t!("đến")));
            hush.push(self.pick_hour(t!("Kêu lại từ"), 5..=9, to, |p, h| p.hush = p.hush.map(|(from, _)| (from, h))));
        }
        hush.push(Ctl::switch(night, p.hush.is_some(), toggle));
        let night_note = p.hush.map(|(_, to)| t!("Thẻ nhắc vẫn hiện đúng giờ, chỉ không kêu tới {}", hour(to))).unwrap_or_default();

        let toggle = move |_: ev::MouseEvent| {
            let keep = self.st.from;
            self.prefs(|p| {
                p.ask_result = match p.ask_result {
                    Some(now) => {
                        keep.set_value(now);
                        None
                    }
                    None => Some(keep.get_value()),
                }
            });
        };
        let mut ask = Vec::new();
        if let Some(from) = p.ask_result {
            let list = EFFORTS.map(|(e, label)| (e, t!(label).to_owned())).into();
            ask.push(Ctl::text(t!("từ")));
            ask.push(self.pick(t!("Hỏi với việc từ"), list, from, move |e| self.prefs(|p| p.ask_result = Some(e))));
        }
        ask.push(Ctl::switch(t!("Hỏi kết quả"), p.ask_result.is_some(), toggle));

        let mut due = vec![card];
        // Thẻ tự hiện ở màn hình chính cần quyền riêng của Android, nên có chỗ để mở lại trang cấp quyền đó.
        if self.touch && p.card {
            let open = move |_: ev::MouseEvent| {
                spawn_local(async move {
                    if let Err(e) = api::ring_allow().await {
                        self.app.say(e.0);
                    }
                });
            };
            due.push(Line::new(t!("Hiện cả ở màn hình chính"), [Ctl::button(t!("Cấp quyền"), "soft", "", open)]));
        }
        due.extend([
            Line::new(t!("Tiếng nhắc"), [self.pick(t!("Tiếng nhắc"), bells, p.bell, ring)]),
            Line::new(
                t!("Task mới có giờ thì nhắc"),
                [self.pick(t!("Task mới có giờ thì nhắc"), leads, p.lead, move |m| self.prefs(|p| p.lead = m))],
            ),
            Line::new(night, hush).note(night_note),
        ]);

        vec![
            Card::new(t!("Khi tới giờ"), due),
            Card::new(
                t!("Khi bấm Báo lại"),
                [
                    Line::new(t!("“Tối nay” là lúc"), [self.pick_hour(t!("Tối nay là lúc"), 17..=22, p.evening, |p, h| p.evening = h)]),
                    Line::new(t!("“Ngày mai” là lúc"), [self.pick_hour(t!("Ngày mai là lúc"), 6..=11, p.morning, |p, h| p.morning = h)]),
                ],
            ),
            Card::new(
                t!("Khi xong việc lớn"),
                [Line::new(t!("Hỏi “Kết quả là gì?”"), ask).note(t!("Câu trả lời được lưu vào Profile, để sau này viết CV"))],
            ),
        ]
    }
}
