//! Phần tính toán của trang Markdown: trang là một dãy dòng, mỗi phím biến dãy này thành dãy khác.
//!
//! Vị trí con trỏ đếm theo UTF-16, trong phần chữ của dòng (sau `- [ ] `), giống `selectionStart` của trình duyệt.
//! Mỗi dòng có một khóa không đổi, nên khi dòng khác được thêm, bớt hay sửa từ nơi khác thì ô đang gõ vẫn là nó.

use blitz_core::Id;
use blitz_core::note::{Line, LineKind, parse_line};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub key: u32,
    pub raw: String,
    pub line: Line,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub rows: Vec<Row>,
    next: u32,
}

/// Con trỏ đi đâu sau một thao tác.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Vào dòng có khóa này, chọn từ `a` tới `b`. Số quá lớn là cuối dòng.
    Go(u32, usize, usize),
    /// Thôi gõ.
    Close,
}

pub const END: usize = usize::MAX;

pub fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Cắt chuỗi tại một vị trí UTF-16.
fn cut(s: &str, at: usize) -> (&str, &str) {
    let mut n = 0;
    let i = s.char_indices().find(|(_, c)| {
        let here = n >= at;
        n += c.len_utf16();
        here
    });
    s.split_at(i.map_or(s.len(), |(i, _)| i))
}

/// Dòng tick thiếu dấu cách cuối (`- [ ]`) thì thêm vào, không thì chữ gõ tiếp sẽ dính vào ô tick.
fn tidy(mut raw: String) -> String {
    let line = parse_line(&raw);
    if matches!(line.kind, LineKind::Todo { .. }) && line.pre.ends_with(']') {
        raw.insert(line.pre.len(), ' ');
    }
    raw
}

fn listy(line: &Line) -> bool {
    matches!(line.kind, LineKind::Dot | LineKind::Num(_) | LineKind::Todo { .. })
}

fn gap(line: &Line) -> &str {
    &line.pre[..line.pre.len() - line.pre.trim_start().len()]
}

/// Bớt một nấc thụt.
fn outdent(raw: &str) -> &str {
    let two = raw.char_indices().take(2).take_while(|(_, c)| c.is_whitespace()).last();
    two.map_or(raw, |(i, c)| &raw[i + c.len_utf8()..])
}

/// Hai bản chữ nói cùng một điều: chỉ khác id ẩn của Sub-task, dấu cách thừa quanh tên nó, hay dòng trống ở cuối.
/// Kho dữ liệu sửa đúng những chỗ đó khi lưu.
pub fn same(a: &str, b: &str) -> bool {
    let one = |raw: &str| {
        let l = parse_line(raw);
        match l.kind {
            LineKind::Todo { done, .. } => format!("{}- [{}] {}", gap(&l), if done { 'x' } else { ' ' }, l.body.trim()),
            _ => raw.to_owned(),
        }
    };
    let all = |s: &str| {
        let mut lines: Vec<String> = s.split('\n').map(one).collect();
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        lines
    };
    a == b || all(a) == all(b)
}

impl Page {
    pub fn read(text: &str) -> Page {
        let mut page = Page::default();
        if !text.is_empty() {
            for raw in text.split('\n') {
                let row = page.row(raw.to_owned());
                page.rows.push(row);
            }
        }
        page
    }

    fn row(&mut self, raw: String) -> Row {
        self.next += 1;
        let raw = tidy(raw);
        Row { key: self.next, line: parse_line(&raw), raw }
    }

    fn set(&mut self, i: usize, raw: String) {
        let raw = tidy(raw);
        self.rows[i].line = parse_line(&raw);
        self.rows[i].raw = raw;
    }

    fn add(&mut self, i: usize, raw: String) -> u32 {
        let row = self.row(raw);
        let key = row.key;
        self.rows.insert(i, row);
        key
    }

    pub fn index(&self, key: u32) -> Option<usize> {
        self.rows.iter().position(|r| r.key == key)
    }

    /// Id của Sub-task ở dòng này. Trống khi dòng vừa gõ, chưa lưu xong.
    pub fn sub(&self, key: u32) -> Option<Id> {
        match &self.rows[self.index(key)?].line.kind {
            LineKind::Todo { id, .. } => id.clone(),
            _ => None,
        }
    }

    /// Chữ để lưu. Dòng trống ở cuối chỉ là chỗ đang gõ, không lưu.
    pub fn text(&self) -> String {
        let end = self.rows.iter().rposition(|r| !r.raw.trim().is_empty()).map_or(0, |i| i + 1);
        self.rows[..end].iter().map(|r| r.raw.as_str()).collect::<Vec<_>>().join("\n")
    }

