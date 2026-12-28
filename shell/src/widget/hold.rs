//! Tấm nhắc của một Habit trên điện thoại khi app không mở: phủ cả màn hình, có bong bóng để nhấn giữ, rồi kể nhật ký.
//! Cùng cách xếp với `ui/parts/src/habit_pop.rs`. Rust tính chữ, nút, bong bóng và ô viết; `HoldBubble.kt` vẽ nền, tia sáng
//! và mọi thứ cử động, và lo việc nhấn giữ. Đơn vị là dp.

use super::card::{Ask, later};
use super::paint::{Area, Font, Ink, Pen, Text, WHITE, oval, tone, var};
use super::{Face, Tap};
use blitz_core::remind::{self, HabitFace, Reminder};
use blitz_core::rules::FEELS;
use blitz_core::{Clock, Data, Hue, feel, t};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// Tấm đang ở bước nào. `RemindActivity.kt` nhớ, vì ghi xong là lời nhắc đã hết hạn.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Đang chờ nhấn giữ.
    #[default]
    Ask,
    /// Vừa ghi xong, kèm phần thưởng.
    Won(String),
    /// Đang kể lại hôm nay, kèm mức sức đã chọn.
    Tell(u8),
}

/// Phần riêng của Habit trên tấm nhắc.
#[derive(Debug, Serialize)]
pub struct Hold {
    /// Tâm và bán kính của bong bóng.
    pub at: [f32; 3],
    /// Bong bóng, trong một ô vuông rộng hơn nó [`RIM`] ở mỗi bên.
    pub bubble: Face,
    /// Còn chờ nhấn giữ.
    pub open: bool,
    /// Màu của Habit: hai lớp nền, giấy, và mặt bong bóng.
    pub inks: [Ink; 4],
    /// Ô để gõ nhật ký.
    pub field: Option<Field>,
}

#[derive(Debug, Serialize)]
pub struct Field {
    pub at: Area,
    pub hint: &'static str,
    pub ink: Ink,
    pub pale: Ink,
}

/// Chỗ quanh bong bóng cho vòng Daily goal.
const RIM: f32 = 14.0;
/// Bong bóng nhỏ hơn cỡ này thì chỉ có icon.
const NAMED: f32 = 60.0;
/// Tên dài hơn chừng này chữ thì bong bóng cắt bớt, nên viết đủ ở trên.
const LONG: usize = 22;

/// Bong bóng con và ngôi sao quanh bong bóng, như `habit_pop.rs`: cách mép trái bao nhiêu phần, cao thấp so với tâm theo
/// bán kính, cỡ, màu.
const DOTS: [(f32, f32, f32, Hue); 6] = [
    (0.04, -0.62, 24.0, Hue::Sky),
    (0.88, -0.86, 18.0, Hue::Pink),
    (0.10, 0.52, 16.0, Hue::Mint),
    (0.84, 0.36, 28.0, Hue::Grape),
    (0.17, -1.12, 12.0, Hue::Yellow),
    (0.79, 0.98, 13.0, Hue::Coral),
];
const STARS: [(f32, f32, f32); 4] = [(0.13, -0.12, 20.0), (0.80, -0.38, 24.0), (0.20, 0.98, 16.0), (0.91, 0.82, 17.0)];

