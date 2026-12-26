//! Mô tả của Task: Markdown, đọc theo từng dòng.
//!
//! Sub-task nằm ngay trong mô tả: dòng `- [ ] Gửi quán xem thử ^ab12` là Sub-task có id `ab12`. Bản ghi của
//! Sub-task là gốc; dòng chữ là hình của nó trên trang. Mỗi lần mô tả được lưu, [`crate::act`] so hai bên và
//! sửa cho khớp, nên người dùng chỉ việc gõ như một trang Markdown bình thường.

use crate::model::Id;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineKind {
    Text,
    Head(u8),
    Dot,
    Num(u32),
    /// Sub-task. `id` trống khi dòng vừa được gõ, chưa lưu.
    Todo { done: bool, id: Option<Id> },
    Quote,
    /// `![tên](nguồn)`. Nguồn là `media:<id>` hoặc `file:<id project>/<đường dẫn>`.
    Image { src: String },
    /// `[[tên|LOẠI|đích]]`. Đích là `media:<id>`, `board:<id>`, `file:...` hoặc một địa chỉ web.
    File { label: String, target: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub kind: LineKind,
    /// Phần đầu dòng làm nên kiểu dòng, như `- [ ] `. Ghép `pre + body + tail` thì ra lại đúng dòng gốc.
    pub pre: String,
    pub body: String,
    /// Phần đuôi ẩn với người dùng: ` ^id` của Sub-task, hoặc nguồn của ảnh và file.
    pub tail: String,
    /// Thụt vào mấy nấc, tối đa 3.
    pub deep: u8,
}

impl Line {
    pub fn raw(&self) -> String {
        format!("{}{}{}", self.pre, self.body, self.tail)
    }

    /// Dòng có chữ để gõ vào, khác với ảnh và file.
    pub fn can_type(&self) -> bool {
        !matches!(self.kind, LineKind::Image { .. } | LineKind::File { .. })
    }
}

pub fn parse(note: &str) -> Vec<Line> {
    note.split('\n').map(parse_line).collect()
}

pub fn parse_line(raw: &str) -> Line {
    let plain = |kind, pre: &str, deep| Line {
        kind,
        pre: pre.to_owned(),
        body: raw[pre.len()..].to_owned(),
        tail: String::new(),
        deep,
    };
    // Ảnh và file cũng phải ghép lại được: mỗi lần lưu mô tả là một lần ghép.
    let block = |kind, open: &str, name: &str| Line {
        kind,
        pre: open.to_owned(),
        body: name.to_owned(),
        tail: raw[open.len() + name.len()..].to_owned(),
        deep: 0,
    };
    let whole = raw.trim_end();
    if let Some((label, src)) = whole.strip_prefix("![").and_then(|s| s.strip_suffix(')')).and_then(|s| s.split_once("](")) {
        return block(LineKind::Image { src: src.into() }, "![", label);
    }
    if let Some(inner) = whole.strip_prefix("[[").and_then(|s| s.strip_suffix("]]")) {
        let mut parts = inner.splitn(3, '|');
        let name = parts.next().unwrap_or_default();
        if let Some(label) = parts.next() {
            let target = parts.next().unwrap_or_default().to_owned();
            return block(LineKind::File { label: label.into(), target }, "[[", name);
        }
    }
    let indent = raw.len() - raw.trim_start().len();
    let deep = (indent / 2).min(3) as u8;
    let rest = &raw[indent..];
    if let Some(after) = rest.strip_prefix("- ").or_else(|| rest.strip_prefix("* ")) {
        let mark = after.trim_start();
        let bytes = mark.as_bytes();
        let boxed = bytes.len() >= 3 && bytes[0] == b'[' && bytes[2] == b']' && matches!(bytes[1], b' ' | b'x' | b'X');
        if boxed && (mark.len() == 3 || mark.as_bytes()[3] == b' ') {
            let end = raw.len() - mark.len() + mark.len().min(4);
            let (body, tail, id) = split_id(&raw[end..]);
            return Line { kind: LineKind::Todo { done: bytes[1] != b' ', id }, pre: raw[..end].into(), body, tail, deep };
        }
        return plain(LineKind::Dot, &raw[..indent + 2], deep);
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=6).contains(&digits) && rest[digits..].starts_with(". ") {
        let n = rest[..digits].parse().unwrap_or(1);
        return plain(LineKind::Num(n), &raw[..indent + digits + 2], deep);
    }
    let hashes = raw.bytes().take_while(|b| *b == b'#').count();
    if (1..=3).contains(&hashes) && raw[hashes..].starts_with(' ') {
        return plain(LineKind::Head(hashes as u8), &raw[..hashes + 1], 0);
    }
    if raw.starts_with("> ") {
        return plain(LineKind::Quote, &raw[..2], 0);
    }
    plain(LineKind::Text, "", 0)
}

fn split_id(s: &str) -> (String, String, Option<Id>) {
    if let Some(at) = s.rfind(" ^") {
        let id = s[at + 2..].trim_end();
        if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return (s[..at].to_owned(), s[at..].to_owned(), Some(id.to_owned()));
        }
    }
    (s.to_owned(), String::new(), None)
}