    pub fn keys(&self) -> Vec<u32> {
        self.rows.iter().map(|r| r.key).collect()
    }

    /// Dòng gõ được gần nhất về phía `d` (-1 hoặc 1).
    pub fn near(&self, i: usize, d: isize) -> Option<u32> {
        let mut j = i.checked_add_signed(d)?;
        while let Some(r) = self.rows.get(j) {
            if r.line.can_type() {
                return Some(r.key);
            }
            j = j.checked_add_signed(d)?;
        }
        None
    }

    /// Đánh lại số các danh sách có số.
    fn order(&mut self) {
        let mut n: BTreeMap<u8, u32> = BTreeMap::new();
        for i in 0..self.rows.len() {
            let line = &self.rows[i].line;
            let LineKind::Num(own) = line.kind else {
                if matches!(line.kind, LineKind::Text | LineKind::Head(_) | LineKind::Image { .. } | LineKind::File { .. }) || line.deep == 0 {
                    n.clear();
                }
                continue;
            };
            let now = n.get(&line.deep).map_or(own, |n| n + 1);
            n.insert(line.deep, now);
            if now != own {
                let raw = format!("{}{now}. {}", gap(line), line.body);
                self.set(i, raw);
            }
        }
    }

    pub fn enter(&mut self, i: usize, a: usize, b: usize) -> Step {
        let key = self.rows[i].key;
        let line = self.rows[i].line.clone();
        let list = listy(&line) || line.kind == LineKind::Quote;
        if list && line.body.trim().is_empty() {
            // Enter ở mục trống thì lùi ra một nấc, rồi ra khỏi danh sách.
            let raw = if line.deep > 0 { format!("{}{}", outdent(&line.pre), line.body) } else { String::new() };
            self.set(i, raw);
            self.order();
            return Step::Go(key, 0, 0);
        }
        if a == 0 && b == 0 && !line.body.is_empty() && !list {
            self.add(i, String::new());
            return Step::Go(key, 0, 0);
        }
        let pre = match line.kind {
            LineKind::Todo { .. } => format!("{}- [ ] ", gap(&line)),
            LineKind::Num(n) => format!("{}{}. ", gap(&line), n + 1),
            _ if list => line.pre.clone(),
            _ => String::new(),
        };
        let (head, rest) = (cut(&line.body, a).0, cut(&line.body, b).1);
        // Dấu tick và bản ghi của Sub-task đi theo chữ của nó.
        let todo = matches!(line.kind, LineKind::Todo { .. });
        let (first, second) = if todo && head.trim().is_empty() && !rest.trim().is_empty() {
            (format!("{pre}{head}"), format!("{}{rest}{}", line.pre, line.tail))
        } else {
            (format!("{}{head}{}", line.pre, line.tail), format!("{pre}{rest}"))
        };
        self.set(i, first);
        let next = self.add(i + 1, second);
        self.order();
        Step::Go(next, 0, 0)
    }

    /// Backspace ở đầu dòng. `None`: để trình duyệt làm.
    pub fn back(&mut self, i: usize) -> Option<Step> {
        let Row { key, line, .. } = self.rows[i].clone();
        if !line.pre.is_empty() {
            let raw = if line.deep > 0 { outdent(&self.rows[i].raw).to_owned() } else { line.body };
            self.set(i, raw);
            self.order();
            return Some(Step::Go(key, 0, 0));
        }
        let before = self.rows.get(i.checked_sub(1)?)?.clone();
        if before.line.can_type() {
            self.join(i - 1);
            let at = len16(&before.line.body);
            return Some(Step::Go(before.key, at, at));
        }
        // Trên là ảnh hay file: dòng trống ở giữa thì bỏ đi, còn lại thì đứng yên.
        if line.body.is_empty() && i + 1 < self.rows.len() {
            self.rows.remove(i);
            return Some(Step::Close);
        }
        Some(Step::Go(key, 0, 0))
    }

    /// Delete ở cuối dòng: kéo dòng dưới lên.
    pub fn delete(&mut self, i: usize) -> Option<Step> {
        if !self.rows.get(i + 1)?.line.can_type() {
            return None;
        }
        let at = len16(&self.rows[i].line.body);
        self.join(i);
        Some(Step::Go(self.rows[i].key, at, at))
    }

    fn join(&mut self, i: usize) {
        let below = self.rows.remove(i + 1).line;
        let l = &self.rows[i].line;
        let raw = format!("{}{}{}{}", l.pre, l.body, below.body, l.tail);
        self.set(i, raw);
        self.order();
    }