pub fn draw(data: &Data, clock: &Clock, r: &Reminder, ask: &Ask) -> Option<(Face, Hold)> {
    let d = remind::habit_face(data, clock, &r.id)?;
    // Còn chờ mà lời nhắc đã được trả lời ở nơi khác thì không còn gì để hiện.
    let card = match ask.step {
        Step::Ask => Some(remind::card(data, clock, std::slice::from_ref(r))?),
        _ => None,
    };
    let (w, h) = ask.size;
    let wide = (w - 32.0).min(480.0);
    let mut page = Page { pen: Pen::default(), d: &d, x: (w - wide) / 2.0, wide, w, y: ask.top + 8.0, end: h - ask.foot - 20.0 };
    let mut field = None;
    let (at, say) = match &ask.step {
        Step::Ask => {
            let card = card?;
            page.head("bell", &card.line, Some(Tap::Open(Some(card.go()))), ask.more);
            (page.wait(ask.picking), format!("{}, {}", d.title, card.line))
        }
        Step::Won(prize) => (page.cheer(prize), format!("{} {}. {prize}", d.cheer(), d.news())),
        Step::Tell(feel) => {
            page.head(&d.icon, &d.title, None, ask.more);
            let (at, room) = page.tell(*feel);
            field = Some(room);
            (at, t!("Hôm nay bạn làm thế nào?").to_owned())
        }
    };
    let inks = [tone(d.hue, "--halo"), tone(d.hue, "--tint"), var("--paper"), tone(d.hue, "--face")];
    let hold = Hold { at, bubble: bubble(&d, at[2]), open: ask.step == Step::Ask, inks, field };
    Some((Face { w, h, say, ops: page.pen.ops, taps: page.pen.taps }, hold))
}

/// Trang chữ và nút quanh bong bóng, xếp từ `y` xuống, không quá `end`.
struct Page<'a> {
    pen: Pen,
    d: &'a HabitFace,
    x: f32,
    wide: f32,
    /// Bề rộng cả màn hình.
    w: f32,
    y: f32,
    end: f32,
}

