//! Tách một câu tiếng Việt thành từng từ để so khớp mà không nhầm vì dấu.

use blitz_core::fmt::fold;
use unicode_normalization::UnicodeNormalization;

pub(crate) struct Word {
    /// Đúng như người dùng gõ, kể cả dấu câu dính vào.
    pub raw: String,
    /// Viết thường, bỏ dấu câu ở hai đầu.
    pub low: String,
    bare: String,
    pub capital: bool,
    /// Có dấu câu ngay trước hoặc ngay sau từ này.
    pub opens: bool,
    pub shuts: bool,
}

pub(crate) struct Words {
    pub list: Vec<Word>,
    /// Cả câu gõ không dấu. Câu đã có dấu thì từ không dấu trong đó là cố ý, nên "gap" không phải "gấp".
    pub plain: bool,
}

impl Words {
    pub fn of(text: &str) -> Self {
        let text: String = text.nfc().collect();
        let list = text
            .split_whitespace()
            .map(|raw| {
                let core = raw.trim_matches(|c: char| !c.is_alphanumeric());
                Word {
                    low: core.to_lowercase(),
                    bare: fold(core),
                    capital: core.chars().next().is_some_and(char::is_uppercase),
                    opens: !raw.starts_with(|c: char| c.is_alphanumeric()),
                    shuts: !raw.ends_with(|c: char| c.is_alphanumeric()),
                    raw: raw.to_owned(),
                }
            })
            .collect();
        Self { list, plain: fold(&text) == text.to_lowercase() }
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn low(&self, i: usize) -> &str {
        self.list.get(i).map_or("", |w| &w.low)
    }

    pub fn is(&self, i: usize, word: &str) -> bool {
        self.list.get(i).is_some_and(|w| if self.plain { w.bare == fold(word) } else { w.low == word })
    }

    pub fn one_of(&self, i: usize, words: &str) -> bool {
        words.split_whitespace().any(|w| self.is(i, w))
    }

    /// Cụm từ `phrase` bắt đầu ở `i` thì dài mấy từ. Có dấu câu chen giữa thì không còn là một cụm.
    pub fn phrase(&self, i: usize, phrase: &str) -> Option<usize> {
        let mut n = 0;
        for word in phrase.split_whitespace() {
            if !self.is(i + n, word) || (n > 0 && self.broken(i + n)) {
                return None;
            }
            n += 1;
        }
        Some(n)
    }

    /// Cụm đầu tiên khớp, nên cụm dài phải đứng trước.
    pub fn first_of(&self, i: usize, phrases: &[&str]) -> Option<usize> {
        phrases.iter().find_map(|p| self.phrase(i, p))
    }

    /// Có dấu câu giữa từ này và từ ngay trước.
    pub fn broken(&self, i: usize) -> bool {
        i == 0 || self.list.get(i).is_none_or(|w| w.opens) || self.list[i - 1].shuts
    }

    /// Đọc một số viết bằng chữ số hoặc bằng chữ, tới 59.
    pub fn number(&self, i: usize) -> Option<(usize, u32)> {
        let w = self.list.get(i)?;
        if !w.low.is_empty() && w.low.len() <= 3 && w.low.bytes().all(|b| b.is_ascii_digit()) {
            return Some((1, w.low.parse().ok()?));
        }
        let next = |n: usize| (!self.broken(i + n)).then(|| self.digit(i + n)).flatten();
        if self.is(i, "mười") {
            return Some(next(1).map_or((1, 10), |d| (2, 10 + d)));
        }
        let d = self.digit(i)?;
        if self.is(i + 1, "mươi") && !self.broken(i + 1) {
            return Some(next(2).map_or((2, d * 10), |e| (3, d * 10 + e)));
        }
        Some((1, d))
    }

    fn digit(&self, i: usize) -> Option<u32> {
        const NAMES: [(&str, u32); 13] = [
            ("một", 1),
            ("mốt", 1),
            ("hai", 2),
            ("ba", 3),
            ("bốn", 4),
            ("năm", 5),
            ("lăm", 5),
            ("sáu", 6),
            ("bảy", 7),
            ("bẩy", 7),
            ("tám", 8),
            ("chín", 9),
            ("tư", 4),
        ];
        NAMES.iter().find(|(name, _)| self.is(i, name)).map(|(_, n)| *n)
    }
}

/// Câu này có nói tới hạn chót không. App chỉ được điền Deadline khi có.
pub(crate) fn says_deadline(w: &Words) -> bool {
    const NOT_A_DEADLINE: &str = "gia vô giới ngắn dài trung quyền thời";
    (0..w.len()).any(|i| {
        let due = w.is(i, "hạn") && !(i > 0 && w.one_of(i - 1, NOT_A_DEADLINE)) && !w.one_of(i + 1, "chế hán hẹp");
        let must = w.is(i, "phải") && (1..=3).any(|n| w.one_of(i + n, "nộp xong gửi trả đóng hoàn"));
        due || must || w.is(i, "deadline") || w.first_of(i, &["chậm nhất", "muộn nhất", "trễ nhất", "due", "no later than"]).is_some()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_matter_only_when_the_sentence_has_them() {
        assert!(Words::of("nop bao cao gap").is(3, "gấp"));
        assert!(!Words::of("nộp báo cáo gap").is(3, "gấp"));
        assert!(!Words::of("gặp khách").is(0, "gấp"));
        // bàn phím Windows gõ dấu thành ký tự rời
        assert!(Words::of("ga\u{0302}\u{0301}p").is(0, "gấp"));
    }

    #[test]
    fn numbers_are_read_in_words_and_digits() {
        let n = |s: &str| Words::of(s).number(0);
        assert_eq!(n("ba giờ"), Some((1, 3)));
        assert_eq!(n("mười lăm phút"), Some((2, 15)));
        assert_eq!(n("hai mươi giờ"), Some((2, 20)));
        assert_eq!(n("ba mươi lăm phút"), Some((3, 35)));
        assert_eq!(n("45 phút"), Some((1, 45)));
        assert_eq!(n("bàn"), None);
    }

    #[test]
    fn only_some_sentences_speak_of_a_deadline() {
        for yes in ["nộp thuế hạn 30/12", "chậm nhất thứ sáu", "bài này phải nộp thứ hai", "nop thue han 30/12"] {
            assert!(says_deadline(&Words::of(yes)), "{yes}");
        }
        for no in ["họp thứ sáu", "gia hạn hợp đồng", "giới hạn chi tiêu", "hạn chế cà phê", "phải gọi mẹ", "gọi trước cho Nam"] {
            assert!(!says_deadline(&Words::of(no)), "{no}");
        }
    }
}
