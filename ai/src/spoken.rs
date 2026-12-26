//! Đọc một câu vừa nói ngay tại máy, xong trong tích tắc nên chip hiện kịp trong lúc người dùng còn đang nói.
//!
//! [`quick`] lo ngày giờ viết theo lối thường. Ở đây lo những thứ chỉ lời nói mới hay có: từ tiếng Anh chen vào, "30 phút
//! nữa", mức quan trọng nói thẳng ra, và tên thư mục, Section, tag. Cùng một nguyên tắc: chỉ bóc khỏi tên việc khi chắc.

use crate::quick::quick;
use crate::words::Words;
use blitz_core::act::Draft;
use blitz_core::fmt::fold;
use blitz_core::time::MINUTE_MS;
use blitz_core::{Clock, Data, Day, Id, Minute, Plan, Priority};

/// Từ tiếng Anh hay chen vào câu Việt, và từ Việt mà [`quick`] hiểu. Cụm dài đứng trước.
const ENGLISH: [(&str, &str); 27] = [
    ("the day after tomorrow", "ngày kia"),
    ("day after tomorrow", "ngày kia"),
    ("tomorrow morning", "sáng mai"),
    ("tomorrow afternoon", "chiều mai"),
    ("tomorrow evening", "tối mai"),
    ("tomorrow night", "tối mai"),
    ("tomorrow", "ngày mai"),
    ("this morning", "sáng nay"),
    ("this afternoon", "chiều nay"),
    ("this evening", "tối nay"),
    ("tonight", "tối nay"),
    ("today", "hôm nay"),
    ("due date is", "hạn"),
    ("due date", "hạn"),
    ("due on", "hạn"),
    ("due by", "hạn"),
    ("due", "hạn"),
    ("deadline is", "hạn"),
    ("not important", "không quan trọng"),
    ("very important", "rất quan trọng"),
    ("super important", "rất quan trọng"),
    ("important", "quan trọng"),
    ("not urgent", "không gấp"),
    ("very urgent", "rất gấp"),
    ("super urgent", "rất gấp"),
    ("urgent", "gấp"),
    ("asap", "gấp"),
];

const WEEKDAYS: [(&str, &str); 7] = [
    ("monday", "thứ hai"),
    ("tuesday", "thứ ba"),
    ("wednesday", "thứ tư"),
    ("thursday", "thứ năm"),
    ("friday", "thứ sáu"),
    ("saturday", "thứ bảy"),
    ("sunday", "chủ nhật"),
];

/// Lời nói rõ là đang chọn mức, nên bóc ra được dù đứng ở đâu trong câu. "Gấp" và "quan trọng" trơ trọi thì [`quick`] lo.
const LEVEL: [&str; 9] = [
    "mức độ quan trọng",
    "mức quan trọng",
    "độ quan trọng",
    "mức độ ưu tiên",
    "mức ưu tiên",
    "độ ưu tiên",
    "ưu tiên",
    "priority",
    "importance",
];
const HIGH: [&str; 6] = ["rất cao", "cao nhất", "cao", "highest", "high", "hàng đầu"];
const MEDIUM: [&str; 5] = ["trung bình", "vừa phải", "vừa", "medium", "normal"];
const LOW: [&str; 4] = ["thấp nhất", "thấp", "lowest", "low"];

const FOLDER: [&str; 5] = ["thư mục", "folder", "danh sách", "list", "mục"];
const SECTION: [&str; 3] = ["section", "mục", "cột"];
const TAG: [&str; 5] = ["gắn tag", "gắn nhãn", "hashtag", "tag", "nhãn"];

