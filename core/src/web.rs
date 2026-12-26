//! Địa chỉ mở được bên ngoài app: trang web, thư, số điện thoại.

use crate::fmt::fold;
use crate::model::Pair;
use crate::note;

/// Những loại địa chỉ app chịu đưa cho máy mở. Loại khác có thể chạy một chương trình, mà chữ trong ghi chú thì ở đâu tới
/// cũng được.
const SCHEMES: [&str; 4] = ["https", "http", "mailto", "tel"];

pub fn may_open(address: &str) -> bool {
    address.split_once(':').is_some_and(|(scheme, rest)| !rest.is_empty() && SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()))
}

/// Một dòng liên hệ ở đầu trang Main: chữ hiện ra, và địa chỉ để bấm vào. Người dùng gõ sao cũng được: đủ `https://`, thiếu
/// `https://`, hoặc `[tên](địa chỉ)` như trong Markdown. Dòng không phải địa chỉ, như nơi ở, thì chỉ có chữ.
pub fn contact(p: &Pair) -> (String, Option<String>) {
    let words = if p.text.trim().is_empty() { p.name.trim() } else { p.text.trim() };
    let (shown, target) = note::link(words).unwrap_or((words, words));
    (shown.to_owned(), address(&p.name, target.trim()))
}

fn address(name: &str, s: &str) -> Option<String> {
    if may_open(s) {
        return Some(s.to_owned());
    }
    let digits: String = s.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
    let calls = ["dien thoai", "so dien thoai", "sdt", "phone", "mobile", "tel"].contains(&fold(name.trim()).as_str());
    if calls && digits.len() >= 8 {
        return Some(format!("tel:{digits}"));
    }
    if s.contains(char::is_whitespace) {
        return None;
    }
    match s.split_once('@') {
        Some((who, host)) if !who.is_empty() && !who.contains('/') => is_host(host).then(|| format!("mailto:{s}")),
        _ => is_host(s.split(['/', '?', '#']).next()?).then(|| format!("https://{s}")),
    }
}

/// `behance.net`, `www.a.com.vn`. Đuôi phải viết thường, để "TP.HCM" không thành một trang web.
fn is_host(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    let named = parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    let last = parts.last().copied().unwrap_or_default();
    parts.len() > 1 && named && last.len() > 1 && last.chars().all(|c| c.is_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(name: &str, text: &str) -> Option<String> {
        contact(&Pair { name: name.into(), text: text.into() }).1
    }

    #[test]
    fn a_contact_line_opens_however_it_was_typed() {
        assert_eq!(at("Web", "https://example.com/a").as_deref(), Some("https://example.com/a"));
        assert_eq!(at("Behance", "behance.net/an").as_deref(), Some("https://behance.net/an"));
        assert_eq!(at("Blog", "medium.com/@an").as_deref(), Some("https://medium.com/@an"));
        assert_eq!(at("https://example.com", "").as_deref(), Some("https://example.com"));
        assert_eq!(at("Email", "ban@example.com").as_deref(), Some("mailto:ban@example.com"));
        assert_eq!(at("Điện thoại", "0900 000 000").as_deref(), Some("tel:0900000000"));
        let github = Pair { name: "[GitHub](https://github.com/an)".into(), text: String::new() };
        assert_eq!(contact(&github), ("GitHub".into(), Some("https://github.com/an".into())));
    }

    #[test]
    fn plain_words_and_programs_are_not_links() {
        for (name, text) in [("Nơi ở", "TP.HCM"), ("Nơi ở", "Hà Nội"), ("Năm", "2019 2023"), ("X", "@an"), ("Tên", ""), ("", "")] {
            assert_eq!(at(name, text), None, "{name} {text}");
        }
        assert!(!may_open("file:///C:/a.exe") && !may_open("ms-settings:") && !may_open("javascript:1") && !may_open("https:"));
        assert!(may_open("HTTPS://example.com") && may_open("tel:113"));
    }
}