    /// Tab và Shift+Tab. `None` khi dòng không phải danh sách.
    pub fn indent(&mut self, i: usize, out: bool, a: usize, b: usize) -> Option<Step> {
        let line = &self.rows[i].line;
        if !listy(line) {
            return None;
        }
        let raw = &self.rows[i].raw;
        let moved = match (out, line.deep) {
            (true, 1..) => Some(outdent(raw).to_owned()),
            (false, ..3) => Some(format!("  {raw}")),
            _ => None,
        };
        if let Some(raw) = moved {
            self.set(i, raw);
            self.order();
        }
        Some(Step::Go(self.rows[i].key, a, b))
    }

    /// Bọc hoặc bỏ bọc phần đang chọn bằng `**` hay `*`.
    pub fn wrap(&mut self, i: usize, a: usize, b: usize, mark: &str) -> Step {
        let Row { key, line, .. } = self.rows[i].clone();
        let n = mark.len();
        let ((head, rest), tail) = (cut(&line.body, a), cut(&line.body, b).1);
        let mid = cut(rest, b.saturating_sub(a)).0;
        let (body, a, b) = match (head.strip_suffix(mark), tail.strip_prefix(mark)) {
            (Some(head), Some(tail)) => (format!("{head}{mid}{tail}"), a - n, b - n),
            _ => (format!("{head}{mark}{mid}{mark}{tail}"), a + n, b + n),
        };
        self.set(i, format!("{}{body}{}", line.pre, line.tail));
        Step::Go(key, a, b)
    }

    /// Nút Tiêu đề, Danh sách, Ô tick: đổi kiểu dòng đang gõ, bấm lại thì về chữ thường. Không gõ dòng nào thì mở dòng mới.
    pub fn mark(&mut self, i: Option<usize>, what: &str, at: usize) -> Step {
        let pre = match what {
            "head" => "## ",
            "list" => "- ",
            _ => "- [ ] ",
        };
        let Some(i) = i else {
            if self.rows.last().is_some_and(|r| r.raw.trim().is_empty()) {
                self.rows.pop();
            }
            return Step::Go(self.add(self.rows.len(), pre.into()), 0, 0);
        };
        let Row { key, line, .. } = self.rows[i].clone();
        let on = match what {
            "head" => matches!(line.kind, LineKind::Head(_)),
            "list" => line.kind == LineKind::Dot,
            _ => matches!(line.kind, LineKind::Todo { .. }),
        };
        self.set(i, format!("{}{}", if on { "" } else { pre }, line.body));
        self.order();
        Step::Go(key, at, at)
    }

    /// Thêm một dòng ảnh hoặc file sau dòng `after`, và trả khóa của nó. Dòng trống thì được thay luôn.
    pub fn insert(&mut self, after: Option<usize>, raw: String) -> (Step, u32) {
        let after = after.or(self.rows.len().checked_sub(1)).filter(|i| *i < self.rows.len());
        let i = match after {
            Some(i) if self.rows[i].raw.trim().is_empty() => {
                self.rows.remove(i);
                i
            }
            Some(i) => i + 1,
            None => 0,
        };
        let key = self.add(i, raw);
        if i + 1 < self.rows.len() {
            return (Step::Close, key);
        }
        (Step::Go(self.add(i + 1, String::new()), 0, 0), key)
    }

    /// Chữ trong ô vừa đổi thành `value`, con trỏ ở `at`. Trả về bước đi khi kiểu dòng hoặc số dòng thay đổi.
    pub fn typed(&mut self, i: usize, value: &str, at: usize) -> Option<Step> {
        let Row { key, line, .. } = self.rows[i].clone();
        let quick = matches!(line.kind, LineKind::Text | LineKind::Dot).then(|| value.strip_prefix("[] ")).flatten();
        let mut pieces: Vec<String> = match quick {
            Some(rest) => format!("{}- [ ] {rest}", gap(&line)),
            None => format!("{}{value}", line.pre),
        }
        .split('\n')
        .map(str::to_owned)
        .collect();
        if !line.tail.is_empty() {
            // Id đi theo mảnh đầu tiên còn là một dòng tick có chữ.
            let own = |p: &&mut String| matches!(parse_line(p).kind, LineKind::Todo { .. }) && !parse_line(p).body.trim().is_empty();
            if let Some(p) = pieces.iter_mut().find(own) {
                p.push_str(&line.tail);
            }
        }
        let many = pieces.len() > 1;
        let mut keys = vec![key];
        for (n, raw) in pieces.into_iter().enumerate() {
            if n == 0 {
                self.set(i, raw);
            } else {
                keys.push(self.add(i + n, raw));
            }
        }
        if many {
            // Con trỏ ở đúng chỗ trình duyệt để nó, tính trong dòng mới.
            let head = cut(value, at).0;
            let n = head.matches('\n').count();
            let row = &self.rows[i + n];
            let col = len16(head.rsplit('\n').next().unwrap_or(""));
            let hidden = if n == 0 { 0 } else { len16(&row.line.pre) };
            let col = col.saturating_sub(hidden);
            return Some(if row.line.can_type() { Step::Go(keys[n], col, col) } else { Step::Close });
        }
        let now = &self.rows[i].line;
        if !now.can_type() {
            return Some(Step::Close);
        }
        if now.pre == line.pre {
            return None;
        }
        let at = if quick.is_some() { at.saturating_sub(3) } else { (len16(&line.pre) + at).saturating_sub(len16(&now.pre)) };
        Some(Step::Go(key, at, at))
    }

