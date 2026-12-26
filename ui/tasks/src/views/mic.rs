//! Thu tiếng từ micro thành WAV 16 kHz một kênh, đúng thứ mà gói nghe đọc được.
use crate::prelude::*;
use blitz_core::wire::Oops;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AudioContext, AudioProcessingEvent, MediaStream, MediaStreamConstraints, MediaStreamTrack, ScriptProcessorNode};

const RATE: u32 = 16_000;
/// Số mẫu mỗi lần micro đưa sang, khoảng 0,1 giây.
const CHUNK: u32 = 4096;
/// Nhỏ hơn mức này là im lặng, cùng một ngưỡng với phần kiểm tra trong crate `ai`.
const SILENCE: f32 = 0.002;

/// Micro đã nghe được tới đâu. Mọi mốc là số mẫu tính từ lúc mở.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub len: usize,
    /// Hết mẩu cuối cùng to hẳn hơn tiếng ồn trong phòng: người dùng đang nói tới đây.
    pub loud: usize,
    /// Hết mẩu cuối cùng không im hẳn. Dùng khi cần chắc là không bỏ sót lời nói nhỏ.
    pub stir: usize,
}

/// Tiếng đã thu.
struct Sound {
    all: Vec<f32>,
    marks: Marks,
    /// Độ ồn của căn phòng lúc không ai nói.
    floor: f32,
}

impl Sound {
    fn new() -> Sound {
        Sound { all: vec![], marks: Marks::default(), floor: 0.005 }
    }

    fn take(&mut self, part: &[f32]) {
        self.all.extend(part);
        let level = (part.iter().map(|x| x * x).sum::<f32>() / part.len().max(1) as f32).sqrt();
        self.marks.len = self.all.len();
        if level >= SILENCE {
            self.marks.stir = self.marks.len;
        }
        if level > (self.floor * 3.0).max(SILENCE * 2.0) {
            self.marks.loud = self.marks.len;
        }
        // Lặng đi thì tin ngay; ồn lên thì tăng từ từ, để một câu nói dài không bị coi là tiếng ồn.
        self.floor = if level < self.floor { level } else { self.floor + (level - self.floor) * 0.003 };
    }
}

/// Micro đang mở. Bỏ giá trị này đi là tắt micro.
pub struct Mic {
    stream: MediaStream,
    ctx: AudioContext,
    node: ScriptProcessorNode,
    rate: f64,
    on: Cell<bool>,
    sound: Rc<RefCell<Sound>>,
    _hear: Closure<dyn FnMut(AudioProcessingEvent)>,
}

impl Mic {
    /// `id` là micro đã chọn trong Cài đặt. Trống hoặc đã rút ra thì dùng micro mặc định của máy.
    pub async fn open(id: &str) -> Result<Mic, Oops> {
        let stream = match ask(id).await {
            Err(e) if !id.is_empty() && missing(&e) => ask("").await,
            got => got,
        }
        .map_err(why)?;
        Mic::listen(&stream).inspect_err(|_| hush(&stream))
    }

    fn listen(stream: &MediaStream) -> Result<Mic, Oops> {
        let ctx = AudioContext::new().map_err(why)?;
        let source = ctx.create_media_stream_source(stream).map_err(why)?;
        let node = ctx
            .create_script_processor_with_buffer_size_and_number_of_input_channels_and_number_of_output_channels(CHUNK, 1, 1)
            .map_err(why)?;
        let sound = Rc::new(RefCell::new(Sound::new()));
        let keep = sound.clone();
        let hear = Closure::<dyn FnMut(AudioProcessingEvent)>::new(move |e: AudioProcessingEvent| {
            if let Ok(part) = e.input_buffer().and_then(|b| b.get_channel_data(0)) {
                keep.borrow_mut().take(&part);
            }
        });
        node.set_onaudioprocess(Some(hear.as_ref().unchecked_ref()));
        source.connect_with_audio_node(&node).map_err(why)?;
        // Không nối ra loa thì trình duyệt không chạy khối này. Nó chỉ phát ra im lặng.
        node.connect_with_audio_node(&ctx.destination()).map_err(why)?;
        let _ = ctx.resume();
        // `stream.clone()` là hàm của trình duyệt: nó mở thêm một luồng micro nữa, và luồng gốc sẽ không ai tắt.
        let rate = ctx.sample_rate() as f64;
        Ok(Mic { stream: Clone::clone(stream), ctx, node, rate, on: Cell::new(true), sound, _hear: hear })
    }

    /// Số mẫu trong chừng này giây.
    pub fn span(&self, seconds: f64) -> usize {
        (self.rate * seconds) as usize
    }

    pub fn marks(&self) -> Marks {
        self.sound.borrow().marks
    }

    /// Một đoạn đã thu, thành file WAV. Micro vẫn nghe tiếp.
    pub fn cut(&self, piece: Range<usize>) -> Vec<u8> {
        wav(&resample(&self.sound.borrow().all[piece], self.rate))
    }

    /// Tắt micro, những gì đã thu vẫn còn.
    pub fn stop(&self) {
        if self.on.replace(false) {
            self.node.set_onaudioprocess(None);
            let _ = self.node.disconnect();
            hush(&self.stream);
            let _ = self.ctx.close();
        }
    }
}

impl std::ops::Drop for Mic {
    fn drop(&mut self) {
        self.stop();
    }
}

