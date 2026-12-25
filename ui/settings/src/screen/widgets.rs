//! Trang Widget: thanh widget, từng widget và bảng tùy chỉnh của nó.

use super::ui::{Ui, seg};
use crate::prelude::*;
use blitz_core::model::Bell;
use blitz_core::rules::{POMO_LEAST, POMO_MOST, POMO_STEP};
use blitz_core::{PomoKind, Prefs};
use blitz_core::wire::{Air, Local, WidgetGroup, WidgetOptions};

/// Một thẻ widget.
#[derive(Clone, PartialEq)]
pub struct Tile {
    pub title: &'static str,
    pub text: &'static str,
    pub kind: WidgetKind,
    pub on: bool,
    pub places: Vec<Place>,
    pub toggle: On,
    pub tune: On,
    pub can_tune: bool,
}

const SIZES: [(Size, &str); 3] = [(Size::Small, vi!("Nhỏ")), (Size::Medium, vi!("Vừa")), (Size::Large, vi!("Lớn"))];

pub fn title(kind: WidgetKind, phone: bool) -> &'static str {
    match kind {
        WidgetKind::Note => t!("Ghi chú dán"),
        WidgetKind::Today => t!("Hôm nay"),
        WidgetKind::Pomo => "Pomodoro",
        WidgetKind::Habit => t!("Habit hôm nay"),
        WidgetKind::Zet if phone => t!("Zét"),
        WidgetKind::Zet => t!("Zét trên desktop"),
        WidgetKind::Game => t!("Zét nhảy"),
        WidgetKind::Isle => t!("Đảo nhỏ"),
        other => other.label(),
    }
}

