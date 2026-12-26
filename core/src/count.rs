//! Đếm ngày: còn bao lâu tới một dịp, hoặc đã bao lâu kể từ một ngày.

use crate::t;
use crate::act::Draft;
use crate::fmt;
use crate::lunar::Lunar;
use crate::model::{Form, Hue, Plan, Task};
use crate::time::*;
use chrono::Datelike;
use serde::de::{Deserializer, DeserializeOwned};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Ngày đó có trở lại không.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Again {
    #[default]
    Never,
    Year,
    /// Mỗi năm, vào đúng ngày âm lịch của `Count::day`.
    Lunar,
}

impl Again {
    pub const ALL: [Again; 3] = [Again::Never, Again::Year, Again::Lunar];

    pub fn label(self) -> &'static str {
        match self {
            Again::Never => t!("Một lần"),
            Again::Year => t!("Mỗi năm"),
            Again::Lunar => t!("Mỗi năm, theo âm lịch"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CountLook {
    /// Thẻ trắng, con số có màu.
    #[default]
    Plain,
    /// Phủ kín màu.
    Full,
    /// Khung dày kiểu cũ.
    Frame,
    /// Phủ màu, có chấm bi.
    Dots,
    /// Nền màu nhạt.
    Soft,
    /// Phủ màu, có sọc chéo.
    Stripes,
    /// Ô vuông như khăn trải bàn.
    Check,
    /// Chuyển từ nhạt sang đậm.
    Fade,
    /// Phủ màu, có đường chỉ khâu.
    Stitch,
    /// Giấy vở có dòng kẻ.
    Lined,
    /// Tờ lịch bóc, có hai lỗ ở đầu.
    Calendar,
    /// Cuống vé, hai bên khuyết tròn.
    Ticket,
    // Từ đây là quà lên Level, xem [`crate::rewards`].
    /// Bóng như viên kẹo.
    Candy,
    /// Sóng ở chân thẻ.
    Waves,
    /// Bảng xanh viết phấn.
    Chalk,
    /// Trời đêm có sao.
    Night,
    /// Con số sáng đèn trên nền tối.
    Neon,
    /// Mạ vàng.
    Gold,
    /// Tuyết rơi, đọng ở chân thẻ.
    Snow,
    /// Tấm ván gỗ.
    Wood,
    /// Cánh hoa rơi.
    Sakura,
    /// Bảng mạch điện.
    Circuit,
    /// Cực quang trên nền đêm.
    Aurora,
    /// Mảnh kính màu có viền chì.
    Glass,
    /// Ánh cầu vồng trên giấy bạc.
    Holo,
    // Bốn kiểu cuối bán ở Shop, xem [`crate::shop`].
    /// Phong bì viền xanh đỏ.
    Airmail,
    /// Lát dưa hấu.
    Melon,
    /// Trang truyện tranh.
    Comic,
    /// Trời xanh có mây.
    Cloud,
}

impl CountLook {
    pub const ALL: [CountLook; 29] = [
        CountLook::Plain,
        CountLook::Full,
        CountLook::Frame,
        CountLook::Dots,
        CountLook::Soft,
        CountLook::Stripes,
        CountLook::Check,
        CountLook::Fade,
        CountLook::Stitch,
        CountLook::Lined,
        CountLook::Calendar,
        CountLook::Ticket,
        CountLook::Candy,
        CountLook::Waves,
        CountLook::Chalk,
        CountLook::Night,
        CountLook::Neon,
        CountLook::Gold,
        CountLook::Snow,
        CountLook::Wood,
        CountLook::Sakura,
        CountLook::Circuit,
        CountLook::Aurora,
        CountLook::Glass,
        CountLook::Holo,
        CountLook::Airmail,
        CountLook::Melon,
        CountLook::Comic,
        CountLook::Cloud,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            CountLook::Plain => "plain",
            CountLook::Full => "full",
            CountLook::Frame => "frame",
            CountLook::Dots => "dots",
            CountLook::Soft => "soft",
            CountLook::Stripes => "stripes",
            CountLook::Check => "check",
            CountLook::Fade => "fade",
            CountLook::Stitch => "stitch",
            CountLook::Lined => "lined",
            CountLook::Calendar => "calendar",
            CountLook::Ticket => "ticket",
            CountLook::Candy => "candy",
            CountLook::Waves => "waves",
            CountLook::Chalk => "chalk",
            CountLook::Night => "night",
            CountLook::Neon => "neon",
            CountLook::Gold => "gold",
            CountLook::Snow => "snow",
            CountLook::Wood => "wood",
            CountLook::Sakura => "sakura",
            CountLook::Circuit => "circuit",
            CountLook::Aurora => "aurora",
            CountLook::Glass => "glass",
            CountLook::Holo => "holo",
            CountLook::Airmail => "airmail",
            CountLook::Melon => "melon",
            CountLook::Comic => "comic",
            CountLook::Cloud => "cloud",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CountLook::Plain => t!("Trắng"),
            CountLook::Full => t!("Phủ màu"),
            CountLook::Frame => t!("Khung"),
            CountLook::Dots => t!("Chấm bi"),
            CountLook::Soft => t!("Màu nhạt"),
            CountLook::Stripes => t!("Sọc chéo"),
            CountLook::Check => t!("Ca rô"),
            CountLook::Fade => t!("Chuyển màu"),
            CountLook::Stitch => t!("Đường chỉ"),
            CountLook::Lined => t!("Giấy vở"),
            CountLook::Calendar => t!("Tờ lịch"),
            CountLook::Ticket => t!("Cuống vé"),
            CountLook::Candy => t!("Viên kẹo"),
            CountLook::Waves => t!("Sóng biển"),
            CountLook::Chalk => t!("Bảng phấn"),
            CountLook::Night => t!("Trời đêm"),
            CountLook::Neon => t!("Đèn neon"),
            CountLook::Gold => t!("Mạ vàng"),
            CountLook::Snow => t!("Tuyết rơi"),
            CountLook::Wood => t!("Vân gỗ"),
            CountLook::Sakura => t!("Hoa rơi"),
            CountLook::Circuit => t!("Bảng mạch"),
            CountLook::Aurora => t!("Cực quang"),
            CountLook::Glass => t!("Kính màu"),
            CountLook::Holo => t!("Ánh cầu vồng"),
            CountLook::Airmail => t!("Bưu thiếp"),
            CountLook::Melon => t!("Dưa hấu"),
            CountLook::Comic => t!("Truyện tranh"),
            CountLook::Cloud => t!("Mây bồng"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CountUnits {
    /// "431 ngày"
    #[default]
    Days,
    /// "7 tuần 6 ngày"
    Weeks,
    /// "2 năm 5 tháng"
    Months,
}

impl CountUnits {
    pub const ALL: [CountUnits; 3] = [CountUnits::Days, CountUnits::Weeks, CountUnits::Months];

    pub fn label(self) -> &'static str {
        match self {
            CountUnits::Days => t!("Ngày"),
            CountUnits::Weeks => t!("Tuần và ngày"),
            CountUnits::Months => t!("Năm và tháng"),
        }
    }
}

/// Phần riêng của một Task dáng [`Form::Count`]. Màu nằm ở `Task::hue`, giờ nhắc ở `Task::time`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Count {
    /// Ngày của dịp đó, hoặc ngày bắt đầu đếm. Lặp lại thì đây là lần đầu.
    pub day: Day,
    /// Đếm xem đã được bao lâu, thay vì còn bao lâu.
    pub up: bool,
    #[serde(deserialize_with = "known")]
    pub again: Again,
    #[serde(deserialize_with = "known")]
    pub look: CountLook,
    #[serde(deserialize_with = "known")]
    pub units: CountUnits,
    /// Tên icon trong kho icon của app. Trống là không có icon.
    pub icon: String,
    /// Nhắc trước bao nhiêu ngày, 0 là nhắc đúng ngày. `None` là không nhắc.
    pub ahead: Option<u16>,
}

/// Cả [`Count`] nằm trong một ô, nên một kiểu do bản app mới hơn thêm vào không được làm mất luôn ngày của nó.
fn known<'a, D: Deserializer<'a>, T: DeserializeOwned + Default>(from: D) -> Result<T, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(from)?).unwrap_or_default())
}

/// Những gì cần để vẽ một đếm ngày vào một ngày.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// Từng con số và đơn vị của nó: `(7, "tuần")`, `(6, "ngày")`. Luôn có ít nhất một, nhiều nhất hai.
    pub parts: Vec<(i64, &'static str)>,
    /// Tổng số ngày, không bao giờ âm.
    pub days: i64,
    /// Đang đếm lên từ một ngày đã qua.
    pub up: bool,
    /// Đúng vào ngày đó. Đếm lên mà lặp mỗi năm thì ngày kỷ niệm nào cũng tính.
    pub today: bool,
    /// Dòng nhỏ bên dưới: "Còn tới 6/2/2027", "Từ 24/7/2024", hoặc "Hôm nay".
    pub line: String,
}

impl Reading {
    /// "Còn 7 tuần 6 ngày", "Đã 431 ngày", hoặc "Hôm nay". Cho lời nhắc và những chỗ chỉ có một dòng chữ.
    pub fn text(&self) -> String {
        if self.days == 0 {
            return t!("Hôm nay").into();
        }
        let parts: Vec<_> = self.parts.iter().map(|(n, unit)| format!("{n} {unit}")).collect();
        let long = parts.join(" ");
        if self.up { t!("Đã {}", long) } else { t!("Còn {}", long) }
    }

