//! Gói nghe: TinyASR của Telegram, chạy ngay trong app, cùng một code cho Windows và Android.
//!
//! App tải gói này một lần khi người dùng bấm "Tải về", sau đó đổi giọng nói thành chữ ngay trên máy, không cần
//! mạng. Mỗi lần nghe, model chỉ hiểu một tiếng. Nên người dùng chọn những tiếng mình nói, app chỉ tải model của các tiếng
//! đó, và có một bộ đoán nhỏ xem câu vừa nói chủ yếu bằng tiếng nào trong số đã chọn. Danh sách tiếng nằm ở
//! `blitz_core::tongue`. Model chỉ nằm trong bộ nhớ lúc đang nghe.
//!
//! Câu pha hai tiếng: model của tiếng chính nghe trước. Còn từ nào nó không chắc thì model của tiếng thứ hai nghe lại cả
//! câu, và những từ model đó nghe rõ thay vào đúng chỗ ấy ([`blend`]).
//!
//! Người dùng cũng có thể chọn nghe bằng máy chủ API ([`hear`]), nghe câu lẫn hai tiếng tốt hơn nhưng giọng nói rời khỏi
//! máy và tốn tiền.

use crate::fetch::{Item, Lost, Pace, fetch, part_of};
use crate::{Api, Stop};
use blitz_core::fmt::fold;
use blitz_core::t;
use blitz_core::tongue::{self, GUESS, MODELS, VAD};
use blitz_core::wire::Oops;
use flate2::read::GzDecoder;
use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tinyasr::{DEFAULT_BEAM, Models, Transcription, Word, lid};

/// Bản model đã ghim, cũng là tên thư mục của nó. Đổi bản thì đổi tên này, địa chỉ ở dưới, và danh sách trong
/// `blitz_core::tongue`.
pub const BUILD: &str = "tinyasr-0b8ad96c";
/// Địa chỉ ghim theo commit của kho model, băm là LFS oid mà Hugging Face công bố.
const FROM: &str = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239/models";

/// Model chắc dưới mức này thì từ đó đáng nghe lại bằng tiếng thứ hai.
const UNSURE: f32 = 0.5;
/// Model của tiếng thứ hai phải chắc từ mức này mới được thay lời của tiếng chính. Hai mức để cách xa nhau, vì thay nhầm một
/// từ đang đúng tệ hơn bỏ sót một từ đang sai.
const SURE: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    None,
    /// Đang tải hoặc tải dở, từ 0 tới 99 phần trăm.
    Part(u8),
    Ready,
}

/// Gói nghe nằm trong một thư mục riêng của app.
#[derive(Clone, Debug)]
pub struct Pack {
    dir: PathBuf,
    /// Tên file khi đã mở nén, và bản nén để tải. Có đủ mọi tiếng, còn cần những file nào thì xem [`Pack::wanted`].
    files: Vec<(&'static str, Item)>,
    pace: Pace,
}

impl Pack {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        let item = |m: &tongue::Model| (m.file, Item { url: format!("{FROM}/{}.gz", m.file), bytes: m.bytes, sha256: m.sha256.into() });
        Self { dir: dir.into(), files: [&GUESS, &VAD].into_iter().chain(&MODELS).map(item).collect(), pace: Pace::default() }
    }

    fn home(&self) -> PathBuf {
        self.dir.join(BUILD)
    }

    fn packed(&self, name: &str) -> PathBuf {
        self.home().join(format!("{name}.gz"))
    }

    /// Những file cần có để nghe các tiếng này.
    fn wanted(&self, tongues: &[String]) -> Vec<&(&'static str, Item)> {
        let files = tongue::files(tongues);
        self.files.iter().filter(|(name, _)| files.iter().any(|m| m.file == *name)).collect()
    }