pub fn spoken(said: &str, data: &Data, clock: &Clock) -> Draft {
    let said = said.trim().trim_end_matches(['.', ',', ';', ':', ' ']);
    let mut line = Line(said.split_whitespace().map(str::to_owned).collect());
    line.drop_fillers();
    let level = line.take_level();
    let soon = line.take_soon(clock);
    let (folder, section) = line.take_place(data);
    let tags = line.take_tags(data);

    let mut read = line.read(data, clock);
    if let Some((day, minute)) = soon {
        (read.plan, read.time, read.until) = (Some(Plan::on(day)), Some(minute), None);
    }
    // Chỉ nói giờ thì là lần tới của giờ đó, để người dùng thấy ngày trên chip trước khi thêm.
    let plan = read.plan.or_else(|| read.time.map(|t| Plan::on(clock.next_day(t))));
    let mut title = read.title;
    if title.is_empty() {
        title = said.to_owned();
    }
    if said.starts_with(char::is_uppercase) {
        title = capital(&title);
    }
    Draft { title, folder, section, tags, plan, priority: level.unwrap_or(read.priority), ..read }
}

fn capital(s: &str) -> String {
    let mut all = s.chars();
    all.next().map_or_else(String::new, |c| c.to_uppercase().chain(all).collect())
}

/// Chỗ trong câu nhắc tới một cái tên.
struct Named {
    at: usize,
    end: usize,
    /// Tên thứ mấy trong danh sách đưa vào.
    which: usize,
    /// Có lời dẫn nói rõ là đang chọn nơi để, nên bóc được khỏi tên việc.
    sure: bool,
    size: usize,
}

/// Câu đang đọc, từng từ một. Bóc được gì thì từ đó rời khỏi đây; phần còn lại là tên việc.
struct Line(Vec<String>);

impl Line {
    fn words(&self) -> Words {
        Words::of(&self.0.join(" "))
    }

    /// Bỏ các từ từ `a` tới trước `b`. Dấu câu ở cuối phần bỏ đi chuyển sang từ đứng trước, để hai vế không dính vào nhau.
    fn cut(&mut self, a: usize, b: usize) {
        let mark = self.0[a..b].last().and_then(|w| w.chars().last()).filter(|c| ",;.:".contains(*c));
        self.0.drain(a..b);
        if let Some(mark) = mark
            && let Some(before) = a.checked_sub(1).and_then(|i| self.0.get_mut(i))
            && before.ends_with(char::is_alphanumeric)
        {
            before.push(mark);
        }
    }

    /// Tiếng ậm ừ trước khi nghĩ ra câu.
    fn drop_fillers(&mut self) {
        let w = self.words();
        let n = (0..w.len()).take_while(|i| ["à", "ờ", "ừ", "ừm", "ờm", "uh", "um", "uhm"].contains(&w.low(*i))).count();
        if n < w.len() {
            self.0.drain(..n);
        }
    }

    /// "Mức quan trọng cao", "high priority", "khá quan trọng".
    fn take_level(&mut self) -> Option<Priority> {
        let w = self.words();
        let value = |i: usize| {
            let of = |all: &[&str], p: Priority| w.first_of(i, all).map(|n| (n, p));
            of(&HIGH, Priority::High).or_else(|| of(&MEDIUM, Priority::Medium)).or_else(|| of(&LOW, Priority::Low))
        };
        let hit = |i: usize| {
            if let Some(n) = w.first_of(i, &["khá quan trọng", "quan trọng vừa", "hơi gấp"]) {
                return Some((n, Priority::Medium));
            }
            if let Some(lead) = w.first_of(i, &LEVEL) {
                let lead = lead + w.first_of(i + lead, &["ở mức", "là", "is"]).unwrap_or(0);
                return value(i + lead).map(|(n, p)| (lead + n, p));
            }
            let (n, p) = value(i)?;
            w.phrase(i + n, "priority").map(|m| (n + m, p))
        };
        let (at, (n, level)) = (0..w.len()).find_map(|i| Some((i, hit(i)?)))?;
        self.cut(at, at + n);
        Some(level)
    }