    /// "Đếm ngày, còn 44 ngày". Cho chip ngày, nơi một việc thường ghi ngày định làm.
    pub fn chip(&self) -> String {
        let text = self.text();
        let mut rest = text.chars();
        let first = rest.next().into_iter().flat_map(char::to_lowercase);
        format!("{}, {}", Form::Count.label(), first.chain(rest).collect::<String>())
    }
}

impl Count {
    pub fn on(day: Day) -> Count {
        Count { day, ..Count::default() }
    }

    /// Lần gần nhất không sớm hơn `today`. `None` khi ngày đó chỉ có một lần và đã qua.
    pub fn next(&self, today: Day) -> Option<Day> {
        if self.day >= today {
            return Some(self.day);
        }
        match self.again {
            Again::Never => None,
            // 29/2 thì năm thường lấy 28/2.
            Again::Year => (today.year()..=today.year() + 1)
                .map(|year| clamp_day(year, self.day.month(), self.day.day()))
                .find(|day| *day >= today),
            Again::Lunar => {
                let (first, now) = (Lunar::of(self.day), Lunar::of(today).year);
                // Tháng nhuận nhiều năm mới có một lần, nên các năm sau theo tháng thường cùng số.
                (now..=now + 1).map(|year| Lunar { year, leap: false, ..first }.solar()).find(|day| *day >= today)
            }
        }
    }