async fn ask(id: &str) -> Result<MediaStream, JsValue> {
    let mut audio = serde_json::json!({ "channelCount": 1, "echoCancellation": true, "noiseSuppression": true });
    if !id.is_empty() {
        // Phải là `exact`: với `ideal`, trình duyệt cứ lấy micro mặc định.
        audio["deviceId"] = serde_json::json!({ "exact": id });
    }
    let want = MediaStreamConstraints::new();
    want.set_audio(&js_sys::JSON::parse(&audio.to_string())?);
    let opening = window().navigator().media_devices()?.get_user_media_with_constraints(&want)?;
    Ok(JsFuture::from(opening).await?.unchecked_into())
}

fn hush(stream: &MediaStream) {
    stream.get_tracks().iter().for_each(|t| t.unchecked_into::<MediaStreamTrack>().stop());
}

fn name_of(e: &JsValue) -> String {
    js_sys::Reflect::get(e, &"name".into()).ok().and_then(|n| n.as_string()).unwrap_or_default()
}

/// Máy không có micro này.
fn missing(e: &JsValue) -> bool {
    matches!(name_of(e).as_str(), "NotFoundError" | "OverconstrainedError")
}

fn why(e: JsValue) -> Oops {
    Oops(match name_of(&e).as_str() {
        "NotAllowedError" | "SecurityError" => t!("App chưa được dùng micro. Bạn cho phép micro trong cài đặt của máy rồi thử lại nhé.").into(),
        "NotFoundError" | "OverconstrainedError" => t!("Không thấy micro nào trên máy. Bạn cắm micro rồi thử lại nhé.").into(),
        "NotReadableError" => t!("App khác đang giữ micro. Bạn tắt app đó rồi thử lại nhé.").into(),
        _ => t!("Không mở được micro. Bạn thử lại nhé.").into(),
    })
}

/// Đổi về 16 kHz. Mỗi mẫu mới là trung bình của đoạn cũ mà nó phủ lên, nên tiếng cao không bị gập thành tiếng rè.
fn resample(from: &[f32], rate: f64) -> Vec<f32> {
    let step = rate / RATE as f64;
    let one = |i: usize| {
        let (a, b) = (i as f64 * step, (i + 1) as f64 * step);
        let last = (b.ceil() as usize).min(from.len());
        let part = |k: usize| from[k] as f64 * (((k + 1) as f64).min(b) - (k as f64).max(a));
        ((a as usize..last).map(part).sum::<f64>() / step) as f32
    };
    (0..(from.len() as f64 / step) as usize).map(one).collect()
}

/// WAV một kênh, 16 bit.
fn wav(sound: &[f32]) -> Vec<u8> {
    let size = sound.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    // PCM, một kênh.
    out.extend([1u16, 1].iter().flat_map(|n| n.to_le_bytes()));
    out.extend([RATE, RATE * 2].iter().flat_map(|n| n.to_le_bytes()));
    // Mỗi mẫu 2 byte, 16 bit.
    out.extend([2u16, 16].iter().flat_map(|n| n.to_le_bytes()));
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    out.extend(sound.iter().flat_map(|x| ((x.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_second_stays_one_second_at_any_microphone_rate() {
        for rate in [8_000.0, 16_000.0, 44_100.0, 48_000.0] {
            let sound = vec![0.5; rate as usize];
            let got = resample(&sound, rate);
            assert!(got.len().abs_diff(RATE as usize) <= 1, "{rate}: {}", got.len());
            assert!(got.iter().all(|x| (x - 0.5).abs() < 1e-4), "{rate}");
        }
    }

    #[test]
    fn a_voice_tone_survives_and_a_whistle_above_the_new_range_fades() {
        let loud = |hz: f64| {
            let sound: Vec<f32> = (0..48_000).map(|i| (std::f64::consts::TAU * hz * i as f64 / 48_000.0).sin() as f32).collect();
            let got = resample(&sound, 48_000.0);
            (got.iter().map(|x| (x * x) as f64).sum::<f64>() / got.len() as f64).sqrt()
        };
        assert!(loud(300.0) > 0.7);
        assert!(loud(16_000.0) < 0.01);
    }

    #[test]
    fn a_pause_is_told_apart_from_speech_even_in_a_noisy_room() {
        let mut s = Sound::new();
        let piece = |level: f32| vec![level; 100];
        (0..5).for_each(|_| s.take(&piece(0.0005)));
        assert_eq!(s.marks, Marks { len: 500, loud: 0, stir: 0 });
        (0..100).for_each(|_| s.take(&piece(0.1)));
        assert_eq!((s.marks.loud, s.marks.stir), (10_500, 10_500));
        // Tiếng quạt vẫn còn đó khi người nói ngừng.
        let mut s = Sound::new();
        (0..200).for_each(|_| s.take(&piece(0.01)));
        (0..10).for_each(|_| s.take(&piece(0.1)));
        (0..5).for_each(|_| s.take(&piece(0.01)));
        assert_eq!(s.marks, Marks { len: 21_500, loud: 21_000, stir: 21_500 });
    }

    #[test]
    fn the_file_says_sixteen_kilohertz_mono_and_its_true_length() {
        let file = wav(&[0.0, 1.0, -1.0, 2.0]);
        let u16_at = |i: usize| u16::from_le_bytes([file[i], file[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes([file[i], file[i + 1], file[i + 2], file[i + 3]]);
        assert_eq!((&file[..4], &file[8..16], &file[36..40]), (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..]));
        assert_eq!((u16_at(20), u16_at(22), u32_at(24), u32_at(28), u16_at(32), u16_at(34)), (1, 1, 16_000, 32_000, 2, 16));
        assert_eq!((u32_at(4), u32_at(40), file.len()), (44, 8, 52));
        let sound: Vec<i16> = file[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        assert_eq!(sound, [0, i16::MAX, -i16::MAX, i16::MAX]);
    }
}