    /// "30 phút nữa", "nửa tiếng nữa", "in 2 hours": ngày và giờ của lúc đó.
    fn take_soon(&mut self, clock: &Clock) -> Option<(Day, Minute)> {
        let w = self.words();
        let hit = |i: usize| {
            let lead = w.first_of(i, &["trong vòng", "trong", "sau", "khoảng", "tầm", "in"]).unwrap_or(0);
            let k = i + lead;
            let (n, minutes, english) = if let Some(n) = w.first_of(k, &["nửa tiếng", "nửa giờ"]) {
                (n, 30, false)
            } else if let Some(n) = w.first_of(k, &["half an hour"]) {
                (n, 30, true)
            } else {
                let (n, count) = w.number(k)?;
                let (each, english) = match () {
                    _ if w.is(k + n, "phút") => (1, false),
                    _ if w.one_of(k + n, "tiếng giờ") => (60, false),
                    _ if w.one_of(k + n, "minutes minute mins") => (1, true),
                    _ if w.one_of(k + n, "hours hour") => (60, true),
                    _ => return None,
                };
                let half = w.phrase(k + n + 1, "rưỡi").unwrap_or(0);
                (n + 1 + half, count * each + if half == 1 { each / 2 } else { 0 }, english)
            };
            // Tiếng Việt thì chữ "nữa" ở cuối mới nói đây là lúc nào. Tiếng Anh thì là chữ "in" ở đầu.
            let end = match w.first_of(k + n, &["nữa", "from now"]) {
                Some(more) => k + n + more,
                None if english && w.is(i, "in") => k + n,
                None => return None,
            };
            Some((i, end, minutes))
        };
        let (at, end, minutes) = (0..w.len()).find_map(hit)?;
        self.cut(at, end);
        let then = Clock { now: clock.now + minutes as i64 * MINUTE_MS, ..*clock };
        Some((then.wall_day(), then.minute()))
    }

    fn take_place(&mut self, data: &Data) -> (Option<Id>, Option<Id>) {
        let folders = data.live_folders();
        let names: Vec<&str> = folders.iter().map(|f| f.name.as_str()).collect();
        let found = self.named(&names, &FOLDER).or_else(|| self.spelled_out(&names));
        let mut folder = found.map(|hit| {
            if hit.sure {
                self.cut(hit.at, hit.end);
            }
            folders[hit.which].id.clone()
        });

        // Section hay trùng tên giữa các thư mục, nên phải nói rõ mới nhận, và đã có thư mục thì chỉ tìm trong đó.
        let homes: Vec<Option<Id>> = match &folder {
            Some(f) => vec![Some(f.clone())],
            None => std::iter::once(None).chain(folders.iter().map(|f| Some(f.id.clone()))).collect(),
        };
        let sections: Vec<_> = homes.iter().flat_map(|home| data.sections_of(home.as_deref()).into_iter().map(move |s| (home, s))).collect();
        let names: Vec<&str> = sections.iter().map(|(_, s)| s.name.as_str()).collect();
        let section = self.named(&names, &SECTION).filter(|hit| hit.sure).map(|hit| {
            self.cut(hit.at, hit.end);
            let (home, s) = &sections[hit.which];
            folder = (*home).clone();
            s.id.clone()
        });
        (folder, section)
    }

