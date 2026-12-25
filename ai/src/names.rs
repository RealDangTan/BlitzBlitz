//! Những gì AI cần biết về dữ liệu và thời gian, viết gọn.
//!
//! AI chỉ thấy id ngắn như `f1`, `t2`. Id nào không đổi lại được thành id thật thì coi như không có.

use blitz_core::fmt::weekday_long;
use blitz_core::time::{add_days, weekday};
use blitz_core::{Clock, Data, INBOX, Id, Section, fmt};
use serde_json::{Value, json};

/// Tối đa bấy nhiêu tên mỗi loại, để lời nhắc không phình ra theo dữ liệu.
const MOST: usize = 80;

pub(crate) struct Names {
    folders: Vec<Id>,
    sections: Vec<(Option<Id>, Id)>,
    tags: Vec<Id>,
    /// Danh sách tên ở dạng JSON, để tên có xuống dòng hay dấu nháy cũng không lẫn vào phần chỉ dẫn.
    pub text: String,
}

impl Names {
    pub fn of(data: &Data) -> Self {
        let mut out = Self { folders: vec![], sections: vec![], tags: vec![], text: String::new() };
        let mut folders = vec![json!({"id": INBOX, "name": "Inbox", "sections": out.listed(None, data.sections_of(None))})];
        for f in data.live_folders().into_iter().take(MOST) {
            out.folders.push(f.id.clone());
            let sections = out.listed(Some(&f.id), data.sections_of(Some(&f.id)));
            folders.push(json!({"id": format!("f{}", out.folders.len()), "name": cut(&f.name, 60), "sections": sections}));
        }
        let mut tags = vec![];
        for t in data.live_tags().into_iter().take(MOST) {
            out.tags.push(t.id.clone());
            tags.push(json!({"id": format!("t{}", out.tags.len()), "name": cut(&t.name, 60)}));
        }
        out.text = json!({"folders": folders, "tags": tags}).to_string();
        out
    }

    fn listed(&mut self, folder: Option<&str>, sections: Vec<&Section>) -> Vec<Value> {
        let mut out = vec![];
        for s in sections.into_iter().take(MOST) {
            self.sections.push((folder.map(str::to_owned), s.id.clone()));
            out.push(json!({"id": format!("s{}", self.sections.len()), "name": cut(&s.name, 60)}));
        }
        out
    }

    /// Task folder và Section. Section kéo theo Task folder của nó, và không nằm trong thư mục đã nêu thì bị bỏ.
    /// Trống khi AI không nêu chỗ nào có thật.
    pub fn place(&self, folder: Option<&str>, section: Option<&str>) -> Option<(Option<Id>, Option<Id>)> {
        let folder = match folder {
            Some(INBOX) => Some(None),
            Some(f) => pick(&self.folders, 'f', f).map(Some),
            None => None,
        };
        let section = section.and_then(|s| pick(&self.sections, 's', s));
        match (folder, section) {
            (None, Some((f, s))) => Some((f, Some(s))),
            (Some(f), Some((home, s))) if home == f => Some((f, Some(s))),
            (Some(f), _) => Some((f, None)),
            (None, None) => None,
        }
    }

    pub fn tags(&self, short: &[String]) -> Vec<Id> {
        let mut out: Vec<Id> = vec![];
        for id in short.iter().filter_map(|s| pick(&self.tags, 't', s)) {
            if !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }

    pub fn short_place(&self, folder: Option<&str>, section: Option<&str>) -> (String, Option<String>) {
        let folder = match folder.and_then(|f| self.folders.iter().position(|x| x == f)) {
            Some(n) => format!("f{}", n + 1),
            None => INBOX.to_owned(),
        };
        let section = section.and_then(|s| self.sections.iter().position(|(_, x)| x == s));
        (folder, section.map(|n| format!("s{}", n + 1)))
    }

    pub fn short_tags(&self, ids: &[Id]) -> Vec<String> {
        ids.iter().filter_map(|id| self.tags.iter().position(|x| x == id)).map(|n| format!("t{}", n + 1)).collect()
    }
}

/// `f3` là phần tử thứ ba.
pub(crate) fn pick<T: Clone>(list: &[T], letter: char, short: &str) -> Option<T> {
    let n: usize = short.trim().strip_prefix(letter)?.parse().ok()?;
    list.get(n.checked_sub(1)?).cloned()
}

pub(crate) fn cut(s: &str, most: usize) -> String {
    if s.chars().count() <= most {
        return s.to_owned();
    }
    s.chars().take(most.saturating_sub(1)).chain(['…']).collect()
}

/// Hôm nay, bây giờ, và lịch vài tuần tới. AI tính thứ trong tuần hay sai, nên đưa sẵn cho nó tra.
pub(crate) fn when(data: &Data, clock: &Clock) -> String {
    let today = clock.today();
    let days: Vec<String> =
        (0..=21).map(|n| add_days(today, n)).map(|d| format!("{} {d}", weekday_long(weekday(d)))).collect();
    let prefs = data.prefs();
    format!(
        "Hôm nay: {} {today}. Bây giờ: {}.\nLịch: {}.\nKhi không nói giờ cụ thể: sáng là {:02}:00, trưa là 12:00, \
         chiều là 15:00, tối là {:02}:00.",
        weekday_long(weekday(today)),
        fmt::hhmm(clock.minute()),
        days.join(", "),
        prefs.morning,
        prefs.evening,
    )
}