    /// Mã của những tiếng nghe được ngay lúc này.
    pub fn have(&self) -> Vec<&'static str> {
        let here = |name: &str| self.home().join(name).is_file();
        if !self.wanted(&[]).iter().all(|(name, _)| here(name)) {
            return vec![];
        }
        tongue::all().filter(|t| here(t.model.file)).map(|t| t.code).collect()
    }

    /// Những tiếng đã chọn mà nghe được ngay. Trống là chưa nghe được gì.
    pub fn hears(&self, tongues: &[String]) -> Vec<&'static str> {
        self.have().into_iter().filter(|code| tongues.iter().any(|t| t == code)).collect()
    }

    /// Còn phải tải bao nhiêu byte cho đủ các tiếng này.
    pub fn left(&self, tongues: &[String]) -> u64 {
        let (have, all, _) = self.count(tongues);
        all.saturating_sub(have)
    }

    pub fn state(&self, tongues: &[String]) -> State {
        match self.count(tongues) {
            (.., true) => State::Ready,
            (0, ..) => State::None,
            (have, all, _) => State::Part(percent(have, all)),
        }
    }

    /// Đã có bao nhiêu byte, cần bao nhiêu, và đã đủ mọi file chưa.
    fn count(&self, tongues: &[String]) -> (u64, u64, bool) {
        let (mut have, mut all, mut whole) = (0, 0, true);
        for (name, item) in self.wanted(tongues) {
            all += item.bytes;
            let packed = self.packed(name);
            if self.home().join(name).is_file() {
                have += item.bytes;
            } else {
                whole = false;
                have += size(&packed).max(size(&part_of(&packed)));
            }
        }
        (have, all, whole)
    }

    /// Tải phần còn thiếu của các tiếng này. Dừng hay mất mạng giữa chừng thì lần sau tải tiếp. `on_progress` nhận phần
    /// trăm, chỉ khi con số đổi.
    pub fn download(&self, tongues: &[String], on_progress: &mut dyn FnMut(u8), stop: &Stop) -> Result<(), Oops> {
        fs::create_dir_all(self.home()).map_err(|e| lost(Lost::Disk(e)))?;
        let mut last = None;
        let mut tell = |now: u8| {
            if last != Some(now) {
                last = Some(now);
                on_progress(now);
            }
        };
        let files = self.wanted(tongues);
        let all = files.iter().map(|f| f.1.bytes).sum();
        let mut before = 0;
        for (name, item) in files {
            let (file, packed) = (self.home().join(name), self.packed(name));
            if !file.is_file() {
                if size(&packed) != item.bytes {
                    fetch(item, &packed, self.pace, stop, &mut |n| tell(percent(before + n, all))).map_err(lost)?;
                }
                let done = unpack(&packed, &file);
                // Hết chỗ thì giữ bản nén, để dọn máy xong khỏi phải tải lại.
                if !matches!(done, Err(Lost::Disk(_))) {
                    let _ = fs::remove_file(&packed);
                }
                done.map_err(lost)?;
            }
            before += item.bytes;
        }
        tell(100);
        Ok(())
    }

    /// Dọn gói của những bản app trước, và model của những tiếng không còn chọn. Gói cũ tới bản 1.5.0 là Whisper, nặng gần
    /// 500 MB và nay không còn gì gọi tới.
    pub fn tidy(&self, tongues: &[String]) {
        let _ = self.sweep(|name| name != BUILD);
        let wanted = self.wanted(tongues);
        for (name, _) in self.files.iter().filter(|f| !wanted.iter().any(|w| w.0 == f.0)) {
            let packed = self.packed(name);
            for file in [self.home().join(name), part_of(&packed), packed] {
                let _ = fs::remove_file(file);
            }
        }
    }

    /// Xóa gói khỏi máy, kể cả bản cũ và phần tải dở.
    pub fn remove(&self) -> Result<(), Oops> {
        self.sweep(|_| true).map_err(|_| Oops(t!("Chưa xóa được gói nghe vì nó đang được dùng. Bạn thử lại sau một lát nhé.").into()))?;
        let _ = fs::remove_dir(&self.dir);
        Ok(())
    }

    /// Chỉ đụng tới những thứ mang tên của gói nghe.
    fn sweep(&self, gone: impl Fn(&str) -> bool) -> io::Result<()> {
        for entry in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let ours = ["tinyasr-", "whisper-", "ggml-small.bin"].iter().any(|start| name.starts_with(start));
            if !ours || !gone(&name) {
                continue;
            }
            if entry.path().is_dir() {
                fs::remove_dir_all(entry.path())?;
            } else {
                fs::remove_file(entry.path())?;
            }
        }
        Ok(())
    }

    /// Đổi một đoạn WAV nói bằng một trong các tiếng này thành chữ. Không nghe thấy gì thì trả chuỗi rỗng.
    pub fn transcribe(&self, wav: &[u8], tongues: &[String], stop: &Stop) -> Result<String, Oops> {
        let tongues = self.hears(tongues);
        if tongues.is_empty() {
            return Err(Oops(t!("Máy chưa có gói nghe. Mở Cài đặt, mục AI và giọng nói, rồi bấm Tải về nhé.").into()));
        }
        let heard = listen(wav).filter(|h| h.fits).ok_or_else(|| Oops(t!("Không đọc được đoạn ghi âm. Bạn nói lại giúp mình nhé.").into()))?;
        if heard.is_nothing() {
            return Ok(String::new());
        }
        match self.write_down(&heard.samples(), &tongues, stop) {
            Ok(Some(text)) => Ok(text),
            Ok(None) => Err(Oops(t!("Đã dừng.").into())),
            Err(why) => {
                eprintln!("gói nghe: {why}");
                Err(Oops(t!("Gói nghe đang bị lỗi. Bạn xóa gói rồi tải lại ở Cài đặt, mục AI và giọng nói nhé.").into()))
            }
        }
    }

    /// `None` là người dùng đã bấm dừng.
    fn write_down(&self, sound: &[f32], tongues: &[&str], stop: &Stop) -> Result<Option<String>, String> {
        // Chỉ đoán trong những tiếng người dùng đã chọn. Không lấy theo ngôn ngữ giao diện: ép sai tiếng thì model viết ra
        // tiếng đó thay vì tiếng người dùng nói.
        let (main, second) = if let [only] = tongues {
            ((*only).to_owned(), None)
        } else {
            let home = self.home();
            let mut guess = lid::Model::from_file(home.join(GUESS.file))?;
            guess.set_vad(&fs::read(home.join(VAD.file)).map_err(|e| e.to_string())?)?;
            guess.set_threads(threads());
            let Some((main, _)) = guess.detect(sound, tongues) else {
                // Có tiếng động nhưng không có tiếng người.
                return Ok(Some(String::new()));
            };
            // Bộ đoán có thể trả lời bằng mã dài hơn, như "ku-Sorani" cho "ku".
            let code = tongue::find(&main).map(|t| t.code);
            let rest: Vec<&str> = tongues.iter().copied().filter(|t| Some(*t) != code).collect();
            let second = if let [one] = rest[..] { Some(one.to_owned()) } else { guess.detect(sound, &rest).map(|d| d.0) };
            (main, second)
        };
        let Some(mut words) = self.words(sound, &main, stop)? else { return Ok(None) };
        if let Some(second) = second.filter(|_| words.iter().any(unsure)) {
            let Some(other) = self.words(sound, &second, stop)? else { return Ok(None) };
            words = blend(&words, &other);
        }
        Ok(Some(line(&words)))
    }

    /// Nghe cả đoạn bằng model của một tiếng. `None` là người dùng đã bấm dừng.
    fn words(&self, sound: &[f32], tongue: &str, stop: &Stop) -> Result<Option<Vec<Word>>, String> {
        let home = self.home();
        let model = tongue::find(tongue).ok_or_else(|| format!("không có model cho {tongue}"))?.model;
        let mut models = Models::load_file(home.join(model.file), home.join(VAD.file))?;
        models.set_threads(threads());
        let mut work = Transcription::new(&models, tongue, DEFAULT_BEAM)?;
        work.push(sound);
        work.finish();
        let mut words = vec![];
        for piece in work {
            if stop.is_on() {
                break;
            }
            words.extend(piece);
        }
        Ok((!stop.is_on()).then_some(words))
    }
}

fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 4)
}

fn unsure(word: &Word) -> bool {
    word.lp.exp() < UNSURE
}

/// Ghép hai bản chép của cùng một đoạn tiếng. Lời của tiếng chính được giữ, trừ những khúc nó không chắc mà tiếng thứ hai
/// nghe rõ: "Mai ri viu đi zai với khách" và "My review design boy cat" thành "Mai review design với khách".
fn blend(main: &[Word], other: &[Word]) -> Vec<Word> {
    main.chunk_by(|a, b| unsure(a) == unsure(b)).flat_map(|run| clearer(run, other).unwrap_or_else(|| run.to_vec())).collect()
}

/// Lời của tiếng thứ hai trong đúng khúc này, nếu khúc này đáng thay.
fn clearer(run: &[Word], other: &[Word]) -> Option<Vec<Word>> {
    const MARKS: [char; 6] = ['.', ',', '?', '!', '…', ';'];
    let (first, last) = (run.first()?, run.last()?);
    if !unsure(first) {
        return None;
    }
    // Hai model đặt mốc giờ lệch nhau chút ít, nên tính theo điểm giữa của từ.
    let inside = |w: &Word| (first.start..last.end).contains(&((w.start + w.end) / 2.0));
    let from = other.iter().position(inside)?;
    let mut heard: Vec<Word> = other[from..].iter().take_while(|w| inside(w)).cloned().collect();
    // Phải phủ quá nửa khúc đó, kẻo một từ ngắn thay cho cả một vế câu.
    let long: f32 = heard.iter().map(|w| w.end.min(last.end) - w.start.max(first.start)).sum();
    if heard.iter().any(|w| w.lp.exp() < SURE) || long * 2.0 < last.end - first.start {
        return None;
    }
    // Dấu câu và chữ hoa đầu câu theo tiếng chính, vì mỗi model tự ngắt câu theo ý nó.
    let opens = from == 0 || other[from - 1].text.ends_with(['.', '?', '!', '…']);
    for word in &mut heard {
        word.text.truncate(word.text.trim_end_matches(MARKS).len());
    }
    heard[0].join = first.join;
    let start = &mut heard[0].text;
    if first.text.starts_with(char::is_uppercase) {
        *start = with_first(start, |c| c.to_uppercase().collect());
    } else if opens && start.chars().skip(1).any(char::is_lowercase) {
        *start = with_first(start, |c| c.to_lowercase().collect());
    }
    let marks = &last.text[last.text.trim_end_matches(MARKS).len()..];
    if let Some(end) = heard.last_mut() {
        end.text.push_str(marks);
    }
    Some(heard)
}