/// Một dòng Sub-task đúng dạng, giữ nguyên độ thụt của `like` nếu có.
pub fn todo_line(like: Option<&Line>, done: bool, title: &str, id: &str) -> String {
    let indent = like.map(|l| &l.pre[..l.pre.len() - l.pre.trim_start().len()]).unwrap_or("");
    format!("{indent}- [{}] {} ^{id}", if done { 'x' } else { ' ' }, title.trim())
}

/// Ảnh đầu tiên trong mô tả, dùng làm ảnh bìa của thẻ.
pub fn cover(note: &str) -> Option<String> {
    parse(note).into_iter().find_map(|l| match l.kind {
        LineKind::Image { src } => Some(src),
        _ => None,
    })
}

/// Có gì đáng đọc ngoài Sub-task và ảnh không, để thẻ hiện dấu "có ghi chú".
pub fn has_text(note: &str) -> bool {
    parse(note).iter().any(|l| {
        !l.body.trim().is_empty() && !matches!(l.kind, LineKind::Todo { .. } | LineKind::Image { .. })
    })
}

/// Một đoạn chữ cùng kiểu trong dòng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Plain,
    Bold,
    Italic,
    Code,
    Strike,
    Link,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    /// Vị trí của đoạn này trong chữ gốc, tính theo đơn vị UTF-16 như con trỏ của trình duyệt.
    pub at: usize,
    pub look: Look,
    /// Địa chỉ, chỉ có với [`Look::Link`].
    pub href: String,
}

/// Tách một dòng thành các đoạn đậm, nghiêng, mã, gạch, liên kết.
pub fn runs(body: &str) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    let (mut i, mut start, mut units) = (0, 0, 0);
    let utf16 = |s: &str| s.chars().map(char::len_utf16).sum::<usize>();
    let mut push = |text: &str, at: usize, look: Look, href: &str| {
        if !text.is_empty() {
            out.push(Run { text: text.into(), at, look, href: href.into() });
        }
    };
    while i < body.len() {
        let rest = &body[i..];
        // (đánh dấu mở, độ dài cả đoạn, chữ bên trong, kiểu, địa chỉ)
        let hit = pair(rest, "**").map(|t| (2, t.len() + 4, t, Look::Bold, ""))
            .or_else(|| pair(rest, "~~").map(|t| (2, t.len() + 4, t, Look::Strike, "")))
            .or_else(|| pair(rest, "`").map(|t| (1, t.len() + 2, t, Look::Code, "")))
            .or_else(|| pair(rest, "*").filter(|t| !t.starts_with([' ', '*'])).map(|t| (1, t.len() + 2, t, Look::Italic, "")))
            .or_else(|| link(rest).map(|(t, h)| (1, t.len() + h.len() + 4, t, Look::Link, h)))
            .or_else(|| bare_link(rest).map(|h| (0, h.len(), h, Look::Link, h)));
        match hit {
            Some((open, len, text, look, href)) => {
                push(&body[start..i], units - utf16(&body[start..i]), Look::Plain, "");
                push(text, units + open, look, href);
                units += utf16(&rest[..len]);
                i += len;
                start = i;
            }
            None => {
                let c = rest.chars().next().expect("còn chữ");
                i += c.len_utf8();
                units += c.len_utf16();
            }
        }
    }
    push(&body[start..], units - utf16(&body[start..]), Look::Plain, "");
    out
}

fn pair<'a>(s: &'a str, mark: &str) -> Option<&'a str> {
    let inner = s.strip_prefix(mark)?;
    let end = inner.find(mark)?;
    (end > 0).then(|| &inner[..end])
}

/// `[chữ](địa chỉ)` đứng ngay ở đầu.
pub(crate) fn link(s: &str) -> Option<(&str, &str)> {
    let (text, rest) = s.strip_prefix('[')?.split_once("](")?;
    let end = rest.find(')')?;
    (!text.is_empty() && !text.contains(']')).then(|| (text, &rest[..end]))
}

fn bare_link(s: &str) -> Option<&str> {
    (s.starts_with("https://") || s.starts_with("http://"))
        .then(|| s.split(char::is_whitespace).next().unwrap_or(s))
}

/// Kiểu của một dòng xem trước.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    #[default]
    Text,
    Head,
    Dot,
    /// Sub-task chưa làm, và đã làm.
    Open,
    Done,
}

