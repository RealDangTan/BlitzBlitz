//! Chép lời trong lúc người dùng còn đang nói. Máy chủ chỉ nhận từng file, không nhận luồng tiếng, nên app tự gửi: cứ có
//! lời mới là gửi lại đoạn đang nói dở, và chữ của lần sau thay chữ của lần trước.
use super::mic::{Marks, Mic};
use blitz_core::wire::Oops;
use std::ops::Range;

/// Ngừng nói chừng này giây là một chỗ nghỉ hơi: gửi luôn, chữ sẽ đúng hơn là cắt giữa câu.
const REST: f64 = 0.4;
/// Nói liền một mạch thì cứ chừng này giây lời mới lại gửi một lần.
const EACH: f64 = 2.0;
/// Đoạn dài hơn chừng này giây thì chốt chữ ở chỗ nghỉ hơi, để đoạn gửi đi luôn ngắn.
const LONG: f64 = 12.0;
/// Giữ lại chừng này giây im lặng trước lời đầu tiên.
const LEAD: f64 = 1.0;

/// Các khoảng thời gian ở trên, đổi ra số mẫu của micro đang mở.
#[derive(Clone, Copy)]
struct Pace {
    rest: usize,
    each: usize,
    long: usize,
    lead: usize,
}

/// Đã nói xong thì phải làm gì tiếp để có đủ chữ.
#[derive(Debug, PartialEq, Eq)]
enum Left {
    /// Mọi lời đều đã có chữ.
    Nothing,
    /// Đoạn đang gửi có đủ những lời còn thiếu.
    Wait,
    Send(Range<usize>),
}

/// Đã chép được tới đâu. Mọi mốc là số mẫu tính từ lúc mở micro.
#[derive(Default)]
struct Track {
    /// Chữ đã chốt, của mọi thứ trước `from`.
    done: String,
    from: usize,
    /// Chữ của đoạn từ `from` tới `seen`. Lần gửi sau nghe lại đoạn này cùng lời mới, nên nó còn đổi.
    tail: String,
    seen: usize,
    /// Đoạn đang gửi dừng ở đâu, và đó có phải chỗ nghỉ hơi không.
    sent: Option<(usize, bool)>,
}

impl Track {
    fn send(&mut self, end: usize, rest: bool) -> Range<usize> {
        self.sent = Some((end, rest));
        self.from..end
    }

    /// Đoạn cần gửi ngay bây giờ, nếu có. Mỗi lúc chỉ một đoạn đang gửi.
    fn next(&mut self, m: Marks, pace: Pace) -> Option<Range<usize>> {
        if self.sent.is_some() {
            return None;
        }
        if self.tail.is_empty() && m.stir <= self.from {
            self.from = self.from.max(m.len.saturating_sub(pace.lead));
            self.seen = self.seen.max(self.from);
        }
        if m.loud <= self.seen {
            return None;
        }
        let rest = m.len - m.loud >= pace.rest;
        (rest || m.len - self.seen >= pace.each).then(|| self.send(m.len, rest))
    }

    /// Micro đã tắt. So bằng `stir`: thà gửi thừa một lần còn hơn mất mấy chữ nói nhỏ ở cuối câu.
    fn last(&mut self, m: Marks) -> Left {
        if m.stir <= self.seen {
            Left::Nothing
        } else if self.sent.is_some_and(|(end, _)| m.stir <= end) {
            Left::Wait
        } else {
            Left::Send(self.send(m.len, true))
        }
    }

    fn got(&mut self, text: &str, pace: Pace) {
        let Some((end, rest)) = self.sent.take() else { return };
        (self.tail, self.seen) = (text.trim().to_owned(), end);
        if rest && end - self.from > pace.long {
            self.done = join(&self.done, &self.tail);
            self.tail.clear();
            self.from = end;
        }
    }

    fn text(&self) -> String {
        join(&self.done, &self.tail)
    }
}

/// Nối hai đoạn chữ bằng một dấu cách.
pub(super) fn join(a: &str, b: &str) -> String {
    let (a, b) = (a.trim(), b.trim());
    if a.is_empty() || b.is_empty() { format!("{a}{b}") } else { format!("{a} {b}") }
}

/// Một đoạn tiếng gửi đi nghe. `end` để biết câu trả lời là của đoạn nào.
pub(super) struct Piece {
    pub end: usize,
    pub wav: Vec<u8>,
}

/// Đã nói xong, và chữ đang ở đâu.
pub(super) enum Rest {
    Ready(String),
    Wait,
    Send(Piece),
}

/// Câu trả lời cho một đoạn vừa về.
pub(super) enum Heard {
    /// Người dùng còn đang nói. Đây là chữ tới lúc này.
    SoFar(String),
    /// Đã đủ chữ. Có lỗi đi kèm là phần cuối không nghe được.
    Whole(String, Option<Oops>),
    /// Đoạn gửi lúc còn đang nói thì hỏng, mà người dùng đã nói xong: phải gửi lại.
    Again,
}

/// Một lượt nghe: micro đang mở và những gì đã chép được.
pub(super) struct Ear {
    mic: Mic,
    /// Chép dần trong lúc nói. Gói trên máy thì nghe một lần, lúc đã nói xong: có cả câu thì mới đoán đúng đang nói
    /// tiếng nào.
    live: bool,
    track: Track,
    /// Người dùng đã nói xong.
    ended: bool,
    /// Đã gửi trọn phần còn lại, nên hỏng nữa thì thôi.
    all: bool,
}

