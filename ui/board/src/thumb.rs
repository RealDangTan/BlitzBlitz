//! Hình thu nhỏ của một board: mọi món rút lại thành vài nét, chữ nhỏ quá thì thành gạch ngang.

use crate::geo::{Rect, bound, near, num, spun};
use crate::style::{self, Font, Skin, aligned, lean};
use crate::thing::{INK, Thing, WIRE_INK, What, pen, picture_url, plain, width_of};
use crate::wire::{Wire, wire_of};
use blitz_core::{shape, stamp};
use kit::parts::icons;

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
    /// Phần nào của ảnh hiện ra: `background-position / background-size`.
    pub part: String,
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
    Mark { d, hue: t.hue_word(), turn, look: format!("{}fill: {fill}; stroke: {line}{width}{fade}", t.own_css()) }
}

impl Mark {
    /// Nét vẽ từ gốc tọa độ, phóng `k` lần rồi đặt vào chỗ `x`, `y`.
    fn put(self, x: f64, y: f64, k: f64) -> Mark {
        Mark { turn: format!("{} translate({} {}) scale({})", self.turn, round(x), round(y), near(k * 1000.0) / 1000.0).trim_start().to_owned(), ..self }
    }

    /// Nét đứt hay chấm, khi nét dày `wide`.
    fn dashed(self, line: &str, wide: f64) -> Mark {
        match style::dashes(line, wide).as_str() {
            "none" => self,
            gaps => Mark { look: format!("{}; stroke-dasharray: {gaps}", self.look), ..self },
        }
    }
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
        let r = spun(r, t.turn());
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
        out.under.push(mark(&Thing::default(), &w.span, w.d.clone(), "none", pen(&l.ink_or(WIRE_INK)), thin, 1.0).dashed(&l.line, thin));
    }
    for (t, r) in &solid {
        draw(t, r, px, &mut out);
        if t.what() == What::Pic {
            let art = t.art();
            let url = picture_url(&art, true);
            out.pics.push(Shot {
                drawn: !art.is_empty() && url.is_none(),
                part: t.cropped().map_or_else(
                    || "center / cover".to_owned(),
                    |c| {
                        // Trong CSS, x% là đặt điểm x% của ảnh lên điểm x% của khung.
                        let from = |at: f64, size: f64| if size < 1.0 { percent(at / (1.0 - size)) } else { "0%".to_owned() };
                        format!("{} {} / {} {}", from(c.x, c.w), from(c.y, c.h), percent(1.0 / c.w), percent(1.0 / c.h))
                    },
                ),
                slot: art.is_empty(),
                round: if art == "sketch" { 0.0 } else { 5.0 },
                at: format!(
                    "left: {}; top: {}; width: {}; height: {}{}",
                    percent((r.x - x0) / wide),
                    percent((r.y - y0) / tall),
                    percent(r.w / wide),
                    percent(r.h / tall),
                    if t.turn() == 0.0 { String::new() } else { format!("; transform: rotate({}deg)", t.turn()) }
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
    /// Chỗ dành cho chữ rộng chừng này, và chữ canh về đâu trong đó, xem [`lean`].
    wide: f64,
    to: f64,
    /// Số chữ mỗi dòng, bề rộng mỗi chữ, bề cao mỗi dòng.
    n: f64,
    one: f64,
    step: f64,
    most: f64,
    ink: &'static str,
}

fn dashes(t: &Thing, r: &Rect, l: Dashes, out: &mut Vec<Mark>) {
    for (i, line) in wrap(&plain(&t.words()), l.n).iter().take(l.most.max(0.0) as usize).enumerate().filter(|(_, line)| !line.is_empty()) {
        let long = width_of(line).min(l.n) * l.one;
        let d = format!("M{} {}h{}", round(l.x + (l.wide - long).max(0.0) * l.to), round(l.y + i as f64 * l.step), round(long));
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
            let l = Dashes { x: x + 16.0, y: y + 28.0, wide: w - 32.0, to: lean(aligned(t)), n: near(w / 11.7).max(6.0), one: 8.6, step: 23.0, most, ink: "var(--hink)" };
            dashes(t, r, l, over);
            if t.task.is_some() {
                tick(t, r, x + 14.0, y + h - 36.0, over);
            }
        }
        What::Box => {
            let (look, skin) = (t.shape(), Skin::read(t));
            let (ink, face) = match (t.hue, skin.hollow) {
                (None, _) => (pen(WIRE_INK), "var(--paper)"),
                (_, true) => ("var(--edge)", "none"),
                _ => ("var(--hink)", "var(--face)"),
            };
            let face = if skin.hollow { "none" } else { face };
            let rim = match (skin.line, skin.ink.is_empty()) {
                ("none", _) => "none",
                (_, true) => ink,
                _ => pen(&skin.ink),
            };
            match shape::icon(look) {
                Some(icon) => {
                    let (gx, gy, side) = shape::glyph(w, h);
                    let k = side / 24.0;
                    for (d, open) in icons::paths(icon) {
                        over.push(mark(t, r, (*d).into(), if *open { "none" } else { face }, rim, thin / k, 1.0).put(x + gx, y + gy, k));
                    }
                }
                None => {
                    let art = shape::outline(look, w, h, skin.raw);
                    over.push(mark(t, r, art.edge, face, rim, thin, 1.0).dashed(skin.line, thin).put(x, y, 1.0));
                    if !art.lines.is_empty() {
                        over.push(mark(t, r, art.lines, "none", rim, thin, 1.0).put(x, y, 1.0));
                    }
                }
            }
            let [top, right, bottom, left] = shape::inset(look, w, h);
            let n = (w - left - right - 14.0).min(width_of(&t.text) * 8.6);
            if n > 0.0 {
                let (from, y) = (x + left + 7.0 + (w - left - right - 14.0 - n) * lean(skin.align), y + (top + h - bottom) / 2.0);
                over.push(mark(t, r, format!("M{} {}h{}", round(from), round(y), round(n)), "none", ink, 7.5, 0.7));
            }
        }
        What::Card => {
            over.push(mark(t, r, rounded(x, y, w, h, 18.0), "var(--blue)", "none", 0.0, 1.0));
            over.push(mark(t, r, rounded(x + 3.0, y + 3.0, w - 6.0, h - 12.0, 15.0), "var(--paper)", "none", 0.0, 1.0));
            over.push(mark(t, r, format!("M{} {}h110", x + 20.0, y + 26.0), "none", "var(--blue)", 7.0, 0.7));
            tick(t, r, x + 18.0, y + 48.0, over);
            dashes(t, r, Dashes { x: x + 58.0, y: y + 60.0, wide: w - 78.0, to: 0.0, n: 26.0, one: 8.8, step: 25.0, most: 3.0, ink: pen(INK) }, over);
        }
        What::Dot => {
            let round = |dy: f64, k: f64| format!("M{} {}a{k} {k} 0 1 0 {} 0a{k} {k} 0 1 0 -{} 0z", x + w / 2.0 - k, y + h / 2.0 + dy, 2.0 * k, 2.0 * k);
            over.push(mark(t, r, round(3.0, w / 2.0), "#5fdd9d", "none", 0.0, 1.0));
            over.push(mark(t, r, round(0.0, w / 2.0 - 1.5), &t.ink_or("#4cc3ff"), "var(--paper)", 3.0, 1.0));
        }
        What::Path => over.push(mark(t, r, t.path.clone(), "none", pen(&t.ink_or(INK)), t.thick().max(1.4 * px), 1.0)),
        What::Text => text(t, r, px, out),
        What::Stamp => {
            let art = stamp::known(&t.look).art;
            for l in art {
                over.push(mark(t, r, l.d.into(), "none", "#ffffff", stamp::PAPER, 1.0).put(x, y, w / stamp::GRID));
            }
            for l in art {
                let or = |colour: &'static str| if colour.is_empty() { "none" } else { colour };
                over.push(mark(t, r, l.d.into(), or(l.fill), or(l.line), l.wide, 1.0).put(x, y, w / stamp::GRID));
            }
        }
        What::Pic | What::Link => {}
    }
}

/// Chữ đủ to thì viết thật, nhỏ quá thì gạch ngang; chữ viết tay thì gợn sóng.
fn text(t: &Thing, r: &Rect, px: f64, out: &mut Mini) {
    let size = if t.item.size > 0.0 { t.item.size } else { 26.0 };
    let (ink, font) = (pen(&t.ink_or(INK)).to_owned(), Font::of(t));
    let by_hand = matches!(font.key, "hand" | "marker");
    let n = (r.w / (size * 0.37)).floor().max(4.0);
    let to = lean(aligned(t));
    let anchor = ["start", "middle", "end"][(to * 2.0) as usize];
    for (i, line) in wrap(&t.text, n).into_iter().enumerate() {
        let i = i as f64;
        if size / px >= 13.0 {
            let y = round(r.y + size * 0.86 + i * size * 1.12);
            let turn = if t.turn() == 0.0 { String::new() } else { format!("; transform: rotate({}deg); transform-origin: {}px {}px", t.turn(), round(r.cx()), round(r.cy())) };
            out.words.push(Line { text: line, x: round(r.x + r.w * to), y, look: format!("fill: {ink}; text-anchor: {anchor}; font: {} {size}px {}{turn}", font.weight, font.css) });
            continue;
        }
        let k = near(width_of(&line) * size * 0.37 / 16.0).max(1.0);
        let run = if by_hand { format!("q4 -9 8 0t8 0{}", "t8 0".repeat(2 * k as usize - 2)) } else { format!("h{}", 16.0 * k) };
        let from = r.x + (r.w - 16.0 * k).max(0.0) * to;
        let d = format!("M{} {}{run}", round(from), round(r.y + size * 0.6 + i * size * 1.12));
        out.over.push(mark(t, r, d, "none", &ink, size * if by_hand { 0.15 } else { 0.28 }, 0.85));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::model::{BoardItem, Crop, Hue, ItemKind};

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
    fn a_turned_shape_is_drawn_where_it_stands() {
        let item = BoardItem { kind: ItemKind::Shape, x: 40.0, y: 50.0, w: 200.0, h: 80.0, tilt: 90.0, look: "cylinder".into(), line: "dash".into(), ..BoardItem::default() };
        let m = mini(&[Thing { item: item.clone(), task: None }]);
        assert_eq!(m.over[0].turn, "rotate(90 140 90) translate(40 50) scale(1)");
        assert!(m.over[0].look.contains("stroke-dasharray") && m.over.len() == 2);
        // Bỏ viền thì chỉ còn nền.
        let bare = mini(&[Thing { item: BoardItem { line: "none".into(), ..item }, task: None }]);
        assert!(bare.over[0].look.ends_with("stroke: none"));
    }

    #[test]
    fn words_line_up_the_way_they_were_told() {
        let shape = |align: &str| {
            let item = BoardItem { kind: ItemKind::Shape, w: 200.0, h: 64.0, text: "một".into(), align: align.into(), ..BoardItem::default() };
            mini(&[Thing { item, task: None }]).over.last().unwrap().d.clone()
        };
        // Chữ rộng 25,8, chỗ trống từ 18 tới 182.
        assert_eq!((shape("left"), shape(""), shape("right")), ("M18 32h25.8".into(), "M87.1 32h25.8".into(), "M156.2 32h25.8".into()));
        let text = |align: &str| {
            let item = BoardItem { kind: ItemKind::Text, w: 300.0, h: 60.0, size: 42.0, text: "một".into(), align: align.into(), ..BoardItem::default() };
            mini(&[Thing { item, task: None }]).words[0].clone()
        };
        assert_eq!((text("").x, text("center").x, text("right").x), (0.0, 150.0, 300.0));
        assert!(text("right").look.contains("text-anchor: end"));
    }

    #[test]
    fn a_stamp_lies_on_its_white_paper() {
        let item = BoardItem { kind: ItemKind::Stamp, look: "heart".into(), ..BoardItem::default() };
        let m = mini(&[Thing { item, task: None }]);
        assert_eq!(m.over.len(), 2 * stamp::known("heart").art.len());
        assert!(m.over[0].look.contains("#ffffff") && m.over[0].turn.ends_with("scale(2.667)"));
    }

    #[test]
    fn a_free_colour_is_carried_into_the_preview() {
        let note = Thing { item: BoardItem { hue: Some(Hue::Mint), paint: "#1b3a2a".into(), ..BoardItem::default() }, task: None };
        let m = mini(&[note]);
        assert!(m.over[1].hue == "own" && m.over[1].look.starts_with("--face: #1b3a2a; "), "{}", m.over[1].look);
    }

    #[test]
    fn a_cropped_picture_shows_only_what_is_kept() {
        // Ảnh vẽ sẵn: ảnh thật thì phải hỏi trình duyệt địa chỉ, mà bài thử chạy ngoài trình duyệt.
        let item = BoardItem { kind: ItemKind::Image, w: 100.0, h: 60.0, look: "sea".into(), ..BoardItem::default() };
        assert_eq!(mini(&[Thing { item: item.clone(), task: None }]).pics[0].part, "center / cover");
        let cut = BoardItem { crop: Some(Crop { x: 0.25, y: 0.0, w: 0.5, h: 1.0 }), ..item };
        assert_eq!(mini(&[Thing { item: cut, task: None }]).pics[0].part, "50% 0% / 200% 100%");
    }

    #[test]
    fn a_picture_without_a_file_is_a_slot() {
        let slot = Thing { item: BoardItem { kind: ItemKind::Image, w: 100.0, h: 60.0, ..BoardItem::default() }, task: None };
        assert!(mini(&[slot]).pics[0].slot);
    }
}