    /// Chuyển giữa "còn bao lâu" và "đã bao lâu". Hỏi một ngày đã qua còn bao lâu là hỏi lần sau của nó, nên ngày chỉ có một
    /// lần thì thành mỗi năm.
    pub fn toward(self, up: bool, today: Day) -> Count {
        let once = !up && self.day < today && self.again == Again::Never;
        Count { up, again: if once { Again::Year } else { self.again }, ..self }
    }

    /// Có rơi đúng vào ngày này không, cho các ô lịch.
    pub fn falls_on(&self, day: Day) -> bool {
        self.next(day) == Some(day)
    }

    /// Đọc con số vào ngày `today`. Ngày chỉ có một lần mà đã qua thì tự đếm lên.
    pub fn read(&self, today: Day) -> Reading {
        let next = self.next(today).filter(|_| !self.up || self.day > today);
        let (from, to) = next.map_or((self.day, today), |next| (today, next));
        let (up, days) = (next.is_none(), days_between(from, to));
        let line = match next {
            _ if days == 0 => t!("Hôm nay").into(),
            Some(next) => t!("Còn tới {}", fmt::date(next, today)),
            None => t!("Từ {}", fmt::date(self.day, today)),
        };
        Reading { parts: parts(from, to, self.units), days, up, today: self.falls_on(today), line }
    }
}

/// Chia khoảng từ `a` tới `b` thành những con số để đọc, bỏ các số 0.
fn parts(a: Day, b: Day, units: CountUnits) -> Vec<(i64, &'static str)> {
    let day = |n| (n, if n == 1 { t!("ngày") } else { t!("ngày" @ "nhiều") });
    let week = |n| (n, if n == 1 { t!("tuần") } else { t!("tuần" @ "nhiều") });
    let month = |n| (n, if n == 1 { t!("tháng") } else { t!("tháng" @ "nhiều") });
    let year = |n| (n, if n == 1 { t!("năm") } else { t!("năm" @ "nhiều") });
    let days = days_between(a, b);
    let mut out = match units {
        CountUnits::Days => vec![day(days)],
        CountUnits::Weeks => vec![week(days / 7), day(days % 7)],
        CountUnits::Months => {
            let whole = (b.year() - a.year()) * 12 + b.month() as i32 - a.month() as i32;
            let months = if add_months(a, whole) > b { whole - 1 } else { whole };
            let rest = days_between(add_months(a, months), b);
            let (years, months) = (months as i64 / 12, months as i64 % 12);
            // Đã tính bằng năm thì vài ngày lẻ không còn đáng nói.
            if years > 0 { vec![year(years), month(months)] } else { vec![month(months), day(rest)] }
        }
    };
    out.retain(|(n, _)| *n > 0);
    if out.is_empty() { vec![day(0)] } else { out }
}

impl Task {
    /// Phần đếm ngày, chỉ khi việc này đang là đếm ngày.
    pub fn counting(&self) -> Option<&Count> {
        self.count.as_ref().filter(|_| self.form == Form::Count)
    }

