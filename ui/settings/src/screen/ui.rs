//! Đồ dùng chung cho mọi trang: đọc và đổi cài đặt, mở menu đúng chỗ, và các ô điều khiển hay gặp.

use crate::prelude::*;
use blitz_core::Prefs;
use blitz_core::time::days_between;
use blitz_core::wire::Local;
use wasm_bindgen::JsCast;

/// Một nhóm dòng có khung, kèm bảng đang mở ở đầu nhóm nếu có.
#[derive(Clone, Default, PartialEq)]
pub struct Card {
    pub title: String,
    pub panel: Option<Panel>,
    pub rows: Vec<Line>,
}

impl Card {
    pub fn new(title: impl Into<String>, rows: impl Into<Vec<Line>>) -> Card {
        Card { title: title.into(), panel: None, rows: rows.into() }
    }
}

/// Chỗ của một nút trên màn, và cỡ của màn.
#[derive(Clone, Copy, Default)]
pub struct Near {
    right: f64,
    top: f64,
    bottom: f64,
    wide: f64,
    high: f64,
}

impl Near {
    /// Chỗ cho một bảng rộng `w`, cao chừng `h`: ngay dưới nút, hết chỗ thì lên trên, vẫn không vừa thì sát mép trên.
    pub fn fit(self, w: f64, h: f64) -> Spot {
        let below = self.bottom + 6.0;
        let y = if below + h < self.high { below } else { (self.top - h - 6.0).max(10.0) };
        Spot { x: (self.right - w).min(self.wide - w - 10.0).max(10.0), y, w }
    }
}

#[derive(Clone, Copy)]
pub struct Ui {
    pub app: App,
    pub st: State,
    pub phone: bool,
    /// Đang chạy trên Android, ở bố cục nào cũng vậy.
    pub touch: bool,
    pub root: NodeRef<html::Div>,
}

impl Ui {
    /// Đổi cài đặt chung, mọi máy cùng theo.
    pub fn prefs(self, f: impl FnOnce(&mut Prefs)) {
        let mut prefs = self.app.peek(|d| d.prefs());
        f(&mut prefs);
        self.app.send(Action::Save(vec![prefs.into()]));
    }

    /// Nút bấm đổi cài đặt chung.
    pub fn on_prefs(self, f: impl Fn(&mut Prefs) + Send + Sync + 'static) -> On {
        On::from(move |_| self.prefs(&f))
    }

    /// Nút bấm đổi cài đặt riêng của máy này.
    pub fn on_local(self, f: impl Fn(&mut Local) + Send + Sync + 'static) -> On {
        On::from(move |_| self.app.set_local(&f))
    }

    /// Nút vừa bấm nằm đâu trên màn. Phải hỏi ngay trong lúc bấm, chờ xong việc khác thì trình duyệt đã quên nút đó.
    pub fn near(self, e: &ev::MouseEvent) -> Near {
        let button = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let (Some(root), Some(button)) = (self.root.get_untracked(), button) else { return Near::default() };
        let (r, b) = (root.get_bounding_client_rect(), button.get_bounding_client_rect());
        let (wide, high) = (f64::from(root.offset_width()), f64::from(root.offset_height()));
        // Màn có thể đang được thu nhỏ, nên quy về px của chính nó.
        let zoom = if r.width() > 0.0 && wide > 0.0 { r.width() / wide } else { 1.0 };
        let (right, top, bottom) = ((b.right() - r.left()) / zoom, (b.top() - r.top()) / zoom, (b.bottom() - r.top()) / zoom);
        Near { right, top, bottom, wide, high }
    }

    /// Hàm tạo ra trong lúc bấm thuộc về nút đang bấm và mất theo nút đó. Menu, hộp hỏi và nút Hoàn tác được bấm sau,
    /// có khi nút kia đã không còn, nên hàm của chúng phải thuộc về cả app.
    fn lasting<T>(self, f: impl FnOnce() -> T) -> T {
        match self.st.root.get_value().and_then(|root| root.upgrade()) {
            Some(root) => root.with(f),
            None => f(),
        }
    }

