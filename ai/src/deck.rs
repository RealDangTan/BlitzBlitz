//! Từ mới cho Flashcard, lấy từ những nguồn có sẵn trên mạng. App và repo không kèm từ nào.
//!
//! - Học từ nào, theo thứ tự nào: danh sách CEFR-J 1.5, mỗi từ có một trình độ từ A1 tới B2, nên từ lạ không lọt vào.
//! - Nghĩa, cách đọc và từ tương ứng ở ngôn ngữ khác: Wiktionary, đọc qua kaikki.org vì ở đó mỗi từ là một file JSON.
//! - Tiếng Trung có nhiều cách nói cho một nghĩa: chỉ nhận từ có trong danh sách HSK.
//!
//! Ba nguồn đều không cần tài khoản và không tính tiền. Mỗi câu hỏi chỉ mang đúng một từ, không kèm gì về người dùng.
//! Vì sao chọn các nguồn này: `docs/adr/0010-flashcard-lay-tu-tren-mang.md`.

use crate::Stop;
use crate::net::{Ask, send};
use blitz_core::model::{Flashcard, Tongue, WordLevel};
use blitz_core::{deck, lang};
use flate2::read::GzDecoder;
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::time::Duration;

/// Hai danh sách được ghim ở một bản cố định: thứ tự học tính theo chỗ trong danh sách, nên danh sách không được tự đổi.
const LIST: &str = "https://raw.githubusercontent.com/openlanguageprofiles/olp-en-cefrj/c5c6a64303a9fc2d3da22a06dd9827e471dc244c/cefrj-vocabulary-profile-1.5.csv";
const HSK: &str = "https://raw.githubusercontent.com/elkmovie/hsk30/7f3d4fdcfcb6e826001df062747c943d1fa8160e/wordlist.txt";
const WORDS: &str = "https://kaikki.org/dictionary/English/meaning";
const LIMIT: Duration = Duration::from_secs(30);
/// Trang của từ dài nhất chừng 1 MB sau khi giải nén.
const MOST: u64 = 16 << 20;
/// Từ dài hơn chừng này chữ thì không vừa mặt thẻ.
const LONG: usize = 28;
/// Nghĩa mang nhãn này thì ít ai dùng, hoặc không nên học trước.
const ODD: [&str; 10] = ["archaic", "dated", "derogatory", "dialectal", "historical", "literary", "obsolete", "rare", "slang", "vulgar"];

/// Các địa chỉ để lấy từ.
pub struct Source {
    list: String,
    hsk: String,
    words: String,
}

impl Default for Source {
    fn default() -> Source {
        Source { list: LIST.into(), hsk: HSK.into(), words: WORDS.into() }
    }
}

/// Một từ trong danh sách học.
#[derive(Clone, Debug, PartialEq)]
struct Word {
    text: String,
    /// Loại từ, viết như ở Wiktionary.
    pos: &'static str,
    level: WordLevel,
}

/// Danh sách đã lấy về, để hỏi lần lượt từng từ.
pub struct Shelf {
    source: Source,
    tongue: Tongue,
    words: Vec<Word>,
    hsk: HashSet<String>,
}

impl Source {
    /// Nguồn đặt ở nơi khác, để thử: một thư mục web có `cefrj.csv`, `hsk.txt` và `words/`.
    pub fn at(base: &str) -> Source {
        let base = base.trim_end_matches('/');
        Source { list: format!("{base}/cefrj.csv"), hsk: format!("{base}/hsk.txt"), words: format!("{base}/words") }
    }

    /// Lấy các danh sách. Lỗi là một câu cho nhật ký, không phải cho người dùng.
    pub fn open(self, tongue: Tongue, stop: &Stop) -> Result<Shelf, String> {
        let get = |url: &str| read(url, stop)?.ok_or_else(|| format!("không có {url}"));
        let words = words(&get(&self.list)?);
        if words.is_empty() {
            return Err("danh sách từ không đọc được".into());
        }
        let hsk = if tongue == Tongue::Zh { hsk(&get(&self.hsk)?) } else { HashSet::new() };
        Ok(Shelf { source: self, tongue, words, hsk })
    }
}