impl Page<'_> {
    fn words(&mut self, at: Area, text: &str, font: Font, size: f32, ink: Ink) {
        self.pen.text(Text::new(at, text, font, size, size * 1.25, ink).side(0.5).middle().shrink(12.0));
    }

    /// Dòng trên cùng: giờ nhắc hay tên Habit, còn mấy lời nhắc nữa, và nút đóng.
    fn head(&mut self, icon: &str, text: &str, open: Option<Tap>, more: usize) {
        let (x, y) = (self.x, self.y);
        let mut end = x + self.wide - 40.0;
        self.pen.icon("x", x + self.wide - 28.0, y + 11.0, 22.0, None, var("--ink-3"), 3.0);
        self.pen.tap([x + self.wide - 39.0, y, 44.0, 44.0], t!("Đóng"), Tap::Close);
        if more > 0 {
            end -= 36.0;
            self.pen.block([end, y + 11.0, 32.0, 22.0], 9.0, var("--sun-2"));
            self.words([end, y + 11.0, 32.0, 22.0], &format!("+{more}"), Font::Nunito, 13.0, var("--sun-ink"));
        }
        self.pen.icon(icon, x, y + 12.0, 20.0, Some(Ink::both(0xffd21f)), var("--sun-ink"), 2.0);
        let line = Text::new([x + 28.0, y, end - x - 34.0, 44.0], text, Font::Nunito, 18.0, 23.0, var("--ink-2"));
        self.pen.text(line.middle().shrink(13.0));
        if let Some(tap) = open {
            self.pen.tap([x, y, end - x, 44.0], t!("Mở trong BlitzBlitz"), tap);
        }
        self.y += 52.0;
    }

    /// Chỗ của bong bóng khi còn chờ nhấn giữ, và mép trên của chữ ngay dưới nó. `under` là bề cao của chữ và nút ở dưới.
    fn place(&self, under: f32) -> ([f32; 3], f32) {
        let room = (self.end - self.y - under).max(0.0);
        let r = (self.w * 0.34).min(self.end * 0.19).min(room / 2.0 - 16.0).clamp(40.0, 170.0);
        let half = r + (room / 2.0 - r).clamp(0.0, 58.0);
        // Phần dư chia cho hai phía, phía dưới nhiều hơn một chút.
        let top = self.y + (room - 2.0 * half).max(0.0) * 0.43;
        ([self.w / 2.0, top + half, r], top + 2.0 * half)
    }

    fn wait(&mut self, picking: bool) -> [f32; 3] {
        if self.d.title.chars().count() > LONG {
            let text = Text::new([self.x, self.y, self.wide, 50.0], &*self.d.title, Font::Baloo, 20.0, 25.0, var("--ink"));
            self.pen.text(text.side(0.5).middle().rows(2));
            self.y += 54.0;
        }
        let d = self.d;
        let facts = [("flame", Hue::Coral, &d.streak), ("calendar-check", Hue::Sky, &d.week), ("feather", Hue::Mint, &d.least)];
        let facts: Vec<_> = facts.into_iter().filter(|(.., text)| !text.is_empty()).collect();
        let rows = facts.len().div_ceil(2) as f32;
        let keys = if picking { 104.0 } else { 52.0 };
        let (at, mut y) = self.place(40.0 + rows * 40.0 + 14.0 + keys);
        self.toys(at);
        self.words([self.x, y, self.wide, 32.0], t!("Nhấn giữ để ghi"), Font::Baloo, 24.0, var("--ink"));
        y += 42.0;
        let wide = self.wide.min(380.0);
        for row in facts.chunks(2) {
            let each = if row.len() == 2 { (wide - 8.0) / 2.0 } else { wide };
            for (i, (icon, hue, text)) in row.iter().enumerate() {
                let chip = [(self.w - wide) / 2.0 + i as f32 * (each + 8.0), y, each, 34.0];
                self.pen.plate(chip, 17.0, var("--paper"), tone(*hue, "--light"), 2.0, 2.0);
                let inside = [chip[0] + 10.0, y, each - 20.0, 34.0];
                let text = Text::new(inside, text.as_str(), Font::Nunito, 15.0, 19.0, tone(*hue, "--tink"));
                self.pen.text(text.side(0.5).middle().shrink(11.0).icon(icon, 17.0, 6.0, 2.2));
            }
            y += 40.0;
        }
        let wide = self.wide.min(440.0);
        let (x, y) = ((self.w - wide) / 2.0, self.end - keys);
        if picking {
            later(&mut self.pen, x, y, wide);
        } else {
            self.pen.button([x, y, wide, 52.0], Hue::Gray, "clock", t!("Báo lại"), Tap::Pick);
        }
        at
    }

    fn cheer(&mut self, prize: &str) -> [f32; 3] {
        // Như lúc còn chờ, để bong bóng đứng yên khi chữ đổi.
        self.y += 52.0;
        let (at, y) = self.place(146.0);
        let (x, wide) = (self.x, self.wide);
        self.words([x, y, wide, 50.0], self.d.cheer(), Font::Baloo, 40.0, var("--ink"));
        let news = Text::new([x, y + 56.0, wide, 26.0], self.d.news(), Font::Nunito, 19.0, 25.0, var("--ink-2"));
        self.pen.text(news.side(0.5).middle().shrink(13.0).icon("flame", 22.0, 6.0, 2.2));
        if !prize.is_empty() {
            let text = Text::new([x, y + 92.0, wide, 50.0], prize, Font::Nunito, 17.0, 23.0, var("--sun-ink"));
            self.pen.text(text.side(0.5).rows(2));
        }
        at
    }

    /// Năm mức sức, ô viết và hai nút. Bàn phím mở lên thì chỗ hẹp lại: bỏ bong bóng trước, rồi tới hàng mức sức.
    fn tell(&mut self, feel: u8) -> ([f32; 3], Field) {
        const FEEL: f32 = 136.0;
        const LEAST: f32 = 72.0;
        let mut rest = self.end - self.y - (32.0 + LEAST + 12.0 + 52.0);
        let feels = rest >= FEEL;
        rest -= if feels { FEEL } else { 0.0 };
        let r = if rest >= 120.0 { 46.0 } else { 0.0 };
        rest -= if r > 0.0 { 120.0 } else { 0.0 };
        let tall = LEAST + rest.clamp(0.0, 90.0);
        let mut y = self.y + (rest - 90.0).max(0.0) * 0.3;
        let at = [self.w / 2.0, y + 56.0, r];
        y += if r > 0.0 { 120.0 } else { 0.0 };

        let (x, wide) = (self.x, self.wide);
        let title = |pen: &mut Pen, y: f32, text: &str| {
            pen.text(Text::new([x, y, wide, 24.0], text, Font::Baloo, 18.0, 23.0, var("--ink")).shrink(13.0));
        };
        if feels {
            title(&mut self.pen, y, t!("Sức hôm nay"));
            let each = (wide - 6.0 * f32::from(FEELS - 1)) / f32::from(FEELS);
            for n in 1..=FEELS {
                battery(&mut self.pen, [x + f32::from(n - 1) * (each + 6.0), y + 30.0, each, 92.0], n, n == feel);
            }
            y += FEEL;
        }
        title(&mut self.pen, y, t!("Hôm nay bạn làm thế nào?"));
        y += 32.0;
        self.pen.plate([x, y, wide, tall], 14.0, var("--paper"), var("--line"), 2.0, 5.0);
        let field = Field {
            at: [x + 14.0, y + 8.0, wide - 28.0, tall - 19.0],
            hint: t!("Làm được gì, vui chỗ nào, lần sau thử gì…"),
            ink: var("--ink"),
            pale: var("--ink-3"),
        };
        y += tall + 12.0;
        let skip = (wide * 0.36).round();
        self.pen.button([x, y, skip, 52.0], Hue::Gray, "x", t!("Bỏ qua"), Tap::Skip);
        // Đóng bằng đường nào cũng giữ phần đã viết, nên nút lưu cũng chỉ là đóng.
        self.pen.button([x + skip + 8.0, y, wide - skip - 8.0, 52.0], Hue::Mint, "check", t!("Lưu nhật ký"), Tap::Close);
        (at, field)
    }

    fn toys(&mut self, [_, cy, r]: [f32; 3]) {
        for (x, y, z, hue) in DOTS {
            let (x, y, z) = (x * self.w + z / 2.0, cy + y * r + z / 2.0, z / 2.0);
            self.pen.path(oval(x, y, z, z), Some(tone(hue, "--edge")), None, 0.0);
            let lip = (z / 3.5).ceil() / 2.0;
            self.pen.path(oval(x, y - lip, z, z - lip), Some(tone(hue, "--face")), None, 0.0);
        }
        for (x, y, z) in STARS {
            self.pen.icon("star", x * self.w, cy + y * r, z, Some(Ink::both(0xffd21f)), Ink::both(0xe0a800), 2.0);
        }
    }
}

