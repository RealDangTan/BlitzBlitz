//! Gói nghe tiếng Việt: chương trình whisper-cli của whisper.cpp cùng model `ggml-small`.
//!
//! App tải gói này một lần khi người dùng bấm "Tải về", sau đó đổi giọng nói thành chữ ngay trên máy, không cần
//! mạng. whisper chạy ngoài tiến trình của app: nó hỏng hay ngốn bộ nhớ thì app vẫn sống.
//!
//! Người dùng cũng có thể chọn nghe bằng máy chủ API ([`hear`]), chuẩn hơn nhưng giọng nói rời khỏi máy và tốn tiền.

use blitz_core::t;
use crate::fetch::{Item, Lost, Pace, fetch, part_of};
use crate::run::{Broke, run};
use crate::{Api, Stop};
use blitz_core::fmt::fold;
use blitz_core::wire::Oops;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Bản phát hành đã ghim. Đổi bản thì đổi cả bốn giá trị; băm lấy từ trang phát hành trên GitHub.
const BUILD: &str = "b5907";
const PROGRAM: &str = "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip";
const PROGRAM_BYTES: u64 = 9_168_428;
const PROGRAM_SHA: &str = "ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b";

/// Địa chỉ ghim theo commit của kho model, băm là LFS oid mà Hugging Face công bố.
const MODEL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-small.bin";
const MODEL_BYTES: u64 = 487_601_967;
const MODEL_SHA: &str = "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b";
const MODEL_FILE: &str = "ggml-small.bin";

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
    program: Item,
    model: Item,
    exe: &'static str,
    pace: Pace,
}

