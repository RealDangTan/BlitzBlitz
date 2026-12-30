//! Trang Widget: thanh widget, từng widget và bảng tùy chỉnh của nó.

use super::ui::{Ui, seg};
use crate::prelude::*;
use blitz_core::model::Bell;
use blitz_core::rules::{POMO_LEAST, POMO_MOST, POMO_STEP, WORDS_LEAST, WORDS_MOST};
use blitz_core::{PomoKind, Prefs, Tongue, WordLevel, deck};
use blitz_core::shop;
use blitz_core::wire::{Air, WidgetGroup, WidgetOptions};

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
    /// Là món của Shop. Mua rồi thì nó vẫn nằm ở khu "Trong Shop".
    pub sold: bool,
    /// Giá, khi chưa mua: thay cho công tắc là nút sang Shop. Đang bật từ trước thì vẫn tắt được, nên ô này trống.
    pub price: String,
    /// "Tặng ở Level 10", khi một Level phía trước sẽ tặng nó.
    pub gift: String,
    pub shop: On,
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

        (WidgetKind::Loud, _) => t!("Tới giờ thì phủ cả màn hình. Chỉ hiện với việc bạn bật “Nhắc to”."),
        (WidgetKind::Quick, _) => t!("Bấm phím “Thêm task” thì một ô nhỏ hiện ngay trên app đang dùng."),
        (WidgetKind::Flash, true) => t!("Mỗi ngày vài từ mới, bấm để lật thẻ xem nghĩa."),
        (WidgetKind::Flash, false) => t!("Mỗi ngày vài từ mới, bấm để lật thẻ xem nghĩa. Thẻ tự viết cũng được."),
        (WidgetKind::Codes, _) => t!("Mã xác thực hai lớp, như app Google Authenticator. Bấm vào một tài khoản là mã hiện ra và được chép luôn."),
        // Còn lại thì `core/src/shop.rs` giữ câu tả, để Shop và ở đây nói như nhau.
        _ => shop::line(kind).map_or("", |line| t!(line)),
    }
}

/// Điện thoại có những widget từ đầu và Flashcard, còn Đảo nhỏ thì chưa có bản điện thoại.
fn is_here(kind: WidgetKind, phone: bool) -> bool {
    !phone || kind == WidgetKind::Flash || (kind.group() == WidgetGroup::Main && kind != WidgetKind::Isle)
}

