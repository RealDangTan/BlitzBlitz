//! Âm nền: mưa, quán cà phê, sóng, lửa trại, rừng cây, quạt máy. Máy tự tính ra tiếng nên không có file nào phải tải.
//!
//! Mỗi tiếng là một đoạn [`LONG`] giây tính sẵn một lần rồi để loa tự lặp lại. Nhờ vậy lúc đang phát không cần đồng hồ
//! nào của trang: cửa sổ có ẩn đi thì tiếng vẫn đều.

use blitz_core::wire::Air;
use leptos::prelude::set_timeout;
use std::f32::consts::{PI, TAU};
use std::time::Duration;
use wasm_bindgen::JsValue;
use web_sys::{AudioContext, AudioScheduledSourceNode, GainNode};

/// Mỗi giây chừng này mẫu. Âm nền không cần tiếng thật cao, mà tính ít hơn nửa thì bấm là nghe ngay.
const RATE: usize = 24_000;
const LONG: usize = 16;
/// Cuối đoạn hòa vào đầu đoạn trong chừng này mẫu, để không nghe thấy chỗ nối.
const SEAM: usize = RATE / 2;
/// Độ to chung của mọi tiếng, thấp vừa đủ để bật cả sáu mà loa không vỡ.
const LOUD: f32 = 0.09;
/// Tiếng to lên và nhỏ đi trong bao nhiêu giây.
const IN: f64 = 1.2;
const OUT: f64 = 0.8;

/// Một tiếng đang phát.
struct Voice {
    air: Air,
    source: AudioScheduledSourceNode,
    volume: GainNode,
}

/// Loa của âm nền. Chỉ mở khi có tiếng để phát, im thì đóng hẳn cho máy khỏi tốn điện.
#[derive(Default)]
pub struct Room(Option<(AudioContext, Vec<Voice>)>);

impl Room {
    /// Phát đúng những tiếng này: tiếng mới thì to dần lên, tiếng thôi không nghe nữa thì nhỏ dần đi.
    pub fn play(&mut self, want: &[Air]) -> Result<(), JsValue> {
        if want.is_empty() {
            return self.hush();
        }
        if self.0.is_none() {
            self.0 = Some((AudioContext::new()?, Vec::new()));
        }
        let Some((ctx, voices)) = &mut self.0 else { return Ok(()) };
        // Cửa sổ chưa ai bấm vào thì trình duyệt mở loa ở trạng thái tạm dừng.
        drop(ctx.resume());
        let (keep, gone): (Vec<_>, Vec<_>) = std::mem::take(voices).into_iter().partition(|v| want.contains(&v.air));
        *voices = keep;
        for voice in gone {
            voice.leave(ctx)?;
        }
        for air in want {
            if !voices.iter().any(|v| v.air == *air) {
                voices.push(Voice::enter(ctx, *air)?);
            }
        }
        Ok(())
    }

    fn hush(&mut self) -> Result<(), JsValue> {
        let Some((ctx, voices)) = self.0.take() else { return Ok(()) };
        let left = voices.iter().try_for_each(|v| v.leave(&ctx));
        // Bấm phát lại ngay lúc này thì được một loa mới, loa này cứ nhỏ dần rồi đóng.
        set_timeout(move || drop(ctx.close()), Duration::from_secs_f64(OUT + 0.3));
        left
    }
}

impl Voice {
    fn enter(ctx: &AudioContext, air: Air) -> Result<Voice, JsValue> {
        let sound = ctx.create_buffer(2, (LONG * RATE) as u32, RATE as f32)?;
        // Hai tai nghe hai đoạn khác nhau nên tiếng rộng ra chung quanh, không dồn vào giữa đầu.
        for ear in 0..2 {
            sound.copy_to_channel(&render(air, ear), ear as i32)?;
        }
        let (source, volume) = (ctx.create_buffer_source()?, ctx.create_gain()?);
        source.set_buffer(Some(&sound));
        source.set_loop(true);
        source.connect_with_audio_node(&volume)?;
        volume.connect_with_audio_node(&ctx.destination())?;
        let now = ctx.current_time();
        volume.gain().set_value_at_time(0.0, now)?;
        volume.gain().linear_ramp_to_value_at_time(1.0, now + IN)?;
        source.start()?;
        Ok(Voice { air, source: source.into(), volume })
    }