impl Pack {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            program: Item { url: PROGRAM.into(), bytes: PROGRAM_BYTES, sha256: PROGRAM_SHA.into() },
            model: Item { url: MODEL.into(), bytes: MODEL_BYTES, sha256: MODEL_SHA.into() },
            exe: "whisper-cli.exe",
            pace: Pace::default(),
        }
    }

    fn bin(&self) -> PathBuf {
        self.dir.join(format!("whisper-{BUILD}"))
    }

    fn zip(&self) -> PathBuf {
        self.dir.join(format!("whisper-{BUILD}.zip"))
    }

    fn model_file(&self) -> PathBuf {
        self.dir.join(MODEL_FILE)
    }

    fn has_program(&self) -> bool {
        self.bin().join(self.exe).is_file()
    }

    fn has_model(&self) -> bool {
        size(&self.model_file()) == self.model.bytes
    }

    pub fn state(&self) -> State {
        if self.has_program() && self.has_model() {
            return State::Ready;
        }
        let program = if self.has_program() { self.program.bytes } else { size(&part_of(&self.zip())) };
        let model = if self.has_model() { self.model.bytes } else { size(&part_of(&self.model_file())) };
        match program + model {
            0 => State::None,
            n => State::Part(self.percent(n)),
        }
    }

    /// 100 chỉ dành cho lúc đã dùng được.
    fn percent(&self, bytes: u64) -> u8 {
        (bytes * 100 / (self.program.bytes + self.model.bytes)).min(99) as u8
    }

    /// Tải phần còn thiếu. Dừng hay mất mạng giữa chừng thì lần sau tải tiếp. `on_progress` nhận phần trăm, chỉ
    /// khi con số đổi.
    pub fn download(&self, on_progress: &mut dyn FnMut(u8), stop: &Stop) -> Result<(), Oops> {
        fs::create_dir_all(&self.dir).map_err(|e| lost(Lost::Disk(e)))?;
        let mut last = None;
        let mut tell = |now: u8| {
            if last != Some(now) {
                last = Some(now);
                on_progress(now);
            }
        };
        if !self.has_program() {
            let zip = self.zip();
            if size(&zip) != self.program.bytes {
                fetch(&self.program, &zip, self.pace, stop, &mut |n| tell(self.percent(n))).map_err(lost)?;
            }
            self.unpack(&zip).map_err(lost)?;
        }
        if !self.has_model() {
            let before = self.program.bytes;
            fetch(&self.model, &self.model_file(), self.pace, stop, &mut |n| tell(self.percent(before + n))).map_err(lost)?;
        }
        tell(100);
        Ok(())
    }

    /// Lấy whisper-cli và các thư viện nó cần. Xong hết mới đổi tên, nên không bao giờ có gói giải nén dở.
    fn unpack(&self, zip: &Path) -> Result<(), Lost> {
        let half = self.dir.join(format!("whisper-{BUILD}.part"));
        let _ = fs::remove_dir_all(&half);
        fs::create_dir_all(&half).map_err(Lost::Disk)?;
        let done = unzip(zip, &half, |name| {
            name == self.exe || name.ends_with(".dll") && (name.starts_with("ggml") || name.starts_with("whisper"))
        });
        let done = done.and_then(|()| {
            if !half.join(self.exe).is_file() {
                return Err(Lost::Wrong);
            }
            let _ = fs::remove_dir_all(self.bin());
            fs::rename(&half, self.bin()).map_err(Lost::Disk)
        });
        let _ = fs::remove_file(zip);
        if done.is_err() {
            let _ = fs::remove_dir_all(&half);
        }
        done
    }

    /// Xóa gói khỏi máy. Chỉ xóa những thứ của gói, kể cả bản cũ và phần tải dở.
    pub fn remove(&self) -> Result<(), Oops> {
        let Ok(all) = fs::read_dir(&self.dir) else { return Ok(()) };
        for entry in all.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let done = match () {
                _ if !(name.starts_with("whisper-") || name.starts_with(MODEL_FILE)) => Ok(()),
                _ if entry.path().is_dir() => fs::remove_dir_all(entry.path()),
                _ => fs::remove_file(entry.path()),
            };
            done.map_err(|_| Oops(t!("Chưa xóa được gói nghe vì nó đang được dùng. Bạn thử lại sau một lát nhé.").into()))?;
        }
        let _ = fs::remove_dir(&self.dir);
        Ok(())
    }

    /// Đổi một file WAV thành chữ. Không nghe thấy gì thì trả chuỗi rỗng.
    pub fn transcribe(&self, wav: &Path, stop: &Stop) -> Result<String, Oops> {
        if self.state() != State::Ready {
            return Err(Oops(
                t!("Máy chưa có gói nghe tiếng Việt. Mở Cài đặt, mục AI và giọng nói, rồi bấm Tải về nhé.").into(),
            ));
        }
        let sound = fs::read(wav).map_err(|_| Oops(t!("Không đọc được đoạn ghi âm. Bạn nói lại giúp mình nhé.").into()))?;
        let heard = listen(&sound);
        if heard.as_ref().is_some_and(Heard::is_nothing) {
            return Ok(String::new());
        }
        let seconds = heard.map_or(60.0, |h| h.seconds).min(600.0);
        let limit = Duration::from_secs(60) + Duration::from_secs_f64(seconds * 8.0);
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        let mut cmd = Command::new(self.bin().join(self.exe));
        // Đứng trong thư mục của gói để model là tên ASCII, và đưa tiếng qua stdin: whisper-cli đọc sai đường dẫn
        // có dấu, mà tên người dùng Windows thì hay có dấu.
        cmd.current_dir(&self.dir)
            // Không lấy theo ngôn ngữ giao diện: ép sai tiếng thì whisper viết ra tiếng đó thay vì tiếng người dùng nói.
            .args(["-m", MODEL_FILE, "-l", "auto", "-t", &(cores / 2).clamp(2, 8).to_string()])
            .args(["-np", "-nt", "-sns"])
            // Đọc từ stdin thì whisper-cli chỉ in ra khi được yêu cầu rõ một dạng kết quả.
            .args(["-otxt", "-of", "-", "-f", "-"]);
        let ran = run(cmd, sound, limit, stop).map_err(|b| {
            Oops(match b {
                Broke::Stopped => t!("Đã dừng.").into(),
                Broke::Late => t!("Đoạn này nghe lâu quá nên mình dừng lại. Bạn thử nói ngắn hơn nhé.").into(),
                Broke::Failed => broken_pack(),
            })
        })?;
        match ran.code {
            Some(0) => Ok(clean(&ran.out)),
            // STATUS_DLL_NOT_FOUND
            Some(c) if c as u32 == 0xC000_0135 => Err(Oops(
                t!("Windows thiếu bộ Microsoft Visual C++ Redistributable. Bạn cài bộ đó từ trang của Microsoft rồi thử lại nhé.")
                    .into(),
            )),
            _ => Err(Oops(broken_pack())),
        }
    }
}

