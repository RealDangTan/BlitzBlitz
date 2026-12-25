//! Hiểu ngày, giờ, độ gấp và thời gian làm ngay tại máy, không cần AI.
//!
//! Chỉ bóc ra khi chắc. Để sót "mai" trong tên việc thì người dùng tự chọn ngày, còn hiểu nhầm "gọi Mai" thành
//! ngày mai thì mất luôn một phần tên việc. Vì vậy mỗi mẫu đều có danh sách những từ đứng cạnh làm nó đổi nghĩa.

use crate::words::{Words, says_deadline};
use blitz_core::act::Draft;
use blitz_core::time::{add_days, days_between, week_start, weekday};
use blitz_core::{Clock, Data, Day, Effort, Minute, Plan, Priority};
use chrono::Datelike;

/// Đứng trước một ngày thì ngày đó không phải ngày định làm: "của hôm nay", "trước thứ sáu", "quà 8/3".
const NOT_PLANNED: &str = "trước sau hết từ đến tới của cho kể hoạch lịch tiết mỗi hàng hằng các những mọi đầu cuối \
    giữa là quà lễ dịp tết báo số ngõ ngách hẻm kiệt lô hôm";
/// Đứng trước "thứ hai" thì đó có thể là số thứ tự: "sách thứ hai", "lần thứ ba".
const COUNTED: &str = "sách quyển cuốn lần người chương vòng tập bài phần con đứa thằng ngày tuần tháng năm đợt lượt \
    bản mục câu hạng giải tầng trang bên nước bước đoạn chiếc cái buổi ca kỳ quý khóa khoá lớp phiên việc án sở ty \
    nhà xe bằng loại cách điểm ý đời vợ chồng giới hàng cột dòng";
/// Đứng trước "mai" thì "mai" có thể là tên người, tên hoa hoặc một nửa của từ khác.
const NAMES_MAI: &str = "gọi cho với của chị em anh cô bạn bé gặp hỏi nhờ đón nhắn tặng nhà bà ông bác dì thím mợ sếp \
    và cùng đưa trả mời hoa cây cành chậu gốc vườn tên lớp thăm rủ kèm dạy giúp nhắc báo bảo kể chúc thằng con đứa \
    ban làm mỉa một nay sớm khuyến thương mềm";
/// Đứng sau "mai" thì cũng vậy: "mai mối", "mai vàng", "mai nhờ".
const AFTER_MAI: &str = "mối táng một mốt kia này sau vàng tứ rùa mai dao là có sẽ không thì và với ơi nhờ nói bảo kêu \
    rủ mượn nợ trả cưới";
/// Đứng trước một giờ không có buổi thì đó là khoảng thời gian: "trong 3 giờ".
const HOW_LONG: &str = "trong suốt mất hết cách mỗi hơn gần cả đủ hàng tốn cần thêm dài qua được";
/// Đứng trước "gấp" thì "gấp" là gập lại hoặc nhân lên: "ghế gấp", "tăng gấp".
const FOLDS: &str = "ghế giường bàn xe đạp dao cửa màn kệ tủ thang nôi ô dù nếp bản kính thoại giấy tăng giảm lớn \
    nhiều chưa đừng chẳng không quá";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Part {
    Morning,
    Noon,
    Afternoon,
    Evening,
    Night,
}

#[derive(Clone, Copy, Debug)]
struct Hour {
    h: u16,
    m: Option<u16>,
    /// Viết kiểu đồng hồ 24 giờ, như "06:30".
    exact: bool,
    part: Option<Part>,
}

#[derive(Clone, Copy, Debug)]
enum What {
    Day(Plan, Option<Part>),
    Deadline(Day),
    Time(Hour, Option<Hour>),
    /// `true` là chỉ nhận khi đứng riêng một mình, tách khỏi phần tên việc ở cả hai phía.
    Level(Priority, bool),
    Effort(Effort),
    /// Có ngày giờ ở đây nhưng không phải lúc định làm, hoặc không rõ: "trước thứ sáu", "mỗi sáng thứ hai".
    Doubt,
}

#[derive(Clone, Copy, Debug)]
struct Found {
    at: usize,
    end: usize,
    what: What,
    /// Chưa chắc thì chỉ nhận khi đứng sát một ngày hoặc giờ khác, hoặc ngay trước "gấp", "mất một tiếng".
    sure: bool,
}

impl Found {
    fn is_when(&self) -> bool {
        matches!(self.what, What::Day(..) | What::Time(..))
    }
}

struct Reader<'a> {
    w: &'a Words,
    today: Day,
    /// Phần câu cần đọc, đã bỏ "nhắc mình" ở đầu và "nhé" ở cuối.
    base: usize,
    last: usize,
}

pub fn quick(text: &str, data: &Data, clock: &Clock) -> Draft {
    let text = text.trim();
    let (line, note) = text.split_once('\n').unwrap_or((text, ""));
    let whole = Draft { title: line.trim().to_owned(), note: note.trim().to_owned(), ..Draft::default() };

    let words = Words::of(line);
    let base = words
        .first_of(0, &["nhắc mình", "nhắc tôi", "nhắc tớ", "thêm công việc", "thêm việc", "thêm task", "tạo việc", "tạo task"])
        .unwrap_or(0);
    let mut last = words.len();
    while last > base && !words.plain && words.one_of(last - 1, "nhé nha nhá ạ") {
        last -= 1;
    }
    let read = Reader { w: &words, today: clock.today(), base, last };
    let found = read.all();

    let mut draft = Draft { note: whole.note.clone(), ..Draft::default() };
    let mut part = None;
    let mut time = None;
    for f in &found {
        match f.what {
            What::Day(plan, p) => {
                draft.plan = Some(plan);
                part = part.or(p);
            }
            What::Deadline(day) => draft.deadline = Some(day),
            What::Time(a, b) => time = Some((a, b)),
            What::Level(p, _) => draft.priority = p,
            What::Effort(e) => draft.effort = Some(e),
            What::Doubt => {}
        }
    }
    if let Some((a, b)) = time {
        let shared = part.or(a.part).or(b.and_then(|b| b.part));
        draft.time = minute(a, a.part.or(shared));
        draft.until = b.and_then(|b| minute(b, b.part.or(shared)));
    } else if let Some(p) = part {
        let prefs = data.prefs();
        let usual = match p {
            Part::Morning => prefs.morning as Minute * 60,
            Part::Noon => 12 * 60,
            Part::Afternoon => 15 * 60,
            Part::Evening => prefs.evening as Minute * 60,
            Part::Night => 21 * 60,
        };
        // "Sáng nay" nói lúc chiều: biết là hôm nay, nhưng giờ thì đã qua.
        let gone = draft.plan.is_some_and(|p| p.start == clock.today()) && usual <= clock.minute();
        draft.time = (!gone).then_some(usual);
    }

    draft.title = read.rest(&found);
    if draft.title.chars().any(char::is_alphanumeric) { draft } else { whole }
}