fn text(kind: WidgetKind, phone: bool) -> &'static str {
    match (kind, phone) {
        (WidgetKind::Note, _) => t!("Viết nhanh một ý, rồi biến nó thành task khi cần."),
        (WidgetKind::Today, true) => t!("Việc hôm nay, tick ngay tại chỗ."),
        (WidgetKind::Today, false) => t!("Việc hôm nay và ô thêm nhanh, tick ngay tại chỗ."),
        (WidgetKind::Pomo, _) => t!("Chọn một task và độ dài, làm xong một lượt thì nghỉ."),
        (WidgetKind::Habit, true) => t!("Bong bóng thói quen, bấm là hôm nay đã làm."),
        (WidgetKind::Habit, false) => t!("Bong bóng thói quen, nhấn giữ là hôm nay đã làm."),
        (WidgetKind::Zet, true) => t!("Zét đứng trên màn hình chính, nhảy mừng khi bạn xong việc."),
        (WidgetKind::Zet, false) => t!("Bấm vào Zét để mở Inbox, kéo đi đâu cũng được. Tắt rồi thì Zét chỉ hiện khi tới giờ nhắc."),
        (WidgetKind::Game, _) => t!("Trò chơi một phút, mở trong giờ nghỉ."),
        (WidgetKind::Isle, _) => t!("Nuôi vài con thú trên một hòn đảo. Xong việc thật thì có năng lượng để chơi."),

        (WidgetKind::Now, _) => t!("Luôn thấy việc đang làm, xong thì tick ngay tại chỗ."),
        (WidgetKind::Resume, _) => t!("Dừng tay thì ghi một câu, lần sau biết làm tiếp từ đâu."),
        (WidgetKind::Pile, _) => t!("Có việc chen ngang thì việc cũ nằm chờ ở đây."),
        (WidgetKind::Three, _) => t!("Ba việc trọng tâm của hôm nay, to và dễ thấy."),
        (WidgetKind::Free, _) => t!("Chọn bạn còn bao lâu, app đưa một việc vừa khít."),

        (WidgetKind::Line, _) => t!("Một vạch mảnh ở mép trên màn hình, chạy theo lượt đang làm."),
        (WidgetKind::Flow, _) => t!("Làm tới khi muốn nghỉ, không cần đặt giờ trước."),
        (WidgetKind::Day, _) => t!("Hôm nay đã đi tới đâu, việc có giờ nằm ở đoạn nào."),
        (WidgetKind::Soon, _) => t!("Việc có giờ kế tiếp, đổi màu khi gần tới."),
        (WidgetKind::Days, _) => t!("Còn mấy ngày nữa tới ba dịp gần nhất."),
        (WidgetKind::Pace, _) => t!("Mỗi habit còn mấy ngày nữa là đủ tuần này."),
        (WidgetKind::Loud, _) => t!("Tới giờ thì phủ cả màn hình. Chỉ hiện với việc bạn bật “Nhắc to”."),

        (WidgetKind::Quick, _) => t!("Bấm phím “Thêm task” thì một ô nhỏ hiện ngay trên app đang dùng."),
        (WidgetKind::Park, _) => t!("Ghi vội một ý lúc đang làm, hết lượt mới xem lại."),
        (WidgetKind::Log, _) => t!("Viết một dòng về việc vừa làm được."),
        (WidgetKind::Shelf, _) => t!("Kéo file lại gần để gửi tạm, lúc cần thì mở."),
        (WidgetKind::Month, _) => t!("Lịch tháng nhỏ, bấm một ngày để xem việc hôm đó."),
        (WidgetKind::Board, _) => t!("Board vừa sửa, bấm là mở đúng board đó."),

        (WidgetKind::Break, _) => t!("Làm lâu thì Zét rủ nghỉ, và chờ tới khi bạn ngừng gõ."),
        (WidgetKind::Mate, _) => t!("Zét ngồi làm việc cạnh bạn trong lượt tập trung."),
        (WidgetKind::Sound, _) => t!("Tiếng mưa, sóng biển, quán cà phê để nghe lúc làm việc."),
        (WidgetKind::Music, _) => t!("Bài đang phát trên máy, kèm nút dừng và chuyển bài."),

        (WidgetKind::Done, _) => t!("Những việc và habit đã xong hôm nay, mới nhất ở trên."),
        (WidgetKind::Jar, _) => t!("Để dành giờ công sức cho một món quà thật."),
        (WidgetKind::Old, _) => t!("Mỗi ngày hỏi về một việc cũ: làm, để sau hay thôi."),
        (WidgetKind::Close, _) => t!("Từ 18:00, nhìn lại việc đã xong rồi chọn việc cho ngày mai."),
        (WidgetKind::Year, _) => t!("Mỗi ô một ngày, càng nhiều việc xong càng đậm."),
        (WidgetKind::Weeks, _) => t!("Mỗi ô một tuần, tô theo Project được làm nhiều nhất."),

        (WidgetKind::Strip, _) => t!("Mấy con thú của bạn đi lại ở mép dưới màn hình."),
        (WidgetKind::Photo, _) => t!("Ảnh bạn đã thêm vào Habit, Task hay Profile."),
    }
}

/// Điện thoại chỉ có những widget từ đầu, và Đảo nhỏ chưa có bản điện thoại.
fn is_here(kind: WidgetKind, phone: bool) -> bool {
    !phone || (kind.group() == WidgetGroup::Main && kind != WidgetKind::Isle)
}

/// Bật tắt cả widget. Bật lại mà nó chưa nằm ở đâu thì đưa về chỗ quen của nó.
fn toggle(w: &mut Widget) {
    w.on = !w.on;
    if w.on && !w.bar && !w.desk {
        *if w.kind.places().0 { &mut w.bar } else { &mut w.desk } = true;
    }
}

/// Bật tắt một chỗ. Bỏ chỗ cuối cùng nghĩa là tắt widget; chỗ đó vẫn được nhớ cho lần bật sau.
fn move_to(w: &mut Widget, desk: bool) {
    let last = if desk { !w.bar } else { !w.desk };
    let place = if desk { &mut w.desk } else { &mut w.bar };
    if *place && last {
        w.on = false;
    } else {
        *place = !*place;
    }
}

