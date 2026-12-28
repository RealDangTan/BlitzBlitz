//! Hình thu nhỏ của một board cho widget Board gần đây, rút gọn từ `ui/board/src/thumb.rs`: chữ thành gạch ngang, mũi
//! tên thành đường thẳng nối hai món.

use super::Look;
use super::paint::{Font, Ink, Pen, Text, WHITE, oval, tone, var};
use blitz_core::paint::Paint;
use blitz_core::{BoardItem, Data, Hue, ItemKind, Task, note, shape, stamp};

/// Rộng, cao của một món: theo bản ghi, hoặc cỡ mặc định của loại đó.
fn size(i: &BoardItem) -> (f32, f32) {
    let (w, h) = match i.kind {
        ItemKind::Note => (146.0, 140.0),
        ItemKind::Task if i.hue.is_some() => (146.0, 140.0),
        ItemKind::Task => return (316.0, 150.0),
        ItemKind::Shape if i.look == "dot" => return (44.0, 44.0),
        ItemKind::Shape => (150.0, 64.0),
        ItemKind::Image => (220.0, 156.0),
        ItemKind::Text => (200.0, 34.0),
        // Nét ngang hay dọc hẳn có một cạnh bằng 0, và đó đúng là cỡ của nó.
        ItemKind::Ink => (0.0, 0.0),
        ItemKind::Arrow => (60.0, 60.0),
        ItemKind::Frame => (276.0, 220.0),
        ItemKind::Stamp => (64.0, 64.0),
    };
    let or = |v: f64, other: f32| if v > 0.0 { v as f32 } else { other };
    (or(i.w, w), or(i.h, h))
}

/// Màu của một mực. Những mực của app thì theo bản sáng hay tối.
fn ink(code: &str, other: &str) -> Ink {
    match if code.is_empty() { other } else { code } {
        "#23284a" => var("--ink"),
        "#4b5178" => var("--ink-2"),
        "#c2331f" => var("--red"),
        "#2560f0" => var("--blue"),
        "#1f8a56" => var("--green"),
        "#7a3fd1" => var("--violet"),
        code => plain(code).unwrap_or(var("--ink")),
    }
}

/// Đúng mã màu này ở cả bản sáng lẫn bản tối. Trống là không có màu.
fn plain(code: &str) -> Option<Ink> {
    code.strip_prefix('#').and_then(|c| u32::from_str_radix(c, 16).ok()).map(Ink::both)
}

/// Góc xoay thật của món. Ghi chú chỉ nghiêng cho vui.
fn turn(i: &BoardItem) -> f32 {
    if matches!(i.kind, ItemKind::Shape | ItemKind::Image | ItemKind::Text | ItemKind::Stamp) { i.tilt as f32 } else { 0.0 }
}

/// Gạch ngang thay cho chữ, dài ngắn theo từng dòng của giấy.
struct Dashes {
    x: f32,
    y: f32,
    /// Số chữ mỗi dòng, bề rộng mỗi chữ, bề cao mỗi dòng, nhiều nhất mấy dòng.
    n: usize,
    one: f32,
    step: f32,
    most: usize,
}

fn dashes(pen: &mut Pen, text: &str, at: Dashes, line: Ink) {
    let mut rows: Vec<usize> = vec![];
    for words in note::parse(text) {
        let mut used = 0;
        for word in note::runs(&words.body).iter().flat_map(|r| r.text.split(' ')).map(|w| w.chars().count()) {
            if used > 0 && used + 1 + word > at.n {
                rows.push(used);
                used = 0;
            }
            used += word + usize::from(used > 0);
        }
        rows.push(used);
    }
    for (i, n) in rows.into_iter().take(at.most).enumerate().filter(|(_, n)| *n > 0) {
        let d = format!("M{} {}h{}", at.x, at.y + i as f32 * at.step, n.min(at.n) as f32 * at.one);
        pen.path(d, None, Some(line.fade(0.55)), 7.5);
    }
}

fn tick(pen: &mut Pen, x: f32, y: f32, done: bool) {
    let (fill, rim) = if done { (tone(Hue::Mint, "--face"), tone(Hue::Mint, "--edge")) } else { (var("--paper"), var("--ink-4")) };
    pen.plate([x, y, 24.0, 24.0], 7.0, fill, rim, 3.5, 3.5);
}

