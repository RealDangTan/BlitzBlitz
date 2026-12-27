//! Những gì canvas cần vẽ, lấy từ kho dữ liệu. Chữ đang gõ dở đè lên chữ đã lưu.

use crate::plan::{Ask, Ball, Cluster, GHOST, Ghost, Item, Xy};
use crate::prelude::*;
use blitz_core::Spot;
use blitz_core::habits::{self, Span};
use std::collections::BTreeMap;

/// Tên của section đứng tạm khi người dùng chưa có section nào.
pub const FIRST_GROUP: &str = vi!("Habit của tôi");

#[derive(Clone, Debug, PartialEq)]
pub struct GroupRow {
    /// Trống khi đây là section đứng tạm.
    pub id: Id,
    pub name: String,
    pub hue: Hue,
    /// Không còn habit nào, kể cả habit đã cất.
    pub empty: bool,
    /// Tâm của tên trên canvas, khi đã có chỗ.
    pub at: Option<Xy>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bubble {
    pub id: Id,
    pub name: String,
    pub icon: String,
    pub hue: Word,
    pub group: Id,
    /// Số ngày làm đủ trong khoảng đang xem.
    pub n: u32,
    pub today: u32,
    /// Daily goal.
    pub goal: u32,
    pub rest: bool,
    /// Habit làm Cue vừa được ghi: sáng nhẹ lên.
    pub cued: bool,
    /// Habit làm ngay trước nó trong Stack.
    pub after: Option<Id>,
    /// Làm thứ mấy trong Stack, 0 là không nối với habit nào.
    pub step: u32,
    /// Vừa tạo hôm nay và chưa ghi lần nào.
    pub new: bool,
    /// Lệch bao xa so với tên section, khi đã có chỗ.
    pub at: Option<Xy>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub id: Id,
    pub note: bool,
    pub text: String,
    pub art: String,
    pub hue: Word,
    pub tilt: f64,
    pub w: f64,
    pub h: f64,
    /// Người dùng đã tự kéo cỡ.
    pub fixed: bool,
    pub near: Option<Id>,
    /// Góc trên trái, khi đã có chỗ.
    pub at: Option<Xy>,
    hint: Option<Xy>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub groups: Vec<GroupRow>,
    pub bubbles: Vec<Bubble>,
    pub stowed: Vec<(Id, String, String)>,
    pub things: Vec<Thing>,
    /// Khoảng đang xem dài mấy ngày.
    pub days: f64,
}

impl Scene {
    pub fn group(&self, id: &str) -> Option<&GroupRow> {
        self.groups.iter().find(|g| g.id == id)
    }

    pub fn bubble(&self, id: &str) -> Option<&Bubble> {
        self.bubbles.iter().find(|b| b.id == id)
    }