fn change(local: &mut Local, kind: WidgetKind, f: impl FnOnce(&mut Widget)) {
    match local.widgets.iter_mut().find(|w| w.kind == kind) {
        Some(w) => f(w),
        None => {
            let mut fresh = Widget::new(kind);
            f(&mut fresh);
            local.widgets.push(fresh);
        }
    }
}

impl Ui {
    fn widget(self, kind: WidgetKind) -> Widget {
        self.app.local.with(|l| l.widgets.iter().find(|w| w.kind == kind).cloned()).unwrap_or_else(|| Widget::new(kind))
    }

    pub fn tiles(self) -> Vec<Tile> {
        WidgetKind::ALL.into_iter().filter(|kind| is_here(*kind, self.phone)).map(|kind| self.tile(self.widget(kind))).collect()
    }

    fn tile(self, w: Widget) -> Tile {
        let kind = w.kind;
        let place = move |label: &str, icon: &str, on: bool, desk: bool| Place {
            label: label.into(),
            icon: icon.into(),
            on,
            press: On::from(move |_| self.place(kind, desk)),
        };
        let (bar, desk) = kind.places();
        let places = if kind.is_fixed() {
            // Tự chọn chỗ hiện, nên chỉ có bật hay tắt.
            vec![]
        } else if self.phone {
            // Trên điện thoại chỉ có một chỗ là màn hình chính, nhớ chung ô với desktop.
            let (label, icon) = if w.desk { (t!("Trên màn hình chính"), "smartphone") } else { (t!("Thêm ra màn hình chính"), "plus") };
            desk.then(|| place(label, icon, w.desk, true)).into_iter().collect()
        } else {
            [bar.then(|| place(t!("Thanh widget"), "panel-left", w.bar, false)), desk.then(|| place("Desktop", "pin", w.desk, true))]
                .into_iter()
                .flatten()
                .collect()
        };
        let tune = move |e: ev::MouseEvent| {
            let rows = untrack(|| self.options(kind).len()) as f64;
            let at = if self.phone { Spot::default() } else { self.near(&e).fit(430.0, rows * 72.0 + 76.0) };
            self.st.setup.set(Some((kind, at)));
        };
        Tile {
            title: title(kind, self.phone),
            text: text(kind, self.phone),
            kind,
            on: w.on,
            places,
            toggle: self.on_local(move |l| change(l, kind, toggle)),
            tune: tune.into(),
            can_tune: !kind.is_fixed(),
        }
    }

    fn place(self, kind: WidgetKind, desk: bool) {
        let old = self.app.local.with_untracked(|l| l.widgets.clone());
        let name = title(kind, self.phone);
        if self.phone {
            self.app.set_local(|l| change(l, kind, |w| w.desk = !w.desk));
        } else {
            self.app.set_local(|l| change(l, kind, |w| move_to(w, desk)));
        }
        let now = untrack(|| self.widget(kind));
        let said = match (self.phone, now.on, now.desk) {
            (false, false, _) => t!("Đã tắt {name}", name),
            (true, _, true) => t!("Đã thêm {name} ra màn hình chính", name),
            _ => return,
        };
        self.say_back(said, move || self.app.set_local(|l| l.widgets = old.clone()));
    }

    /// Các dòng cạnh hình màn hình: mở thanh ở đâu và khi nào.
    pub fn bar_rows(self) -> Vec<Line> {
        let bar = self.app.local.with(|l| l.bar.clone());
        let screens = seg(t!("Màn hình"), &[(true, t!("Mọi màn hình")), (false, t!("Màn chính"))], bar.all_screens, move |all| {
            self.app.set_local(|l| l.bar.all_screens = all);
        });
        let wait = seg(t!("Giữ chuột ở góc bao lâu"), &[(100, t!("0,1 giây")), (300, t!("0,3 giây")), (600, t!("0,6 giây"))], bar.wait, move |ms| {
            self.app.set_local(|l| l.bar.wait = ms);
        });
        let full = t!("Không mở khi có app toàn màn hình");
        let skip = Ctl::switch(full, bar.skip_full, self.on_local(|l| l.bar.skip_full = !l.bar.skip_full));
        let ruled = |line: Line| Line { line: true, ..line };
        vec![
            Line::new(t!("Mở được trên"), [screens]),
            ruled(Line::new(t!("Giữ chuột ở góc"), [wait]).note(t!("Lướt ngang qua thì không mở"))),
            ruled(Line::new(full, [skip]).note(t!("Như lúc xem phim, chơi game, thuyết trình"))),
        ]
    }