fn with_first(text: &str, change: impl Fn(char) -> String) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| change(c) + chars.as_str())
}

/// 100 chỉ dành cho lúc đã dùng được.
fn percent(have: u64, all: u64) -> u8 {
    (have * 100 / all.max(1)).min(99) as u8
}

/// Mở một file nén. Xong hết mới đổi tên, nên không bao giờ có file mở dở.
fn unpack(packed: &Path, to: &Path) -> Result<(), Lost> {
    let half = part_of(to);
    let write = || {
        let mut out = File::create(&half)?;
        io::copy(&mut GzDecoder::new(File::open(packed)?), &mut out)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&half, to)
    };
    write().map_err(|e: io::Error| {
        let _ = fs::remove_file(&half);
        match e.kind() {
            ErrorKind::InvalidInput | ErrorKind::InvalidData | ErrorKind::UnexpectedEof => Lost::Wrong,
            _ => Lost::Disk(e),
        }
    })
}

fn line(words: &[Word]) -> String {
    let mut out = String::new();
    for word in words {
        if !out.is_empty() && !word.join {
            out.push(' ');
        }
        out.push_str(word.text.trim());
    }
    out
}

/// Đổi một file WAV thành chữ bằng máy chủ API, và cho biết đã gửi đi bao nhiêu giây. Đoạn không có tiếng thì không gửi.
pub fn hear(api: &Api, wav: &[u8], stop: &Stop) -> Result<(String, f64), Oops> {
    let heard = listen(wav);
    if heard.as_ref().is_some_and(Heard::is_nothing) {
        return Ok((String::new(), 0.0));
    }
    let seconds = heard.map_or(0.0, |h| h.seconds());
    let limit = Duration::from_secs(60) + Duration::from_secs_f64(seconds.min(600.0));
    Ok((clean(&api.hear(wav, limit, stop)?), seconds))
}

fn size(file: &Path) -> u64 {
    fs::metadata(file).map_or(0, |m| m.len())
}