/// Đổi một file WAV thành chữ bằng máy chủ API, và cho biết đã gửi đi bao nhiêu giây. Đoạn không có tiếng thì không gửi.
pub fn hear(api: &Api, wav: &[u8], stop: &Stop) -> Result<(String, f64), Oops> {
    let heard = listen(wav);
    if heard.as_ref().is_some_and(Heard::is_nothing) {
        return Ok((String::new(), 0.0));
    }
    let seconds = heard.map_or(0.0, |h| h.seconds);
    let limit = Duration::from_secs(60) + Duration::from_secs_f64(seconds.min(600.0));
    Ok((clean(&api.hear(wav, limit, stop)?), seconds))
}

fn size(file: &Path) -> u64 {
    fs::metadata(file).map_or(0, |m| m.len())
}

fn broken_pack() -> String {
    t!("Gói nghe đang bị lỗi. Bạn xóa gói rồi tải lại ở Cài đặt, mục AI và giọng nói nhé.").into()
}

fn lost(l: Lost) -> Oops {
    Oops(match l {
        Lost::Stopped => t!("Đã dừng tải. Phần đã tải vẫn còn, lần sau mình tải tiếp.").into(),
        Lost::Busy => t!("Gói nghe đang được tải rồi.").into(),
        Lost::Offline => t!("Mất mạng giữa chừng. Phần đã tải vẫn còn, bấm Tải về để tải tiếp nhé.").into(),
        Lost::Gone => t!("Nơi tải không còn gói này. Bạn cập nhật BlitzBlitz rồi thử lại nhé.").into(),
        Lost::Wrong => t!("Gói tải về bị hỏng nên mình đã bỏ. Bấm Tải về để tải lại nhé.").into(),
        Lost::Disk(e) if e.kind() == io::ErrorKind::StorageFull => {
            t!("Ổ đĩa hết chỗ. Gói nghe cần khoảng 500 MB, bạn dọn bớt rồi bấm Tải về nhé.").into()
        }
        Lost::Disk(_) => t!("Không ghi được vào thư mục của app. Bạn thử lại sau một lát nhé.").into(),
    })
}

/// Giải nén những file mà `keep` nhận, đặt thẳng vào `to`. Gói có đường dẫn trỏ ra ngoài thì bỏ cả gói.
fn unzip(zip: &Path, to: &Path, keep: impl Fn(&str) -> bool) -> Result<(), Lost> {
    let file = File::open(zip).map_err(Lost::Disk)?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| Lost::Wrong)?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|_| Lost::Wrong)?;
        let path = entry.enclosed_name().ok_or(Lost::Wrong)?;
        let Some(name) = path.file_name().and_then(|n| n.to_str()).filter(|n| entry.is_file() && keep(n)) else { continue };
        let mut out = File::create(to.join(name)).map_err(Lost::Disk)?;
        io::copy(&mut entry, &mut out).map_err(Lost::Disk)?;
    }
    Ok(())
}

struct Heard {
    seconds: f64,
    quiet: bool,
}

impl Heard {
    /// Đưa đoạn im lặng cho model nghe thì nó bịa ra lời chào của các kênh video.
    fn is_nothing(&self) -> bool {
        self.quiet || self.seconds < 0.3
    }
}

