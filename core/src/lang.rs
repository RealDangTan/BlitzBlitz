//! Ngôn ngữ của app. Câu tiếng Việt viết thẳng trong code và cũng là khóa để tra; bản tiếng Anh nằm ở `en.tsv`.
//! Câu nào chưa dịch thì hiện tiếng Việt. `node scripts/lang.mjs` kể ra những câu còn thiếu.
//!
//! Đổi ngôn ngữ thì giao diện tải lại trang, nên chữ không cần tự vẽ lại.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::{Display, Write};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Vi,
    En,
}

static ENGLISH: AtomicBool = AtomicBool::new(false);
static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

/// Nạp bảng dịch, mỗi dòng là `câu Việt<tab>câu Anh`. Nơi chạy app gọi một lần lúc mở. Bảng không nằm sẵn trong crate
/// này để thêm một câu dịch không phải dựng lại mọi crate.
pub fn load(table: &'static str) {
    TABLE.get_or_init(|| {
        let rows = table.lines().filter_map(|row| row.split_once('\t'));
        rows.map(|(vi, en)| (plain(vi), plain(en))).collect()
    });
}

/// Trong bảng, xuống dòng viết là `\n`.
fn plain(cell: &'static str) -> &'static str {
    if cell.contains("\\n") { cell.replace("\\n", "\n").leak() } else { cell }
}

pub fn set(lang: Lang) {
    ENGLISH.store(lang == Lang::En, Ordering::Relaxed);
}

/// Chưa nạp bảng dịch thì vẫn là tiếng Việt, để không có chuyện ngày giờ tiếng Anh đi với câu tiếng Việt.
pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed) && TABLE.get().is_some()
}

/// Câu này trong ngôn ngữ đang dùng. Gọi qua [`t!`](crate::t).
pub fn t(vi: &str) -> &str {
    if !english() {
        return vi;
    }
    TABLE.get().and_then(|all| all.get(vi)).copied().unwrap_or(vi)
}

/// Như [`t`], cho một từ có nhiều nghĩa: `key` là `từ@nơi dùng`. Gọi qua `t!("Lịch" @ "habit")`.
pub fn at<'a>(key: &str, vi: &'a str) -> &'a str {
    if !english() {
        return vi;
    }
    TABLE.get().and_then(|all| all.get(key)).copied().unwrap_or_else(|| t(vi))
}

/// Tên thứ và tên ngày khi đứng giữa câu: tiếng Việt viết thường, tiếng Anh vẫn viết hoa.
pub fn mid(name: &str) -> String {
    if english() { name.to_owned() } else { name.to_lowercase() }
}

/// Điền giá trị vào câu đã dịch. `{n}` tìm theo tên, `{}` lấy lần lượt, `{0}` lấy theo số thứ tự, và
/// `{n:task|tasks}` chọn chữ trước khi giá trị là 1.
pub fn fill(text: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    let mut turn = 0;
    while let Some(open) = rest.find('{') {
        let Some(shut) = rest[open..].find('}') else { break };
        out.push_str(&rest[..open]);
        let (name, forms) = match rest[open + 1..open + shut].split_once(':') {
            Some((name, forms)) => (name, forms.split_once('|')),
            None => (&rest[open + 1..open + shut], None),
        };
        let value = if name.is_empty() {
            turn += 1;
            args.get(turn - 1)
        } else if let Ok(n) = name.parse::<usize>() {
            args.get(n)
        } else {
            args.iter().find(|(key, _)| *key == name)
        };
        match (value, forms) {
            (Some((_, v)), Some((one, many))) => out.push_str(if v.to_string() == "1" { one } else { many }),
            (Some((_, v)), None) => {
                let _ = write!(out, "{v}");
            }
            (None, _) => out.push_str(&rest[open..=open + shut]),
        }
        rest = &rest[open + shut + 1..];
    }
    out + rest
}

/// Chữ hiện cho người dùng, viết bằng tiếng Việt: `t!("Đã lưu")`, hoặc `t!("Còn {n} việc", n)` khi có giá trị để điền.
/// Mọi giá trị đều phải kể ra ở sau câu, cả những giá trị gọi bằng tên. Một từ Việt cần hai từ Anh khác nhau thì thêm
/// nơi dùng: `t!("Lịch" @ "habit")`.
#[macro_export]
macro_rules! t {
    ($vi:literal @ $place:literal) => { $crate::lang::at(concat!($vi, "@", $place), $vi) };
    ($vi:literal, $($v:expr),+ $(,)?) => {
        $crate::lang::fill($crate::lang::t($vi), &[$((stringify!($v), &$v as &dyn ::core::fmt::Display)),+])
    };
    ($vi:expr) => { $crate::lang::t($vi) };
}

/// Đánh dấu một câu trong `const` để bảng dịch biết tới nó. Nơi dùng thì gọi `t!(TÊN)`.
#[macro_export]
macro_rules! vi {
    ($vi:literal) => { $vi };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_go_where_the_sentence_wants_them() {
        let args: &[(&str, &dyn Display)] = &[("a.len()", &2), ("name", &"Hà")];
        assert_eq!(fill("{name} có {} việc", args), "Hà có 2 việc");
        assert_eq!(fill("{0} {0:task|tasks} for {name}", args), "2 tasks for Hà");
        assert_eq!(fill("{} {0:task|tasks}", &[("n", &1)]), "1 task");
        assert_eq!(fill("{lạ} {", args), "{lạ} {");
    }

    #[test]
    fn values_are_not_read_as_sentences() {
        assert_eq!(fill("{a}{b}", &[("a", &"{b}"), ("b", &1)]), "{b}1");
    }

    #[test]
    fn vietnamese_needs_no_table() {
        let n = 3;
        assert_eq!(t!("Còn {n} việc", n), "Còn 3 việc");
        assert_eq!(t!("Đã lưu"), "Đã lưu");
    }
}