/// Một dòng của bản xem trước trên thẻ: chữ đã bỏ ký hiệu Markdown.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Peek {
    pub text: String,
    pub mark: Mark,
}

/// `most` dòng đầu có chữ của mô tả, để thẻ ghi chú cho xem mà không phải mở ra. Ảnh và file không tính là dòng.
pub fn peek(note: &str, most: usize) -> Vec<Peek> {
    let show = |l: Line| {
        let text = words(&l.body).trim().to_owned();
        let (text, mark) = match l.kind {
            LineKind::Head(_) => (text, Mark::Head),
            LineKind::Dot => (text, Mark::Dot),
            LineKind::Todo { done, .. } => (text, if done { Mark::Done } else { Mark::Open }),
            LineKind::Num(n) if !text.is_empty() => (format!("{n}. {text}"), Mark::Text),
            _ => (text, Mark::Text),
        };
        Peek { text, mark }
    };
    parse(note).into_iter().filter(Line::can_type).map(show).filter(|p| !p.text.is_empty()).take(most).collect()
}

/// Chữ của một dòng, không còn dấu đậm, nghiêng, mã, gạch và liên kết.
fn words(body: &str) -> String {
    runs(body).into_iter().map(|r| r.text).collect()
}

/// Bỏ hết ký hiệu Markdown, để làm bản xem trước hoặc gửi cho AI.
pub fn plain_text(note: &str) -> String {
    parse(note)
        .iter()
        .filter(|l| l.can_type())
        .map(|l| words(&l.body))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_can_be_put_back_together() {
        for raw in ["", "chữ", "# Tựa", "- [ ] Mua sữa", "- [x] Xong ^ab12", "  - [ ] Con ^c1", "- gạch", "12. Mười hai", "> trích", "-[ ] sai", "- [ ]", "#thẻ", "![Bàn cũ](media:m1)", "![](media:m1) ", "[[Báo giá|PDF|media:m9]]", "[[Báo giá|PDF]]"] {
            assert_eq!(parse_line(raw).raw(), raw, "{raw:?}");
        }
    }

    #[test]
    fn sub_tasks_hide_their_id() {
        let l = parse_line("  - [x] Gửi quán xem thử ^ab12");
        assert_eq!(l.kind, LineKind::Todo { done: true, id: Some("ab12".into()) });
        assert_eq!((l.body.as_str(), l.deep), ("Gửi quán xem thử", 1));
        assert_eq!(todo_line(Some(&l), false, "Tên mới", "ab12"), "  - [ ] Tên mới ^ab12");
    }

    #[test]
    fn images_and_files_are_blocks() {
        assert_eq!(cover("mở đầu\n![Bàn](media:m1)\n![Hai](media:m2)"), Some("media:m1".into()));
        let f = parse_line("[[Báo giá v2|PDF|media:m9]]");
        assert_eq!(f.kind, LineKind::File { label: "PDF".into(), target: "media:m9".into() });
        assert_eq!(f.body, "Báo giá v2");
    }

    #[test]
    fn runs_know_where_they_came_from() {
        let r = runs("Có **ba** hướng, xem https://a.vn nhé");
        let looks: Vec<_> = r.iter().map(|r| (r.text.as_str(), r.at, r.look)).collect();
        assert_eq!(
            looks,
            [("Có ", 0, Look::Plain), ("ba", 5, Look::Bold), (" hướng, xem ", 9, Look::Plain), ("https://a.vn", 21, Look::Link), (" nhé", 33, Look::Plain)]
        );
        assert_eq!(runs("2 * 3 * 4").len(), 1);
        assert_eq!(runs("chưa **đóng").len(), 1);
    }

    #[test]
    fn the_preview_reads_lightly_and_keeps_its_boxes() {
        let note = "## Đồ đi **Đà Lạt**\n\n- [x] Áo *ấm* ^a1\n- [ ] Sạc\n- [ ] \n![Bàn](media:m1)\n- vé `QR`\n2. [Khách sạn](https://a.vn)\n3. \n> đi sớm";
        let line = |mark, text: &str| Peek { text: text.into(), mark };
        let all = [
            line(Mark::Head, "Đồ đi Đà Lạt"),
            line(Mark::Done, "Áo ấm"),
            line(Mark::Open, "Sạc"),
            line(Mark::Dot, "vé QR"),
            line(Mark::Text, "2. Khách sạn"),
            line(Mark::Text, "đi sớm"),
        ];
        assert_eq!(peek(note, 9), all);
        assert_eq!(peek(note, 2), all[..2]);
        assert!(peek("", 3).is_empty() && peek("![Bàn](media:m1)", 3).is_empty());
    }

    #[test]
    fn text_after_checkboxes_only_counts_as_note() {
        assert!(!has_text("- [ ] a ^x\n![b](media:c)"));
        assert!(has_text("- [ ] a ^x\nghi chú"));
    }
}