impl Shelf {
    /// Chỗ của từ đầu tiên thuộc trình độ này.
    pub fn start(&self, level: WordLevel) -> u32 {
        self.words.iter().position(|w| w.level >= level).unwrap_or(self.words.len()) as u32
    }

    /// Id của thẻ ở chỗ này. `None` là hết danh sách.
    pub fn id(&self, rank: u32) -> Option<String> {
        self.words.get(rank as usize).map(|w| deck::card_id(self.tongue, &w.text))
    }

    /// Thẻ của từ ở chỗ này. `None` là nguồn không có nghĩa dùng được cho nó, thì qua từ kế tiếp.
    pub fn card(&self, rank: u32, level: WordLevel, stop: &Stop) -> Result<Option<Flashcard>, String> {
        let Some(word) = self.words.get(rank as usize) else { return Ok(None) };
        let text = &word.text;
        // Danh sách chỉ còn chữ a tới z, nên cắt theo byte được, và địa chỉ không cần đổi ký tự nào.
        let url = format!("{}/{}/{}/{text}.jsonl", self.source.words, &text[..1], &text[..2]);
        let Some(page) = read(&url, stop)? else { return Ok(None) };
        let made = side(word, &page, self.tongue, &self.hsk, lang::english());
        Ok(made.map(|(front, read, back)| Flashcard {
            id: deck::card_id(self.tongue, text),
            tongue: self.tongue,
            level,
            rank,
            front,
            read,
            back,
            ..Flashcard::default()
        }))
    }
}

/// `None` là máy chủ nói không có trang này.
fn read(url: &str, stop: &Stop) -> Result<Option<String>, String> {
    let headers = [("User-Agent", "flashcard-widget/1.0"), ("Accept-Encoding", "gzip")];
    let headers = headers.map(|(k, v)| (k.to_owned(), v.to_owned())).into();
    let got = send(Ask { url: url.into(), headers, body: None, limit: LIMIT }, stop, &|_| false).map_err(|e| format!("{url}: {e:?}"))?;
    match got.status {
        200 => {}
        404 => return Ok(None),
        other => return Err(format!("{url}: {other}")),
    }
    if got.header("content-encoding") != Some("gzip") {
        return Ok(Some(String::from_utf8_lossy(&got.body).into_owned()));
    }
    let mut text = vec![];
    GzDecoder::new(&got.body[..]).take(MOST).read_to_end(&mut text).map_err(|e| format!("{url}: {e}"))?;
    Ok(Some(String::from_utf8_lossy(&text).into_owned()))
}

/// Danh sách CEFR-J, xếp theo trình độ. Trong một trình độ thì xáo trộn, để không học liền một lèo các từ vần A. Cách xáo
/// tính ra từ chính các từ, nên máy nào cũng ra cùng thứ tự.
fn words(csv: &str) -> Vec<Word> {
    let mut all: BTreeMap<&str, Word> = BTreeMap::new();
    for row in csv.lines().skip(1) {
        let mut cells = row.split(',');
        let (Some(text), Some(pos), Some(level)) = (cells.next(), cells.next(), cells.next()) else { continue };
        let pos = match pos {
            "noun" => "noun",
            "verb" => "verb",
            "adjective" => "adj",
            "adverb" => "adv",
            _ => continue,
        };
        let Some(level) = WordLevel::ALL.into_iter().find(|l| l.as_str() == level.trim()) else { continue };
        if text.len() < 2 || !text.bytes().all(|b| b.is_ascii_lowercase()) {
            continue;
        }
        // Một từ có nhiều loại thì học theo loại ở trình độ thấp nhất.
        if all.get(text).is_none_or(|old| level < old.level) {
            all.insert(text, Word { text: text.into(), pos, level });
        }
    }
    let mut all: Vec<Word> = all.into_values().collect();
    all.sort_by_cached_key(|w| (w.level, blitz_core::id::derived(&[&w.text])));
    all
}