    /// Con số để vẽ hôm nay, chỉ khi việc này đang là đếm ngày.
    pub fn reading(&self, today: Day) -> Option<Reading> {
        self.counting().map(|c| c.read(today))
    }

    /// Chỗ của việc này trên lịch: Planned date, còn đếm ngày thì là lần sắp tới của nó.
    pub fn dated(&self, today: Day) -> Option<Plan> {
        if self.form == Form::Count { self.counting()?.next(today).map(Plan::on) } else { self.plan }
    }

    /// Màu giấy của ghi chú, màu nền của đếm ngày.
    pub fn paper(&self) -> Hue {
        self.hue.unwrap_or(if self.form == Form::Note { Hue::Yellow } else { Hue::Sky })
    }
}

/// Một dịp có sẵn để chọn nhanh khi thêm đếm ngày.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preset {
    pub title: &'static str,
    pub hue: Hue,
    pub count: Count,
}

impl Preset {
    pub fn draft(&self) -> Draft {
        Draft {
            title: self.title.into(),
            form: Form::Count,
            hue: Some(self.hue),
            count: Some(self.count.clone().into()),
            ..Draft::default()
        }
    }

    /// Đưa dịp này vào một bản nháp đang soạn. Tên người dùng đã gõ thì giữ, tên do một dịp khác điền thì thay. Cách đếm
    /// và lời nhắc đã chọn cũng giữ, vì dịp có sẵn không nói gì về chúng.
    pub fn fill(&self, d: &mut Draft, today: Day) {
        let title = d.title.trim();
        if title.is_empty() || presets(today).iter().any(|p| p.title == title) {
            d.title = self.title.into();
        }
        let old = d.count.take().unwrap_or_default();
        d.form = Form::Count;
        d.hue = Some(self.hue);
        d.count = Some(Count { units: old.units, ahead: old.ahead, ..self.count.clone() }.into());
    }
}

impl Draft {
    /// Đổi bản nháp sang dáng khác. Những gì đã chọn cho dáng cũ vẫn còn đó, để đổi qua đổi lại không mất gì.
    pub fn turn(&mut self, form: Form, today: Day) {
        if form == Form::Count && self.count.is_none() {
            self.count = Some(Count::on(self.plan.map_or(today, |p| p.start)).into());
        }
        // Giờ nhắc của đếm ngày mà đứng một mình ở một việc chưa có ngày thì việc đó thành ra hẹn hôm nay.
        if form != Form::Count && self.plan.is_none() {
            (self.time, self.until) = (None, None);
        }
        self.form = form;
    }

