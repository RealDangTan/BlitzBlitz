//! Màu người dùng tự chọn cho một món trên Board, ngoài các màu có sẵn của [`Hue`].

use crate::model::Hue;

/// Một màu `#rrggbb`, và cả bộ sắc độ pha từ nó. Bộ này có cùng tên với bộ của mỗi [`Hue`] trong `bz.css`, nên component
/// nào tô được một `Hue` thì cũng tô được màu tự chọn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paint(u32);

/// Nền thẻ ở bản tối, để pha các sắc nhạt.
const NIGHT: u32 = 0x1e2239;
const WHITE: u32 = 0xffffff;
const NAMES: [&str; 8] = ["--face", "--edge", "--hink", "--tint", "--halo", "--light", "--tink", "--fill"];

impl Paint {
    /// `None` khi `code` không phải `#rrggbb`, kể cả khi trống.
    pub fn read(code: &str) -> Option<Paint> {
        let hex = code.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
        u32::from_str_radix(hex, 16).ok().map(Paint)
    }

    /// Mặt của một màu có sẵn.
    pub fn of(hue: Hue) -> Paint {
        Paint(match hue {
            Hue::Yellow => 0xffd21f,
            Hue::Sky => 0x4cc3ff,
            Hue::Coral => 0xff8a65,
            Hue::Grape => 0xc794ff,
            Hue::Mint => 0x5fdd9d,
            Hue::Pink => 0xff8fc0,
            Hue::Gray => 0xc9cfe6,
        })
    }

    pub fn code(self) -> String {
        format!("#{:06x}", self.0)
    }

    /// Màu có sẵn gần với màu này nhất.
    pub fn nearest(self) -> Hue {
        let far = |hue: &Hue| {
            let other = channels(Paint::of(*hue).0);
            channels(self.0).iter().zip(other).map(|(a, b)| (a - b).powi(2)).sum::<f64>() as u64
        };
        Hue::PICK.into_iter().min_by_key(far).unwrap_or_default()
    }

    /// Một sắc độ của màu này ở bản sáng và bản tối, theo tên trong CSS.
    pub fn tone(self, name: &str) -> (u32, u32) {
        let c = self.0;
        match name {
            "--edge" => both(mix(c, 0, 0.78)),
            "--hink" => both(if self.is_light() { mix(c, 0, 0.28) } else { WHITE }),
            "--tint" => (mix(c, WHITE, 0.15), mix(c, NIGHT, 0.15)),
            "--halo" => (mix(c, WHITE, 0.2), mix(c, NIGHT, 0.24)),
            "--light" => (mix(c, WHITE, 0.69), mix(c, NIGHT, 0.42)),
            "--tink" => (mix(c, 0, 0.28), mix(c, WHITE, 0.42)),
            "--fill" => (c, mix(c, NIGHT, 0.58)),
            _ => both(c),
        }
    }

    /// Cả bộ, viết để đặt vào `style` của món.
    pub fn css(self) -> String {
        let one = |name: &str| match self.tone(name) {
            (day, night) if day == night => format!("{name}: #{day:06x}"),
            (day, night) => format!("{name}: light-dark(#{day:06x}, #{night:06x})"),
        };
        NAMES.map(one).join("; ")
    }

    /// Đủ sáng để chữ đậm màu dễ đọc hơn chữ trắng.
    fn is_light(self) -> bool {
        let line = |v: f64| {
            let v = v / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        let [r, g, b] = channels(self.0).map(line);
        0.2126 * r + 0.7152 * g + 0.0722 * b > 0.21
    }
}

fn both(c: u32) -> (u32, u32) {
    (c, c)
}

fn channels(c: u32) -> [f64; 3] {
    [16, 8, 0].map(|by| f64::from((c >> by) & 0xff))
}

/// `part` phần của `c`, còn lại là `base`.
fn mix(c: u32, base: u32, part: f64) -> u32 {
    let (c, base) = (channels(c), channels(base));
    (0..3).fold(0, |all, n| (all << 8) | (base[n] + (c[n] - base[n]) * part).round() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_full_code_is_a_colour() {
        assert_eq!(Paint::read("#1B3a2a").map(Paint::code), Some("#1b3a2a".into()));
        assert!(["", "#fff", "1b3a2a", "#+12345", "#1b3a2a; x", "red"].iter().all(|c| Paint::read(c).is_none()));
    }

    #[test]
    fn the_ready_colours_are_those_of_the_css() {
        let css = include_str!("../../ui/app/assets/bz.css");
        for hue in Hue::PICK.into_iter().chain([Hue::Gray]) {
            assert!(css.contains(&format!("[data-hue=\"{}\"]{{--face:{}", hue.as_str(), Paint::of(hue).code())), "{hue:?}");
            assert!(Paint::of(hue).nearest() == hue || hue == Hue::Gray);
        }
    }

    #[test]
    fn words_stay_readable_on_any_colour() {
        let words = |code: &str| Paint::read(code).unwrap().tone("--hink").0;
        assert_eq!((words("#1b3a2a"), words("#2560f0"), words("#000000")), (WHITE, WHITE, WHITE));
        assert_eq!((words("#ffffff"), words("#ffd21f")), (0x474747, 0x473b09));
    }

    #[test]
    fn a_colour_comes_with_a_set_for_the_dark_side() {
        let css = Paint::read("#4cc3ff").unwrap().css();
        assert!(css.starts_with("--face: #4cc3ff; --edge: #3b98c7; ") && css.contains("--tint: light-dark(#e4f6ff, #253a57)"), "{css}");
    }
}