    /// Chữ đang được bộ gõ ghép: chỉ ghi lại, chưa xét kiểu dòng.
    pub fn compose(&mut self, i: usize, value: &str) {
        let row = &mut self.rows[i];
        row.line.body = value.to_owned();
        row.raw = row.line.raw();
    }

    /// Rời dòng đang gõ: dọn cặp `**` trống và các dòng trống ở cuối.
    pub fn leave(&mut self, i: usize) {
        if self.rows[i].raw.contains("****") {
            let raw = self.rows[i].raw.replacen("****", "", 1);
            self.set(i, raw);
        }
        while self.rows.last().is_some_and(|r| r.raw.trim().is_empty()) {
            self.rows.pop();
        }
    }

    pub fn tick(&mut self, i: usize) {
        let l = &self.rows[i].line;
        if let LineKind::Todo { done, .. } = l.kind {
            let at = l.pre.rfind('[').unwrap_or(0);
            let raw = format!("{}[{}] {}{}", &l.pre[..at], if done { ' ' } else { 'x' }, l.body, l.tail);
            self.set(i, raw);
        }
    }

    pub fn remove(&mut self, i: usize) {
        self.rows.remove(i);
    }

    /// Xuống cuối trang để viết tiếp.
    pub fn end(&mut self) -> Step {
        if let Some(r) = self.rows.last().filter(|r| r.line.kind == LineKind::Text && r.line.body.is_empty()) {
            return Step::Go(r.key, 0, 0);
        }
        Step::Go(self.add(self.rows.len(), String::new()), 0, 0)
    }

    /// Kho dữ liệu vừa lưu xong bản `sent`, và trả về `text`: cùng số dòng, chỉ thêm id cho Sub-task và bỏ dấu cách
    /// thừa. Nhận các điều đó vào đúng dòng, không đụng tới chữ đã gõ thêm từ lúc gửi.
    pub fn adopt(&mut self, sent: &Sent, text: &str, editing: Option<u32>) {
        for ((key, old), new) in sent.keys.iter().zip(sent.text.split('\n')).zip(text.split('\n')) {
            let Some(i) = self.index(*key).filter(|_| old != new) else { continue };
            if self.rows[i].raw == old && Some(*key) != editing {
                self.set(i, new.to_owned());
                continue;
            }
            let tail = parse_line(new).tail;
            let row = &self.rows[i];
            if row.line.tail.is_empty() && matches!(row.line.kind, LineKind::Todo { .. }) {
                let raw = format!("{}{tail}", row.raw);
                self.set(i, raw);
            }
        }
    }