/// Mỗi dòng của danh sách HSK là số thứ tự và từ: `5 爸爸｜爸`, `6 白（形）`.
fn hsk(list: &str) -> HashSet<String> {
    let rows = list.lines().filter_map(|row| row.split_once(' ')).filter(|(n, _)| n.bytes().all(|b| b.is_ascii_digit()));
    let forms = rows.flat_map(|(_, words)| words.split(['｜', '|']));
    forms.filter_map(|w| w.split(['（', '(']).next()).map(|w| w.trim().to_owned()).filter(|w| !w.is_empty()).collect()
}

/// Một mục từ của Wiktionary. Mỗi dòng của trang là một mục: cùng một chữ mà khác loại hay khác gốc thì khác mục.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Entry {
    pos: String,
    sounds: Vec<Sound>,
    senses: Vec<Sense>,
    translations: Vec<Said>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Sound {
    ipa: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Sense {
    translations: Vec<Said>,
}

/// Một cách nói ở ngôn ngữ khác.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Said {
    lang: String,
    /// Nghĩa mà cách nói này thuộc về.
    sense: String,
    word: String,
    /// Tiếng Nhật thì đây là cách viết bằng kana.
    alt: String,
    roman: String,
    tags: Vec<String>,
}

impl Said {
    fn is_odd(&self) -> bool {
        self.tags.iter().any(|t| ODD.contains(&t.as_str()))
    }
}

/// Mặt trước, cách đọc và mặt sau.
fn side(word: &Word, page: &str, tongue: Tongue, hsk: &HashSet<String>, english: bool) -> Option<(String, String, String)> {
    let entries: Vec<Entry> = page.lines().filter_map(|l| serde_json::from_str(l).ok()).filter(|e: &Entry| e.pos == word.pos).collect();
    let ipa = entries.iter().flat_map(|e| &e.sounds).map(|s| s.ipa.as_str()).find(|s| s.starts_with('/')).unwrap_or_default();
    // Nghĩa nào được dịch ra nhiều thứ tiếng nhất là nghĩa thông dụng nhất. Nghĩa đó thiếu bản dịch thì bỏ cả từ, chứ không
    // lấy nghĩa phụ, vì nghĩa phụ là chỗ sinh ra những cặp từ kỳ quặc.
    let mut senses: Vec<(&str, Vec<&Said>)> = vec![];
    for said in entries.iter().flat_map(|e| e.translations.iter().chain(e.senses.iter().flat_map(|s| &s.translations))) {
        match senses.iter_mut().find(|(name, _)| *name == said.sense) {
            Some((_, all)) => all.push(said),
            None => senses.push((&said.sense, vec![said])),
        }
    }
    let most = senses.iter().map(|(_, all)| all.len()).max()?;
    let (sense, all) = senses.into_iter().find(|(_, all)| all.len() == most)?;

    let back = if !english {
        let back = vietnamese(&all);
        if back.is_empty() { return None } else { back }
    } else if tongue == Tongue::En {
        sense.trim().to_owned()
    } else {
        word.text.clone()
    };
    let (front, read) = if tongue == Tongue::En { (word.text.clone(), ipa.to_owned()) } else { all.iter().find_map(|s| foreign(s, tongue, hsk))? };
    (!back.is_empty()).then_some((front, read, back))
}

/// Nhiều nhất hai cách nói: "mượn, vay".
fn vietnamese(all: &[&Said]) -> String {
    let mut out: Vec<&str> = vec![];
    for said in all.iter().filter(|s| s.lang == "Vietnamese" && !s.is_odd()) {
        let word = said.word.trim();
        // Có mục ghi bằng chữ Nôm.
        if !word.is_empty() && word.chars().all(|c| c < '\u{2e80}') && !out.contains(&word) {
            out.push(word);
        }
    }
    out.truncate(2);
    out.join(", ")
}