    pub fn thing(&self, id: &str) -> Option<&Thing> {
        self.things.iter().find(|t| t.id == id)
    }
}

pub fn text_of(typed: &BTreeMap<Field, String>, field: Field, saved: &str) -> String {
    typed.get(&field).cloned().unwrap_or_else(|| saved.to_owned())
}

/// `ratios`: bề cao chia bề ngang của những ảnh đã tải xong.
pub fn scene(d: &Data, clock: &Clock, span: Span, typed: &BTreeMap<Field, String>, ratios: &BTreeMap<String, f64>) -> Scene {
    let today = clock.today();
    let counts = habits::counts(d, span, today, today);
    let mut groups: Vec<GroupRow> = d
        .live_habit_groups()
        .into_iter()
        .map(|g| GroupRow {
            id: g.id.clone(),
            name: text_of(typed, Field::Group(g.id.clone()), &g.name),
            hue: g.hue,
            empty: !d.habits.values().any(|h| h.trashed.is_none() && h.group.as_ref() == Some(&g.id)),
            at: g.at.map(xy),
        })
        .collect();
    if groups.is_empty() {
        groups.push(GroupRow { id: Id::new(), name: t!(FIRST_GROUP).into(), hue: Hue::Coral, empty: true, at: None });
    }
    // Habit chưa có section, hoặc section của nó đã bị xóa, thì đứng ở section đầu.
    let home = |h: &blitz_core::Habit| match &h.group {
        Some(id) if groups.iter().any(|g| g.id == *id) => id.clone(),
        _ => groups[0].id.clone(),
    };
    let bubble = |h: &blitz_core::Habit| Bubble {
        id: h.id.clone(),
        name: text_of(typed, Field::Name(h.id.clone()), &h.name),
        icon: h.icon.clone(),
        hue: h.hue.as_str(),
        group: home(h),
        n: counts.get(&h.id).copied().unwrap_or(0),
        today: habits::times_on(d, &h.id, today),
        goal: h.per_day(),
        rest: habits::is_rest(d, &h.id, today),
        cued: habits::is_cued(d, h, clock),
        after: habits::before(d, h).first().map(|first| first.id.clone()),
        step: habits::step(d, h),
        new: h.created.is_some_and(|at| clock.day_of(at) == today) && habits::presses(d, &h.id).next().is_none(),
        // Section của nó đã bị xóa thì chỗ cũ không còn nghĩa gì.
        at: h.at.map(xy).filter(|_| h.group.as_ref().is_none_or(|g| *g == home(h))),
    };
    let thing = |p: &HabitPin| {
        let art = p.media.as_deref().map(art_of).unwrap_or_default();
        let ratio = ratios.get(&art).copied();
        Thing {
            id: p.id.clone(),
            note: p.media.is_none(),
            text: text_of(typed, Field::Pin(p.id.clone()), &p.text),
            hue: p.hue.as_str(),
            tilt: p.tilt,
            w: p.w,
            h: ratio.map_or(p.h, |r| photo_tall(p.w, r)),
            fixed: p.fixed,
            near: p.group.clone().filter(|id| groups.iter().any(|g| g.id == *id)),
            at: p.at.map(xy),
            hint: (p.group.is_none() && (p.x != 0.0 || p.y != 0.0)).then_some((p.x, p.y)),
            art,
        }
    };
    let mut stowed: Vec<_> = d.habits.values().filter(|h| h.stowed && h.trashed.is_none()).collect();
    stowed.sort_by(|a, b| a.order.total_cmp(&b.order));
    let mut pins: Vec<&HabitPin> = d.habit_pins.values().collect();
    pins.sort_by(|a, b| (a.created, &a.id).cmp(&(b.created, &b.id)));
    Scene {
        days: span.days() as f64,
        bubbles: d.live_habits().into_iter().map(bubble).collect(),
        stowed: stowed.into_iter().map(|h| (h.id.clone(), h.name.clone(), h.icon.clone())).collect(),
        things: pins.into_iter().map(thing).collect(),
        groups,
    }
}

/// Ảnh của người dùng, hoặc `pic:<tên>` là ảnh vẽ sẵn của bộ dữ liệu mẫu.
fn art_of(media: &str) -> String {
    media.strip_prefix("pic:").map_or_else(|| format!("media:{media}"), str::to_owned)
}

fn xy(p: Spot) -> Xy {
    (p.x, p.y)
}

/// Khung ảnh rộng `w` thì cao bao nhiêu, gồm viền và chú thích của `HabitPhoto`. `ratio` là bề cao chia bề ngang ảnh.
pub fn photo_tall(w: f64, ratio: f64) -> f64 {
    53.0 + ((w - 22.0) * ratio).round()
}

fn letters(s: &str) -> f64 {
    s.encode_utf16().count() as f64
}

/// Bán kính nhỏ nhất còn đọc được tên. Mọi bong bóng dùng chung một số: tên dài hay nhiều chữ mà được to hơn thì cỡ hết
/// còn đúng theo số ngày.
const SMALLEST: f64 = 47.0;

/// Đề bài cho phần xếp chỗ. `wide` là bề ngang điện thoại, 0 là máy tính. `ranks` giữ thứ hạng của lần xem đầu, để ghi
/// thêm một lần không làm bong bóng đổi chỗ.
pub fn ask(s: &Scene, form: Option<&Form>, wide: f64, about: &str, ranks: StoredValue<BTreeMap<String, BTreeMap<Id, u32>>>) -> Ask {
    let count = s.groups.len();
    let rank = ranks
        .try_update_value(|all| all.entry(about.to_owned()).or_insert_with(|| s.bubbles.iter().map(|b| (b.id.clone(), b.n)).collect()).clone())
        .unwrap_or_default();
    let cluster = |(i, g): (usize, &GroupRow)| {
        let mut mine: Vec<&Bubble> = s.bubbles.iter().filter(|b| b.group == g.id).collect();
        mine.sort_by_key(|b| std::cmp::Reverse(rank.get(&b.id).copied().unwrap_or(0)));
        let mut list: Vec<Ball> = mine
            .into_iter()
            .map(|b| Ball { id: b.id.clone(), n: f64::from(b.n), min: SMALLEST, at: b.at })
            .collect();
        if form.is_some_and(|f| f.group == g.id && f.at.is_none()) {
            list.push(Ball { id: GHOST.into(), n: 0.0, min: SMALLEST, at: None });
        }
        if list.is_empty() {
            list.push(Ball { id: hole_id(&g.id), n: 0.0, min: 60.0, at: None });
        }
        // Từ ba section trở lên thì tên so le trên dưới, để các cụm lồng vào nhau.
        Cluster { id: g.id.clone(), flip: count > 2 && i % 2 == 1, pill: pill_wide(&g.name), list, at: g.at }
    };
    let item = |t: &Thing| Item { id: t.id.clone(), w: t.w, h: t.h, near: t.near.clone(), left: t.note, at: t.at, hint: t.hint };
    Ask {
        wide,
        days: s.days,
        groups: s.groups.iter().enumerate().map(cluster).collect(),
        items: s.things.iter().map(item).collect(),
        ghost: form.and_then(|f| Some(Ghost { group: f.group.clone(), min: SMALLEST, at: f.at? })),
    }
}

/// Bề ngang của tên section.
pub fn pill_wide(name: &str) -> f64 {
    letters(name) * 9.6 + 58.0
}

/// Chỗ trống của một section chưa có habit nào.
pub fn hole_id(group: &str) -> String {
    format!("empty:{group}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::time::add_days;
    use blitz_core::{Completion, Did, Habit};

    fn clock() -> Clock {
        // 24/12/2026, 9:41.
        Clock::new(1_798_080_060_000, 420)
    }

    fn data() -> Data {
        let mut d = Data::default();
        for (id, group) in [("a", Some("g1")), ("b", None), ("c", Some("gone"))] {
            d.put(Habit { id: id.into(), name: id.into(), group: group.map(Into::into), ..Habit::default() }.into());
        }
        d.put(HabitGroup { id: "g1".into(), name: "Cơ thể".into(), ..HabitGroup::default() }.into());
        let day = add_days(clock().today(), -29);
        d.put(Completion { id: "x".into(), what: Did::Habit, of: "a".into(), day, ..Completion::default() }.into());
        d
    }

    #[test]
    fn habits_without_a_section_stand_in_the_first_one() {
        let s = scene(&data(), &clock(), Span::Month, &BTreeMap::new(), &BTreeMap::new());
        assert!(s.bubbles.iter().all(|b| b.group == "g1"));
    }

    #[test]
    fn a_first_section_stands_in_when_there_is_none() {
        let s = scene(&Data::default(), &clock(), Span::Month, &BTreeMap::new(), &BTreeMap::new());
        assert_eq!((s.groups.len(), s.groups[0].name.as_str()), (1, FIRST_GROUP));
    }

    #[test]
    fn a_bubble_knows_the_one_before_it() {
        let mut d = data();
        let b = d.habits["b"].clone();
        d.put(Habit { cue: Some(Cue::After("a".into())), ..b }.into());
        let s = scene(&d, &clock(), Span::Month, &BTreeMap::new(), &BTreeMap::new());
        let link = |id: &str| s.bubble(id).map(|b| (b.after.clone(), b.step)).unwrap();
        assert_eq!([link("a"), link("b"), link("c")], [(None, 1), (Some("a".into()), 2), (None, 0)]);
    }

    #[test]
    fn a_window_counts_back_from_today() {
        let n = |span| scene(&data(), &clock(), span, &BTreeMap::new(), &BTreeMap::new()).bubbles[0].n;
        assert_eq!((n(Span::Week), n(Span::Month), n(Span::Year)), (0, 1, 1));
    }

    #[test]
    fn typed_names_show_before_they_are_saved() {
        let typed = BTreeMap::from([(Field::Name("a".into()), "Chạy".to_owned())]);
        assert_eq!(scene(&data(), &clock(), Span::Month, &typed, &BTreeMap::new()).bubbles[0].name, "Chạy");
    }

    #[test]
    fn a_place_belongs_to_one_section() {
        let mut d = data();
        for id in ["a", "b", "c"] {
            let h = d.habits[id].clone();
            d.put(Habit { at: Some(Spot { x: 90.0, y: 40.0 }), ..h }.into());
        }
        let s = scene(&d, &clock(), Span::Month, &BTreeMap::new(), &BTreeMap::new());
        assert_eq!(s.bubbles.iter().map(|b| b.at.is_some()).collect::<Vec<_>>(), [true, true, false]);
    }

    #[test]
    fn a_photo_is_as_tall_as_its_picture() {
        let mut d = data();
        d.put(HabitPin { id: "p".into(), media: Some("m".into()), w: 168.0, h: 166.0, ..HabitPin::default() }.into());
        let tall = |ratios: BTreeMap<String, f64>| scene(&d, &clock(), Span::Month, &BTreeMap::new(), &ratios).things[0].h;
        assert_eq!(tall(BTreeMap::new()), 166.0);
        assert_eq!(tall(BTreeMap::from([("media:m".into(), 1.5)])), 53.0 + 219.0);
    }
}