    /// Mô tả bị đổi từ nơi khác (tick trên thẻ, máy khác, AI) trong lúc trang đang mở. `base` là bản hai bên cùng có.
    /// Chỗ nào chỉ một bên sửa thì lấy bên đó; cả hai cùng sửa thì giữ bản đang gõ.
    pub fn merge(&mut self, base: &str, text: &str) {
        let lines = |s: &str| -> Vec<String> {
            if s.is_empty() { vec![] } else { s.split('\n').map(|l| tidy(l.to_owned())).collect() }
        };
        let (base, theirs) = (lines(base), lines(text));
        let mine: Vec<String> = self.rows.iter().map(|r| r.raw.clone()).collect();
        let (ours, others) = (changes(&base, &mine), changes(&base, &theirs));
        let mut rows: Vec<Row> = vec![];
        let old = std::mem::take(&mut self.rows);
        let (mut at, mut m) = (0, 0);
        let (mut x, mut y) = (ours.iter().peekable(), others.iter().peekable());
        loop {
            // Đoạn đổi kế tiếp của mỗi bên; gộp các đoạn chạm nhau thành một vùng.
            let next = match (x.peek(), y.peek()) {
                (None, None) => break,
                (a, b) => a.map_or(usize::MAX, |c| c.from).min(b.map_or(usize::MAX, |c| c.from)),
            };
            while at < next {
                rows.push(old[m].clone());
                (at, m) = (at + 1, m + 1);
            }
            // Cùng một chỗ mà một bên chỉ thêm dòng, bên kia sửa dòng ngay dưới, thì đó là hai việc rời nhau.
            let adds = |c: Option<&&Change>| c.is_some_and(|c| c.to == next);
            let (x_adds, y_adds) = (adds(x.peek()), adds(y.peek()));
            let my_first = x.next_if(|c| c.from == next && (x_adds || !y_adds));
            let their_first = y.next_if(|c| c.from == next && (y_adds || !x_adds));
            let mut end = my_first.map_or(next, |c| c.to).max(their_first.map_or(next, |c| c.to));
            let (mut my, mut their): (Vec<&Change>, Vec<&Change>) = (my_first.into_iter().collect(), their_first.into_iter().collect());
            loop {
                if let Some(c) = x.next_if(|c| c.from < end) {
                    end = end.max(c.to);
                    my.push(c);
                } else if let Some(c) = y.next_if(|c| c.from < end) {
                    end = end.max(c.to);
                    their.push(c);
                } else {
                    break;
                }
            }
            // Các dòng đang có trên trang của vùng này, gồm cả dòng chưa đổi nằm giữa.
            let count = my.iter().fold(end - next, |n, c| n + c.with.len() - (c.to - c.from));
            let own = &old[m..m + count];
            (at, m) = (end, m + count);
            let fresh = their.iter().flat_map(|c| &theirs[c.with.clone()]);
            if my.is_empty() {
                // Dòng mới giữ khóa của dòng cũ cùng vị trí, để ô đang gõ không bị dựng lại.
                let mut held = own.iter().map(|r| r.key);
                for raw in fresh {
                    let row = self.row(raw.clone());
                    rows.push(Row { key: held.next().unwrap_or(row.key), ..row });
                }
                continue;
            }
            // Cả hai cùng sửa một chỗ: giữ dòng của mình, trừ Sub-task mình không đụng tới mà bên kia vừa bỏ.
            let gone = |r: &&Row| matches!(r.line.kind, LineKind::Todo { id: Some(_), .. }) && base.contains(&r.raw) && !theirs.iter().any(|l| l.trim_end().ends_with(&r.line.tail));
            rows.extend(own.iter().filter(|r| !gone(r)).cloned());
            // Rồi nhặt thêm dòng mới của bên kia, để không Sub-task nào mất.
            let both_add = my.iter().chain(&their).all(|c| c.from == c.to);
            for raw in fresh {
                let new = match parse_line(raw).kind {
                    LineKind::Todo { id: Some(id), .. } => {
                        let tail = format!(" ^{id}");
                        !base.iter().chain(&mine).any(|l| l.trim_end().ends_with(&tail))
                    }
                    _ => both_add && !mine.contains(raw),
                };
                if new {
                    let row = self.row(raw.clone());
                    rows.push(row);
                }
            }
        }
        rows.extend(old[m..].iter().cloned());
        self.rows = rows;
    }
}

/// Một bản đã gửi đi lưu, kèm khóa của từng dòng lúc đó.
#[derive(Clone, Debug)]
pub struct Sent {
    pub text: String,
    pub keys: Vec<u32>,
}

/// Các dòng `from..to` của bản gốc được thay bằng các dòng `with` của bản mới.
#[derive(Debug, PartialEq)]
struct Change {
    from: usize,
    to: usize,
    with: std::ops::Range<usize>,
}

