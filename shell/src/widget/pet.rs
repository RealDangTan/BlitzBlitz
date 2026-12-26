//! Nuôi thú ngay trên màn hình chính. Luật chăm nằm ở `blitz_core::isle`, hình con thú là chính hình của widget Đảo nhỏ trên
//! desktop.
//!
//! Widget đứng yên và chỉ nhận bấm, nên ở đây chỉ có những việc một lần bấm là xong: cho ăn, vuốt, quét dọn, tắt đèn. Chơi
//! trò, tắm, thay đồ và ra đảo thì mở app.

#[allow(dead_code)]
#[path = "../../../ui/widgets/src/parts/pet/draw.rs"]
mod draw;

use super::faces::{baloo, nunito, open};
use super::paint::{Area, Ink, Pen, WHITE, oval, tone, var};
use super::{LINGER, Look, Tap, svg};
use blitz_core::act::Play;
use blitz_core::isle::{self, Course, Food, House, Member, Scene};
use blitz_core::model::CareAct;
use blitz_core::wire::Go;
use blitz_core::{Clock, Data, Hue, Id, Millis, fmt, t};
use serde::{Deserialize, Serialize};

/// Đồi cỏ ở Đồng Lá Non, khung 260 x 120.
const LAND: &str = include_str!("../../../ui/widgets/src/parts/art/pet-land.svg");
/// Con thú đứng trong khoảng này, phần còn lại là thẻ và nút.
const YARD: f32 = 152.0;
const HEART: &str = "M12 21C4 15 2 10 4 6.5C6 3 10.5 3.5 12 7C13.5 3.5 18 3 20 6.5C22 10 20 15 12 21Z";
/// Bốn thanh theo thứ tự trong `House::gauges`, cùng màu và icon với bốn phòng trong nhà của nó.
const GAUGES: [(Hue, &str); 4] = [(Hue::Coral, "cooking-pot"), (Hue::Yellow, "volleyball"), (Hue::Grape, "moon"), (Hue::Sky, "shower-head")];

/// Việc vừa làm với nó ở widget này. Nó vui một lúc rồi thôi.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cared {
    pub act: CareAct,
    pub at: Millis,
    /// Dòng đã ghi, để kể lại nếu trong đó có khoảnh khắc hiếm. Trống là chỉ vuốt cho vui, không ghi gì.
    pub id: Id,
}

/// Một nút: màu, icon, chữ, và bấm vào thì sao.
type Button = (Hue, &'static str, &'static str, Tap);

pub fn face(look: &Look, pen: &mut Pen, w: f32, h: f32) -> String {
    let Some(scene) = isle::scene(look.data, &look.clock) else {
        return invite(pen, w, h, None);
    };
    if let Some(trip) = scene.trip.as_ref().filter(|_| !scene.back) {
        look.until(trip.back);
    }
    let Some((m, house)) = scene.resident().zip(scene.house.as_ref()) else {
        return invite(pen, w, h, None);
    };
    if m.pet.name.is_empty() {
        return invite(pen, w, h, Some(m));
    }
    let cared = look.stay.cared.as_ref().filter(|c| !house.away && (0..LINGER).contains(&(look.clock.now - c.at)));
    if let Some(c) = cared {
        look.until(c.at + LINGER);
    }
    land(pen, w, h, house.asleep);
    let told = cared.and_then(|c| moment(look.data, &c.id));
    if house.away {
        signpost(pen, h);
    } else {
        let mood = match cared.map(|c| c.act) {
            _ if house.asleep => "ngu",
            Some(_) if told.is_some() => told.map_or("vui", |m| m.beats.last().map_or("vui", |b| b.0)),
            Some(CareAct::Eat) => "nhai",
            Some(_) => "mung",
            None if house.working => "lam-viec",
            None => house.mood(),
        };
        stand(pen, h, m, mood, house.mess());
        extras(pen, h, house, cared.is_some());
        pen.tap([0.0, 0.0, YARD, h], t!("Vuốt ve {}", m.pet.name), stroke(house));
    }
    let line = match (cared, told) {
        (_, Some(m)) => t!(m.line).to_owned(),
        (Some(c), _) => thanks(look, c).to_owned(),
        _ => how(look, &scene, house),
    };
    let x = YARD + 4.0;
    let (wide, foot) = (w - x - 10.0, h - 64.0);
    card(pen, [x, 10.0, wide, foot - 18.0], m, house, &line);
    let (first, second) = buttons(&scene, m, house);
    let small = if second.is_some() { 60.0 } else { 0.0 };
    let (hue, icon, label, tap) = first;
    pen.button([x, foot, wide - small, 54.0], hue, icon, label, tap);
    if let Some((hue, icon, label, tap)) = second {
        let at = [x + wide - 52.0, foot, 52.0, 54.0];
        pen.plate(at, 16.0, tone(hue, "--face"), tone(hue, "--edge"), 2.0, 6.0);
        pen.icon(icon, at[0] + 14.0, at[1] + 13.0, 24.0, None, tone(hue, "--hink"), 2.6);
        pen.tap(at, label, tap);
    }
    format!("{}, {line}", m.pet.name)
}