/// Một mức sức: cục pin có mặt và tên. Bấm lại mức đang chọn là bỏ.
fn battery(pen: &mut Pen, at: Area, n: u8, on: bool) {
    let hue = feel::hue(n);
    let [x, y, w, h] = at;
    let (fill, rim, ink) = if on { (tone(hue, "--tint"), tone(hue, "--edge"), tone(hue, "--tink")) } else { (var("--paper"), var("--line"), var("--ink-2")) };
    pen.plate(at, 14.0, fill, rim, 2.0, 5.0);
    let size = 34.0;
    pen.push([0.0; 3], [x + (w - size) / 2.0, y + 11.0, size / 40.0], None);
    let (edge, line) = (tone(hue, "--edge"), tone(hue, "--hink"));
    pen.path(feel::CAP, Some(edge), Some(edge), 2.8);
    pen.plate([3.5, 4.5, 33.0, 43.0], 11.5, WHITE, edge, 3.0, 3.0);
    let full = f32::from(feel::fill(n));
    pen.block([8.5, 42.0 - full, 23.0, full], 6.5_f32.min(full / 2.0), tone(hue, "--face"));
    pen.path(feel::eyes(n), None, Some(line), 2.8);
    pen.path(feel::mouth(n), (n == FEELS).then_some(line), Some(line), 2.8);
    if n == FEELS {
        pen.path(feel::SPARKS, None, Some(edge), 2.8);
    }
    pen.pop();
    let name = Text::new([x + 3.0, y + h - 32.0, w - 6.0, 24.0], feel::name(n), Font::Nunito, 13.0, 16.0, ink);
    pen.text(name.side(0.5).middle().shrink(9.0));
    pen.tap(at, feel::name(n), Tap::Feel(if on { 0 } else { n }));
}