/// Vẽ board vào khung rộng `w` cao `h` ở góc trên trái.
pub fn draw(look: &Look, pen: &mut Pen, board: &str, w: f32, h: f32) {
    let data = look.data;
    let task = |i: &BoardItem| i.task.as_deref().and_then(|id| data.tasks.get(id)).filter(|t| t.trashed.is_none());
    // Thẻ của một Task đã xóa thì ẩn đi, như trên board.
    let hidden = |i: &BoardItem| i.kind == ItemKind::Task && i.hue.is_none() && task(i).is_none();
    let all: Vec<&BoardItem> = data.items_of(board).into_iter().filter(|i| !hidden(i)).collect();
    let solid = || all.iter().copied().filter(|i| i.kind != ItemKind::Arrow);

    pen.block([0.0, 0.0, w, h], 0.0, var("--page"));
    let edges = solid().map(|i| {
        let ((x, y), (w, h)) = ((i.x as f32, i.y as f32), size(i));
        let (sin, cos) = turn(i).to_radians().sin_cos();
        let (wide, high) = ((w * cos).abs() + (h * sin).abs(), (w * sin).abs() + (h * cos).abs());
        let (x, y, w, h) = (x + (w - wide) / 2.0, y + (h - high) / 2.0, wide, high);
        let tab = if i.kind == ItemKind::Frame { 22.0 } else { 0.0 };
        [x, y - tab, x + w, y + h + 6.0]
    });
    let Some([x0, y0, x1, y1]) = edges.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]) else {
        pen.push([-5.0, w * 0.36, h * 0.46], [0.0, 0.0, 1.0], None);
        pen.plate([w * 0.26, h * 0.3, w * 0.2, w * 0.2], 5.0, var("--paper"), var("--line-2"), 2.0, 2.0);
        pen.pop();
        pen.plate([w * 0.52, h * 0.38, w * 0.23, h * 0.19], 6.0, var("--paper"), var("--line-2"), 2.0, 2.0);
        return;
    };
    let wide = ((x1 - x0) * 1.09).max((y1 - y0) * 1.1 * w / h).max(420.0);
    let k = w / wide;
    let (left, top) = ((x0 + x1 - wide) / 2.0, (y0 + y1 - wide * h / w) / 2.0);
    // Nét mảnh nhất còn nhìn ra được sau khi thu nhỏ.
    let thin = (1.3 / k).max(3.0);
    pen.push([0.0; 3], [-left * k, -top * k, k], None);
    for i in all.iter().filter(|i| i.kind == ItemKind::Arrow) {
        if let (Some((ax, ay)), Some((bx, by))) = (end(data, &i.from, i.a), end(data, &i.to, i.b)) {
            pen.path(format!("M{ax} {ay}L{bx} {by}"), None, Some(ink(&i.ink, "#4b5178")), thin);
        }
    }
    for i in solid().filter(|i| i.kind == ItemKind::Frame) {
        one(look, pen, i, None, thin);
    }
    for i in solid().filter(|i| i.kind != ItemKind::Frame) {
        one(look, pen, i, task(i), thin);
    }
    pen.pop();
}

/// Một đầu mũi tên: giữa món nó bám, hoặc chỗ nó được thả.
fn end(data: &Data, id: &Option<blitz_core::Id>, at: Option<blitz_core::Spot>) -> Option<(f32, f32)> {
    match id {
        Some(id) => data.board_items.get(id).map(|i| {
            let (w, h) = size(i);
            (i.x as f32 + w / 2.0, i.y as f32 + h / 2.0)
        }),
        None => at.map(|p| (p.x as f32, p.y as f32)),
    }
}