    fn leave(&self, ctx: &AudioContext) -> Result<(), JsValue> {
        let (gain, now) = (self.volume.gain(), ctx.current_time());
        // Có thể nó còn đang to dần: nhỏ đi từ đúng mức đang nghe.
        let loud = gain.value();
        gain.cancel_scheduled_values(now)?;
        gain.set_value_at_time(loud, now)?;
        gain.linear_ramp_to_value_at_time(0.0, now + OUT)?;
        self.source.stop_with_when(now + OUT)
    }
}

/// Số ngẫu nhiên lặp lại được: cùng một `seed` thì ra cùng một dãy.
struct Dice(u32);

impl Dice {
    fn new(seed: u32) -> Dice {
        Dice((seed + 1).wrapping_mul(0x9E37_79B9))
    }

    /// Từ 0 tới dưới 1.
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    fn within(&mut self, least: f32, most: f32) -> f32 {
        least + (most - least) * self.unit()
    }

    fn noise(&mut self) -> f32 {
        self.within(-1.0, 1.0)
    }

    /// Những lúc bất chợt trong cả đoạn, trung bình `often` lần mỗi giây, tính theo mẫu.
    fn moments(&mut self, often: f32) -> Vec<usize> {
        let (mut at, mut all) = (0.0, Vec::new());
        loop {
            at -= (1.0 - self.unit()).ln() / often;
            let i = (at * RATE as f32) as usize;
            if i >= LONG * RATE + SEAM {
                return all;
            }
            all.push(i);
        }
    }
}

/// Bộ lọc chỉ cho tiếng trầm hơn `cut` Hz đi qua.
fn low(cut: f32) -> impl FnMut(f32) -> f32 {
    let step = 1.0 - (-TAU * cut / RATE as f32).exp();
    let mut last = 0.0;
    move |x| {
        last += step * (x - last);
        last
    }
}

/// Bộ lọc chỉ cho tiếng quanh `mid` Hz đi qua; `sharp` càng lớn thì càng hẹp.
fn band(mid: f32, sharp: f32) -> impl FnMut(f32) -> f32 {
    let turn = TAU * mid / RATE as f32;
    let alpha = turn.sin() / (2.0 * sharp);
    let (a, b, c) = (alpha / (1.0 + alpha), -2.0 * turn.cos() / (1.0 + alpha), (1.0 - alpha) / (1.0 + alpha));
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    move |x| {
        let y = a * (x - x2) - b * y1 - c * y2;
        (x2, x1, y2, y1) = (x1, x, y1, y);
        y
    }
}

/// Cộng thêm một tiếng kéo dài cả đoạn; `f` nhận số giây tính từ đầu đoạn.
fn lay(out: &mut [f32], mut f: impl FnMut(f32) -> f32) {
    out.iter_mut().enumerate().for_each(|(i, x)| *x += f(i as f32 / RATE as f32));
}

/// Cộng thêm một tiếng ngắn dài `long` giây bắt đầu ở mẫu `at`; `f` nhận số giây tính từ lúc nó kêu.
fn drop_in(out: &mut [f32], at: usize, long: f32, mut f: impl FnMut(f32) -> f32) {
    let many = (long * RATE as f32) as usize;
    out.iter_mut().skip(at).take(many).enumerate().for_each(|(i, x)| *x += f(i as f32 / RATE as f32));
}

/// Một tiếng gõ trong, tắt dần: giọt nước, cái ly chạm đĩa.
fn ping(out: &mut [f32], at: usize, pitch: f32, fade: f32, loud: f32) {
    drop_in(out, at, fade * 6.0, |t| loud * (-t / fade).exp() * (TAU * pitch * t).sin());
}