    /// Menu cạnh nút vừa bấm. Chọn xong thì tự đóng.
    pub fn menu(self, near: Near, label: impl Into<String>, items: impl FnOnce() -> Vec<MenuItem>) {
        let items = self.lasting(items);
        let at = near.fit(220.0, items.len() as f64 * 43.0 + 24.0);
        self.pop(Pop { label: label.into(), items, at, sheet: false });
    }

    /// Danh sách chọn một: menu trên máy tính, tấm trượt trên điện thoại.
    pub fn choose(self, e: &ev::MouseEvent, label: impl Into<String>, items: impl FnOnce() -> Vec<MenuItem>) {
        if self.phone {
            self.pop(Pop { label: label.into(), items: self.lasting(items), at: Spot::default(), sheet: true });
        } else {
            self.menu(self.near(e), label, items);
        }
    }

    fn pop(self, pop: Pop) {
        let closing = |m: MenuItem| {
            let press = m.press;
            let run = move |e| {
                self.st.menu.set(None);
                press.call(e);
            };
            MenuItem { press: On::from(run), ..m }
        };
        let items = self.lasting(|| pop.items.into_iter().map(closing).collect());
        self.st.menu.set(Some(Pop { items, ..pop }));
    }

    /// Ô chọn một giá trị trong danh sách.
    pub fn pick<T: Copy + PartialEq + Send + Sync + 'static>(
        self,
        what: &'static str,
        list: Vec<(T, String)>,
        now: T,
        set: impl Fn(T) + Copy + Send + Sync + 'static,
    ) -> Ctl {
        let label = list.iter().find(|(x, _)| *x == now).map(|(_, s)| s.clone()).unwrap_or_default();
        let open = move |e: ev::MouseEvent| {
            let row = |(x, label): &(T, String)| {
                let x = *x;
                MenuItem::new(label.clone(), "", move |_| set(x)).on(x == now)
            };
            self.choose(&e, what, || list.iter().map(row).collect());
        };
        Ctl { kind: "pick", what: what.into(), label, press: open.into(), ..Ctl::default() }
    }

    /// Ô chọn giờ chẵn trong ngày.
    pub fn pick_hour(
        self,
        what: &'static str,
        hours: impl IntoIterator<Item = u8>,
        now: u8,
        set: impl Fn(&mut Prefs, u8) + Copy + Send + Sync + 'static,
    ) -> Ctl {
        let mut hours: Vec<u8> = hours.into_iter().collect();
        // Giờ đặt từ máy khác hay bản cũ có thể nằm ngoài danh sách; vẫn phải thấy nó.
        if !hours.contains(&now) {
            hours.push(now);
        }
        self.pick(what, hours.into_iter().map(|h| (h, hour(h))).collect(), now, move |h| self.prefs(|p| set(p, h)))
    }

    /// Hỏi lại trước khi làm.
    pub fn ask(self, ask: impl FnOnce() -> Ask) {
        self.st.ask.set(Some(self.lasting(ask)));
    }

    /// Báo việc vừa làm, kèm nút Hoàn tác cho những gì không nằm trong dữ liệu chung.
    pub fn say_back(self, text: impl Into<String>, back: impl Fn() + Send + Sync + 'static) {
        self.lasting(|| self.app.say_button(text, t!("Hoàn tác"), move |()| back()));
    }

    /// Chạy một lệnh của phần nền. Lỗi thì hiện nguyên câu, vì nó viết cho người dùng.
    pub fn run<T: 'static>(self, work: impl Future<Output = Result<T, blitz_core::wire::Oops>> + 'static, then: impl FnOnce(T) + 'static) {
        self.st.busy.set(true);
        spawn_local(async move {
            let done = work.await;
            self.st.busy.set(false);
            match done {
                Ok(got) => then(got),
                Err(e) => self.app.say(e.0),
            }
        });
    }
}