    pub fn corner_text(self) -> String {
        let corner = match self.app.local.with(|l| l.bar.corner) {
            Corner::Tl => t!("trên bên trái"),
            Corner::Tr => t!("trên bên phải"),
            Corner::Bl => t!("dưới bên trái"),
            Corner::Br => t!("dưới bên phải"),
        };
        t!("Góc {corner}. Bấm góc khác để đổi", corner)
    }

    /// Các dòng trong bảng tùy chỉnh của một widget.
    pub fn options(self, kind: WidgetKind) -> Vec<Line> {
        let o = self.widget(kind).options;
        let switch = |title: &'static str, on: bool, f: fn(&mut WidgetOptions)| {
            let press = self.on_local(move |l| change(l, kind, |w| f(&mut w.options)));
            Line::new(title, [Ctl::switch(title, on, press)])
        };
        let size = |title: &'static str| {
            let set = move |size| self.app.set_local(|l| change(l, kind, |w| w.options.size = size));
            Line::new(title, [seg(title, &SIZES.map(|(size, label)| (size, t!(label))), o.size, set)])
        };
        let top = || (!self.phone).then(|| switch(t!("Nằm trên mọi app"), o.top, |o| o.top = !o.top));
        let rows: Vec<Option<Line>> = match kind {
            WidgetKind::Note => {
                let pick = move |hue: &'static str| {
                    let hue = Hue::parse(hue).unwrap_or_default();
                    self.app.set_local(|l| change(l, kind, |w| w.options.hue = hue));
                };
                let hues = Ctl { kind: "hues", what: t!("Màu").into(), hue: o.hue.as_str(), pick: On::from(pick), ..Ctl::default() };
                vec![Some(Line::new(t!("Màu"), [hues])), Some(size(t!("Cỡ chữ"))), top()]
            }
            WidgetKind::Today => vec![Some(switch(t!("Hiện cả việc từ hôm trước"), o.late, |o| o.late = !o.late)), top()],
            WidgetKind::Pomo => {
                let p = self.app.with(|d| d.prefs());
                let ring = t!("Chuông khi hết lượt");
                let bells = Bell::ALL.map(|b| (b, b.label().to_owned())).into();
                // Chọn tới đâu kêu tới đó, để biết mình đang chọn tiếng gì.
                let set = move |bell| {
                    self.app.set_local(|l| change(l, kind, |w| w.options.bell = bell));
                    widgets::sound::chime(bell, PomoKind::Work);
                };
                vec![
                    Some(self.minutes(t!("Làm"), p.pomo_work, (POMO_STEP, POMO_LEAST, POMO_MOST), |p| &mut p.pomo_work)),
                    Some(self.minutes(t!("Nghỉ"), p.pomo_rest, (1, 1, 30), |p| &mut p.pomo_rest)),
                    Some(self.minutes(t!("Nghỉ dài, sau 4 lượt"), p.pomo_long, (5, 5, 60), |p| &mut p.pomo_long)),
                    Some(Line::new(ring, [self.pick(ring, bells, o.bell, set)])),
                ]
            }
            WidgetKind::Habit => vec![Some(switch(t!("Chỉ hiện habit chưa làm"), o.left, |o| o.left = !o.left))],
            WidgetKind::Zet => vec![
                Some(size(t!("Cỡ"))),
                Some(switch(t!("Nói khi tới giờ nhắc"), o.talk, |o| o.talk = !o.talk)),
                (!self.phone).then(|| switch(t!("Đi dạo khi đứng trên taskbar"), o.walk, |o| o.walk = !o.walk)),
            ],
            WidgetKind::Isle => vec![top()],
            WidgetKind::Game => vec![
                Some(switch(t!("Chỉ mở trong giờ nghỉ"), o.rest_only, |o| o.rest_only = !o.rest_only).note(t!("Theo giờ nghỉ của Pomodoro"))),
                Some(switch(t!("Có tiếng"), o.sound, |o| o.sound = !o.sound)),
            ],
            WidgetKind::Sound => {
                let what = t!("Tiếng nền");
                let set = move |air| self.app.set_local(|l| change(l, kind, |w| w.options.air = air));
                vec![
                    Some(Line::new(what, [self.pick(what, Air::ALL.map(|a| (a, a.label().to_owned())).into(), o.air, set)])),
                    Some(switch(t!("Tắt khi hết lượt"), o.hush, |o| o.hush = !o.hush)),
                    top(),
                ]
            }
            WidgetKind::Photo => vec![Some(switch(t!("Treo thành dây ba tấm"), o.row, |o| o.row = !o.row)), top()],
            other if other.is_fixed() => vec![],
            _ => vec![top()],
        };
        let ruled = |(i, line): (usize, Line)| Line { line: i > 0, ..line };
        rows.into_iter().flatten().enumerate().map(ruled).collect()
    }

    /// Số phút của Pomodoro, thêm bớt từng nấc. Cả desktop lẫn điện thoại dùng chung nên nó nằm trong cài đặt chung.
    fn minutes(self, title: &'static str, now: u16, (by, least, most): (u16, u16, u16), at: fn(&mut Prefs) -> &mut u16) -> Line {
        let step = Ctl {
            kind: "step",
            what: title.into(),
            label: t!("{now} phút", now),
            minus: self.on_prefs(move |p| {
                let m = at(p);
                *m = m.saturating_sub(by).max(least);
            }),
            plus: self.on_prefs(move |p| {
                let m = at(p);
                *m = (*m + by).min(most);
            }),
            ..Ctl::default()
        };
        Line::new(title, [step])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaving_the_last_place_turns_the_widget_off_but_remembers_it() {
        let mut w = Widget { bar: true, desk: true, ..Widget::new(WidgetKind::Note) };
        move_to(&mut w, true);
        assert_eq!((w.on, w.bar, w.desk), (true, true, false));
        move_to(&mut w, false);
        assert_eq!((w.on, w.bar, w.desk), (false, true, false));
        toggle(&mut w);
        assert_eq!((w.on, w.bar), (true, true));
    }

    #[test]
    fn turning_on_a_widget_with_no_place_gives_it_one() {
        let mut zet = Widget { on: false, desk: false, ..Widget::new(WidgetKind::Zet) };
        toggle(&mut zet);
        assert_eq!((zet.on, zet.bar, zet.desk), (true, false, true));
        let mut game = Widget { bar: false, ..Widget::new(WidgetKind::Game) };
        toggle(&mut game);
        assert_eq!((game.on, game.bar), (true, true));
        // Widget thêm sau chỉ có chỗ ở desktop.
        let mut jar = Widget { desk: false, ..Widget::new(WidgetKind::Jar) };
        toggle(&mut jar);
        assert_eq!((jar.on, jar.bar, jar.desk), (true, false, true));
    }

    #[test]
    fn the_phone_only_lists_widgets_it_can_draw() {
        let on_phone: Vec<_> = WidgetKind::ALL.into_iter().filter(|k| is_here(*k, true)).collect();
        assert_eq!(on_phone, [WidgetKind::Note, WidgetKind::Today, WidgetKind::Pomo, WidgetKind::Habit, WidgetKind::Zet, WidgetKind::Game]);
        assert!(WidgetKind::ALL.into_iter().all(|k| is_here(k, false)));
    }

    #[test]
    fn every_widget_belongs_to_a_group_shown_in_settings() {
        for kind in WidgetKind::ALL {
            assert!(WidgetGroup::ALL.contains(&kind.group()), "{kind:?}");
            assert!(!text(kind, false).is_empty() && !title(kind, false).is_empty(), "{kind:?}");
        }
    }
}