    /// Chọn ngày cho thứ đang soạn: ngày định làm của một việc, hoặc ngày của dịp đang đếm.
    pub fn aim(&mut self, day: Day) {
        match self.form {
            Form::Count => self.count.get_or_insert_with(Default::default).day = day,
            _ => self.plan = Some(Plan::on(day)),
        }
    }

    /// Con số sẽ thấy khi thêm, chỉ khi bản nháp đang là đếm ngày.
    pub fn reading(&self, today: Day) -> Option<Reading> {
        self.count.as_ref().filter(|_| self.form == Form::Count).map(|c| c.read(today))
    }

    /// Đã đủ để thêm chưa. Một việc thì phải có tên; ghi chú và đếm ngày chưa có tên thì lấy tên của dáng nó.
    pub fn is_ready(&self) -> bool {
        self.form != Form::Todo || !self.title.trim().is_empty()
    }
}

/// Các dịp có sẵn, mỗi dịp đã mang ngày của lần sắp tới.
pub fn presets(today: Day) -> Vec<Preset> {
    let new = |title, icon: &str, hue, look, first, again| {
        let count = Count { again, look, icon: icon.into(), ..Count::on(first) };
        Preset { title, hue, count: Count { day: count.next(today).unwrap_or(first), ..count } }
    };
    // Năm gốc nào cũng được, miễn là đã qua.
    let year = |month, day| clamp_day(1990, month, day);
    let moon = |month, day| Lunar { year: 1990, month, day, leap: false }.solar();
    vec![
        new(t!("Tết Nguyên đán"), "flower-2", Hue::Coral, CountLook::Dots, moon(1, 1), Again::Lunar),
        new(t!("Năm mới"), "party-popper", Hue::Sky, CountLook::Plain, year(1, 1), Again::Year),
        new("Valentine", "heart", Hue::Pink, CountLook::Full, year(2, 14), Again::Year),
        new(t!("Quốc tế Phụ nữ"), "rose", Hue::Grape, CountLook::Frame, year(3, 8), Again::Year),
        new(t!("Trung thu"), "moon-star", Hue::Yellow, CountLook::Dots, moon(8, 15), Again::Lunar),
        new(t!("Giáng sinh"), "gift", Hue::Mint, CountLook::Full, year(12, 25), Again::Year),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Priority;
    use serde_json::json;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    /// Ngày trong ảnh mẫu của người dùng.
    fn now() -> Day {
        d("2026-12-24")
    }

    fn yearly(day: &str) -> Count {
        Count { again: Again::Year, ..Count::on(d(day)) }
    }

    fn since(day: &str, units: CountUnits) -> Count {
        Count { up: true, units, ..Count::on(d(day)) }
    }

    #[test]
    fn the_numbers_read_like_the_cards_the_user_showed() {
        let r = since("2024-07-24", CountUnits::Months).read(now());
        assert_eq!((r.parts, r.line.as_str()), (vec![(2, "năm"), (5, "tháng")], "Từ 24/7/2024"));
        let r = since("2025-10-19", CountUnits::Days).read(now());
        assert_eq!((r.parts, r.days, r.up), (vec![(431, "ngày")], 431, true));
        let r = Count { units: CountUnits::Weeks, ..Count::on(d("2027-02-17")) }.read(now());
        assert_eq!((r.parts.clone(), r.line.as_str(), r.up), (vec![(7, "tuần"), (6, "ngày")], "Còn tới 17/2/2027", false));
        assert_eq!((r.text().as_str(), r.chip().as_str()), ("Còn 7 tuần 6 ngày", "Đếm ngày, còn 7 tuần 6 ngày"));
        assert_eq!(yearly("2020-01-01").read(now()).parts, [(8, "ngày")]);
    }

    #[test]
    fn tet_is_counted_by_the_moon() {
        let tet = Count { again: Again::Lunar, ..Count::on(d("2024-02-10")) };
        assert_eq!(tet.read(now()).line, "Còn tới 6/2/2027");
        assert_eq!(tet.next(d("2027-02-06")), Some(d("2027-02-06")));
        assert_eq!(tet.next(d("2027-02-07")), Some(d("2028-01-26")));
        // Trước cả lần đầu thì lần đầu là lần tới.
        assert_eq!(tet.next(d("2023-06-01")), Some(d("2024-02-10")));
    }

    #[test]
    fn a_leap_month_or_a_thirtieth_still_comes_every_year() {
        let leap = Count { again: Again::Lunar, ..Count::on(d("2025-07-25")) };
        assert_eq!(leap.next(now()), Some(Lunar { year: 2027, month: 6, day: 1, leap: false }.solar()));
        // 30 tháng Chạp là giao thừa; năm thiếu thì giao thừa là 29.
        let eve = Lunar { year: 2023, month: 12, day: 30, leap: false }.solar();
        assert_eq!(eve, d("2024-02-09"));
        assert_eq!(Count { again: Again::Lunar, ..Count::on(eve) }.next(now()), Some(d("2027-02-05")));
    }

    #[test]
    fn the_twenty_ninth_of_february_falls_back_a_day() {
        let c = yearly("2024-02-29");
        assert_eq!(c.next(now()), Some(d("2027-02-28")));
        assert_eq!(c.next(d("2028-01-01")), Some(d("2028-02-29")));
        assert!(c.falls_on(d("2027-02-28")) && !c.falls_on(d("2028-02-28")));
    }

    #[test]
    fn the_day_itself_says_today() {
        for c in [Count::on(now()), yearly("2001-12-24"), since("2026-12-24", CountUnits::Months)] {
            let r = c.read(now());
            assert_eq!((r.parts.clone(), r.line.as_str(), r.today), (vec![(0, "ngày")], "Hôm nay", true), "{c:?}");
            assert_eq!((r.text().as_str(), r.chip().as_str()), ("Hôm nay", "Đếm ngày, hôm nay"));
        }
    }

    #[test]
    fn an_anniversary_keeps_counting_and_knows_its_day() {
        let love = Count { again: Again::Year, ..since("2024-12-24", CountUnits::Months) };
        let r = love.read(now());
        assert_eq!((r.parts.clone(), r.line.as_str(), r.today), (vec![(2, "năm")], "Từ 24/12/2024", true));
        assert_eq!(r.text(), "Đã 2 năm");
        assert!(!love.read(d("2026-12-25")).today);
    }

    #[test]
    fn a_past_day_counts_up_and_a_future_one_counts_down_whatever_was_chosen() {
        let past = Count::on(d("2026-12-20")).read(now());
        assert_eq!((past.days, past.up, past.line.as_str()), (4, true, "Từ 20/12"));
        let wedding = since("2027-01-10", CountUnits::Weeks).read(now());
        assert_eq!((wedding.parts, wedding.up, wedding.line.as_str()), (vec![(2, "tuần"), (3, "ngày")], false, "Còn tới 10/1/2027"));
    }

    #[test]
    fn asking_how_long_until_a_past_day_means_its_next_year() {
        let love = since("2024-07-24", CountUnits::Days);
        let next = love.clone().toward(false, now());
        assert_eq!((next.again, next.read(now()).line.as_str()), (Again::Year, "Còn tới 24/7/2027"));
        assert_eq!(next.toward(true, now()).read(now()).line, "Từ 24/7/2024");
        assert_eq!(Count::on(d("2027-01-10")).toward(false, now()).again, Again::Never);
    }

    #[test]
    fn months_never_show_a_zero_or_overshoot() {
        let read = |a: &str, b: &str| parts(d(a), d(b), CountUnits::Months);
        assert_eq!(read("2026-12-24", "2027-02-06"), [(1, "tháng"), (13, "ngày")]);
        assert_eq!(read("2026-12-24", "2027-01-24"), [(1, "tháng")]);
        assert_eq!(read("2026-12-24", "2027-01-23"), [(30, "ngày")]);
        assert_eq!(read("2026-01-31", "2026-02-28"), [(1, "tháng")]);
        assert_eq!(read("2025-01-31", "2027-02-10"), [(2, "năm")]);
    }

    #[test]
    fn a_look_from_a_newer_app_does_not_lose_the_day() {
        let c: Count = serde_json::from_value(json!({"day": "2024-07-24", "up": true, "look": "kieu-chua-co", "again": 7})).unwrap();
        assert_eq!(c, since("2024-07-24", CountUnits::Days));
        let whole = Count { look: CountLook::Frame, units: CountUnits::Weeks, ahead: Some(3), ..yearly("2024-02-29") };
        assert_eq!(serde_json::from_value::<Count>(serde_json::to_value(&whole).unwrap()).unwrap(), whole);
    }

    #[test]
    fn presets_come_with_their_next_day() {
        let days: Vec<_> = presets(now()).into_iter().map(|p| p.count.day.to_string()).collect();
        assert_eq!(days, ["2027-02-06", "2027-01-01", "2027-02-14", "2027-03-08", "2027-09-15", "2026-12-25"]);
        let eve = presets(d("2026-12-25"));
        assert_eq!(eve[5].count.read(d("2026-12-25")).line, "Hôm nay");
        let draft = eve[0].draft();
        assert_eq!((draft.title.as_str(), draft.form, draft.hue), ("Tết Nguyên đán", Form::Count, Some(Hue::Coral)));
    }

    #[test]
    fn turning_a_draft_into_a_countdown_and_back_loses_nothing() {
        let task = Draft { title: "Đám cưới Linh".into(), plan: Some(Plan::on(d("2027-01-10"))), time: Some(600), priority: Priority::High, ..Draft::default() };
        let mut x = task.clone();
        x.turn(Form::Count, now());
        assert_eq!(x.reading(now()).unwrap().line, "Còn tới 10/1/2027");
        x.count.as_mut().unwrap().look = CountLook::Dots;
        x.turn(Form::Todo, now());
        assert_eq!(x.reading(now()), None);
        assert_eq!(Draft { count: None, ..x.clone() }, task);
        // Lần sau quay lại thì cách vẽ đã chọn còn nguyên.
        x.turn(Form::Count, now());
        assert_eq!(x.count.unwrap().look, CountLook::Dots);
    }

    #[test]
    fn a_reminder_hour_does_not_give_an_undated_task_a_day() {
        let mut x = Draft::default();
        x.turn(Form::Count, now());
        assert_eq!(x.count.as_ref().unwrap().day, now());
        x.time = Some(420);
        x.turn(Form::Todo, now());
        assert_eq!(x.time, None);
    }

    #[test]
    fn a_preset_never_overwrites_a_typed_title() {
        let all = presets(now());
        let mut x = Draft { count: Some(Count { units: CountUnits::Weeks, ahead: Some(1), ..Count::on(now()) }.into()), ..Draft::default() };
        all[0].fill(&mut x, now());
        assert_eq!((x.title.as_str(), x.hue), ("Tết Nguyên đán", Some(Hue::Coral)));
        assert_eq!(x.count, Some(Count { units: CountUnits::Weeks, ahead: Some(1), ..all[0].count.clone() }.into()));
        // Tên của dịp trước là do app điền, nên đổi theo dịp mới.
        all[2].fill(&mut x, now());
        assert_eq!(x.title, "Valentine");
        x.title = "Về quê".into();
        all[0].fill(&mut x, now());
        assert_eq!((x.title.as_str(), x.count.unwrap().day), ("Về quê", d("2027-02-06")));
    }

    #[test]
    fn a_day_picked_on_the_calendar_goes_to_what_is_being_written() {
        let mut x = Draft::default();
        x.aim(d("2027-01-10"));
        assert_eq!((x.plan, x.is_ready()), (Some(Plan::on(d("2027-01-10"))), false));
        x.turn(Form::Count, now());
        x.aim(d("2027-02-01"));
        assert_eq!((x.plan, x.count.as_ref().unwrap().day), (Some(Plan::on(d("2027-01-10"))), d("2027-02-01")));
        assert!(x.is_ready());
    }
}