/// Bong bóng như ở màn Habit (`habit_bubble.rs`): vòng Daily goal, mặt nổi, icon, tên và số ngày.
fn bubble(d: &HabitFace, r: f32) -> Face {
    let c = r + RIM;
    let done = d.is_full();
    let (fill, foot, ink) = if done { ("--tint", "--light", "--tink") } else { ("--face", "--edge", "--hink") };
    let (fill, foot, ink) = (tone(d.hue, fill), tone(d.hue, foot), tone(d.hue, ink));
    let mut pen = Pen::default();
    pen.path(oval(c, c, r + 11.0, r + 11.0), Some(foot), None, 0.0);
    if !done {
        pen.path(oval(c, c, r + 7.0, r + 7.0), Some(var("--paper")), None, 0.0);
        if d.today > 0 {
            pen.path(arc(c, r + 5.0, d.today as f32 / d.goal as f32), None, Some(tone(d.hue, "--light")), 11.0);
        }
    }
    pen.path(oval(c, c, r, r), Some(foot), None, 0.0);
    let lip = (r * 0.1).round().max(5.0) / 2.0;
    pen.path(oval(c, c - lip, r, r - lip), Some(fill), None, 0.0);
    let (sx, sy) = (c - r * 0.43, c - r * 0.68);
    pen.push([-36.0, sx, sy], [0.0, 0.0, 1.0], None);
    pen.path(oval(sx, sy, r * 0.21, r * 0.1), Some(WHITE.fade(0.6)), None, 0.0);
    pen.pop();

    let named = r >= NAMED;
    let size = (r * if named { 0.62 } else { 0.95 }).round();
    let (big, small) = ((r * 0.235).clamp(14.0, 28.0), (r * 0.17).max(12.0));
    let wide = r * 1.6;
    // Bề rộng thật chỉ Kotlin đo được. Đoán dư một chút, để tên ngắn không bị hụt giữa.
    let rows = if d.title.chars().count() as f32 * big * 0.55 > wide { 2 } else { 1 };
    let (name, sub) = if named { (big * 1.15 * rows as f32, small * 1.3) } else { (0.0, 0.0) };
    let mut y = c - lip - (size + name + sub) / 2.0;
    if done {
        pen.icon("check", c - size / 2.0, y, size, None, ink, 3.4);
    } else {
        pen.icon(&d.icon, c - size / 2.0, y, size, Some(WHITE), ink, 1.9);
    }
    if named {
        y += size;
        pen.text(Text::new([c - wide / 2.0, y, wide, name], &*d.title, Font::Baloo, big, big * 1.15, ink).rows(rows).side(0.5));
        let (n, today, goal) = (d.days, d.today, d.goal);
        let text = match (n, goal) {
            (0, 0 | 1) => String::new(),
            (0, _) => t!("hôm\u{a0}nay\u{a0}{today}/{goal}", today, goal),
            (_, 0 | 1) => t!("{n}\u{a0}ngày", n),
            _ => t!("{n}\u{a0}ngày, {today}/{goal}", n, today, goal),
        };
        pen.text(Text::new([c - wide / 2.0, y + name, wide, sub], text, Font::Nunito, small, sub, ink).side(0.5).shrink(10.0));
    }
    let title = &d.title;
    let say = t!("{}, nhấn giữ để ghi", title);
    Face { w: 2.0 * c, h: 2.0 * c, say, ops: pen.ops, taps: vec![] }
}

/// Một phần `part` của vòng tròn, từ đỉnh đi theo chiều kim đồng hồ.
fn arc(c: f32, r: f32, part: f32) -> String {
    let (sin, cos) = (part.clamp(0.0, 0.999) * TAU).sin_cos();
    format!("M{c} {}A{r} {r} 0 {} 1 {} {}", c - r, u8::from(part > 0.5), c + r * sin, c - r * cos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arc_starts_at_the_top_and_goes_clockwise() {
        assert!(arc(50.0, 40.0, 0.25).starts_with("M50 10A40 40 0 0 1 90 "));
        assert!(arc(50.0, 40.0, 0.75).starts_with("M50 10A40 40 0 1 1 10 "));
    }
}