fn lost(l: Lost) -> Oops {
    Oops(match l {
        Lost::Stopped => t!("Đã dừng tải. Phần đã tải vẫn còn, lần sau mình tải tiếp.").into(),
        Lost::Busy => t!("Gói nghe đang được tải rồi.").into(),
        Lost::Offline => t!("Mất mạng giữa chừng. Phần đã tải vẫn còn, bấm Tải về để tải tiếp nhé.").into(),
        Lost::Gone => t!("Nơi tải không còn gói này. Bạn cập nhật BlitzBlitz rồi thử lại nhé.").into(),
        Lost::Wrong => t!("Gói tải về bị hỏng nên mình đã bỏ. Bấm Tải về để tải lại nhé.").into(),
        Lost::Disk(e) if e.kind() == ErrorKind::StorageFull => {
            t!("Máy hết chỗ. Bạn dọn bớt rồi bấm Tải về nhé.").into()
        }
        Lost::Disk(_) => t!("Không ghi được vào thư mục của app. Bạn thử lại sau một lát nhé.").into(),
    })
}

/// Tiếng trong một file WAV PCM 16 bit.
struct Heard<'a> {
    sound: &'a [u8],
    each_second: usize,
    /// 16 kHz một kênh: thứ mà micro của app thu, và là thứ duy nhất gói nghe đọc được.
    fits: bool,
    quiet: bool,
}

impl Heard<'_> {
    fn seconds(&self) -> f64 {
        self.sound.len() as f64 / self.each_second as f64
    }

    /// Đoạn im lặng thì không đưa cho model: vừa phí công, vừa có model bịa ra lời chào của các kênh video.
    fn is_nothing(&self) -> bool {
        self.quiet || self.seconds() < 0.3
    }

    fn samples(&self) -> Vec<f32> {
        self.sound.as_chunks::<2>().0.iter().map(|b| f32::from(i16::from_le_bytes(*b)) / 32768.0).collect()
    }
}

/// Độ dài và độ to của file WAV PCM 16 bit. Kiểu khác thì `None`.
fn listen(wav: &[u8]) -> Option<Heard<'_>> {
    let u16_at = |i: usize| Some(u16::from_le_bytes(wav.get(i..i + 2)?.try_into().ok()?));
    let u32_at = |i: usize| Some(u32::from_le_bytes(wav.get(i..i + 4)?.try_into().ok()?) as usize);
    if wav.get(..4)? != b"RIFF" || wav.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut at = 12;
    let mut each_second = None;
    let mut fits = false;
    loop {
        let (name, len) = (wav.get(at..at + 4)?, u32_at(at + 4)?);
        let body = at + 8;
        if name == b"fmt " {
            // 1 là PCM, 0xFFFE là dạng mở rộng mà Windows hay ghi
            let pcm = matches!(u16_at(body)?, 1 | 0xFFFE) && u16_at(body + 14)? == 16;
            fits = pcm && u16_at(body + 2)? == 1 && u32_at(body + 4)? == tinyasr::SAMPLE_RATE as usize;
            each_second = Some(u32_at(body + 8)?).filter(|n| pcm && *n >= 2);
        } else if name == b"data" {
            let each_second = each_second?;
            // Chương trình ghi âm bị ngắt giữa chừng thì ghi sai độ dài, nên lấy theo file thật.
            let sound = &wav[body..wav.len().min(body.saturating_add(len))];
            let loudest = sound.chunks((each_second / 10).next_multiple_of(2)).map(loudness).fold(0.0, f64::max);
            return Some(Heard { sound, each_second, fits, quiet: loudest < 0.002 });
        }
        at = body.checked_add(len)?.checked_add(len % 2)?;
    }
}

/// Độ to trung bình (RMS) của một mẩu, từ 0 tới 1.
fn loudness(piece: &[u8]) -> f64 {
    let all = piece.as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b) as f64 / 32768.0);
    let n = (piece.len() / 2).max(1) as f64;
    (all.map(|x| x * x).sum::<f64>() / n).sqrt()
}

