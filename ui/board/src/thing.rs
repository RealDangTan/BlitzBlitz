//! Một món trên mặt vẽ: bản ghi `BoardItem`, kèm Task mà nó gắn với.
//!
//! | Trên màn hình | Bản ghi |
//! |---|---|
//! | Ghi chú | `Note`. Đã thành Task thì là `Task`, vẫn giữ màu nên vẫn vẽ như tờ giấy |
//! | Thẻ của một Task có sẵn | `Task`, không có màu |
//! | Ô trong luồng, chấm màu | `Shape`, chấm màu có `look` là `dot` |
//! | Ảnh, chữ, nét bút, khung, mũi tên, hình dán | `Image`, `Text`, `Ink`, `Frame`, `Arrow`, `Stamp` |

use crate::geo::{Rect, near, spun};
use crate::style::Font;
use blitz_core::model::{BoardItem, Crop, ItemKind};
use blitz_core::paint::Paint;
use blitz_core::note::{LineKind, parse, runs};
use blitz_core::{Clock, Data, Form, Hue, Id, Priority, Spot, Tag, Task, fmt, remind, shape, t, today};
use std::ops::Deref;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Note,
    Card,
    Box,
    Dot,
    Pic,
    Text,
    Path,
    Frame,
    Link,
    Stamp,
}

impl What {
    /// Đổi được phông, viền hay nét trong bảng "Kiểu".
    pub fn has_style(self) -> bool {
        matches!(self, What::Note | What::Box | What::Text | What::Link)
    }
}

/// Task mà một món gắn với, đọc từ Task thật nên tick ở đâu thì board cũng thấy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Linked {
    pub id: Id,
    pub title: String,
    /// Tên Task folder.
    pub place: String,
    pub priority: Priority,
    pub done: bool,
    /// Việc, ghi chú hay đếm ngày. Chỉ việc mới có ô tick.
    pub form: Form,
    pub hue: Hue,
    pub icon: String,
    /// Thẻ cao thêm một dòng cho hạn chót, Sub-task và tag. Xem [`CardFace`].
    pub more: bool,
}

/// Phần của thẻ Task đổi theo ngày giờ, đã thành chữ. Dòng trên là `when` và `rings`, dòng dưới là ba thứ còn lại.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardFace {
    /// "Hôm nay, 15:00". Trống khi chưa có ngày.
    pub when: String,
    pub rings: bool,
    /// "Hạn 28/12". Trống khi không có hạn chót.
    pub due: String,
    /// Hạn đã gần hoặc đã qua.
    pub near: bool,
    /// "2/5": số Sub-task đã xong trên tổng số. Trống khi không có Sub-task.
    pub steps: String,
    pub tags: Vec<Tag>,
}

impl CardFace {
    pub fn read(d: &Data, clock: &Clock, t: &Task) -> CardFace {
        let day = clock.today();
        // Thẻ hẹp, nên lần lặp để dành cho khung sửa.
        let once = Task { repeat: None, ..t.clone() };
        let (done, all) = d.subs(&t.id).fold((0, 0), |(done, all), s| (done + usize::from(s.is_done()), all + 1));
        CardFace {
            when: t.reading(day).map_or_else(|| fmt::when(&once, day), |r| r.chip()),
            rings: remind::of_task(d, clock, t).is_some(),
            due: t.deadline.map(|on| t!("Hạn {}", fmt::date(on, day))).unwrap_or_default(),
            near: t.is_open() && today::deadline_near(t, day),
            steps: if all > 0 { format!("{done}/{all}") } else { String::new() },
            tags: tags(d, t).cloned().collect(),
        }
    }

    /// Có gì cho dòng dưới không. Phải khớp với những gì [`CardFace::read`] điền vào dòng đó.
    fn has_more(d: &Data, t: &Task) -> bool {
        t.deadline.is_some() || d.subs(&t.id).next().is_some() || tags(d, t).next().is_some()
    }
}

