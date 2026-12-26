//! Tiếng kêu ngắn, tạo bằng sóng âm nên không cần file.

use blitz_core::PomoKind;
use blitz_core::model::Bell;
use leptos::prelude::*;
use std::time::Duration;
use wasm_bindgen::JsValue;
use web_sys::{AudioContext, OscillatorType};

/// Cao độ (Hz), bắt đầu sau bao nhiêu giây, tắt dần trong bao nhiêu giây.
type Note = (f32, f64, f64);

/// Một đoạn nhạc chuông: loại sóng, to bao nhiêu, và các nốt.
#[derive(Debug, PartialEq)]
struct Tune {
    wave: OscillatorType,
    loud: f32,
    notes: Vec<Note>,
}

/// Tiếng nhắc giờ, kêu một lần. Điện thoại dùng đúng các nốt này: đổi ở `short` thì chạy `node scripts/bells.mjs`.
pub fn bell(bell: Bell) {
    if let Some(tune) = short(bell) {
        play(tune.wave, tune.loud, &tune.notes);
    }
}

fn short(bell: Bell) -> Option<Tune> {
    use OscillatorType::{Sine, Triangle};
    let (wave, loud, notes): (_, _, &[Note]) = match bell {
        Bell::Soft => (Sine, 0.22, &[(784.0, 0.0, 0.9), (1046.5, 0.16, 0.9), (1318.5, 0.32, 1.5)]),
        Bell::Wood => (Triangle, 0.5, &[(620.0, 0.0, 0.09), (460.0, 0.13, 0.11), (620.0, 0.4, 0.09), (460.0, 0.53, 0.11)]),
        Bell::Cheer => (Triangle, 0.25, &[(523.3, 0.0, 0.16), (659.3, 0.11, 0.16), (784.0, 0.22, 0.16), (1046.5, 0.33, 0.7), (1318.5, 0.33, 0.7)]),
        Bell::Silent => return None,
    };
    Some(Tune { wave, loud, notes: notes.to_vec() })
}

/// Chuông khi hết một lượt Pomodoro. To và dài hơn tiếng nhắc giờ, vì lúc này người dùng đang cắm cúi làm việc khác.
/// Hết lượt làm thì đi lên rồi lặp lại, hết giờ nghỉ thì đi xuống và ngắn hơn, nên nghe là biết vừa hết lượt gì.
pub fn chime(bell: Bell, over: PomoKind) {
    if let Some(tune) = long(bell, over) {
        play(tune.wave, tune.loud, &tune.notes);
    }
}

fn long(bell: Bell, over: PomoKind) -> Option<Tune> {
    use OscillatorType::{Sine, Triangle};
    let work = over.is_work();
    // Một câu nhạc, lặp lại mấy lần, câu sau cách câu trước bao nhiêu giây.
    let (wave, loud, phrase, times, every): (_, _, &[Note], _, _) = match (bell, work) {
        (Bell::Soft, true) => (Sine, 0.5, &[(784.0, 0.0, 1.0), (1046.5, 0.18, 1.0), (1318.5, 0.36, 1.6)], 3, 1.5),
        (Bell::Soft, false) => (Sine, 0.5, &[(1318.5, 0.0, 0.9), (1046.5, 0.2, 0.9), (784.0, 0.4, 1.5)], 2, 1.5),
        (Bell::Wood, true) => (Triangle, 0.8, &[(620.0, 0.0, 0.1), (460.0, 0.14, 0.13), (620.0, 0.42, 0.1), (460.0, 0.56, 0.13)], 3, 1.1),
        (Bell::Wood, false) => (Triangle, 0.8, &[(460.0, 0.0, 0.12), (460.0, 0.22, 0.12), (620.0, 0.44, 0.16)], 2, 1.1),
        (Bell::Cheer, true) => (
            Triangle,
            0.3,
            &[
                (523.3, 0.0, 0.16),
                (659.3, 0.12, 0.16),
                (784.0, 0.24, 0.2),
                (784.0, 0.44, 0.14),
                (1046.5, 0.58, 0.9),
                (1318.5, 0.58, 0.9),
                (1568.0, 0.58, 0.9),
            ],
            2,
            1.6,
        ),
        (Bell::Cheer, false) => (Triangle, 0.34, &[(1046.5, 0.0, 0.16), (784.0, 0.13, 0.16), (1046.5, 0.26, 0.6), (1318.5, 0.26, 0.6)], 2, 1.0),
        (Bell::Silent, _) => return None,
    };
    let again = |i: i32| phrase.iter().map(move |(pitch, after, long)| (*pitch, after + f64::from(i) * every, *long));
    Some(Tune { wave, loud, notes: (0..times).flat_map(again).collect() })
}

/// Zét nhảy lên.
pub fn hop() {
    play(OscillatorType::Sine, 0.12, &[(520.0, 0.0, 0.08), (780.0, 0.05, 0.1)]);
}

/// Zét chạm khối.
pub fn bump() {
    play(OscillatorType::Triangle, 0.3, &[(170.0, 0.0, 0.12)]);
}