fn changes(a: &[String], b: &[String]) -> Vec<Change> {
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (x, y) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    // Dãy con chung dài nhất của phần giữa. Trang dài vài trăm dòng thì bảng này vẫn nhỏ.
    let w = y.len() + 1;
    let mut best = vec![0_u32; (x.len() + 1) * w];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            best[i * w + j] = if x[i] == y[j] { best[(i + 1) * w + j + 1] + 1 } else { best[(i + 1) * w + j].max(best[i * w + j + 1]) };
        }
    }
    let mut out: Vec<Change> = vec![];
    let (mut i, mut j) = (0, 0);
    while i < x.len() || j < y.len() {
        if i < x.len() && j < y.len() && x[i] == y[j] {
            (i, j) = (i + 1, j + 1);
            continue;
        }
        let (from, start) = (i, j);
        while (i < x.len() || j < y.len()) && !(i < x.len() && j < y.len() && x[i] == y[j]) {
            if j == y.len() || (i < x.len() && best[(i + 1) * w + j] >= best[i * w + j + 1]) {
                i += 1;
            } else {
                j += 1;
            }
        }
        out.push(Change { from: head + from, to: head + i, with: head + start..head + j });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trang viết bằng chữ, `|` là con trỏ.
    fn at(text: &str) -> (Page, usize, usize) {
        let i = text.split('\n').position(|l| l.contains('|')).expect("thiếu con trỏ");
        let raw = text.split('\n').nth(i).unwrap();
        let before = raw.split('|').next().unwrap();
        let mut page = Page::read(&text.replacen('|', "", 1));
        if page.rows.is_empty() {
            page.end();
        }
        let col = len16(before).saturating_sub(len16(&page.rows[i].line.pre));
        (page, i, col)
    }

    /// Ghi lại trang kèm con trỏ sau một bước.
    fn show(page: &Page, step: &Step) -> String {
        let rows = page.rows.iter().map(|r| match step {
            Step::Go(key, a, _) if *key == r.key => {
                let (head, rest) = cut(&r.line.body, *a);
                format!("{}{head}|{rest}{}", r.line.pre, r.line.tail)
            }
            _ => r.raw.clone(),
        });
        rows.collect::<Vec<_>>().join("\n")
    }

    fn enter(text: &str) -> String {
        let (mut p, i, a) = at(text);
        let s = p.enter(i, a, a);
        show(&p, &s)
    }

    fn back(text: &str) -> Option<String> {
        let (mut p, i, _) = at(text);
        p.back(i).map(|s| show(&p, &s))
    }

    fn typed(text: &str, value: &str) -> String {
        let value_at = value.find('|').map(|i| len16(&value[..i])).unwrap();
        let (mut p, i, _) = at(text);
        let s = p.typed(i, &value.replace('|', ""), value_at).unwrap_or(Step::Go(p.rows[i].key, value_at, value_at));
        show(&p, &s)
    }

    #[test]
    fn text_survives_reading_and_writing() {
        for t in ["", "a", "a\n\nb", "## Cần có\n- [x] Vẽ sơ đồ ^ab1\n  - con\n![Nháp](wire)\n[[Báo giá|PDF|media:1]]"] {
            assert_eq!(Page::read(t).text(), t);
        }
        assert_eq!(Page::read("a\n\n  \n").text(), "a");
    }

    #[test]
    fn enter_splits_text_and_continues_lists() {
        assert_eq!(enter("ab|cd"), "ab\n|cd");
        assert_eq!(enter("|abc"), "\n|abc");
        assert_eq!(enter("- a|b"), "- a\n- |b");
        assert_eq!(enter("  * a|"), "  * a\n  * |");
        assert_eq!(enter("> a|"), "> a\n> |");
        assert_eq!(enter("## Tiêu đề|"), "## Tiêu đề\n|");
        assert_eq!(enter("- [x] a|"), "- [x] a\n- [ ] |");
    }

    #[test]
    fn enter_renumbers_what_follows() {
        assert_eq!(enter("1. a|\n2. b\n3. c"), "1. a\n2. |\n3. b\n4. c");
        assert_eq!(enter("1. |a"), "1. \n2. |a");
    }

    #[test]
    fn enter_on_an_empty_item_steps_out_of_the_list() {
        assert_eq!(enter("- a\n  - |"), "- a\n- |");
        assert_eq!(enter("- a\n- |"), "- a\n|");
        assert_eq!(enter("- [ ] | ^ab1"), "|");
        assert_eq!(enter("> |"), "|");
    }

    #[test]
    fn a_subtask_keeps_its_record_with_its_words() {
        assert_eq!(enter("- [ ] Gọi quán|  ^ab1"), "- [ ] Gọi quán ^ab1\n- [ ] | ");
        assert_eq!(enter("- [x] |Gọi quán ^ab1"), "- [ ] \n- [x] |Gọi quán ^ab1");
        assert_eq!(enter("- [ ] Gọi| quán ^ab1"), "- [ ] Gọi ^ab1\n- [ ] | quán");
        assert_eq!(back("- [ ] a ^ab1\n|b"), Some("- [ ] a|b ^ab1".into()));
        assert_eq!(back("- [ ] |a ^ab1"), Some("|a".into()));
    }

    #[test]
    fn a_selection_is_replaced_by_enter() {
        let mut p = Page::read("- abcdef");
        let s = p.enter(0, 1, 4);
        assert_eq!(show(&p, &s), "- a\n- |ef");
    }

    #[test]
    fn backspace_peels_the_prefix_then_joins_lines() {
        assert_eq!(back("  - |a"), Some("- |a".into()));
        assert_eq!(back("- |a"), Some("|a".into()));
        assert_eq!(back("ab\n|cd"), Some("ab|cd".into()));
        assert_eq!(back("1. a\n2. |b\n3. c"), Some("1. a\n|b\n3. c".into()));
        assert_eq!(back("|ab"), None);
    }

    #[test]
    fn backspace_under_a_picture_never_eats_it() {
        assert_eq!(back("![x](wire)\n|b"), Some("![x](wire)\n|b".into()));
        assert_eq!(back("![x](wire)\n|\nb"), Some("![x](wire)\nb".into()));
    }

    #[test]
    fn delete_at_the_end_pulls_the_next_line_up() {
        let mut p = Page::read("- a\n- b\n![x](wire)");
        let s = p.delete(0).unwrap();
        assert_eq!(show(&p, &s), "- a|b\n![x](wire)");
        assert_eq!(p.delete(0), None);
    }

    #[test]
    fn tab_moves_list_items_only() {
        let mut p = Page::read("- a\n- b\nc");
        assert!(p.indent(1, false, 0, 0).is_some());
        assert_eq!(p.text(), "- a\n  - b\nc");
        p.indent(1, true, 0, 0);
        p.indent(1, true, 0, 0);
        assert_eq!(p.text(), "- a\n- b\nc");
        assert_eq!(p.indent(2, false, 0, 0), None);
        for _ in 0..5 {
            p.indent(0, false, 0, 0);
        }
        assert_eq!(p.rows[0].raw, "      - a");
    }

    #[test]
    fn marks_wrap_and_unwrap_the_selection() {
        let mut p = Page::read("- một hai ba");
        assert_eq!(p.wrap(0, 4, 7, "**"), Step::Go(1, 6, 9));
        assert_eq!(p.text(), "- một **hai** ba");
        assert_eq!(p.wrap(0, 6, 9, "**"), Step::Go(1, 4, 7));
        assert_eq!(p.text(), "- một hai ba");
        p.wrap(0, 0, 0, "**");
        assert_eq!(p.text(), "- ****một hai ba");
        p.leave(0);
        assert_eq!(p.text(), "- một hai ba");
    }

    #[test]
    fn tools_switch_the_kind_of_line_and_back() {
        let mut p = Page::read("Mua sơn");
        p.mark(Some(0), "todo", 0);
        assert_eq!(p.text(), "- [ ] Mua sơn");
        p.mark(Some(0), "head", 0);
        assert_eq!(p.text(), "## Mua sơn");
        p.mark(Some(0), "head", 0);
        assert_eq!(p.text(), "Mua sơn");
        let s = p.mark(None, "list", 0);
        assert_eq!(show(&p, &s), "Mua sơn\n- |");
    }

    #[test]
    fn typing_a_prefix_turns_the_line_into_that_kind() {
        assert_eq!(typed("|", "- |"), "- |");
        assert_eq!(typed("|abc", "## |abc"), "## |abc");
        assert_eq!(typed("|", "[] |"), "- [ ] |");
        assert_eq!(typed("  - |", "[] |"), "  - [ ] |");
        assert_eq!(typed("- |", "[ ] |"), "- [ ] |");
        assert_eq!(typed("- [ ]|", "a|"), "- [ ] a|");
    }

    #[test]
    fn pasted_lines_become_lines_and_the_caret_follows() {
        assert_eq!(typed("|", "a\n- b\nc|"), "a\n- b\nc|");
        assert_eq!(typed("|", "a\n- b|"), "a\n- b|");
        assert_eq!(typed("- [ ] x| ^ab1", "x\ny|"), "- [ ] x ^ab1\ny|");
        assert_eq!(typed("a|b", "a\n|b"), "a\n|b");
    }

    #[test]
    fn letters_above_the_basic_plane_count_as_the_browser_counts() {
        assert_eq!(enter("a😀|b"), "a😀\n|b");
        assert_eq!(cut("a😀b", 3), ("a😀", "b"));
    }

    #[test]
    fn composing_never_changes_the_kind_of_line() {
        let mut p = Page::read("- [ ] a ^ab1");
        p.compose(0, "- viê");
        assert_eq!(p.rows[0].raw, "- [ ] - viê ^ab1");
        assert_eq!(p.rows[0].line.body, "- viê");
    }

    #[test]
    fn a_picture_goes_under_the_line_being_typed() {
        let mut p = Page::read("a\nb");
        assert_eq!(p.insert(Some(0), "![x](1)".into()).0, Step::Close);
        assert_eq!(p.text(), "a\n![x](1)\nb");
        let s = p.insert(None, "![y](2)".into()).0;
        assert_eq!(show(&p, &s), "a\n![x](1)\nb\n![y](2)\n|");
        let mut p = Page::read("");
        let s = p.insert(None, "![y](2)".into()).0;
        assert_eq!(show(&p, &s), "![y](2)\n|");
    }

    #[test]
    fn ticking_touches_only_the_box() {
        let mut p = Page::read("  - [ ] [x] lạ ^ab1");
        p.tick(0);
        assert_eq!(p.text(), "  - [x] [x] lạ ^ab1");
        p.tick(0);
        assert_eq!(p.text(), "  - [ ] [x] lạ ^ab1");
    }

    #[test]
    fn saved_ids_reach_their_lines_without_touching_newer_words() {
        let mut p = Page::read("- [ ] Gọi \n- [ ] Mua");
        let sent = Sent { text: p.text(), keys: p.keys() };
        // Gõ tiếp trước khi kho dữ liệu trả lời, và thêm một dòng ở trên.
        p.typed(0, "Gọi quán", 8);
        p.add(0, "mới".into());
        let typing = Some(p.rows[1].key);
        assert!(same(&sent.text, "- [ ] Gọi ^a1\n- [ ] Mua ^b2"));
        p.adopt(&sent, "- [ ] Gọi ^a1\n- [ ] Mua ^b2", typing);
        assert_eq!(p.text(), "mới\n- [ ] Gọi quán ^a1\n- [ ] Mua ^b2");
    }

    #[test]
    fn a_trailing_space_being_typed_is_kept() {
        let mut p = Page::read("- [ ] Gọi ");
        let sent = Sent { text: p.text(), keys: p.keys() };
        p.adopt(&sent, "- [ ] Gọi ^a1", Some(1));
        assert_eq!(p.rows[0].line.body, "Gọi ");
        assert_eq!(p.rows[0].line.tail, " ^a1");
    }

    fn merged(base: &str, mine: &str, theirs: &str) -> String {
        let mut p = Page::read(mine);
        p.merge(base, theirs);
        p.text()
    }

    #[test]
    fn edits_from_elsewhere_join_the_page_being_typed() {
        assert_eq!(merged("a\n- [ ] b ^1", "a!\n- [ ] b ^1", "a\n- [x] b ^1"), "a!\n- [x] b ^1");
        assert_eq!(merged("a\nb", "a\nb!", "a\nb\n- [ ] c ^9"), "a\nb!\n- [ ] c ^9");
        assert_eq!(merged("a\nb\nc", "a\nb\nc", "a\nc"), "a\nc");
        assert_eq!(merged("a\nb", "a\nm\nb", "a\nb!"), "a\nm\nb!");
        assert_eq!(merged("", "x", ""), "x");
        assert_eq!(merged("a", "a", ""), "");
    }

    #[test]
    fn when_both_sides_change_a_line_the_typed_one_stays() {
        assert_eq!(merged("a\nb", "a1\nb", "a2\nb"), "a1\nb");
        assert_eq!(merged("a", "a1", "a2\n- [ ] mới ^9"), "a1\n- [ ] mới ^9");
        assert_eq!(merged("a", "a\nm", "a\n- [ ] t ^9"), "a\nm\n- [ ] t ^9");
    }

    #[test]
    fn a_repeating_sub_task_brings_and_takes_its_next_line() {
        let (open, ticked) = ("- [ ] a ^1\n- [ ] b ^2", "- [x] a ^1\n- [ ] b ^2");
        assert_eq!(merged(open, ticked, "- [x] a ^1\n- [ ] a ^9\n- [ ] b ^2"), "- [x] a ^1\n- [ ] a ^9\n- [ ] b ^2");
        assert_eq!(merged("- [x] a ^1\n- [ ] a ^9\n- [ ] b ^2", "- [ ] a ^1\n- [ ] a ^9\n- [ ] b ^2", open), open);
        // Dòng mình vừa sửa thì không mất theo.
        assert_eq!(merged("- [x] a ^1\n- [ ] a ^9", "- [ ] a ^1\n- [ ] a mới ^9", "- [ ] a ^1"), "- [ ] a ^1\n- [ ] a mới ^9");
    }

    #[test]
    fn a_line_knows_its_sub_task_once_it_is_saved() {
        let mut p = Page::read("- [ ] Gọi\nchữ");
        let (keys, sent) = (p.keys(), Sent { text: p.text(), keys: p.keys() });
        assert_eq!(p.sub(keys[0]), None);
        p.adopt(&sent, "- [ ] Gọi ^a1\nchữ", None);
        assert_eq!((p.sub(keys[0]), p.sub(keys[1])), (Some("a1".into()), None));
    }

    #[test]
    fn lines_changed_from_elsewhere_keep_their_key() {
        let mut p = Page::read("a\n- [ ] b ^1\nc");
        let keys = p.keys();
        p.merge("a\n- [ ] b ^1\nc", "a\n- [x] b ^1\nc");
        assert_eq!(p.keys(), keys);
        p.merge("a\n- [x] b ^1\nc", "mới\na\n- [x] b ^1\nc");
        assert_eq!(p.keys()[1..], keys);
    }
}