fn tags<'a>(d: &'a Data, t: &'a Task) -> impl Iterator<Item = &'a Tag> {
    t.tags.iter().filter_map(|id| d.tags.get(id))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Thing {
    pub item: BoardItem,
    pub task: Option<Linked>,
}

impl Deref for Thing {
    type Target = BoardItem;
    fn deref(&self) -> &BoardItem {
        &self.item
    }
}

/// Cỡ của món khi bản ghi không ghi cỡ.
pub const NOTE: (f64, f64) = (146.0, 140.0);
pub const BOX: (f64, f64) = (150.0, 64.0);
pub const CARD: (f64, f64) = (316.0, 150.0);
/// Bề cao thẻ Task, theo [`Linked::more`].
pub fn card_tall(more: bool) -> f64 {
    if more { CARD.1 + 26.0 } else { CARD.1 }
}
pub const DOT: f64 = 44.0;
/// Cạnh của một hình dán vừa dán xuống.
pub const STAMP: f64 = 64.0;
/// Cạnh dài của một ảnh vừa đặt lên board.
pub const PIC: f64 = 220.0;
/// Khung của ảnh chưa biết cỡ. Bản trước của app đặt mọi ảnh vào khung này, ảnh dọc hay ngang cũng vậy.
const PIC_BLIND: (f64, f64) = (220.0, 156.0);

/// Chữ trên giấy ghi chú: cỡ chữ, bề cao một dòng, và bề ngang một chữ, nới ra một chút để khung không bị hụt.
const FONT: f64 = 17.0;
const LINE: f64 = 22.1;
const LETTER: f64 = 9.4;

/// Mực của mũi tên khi chưa chọn màu.
pub const WIRE_INK: &str = "#4b5178";
pub const INK: &str = "#23284a";

/// Màu để vẽ của một mực. Dữ liệu và bảng chọn giữ mã màu, còn trên màn hình thì mực theo bản sáng hay bản tối.
/// Chấm màu của Mood board là màu mẫu, nên vẽ đúng mã màu và không qua đây.
pub fn pen(ink: &str) -> &str {
    match ink {
        INK => "var(--ink)",
        WIRE_INK => "var(--ink-2)",
        "#c2331f" => "var(--red)",
        "#2560f0" => "var(--blue)",
        "#1f8a56" => "var(--green)",
        "#7a3fd1" => "var(--violet)",
        // Chữ dưới khung Mood board.
        "#07402a" => "var(--moss)",
        other => other,
    }
}

impl Thing {
    /// `None` khi đây là thẻ của một Task đã bị xóa: thẻ ẩn đi, và hiện lại nếu Task được lấy lại.
    pub fn read(d: &Data, item: &BoardItem) -> Option<Thing> {
        let task = item.task.as_deref().and_then(|t| d.tasks.get(t)).filter(|t| t.trashed.is_none()).map(|t| Linked {
            id: t.id.clone(),
            title: t.title.clone(),
            place: d.folder_name(d.folder_of(t)),
            priority: t.priority,
            done: t.is_done(),
            form: t.form,
            hue: t.paper(),
            icon: t.counting().map_or("sticky-note", |c| ::parts::count_icon(&c.icon)).into(),
            more: CardFace::has_more(d, t),
        });
        let thing = Thing { item: item.clone(), task };
        (thing.what() != What::Card || thing.task.is_some()).then_some(thing)
    }

    pub fn what(&self) -> What {
        match self.kind {
            ItemKind::Note => What::Note,
            ItemKind::Task if self.hue.is_some() => What::Note,
            ItemKind::Task => What::Card,
            ItemKind::Shape if self.look == "dot" => What::Dot,
            ItemKind::Shape => What::Box,
            ItemKind::Image => What::Pic,
            ItemKind::Text => What::Text,
            ItemKind::Ink => What::Path,
            ItemKind::Frame => What::Frame,
            ItemKind::Arrow => What::Link,
            ItemKind::Stamp => What::Stamp,
        }
    }

    pub fn is_link(&self) -> bool {
        self.kind == ItemKind::Arrow
    }

    /// Những đầu mũi tên đang thả tự do. Chúng có chỗ đứng riêng, còn đầu đã bám thì đi theo thứ nó bám.
    pub fn loose_ends(&self) -> impl Iterator<Item = Spot> {
        let free = |id: &Option<Id>, at: Option<Spot>| at.filter(|_| id.is_none());
        [free(&self.from, self.a), free(&self.to, self.b)].into_iter().flatten()
    }

    /// Mũi tên đã bám cả hai đầu, nên không dời riêng được.
    pub fn is_tied(&self) -> bool {
        self.is_link() && self.loose_ends().next().is_none()
    }

    /// Gõ chữ thẳng vào được.
    pub fn takes_words(&self) -> bool {
        matches!(self.what(), What::Note | What::Box | What::Text | What::Frame)
    }

    /// Tên màu để đặt vào `data-hue`. Màu tự chọn thì là `own`: CSS không có tên đó, nên component lấy màu mà món đặt sẵn
    /// quanh nó bằng [`Thing::own_css`].
    pub fn hue_word(&self) -> &'static str {
        if self.own().is_some() {
            return "own";
        }
        self.hue.map_or("", |h| h.as_str())
    }

    /// Chữ hiện trên món. Dòng đầu của ghi chú đã thành Task là tên Task, kể cả khi tên được sửa ở nơi khác.
    pub fn words(&self) -> String {
        match (&self.task, self.what()) {
            (Some(t), What::Card) => t.title.clone(),
            (Some(t), _) => match self.text.trim_start().split_once('\n') {
                Some((_, rest)) => format!("{}\n{rest}", t.title),
                None => t.title.clone(),
            },
            (None, _) => self.text.clone(),
        }
    }

    pub fn size(&self) -> (f64, f64) {
        match self.what() {
            What::Note => self.paper(false),
            What::Box => (or(self.w, BOX.0), or(self.h, BOX.1)),
            What::Card => (CARD.0, card_tall(self.task.as_ref().is_some_and(|t| t.more))),
            What::Dot => (DOT, DOT),
            What::Stamp => (or(self.w, STAMP), or(self.h, STAMP)),
            _ => (self.w, self.h),
        }
    }

    /// Tờ giấy dài theo chữ, trừ khi người dùng đã tự kéo cỡ. Đang gõ thì ký hiệu Markdown hiện ra hết, nên có khi dài hơn.
    fn paper(&self, typing: bool) -> (f64, f64) {
        let (w, h) = (or(self.w, NOTE.0), or(self.h, NOTE.1));
        if self.fixed {
            return (w, h);
        }
        let words = self.words();
        // Phông nào chữ rộng hơn thì mỗi dòng lọt ít chữ hơn.
        let room = (w - 28.0) / Font::of(&self.item).wide;
        let mut text = read_height(&words, room);
        if typing {
            text = text.max(words.split('\n').map(|l| lines(l, room / LETTER) * LINE).sum());
        }
        let tick = if self.task.is_some() { 40.0 } else { 0.0 };
        (w, h.max((text + 32.0 + tick).ceil()))
    }

    /// Khung của món khi chưa xoay.
    pub fn rect(&self) -> Rect {
        let (w, h) = self.size();
        Rect { x: self.x, y: self.y, w, h }
    }

    /// Xoay được. Ghi chú cũng có `tilt`, nhưng chỉ để trông như tờ giấy dán tay.
    pub fn turns(&self) -> bool {
        matches!(self.what(), What::Box | What::Pic | What::Text | What::Stamp)
    }

    /// Góc xoay thật, tính bằng độ.
    pub fn turn(&self) -> f64 {
        if self.turns() { self.tilt } else { 0.0 }
    }

    /// Khung thẳng bao quanh món sau khi xoay: chỗ món thật sự chiếm trên board.
    pub fn bounds(&self) -> Rect {
        spun(&self.rect(), self.turn())
    }

    /// Khung của món đang được gõ chữ.
    pub fn typing_rect(&self) -> Rect {
        let (w, h) = if self.what() == What::Note { self.paper(true) } else { self.size() };
        Rect { w, h, ..self.rect() }
    }

    /// Ảnh lấy từ đâu: `media:<id>`, `file:<id project>/<đường dẫn>`, hoặc tên một ảnh vẽ sẵn. Trống là ô đang chờ ảnh.
    pub fn art(&self) -> String {
        match (&self.media, &self.file) {
            (Some(id), _) => format!("media:{id}"),
            (None, Some((project, path))) => format!("file:{project}/{path}"),
            (None, None) => self.look.clone(),
        }
    }

    /// Ô ảnh chưa có ảnh.
    pub fn is_slot(&self) -> bool {
        self.kind == ItemKind::Image && self.media.is_none() && self.file.is_none() && self.look.is_empty()
    }

    /// Màu người dùng tự chọn cho món này.
    pub fn own(&self) -> Option<Paint> {
        Paint::read(&self.paint)
    }

    /// Các biến màu của màu tự chọn, để đặt vào `style`. Trống khi món dùng màu có sẵn.
    pub fn own_css(&self) -> String {
        self.own().map(|p| format!("{}; ", p.css())).unwrap_or_default()
    }

    /// Ảnh thật, không phải ảnh vẽ sẵn hay ô đang chờ ảnh. Chỉ ảnh thật mới cắt được.
    pub fn is_photo(&self) -> bool {
        self.kind == ItemKind::Image && (self.media.is_some() || self.file.is_some())
    }

    /// Ảnh thật nằm trong khung đặt khi chưa biết cỡ, nên khung có thể không đúng tỉ lệ ảnh. Các ô của mood board mang tỉ
    /// lệ khác nên không lẫn vào đây, còn ảnh đã cắt thì khung là do người dùng chọn.
    pub fn is_blind(&self) -> bool {
        self.is_photo() && self.crop.is_none() && (self.w * PIC_BLIND.1 / (self.h * PIC_BLIND.0) - 1.0).abs() < 0.015
    }

    /// Thu khung về đúng tỉ lệ của ảnh, vẫn nằm giữa khung cũ.
    pub fn reframe(&mut self, (w, h): (f64, f64)) {
        let (old, k) = (self.rect(), (self.w / w).min(self.h / h));
        let (w, h) = (near(w * k), near(h * k));
        let i = &mut self.item;
        (i.x, i.y, i.w, i.h) = (near(old.cx() - w / 2.0), near(old.cy() - h / 2.0), w, h);
    }

    /// Cả tấm ảnh nằm ở đâu khi món chưa xoay, kể cả phần đã cắt. `real` là cỡ thật của ảnh, chỉ cần khi ảnh chưa cắt: lúc đó
    /// ảnh lấp đầy khung từ giữa ra, nên ở ô của mood board nó có thể rộng hơn khung.
    pub fn whole(&self, real: Option<(f64, f64)>) -> Option<Rect> {
        let r = self.rect();
        if let Some(c) = self.cropped() {
            let [x, y, w, h] = c.whole([r.x, r.y, r.w, r.h]);
            return Some(Rect { x, y, w, h });
        }
        let (w, h) = real?;
        let k = (r.w / w).max(r.h / h);
        let (w, h) = (w * k, h * k);
        Some(Rect { x: r.cx() - w / 2.0, y: r.cy() - h / 2.0, w, h })
    }

    /// Món này với khung `r` nhìn vào tấm ảnh đang nằm ở `whole`. Khung trọn cả tấm thì coi như chưa cắt.
    pub fn framed(&self, r: Rect, whole: Rect) -> Thing {
        let fine = |v: f64| (v * 1e5).round() / 1e5;
        let part = |from: f64, size: f64| {
            let from = from.clamp(0.0, 1.0);
            (fine(from), fine(size.min(1.0 - from)))
        };
        let (x, w) = part((r.x - whole.x) / whole.w, r.w / whole.w);
        let (y, h) = part((r.y - whole.y) / whole.h, r.h / whole.h);
        let mut now = self.clone();
        let i = &mut now.item;
        (i.x, i.y, i.w, i.h) = (r.x, r.y, r.w, r.h);
        i.crop = (w < 0.999 || h < 0.999).then_some(Crop { x, y, w, h });
        now
    }

    pub fn ink_or(&self, other: &str) -> String {
        if self.ink.is_empty() { other.to_owned() } else { self.ink.clone() }
    }

    /// Độ dày nét bút, hoặc của mũi tên.
    pub fn thick(&self) -> f64 {
        or(self.item.size, if self.is_link() { 3.0 } else { 3.5 })
    }

    pub fn fade(&self) -> f64 {
        if self.look == "marker" { 0.38 } else { 1.0 }
    }

    /// Mũi tên đi theo đường gì.
    pub fn way(&self) -> &'static str {
        ["curve", "straight", "elbow"].into_iter().find(|l| *l == self.look).unwrap_or("curve")
    }

    /// Hình của ô.
    pub fn shape(&self) -> &'static str {
        shape::known(&self.look)
    }
}