/// Con thú nhai.
pub fn munch() {
    play(OscillatorType::Triangle, 0.16, &[(240.0, 0.0, 0.06), (190.0, 0.18, 0.06), (250.0, 0.36, 0.06), (180.0, 0.54, 0.06)]);
}

/// Con thú rù rù khi được vuốt.
pub fn purr() {
    play(OscillatorType::Triangle, 0.2, &[(92.0, 0.0, 0.16), (84.0, 0.14, 0.16), (92.0, 0.28, 0.16), (84.0, 0.42, 0.2)]);
}

/// Chọc nó, hay giật dây đèn.
pub fn pop() {
    play(OscillatorType::Sine, 0.12, &[(660.0, 0.0, 0.05)]);
}

/// Con vịt cao su.
pub fn quack() {
    play(OscillatorType::Sawtooth, 0.07, &[(430.0, 0.0, 0.09), (330.0, 0.08, 0.12)]);
}

/// Bốn nốt của trò Nhớ tiếng: đồ, mi, son, đô.
pub fn sing(note: usize) {
    const PITCH: [f32; 4] = [523.25, 659.25, 783.99, 1046.5];
    play(OscillatorType::Sine, 0.16, &[(PITCH[note % PITCH.len()], 0.0, 0.34)]);
}

fn play(kind: OscillatorType, loud: f32, notes: &[Note]) {
    // Máy không có loa thì thôi, hình vẫn còn đó.
    let _ = try_play(kind, loud, notes);
}

fn try_play(kind: OscillatorType, loud: f32, notes: &[Note]) -> Result<(), JsValue> {
    let ctx = AudioContext::new()?;
    // Cửa sổ chưa ai bấm vào thì trình duyệt mở loa ở trạng thái tạm dừng.
    drop(ctx.resume());
    let from = ctx.current_time() + 0.02;
    for &(pitch, after, long) in notes {
        let (wave, volume) = (ctx.create_oscillator()?, ctx.create_gain()?);
        let at = from + after;
        wave.set_type(kind);
        wave.frequency().set_value(pitch);
        volume.gain().set_value_at_time(loud, at)?;
        volume.gain().exponential_ramp_to_value_at_time(0.001, at + long)?;
        wave.connect_with_audio_node(&volume)?;
        volume.connect_with_audio_node(&ctx.destination())?;
        wave.start_with_when(at)?;
        wave.stop_with_when(at + long)?;
    }
    // Mở loa mà để đó thì máy tốn điện cả ngày.
    let end = length(notes) + 0.3;
    set_timeout(move || drop(ctx.close()), Duration::from_secs_f64(end));
    Ok(())
}

/// Từ nốt đầu tới lúc tắt hẳn, tính bằng giây.
fn length(notes: &[Note]) -> f64 {
    notes.iter().map(|(_, after, long)| after + long).fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mọi nốt đang ngân ở lúc `at` cộng lại to bao nhiêu. Tắt dần theo hàm mũ, đúng như lúc phát.
    fn loud_at(tune: &Tune, at: f64) -> f64 {
        let one = |(_, after, long): &Note| match (at - after) / long {
            gone @ 0.0..=1.0 => f64::from(tune.loud) * (0.001 / f64::from(tune.loud)).powf(gone),
            _ => 0.0,
        };
        tune.notes.iter().map(one).sum()
    }

    #[test]
    fn every_bell_but_silence_makes_a_sound_and_silence_makes_none() {
        for bell in Bell::ALL {
            let sounds = bell != Bell::Silent;
            assert_eq!(short(bell).is_some(), sounds);
            assert_eq!(long(bell, PomoKind::Work).is_some(), sounds);
            assert_eq!(long(bell, PomoKind::Long).is_some(), sounds);
        }
    }

    #[test]
    fn the_end_of_a_round_is_louder_and_longer_than_a_reminder_but_never_distorts() {
        for bell in [Bell::Soft, Bell::Wood, Bell::Cheer] {
            let once = short(bell).unwrap();
            for over in [PomoKind::Work, PomoKind::Rest] {
                let tune = long(bell, over).unwrap();
                assert!(tune.loud > once.loud && length(&tune.notes) > length(&once.notes), "{bell:?} {over:?}");
                assert!(length(&tune.notes) < 6.0, "{bell:?} {over:?}");
                let peak = (0..6000).map(|ms| loud_at(&tune, f64::from(ms) / 1000.0)).fold(0.0, f64::max);
                assert!((0.3..=1.0).contains(&peak), "{bell:?} {over:?} {peak}");
            }
        }
    }

    #[test]
    fn the_end_of_work_and_the_end_of_rest_sound_different() {
        for bell in [Bell::Soft, Bell::Wood, Bell::Cheer] {
            assert_ne!(long(bell, PomoKind::Work), long(bell, PomoKind::Rest));
            assert_eq!(long(bell, PomoKind::Rest), long(bell, PomoKind::Long));
        }
    }
}