impl Ear {
    pub fn new(mic: Mic, live: bool) -> Ear {
        Ear { mic, live, track: Track::default(), ended: false, all: false }
    }

    fn pace(&self) -> Pace {
        let span = |seconds| self.mic.span(seconds);
        Pace { rest: span(REST), each: span(EACH), long: span(LONG), lead: span(LEAD) }
    }

    fn piece(&self, part: Range<usize>) -> Piece {
        Piece { end: part.end, wav: self.mic.cut(part) }
    }

    /// Đoạn cần gửi ngay bây giờ, nếu có.
    pub fn next(&mut self) -> Option<Piece> {
        if !self.live {
            return None;
        }
        let pace = self.pace();
        let part = self.track.next(self.mic.marks(), pace)?;
        Some(self.piece(part))
    }

    /// Tắt micro và cho biết còn phải làm gì để có đủ chữ.
    pub fn finish(&mut self) -> Rest {
        self.mic.stop();
        self.ended = true;
        match self.track.last(self.mic.marks()) {
            Left::Nothing => Rest::Ready(self.track.text()),
            Left::Wait => Rest::Wait,
            Left::Send(part) => {
                self.all = true;
                Rest::Send(self.piece(part))
            }
        }
    }

    /// Nhận câu trả lời của đoạn dừng ở `end`. `None` là đoạn đó đã bị một đoạn dài hơn thay.
    pub fn got(&mut self, end: usize, heard: Result<String, Oops>) -> Option<Heard> {
        if self.track.sent.is_none_or(|(sent, _)| sent != end) {
            return None;
        }
        let pace = self.pace();
        let trouble = match heard {
            Ok(text) => {
                self.track.got(&text, pace);
                None
            }
            Err(why) => {
                self.track.sent = None;
                // Mạng đang hỏng thì thôi gửi dần, đợi nói xong gửi một lần.
                self.live = false;
                Some(why)
            }
        };
        Some(match trouble {
            _ if !self.ended => Heard::SoFar(self.track.text()),
            Some(_) if !self.all => Heard::Again,
            trouble => Heard::Whole(self.track.text(), trouble),
        })
    }

    /// Tắt micro và lấy trọn đoạn đã thu, cho nơi chỉ nghe một lần.
    pub fn whole(self) -> Vec<u8> {
        self.mic.stop();
        self.mic.cut(0..self.mic.marks().len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Một giây là 10 mẫu, cho dễ đọc.
    const PACE: Pace = Pace { rest: 4, each: 20, long: 120, lead: 10 };

    fn at(len: usize, loud: usize) -> Marks {
        Marks { len, loud, stir: loud }
    }

    #[test]
    fn speech_is_sent_every_two_seconds_and_at_each_pause() {
        let mut t = Track::default();
        assert_eq!(t.next(at(15, 15), PACE), None);
        assert_eq!(t.next(at(20, 20), PACE), Some(0..20));
        // Đoạn trước chưa về thì chưa gửi đoạn sau.
        assert_eq!(t.next(at(45, 45), PACE), None);
        t.got(" Mai gọi ", PACE);
        assert_eq!(t.text(), "Mai gọi");
        assert_eq!(t.next(at(30, 26), PACE), Some(0..30));
        t.got("Mai gọi khách", PACE);
        assert_eq!(t.text(), "Mai gọi khách");
        // Im lặng thì không gửi gì thêm.
        assert_eq!(t.next(at(90, 26), PACE), None);
    }

    #[test]
    fn silence_before_the_first_word_is_not_sent() {
        let mut t = Track::default();
        assert_eq!(t.next(at(300, 0), PACE), None);
        assert_eq!(t.next(at(312, 308), PACE), Some(290..312));
    }

    #[test]
    fn a_long_talk_is_settled_at_a_pause_so_each_piece_stays_short() {
        let mut t = Track::default();
        assert_eq!(t.next(at(130, 130), PACE), Some(0..130));
        t.got("phần một", PACE);
        assert_eq!(t.next(at(140, 135), PACE), Some(0..140));
        t.got("Phần một.", PACE);
        assert_eq!(t.next(at(165, 161), PACE), Some(140..165));
        t.got("Phần hai", PACE);
        assert_eq!(t.text(), "Phần một. Phần hai");
    }

    #[test]
    fn the_end_waits_only_for_words_not_heard_yet() {
        let mut t = Track::default();
        assert_eq!(t.last(at(50, 0)), Left::Nothing);
        t.next(at(30, 26), PACE).unwrap();
        assert_eq!(t.last(at(40, 26)), Left::Wait);
        t.got("Mai gọi khách", PACE);
        assert_eq!(t.last(at(40, 26)), Left::Nothing);
        // Lời nói nhỏ, chưa đủ to để gửi dần, vẫn được nghe ở lần cuối.
        assert_eq!(t.last(Marks { len: 40, loud: 26, stir: 38 }), Left::Send(0..40));
    }

    #[test]
    fn pieces_are_joined_with_one_space() {
        assert_eq!((join("", " a "), join("a ", ""), join("a", "b")), ("a".into(), "a".into(), "a b".into()));
    }
}