impl Reader<'_> {
    fn all(&self) -> Vec<Found> {
        let mut all: Vec<Found> = Vec::new();
        let mut i = self.base;
        while i < self.last {
            let hit = [Self::deadline, Self::span, Self::day, Self::time, Self::effort, Self::level]
                .iter()
                .find_map(|f| f(self, i))
                .filter(|f| f.end <= self.last);
            i = hit.map_or(i + 1, |f| f.end);
            all.extend(hit);
        }
        let near: Vec<bool> = all
            .iter()
            .map(|f| f.sure || all.iter().any(|g| f.is_when() && (g.is_when() && g.end == f.at || f.end == g.at)))
            .collect();
        for (f, near) in all.iter_mut().zip(near) {
            if !near {
                f.what = What::Doubt;
            }
        }
        self.drop_doubtful_whens(&mut all);
        self.keep_edges(&mut all);
        all
    }

    /// Bỏ hết ngày giờ khi không biết chắc cái nào là lúc định làm.
    fn drop_doubtful_whens(&self, all: &mut Vec<Found>) {
        let days: Vec<usize> = all.iter().filter(|f| matches!(f.what, What::Day(..))).map(|f| f.at).collect();
        if days.len() > 1 {
            // "Mai mua vé đi Đà Nẵng 28/12": ngày mở đầu câu là lúc làm, ngày còn lại thuộc về tên việc.
            let first = days[0];
            all.retain(|f| !matches!(f.what, What::Day(..)) || f.at == first && first == self.base);
        }
        let part = all.iter().find_map(|f| if let What::Day(_, p) = f.what { p } else { None });
        let times: Vec<(Hour, Option<Hour>)> =
            all.iter().filter_map(|f| if let What::Time(a, b) = f.what { Some((a, b)) } else { None }).collect();
        let deadlines: Vec<&Found> = all.iter().filter(|f| matches!(f.what, What::Deadline(_))).collect();

        // "Bàn kế hoạch ngày mai lúc 3h": không rõ ngày thì cũng không chắc 3h là của hôm nay.
        let doubt = all.iter().any(|f| matches!(f.what, What::Doubt));
        let clear_day = all.iter().any(|f| matches!(f.what, What::Day(..))) || days.is_empty() && !(doubt && !times.is_empty());
        let clear_time = match times[..] {
            [] => true,
            [(a, b)] => {
                let shared = part.or(a.part).or(b.and_then(|b| b.part));
                let start = minute(a, a.part.or(shared));
                let agrees = part.is_none() || a.part.is_none() || a.part == part;
                start.is_some() && agrees && b.is_none_or(|b| minute(b, b.part.or(shared)) > start)
            }
            _ => false,
        };
        let clear_deadline = match deadlines[..] {
            [] => !says_deadline(self.w),
            // "hạn thứ sáu 17h": Deadline không có giờ, nên để nguyên cả câu
            [d] => !all.iter().any(|f| matches!(f.what, What::Time(..)) && (f.at == d.end || f.end == d.at)),
            _ => false,
        };
        if !(clear_day && clear_time && clear_deadline) {
            all.retain(|f| matches!(f.what, What::Level(..) | What::Effort(_)));
        }
        all.retain(|f| !matches!(f.what, What::Doubt));
    }

    /// Độ gấp và thời gian làm chỉ chắc khi đứng ở rìa: "nộp báo cáo gấp" chứ không phải "gấp quần áo".
    fn keep_edges(&self, all: &mut Vec<Found>) {
        let mut kept: Vec<Found> = Vec::new();
        for (n, f) in all.iter().enumerate().rev() {
            let after = f.end == self.last || self.w.broken(f.end) || kept.last().is_some_and(|g| g.at == f.end);
            let before = f.at == self.base || self.w.broken(f.at) || n > 0 && all[n - 1].end == f.at;
            let ok = match f.what {
                What::Level(_, alone) => after && (before || !alone),
                What::Effort(_) => after,
                _ => true,
            };
            if ok {
                kept.push(*f);
            }
        }
        kept.reverse();
        let level = |f: &Found| matches!(f.what, What::Level(..));
        let effort = |f: &Found| matches!(f.what, What::Effort(_));
        for same in [&level as &dyn Fn(&Found) -> bool, &effort] {
            if kept.iter().filter(|f| same(f)).count() > 1 {
                kept.retain(|f| !same(f));
            }
        }
        *all = kept;
    }

    /// Phần chữ còn lại là tên việc.
    fn rest(&self, found: &[Found]) -> String {
        let mut out: Vec<String> = Vec::new();
        for (i, word) in self.w.list.iter().enumerate().take(self.last).skip(self.base) {
            let raw = &word.raw;
            match found.iter().find(|f| f.at <= i && i < f.end) {
                None => out.push(raw.clone()),
                // giữ dấu phẩy ngăn hai vế khi ngày đứng ở cuối vế trước
                Some(f) if i + 1 == f.end => {
                    if let (Some(prev), Some(mark)) = (out.last_mut(), raw.chars().last().filter(|c| ",;.:".contains(*c)))
                        && prev.ends_with(char::is_alphanumeric)
                    {
                        prev.push(mark);
                    }
                }
                Some(_) => {}
            }
        }
        let trim: &[char] = &[' ', ',', ';', ':', '-', '–'];
        let mut title = out.join(" ").trim_start_matches(trim).trim_end_matches(trim).to_owned();
        if found.iter().any(|f| f.end == self.last) && self.last > self.base {
            title = title.trim_end_matches('.').to_owned();
        }
        let cut = title.chars().next().filter(|c| c.is_lowercase() && self.w.list.first().is_some_and(|w| w.capital));
        match cut {
            Some(c) => c.to_uppercase().chain(title.chars().skip(1)).collect(),
            None => title,
        }
    }

    fn found(&self, at: usize, end: usize, what: What, sure: bool) -> Option<Found> {
        Some(Found { at, end, what, sure })
    }

    fn before(&self, i: usize, words: &str) -> bool {
        i > self.base && !self.w.broken(i) && self.w.one_of(i - 1, words)
    }

    // ---- Ngày

    fn deadline(&self, i: usize) -> Option<Found> {
        const DUE: [&str; 17] = [
            "hạn cuối cùng",
            "hạn cuối là",
            "hạn cuối",
            "hạn chót là",
            "hạn chót",
            "hạn nộp là",
            "hạn nộp",
            "hạn là",
            "hạn",
            "deadline là",
            "deadline",
            "chậm nhất là",
            "chậm nhất",
            "muộn nhất là",
            "muộn nhất",
            "trễ nhất là",
            "trễ nhất",
        ];
        if let Some(n) = self.w.first_of(i, &["phải nộp", "phải xong"]) {
            let (len, day, _) = self.date(i + n, true)?;
            return self.found(i + n, i + n + len, What::Deadline(day), true);
        }
        if self.before(i, "gia vô giới ngắn dài trung thời kỳ đáo hết đến tới quá") {
            return None;
        }
        let mut k = i + self.w.first_of(i, &DUE)?;
        k += self.w.phrase(k, "vào").unwrap_or(0);
        let (len, day, _) = self.date(k, true)?;
        self.found(i, k + len, What::Deadline(day), true)
    }

    /// "từ 24 đến 27/12", "24-27/12", "24/12 - 27/12".
    fn span(&self, i: usize) -> Option<Found> {
        let from = self.w.is(i, "từ") as usize;
        if from == 0 && self.before(i, NOT_PLANNED) {
            return None;
        }
        let k = i + from + self.w.phrase(i + from, "ngày").unwrap_or(0);
        let (start, end, stop) = if let Some((a, b)) = self.w.low(k).split_once(['-', '–']) {
            (a.to_owned(), self.numeric(b, true)?, k + 1)
        } else {
            let sep = k + 1;
            let dash = matches!(self.w.list.get(sep)?.raw.as_str(), "-" | "–");
            let whole = from == 1 || self.w.low(k).contains('/');
            if !(dash || whole && self.w.one_of(sep, "đến tới")) {
                return None;
            }
            let day = sep + 1 + self.w.phrase(sep + 1, "ngày").unwrap_or(0);
            (self.w.low(k).to_owned(), self.numeric(self.w.low(day), true)?, day + 1)
        };
        let start = match start.split_once('/') {
            Some(_) => self.numeric(&start, true)?,
            None => Day::from_ymd_opt(end.year(), end.month(), start.parse().ok()?)?,
        };
        let days = days_between(start, end);
        let ok = start >= self.today && (1..=60).contains(&days);
        if !ok {
            return None;
        }
        self.found(i, stop, What::Day(Plan::span(start, end), None), true)
    }

    fn day(&self, i: usize) -> Option<Found> {
        let w = self.w;
        // không dấu thì "ngay" là "ngày"
        let lead: &[&str] = if w.plain { &["vào", "trong"] } else { &["vào", "ngay trong", "ngay", "trong"] };
        let mut k = i + w.first_of(i, lead).or(w.phrase(i, "ngày thứ").map(|_| 1)).unwrap_or(0);
        let part = self.part(k);
        k += part.map_or(0, |(n, _)| n);
        let part = part.map(|(_, p)| p);
        // "thứ sáu 28/12" mà 28/12 là thứ Hai thì không biết bên nào đúng
        if let Some((n, day, _)) = self.named_weekday(k)
            && let Some((len, date)) = self.calendar(k + n, true)
            && weekday(date) != day
        {
            return self.found(i, k + n + len, What::Doubt, true);
        }
        let (len, day, sure) = self.date(k, part.is_some() || w.is(i, "vào"))?;
        let end = k + len;
        // "Phim Tối Nay Ăn Gì": viết hoa cả cụm giữa câu là tên riêng. Thứ trong tuần thì hay được viết hoa.
        let name = i > self.base && (i..end).all(|n| w.list[n].capital) && end > i + 1 && self.named_weekday(k).is_none();
        let other = self.before(i, NOT_PLANNED) || !w.broken(end) && w.one_of(end, "hàng hằng mỗi trở của đến tới");
        self.found(i, end, if name || other { What::Doubt } else { What::Day(Plan::on(day), part) }, sure)
    }

    /// Một ngày bắt đầu ở `k`: dài mấy từ, ngày nào, có chắc không. `led` là có từ dẫn như "sáng" hay "vào"
    /// đứng trước, nên không thể là phân số hay số thứ tự.
    fn date(&self, k: usize, led: bool) -> Option<(usize, Day, bool)> {
        let w = self.w;
        let after_part = k > 0 && !w.broken(k) && w.one_of(k - 1, "sáng trưa chiều tối đêm khuya");
        if let Some(n) = w.first_of(k, &["hôm nay", "bữa nay"]) {
            return Some((n, self.today, true));
        }
        if after_part && w.is(k, "nay") {
            return Some((1, self.today, true));
        }
        if let Some(n) = w.phrase(k, "ngày mai") {
            return (!w.list[k + 1].capital || w.list[k].capital).then(|| (n, add_days(self.today, 1), true));
        }
        if let Some(n) = w.first_of(k, &["ngày kia", "ngày mốt"]) {
            return Some((n, add_days(self.today, 2), true));
        }
        if w.is(k, "mai") {
            return self.mai(k, after_part).map(|sure| (1, add_days(self.today, 1), sure));
        }
        if let Some((n, count)) = w.number(k)
            && let Some(unit) = w.first_of(k + n, &["ngày nữa", "tuần nữa"])
        {
            let days = if w.is(k + n, "tuần") { 7 * count } else { count };
            return Some((n + unit, add_days(self.today, days as i64), true));
        }
        self.weekday(k, led).or_else(|| self.calendar(k, led).map(|(n, day)| (n, day, true)))
    }

    /// "mai" là ngày mai chứ không phải tên người, và có chắc không.
    fn mai(&self, k: usize, after_part: bool) -> Option<bool> {
        let w = self.w;
        let next_is_name = !w.broken(k + 1) && w.list.get(k + 1).is_some_and(|n| n.capital);
        if w.list[k].capital && (k != self.base || next_is_name || w.is(k + 1, "sinh")) {
            return None;
        }
        if after_part {
            return Some(true);
        }
        let hidden = self.before(k, NAMES_MAI) || !w.broken(k + 1) && w.one_of(k + 1, AFTER_MAI);
        // gõ không dấu thì còn "mái nhà", "mài", "mua mãi"
        let plain_trap = w.plain && (self.before(k, "mua cu so") || w.one_of(k + 1, "nha"));
        if hidden || plain_trap {
            return None;
        }
        Some(k == self.base || w.broken(k) || k + 1 == self.last || w.broken(k + 1))
    }

    /// Tên một thứ trong tuần: dài mấy từ, thứ mấy (0 là thứ Hai), và có phải cách viết không lẫn với số thứ tự.
    fn named_weekday(&self, k: usize) -> Option<(usize, u8, bool)> {
        const NAMES: [&str; 6] = ["hai", "ba", "tư", "năm", "sáu", "bảy"];
        let w = self.w;
        if w.is(k, "thứ") && !w.broken(k + 1) {
            let named = NAMES.iter().position(|name| w.is(k + 1, name));
            let digit = w.low(k + 1).parse::<usize>().ok().filter(|d| (2..=7).contains(d) && w.low(k + 1).len() == 1);
            Some((2, named.or(digit.map(|d| d - 2))? as u8, false))
        } else if let Some(n) = w.phrase(k, "chủ nhật") {
            Some((n, 6, true))
        } else if let Some(d) = w.low(k).strip_prefix('t').and_then(|d| d.parse::<u8>().ok()).filter(|d| (2..=7).contains(d)) {
            Some((1, d - 2, true))
        } else if w.low(k) == "cn" && w.list[k].capital {
            Some((1, 6, true))
        } else {
            None
        }
    }

    fn weekday(&self, k: usize, led: bool) -> Option<(usize, Day, bool)> {
        let w = self.w;
        let (mut n, day, short) = self.named_weekday(k)?;
        let counts = if short { "phòng ga tòa toà block tầng lầu nhà cổng tuyến sân cư" } else { "bên lần quyển cuốn chương hạng giải đợt lượt đứa" };
        if self.before(k, counts) {
            return None;
        }
        // "thu hai trieu" gõ không dấu là "thu hai triệu"
        if w.plain && w.one_of(k + n, "trăm nghìn ngàn triệu tỷ chục") {
            return None;
        }
        if let Some((len, date)) = self.calendar(k + n, true) {
            return (weekday(date) == day).then_some((n + len, date, true));
        }
        let this_week = add_days(week_start(self.today, false), day as i64);
        if let Some(len) = w.first_of(k + n, &["tuần sau", "tuần tới"]) {
            return Some((n + len, add_days(this_week, 7), true));
        }
        if let Some(len) = w.first_of(k + n, &["tuần này", "này"]) {
            n += len;
            return (this_week >= self.today).then_some((n, this_week, true));
        }
        let ahead = (day as i64 - weekday(self.today) as i64).rem_euclid(7);
        let next = add_days(self.today, if ahead == 0 { 7 } else { ahead });
        let edge = k == self.base || k + n == self.last || w.broken(k + n);
        let sure = led || short || !self.before(k, COUNTED) && (edge || !w.plain);
        Some((n, next, sure))
    }

    /// "28/12", "ngày 28/12/2026", "28 tháng 12", "ngày 28".
    fn calendar(&self, k: usize, led: bool) -> Option<(usize, Day)> {
        let w = self.w;
        let p = w.phrase(k, "ngày").unwrap_or(0);
        // "3 ngày 2 đêm"
        if p == 1 && k > 0 && w.low(k - 1).ends_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        if w.low(k + p).contains('/') {
            let day = self.numeric(w.low(k + p), led || p == 1).or_else(|| {
                let alone = k + p + 1 == self.last && w.low(k) != "24/7" && !self.before(k, "chương trang bài phần tỷ tỉ lệ điểm được");
                alone.then(|| self.numeric(w.low(k + p), true)).flatten()
            })?;
            return (!w.is(k + p + 1, "đường")).then_some((p + 1, day));
        }
        let d: u32 = w.low(k + p).parse().ok()?;
        if w.is(k + p + 1, "tháng") && !w.broken(k + p + 1) {
            let (len, m) = w.number(k + p + 2)?;
            let n = p + 2 + len;
            if w.is(k + n, "năm")
                && let Ok(y) = w.low(k + n + 1).parse()
            {
                return Some((n + 2, Day::from_ymd_opt(y, m, d).filter(|d| *d >= self.today)?));
            }
            // "thuê nhà 6 tháng 1 triệu"
            let clear = led || p == 1 || k + n == self.last || w.broken(k + n);
            return clear.then(|| self.next_time(d, m)).flatten().map(|day| (n, day));
        }
        // "uống thuốc ngày 2 lần"
        if p == 0 || !w.broken(k + 2) && w.one_of(k + 2, "lần viên bữa buổi tiếng giờ cữ ly cốc cái ca lượt gói") {
            return None;
        }
        let this = Day::from_ymd_opt(self.today.year(), self.today.month(), d).filter(|x| *x >= self.today);
        let next = blitz_core::time::add_months(self.today.with_day(1)?, 1);
        Some((2, this.or_else(|| next.with_day(d))?))
    }

    /// "28/12" hoặc "28/12/2026". Không có từ dẫn thì "1/2" và "24/7" dễ là phân số hay khẩu hiệu.
    fn numeric(&self, s: &str, led: bool) -> Option<Day> {
        let parts: Vec<&str> = s.split('/').collect();
        if parts.iter().any(|p| p.is_empty() || p.len() > 4 || !p.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        let n = |i: usize| parts[i].parse::<u32>().ok().filter(|_| parts[i].len() <= 2);
        match parts.len() {
            2 => {
                let (d, m) = (n(0)?, n(1)?);
                let fraction = d < m && m <= 10 && !parts[0].starts_with('0') && !parts[1].starts_with('0');
                if !led && (fraction || (d, m) == (24, 7)) {
                    return None;
                }
                self.next_time(d, m)
            }
            3 => {
                let y: i32 = parts[2].parse().ok()?;
                let y = if parts[2].len() == 2 { 2000 + y } else { y };
                // ngày đã qua thì là lời kể, như "ảnh chụp 28/12/2020"
                Day::from_ymd_opt(y, n(1)?, n(0)?).filter(|d| *d >= self.today)
            }
            _ => None,
        }
    }

    /// Lần tới của một ngày trong năm. Vừa qua chưa lâu thì không rõ là nói năm nay hay năm sau, nên bỏ.
    fn next_time(&self, d: u32, m: u32) -> Option<Day> {
        let this = Day::from_ymd_opt(self.today.year(), m, d);
        match this {
            Some(day) if day >= self.today => Some(day),
            Some(day) if days_between(day, self.today) <= 60 => None,
            _ => Day::from_ymd_opt(self.today.year() + 1, m, d),
        }
    }

    // ---- Giờ

    /// Buổi trong ngày, bỏ qua "tối ưu", "sáng tạo", "ăn tối".
    fn part(&self, i: usize) -> Option<(usize, Part)> {
        let w = self.w;
        let n = w.phrase(i, "buổi").unwrap_or(0);
        let k = i + n;
        let (part, not) = if w.is(k, "sáng") {
            (Part::Morning, "tạo tác kiến lập suốt chế")
        } else if w.is(k, "trưa") {
            (Part::Noon, "")
        } else if w.is(k, "chiều") {
            (Part::Afternoon, "chuộng dài cao rộng hướng")
        } else if w.is(k, "tối") {
            (Part::Evening, "ưu đa thiểu giản tân")
        } else if w.one_of(k, "đêm khuya") {
            (Part::Night, "nhạc hội")
        } else {
            return None;
        };
        let meal = self.before(i, "ăn bữa nấu cơm");
        // không dấu thì "sang" là "chuyển sang", "toi" là "tôi", nên phải có ngày đi liền sau
        let vague = w.plain
            && matches!(part, Part::Morning | Part::Evening)
            && !(k + 1 == self.last || w.broken(k + 1) || w.one_of(k + 1, "mai nay thứ ngày hôm chủ"));
        (!meal && !vague && !w.one_of(k + 1, not)).then_some((n + 1, part))
    }

    fn time(&self, i: usize) -> Option<Found> {
        let w = self.w;
        if self.before(i, HOW_LONG) {
            return None;
        }
        if let Some((n, a, b, sure)) = self.hours(i) {
            return self.found(i, i + n, What::Time(a, Some(b)), sure);
        }
        let lead = w.first_of(i, &["vào lúc", "lúc", "vào", "tầm", "từ"]);
        let k = i + lead.or_else(|| w.phrase(i, "khoảng")).unwrap_or(0);
        let (n, hour) = self.hour(k)?;
        let end = k + n;
        if !w.broken(end) && w.one_of(end, "đồng nữa liền liên trước sau kém rưỡi") {
            return None;
        }
        // "trước 5h chiều mai" là hạn chứ không phải lúc làm, và "chiều mai" ở đó cũng vậy
        if self.before(i, "trước sau đến tới kể") || !w.broken(end) && w.one_of(end, "đến tới trở") {
            let end = self.day(end).filter(|_| !w.broken(end)).map_or(end, |d| d.end);
            return self.found(i, end, What::Doubt, true);
        }
        // "20g men" là gam
        let late = hour.h >= 13 && !w.low(k).ends_with('g');
        self.found(i, end, What::Time(hour, None), lead.is_some() || hour.part.is_some() || hour.m.is_some() || late)
    }

    /// "từ 14h đến 16h", "14:00 - 15:30", "2-4h chiều": dài mấy từ, hai giờ, và có chắc không.
    fn hours(&self, i: usize) -> Option<(usize, Hour, Hour, bool)> {
        let w = self.w;
        let from = w.phrase(i, "từ").unwrap_or(0);
        let k = i + from;
        if let Some((a, b)) = w.low(k).split_once(['-', '–']) {
            let b = hour_token(b)?;
            let clear = hour_token(a);
            let a = clear.or_else(|| hour_token(&format!("{a}h")))?;
            let part = self.part(k + 1).filter(|_| !w.broken(k + 1));
            let sure = from == 1 || clear.is_some() || part.is_some();
            return Some((from + 1 + part.map_or(0, |p| p.0), a, Hour { part: part.map(|p| p.1), ..b }, sure));
        }
        let (n, a) = self.hour(k)?;
        let sep = k + n;
        if !matches!(w.list.get(sep)?.raw.as_str(), "-" | "–") && !w.one_of(sep, "đến tới") {
            return None;
        }
        let (m, b) = self.hour(sep + 1)?;
        Some((from + n + 1 + m, a, b, true))
    }

    /// "15h30", "3 giờ chiều", "ba giờ rưỡi", "7:15".
    fn hour(&self, k: usize) -> Option<(usize, Hour)> {
        let w = self.w;
        let token = hour_token(w.low(k));
        let (mut n, mut hour) = if let Some(hour) = token {
            (1, hour)
        } else {
            let (n, h) = w.number(k)?;
            if !w.one_of(k + n, "giờ h") || w.broken(k + n) {
                return None;
            }
            (n + 1, Hour { h: h as u16, m: None, exact: false, part: None })
        };
        if hour.m.is_none() && !w.broken(k + n) {
            if w.is(k + n, "rưỡi") {
                hour.m = Some(30);
                n += 1;
            } else if let Some((len, m)) = w.number(k + n) {
                // "9h 15 người" không phải là 9 giờ 15, nhưng "9 giờ 15" thì phải
                let word = w.phrase(k + n + len, "phút").unwrap_or(0);
                let two = len > 1 || w.low(k + n).len() == 2 && w.low(k + n).parse::<u8>().is_ok();
                if word == 1 || token.is_none() && two {
                    hour.m = Some(m as u16);
                    n += len + word;
                }
            }
        }
        if !w.broken(k + n)
            && let Some((len, part)) = self.part(k + n)
        {
            hour.part = Some(part);
            n += len;
        }
        (hour.h < 24 && hour.m.is_none_or(|m| m < 60)).then_some((n, hour))
    }

    // ---- Effort và Priority

    /// "mất một tiếng", "khoảng 15 phút". Không có từ dẫn thì có thể là "đến sớm 15 phút" nên bỏ qua.
    fn effort(&self, i: usize) -> Option<Found> {
        let w = self.w;
        let spend = w.first_of(i, &["mất khoảng", "mất tầm", "mất chừng", "mất", "tốn khoảng", "tốn tầm", "tốn chừng", "tốn"]);
        if self.before(i, "bị đã không làm") {
            return None;
        }
        let k = i + spend.or_else(|| w.first_of(i, &["khoảng", "chừng", "tầm"]))?;
        let (n, minutes) = if let Some(n) = w.first_of(k, &["nửa tiếng", "nửa giờ"]) {
            (n, 30)
        } else if let Some(n) = w.first_of(k, &["nửa ngày", "nửa buổi"]) {
            (n, 240)
        } else if let Some(n) = w.first_of(k, &["cả ngày", "nguyên ngày"]) {
            (n, 480)
        } else {
            let (n, count) = w.number(k)?;
            let unit = match () {
                _ if w.is(k + n, "phút") => 1,
                _ if w.is(k + n, "tiếng") => 60,
                _ if w.is(k + n, "giờ") && (spend.is_some() || w.is(k + n + 1, "đồng")) => 60,
                _ if w.is(k + n, "ngày") => 480,
                _ => return None,
            };
            let half = w.phrase(k + n + 1, "rưỡi").unwrap_or(0);
            (n + 1 + half, count * unit + if half == 1 { unit / 2 } else { 0 })
        };
        // Effort chỉ có 4 mức. Rơi vào giữa hai mức, như "2 tiếng", thì để nguyên chữ cho người dùng tự chọn.
        let effort = match minutes {
            5..=20 => Effort::Quarter,
            30..=90 => Effort::Hour,
            180..=300 => Effort::HalfDay,
            420..=600 => Effort::FullDay,
            _ => return None,
        };
        let end = k + n + w.phrase(k + n, "đồng hồ").unwrap_or(0);
        self.found(i, end, What::Effort(effort), true)
    }

    fn level(&self, i: usize) -> Option<Found> {
        let w = self.w;
        const HIGH: [&str; 9] = [
            "cực kỳ quan trọng",
            "rất quan trọng",
            "quan trọng nhất",
            "ưu tiên cao",
            "ưu tiên hàng đầu",
            "rất gấp",
            "việc gấp",
            "gấp lắm",
            "gấp nhất",
        ];
        const LOW: [&str; 4] = ["không quan trọng", "không quá quan trọng", "ít quan trọng", "ưu tiên thấp"];
        let hit = |n: usize, p, alone| self.found(i, i + n, What::Level(p, alone), true);
        if let Some(n) = w.first_of(i, &LOW) {
            return hit(n, Priority::Low, false);
        }
        if let Some(n) = w.first_of(i, &HIGH) {
            return hit(n, Priority::High, false);
        }
        if let Some(n) = w.first_of(i, &["quan trọng", "khẩn cấp"]) {
            return hit(n, Priority::High, true);
        }
        // không dấu thì "gap" còn là "gặp"
        if w.plain {
            return None;
        }
        if let Some(n) = w.first_of(i, &["không cần gấp", "không gấp lắm", "không gấp", "không vội"]) {
            return hit(n, Priority::Low, false);
        }
        let n = w.first_of(i, &["cần gấp", "gấp"])?;
        if self.before(i, FOLDS) { None } else { hit(n, Priority::High, false) }
    }
}