/// Nhịp lên xuống từ 0 tới 1, mỗi giây `pace` lần.
fn sway(t: f32, pace: f32, from: f32) -> f32 {
    0.5 - 0.5 * (TAU * (pace * t + from)).cos()
}

/// Cả đoạn tiếng cho một tai, lặp lại được liền mạch.
fn render(air: Air, ear: u32) -> Vec<f32> {
    let mut d = Dice::new(air as u32 * 2 + ear);
    let mut out = vec![0.0; LONG * RATE + SEAM];
    match air {
        Air::Rain => rain(&mut out, &mut d),
        Air::Cafe => cafe(&mut out, &mut d),
        Air::Sea => sea(&mut out, &mut d, ear as f32 * 0.02),
        Air::Fire => fire(&mut out, &mut d),
        Air::Forest => forest(&mut out, &mut d),
        Air::Fan => fan(&mut out, &mut d),
    }
    level(sew(out))
}

fn rain(out: &mut [f32], d: &mut Dice) {
    let (mut top, mut bottom, mut deep) = (low(6000.0), low(700.0), low(160.0));
    lay(out, |_| {
        let x = d.noise();
        let hiss = top(x);
        0.5 * (hiss - bottom(hiss)) + 1.4 * deep(x)
    });
    for at in d.moments(30.0) {
        let (pitch, loud) = (d.within(900.0, 3200.0), 0.5 * d.unit().powi(3));
        ping(out, at, pitch, 0.006, loud);
    }
}

fn cafe(out: &mut [f32], d: &mut Dice) {
    let mut room = low(240.0);
    lay(out, |_| 0.7 * room(d.noise()));
    // Mỗi người một giọng: nhả từng tiếng, nói một lúc rồi nghỉ. Nghe ra tiếng người mà không ra lời nào.
    for _ in 0..6 {
        let (mut voice, mut bright) = (band(d.within(190.0, 520.0), 3.0), band(d.within(700.0, 1500.0), 4.0));
        let (talk, turn, from) = (d.within(2.8, 4.6), d.within(0.06, 0.2), d.unit());
        lay(out, |t| {
            let x = d.noise();
            (voice(x) + 0.35 * bright(x)) * sway(t, talk, from) * sway(t, turn, from).powi(2)
        });
    }
    for at in d.moments(0.35) {
        let (pitch, loud) = (d.within(2100.0, 3400.0), d.within(0.04, 0.16));
        ping(out, at, pitch, 0.07, loud);
        ping(out, at, pitch * 2.3, 0.03, loud * 0.6);
    }
}

/// `late` là tai này nghe trễ hơn tai kia bao nhiêu phần của một con sóng.
fn sea(out: &mut [f32], d: &mut Dice, late: f32) {
    let (mut top, mut bottom, mut deep) = (low(3800.0), low(420.0), low(260.0));
    let long = LONG as f32;
    lay(out, |t| {
        // Hai loạt sóng chồng lên nhau, mỗi loạt đi trọn số vòng trong cả đoạn nên lặp lại không bị hụt.
        let wave = (0.7 * sway(t, 3.0 / long, late).powi(3) + 0.45 * sway(t, 2.0 / long, 0.4 + late).powi(4)).min(1.0);
        let x = d.noise();
        let foam = top(x);
        (foam - bottom(foam)) * (0.05 + 0.6 * wave) + deep(x) * (0.9 + 1.3 * wave)
    });
}

fn fire(out: &mut [f32], d: &mut Dice) {
    let (mut deep, mut air) = (low(210.0), band(900.0, 0.7));
    lay(out, |t| {
        let x = d.noise();
        let lick = 0.6 + 0.4 * sway(t, 0.9, 0.0) * sway(t, 0.37, 0.3);
        (1.6 * deep(x) + 0.10 * air(x)) * lick
    });
    for at in d.moments(7.0) {
        // Phần lớn là tiếng tí tách nhỏ, thỉnh thoảng một tiếng nổ to.
        let (fade, loud) = (d.within(0.0008, 0.005), 0.12 + 1.1 * d.unit().powi(5));
        let mut dry = band(d.within(1400.0, 4200.0), 0.8);
        drop_in(out, at, fade * 6.0, |t| loud * (-t / fade).exp() * dry(d.noise()) * 2.0);
    }
}