/// Bật tắt cả widget.
fn toggle(w: &mut Widget) {
    if w.on {
        w.on = false;
    } else {
        w.turn_on();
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

impl Ui {
    fn widget(self, kind: WidgetKind) -> Widget {
        self.app.local.with(|l| l.widgets.iter().find(|w| w.kind == kind).cloned()).unwrap_or_else(|| Widget::new(kind))
    }

    pub fn tiles(self) -> Vec<Tile> {
        WidgetKind::ALL.into_iter().filter(|kind| is_here(*kind, self.phone) && !(*kind == WidgetKind::Music && bridge::is_mac())).map(|kind| self.tile(self.widget(kind))).collect()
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
        let good = shop::good(kind);
        let mine = || self.app.local.with(|l| self.app.with(|d| shop::has_widget(d, l, kind)));
        let locked = good.filter(|_| !w.on && !mine());
        let gift = locked.and_then(|g| shop::gift_level(g.code));
        Tile {
            sold: good.is_some(),
            price: locked.map(|g| g.price.to_string()).unwrap_or_default(),
            gift: gift.map(|n| t!("Tặng ở Level {n}", n)).unwrap_or_default(),
            shop: On::from(move |_| self.app.go.set(good.map(|g| Go::Shop(g.code.into())))),
            title: title(kind, self.phone),
            text: text(kind, self.phone),
            kind,
            on: w.on,
            places,
            toggle: self.on_local(move |l| l.change(kind, toggle)),
            tune: tune.into(),
            can_tune: !kind.is_fixed(),
        }
    }

    fn place(self, kind: WidgetKind, desk: bool) {
        let old = self.app.local.with_untracked(|l| l.widgets.clone());
        let name = title(kind, self.phone);
        if self.phone {
            self.app.set_local(|l| l.change(kind, |w| w.desk = !w.desk));
        } else {
            self.app.set_local(|l| l.change(kind, |w| move_to(w, desk)));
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
            ruled(Line::new(t!("Thứ tự trong thanh"), Vec::<Ctl>::new()).note(t!("Mở thanh, nắm đầu một widget rồi kéo lên xuống. Bấm chuột phải vào nó cũng dời được"))),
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
            let press = self.on_local(move |l| l.change(kind, |w| f(&mut w.options)));
            Line::new(title, [Ctl::switch(title, on, press)])
        };
        let size = |title: &'static str| {
            let set = move |size| self.app.set_local(|l| l.change(kind, |w| w.options.size = size));
            Line::new(title, [seg(title, &SIZES.map(|(size, label)| (size, t!(label))), o.size, set)])
        };
        let top = || (!self.phone).then(|| switch(t!("Nằm trên mọi app"), o.top, |o| o.top = !o.top));
        let rows: Vec<Option<Line>> = match kind {
            WidgetKind::Note => {
                let pick = move |hue: &'static str| {
                    let hue = Hue::parse(hue).unwrap_or_default();
                    self.app.set_local(|l| l.change(kind, |w| w.options.hue = hue));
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
                    self.app.set_local(|l| l.change(kind, |w| w.options.bell = bell));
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
            WidgetKind::Isle => vec![Some(switch(t!("Có tiếng"), o.sound, |o| o.sound = !o.sound)), top()],
            WidgetKind::Game => vec![
                Some(switch(t!("Chỉ mở trong giờ nghỉ"), o.rest_only, |o| o.rest_only = !o.rest_only).note(t!("Theo giờ nghỉ của Pomodoro"))),
                Some(switch(t!("Có tiếng"), o.sound, |o| o.sound = !o.sound)),
            ],
            WidgetKind::Sound => {
                let what = t!("Tiếng nền");
                let set = move |air| self.app.set_local(|l| l.change(kind, |w| w.options.air = air));
                vec![
                    Some(Line::new(what, [self.pick(what, Air::ALL.map(|a| (a, a.label().to_owned())).into(), o.air, set)])),
                    Some(switch(t!("Tắt khi hết lượt"), o.hush, |o| o.hush = !o.hush)),
                    top(),
                ]
            }
            WidgetKind::Codes => vec![
                Some(Line::new(t!("Mã bị báo sai"), Vec::<Ctl>::new()).note(if bridge::is_mac() {
                    t!("Mã tính theo đồng hồ của máy, lệch giờ thì mã sai. Bạn vào Cài đặt của máy rồi bật tự đặt giờ.")
                } else {
                    t!("Mã tính theo đồng hồ của máy, lệch giờ thì mã sai. Bạn vào Cài đặt của Windows, mục Thời gian và ngôn ngữ, rồi đồng bộ lại giờ.")
                })),
                top(),
            ],
            WidgetKind::Flash => {
                let p = self.app.with(|d| d.prefs());
                let (what, how) = (t!("Học gì"), t!("Trình độ"));
                let none = p.tongue.is_none().then(|| (None, t!("Chưa chọn").to_owned()));
                let tongues = Tongue::ALL.into_iter().map(|x| (Some(x), x.label().to_owned())).chain(none).collect();
                let tongue = self.pick(what, tongues, p.tongue, move |x| self.prefs(|p| p.tongue = x));
                let levels = WordLevel::ALL.map(|x| (x, x.label().to_owned())).into();
                let level = self.pick(how, levels, p.word_level, move |x| self.prefs(|p| p.word_level = x));
                let online = p.tongue != Some(Tongue::Own);
                let source = t!("Trình độ theo danh sách CEFR-J của Yukio Tono. Nghĩa từ Wiktionary, giấy phép CC BY-SA, qua kaikki.org. Từ tiếng Trung lọc theo danh sách HSK.");
                vec![
                    Some(Line::new(what, [tongue])),
                    online.then(|| Line::new(how, [level])),
                    online.then(|| self.words(t!("Từ mới mỗi ngày"), &p)),
                    online.then(|| Line::new(t!("Nguồn từ"), Vec::<Ctl>::new()).note(source)),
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

    /// Số từ mới mỗi ngày của Flashcard, chung cho mọi máy.
    fn words(self, title: &'static str, prefs: &Prefs) -> Line {
        let step = Ctl {
            kind: "step",
            what: title.into(),
            label: t!("{} từ", deck::a_day(prefs)),
            minus: self.on_prefs(|p| p.words_a_day = p.words_a_day.saturating_sub(1).max(WORDS_LEAST)),
            plus: self.on_prefs(|p| p.words_a_day = (p.words_a_day + 1).min(WORDS_MOST)),
            ..Ctl::default()
        };
        Line::new(title, [step])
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
        // Widget thêm sau thì hiện ngoài desktop trước, rồi mới cất vào thanh nếu muốn.
        let mut jar = Widget { desk: false, ..Widget::new(WidgetKind::Jar) };
        toggle(&mut jar);
        assert_eq!((jar.on, jar.bar, jar.desk), (true, false, true));
        move_to(&mut jar, false);
        move_to(&mut jar, true);
        assert_eq!((jar.on, jar.bar, jar.desk), (true, true, false));
    }

    #[test]
    fn the_phone_only_lists_widgets_it_can_draw() {
        let on_phone: Vec<_> = WidgetKind::ALL.into_iter().filter(|k| is_here(*k, true)).collect();
        assert_eq!(on_phone, [WidgetKind::Note, WidgetKind::Today, WidgetKind::Pomo, WidgetKind::Habit, WidgetKind::Zet, WidgetKind::Game, WidgetKind::Flash]);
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