fn or(v: f64, other: f64) -> f64 {
    if v > 0.0 { v } else { other }
}

/// Khung có cạnh dài `long` cho một ảnh, đúng tỉ lệ thật của nó. Ảnh quá dài thì cạnh ngắn vẫn đủ để bấm trúng. Chưa biết
/// cỡ thật thì `w` và `h` là 0.
pub fn pic_size((w, h): (f64, f64), long: f64) -> (f64, f64) {
    if w <= 0.0 || h <= 0.0 {
        return PIC_BLIND;
    }
    let k = (long / w.max(h)).max(40.0 / w.min(h));
    (near(w * k), near(h * k))
}

/// Chữ của ghi chú khi đọc: Markdown đã hiện thành hình, không còn ký hiệu.
pub fn plain(text: &str) -> String {
    parse(text).iter().map(|l| if l.can_type() { seen(&l.body) } else { l.body.clone() }).collect::<Vec<_>>().join("\n")
}

fn seen(body: &str) -> String {
    runs(body).into_iter().map(|r| r.text).collect()
}

/// Chữ trên giấy cao chừng bao nhiêu khi mỗi dòng rộng `wide`. Các con số theo `MarkdownText`.
fn read_height(text: &str, wide: f64) -> f64 {
    let row = |(i, l): (usize, blitz_core::note::Line)| {
        // Cỡ chữ so với chữ thường, bề ngang bị dấu đầu dòng chiếm, và khoảng trống trên dưới, đều tính theo cỡ chữ.
        let (scale, mark, gap) = match l.kind {
            LineKind::Text => (1.0, 0.0, 0.0),
            LineKind::Head(n) => ([1.45, 1.25, 1.12][usize::from(n).clamp(1, 3) - 1], 0.0, if i > 0 { 0.2 } else { 0.0 }),
            LineKind::Dot => (1.0, 1.0, 0.0),
            LineKind::Quote => (1.0, 1.4, 0.6),
            _ => (1.0, 1.5, 0.0),
        };
        let room = wide - (mark + f64::from(l.deep) * 1.2) * FONT;
        lines(&seen(&l.body), room / (LETTER * scale)) * LINE * scale + gap * FONT * scale
    };
    parse(text.trim_end()).into_iter().enumerate().map(row).sum()
}