/// Chưa mở đảo, chưa có con nào, hoặc con vừa nở chưa có tên: những việc này phải làm trong app.
fn invite(pen: &mut Pen, w: f32, h: f32, born: Option<&Member>) -> String {
    land(pen, w, h, false);
    let (text, label) = match born {
        Some(_) => (t!("Có con vừa nở. Nó đang đợi một cái tên."), t!("Đặt tên")),
        None => (t!("Mở đảo để nhận quả trứng đầu tiên."), t!("Mở đảo")),
    };
    match born {
        Some(m) => stand(pen, h, m, "mung", String::new()),
        None => {
            let egg = draw::Look { sp: isle::FIRST_EGGS[0].into(), stage: "egg", ..draw::Look::default() };
            put(pen, h, &egg);
        }
    }
    let x = YARD + 4.0;
    let wide = w - x - 10.0;
    let paper = [x, 10.0, wide, h - 82.0];
    pen.plate(paper, 16.0, var("--paper"), var("--line-2"), 2.0, 4.0);
    pen.text(baloo([x + 12.0, 14.0, wide - 24.0, h - 92.0], text, 17.0, 21.0, var("--ink")).rows(3).middle());
    pen.button([x, h - 64.0, wide, 54.0], Hue::Mint, "tree-palm", label, open(Go::Isle));
    pen.tap([0.0, 0.0, w, h - 68.0], text, open(Go::Isle));
    text.to_owned()
}

/// Trời và đồi cỏ. Màu không đổi theo bản tối của app: trời tối là vì nó đang ngủ.
fn land(pen: &mut Pen, w: f32, h: f32, night: bool) {
    let sky = if night { 0x2a2f6e } else { 0xd8f3ff };
    pen.block([0.0, 0.0, w, h], 0.0, Ink::both(sky));
    let k = 1.5;
    pen.push([0.0; 3], [w - 260.0 * k, h - 118.0 * k, k], None);
    svg::draw(pen, LAND);
    pen.pop();
    if !night {
        return;
    }
    pen.block([0.0, 0.0, w, h], 0.0, Ink::both(0x1b1f52).fade(0.62));
    for (x, y, r) in [(18.0, 22.0, 1.6), (52.0, 44.0, 1.2), (96.0, 18.0, 1.8), (138.0, 58.0, 1.3), (22.0, 74.0, 1.2)] {
        pen.path(oval(x, y, r, r), Some(WHITE), None, 0.0);
    }
    pen.path("M132 14a13 13 0 1 0 12 18a10 10 0 0 1 -12 -18Z", Some(Ink::both(0xffe9a6)), None, 0.0);
}

/// Con thú trên bãi cỏ bên trái, chân luôn chạm cùng một chỗ dù nó còn bé hay đã lớn.
fn put(pen: &mut Pen, h: f32, it: &draw::Look) {
    let size = (h * 0.86).min(YARD);
    let k = size / draw::FRAME[2] as f32;
    let (x, y) = ((YARD - size) / 2.0 - draw::FRAME[0] as f32 * k, h - 10.0 - 118.0 * k);
    pen.push([0.0; 3], [x, y, k], None);
    svg::draw(pen, &draw::draw(it, "pet"));
    pen.pop();
}

fn stand(pen: &mut Pen, h: f32, m: &Member, mood: &'static str, mess: String) {
    put(pen, h, &draw::Look { sp: m.pet.sp.clone(), stage: m.stage(), mood, form: m.pet.form.clone(), wear: m.pet.wear.clone(), mess, dark: false });
}