/// Độ dài và độ to của file WAV PCM 16 bit. Kiểu khác thì `None`, để whisper tự lo.
fn listen(wav: &[u8]) -> Option<Heard> {
    let u16_at = |i: usize| Some(u16::from_le_bytes(wav.get(i..i + 2)?.try_into().ok()?));
    let u32_at = |i: usize| Some(u32::from_le_bytes(wav.get(i..i + 4)?.try_into().ok()?) as usize);
    if wav.get(..4)? != b"RIFF" || wav.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut at = 12;
    let mut each_second = None;
    loop {
        let (name, len) = (wav.get(at..at + 4)?, u32_at(at + 4)?);
        let body = at + 8;
        if name == b"fmt " {
            // 1 là PCM, 0xFFFE là dạng mở rộng mà Windows hay ghi
            let pcm = matches!(u16_at(body)?, 1 | 0xFFFE) && u16_at(body + 14)? == 16;
            each_second = Some(u32_at(body + 8)?).filter(|n| pcm && *n >= 2);
        } else if name == b"data" {
            let each_second = each_second?;
            // Chương trình ghi âm bị ngắt giữa chừng thì ghi sai độ dài, nên lấy theo file thật.
            let sound = &wav[body..wav.len().min(body.saturating_add(len))];
            let loudest = sound.chunks((each_second / 10).next_multiple_of(2)).map(loudness).fold(0.0, f64::max);
            return Some(Heard { seconds: sound.len() as f64 / each_second as f64, quiet: loudest < 0.002 });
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

/// Bỏ chú thích như `[âm nhạc]` và những câu whisper hay bịa khi không có tiếng người.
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
    use sha2::{Digest, Sha256};
    use std::io::{Cursor, Write};
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    fn zipped(files: &[(&str, &str)]) -> Vec<u8> {
        let mut w = ZipWriter::new(Cursor::new(vec![]));
        for (name, body) in files {
            w.start_file(*name, SimpleFileOptions::default()).unwrap();
            w.write_all(body.as_bytes()).unwrap();
        }
        w.finish().unwrap().into_inner()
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

    /// Gói giả: `whisper-cli.cmd` ghi lại tham số, nuốt stdin rồi in `said`.
    fn pack(name: &str, files: &[(&str, &str)], acts: &[Act]) -> Pack {
        let dir = crate::temp(&format!("voice {name}"));
        let item = |body: Vec<u8>, acts: &[Act]| Item {
            bytes: body.len() as u64,
            sha256: Sha256::digest(&body).iter().map(|b| format!("{b:02x}")).collect(),
            url: serve(body, acts).url,
        };
        Pack {
            // thư mục có dấu, như tên người dùng Windows
            dir: dir.join("Gói nghe"),
            program: item(zipped(files), &[Act::Whole]),
            model: item(vec![7; 900_000], acts),
            exe: "whisper-cli.cmd",
            pace: Pace { pause: Duration::from_millis(5), silence: Duration::from_secs(5) },
        }
    }

    const SCRIPT: &str = "@echo off\r\necho %* > args.txt\r\nfindstr \"^\" > nul\r\ntype \"%~dp0ggml-said.dll\"\r\nexit /b 0\r\n";

    #[cfg(windows)]
    fn ready(name: &str, said: &str) -> Pack {
        let p = pack(name, &[("Release/whisper-cli.cmd", SCRIPT), ("Release/ggml-said.dll", said)], &[Act::Whole]);
        p.download(&mut |_| {}, &Stop::new()).unwrap();
        p
    }

    #[test]
    fn the_pack_downloads_unpacks_and_goes_away() {
        let files = [("Release/whisper-cli.cmd", SCRIPT), ("Release/ggml.dll", "x"), ("Release/SDL2.dll", "x"), ("Release/bench.exe", "x")];
        let p = pack("all", &files, &[Act::Cut(300_000), Act::Whole]);
        assert_eq!(p.state(), State::None);
        let mut seen = vec![];
        p.download(&mut |n| seen.push(n), &Stop::new()).unwrap();
        assert_eq!(p.state(), State::Ready);
        assert!(seen.is_sorted() && seen.last() == Some(&100), "{seen:?}");
        let mut names: Vec<_> = fs::read_dir(p.bin()).unwrap().map(|f| f.unwrap().file_name()).collect();
        names.sort();
        assert_eq!(names, ["ggml.dll", "whisper-cli.cmd"]);
        assert!(!p.zip().exists());

        fs::write(p.dir.join("cua-nguoi-dung.txt"), "giữ lại").unwrap();
        p.remove().unwrap();
        assert_eq!(p.state(), State::None);
        assert!(p.dir.join("cua-nguoi-dung.txt").exists());
    }

    #[test]
    fn a_stopped_download_is_shown_as_partly_done() {
        let p = pack("stop", &[("whisper-cli.cmd", SCRIPT)], &[Act::Hang(450_000), Act::Whole]);
        let stop = Stop::new();
        let button = stop.clone();
        let got = p.download(&mut |n| if n >= 40 { button.stop() }, &stop);
        assert!(got.unwrap_err().0.contains("tải tiếp"));
        assert!(matches!(p.state(), State::Part(1..=99)));
        p.download(&mut |_| {}, &Stop::new()).unwrap();
        assert_eq!(p.state(), State::Ready);
    }

    #[test]
    fn an_archive_that_points_outside_is_refused_whole() {
        let p = pack("slip", &[("whisper-cli.cmd", SCRIPT), ("../../ggml-evil.dll", "x")], &[Act::Whole]);
        assert!(p.download(&mut |_| {}, &Stop::new()).unwrap_err().0.contains("hỏng"));
        assert_eq!(p.state(), State::None);
        assert!(!p.bin().exists() && !p.dir.parent().unwrap().join("ggml-evil.dll").exists());
    }

    #[cfg(windows)]
    #[test]
    fn speech_becomes_clean_text() {
        let p = ready("speech", " Mai ba giờ chiều\n [âm nhạc]\n gọi cho Linh. (tiếng cười)\n");
        let file = p.dir.join("ghi âm.wav");
        fs::write(&file, wav(1.0, 0.3)).unwrap();
        assert_eq!(p.transcribe(&file, &Stop::new()).unwrap(), "Mai ba giờ chiều gọi cho Linh.");
        let args = fs::read_to_string(p.dir.join("args.txt")).unwrap();
        assert!(args.contains("-m ggml-small.bin -l auto -t "), "{args}");
        assert!(args.contains("-otxt -of - -f -"), "{args}");
    }

    #[cfg(windows)]
    #[test]
    fn silence_is_empty_without_even_asking() {
        let p = ready("silence", "Hãy subscribe cho kênh Ghiền Mì Gõ");
        let file = p.dir.join("im.wav");
        for quiet in [wav(2.0, 0.0), wav(2.0, 0.001), wav(0.1, 0.5)] {
            fs::write(&file, quiet).unwrap();
            assert_eq!(p.transcribe(&file, &Stop::new()).unwrap(), "");
            assert!(!p.dir.join("args.txt").exists());
        }
        // có tiếng động nhưng không có lời thì whisper hay bịa ra câu này
        fs::write(&file, wav(2.0, 0.2)).unwrap();
        assert_eq!(p.transcribe(&file, &Stop::new()).unwrap(), "");
        assert!(p.dir.join("args.txt").exists());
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
        let p = pack("none", &[], &[Act::Whole]);
        assert!(p.transcribe(Path::new("x.wav"), &Stop::new()).unwrap_err().0.contains("Tải về"));
    }

    #[test]
    fn a_wav_with_a_wrong_length_is_still_measured() {
        let mut broken = wav(1.0, 0.3);
        broken[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
        let heard = listen(&broken).unwrap();
        assert!(!heard.quiet && (heard.seconds - 1.0).abs() < 0.01);
        assert!(listen(b"RIFF").is_none());
        assert!(listen(b"RIFF\0\0\0\0WAVEjunk\xff\xff\xff\xff").is_none());
    }
}