    fn take_tags(&mut self, data: &Data) -> Vec<Id> {
        let all = data.live_tags();
        let names: Vec<&str> = all.iter().map(|t| t.name.as_str()).collect();
        let mut out: Vec<Id> = vec![];
        while let Some(hit) = self.named(&names, &TAG).filter(|hit| hit.sure) {
            self.cut(hit.at, hit.end);
            let id = all[hit.which].id.clone();
            if !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }

    /// Tên nào được nhắc tới sau một lời dẫn: chỗ nói rõ nhất, rồi tới tên dài nhất. `kinds` là cách gọi loại đó.
    fn named(&self, names: &[&str], kinds: &[&str]) -> Option<Named> {
        let w = self.words();
        let mut best: Option<Named> = None;
        for at in 0..w.len() {
            let Some((lead, sure)) = lead(&w, at, kinds) else { continue };
            for (which, name) in names.iter().enumerate() {
                let Some(n) = self.spells(at + lead, name, sure || w.plain) else { continue };
                let end = at + lead + n;
                // "vào Công ty folder"
                let kind = w.first_of(end, &["folder", "list"]).unwrap_or(0);
                let hit = Named { at, end: end + kind, which, sure: sure || kind > 0, size: name.chars().count() };
                if best.as_ref().is_none_or(|b| (hit.sure, hit.size) > (b.sure, b.size)) {
                    best = Some(hit);
                }
            }
        }
        best
    }

    /// Tên từ hai từ trở lên thì khó trùng với chữ thường, nên nhắc tới là đủ, không cần lời dẫn. Chữ vẫn ở lại trong tên việc.
    fn spelled_out(&self, names: &[&str]) -> Option<Named> {
        let long = names.iter().enumerate().filter(|(_, name)| name.split_whitespace().nth(1).is_some());
        let hits = long.filter_map(|(which, name)| {
            let (at, n) = (0..self.0.len()).find_map(|at| Some((at, self.spells(at, name, false)?)))?;
            Some(Named { at, end: at + n, which, sure: false, size: name.chars().count() })
        });
        hits.max_by_key(|hit| hit.size)
    }

    /// Tên `name` viết từ chữ thứ `at` thì dài mấy chữ. So liền một mạch, vì máy nghe hay viết "Blitz Blitz" cho "BlitzBlitz".
    /// `loose` là bỏ qua dấu, vì máy nghe cũng hay sai dấu.
    fn spells(&self, at: usize, name: &str, loose: bool) -> Option<usize> {
        let bare = |s: &str| -> String {
            let s = if loose { fold(s) } else { s.to_lowercase() };
            s.chars().filter(|c| c.is_alphanumeric()).collect()
        };
        let want = bare(name);
        if want.is_empty() {
            return None;
        }
        let mut got = String::new();
        for (n, word) in self.0.iter().skip(at).enumerate() {
            got.push_str(&bare(word));
            if got == want {
                return Some(n + 1);
            }
            if !want.starts_with(&got) {
                return None;
            }
        }
        None
    }

    /// Đổi từ tiếng Anh sang từ Việt rồi đọc ngày giờ. Từ đã đổi mà còn sót trong tên việc thì nó không phải ngày giờ, như
    /// "plan for today": khi đó đọc lại câu gốc, để tên việc giữ đúng lời người dùng.
    fn read(&self, data: &Data, clock: &Clock) -> Draft {
        let (text, swapped) = self.in_vietnamese();
        let plain = || quick(&self.0.join(" "), data, clock);
        if swapped.is_empty() {
            return plain();
        }
        let read = quick(&text, data, clock);
        let title = read.title.to_lowercase();
        if swapped.iter().any(|s| title.contains(s.as_str())) { plain() } else { read }
    }

    fn in_vietnamese(&self) -> (String, Vec<String>) {
        let w = self.words();
        let (mut out, mut swapped) = (Vec::with_capacity(self.0.len()), vec![]);
        let mut i = 0;
        while i < self.0.len() {
            let Some((n, vi)) = vietnamese(&w, i) else {
                out.push(self.0[i].clone());
                i += 1;
                continue;
            };
            let mark: String = self.0[i + n - 1].chars().last().filter(|c| ",;.:".contains(*c)).into_iter().collect();
            let word = if i == 0 && w.list[0].capital { capital(&vi) } else { vi.clone() };
            out.push(format!("{word}{mark}"));
            swapped.push(vi);
            i += n;
        }
        (out.join(" "), swapped)
    }
}

/// Những lời dẫn tới một cái tên, bắt đầu ở từ thứ `i`: dài mấy từ, và có nói rõ là đang chọn nơi để không. "Cho vào", "thư
/// mục" thì rõ; "ở" hay "dự án" thì cái tên đó cũng là một phần của tên việc.
fn lead(w: &Words, i: usize, kinds: &[&str]) -> Option<(usize, bool)> {
    let put = w.first_of(i, &["cho", "bỏ", "để", "thêm", "lưu", "xếp", "cất", "ghi", "put", "add", "save"]).unwrap_or(0);
    let into = w.first_of(i + put, &["vào trong", "vào", "trong", "into", "to", "in"]).unwrap_or(0);
    let near = if into == 0 && put == 0 { w.first_of(i, &["ở", "bên", "dự án", "project", "nhóm", "team", "việc"]).unwrap_or(0) } else { 0 };
    let the = if into > 0 { w.phrase(i + put + into, "the").unwrap_or(0) } else { 0 };
    let before = put + into + near + the;
    let kind = w.first_of(i + before, kinds).unwrap_or(0);
    let sure = kind > 0 || put > 0 && into > 0;
    (kind > 0 || into > 0 || near > 0).then_some((before + kind, sure))
}

/// Cụm tiếng Anh về ngày giờ hay mức quan trọng bắt đầu ở từ thứ `i`: dài mấy từ, và tiếng Việt là gì.
fn vietnamese(w: &Words, i: usize) -> Option<(usize, String)> {
    if let Some(hit) = ENGLISH.iter().find_map(|(en, vi)| Some((w.phrase(i, en)?, (*vi).to_owned()))) {
        return Some(hit);
    }
    let on = w.phrase(i, "on").unwrap_or(0);
    let which = w.first_of(i + on, &["next", "this"]).unwrap_or(0);
    let k = i + on + which;
    if let Some((_, day)) = WEEKDAYS.iter().find(|(en, _)| w.is(k, en)) {
        let week = match () {
            _ if which == 0 => "",
            _ if w.is(i + on, "next") => " tuần sau",
            _ => " này",
        };
        return Some((on + which + 1, format!("{day}{week}")));
    }
    let at = w.phrase(i, "at").unwrap_or(0);
    let (n, hour) = clock_time(w, i + at)?;
    Some((at + n, format!("lúc {hour}")))
}

/// "3 pm", "3pm", "3:30 p.m." thành "3 giờ chiều", "3:30 chiều".
fn clock_time(w: &Words, i: usize) -> Option<(usize, String)> {
    let low = w.low(i);
    let split = low.find(|c: char| !(c.is_ascii_digit() || c == ':')).unwrap_or(low.len());
    let (time, half) = low.split_at(split);
    let (n, half) = if half.is_empty() { (2, w.low(i + 1)) } else { (1, half) };
    let after = match half {
        "pm" | "p.m" => true,
        "am" | "a.m" => false,
        _ => return None,
    };
    let hour: u16 = time.split(':').next()?.parse().ok().filter(|h| (1..=12).contains(h))?;
    let part = match (after, hour) {
        (true, 12) => "trưa",
        (true, 1..=6) => "chiều",
        (true, _) => "tối",
        // 12 giờ đêm thì để AI lo, vì nó thuộc về ngày nào còn tùy người nói.
        (false, 12) => return None,
        (false, _) => "sáng",
    };
    let time = if time.contains(':') { time.to_owned() } else { format!("{time} giờ") };
    Some((n, format!("{time} {part}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::{Folder, Record, Section, Tag, fmt};

    /// Thứ Năm 24/12/2026, 10 giờ sáng ở Việt Nam.
    fn clock() -> Clock {
        let c = Clock::new(0, 420);
        Clock::new(c.at("2026-12-24".parse().unwrap(), 600), 420)
    }

    fn data() -> Data {
        let mut data = Data::default();
        let created = Some(1);
        let folder = |id: &str, name: &str, order: f64| Folder { id: id.into(), created, name: name.into(), order, ..Folder::default() };
        let all: Vec<Record> = vec![
            folder("viec", "Công ty", 0.0).into(),
            folder("nha", "Nhà", 1.0).into(),
            folder("app", "BlitzBlitz", 2.0).into(),
            Section { id: "bep".into(), created, name: "Bếp".into(), folder: Some("nha".into()), ..Section::default() }.into(),
            Tag { id: "khach".into(), created, name: "Khách hàng".into(), ..Tag::default() }.into(),
        ];
        all.into_iter().for_each(|r| data.put(r));
        data
    }

    /// Mọi thứ đọc được, viết gọn: `tên | 25/12 | 15:00 | hạn 30/12 | High | viec/bep | #khach`.
    fn read(said: &str) -> String {
        let c = clock();
        let d = spoken(said, &data(), &c);
        let place = d.folder.as_ref().map(|f| d.section.as_ref().map_or(f.clone(), |s| format!("{f}/{s}")));
        [
            Some(d.title),
            d.plan.map(|p| fmt::date(p.start, c.today())),
            d.time.map(fmt::hhmm),
            d.deadline.map(|x| format!("hạn {}", fmt::date(x, c.today()))),
            (d.priority != Priority::None).then(|| d.priority.label().into()),
            place,
            (!d.tags.is_empty()).then(|| format!("#{}", d.tags.join(" #"))),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" | ")
    }

    fn all(cases: &[(&str, &str)]) {
        let wrong: Vec<String> = cases
            .iter()
            .filter(|(said, want)| read(said) != *want)
            .map(|(said, want)| format!("\n  {said}\n    ra:   {}\n    muốn: {want}", read(said)))
            .collect();
        assert!(wrong.is_empty(), "{}", wrong.concat());
    }

    #[test]
    fn a_folder_is_taken_out_only_when_it_is_named_as_one() {
        all(&[
            ("Mai 3 giờ chiều gọi khách, cho vào thư mục Công ty", "Gọi khách | 25/12 | 15:00 | viec"),
            ("Gọi khách, bỏ vào công ty.", "Gọi khách | viec"),
            // máy nghe sai dấu và tách đôi tên
            ("Sửa lỗi đăng nhập folder Blitz Blitz", "Sửa lỗi đăng nhập | app"),
            ("Rửa bát thư mục Nhà mục Bếp", "Rửa bát | nha/bep"),
            ("Rửa bát mục bếp", "Rửa bát | nha/bep"),
            // tên thư mục là một phần của việc: vẫn xếp vào đó, nhưng không mất chữ nào
            ("Họp ở công ty", "Họp ở công ty | viec"),
            ("Viết báo cáo dự án BlitzBlitz", "Viết báo cáo dự án BlitzBlitz | app"),
            ("Dọn nhà", "Dọn nhà"),
        ]);
    }

    #[test]
    fn tags_and_levels_can_be_said_outright() {
        all(&[
            ("Gửi báo giá tag khách hàng", "Gửi báo giá | #khach"),
            ("Gửi báo giá, mức quan trọng cao, chiều mai", "Gửi báo giá | 25/12 | 15:00 | High"),
            ("Dọn tủ ưu tiên thấp", "Dọn tủ | Low"),
            ("Review design high priority", "Review design | High"),
            ("Nộp báo cáo gấp", "Nộp báo cáo | High"),
        ]);
    }

    #[test]
    fn english_words_inside_a_vietnamese_sentence_are_understood() {
        all(&[
            ("Họp team tomorrow lúc 3 giờ chiều", "Họp team | 25/12 | 15:00"),
            ("Review design at 3 pm", "Review design | 24/12 | 15:00"),
            // cả câu tiếng Anh cũng đọc được, dù app đang để tiếng nào
            ("Call the client tomorrow at 3 pm", "Call the client | 25/12 | 15:00"),
            ("Call khách 9:30am Monday", "Call khách | 28/12 | 09:30"),
            ("Gửi proposal due Friday, urgent", "Gửi proposal | hạn 25/12 | High"),
            // không phải ngày làm thì giữ nguyên lời đã nói
            ("Xem lại kế hoạch today", "Xem lại kế hoạch today"),
        ]);
    }

    #[test]
    fn a_while_from_now_becomes_a_time() {
        all(&[
            ("30 phút nữa gọi mẹ", "gọi mẹ | 24/12 | 10:30"),
            ("Gọi mẹ sau nửa tiếng nữa", "Gọi mẹ | 24/12 | 10:30"),
            ("Uống thuốc một tiếng rưỡi nữa", "Uống thuốc | 24/12 | 11:30"),
            ("Call mẹ in 2 hours", "Call mẹ | 24/12 | 12:00"),
            ("Học 3 giờ", "Học 3 giờ"),
        ]);
    }

    #[test]
    fn an_hour_alone_is_the_next_time_it_comes() {
        all(&[("Họp lúc 15:30", "Họp | 24/12 | 15:30"), ("Họp lúc 9:15", "Họp | 25/12 | 09:15")]);
    }

    #[test]
    fn nothing_said_is_ever_lost() {
        all(&[("Ngày mai", "Ngày mai"), ("ờ", "ờ"), ("À mua sữa.", "Mua sữa"), ("thư mục Nhà", "thư mục Nhà | nha")]);
    }
}