/// Chữ này chiếm mấy dòng khi mỗi dòng chứa được `n` chữ. Từ dài hơn cả dòng thì bị bẻ.
pub fn lines(text: &str, n: f64) -> f64 {
    let n = n.max(4.0);
    let (mut full, mut used) = (1.0, 0.0);
    for word in text.split(' ').map(width_of) {
        if used > 0.0 && used + 1.0 + word <= n {
            used += 1.0 + word;
            continue;
        }
        if used > 0.0 {
            full += 1.0;
        }
        let broken = ((word / n).ceil() - 1.0).max(0.0);
        full += broken;
        used = word - broken * n;
    }
    full
}

/// Số chữ của một dòng, đếm như trình duyệt.
pub fn width_of(s: &str) -> f64 {
    s.encode_utf16().count() as f64
}

/// Địa chỉ của ảnh thật. `None` là ảnh vẽ sẵn hoặc chưa có ảnh. `small` lấy bản nhỏ của ảnh trong Linked folder.
pub fn picture_url(art: &str, small: bool) -> Option<String> {
    if let Some(id) = art.strip_prefix("media:") {
        return Some(kit::bridge::url(&format!("media/{id}")));
    }
    let path = art.strip_prefix("file:")?;
    Some(kit::bridge::url(&format!("{}/{path}", if small { "thumb" } else { "file" })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::{Day, Plan};

    fn note(text: &str) -> BoardItem {
        BoardItem { id: "n".into(), text: text.into(), hue: Some(Hue::Yellow), ..BoardItem::default() }
    }

    fn with_task(title: &str, trashed: bool) -> Data {
        let mut d = Data::default();
        let task = Task { id: "t".into(), title: title.into(), trashed: trashed.then_some(1), ..Task::default() };
        d.tasks.insert("t".into(), task);
        d
    }

    #[test]
    fn a_note_that_became_a_task_shows_the_name_of_the_task() {
        let item = BoardItem { kind: ItemKind::Task, task: Some("t".into()), ..note("Tên cũ\nchi tiết") };
        let thing = Thing::read(&with_task("Tên mới", false), &item).unwrap();
        assert_eq!(thing.what(), What::Note);
        assert_eq!(thing.words(), "Tên mới\nchi tiết");
    }

    #[test]
    fn losing_the_task_keeps_the_note_but_hides_the_card() {
        let d = with_task("Việc", true);
        let from_note = BoardItem { kind: ItemKind::Task, task: Some("t".into()), ..note("Việc") };
        let card = BoardItem { hue: None, ..from_note.clone() };
        assert_eq!(Thing::read(&d, &from_note).unwrap().words(), "Việc");
        assert!(Thing::read(&d, &card).is_none());
        assert!(Thing::read(&with_task("Việc", false), &card).is_some());
    }

    #[test]
    fn a_card_is_as_tall_as_what_it_shows() {
        let on = |day: u32| Day::from_ymd_opt(2026, 12, day).unwrap();
        let clock = Clock::new(on(25).and_hms_opt(12, 0, 0).unwrap().and_utc().timestamp_millis(), 0);
        let card = BoardItem { kind: ItemKind::Task, task: Some("t".into()), hue: None, ..note("") };
        let look = |d: &Data| (Thing::read(d, &card).unwrap().size().1, CardFace::read(d, &clock, &d.tasks["t"]));
        let with = |f: &dyn Fn(&mut Task)| {
            let mut d = with_task("Việc", false);
            f(d.tasks.get_mut("t").unwrap());
            d
        };

        let (tall, face) = look(&with(&|t| (t.plan, t.time) = (Some(Plan::on(on(25))), Some(15 * 60))));
        assert_eq!((tall, face.when.as_str(), face.due.as_str(), face.steps.as_str()), (CARD.1, "Hôm nay, 15:00", "", ""));

        let (tall, face) = look(&with(&|t| t.deadline = Some(on(26))));
        assert_eq!((tall, face.due.as_str(), face.near), (card_tall(true), "Hạn 26/12", true));

        let mut d = with_task("Việc", false);
        d.tasks.insert("s".into(), Task { id: "s".into(), parent: Some("t".into()), ..Task::default() });
        let (tall, face) = look(&d);
        assert_eq!((tall, face.steps.as_str()), (card_tall(true), "0/1"));

        // Tag đã bị xóa thì không chiếm chỗ.
        assert_eq!(look(&with(&|t| t.tags = vec!["mất".into()])).0, CARD.1);
    }

    #[test]
    fn a_note_grows_with_its_text() {
        let thing = |text| Thing { item: note(text), task: None };
        assert_eq!(thing("ngắn").size(), NOTE);
        // Mỗi dòng chỉ lọt ba tiếng, nên bốn mươi tiếng là mười bốn dòng.
        assert_eq!(thing("một hai ba bốn ".repeat(10).trim_end()).size(), (146.0, (14.0 * LINE + 32.0).ceil()));
    }

    #[test]
    fn a_resized_note_keeps_its_size_whatever_the_text() {
        let long = "một hai ba bốn ".repeat(10);
        let small = BoardItem { w: 96.0, h: 64.0, fixed: true, ..note(&long) };
        assert_eq!(Thing { item: small.clone(), task: None }.size(), (96.0, 64.0));
        let task = BoardItem { kind: ItemKind::Task, task: Some("t".into()), ..small.clone() };
        assert_eq!(Thing::read(&with_task("Việc", false), &task).unwrap().size(), (96.0, 64.0));
        // Cỡ cũ chưa có dấu `fixed` thì vẫn chỉ là cỡ tối thiểu.
        assert!(Thing { item: BoardItem { fixed: false, ..small }, task: None }.size().1 > 300.0);
    }

    #[test]
    fn markdown_signs_take_no_room_until_the_note_is_opened() {
        let thing = |text: &str| Thing { item: BoardItem { h: 10.0, ..note(text) }, task: None };
        let high = |text: &str| thing(text).size().1;
        assert_eq!(high("**một hai**"), high("một hai"));
        assert_eq!(high("[quán](https://quan.vn/rat/dai/dai/dai)"), high("quán"));
        assert!(high("# Tiêu đề") > high("Tiêu đề"));
        assert!(high("- một hai bốn") > high("một hai bốn"));
        let link = thing("[quán](https://quan.vn/rat/dai/dai/dai)");
        assert!(link.typing_rect().h > link.rect().h + 2.0 * LINE);
        assert_eq!(plain("# **Tên** quán\n- [ ] gọi `lại`"), "Tên quán\ngọi lại");
    }

    #[test]
    fn a_new_picture_keeps_its_real_shape() {
        assert_eq!(pic_size((1200.0, 1600.0), PIC), (165.0, 220.0));
        assert_eq!(pic_size((1600.0, 900.0), PIC), (220.0, 124.0));
        assert_eq!(pic_size((1600.0, 900.0), 440.0), (440.0, 248.0));
        assert_eq!(pic_size((100.0, 2000.0), PIC), (40.0, 800.0));
        assert_eq!(pic_size((0.0, 0.0), PIC), (220.0, 156.0));
    }

    #[test]
    fn an_old_picture_is_reframed_and_a_mood_board_slot_is_not() {
        let pic = |w: f64, h: f64| Thing { item: BoardItem { kind: ItemKind::Image, media: Some("m".into()), x: 100.0, y: 100.0, w, h, ..BoardItem::default() }, task: None };
        let mut old = pic(220.0, 156.0);
        assert!(old.is_blind() && pic(440.0, 312.0).is_blind());
        old.reframe((1200.0, 1600.0));
        assert_eq!((old.x, old.y, old.w, old.h), (152.0, 100.0, 117.0, 156.0));
        assert!(!old.is_blind());
        assert!([(116.0, 150.0), (116.0, 96.0), (116.0, 140.0), (116.0, 86.0)].iter().all(|(w, h)| !pic(*w, *h).is_blind()));
    }
}