/// Dãy nút chọn một.
pub fn seg<T: Copy + PartialEq + Send + Sync + 'static>(
    what: &'static str,
    list: &[(T, &'static str)],
    now: T,
    set: impl Fn(T) + Copy + Send + Sync + 'static,
) -> Ctl {
    let item = |&(x, label): &(T, &'static str)| Choice { label: label.into(), on: x == now, press: On::from(move |_| set(x)) };
    Ctl { kind: "seg", what: what.into(), items: list.iter().map(item).collect(), ..Ctl::default() }
}

/// Viết hoa chữ đầu câu.
pub fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// `4` thành `04:00`.
pub fn hour(h: u8) -> String {
    blitz_core::fmt::hhmm(u16::from(h) * 60)
}

/// Lúc máy khác khớp lần cuối: "vừa xong", "2 phút trước", "lúc 21:40 hôm qua".
pub fn ago(clock: &Clock, at: Millis) -> String {
    let past = clock.now - at;
    let time = wall_time(clock, at);
    match (past / 60_000, days_between(wall_day(clock, at), clock.wall_day())) {
        (..1, _) => t!("vừa xong").into(),
        (m @ 1..60, _) => t!("{m} phút trước", m),
        (_, 0) => t!("lúc {time}", time),
        (_, 1) => t!("lúc {time} hôm qua", time),
        _ => t!("ngày {}", blitz_core::fmt::date(wall_day(clock, at), clock.wall_day())),
    }
}

/// Lúc của một bản sao lưu: "hôm nay, 04:00", "21/12, 04:00".
pub fn stamp(clock: &Clock, at: Millis) -> String {
    let (day, today) = (wall_day(clock, at), clock.wall_day());
    let day = match days_between(day, today) {
        0 => t!("hôm nay").into(),
        1 => t!("hôm qua").into(),
        _ => blitz_core::fmt::date(day, today),
    };
    format!("{day}, {}", wall_time(clock, at))
}

/// Ngày theo lịch, không theo giờ bắt đầu ngày mới: máy ghi lúc 2 giờ sáng thì đúng là 2 giờ sáng hôm đó.
fn wall_day(clock: &Clock, at: Millis) -> Day {
    Clock { now: at, ..*clock }.wall_day()
}

fn wall_time(clock: &Clock, at: Millis) -> String {
    blitz_core::fmt::hhmm(Clock { now: at, ..*clock }.minute())
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::time::{DAY_MS, HOUR_MS};

    /// 24/12/2026, 9:41, giờ Việt Nam.
    fn clock() -> Clock {
        Clock::new(1_798_080_060_000, 420).starting_at(4)
    }

    #[test]
    fn a_menu_opens_below_its_button_unless_the_screen_ends_there() {
        let near = Near { right: 1000.0, top: 200.0, bottom: 244.0, wide: 1440.0, high: 900.0 };
        assert_eq!(near.fit(220.0, 300.0), Spot { x: 780.0, y: 250.0, w: 220.0 });
        let low = Near { top: 700.0, bottom: 744.0, ..near };
        assert_eq!(low.fit(220.0, 300.0).y, 394.0);
        // Nút sát mép trái hay phải thì menu vẫn nằm trong màn.
        assert_eq!(Near { right: 100.0, ..near }.fit(220.0, 300.0).x, 10.0);
        assert_eq!(Near { right: 1436.0, ..near }.fit(220.0, 300.0).x, 1210.0);
    }

    #[test]
    fn a_device_says_when_it_was_last_in_step() {
        let c = clock();
        assert_eq!(ago(&c, c.now - 5_000), "vừa xong");
        assert_eq!(ago(&c, c.now + 90_000), "vừa xong");
        assert_eq!(ago(&c, c.now - 2 * 60_000), "2 phút trước");
        assert_eq!(ago(&c, c.now - 2 * HOUR_MS), "lúc 07:41");
        assert_eq!(ago(&c, c.now - 12 * HOUR_MS), "lúc 21:41 hôm qua");
        assert_eq!(ago(&c, c.now - 4 * DAY_MS), "ngày 20/12");
    }

    #[test]
    fn a_backup_is_named_by_its_day_and_time() {
        let c = clock();
        let four = c.now - 5 * HOUR_MS - 41 * 60_000;
        assert_eq!(stamp(&c, four), "hôm nay, 04:00");
        assert_eq!(stamp(&c, four - DAY_MS), "hôm qua, 04:00");
        assert_eq!(stamp(&c, four - 3 * DAY_MS), "21/12, 04:00");
        // Hai giờ sáng nay vẫn là hôm nay theo lịch, dù ngày làm việc chưa sang.
        assert_eq!(stamp(&c, four - 2 * HOUR_MS), "hôm nay, 02:00");
    }
}