/// Bỏ chú thích như `[âm nhạc]` và những câu mà model trên mạng hay bịa khi không có tiếng người.
fn clean(out: &str) -> String {
    const MADE_UP: [&str; 5] = [
        "ghien mi go",
        "subscribe cho kenh",
        "dang ky kenh",
        "cam on cac ban da theo doi",
        "hen gap lai cac ban trong nhung video",
    ];
    let mut kept: Vec<String> = vec![];
    for line in out.lines() {
        let mut text = String::new();
        let mut close = None;
        for c in line.chars() {
            match (close, c) {
                (Some(end), c) if c == end => close = None,
                (Some(_), _) => {}
                (None, '[') => close = Some(']'),
                (None, '(') => close = Some(')'),
                (None, '*') => close = Some('*'),
                (None, '♪') => {}
                (None, c) => text.push(c),
            }
        }
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let plain = fold(&text);
        if text.chars().any(char::is_alphanumeric) && !MADE_UP.iter().any(|m| plain.contains(m)) {
            kept.push(text);
        }
    }
    kept.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetch::server::{Act, serve};
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use sha2::{Digest, Sha256};
    use std::io::Write;

    fn gz(body: &[u8]) -> Vec<u8> {
        let mut w = GzEncoder::new(vec![], Compression::none());
        w.write_all(body).unwrap();
        w.finish().unwrap()
    }

    fn wav(seconds: f64, loud: f64) -> Vec<u8> {
        let samples = (16_000.0 * seconds) as usize;
        let mut out = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        out.extend(16u32.to_le_bytes());
        out.extend([1u16, 1].iter().flat_map(|n| n.to_le_bytes()));
        out.extend([16_000u32, 32_000].iter().flat_map(|n| n.to_le_bytes()));
        out.extend([2u16, 16].iter().flat_map(|n| n.to_le_bytes()));
        out.extend(b"data");
        out.extend((samples as u32 * 2).to_le_bytes());
        out.extend((0..samples).flat_map(|n| (((n as f64 * 0.2).sin() * loud * 32767.0) as i16).to_le_bytes()));
        out
    }

    const VIET: &str = "vi.tzf";
    const ENGLISH: &str = "en-ru-uk.tzf";

    fn vi() -> Vec<String> {
        vec!["vi".into()]
    }

    /// Gói giả chỉ có tiếng Việt, gồm hai file: file đầu tải theo `acts`, file sau gửi trọn một lần. `second` là bản nén của
    /// file sau.
    fn pack(name: &str, second: Vec<u8>, acts: &[Act]) -> Pack {
        let item = |body: Vec<u8>, acts: &[Act]| Item {
            bytes: body.len() as u64,
            sha256: Sha256::digest(&body).iter().map(|b| format!("{b:02x}")).collect(),
            url: serve(body, acts).url,
        };
        Pack {
            // thư mục có dấu, như tên người dùng Windows
            dir: crate::temp(&format!("voice {name}")).join("Gói nghe"),
            files: vec![(VIET, item(gz(&vec![7; 900_000]), acts)), (GUESS.file, item(second, &[Act::Whole]))],
            pace: Pace { pause: Duration::from_millis(5), silence: Duration::from_secs(5) },
        }
    }

    fn ready(name: &str) -> Pack {
        let p = pack(name, gz(b"x"), &[Act::Whole]);
        p.download(&vi(), &mut |_| {}, &Stop::new()).unwrap();
        p
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    #[test]
    fn every_file_of_the_pack_is_pinned() {
        let p = Pack::new("x");
        let names = |codes: &[&str]| {
            let codes: Vec<String> = codes.iter().map(|c| String::from(*c)).collect();
            p.wanted(&codes).iter().map(|f| f.0).collect::<Vec<_>>()
        };
        assert_eq!(names(&["en"]), [GUESS.file, VAD.file, ENGLISH]);
        assert_eq!(names(&["vi", "en", "ru"]), [GUESS.file, VAD.file, ENGLISH, VIET]);
        assert!(p.files.iter().all(|(name, item)| item.sha256.len() == 64 && item.url.ends_with(&format!("/models/{name}.gz"))));
    }

    #[test]
    fn the_pack_downloads_unpacks_and_goes_away() {
        let p = pack("all", gz(b"nho"), &[Act::Cut(300_000), Act::Whole]);
        assert_eq!(p.state(&vi()), State::None);
        let mut seen = vec![];
        p.download(&vi(), &mut |n| seen.push(n), &Stop::new()).unwrap();
        assert_eq!((p.state(&vi()), p.left(&vi())), (State::Ready, 0));
        assert_eq!((p.have(), p.hears(&["en".into()])), (vec!["vi"], vec![]));
        assert!(seen.is_sorted() && seen.last() == Some(&100), "{seen:?}");
        assert_eq!(names(&p.home()), [GUESS.file, VIET]);
        assert_eq!((size(&p.home().join(VIET)), fs::read(p.home().join(GUESS.file)).unwrap()), (900_000, b"nho".to_vec()));

        fs::write(p.dir.join("cua-nguoi-dung.txt"), "giữ lại").unwrap();
        p.remove().unwrap();
        assert_eq!(p.state(&vi()), State::None);
        assert!(p.dir.join("cua-nguoi-dung.txt").exists());
    }

    #[test]
    fn the_pack_of_an_older_app_is_cleared_away() {
        let p = ready("old");
        for old in ["whisper-b5907", "tinyasr-cu"] {
            fs::create_dir(p.dir.join(old)).unwrap();
            fs::write(p.dir.join(old).join("a.dll"), "x").unwrap();
        }
        for old in ["ggml-small.bin", "ggml-small.bin.part", "cua-nguoi-dung.txt"] {
            fs::write(p.dir.join(old), "x").unwrap();
        }
        p.tidy(&vi());
        assert_eq!(names(&p.dir), ["cua-nguoi-dung.txt", BUILD]);
        assert_eq!(p.state(&vi()), State::Ready);
    }

    #[test]
    fn a_tongue_no_longer_chosen_leaves_the_device() {
        let p = ready("tongue");
        p.tidy(&["en".into()]);
        assert_eq!(names(&p.home()), [GUESS.file]);
        assert!(p.have().is_empty());
    }

    #[test]
    fn a_stopped_download_is_shown_as_partly_done() {
        let p = pack("stop", gz(b"x"), &[Act::Hang(450_000), Act::Whole]);
        let stop = Stop::new();
        let button = stop.clone();
        let got = p.download(&vi(), &mut |n| if n >= 40 { button.stop() }, &stop);
        assert!(got.unwrap_err().0.contains("tải tiếp"));
        assert!(matches!(p.state(&vi()), State::Part(1..=99)));
        assert!(p.left(&vi()) > 0);
        p.download(&vi(), &mut |_| {}, &Stop::new()).unwrap();
        assert_eq!(p.state(&vi()), State::Ready);
    }

    #[test]
    fn a_file_that_does_not_open_is_thrown_away() {
        let p = pack("bad", b"khong phai gzip".to_vec(), &[Act::Whole]);
        assert!(p.download(&vi(), &mut |_| {}, &Stop::new()).unwrap_err().0.contains("hỏng"));
        assert!(matches!(p.state(&vi()), State::Part(_)));
        assert_eq!(names(&p.home()), [VIET]);
    }

    #[test]
    fn silence_is_empty_without_opening_a_model() {
        let p = ready("silence");
        for quiet in [wav(2.0, 0.0), wav(2.0, 0.001), wav(0.1, 0.5)] {
            assert_eq!(p.transcribe(&quiet, &vi(), &Stop::new()).unwrap(), "");
        }
        // Có tiếng thì mới mở model. Model ở đây là đồ giả nên phải báo gói hỏng, không được làm sập app.
        assert!(p.transcribe(&wav(2.0, 0.2), &vi(), &Stop::new()).unwrap_err().0.contains("bị lỗi"));
    }

    #[test]
    fn only_the_sound_of_our_own_mic_is_taken() {
        let p = ready("odd");
        let mut stereo = wav(1.0, 0.3);
        stereo[22] = 2;
        for odd in [stereo, b"RIFF".to_vec()] {
            assert!(p.transcribe(&odd, &vi(), &Stop::new()).unwrap_err().0.contains("đoạn ghi âm"));
        }
        let samples = listen(&wav(1.0, 0.5)).unwrap().samples();
        assert_eq!(samples.len(), 16_000);
        assert!(samples.iter().all(|s| s.abs() <= 0.5) && samples.iter().any(|s| *s > 0.45));
    }

    #[test]
    fn words_become_one_line() {
        let word = |text: &str, join| Word { text: text.into(), start: 0.0, end: 0.0, join, lp: 0.0 };
        assert_eq!(line(&[word("Mai", false), word("gọi", false), word("Linh", false), word(".", true)]), "Mai gọi Linh.");
        assert_eq!(line(&[]), "");
    }

    /// Mỗi từ là `chữ|dài bao nhiêu phần mười giây|chắc mấy phần trăm`, nói liền nhau.
    fn said(text: &str) -> Vec<Word> {
        let mut at = 0.0;
        let word = |w: &str| {
            let [text, long, sure]: [&str; 3] = w.split('|').collect::<Vec<_>>().try_into().unwrap();
            let start = at;
            at += long.parse::<f32>().unwrap() / 10.0;
            Word { text: text.into(), start, end: at, join: false, lp: (sure.parse::<f32>().unwrap() / 100.0).ln() }
        };
        text.split_whitespace().map(word).collect()
    }

    #[test]
    fn a_sentence_in_two_tongues_takes_the_clear_words_of_each() {
        let mixed = |main: &str, other: &str| line(&blend(&said(main), &said(other)));
        let viet = "Mai|2|95 ri|2|30 viu|2|20 đi|2|40 zai|3|15 với|2|96 khách.|3|97";
        assert_eq!(mixed(viet, "My|2|60 review|4|93 design|5|90 boy|2|30 cat.|3|40"), "Mai review design với khách.");
        // Tiếng Anh chen giữa câu tiếng Việt và ngược lại đều được, cả khi từ đó nằm ở đầu hay cuối câu.
        assert_eq!(mixed("Đét|3|20 lai|3|30 là|2|90 mai.|3|90", "Deadline|6|90 la|2|20 my.|3|30"), "Deadline là mai.");
        assert_eq!(mixed("Call|3|95 chee|2|30 Huong.|3|20", "Con|3|20 chị|2|90 Hương|3|92"), "Call chị Hương.");
    }

    #[test]
    fn the_main_tongue_is_kept_when_the_other_is_no_clearer() {
        let kept = |main: &str, other: &str| assert_eq!(line(&blend(&said(main), &said(other))), line(&said(main)));
        // Model kia cũng không chắc.
        kept("mua|2|90 sữa|2|40 tươi|3|90", "more|2|50 sue|2|60 toy|3|50");
        // Model kia nghe rõ, nhưng tiếng chính cũng đã chắc.
        kept("tôi|2|90 mua|2|80", "toy|2|95 more|2|95");
        // Một từ ngắn không thay được cả một vế.
        kept("anh|3|40 ấy|3|40 nói|3|40 là|3|40", "to|2|95");
        kept("một|2|40", "");
    }

    #[test]
    fn an_api_hears_speech_and_is_never_asked_about_silence() {
        use blitz_core::wire::{AiModel, ApiSet};
        let s = crate::net::stand_in::serve(&[(200, "", r#"{"text":" Mai gọi Linh. [âm nhạc]"}"#)]);
        let api = Api::new(&ApiSet { base: s.url.clone(), ear: AiModel { id: "nghe".into(), ..AiModel::default() }, ..ApiSet::default() }, None);
        assert_eq!(hear(&api, &wav(2.0, 0.0), &Stop::new()), Ok((String::new(), 0.0)));
        assert_eq!(s.count(), 0);
        let (text, seconds) = hear(&api, &wav(2.0, 0.3), &Stop::new()).unwrap();
        assert_eq!(text, "Mai gọi Linh.");
        assert!((seconds - 2.0).abs() < 0.01);
    }

    #[test]
    fn without_the_pack_the_user_is_told_where_to_get_it() {
        let p = pack("none", gz(b"x"), &[Act::Whole]);
        assert!(p.transcribe(&wav(1.0, 0.3), &vi(), &Stop::new()).unwrap_err().0.contains("Tải về"));
    }

    #[test]
    fn a_wav_with_a_wrong_length_is_still_measured() {
        let mut broken = wav(1.0, 0.3);
        broken[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
        let heard = listen(&broken).unwrap();
        assert!(!heard.quiet && (heard.seconds() - 1.0).abs() < 0.01);
        assert!(listen(b"RIFF").is_none());
        assert!(listen(b"RIFF\0\0\0\0WAVEjunk\xff\xff\xff\xff").is_none());
    }
}