/// Từ và cách đọc của nó, nếu cách nói này thuộc ngôn ngữ đang học và vừa mặt thẻ.
fn foreign(said: &Said, tongue: Tongue, hsk: &HashSet<String>) -> Option<(String, String)> {
    let lang = match tongue {
        Tongue::Zh => "Chinese Mandarin",
        Tongue::Ja => "Japanese",
        Tongue::Ko => "Korean",
        Tongue::Fr => "French",
        Tongue::De => "German",
        Tongue::Es => "Spanish",
        Tongue::Own | Tongue::En => return None,
    };
    if said.lang != lang || said.is_odd() {
        return None;
    }
    // Chữ phồn thể đứng trước, giản thể đứng sau: `穩妥 /稳妥`.
    let word = said.word.rsplit('/').next()?.trim();
    let clean = !word.is_empty() && word.chars().count() <= LONG && !word.starts_with('-') && !word.contains(['(', ')', '[', ']', '{', '}', '<', '…']);
    if !clean || (tongue == Tongue::Zh && !hsk.contains(word)) {
        return None;
    }
    let tagged = |tag: &str| said.tags.iter().any(|t| t == tag);
    let gender = |m: &str, f: &str, n: &str| [("masculine", m), ("feminine", f), ("neuter", n)].into_iter().find(|(tag, _)| tagged(tag)).map(|(_, s)| s.to_owned());
    let roman = || Some(said.roman.trim()).filter(|r| !r.starts_with('-')).unwrap_or_default().to_owned();
    let kana = |c: char| ('\u{3040}'..='\u{30ff}').contains(&c);
    let read = match tongue {
        Tongue::De => gender("der", "die", "das").unwrap_or_default(),
        Tongue::Fr | Tongue::Es => gender("m.", "f.", "").unwrap_or_default(),
        Tongue::Ja if said.alt.chars().any(kana) => said.alt.trim().to_owned(),
        _ => roman(),
    };
    Some((word.to_owned(), read))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::stand_in::serve;

    const CSV: &str = "headword,pos,CEFR,CoreInventory 1\nborrow,verb,A1,x\nborrow,noun,B2,\na.m./A.M.,adverb,A1,\nthe,determiner,A1,\nzip,noun,A2,\nreliable,adjective,B1,\nMonday,noun,A1,\n";

    fn said(lang: &str, sense: &str, word: &str, more: &str) -> String {
        format!(r#"{{"lang":"{lang}","sense":"{sense}","word":"{word}"{more}}}"#)
    }

    fn page(pos: &str, translations: &[String]) -> String {
        format!(r#"{{"word":"borrow","pos":"{pos}","sounds":[{{"audio":"a.ogg"}},{{"ipa":"[ˈbɒɹəʊ]"}},{{"ipa":"/ˈbɒɹəʊ/"}}],"translations":[{}],"lạ":1}}"#, translations.join(","))
    }

    fn borrow() -> String {
        let main = "receive temporarily";
        let verb = page(
            "verb",
            &[
                said("Vietnamese", "in golf", "đánh vòng", ""),
                said("Vietnamese", main, "𢭸", ""),
                said("Vietnamese", main, "mượn", ""),
                said("Vietnamese", main, "tá", r#","tags":["archaic"]"#),
                said("Vietnamese", main, "vay", ""),
                said("Vietnamese", main, "hỏi mượn", ""),
                said("Chinese", main, "借", r#","roman":"chioh","tags":["Hokkien"]"#),
                said("Chinese Mandarin", main, "舉借 /举借", r#","roman":"jǔjiè""#),
                said("Chinese Mandarin", main, "借", r#","roman":"jiè""#),
                said("Japanese", main, "借りる", r#","alt":"かりる","roman":"kariru""#),
                said("Korean", main, "빌리다", r#","roman":"billida""#),
                said("German", main, "(sich) leihen", ""),
                said("German", main, "leihen", ""),
            ],
        );
        format!("{}\n{verb}\nkhông phải json\n", page("noun", &[said("German", "ravine", "Schlucht", r#","tags":["feminine"]"#)]))
    }

    fn card(tongue: Tongue, english: bool) -> Option<(String, String, String)> {
        let word = Word { text: "borrow".into(), pos: "verb", level: WordLevel::A1 };
        side(&word, &borrow(), tongue, &hsk("一级\n1 爱\n2 借（动）\n3 爸爸｜爸\n"), english)
    }

    fn three(a: &str, b: &str, c: &str) -> Option<(String, String, String)> {
        Some((a.into(), b.into(), c.into()))
    }

    #[test]
    fn the_list_keeps_plain_words_at_their_easiest_level() {
        let all = words(CSV);
        let seen: Vec<_> = all.iter().map(|w| (w.text.as_str(), w.pos, w.level)).collect();
        assert_eq!(seen, [("borrow", "verb", WordLevel::A1), ("zip", "noun", WordLevel::A2), ("reliable", "adj", WordLevel::B1)]);
        assert!(words("<html>").is_empty());
    }

    #[test]
    fn a_card_takes_the_common_sense_and_everyday_words() {
        assert_eq!(card(Tongue::En, false), three("borrow", "/ˈbɒɹəʊ/", "mượn, vay"));
        assert_eq!(card(Tongue::Zh, false), three("借", "jiè", "mượn, vay"));
        assert_eq!(card(Tongue::Ja, false), three("借りる", "かりる", "mượn, vay"));
        assert_eq!(card(Tongue::Ko, false), three("빌리다", "billida", "mượn, vay"));
        assert_eq!(card(Tongue::De, false), three("leihen", "", "mượn, vay"));
        // Nguồn không có tiếng Pháp cho từ này thì bỏ qua từ, không bịa.
        assert_eq!(card(Tongue::Fr, false), None);
    }

    #[test]
    fn the_english_app_explains_in_english() {
        assert_eq!(card(Tongue::En, true), three("borrow", "/ˈbɒɹəʊ/", "receive temporarily"));
        assert_eq!(card(Tongue::Ja, true), three("借りる", "かりる", "borrow"));
    }

    #[test]
    fn a_noun_shows_its_gender_and_a_word_without_a_meaning_is_skipped() {
        let word = Word { text: "bed".into(), pos: "noun", level: WordLevel::A1 };
        let all = |vi: bool| {
            let mut all = vec![said("German", "furniture", "Bett", r#","tags":["neuter"]"#), said("French", "furniture", "lit", r#","tags":["masculine"]"#)];
            all.extend(vi.then(|| said("Vietnamese", "furniture", "giường", "")));
            page("noun", &all)
        };
        let see = |tongue, vi| side(&word, &all(vi), tongue, &HashSet::new(), false);
        assert_eq!((see(Tongue::De, true), see(Tongue::Fr, true)), (three("Bett", "das", "giường"), three("lit", "m.", "giường")));
        assert_eq!((see(Tongue::De, false), side(&word, "", Tongue::En, &HashSet::new(), false)), (None, None));
    }

    #[test]
    fn a_shelf_hands_out_words_in_order_and_says_when_a_page_is_missing() {
        let page = borrow();
        let s = serve(&[(200, "", CSV), (200, "", page.as_str()), (404, "", ""), (503, "", "")]);
        let stop = Stop::new();
        let shelf = Source::at(&s.url).open(Tongue::En, &stop).ok().unwrap();
        assert_eq!((shelf.start(WordLevel::A1), shelf.start(WordLevel::B1), shelf.start(WordLevel::B2)), (0, 2, 3));
        let card = shelf.card(0, WordLevel::A1, &stop).unwrap().unwrap();
        assert_eq!((card.id.clone(), card.rank, card.first), (shelf.id(0).unwrap(), 0, None));
        assert!(s.nth(0).line.starts_with("GET /cefrj.csv ") && s.nth(1).line.starts_with("GET /words/b/bo/borrow.jsonl "));
        assert_eq!(shelf.card(1, WordLevel::A1, &stop), Ok(None));
        assert!(shelf.card(2, WordLevel::A1, &stop).is_err());
        assert_eq!((shelf.id(3), shelf.card(3, WordLevel::A1, &stop)), (None, Ok(None)));
        assert_eq!(s.count(), 4);
    }
}
