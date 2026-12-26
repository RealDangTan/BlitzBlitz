//! Hình thu nhỏ của một board: mọi món rút lại thành vài nét, chữ nhỏ quá thì thành gạch ngang.

use crate::geo::{Rect, bound, near, num};
use crate::thing::{INK, Thing, WIRE_INK, What, pen, picture_url, plain, width_of};
use crate::wire::{Wire, wire_of};

/// Một nét của hình thu nhỏ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mark {
    pub d: String,
    pub hue: &'static str,
    pub turn: String,
    pub look: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub look: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shot {
    pub art: String,
    pub url: String,
    pub drawn: bool,
    pub slot: bool,
    pub round: f64,
    pub at: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mini {
    pub empty: bool,
    pub view: String,
    pub under: Vec<Mark>,
    pub over: Vec<Mark>,
    pub words: Vec<Line>,
    pub pics: Vec<Shot>,
}

fn round(v: f64) -> f64 {
    num(near(v * 10.0) / 10.0)
}

fn percent(v: f64) -> String {
    format!("{}%", num(near(v * 1000.0) / 10.0))
}

/// Hình chữ nhật bo góc.
fn rounded(x: f64, y: f64, w: f64, h: f64, r: f64) -> String {
    let q = r.min(w / 2.0).min(h / 2.0);
    format!(
        "M{} {}h{}a{q} {q} 0 0 1 {q} {q}v{}a{q} {q} 0 0 1 -{q} {q}h{}a{q} {q} 0 0 1 -{q} -{q}v{}a{q} {q} 0 0 1 {q} -{q}z",
        round(x + q),
        round(y),
        round(w - 2.0 * q),
        round(h - 2.0 * q),
        round(2.0 * q - w),
        round(2.0 * q - h)
    )
}

fn oval(x: f64, y: f64, w: f64, h: f64) -> String {
    format!("M{x} {}a{} {} 0 1 0 {w} 0a{} {} 0 1 0 -{w} 0z", y + h / 2.0, w / 2.0, h / 2.0, w / 2.0, h / 2.0)
}

/// Ngắt chữ thành dòng, mỗi dòng nhiều nhất `n` chữ.
fn wrap(text: &str, n: f64) -> Vec<String> {
    let mut out = vec![];
    for line in text.split('\n') {
        let mut rows: Vec<String> = vec![];
        for word in line.split(' ') {
            match rows.last_mut() {
                Some(row) if width_of(row) + 1.0 + width_of(word) <= n => {
                    row.push(' ');
                    row.push_str(word);
                }
                _ => rows.push(word.to_owned()),
            }
        }
        out.append(&mut rows);
    }
    out
}

fn mark(t: &Thing, r: &Rect, d: String, fill: &str, line: &str, wide: f64, fade: f64) -> Mark {
    let turn = match t.what() {
        What::Path => format!("translate({} {})", t.x, t.y),
        _ if t.tilt != 0.0 => format!("rotate({} {} {})", t.tilt, r.cx(), r.cy()),
        _ => String::new(),
    };
    let width = if line == "none" { String::new() } else { format!("; stroke-width: {}", round(wide)) };
    let fade = if fade < 1.0 { format!("; opacity: {fade}") } else { String::new() };
    Mark { d, hue: t.hue_word(), turn, look: format!("fill: {fill}; stroke: {line}{width}{fade}") }
}

pub fn mini(all: &[Thing]) -> Mini {
    let rect = |t: &Thing| {
        let (w, h) = t.size();
        let (w0, h0) = match t.what() {
            What::Pic => (220.0, 156.0),
            What::Text => (200.0, 34.0),
            What::Frame => (276.0, 220.0),
            _ => (w, h),
        };
        Rect { x: t.x, y: t.y, w: if w > 0.0 { w } else { w0 }, h: if h > 0.0 { h } else { h0 } }
    };
    let solid: Vec<(&Thing, Rect)> = all.iter().filter(|t| !t.is_link()).map(|t| (t, rect(t))).collect();
    let get = |id: &str| all.iter().find(|t| t.id == id);
    let wires: Vec<(&Thing, Wire)> = all.iter().filter(|t| t.is_link()).filter_map(|l| Some((l, wire_of(l, &get)?))).collect();
    let around = solid.iter().map(|(t, r)| {
        let tab = if t.what() == What::Frame { 22.0 } else { 0.0 };
        Rect::edges(r.x, r.y - tab, r.r(), r.b() + 6.0)
    });
    let threads = wires.iter().map(|(_, w)| w.span);
    let Some(r) = bound(around.chain(threads)) else {
        return Mini { empty: true, view: "0 0 640 400".into(), ..Mini::default() };
    };
    let wide = (r.w * 1.09).max(r.h * 1.1 * 1.6).max(620.0);
    let tall = wide / 1.6;
    let (x0, y0) = ((r.x + r.r() - wide) / 2.0, (r.y + r.b() - tall) / 2.0);
    // Một điểm ảnh của hình thu nhỏ dài bằng chừng này trên board.
    let px = wide / 330.0;
    let thin = (1.3 * px).max(3.0);
    let mut out = Mini { view: [x0, y0, wide, tall].map(|v| round(v).to_string()).join(" "), ..Mini::default() };
    for (l, w) in &wires {
        out.under.push(mark(&Thing::default(), &w.span, w.d.clone(), "none", pen(&l.ink_or(WIRE_INK)), thin, 1.0));
    }
    for (t, r) in &solid {
        draw(t, r, px, &mut out);
        if t.what() == What::Pic {
            let art = t.art();
            let url = picture_url(&art, true);
            out.pics.push(Shot {
                drawn: !art.is_empty() && url.is_none(),
                slot: art.is_empty(),
                round: if art == "sketch" { 0.0 } else { 5.0 },
                at: format!(
                    "left: {}; top: {}; width: {}; height: {}",
                    percent((r.x - x0) / wide),
                    percent((r.y - y0) / tall),
                    percent(r.w / wide),
                    percent(r.h / tall)
                ),
                url: url.unwrap_or_default(),
                art,
            });
        }
    }
    out
}

/// Gạch ngang thay cho chữ, dài ngắn đúng theo từng dòng.
struct Dashes {
    x: f64,
    y: f64,
    /// Số chữ mỗi dòng, bề rộng mỗi chữ, bề cao mỗi dòng.
    n: f64,
    one: f64,
    step: f64,
    most: f64,
    ink: &'static str,
}

fn dashes(t: &Thing, r: &Rect, l: Dashes, out: &mut Vec<Mark>) {
    for (i, line) in wrap(&plain(&t.words()), l.n).iter().take(l.most.max(0.0) as usize).enumerate().filter(|(_, line)| !line.is_empty()) {
        let d = format!("M{} {}h{}", l.x, round(l.y + i as f64 * l.step), round(width_of(line).min(l.n) * l.one));
        out.push(mark(t, r, d, "none", l.ink, 7.5, 0.55));
    }
}

fn tick(t: &Thing, r: &Rect, x: f64, y: f64, out: &mut Vec<Mark>) {
    let (fill, line) = if t.task.as_ref().is_some_and(|t| t.done) { ("#5fdd9d", "#2fb873") } else { ("var(--paper)", "var(--ink-4)") };
    out.push(mark(t, r, rounded(x, y, 24.0, 24.0, 7.0), fill, line, 3.5, 1.0));
}

fn draw(t: &Thing, r: &Rect, px: f64, out: &mut Mini) {
    let (x, y, w, h) = (r.x, r.y, r.w, r.h);
    let thin = (1.3 * px).max(3.0);
    let over = &mut out.over;
    match t.what() {
        What::Frame => {
            let pill = (w * 0.88).min(width_of(&t.text) * 9.0 + 40.0);
            out.under.push(mark(t, r, rounded(x, y, w, h, 22.0), "var(--tint)", "var(--face)", thin, 1.0));
            out.under.push(mark(t, r, rounded(x + 15.0, y - 22.0, pill, 38.0, 12.0), "var(--face)", "var(--edge)", 2.0, 1.0));
            out.under.push(mark(t, r, format!("M{} {}h{}", x + 35.0, y - 3.0, round(pill - 40.0)), "none", "var(--hink)", 7.0, 0.6));
        }
        What::Note => {
            over.push(mark(t, r, rounded(x, y + 5.0, w, h, 6.0), "var(--edge)", "none", 0.0, 1.0));
            over.push(mark(t, r, rounded(x, y, w, h, 6.0), "var(--face)", "none", 0.0, 1.0));
            let most = ((h - if t.task.is_some() { 60.0 } else { 24.0 }) / 23.0).floor();
            let l = Dashes { x: x + 16.0, y: y + 28.0, n: near(w / 11.7).max(6.0), one: 8.6, step: 23.0, most, ink: "var(--hink)" };
            dashes(t, r, l, over);
            if t.task.is_some() {
                tick(t, r, x + 14.0, y + h - 36.0, over);
            }
        }
        What::Box => {
            let (ink, face) = if t.hue.is_some() { ("var(--hink)", "var(--face)") } else { (pen(WIRE_INK), "var(--paper)") };
            let shape = match t.look_or("round") {
                "rect" => rounded(x, y, w, h, 3.0),
                "oval" => oval(x, y, w, h),
                "diamond" => {
                    let (a, b) = (w / 2.0, h / 2.0);
                    format!("M{} {y}l{a} {b}l-{a} {b}l-{a} -{b}z", x + a)
                }
                _ => rounded(x, y, w, h, 18.0),
            };
            over.push(mark(t, r, shape, face, ink, thin, 1.0));
            let n = (w - 36.0).min(width_of(&t.text) * 8.6);
            if n > 0.0 {
                over.push(mark(t, r, format!("M{} {}h{}", round(x + (w - n) / 2.0), y + h / 2.0, round(n)), "none", ink, 7.5, 0.7));
            }
        }
        What::Card => {
            over.push(mark(t, r, rounded(x, y, w, h, 18.0), "var(--blue)", "none", 0.0, 1.0));
            over.push(mark(t, r, rounded(x + 3.0, y + 3.0, w - 6.0, h - 12.0, 15.0), "var(--paper)", "none", 0.0, 1.0));
            over.push(mark(t, r, format!("M{} {}h110", x + 20.0, y + 26.0), "none", "var(--blue)", 7.0, 0.7));
            tick(t, r, x + 18.0, y + 48.0, over);
            dashes(t, r, Dashes { x: x + 58.0, y: y + 60.0, n: 26.0, one: 8.8, step: 25.0, most: 3.0, ink: pen(INK) }, over);
        }
        What::Dot => {
            let round = |dy: f64, k: f64| format!("M{} {}a{k} {k} 0 1 0 {} 0a{k} {k} 0 1 0 -{} 0z", x + w / 2.0 - k, y + h / 2.0 + dy, 2.0 * k, 2.0 * k);
            over.push(mark(t, r, round(3.0, w / 2.0), "#5fdd9d", "none", 0.0, 1.0));
            over.push(mark(t, r, round(0.0, w / 2.0 - 1.5), &t.ink_or("#4cc3ff"), "var(--paper)", 3.0, 1.0));
        }
        What::Path => over.push(mark(t, r, t.path.clone(), "none", pen(&t.ink_or(INK)), t.thick().max(1.4 * px), 1.0)),
        What::Text => text(t, r, px, out),
        What::Pic | What::Link => {}
    }
}

/// Chữ đủ to thì viết thật, nhỏ quá thì gạch ngang; chữ viết tay thì gợn sóng.
fn text(t: &Thing, r: &Rect, px: f64, out: &mut Mini) {
    let size = if t.item.size > 0.0 { t.item.size } else { 26.0 };
    let ink = pen(&t.ink_or(INK)).to_owned();
    let n = (r.w / (size * 0.37)).floor().max(4.0);
    for (i, line) in wrap(&t.text, n).into_iter().enumerate() {
        let i = i as f64;
        if size / px >= 13.0 {
            let font = if t.hand { format!("400 {size}px 'Patrick Hand', 'Segoe Print', cursive") } else { format!("800 {size}px Nunito, sans-serif") };
            let y = round(r.y + size * 0.86 + i * size * 1.12);
            out.words.push(Line { text: line, x: r.x, y, look: format!("fill: {ink}; font: {font}") });
            continue;
        }
        let k = near(width_of(&line) * size * 0.37 / 16.0).max(1.0);
        let run = if t.hand { format!("q4 -9 8 0t8 0{}", "t8 0".repeat(2 * k as usize - 2)) } else { format!("h{}", 16.0 * k) };
        let d = format!("M{} {}{run}", r.x, round(r.y + size * 0.6 + i * size * 1.12));
        out.over.push(mark(t, r, d, "none", &ink, size * if t.hand { 0.15 } else { 0.28 }, 0.85));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::model::{BoardItem, ItemKind};

    #[test]
    fn an_empty_board_has_a_placeholder() {
        let m = mini(&[]);
        assert!(m.empty && m.under.is_empty() && m.over.is_empty());
    }

    #[test]
    fn a_small_board_is_not_blown_up() {
        let note = Thing { item: BoardItem { x: 20.0, y: 40.0, text: "một".into(), ..BoardItem::default() }, task: None };
        assert_eq!(mini(&[note]).view, "-217 -80.7 620 387.5");
    }

    #[test]
    fn lines_break_between_words() {
        assert_eq!(wrap("một hai ba", 7.0), ["một hai", "ba"]);
        assert_eq!(wrap("dàiquácỡ\n", 4.0), ["dàiquácỡ", ""]);
    }

    #[test]
    fn a_flat_stroke_stays_flat() {
        let line = Thing { item: BoardItem { kind: ItemKind::Ink, w: 300.0, path: "M0 0L300 0".into(), ..BoardItem::default() }, task: None };
        assert_eq!(mini(&[line]).view, "-160 -190.7 620 387.5");
    }

    #[test]
    fn a_picture_without_a_file_is_a_slot() {
        let slot = Thing { item: BoardItem { kind: ItemKind::Image, w: 100.0, h: 60.0, ..BoardItem::default() }, task: None };
        assert!(mini(&[slot]).pics[0].slot);
    }
}