/// Tim lúc vừa được chăm, chữ Z lúc ngủ, và mấy đống chưa quét.
fn extras(pen: &mut Pen, h: f32, house: &House, glad: bool) {
    if glad && !house.asleep {
        for (x, y, k) in [(16.0, 34.0, 1.0), (114.0, 18.0, 1.25), (126.0, 58.0, 0.8)] {
            pen.push([0.0; 3], [x, y, k], None);
            pen.path(HEART, Some(Ink::both(0xff5b8d)), None, 0.0);
            pen.pop();
        }
    }
    if house.asleep {
        for (x, y, size) in [(112.0, 58.0, 18.0), (126.0, 38.0, 24.0)] {
            pen.text(baloo([x, y, 24.0, size], "z", size, size, WHITE));
        }
    }
    for n in 0..house.poop.min(3) {
        let (x, y) = (8.0 + 19.0 * n as f32, h - 28.0);
        pen.push([0.0; 3], [x, y, 0.8], None);
        pen.path("M3 24Q-1 17 6 15Q4 9 11 8Q10 3 15 1Q15 6 18 8Q23 10 20 15Q27 17 23 24Z", Some(Ink::both(0x8a5a2b)), None, 0.0);
        pen.path("M9 14.5q4 1.5 8 0", None, Some(Ink::both(0xb9783f)), 2.0);
        pen.pop();
    }
}

/// Nó đi thám hiểm: chỗ nó hay đứng còn tấm biển gỗ.
fn signpost(pen: &mut Pen, h: f32) {
    let y = h - 100.0;
    pen.block([70.0, y + 30.0, 12.0, 62.0], 4.0, Ink::both(0x8a5a2b));
    pen.plate([26.0, y, 100.0, 46.0], 10.0, Ink::both(0xe3ab72), Ink::both(0x8a5a2b), 3.0, 6.0);
    pen.icon("compass", 62.0, y + 8.0, 28.0, None, Ink::both(0x4a2a10), 2.6);
    pen.tap([0.0, 0.0, YARD, h], t!("Mở đảo"), open(Go::Isle));
}

/// Tên, một câu, và bốn thanh. Bấm vào thì mở nhà của nó trong app.
fn card(pen: &mut Pen, at: Area, m: &Member, house: &House, line: &str) {
    let [x, y, w, h] = at;
    pen.plate(at, 16.0, var("--paper"), var("--line-2"), 2.0, 4.0);
    pen.text(baloo([x + 12.0, y + 6.0, w - 24.0, 24.0], m.pet.name.as_str(), 19.0, 24.0, var("--ink")).shrink(14.0));
    let bars = !house.away;
    let room = h - 34.0 - if bars { 26.0 } else { 0.0 };
    let rows = ((room / 17.0) as usize).clamp(1, 3);
    pen.text(nunito([x + 12.0, y + 30.0, w - 24.0, room], line, 14.0, 17.0, var("--ink-2")).rows(rows).shrink(11.0));
    if bars {
        let step = (w - 24.0) / 4.0;
        for (n, ((hue, icon), gauge)) in GAUGES.into_iter().zip(house.gauges).enumerate() {
            let (left, top) = (x + 12.0 + step * n as f32, y + h - 27.0);
            pen.icon(icon, left, top, 15.0, None, tone(hue, "--tink"), 2.6);
            let wide = step - 24.0;
            pen.block([left + 18.0, top + 4.0, wide, 8.0], 4.0, var("--line"));
            pen.block([left + 18.0, top + 4.0, (wide * gauge as f32 / 100.0).max(8.0), 8.0], 4.0, tone(hue, "--fill"));
        }
    }
    pen.tap(at, t!("Nhà của {}", m.pet.name), open(Go::Isle));
}