fn one(look: &Look, pen: &mut Pen, i: &BoardItem, task: Option<&Task>, thin: f32) {
    let ((x, y), (w, h)) = ((i.x as f32, i.y as f32), size(i));
    let own = Paint::read(&i.paint);
    let hue = |name: &str| own.map_or_else(|| tone(i.hue.unwrap_or(Hue::Yellow), name), |p| p.tone(name).into());
    pen.push([i.tilt as f32, x + w / 2.0, y + h / 2.0], [0.0, 0.0, 1.0], None);
    match i.kind {
        ItemKind::Frame => {
            pen.plate([x, y, w, h], 22.0, hue("--tint"), hue("--face"), thin, thin);
            let pill = (w * 0.88).min(i.text.chars().count() as f32 * 9.0 + 40.0);
            pen.plate([x + 15.0, y - 22.0, pill, 38.0], 12.0, hue("--face"), hue("--edge"), 2.0, 2.0);
            pen.path(format!("M{} {}h{}", x + 35.0, y - 3.0, pill - 40.0), None, Some(hue("--hink").fade(0.6)), 7.0);
        }
        ItemKind::Task if i.hue.is_none() => {
            pen.plate([x, y, w, h], 18.0, var("--paper"), var("--blue"), 3.0, 9.0);
            pen.path(format!("M{} {}h110", x + 20.0, y + 26.0), None, Some(var("--blue").fade(0.7)), 7.0);
            tick(pen, x + 18.0, y + 48.0, task.is_some_and(Task::is_done));
            let title = task.map_or("", |t| t.title.as_str());
            dashes(pen, title, Dashes { x: x + 58.0, y: y + 60.0, n: 26, one: 8.8, step: 25.0, most: 3 }, var("--ink"));
        }
        ItemKind::Note | ItemKind::Task => {
            pen.block([x, y + 5.0, w, h], 6.0, hue("--edge"));
            pen.block([x, y, w, h], 6.0, hue("--face"));
            let most = ((h - if task.is_some() { 60.0 } else { 24.0 }) / 23.0).max(0.0) as usize;
            let n = ((w / 11.7) as usize).max(6);
            dashes(pen, &i.text, Dashes { x: x + 16.0, y: y + 28.0, n, one: 8.6, step: 23.0, most }, hue("--hink"));
            if let Some(task) = task {
                tick(pen, x + 14.0, y + h - 36.0, task.is_done());
            }
        }
        ItemKind::Shape if i.look == "dot" => {
            pen.path(oval(x + 22.0, y + 22.0, 20.5, 20.5), Some(ink(&i.ink, "#4cc3ff")), Some(var("--paper")), 3.0);
        }
        ItemKind::Shape => {
            let (line, fill) = match i.hue {
                Some(_) => (hue(if i.hollow { "--edge" } else { "--hink" }), hue("--face")),
                None => (var("--ink-2"), var("--paper")),
            };
            let (fill, rim) = ((!i.hollow).then_some(fill), if i.ink.is_empty() { line } else { ink(&i.ink, "") });
            let (look, wide, high) = (shape::known(&i.look), f64::from(w), f64::from(h));
            match shape::icon(look) {
                Some(icon) => {
                    let [left, top, side] = <[f64; 3]>::from(shape::glyph(wide, high)).map(|v| v as f32);
                    pen.icon(icon, x + left, y + top, side, fill, rim, thin * 24.0 / side);
                }
                None => {
                    let art = shape::outline(look, wide, high, i.raw);
                    let rim = (i.line != "none").then_some(rim);
                    pen.push([0.0; 3], [x, y, 1.0], None);
                    pen.path(art.edge, fill, rim, thin);
                    if !art.lines.is_empty() {
                        pen.path(art.lines, None, rim, thin);
                    }
                    pen.pop();
                }
            }
            let [top, right, bottom, left] = shape::inset(look, wide, high).map(|v| v as f32);
            let n = (w - left - right - 14.0).min(i.text.chars().count() as f32 * 8.6);
            if n > 0.0 {
                let (mid, y) = (x + (left + w - right) / 2.0, y + (top + h - bottom) / 2.0);
                pen.path(format!("M{} {y}h{n}", mid - n / 2.0), None, Some(line.fade(0.7)), 7.5);
            }
        }
        ItemKind::Image => {
            pen.block([x, y, w, h], 5.0, var("--line"));
            if let Some(file) = i.media.as_deref().and_then(|id| look.file(id)) {
                match i.cropped() {
                    Some(c) => {
                        pen.push([0.0; 3], [0.0, 0.0, 1.0], Some([x, y, w, h, 5.0]));
                        pen.image(c.whole([x, y, w, h].map(f64::from)).map(|v| v as f32), 0.0, file);
                        pen.pop();
                    }
                    None => pen.image([x, y, w, h], 5.0, file),
                }
            }
        }
        ItemKind::Ink => {
            pen.push([0.0; 3], [x, y, 1.0], None);
            let wide = if i.size > 0.0 { i.size as f32 } else { 3.5 };
            let line = ink(&i.ink, "#23284a").fade(if i.look == "marker" { 0.38 } else { 1.0 });
            pen.path(i.path.as_str(), None, Some(line), wide.max(thin));
            pen.pop();
        }
        ItemKind::Text => {
            let size = if i.size > 0.0 { i.size as f32 } else { 26.0 };
            let rows = i.text.lines().count().max(1);
            // Widget không mang thêm phông: chữ bút lông thì mượn chữ viết tay, còn lại là phông của app.
            let font = if i.hand || i.font == "marker" { Font::Hand } else { Font::Nunito };
            for (n, line) in i.text.lines().enumerate() {
                let at = [x, y + n as f32 * size * 1.12, w.max(size), if rows > 1 { size * 1.12 } else { h }];
                let rows = ((at[3] / (size * 1.12)) as usize).max(1);
                pen.text(Text::new(at, line, font, size, size * 1.12, ink(&i.ink, "#23284a")).rows(rows));
            }
        }
        ItemKind::Stamp => {
            let art = stamp::known(&i.look).art;
            pen.push([0.0; 3], [x, y, w / stamp::GRID as f32], None);
            for l in art {
                pen.path(l.d, None, Some(WHITE), stamp::PAPER as f32);
            }
            for l in art {
                pen.path(l.d, plain(l.fill), plain(l.line), l.wide as f32);
            }
            pen.pop();
        }
        ItemKind::Arrow => {}
    }
    pen.pop();
}