/// "15h", "15h30", "15:30", "9g". Dấu hai chấm thì phải có phút.
fn hour_token(s: &str) -> Option<Hour> {
    let at = s.find(['h', 'g', ':'])?;
    let (h, m) = (&s[..at], &s[at + 1..]);
    let digits = |x: &str| x.bytes().all(|b| b.is_ascii_digit());
    let bare = m.is_empty() && !s.ends_with(':');
    if h.is_empty() || h.len() > 2 || !digits(h) || !(bare || m.len() == 2 && digits(m)) {
        return None;
    }
    let (h, m): (u16, Option<u16>) = (h.parse().ok()?, if bare { None } else { Some(m.parse().ok()?) });
    (h < 24 && m.is_none_or(|m| m < 60)).then_some(Hour { h, m, exact: s.starts_with('0'), part: None })
}

/// Giờ trên đồng hồ. Trống khi giờ và buổi không khớp nhau, như "9 giờ chiều".
fn minute(hour: Hour, part: Option<Part>) -> Option<Minute> {
    let h = hour.h;
    let h = match part {
        // "3h" không nói buổi nào thì gần như luôn là 3 giờ chiều
        None if (1..=5).contains(&h) && !hour.exact => h + 12,
        None if h > 0 => h,
        Some(Part::Morning) if h < 12 => h,
        Some(Part::Noon) if (10..=13).contains(&h) => h,
        Some(Part::Noon) if h == 1 || h == 2 => h + 12,
        Some(Part::Afternoon) if (1..=6).contains(&h) => h + 12,
        Some(Part::Afternoon) if (12..=18).contains(&h) => h,
        Some(Part::Evening) if (5..=11).contains(&h) => h + 12,
        Some(Part::Evening) if h >= 17 => h,
        Some(Part::Night) if (8..=11).contains(&h) => h + 12,
        Some(Part::Night) if h >= 20 => h,
        _ => return None,
    };
    Some(h * 60 + hour.m.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::fmt;

    /// Thứ Năm 24/12/2026, 10 giờ sáng ở Việt Nam.
    fn clock() -> Clock {
        let c = Clock::new(0, 420);
        Clock::new(c.at("2026-12-24".parse().unwrap(), 600), 420)
    }

    /// Mọi thứ đọc được từ một câu, viết gọn để so sánh: `tên | 25/12 | 15:00 | hạn 30/12 | High | 1 tiếng`.
    fn read(text: &str) -> String {
        let c = clock();
        let d = quick(text, &Data::default(), &c);
        let today = c.today();
        let span = |p: Plan| if p.start == p.end { fmt::date(p.start, today) } else { fmt::plan(p, today) };
        let hours = d.time.map(|t| d.until.map_or(fmt::hhmm(t), |u| format!("{}-{}", fmt::hhmm(t), fmt::hhmm(u))));
        [
            Some(d.title),
            d.plan.map(span),
            hours,
            d.deadline.map(|x| format!("hạn {}", fmt::date(x, today))),
            (d.priority != Priority::None).then(|| d.priority.label().into()),
            d.effort.map(|e| e.label().into()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" | ")
    }

    fn all(cases: &[(&str, &str)]) {
        let wrong: Vec<String> = cases
            .iter()
            .filter(|(text, want)| read(text) != *want)
            .map(|(text, want)| format!("\n  {text}\n    ra:   {}\n    muốn: {want}", read(text)))
            .collect();
        assert!(wrong.is_empty(), "{}", wrong.concat());
    }

    /// Những câu phải giữ nguyên làm tên việc.
    fn untouched(cases: &[&str]) {
        all(&cases.iter().map(|c| (*c, *c)).collect::<Vec<_>>());
    }

    #[test]
    fn days_are_read_from_everyday_speech() {
        all(&[
            ("nộp báo cáo mai", "nộp báo cáo | 25/12"),
            ("ngày mai gọi khách", "gọi khách | 25/12"),
            ("Mai họp nhóm", "Họp nhóm | 25/12"),
            ("hôm nay dọn nhà", "dọn nhà | 24/12"),
            ("ngày kia đi khám răng", "đi khám răng | 26/12"),
            ("3 ngày nữa trả sách", "trả sách | 27/12"),
            ("Họp nhóm thứ sáu", "Họp nhóm | 25/12"),
            ("thứ hai nộp bài", "nộp bài | 28/12"),
            ("thứ 7 đi siêu thị", "đi siêu thị | 26/12"),
            ("chủ nhật về quê", "về quê | 27/12"),
            ("T6 họp nhóm", "Họp nhóm | 25/12"),
            ("họp nhóm thứ sáu tuần sau", "họp nhóm | 1/1/2027"),
            ("họp thứ năm", "họp | 31/12"),
            ("đi Đà Lạt 28/12", "đi Đà Lạt | 28/12"),
            ("đi Đà Lạt ngày 28 tháng 12", "đi Đà Lạt | 28/12"),
            ("đóng tiền nhà ngày 5", "đóng tiền nhà | 5/1/2027"),
            ("họp phụ huynh 3/1", "họp phụ huynh | 3/1/2027"),
            ("thứ hai 28/12 họp", "họp | 28/12"),
            ("đi Đà Lạt từ 24 đến 27/12", "đi Đà Lạt | 24 – 27/12"),
            ("đi Đà Lạt 28-30/12", "đi Đà Lạt | 28 – 30/12"),
            ("xin nghỉ 28/12 đến 30/12", "xin nghỉ | 28 – 30/12"),
            ("sửa báo cáo của hôm nay vào sáng mai", "sửa báo cáo của hôm nay | 25/12 | 09:00"),
            ("mai mua vé tàu tết 28/12", "mua vé tàu tết 28/12 | 25/12"),
        ]);
    }

    #[test]
    fn hours_are_read_with_their_part_of_the_day() {
        all(&[
            ("gọi khách 3 giờ chiều mai", "gọi khách | 25/12 | 15:00"),
            ("gọi khách mai 3h", "gọi khách | 25/12 | 15:00"),
            ("Họp lúc 15:30", "Họp | 15:30"),
            ("họp 15h", "họp | 15:00"),
            ("họp ba giờ rưỡi chiều thứ sáu", "họp | 25/12 | 15:30"),
            ("chiều mai lúc 3 giờ họp", "họp | 25/12 | 15:00"),
            ("7 giờ tối nay xem phim", "xem phim | 24/12 | 19:00"),
            ("tối nay gọi mẹ", "gọi mẹ | 24/12 | 20:00"),
            ("sáng mai chạy bộ", "chạy bộ | 25/12 | 09:00"),
            ("chạy bộ 6 giờ sáng mai", "chạy bộ | 25/12 | 06:00"),
            ("chạy bộ 06:15 mai", "chạy bộ | 25/12 | 06:15"),
            ("họp 9 giờ 15 thứ hai", "họp | 28/12 | 09:15"),
            ("họp từ 14h đến 16h mai", "họp | 25/12 | 14:00-16:00"),
            ("họp 14h-15h30 thứ hai", "họp | 28/12 | 14:00-15:30"),
            ("họp 14:00 - 15:00 mai", "họp | 25/12 | 14:00-15:00"),
            ("họp 2-4h chiều mai", "họp | 25/12 | 14:00-16:00"),
            ("trực từ 3h chiều mai", "trực | 25/12 | 15:00"),
            ("họp ngày thứ sáu lúc 3h", "họp | 25/12 | 15:00"),
            ("gặp bên thứ ba lúc 3h chiều", "gặp bên thứ ba | 15:00"),
            // buổi sáng hôm nay đã qua lúc 9 giờ, nên chỉ biết ngày
            ("sáng nay gửi thư", "gửi thư | 24/12"),
            // "ăn tối" là tên việc, "mai" mới là ngày
            ("ăn tối mai", "ăn tối | 25/12"),
        ]);
    }

    #[test]
    fn urgency_effort_and_deadline_are_read() {
        all(&[
            ("nộp báo cáo gấp", "nộp báo cáo | High"),
            ("Gấp: nộp báo cáo", "Nộp báo cáo | High"),
            ("nộp báo cáo, quan trọng", "nộp báo cáo | High"),
            ("dọn tủ, không gấp", "dọn tủ | Low"),
            ("làm slide mất một tiếng", "làm slide | 1 tiếng"),
            ("làm slide mất khoảng nửa ngày", "làm slide | nửa ngày"),
            ("trả lời email tầm mười lăm phút", "trả lời email | 15 phút"),
            ("làm slide mai mất 1 tiếng, gấp", "làm slide | 25/12 | High | 1 tiếng"),
            ("nộp thuế hạn 30/12", "nộp thuế | hạn 30/12"),
            ("nộp thuế chậm nhất thứ hai", "nộp thuế | hạn 28/12"),
            ("nộp thuế hạn cuối 28/12", "nộp thuế | hạn 28/12"),
            ("gọi khách gấp ngay trong hôm nay", "gọi khách | 24/12 | High"),
            ("bài luận phải nộp thứ hai", "bài luận phải nộp | hạn 28/12"),
        ]);
    }

    #[test]
    fn spoken_wrapping_is_peeled_off() {
        all(&[
            ("Nhắc mình mai 3 giờ chiều gọi cho Linh nhé", "Gọi cho Linh | 25/12 | 15:00"),
            ("Thêm việc: mua sữa", "Mua sữa"),
        ]);
    }

    #[test]
    fn typing_without_accents_still_works() {
        all(&[
            ("goi khach 3 gio chieu mai", "goi khach | 25/12 | 15:00"),
            ("ngay mai nop bao cao", "nop bao cao | 25/12"),
            ("toi nay goi me", "goi me | 24/12 | 20:00"),
            ("hop nhom thu sau", "hop nhom | 25/12"),
            ("lam slide mat 1 tieng", "lam slide | 1 tiếng"),
        ]);
        untouched(&["dat lich gap", "check khuyen mai", "thu hai trieu tien nha", "gap khach hang"]);
    }

    #[test]
    fn a_name_or_a_flower_is_not_tomorrow() {
        untouched(&[
            "gọi Mai",
            "gọi cho mai",
            "ăn trưa với Mai",
            "Mai Anh sinh nhật",
            "Mai sinh nhật",
            "mua hoa mai",
            "tưới chậu mai vàng",
            "Mai nhờ gửi file",
            "nhắc mai nộp báo cáo",
            "hỏi ông bà mai mối",
        ]);
        all(&[("Gọi cho Mai lúc 3 giờ chiều mai", "Gọi cho Mai | 25/12 | 15:00")]);
    }

    #[test]
    fn counting_is_not_a_weekday() {
        untouched(&[
            "đọc sách thứ hai",
            "sửa chương thứ ba",
            "viết lại phần thứ tư",
            "gặp bên thứ ba",
            "đón khách ở ga T2",
        ]);
    }

    #[test]
    fn folding_and_doubling_are_not_urgent() {
        untouched(&["gấp quần áo", "mua ghế gấp", "tăng gấp đôi doanh số", "gặp khách hàng quan trọng của Nam"]);
        all(&[("gấp quần áo tối nay", "gấp quần áo | 24/12 | 20:00")]);
    }

    #[test]
    fn numbers_that_only_look_like_dates_and_hours_stay() {
        untouched(&[
            "mua 1/2 kg thịt",
            "hỗ trợ khách 24/7",
            "học 3 giờ",
            "đến sớm 15 phút",
            "mua 20g men",
            "ngủ 6-8h",
            "uống thuốc ngày 2 lần",
            "đặt tour 3 ngày 2 đêm",
            "tối ưu trang chủ",
            "sáng tạo logo mới",
            "thuê xe 6 tháng 1 triệu",
            "ghé số 12/5 đường Lê Lợi",
        ]);
    }

    #[test]
    fn unclear_sentences_are_left_whole() {
        untouched(&[
            // ngày của một thứ khác, không phải ngày định làm
            "nộp báo cáo trước thứ sáu",
            "nộp báo cáo trước 5h chiều mai",
            "tập gym mỗi sáng thứ hai",
            "nghỉ phép từ thứ hai đến thứ sáu",
            "xem phim Tối Nay Ăn Gì",
            "xem lại kế hoạch ngày mai",
            "bàn kế hoạch ngày mai lúc 3h",
            "nộp báo cáo trước ngày 28/12",
            "sửa báo cáo của hôm nay",
            "in ảnh 28/12/2020",
            "họp nhóm mỗi thứ hai",
            "đóng tiền nhà ngày 5 hàng tháng",
            // hai lời nói không khớp nhau
            "họp thứ sáu 28/12",
            "họp 9 giờ chiều mai",
            // hạn có cả giờ, mà Deadline chỉ có ngày
            "nộp bài hạn thứ hai 17h",
            // chỉ có ngày thì không còn tên việc
            "Ngày mai",
        ]);
        all(&[("mai mua vé đi Đà Nẵng 28/12", "mua vé đi Đà Nẵng 28/12 | 25/12")]);
    }

    #[test]
    fn lines_after_the_first_become_the_note() {
        let d = quick("mua sữa mai\nloại không đường", &Data::default(), &clock());
        assert_eq!((d.title.as_str(), d.note.as_str()), ("mua sữa", "loại không đường"));
    }

    #[test]
    fn tomorrow_after_midnight_is_still_the_next_day_of_the_app() {
        let c = Clock::new(0, 420);
        let two = Clock::new(c.at("2026-12-25".parse().unwrap(), 120), 420);
        let d = quick("mai gọi khách", &Data::default(), &two);
        assert_eq!(d.plan, Some(Plan::on("2026-12-25".parse().unwrap())));
    }
}