/// Nút to, và nút nhỏ bên cạnh. Việc nào đang cần hơn thì đứng ở nút to.
fn buttons(scene: &Scene, m: &Member, house: &House) -> (Button, Option<Button>) {
    if house.away {
        let label = if scene.back { t!("Mở túi") } else { t!("Mở đảo") };
        return ((Hue::Mint, if scene.back { "backpack" } else { "tree-palm" }, label, open(Go::Isle)), None);
    }
    let care = |act| Tap::Pet(Some(Play::Care { act, item: String::new(), n: 0 }));
    let feed = |food: &Food| Tap::Pet(Some(Play::Feed { pet: m.pet.id.clone(), food: food.code.into() }));
    let play = (Hue::Mint, "house", t!("Vào nhà"), open(Go::Isle));
    if house.asleep {
        return (play, None);
    }
    let free = house.dish(Course::Full, 0).or_else(|| house.dish(Course::Snack, 0));
    let eat = free.map(|f| (Hue::Coral, "cooking-pot", t!("Cho ăn"), feed(f)));
    let chore = if house.poop > 0 {
        Some((Hue::Yellow, "broom", t!("Quét dọn"), care(CareAct::Sweep)))
    } else if house.evening && !house.tucked {
        Some((Hue::Grape, "moon", t!("Tắt đèn"), care(CareAct::Sleep)))
    } else if !house.evening && house.naps() {
        Some((Hue::Grape, "moon", t!("Ngủ trưa"), care(CareAct::Nap)))
    } else {
        None
    };
    // Con còn đang lớn thì món ngon là thứ giúp nó lớn, nên có năng lượng là mời.
    let treat = house.dish(Course::Treat, scene.energy).filter(|_| !m.adult()).map(|f| (Hue::Pink, "candy", t!("Món ngon, 1 năng lượng, ăn để lớn"), feed(f)));
    match (chore, eat) {
        (Some(chore), Some(eat)) if house.want() == Some(isle::FULL) => (eat, Some(chore)),
        (Some(chore), eat) => (chore, eat.or(Some(play))),
        (None, Some(eat)) => (eat, treat.or(Some(play))),
        (None, None) => (play, treat),
    }
}

/// Vuốt nó. Nó đang làm nũng thì đó là điều nó đợi; vừa vuốt xong thì vuốt nữa nó vẫn vui, chỉ là không ghi thêm.
fn stroke(house: &House) -> Tap {
    let care = |act, item: &str| Tap::Pet(Some(Play::Care { act, item: item.into(), n: 0 }));
    match house.whim {
        Some((_, whim)) => care(CareAct::Whim, whim.code),
        None if house.stroke => care(CareAct::Stroke, ""),
        None => Tap::Pet(None),
    }
}

/// Khoảnh khắc hiếm nằm trong dòng vừa ghi. Đã ghi là đã vào sổ, nên phải kể ngay ở đây, không thì người dùng lỡ mất.
fn moment(data: &Data, id: &str) -> Option<&'static isle::Moment> {
    let rare = data.cares.get(id).map(|c| &c.rare).or_else(|| data.meals.get(id).map(|m| &m.rare))?;
    isle::moment_of(rare.as_deref()?)
}

/// Câu ngay sau khi được chăm.
fn thanks(look: &Look, c: &Cared) -> &'static str {
    match c.act {
        CareAct::Eat => t!("Ngon quá, nó ăn sạch bát."),
        CareAct::Sweep => t!("Sạch rồi. Trên đảo sắp có hoa."),
        CareAct::Sleep | CareAct::Nap => t!("Chúc ngủ ngon."),
        CareAct::Whim => look.data.cares.get(&c.id).and_then(|c| isle::whim_of(&c.item)).map_or(t!("Nó thích lắm."), |w| t!(w.done)),
        _ => t!("Nó thích lắm."),
    }
}

/// Câu lúc bình thường: nó đang giở trò gì, hoặc đang thế nào. Đứng ngay dưới tên nó nên đọc nối được với tên.
fn how(look: &Look, scene: &Scene, house: &House) -> String {
    let back = scene.trip.as_ref().map(|t| t.back);
    match (house.whim, back) {
        _ if house.away && scene.back => t!("Đội về rồi kìa.").to_owned(),
        (_, Some(at)) if house.away => {
            t!("đang đi thám hiểm, {} về", fmt::hhmm(Clock { now: at, ..look.clock }.minute()))
        }
        _ if house.minded => t!("Zét đang trông nó giúp bạn").to_owned(),
        (Some((_, whim)), _) => t!(whim.line).to_owned(),
        _ => match house.crave.filter(|_| !house.asleep && house.want() == Some(isle::FULL)) {
            Some(food) => t!("Thèm {}", t!(food.name)),
            None => house.how().to_owned(),
        },
    }
}