fn forest(out: &mut [f32], d: &mut Dice) {
    let (mut wind, mut leaves) = (band(380.0, 0.6), band(3400.0, 0.7));
    lay(out, |t| {
        let x = d.noise();
        let gust = 0.35 + 0.65 * sway(t, 2.0 / LONG as f32, 0.1) * sway(t, 5.0 / LONG as f32, 0.6);
        (0.6 * wind(x) + 0.16 * leaves(x)) * gust
    });
    for at in d.moments(0.4) {
        // Một con chim hót vài tiếng liền, giọng nó giữ nguyên trong cả câu.
        let (pitch, bend, loud) = (d.within(2300.0, 4300.0), d.within(-900.0, 1100.0), d.within(0.05, 0.22));
        let (many, long) = (2 + (d.unit() * 4.0) as usize, d.within(0.05, 0.13));
        for n in 0..many {
            let start = at + (n as f32 * long * 1.7 * RATE as f32) as usize;
            drop_in(out, start, long, |t| {
                let gone = t / long;
                loud * (PI * gone).sin().powi(2) * (TAU * (pitch + 0.5 * bend * gone) * t).sin()
            });
        }
    }
}

fn fan(out: &mut [f32], d: &mut Dice) {
    let (mut wide, mut deep) = (low(900.0), low(150.0));
    lay(out, |t| {
        let x = d.noise();
        let beat = 0.9 + 0.1 * sway(t, 1.25, 0.0);
        (0.45 * wide(x) + 1.5 * deep(x)) * beat + 0.02 * (TAU * 50.0 * t).sin() + 0.012 * (TAU * 100.0 * t).sin()
    });
}

/// Bỏ phần thừa ở cuối, hòa nó vào đầu đoạn: chạy hết đoạn rồi quay lại đầu thì không nghe tiếng "bụp".
fn sew(mut x: Vec<f32>) -> Vec<f32> {
    let rest = x.split_off(LONG * RATE);
    for (i, (head, tail)) in x.iter_mut().zip(&rest).enumerate() {
        let part = i as f32 / SEAM as f32;
        *head = *head * part.sqrt() + tail * (1.0 - part).sqrt();
    }
    x
}

/// Đưa về cùng một độ to, và không đỉnh nào quá sức loa.
fn level(mut x: Vec<f32>) -> Vec<f32> {
    let peak = x.iter().fold(0.0_f32, |most, v| most.max(v.abs()));
    if peak > 0.0 {
        let gain = (LOUD / power(&x)).min(0.9 / peak);
        x.iter_mut().for_each(|v| *v *= gain);
    }
    x
}

/// Độ to trung bình của cả đoạn.
fn power(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_heard_and_never_breaks_the_speaker() {
        for air in Air::ALL {
            let x = render(air, 0);
            assert_eq!(x.len(), LONG * RATE);
            assert!(x.iter().all(|v| v.is_finite() && v.abs() <= 0.91), "{air:?}");
            assert!((0.02..=LOUD * 1.01).contains(&power(&x)), "{air:?} {}", power(&x));
        }
    }

    #[test]
    fn the_loop_has_no_jump_at_the_seam() {
        for air in Air::ALL {
            let x = render(air, 1);
            let step = |a: f32, b: f32| (a - b).abs();
            let most = x.windows(2).map(|w| step(w[0], w[1])).fold(0.0, f32::max);
            assert!(step(x[x.len() - 1], x[0]) <= most, "{air:?}");
        }
    }

    #[test]
    fn each_ear_and_each_sound_is_its_own() {
        assert_ne!(render(Air::Rain, 0), render(Air::Rain, 1));
        assert_ne!(render(Air::Rain, 0), render(Air::Sea, 0));
        assert_eq!(render(Air::Rain, 0), render(Air::Rain, 0));
    }
}
