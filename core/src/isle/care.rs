//! Nhà của thú: luật chăm, theo mục 2 của docs/game-nuoi-thu.md.
//!
//! Không có thanh nào được cất. Mỗi lần cần thì chạy lại từ lúc con thú nở, qua từng việc chăm, tới bây giờ. Mọi thứ
//! trông như ngẫu nhiên (khẩu vị, món thèm, lúc làm nũng) đều bốc từ id của con thú, nên hai máy ra như nhau.

use super::*;
use crate::rewards::Gift;
use crate::t;
use crate::time::{DAY_MS, Day, HOUR_MS};
use std::collections::{BTreeMap, HashSet};

/// Thứ tự của bốn thanh.
pub const FULL: usize = 0;
pub const FUN: usize = 1;
pub const REST: usize = 2;
pub const CLEAN: usize = 3;

/// Bốn thanh: no, vui, khỏe, sạch, mỗi thanh từ 25 tới 100.
pub type Gauges = [f64; 4];

/// Thanh này còn mấy nấc, từ 1 tới 4.
pub fn notch(gauge: f64) -> usize {
    ((gauge / 25.0).ceil() as usize).clamp(1, 4)
}

/// Đưa một món tới miệng thì nó thế nào.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taste {
    Fine,
    /// Đúng món nó thèm hôm nay.
    Crave,
    /// Món nó ưa nhất.
    Love,
    /// Món nó chê. Nó nhè ra.
    Hates,
    /// Đang no căng.
    Full,
    /// Ăn mãi một món nên ngán.
    Bored,
    /// Hôm nay đã ăn đủ món ngon.
    Enough,
    /// Hết năng lượng để nấu món ngon.
    NoEnergy,
}

impl Taste {
    pub fn eats(self) -> bool {
        matches!(self, Taste::Fine | Taste::Crave | Taste::Love)
    }
}

/// Con thú đang ở nhà, lúc này.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct House {
    pub pet: Id,
    pub gauges: Gauges,
    pub asleep: bool,
    /// Đang đi thám hiểm, hoặc đã về tới cổng mà chưa mở túi.
    pub away: bool,
    /// Zét đang trông hộ, vì quá một ngày chưa ai chăm.
    pub minded: bool,
    /// Đang trong lượt làm Pomodoro. Các thanh đứng yên.
    pub working: bool,
    /// Từ 21 giờ thì tắt đèn là nó ngủ luôn.
    pub evening: bool,
    pub poop: usize,
    /// Đi xa về mà chưa tắm, còn dính lá khô.
    pub leaves: bool,
    /// Chín món trên quầy hôm nay, ba món mỗi ngăn, xếp theo [`Course::ALL`].
    pub menu: Vec<&'static Food>,
    /// Món thèm hôm nay. `None` là đã được ăn.
    pub crave: Option<&'static Food>,
    /// Đang làm nũng: lần thứ mấy, và trò gì.
    pub whim: Option<(i64, &'static Whim)>,
    /// Dạng nó đang nghiêng về lúc còn nhỡ, xem [`FORMS`].
    pub lean: &'static str,
    /// Vuốt lâu lúc này có được tính không.
    pub stroke: bool,
    /// Đêm nay người dùng đã tự tay tắt đèn cho nó chưa.
    pub tucked: bool,
    love: &'static str,
    hate: &'static str,
    treats: usize,
    /// Món vừa ăn và đã ăn liền mấy lần trong hôm nay.
    streak: (String, usize),
}

impl House {
    pub fn taste(&self, food: &Food, energy: i64) -> Taste {
        if food.code == self.hate {
            Taste::Hates
        } else if food.course == Course::Treat && self.treats >= TREATS_A_DAY {
            Taste::Enough
        } else if food.course == Course::Treat && energy < 1 {
            Taste::NoEnergy
        } else if food.course == Course::Full && self.gauges[FULL] > GAUGE_FULL {
            Taste::Full
        } else if self.streak.0 == food.code && self.streak.1 >= BORED_AFTER {
            Taste::Bored
        } else if self.crave.is_some_and(|c| c.code == food.code) {
            Taste::Crave
        } else if food.code == self.love {
            Taste::Love
        } else {
            Taste::Fine
        }
    }

    /// Thanh nó đang thèm nhất. `None` là đang ổn.
    pub fn want(&self) -> Option<usize> {
        (0..4).filter(|i| self.gauges[*i] <= GAUGE_WANT).min_by(|a, b| self.gauges[*a].total_cmp(&self.gauges[*b]))
    }

    /// Tắt đèn ban ngày thì nó có chịu ngủ trưa không.
    pub fn naps(&self) -> bool {
        self.gauges[REST] <= GAUGE_WANT
    }

    pub fn treats_left(&self) -> usize {
        TREATS_A_DAY.saturating_sub(self.treats)
    }

    /// Một món của ngăn này mà nó chịu ăn ngay lúc này, món thèm được chọn trước. Cho nơi không có quầy để tự chọn, như
    /// widget trên điện thoại.
    pub fn dish(&self, course: Course, energy: i64) -> Option<&'static Food> {
        let can = self.menu.iter().copied().filter(|f| f.course == course && self.taste(f, energy).eats());
        can.max_by_key(|f| self.taste(f, energy) == Taste::Crave)
    }

    /// Nét mặt lúc không diễn gì: nhìn dáng là biết nó đang thèm gì. Tên ở mục 5.13 của docs/game-nuoi-thu.md.
    pub fn mood(&self) -> &'static str {
        match (self.whim, self.want()) {
            _ if self.minded => "mung",
            _ if self.asleep || self.evening => "buon-ngu",
            (Some((_, w)), _) => w.mood,
            (_, Some(FULL)) => "them-an",
            (_, Some(FUN)) => "them-choi",
            (_, Some(REST)) => "buon-ngu",
            (_, Some(_)) => "lam",
            _ => "idle",
        }
    }

    /// Đang lấm gì, cách nhau bằng dấu cách.
    pub fn mess(&self) -> String {
        let dirt = match notch(self.gauges[CLEAN]) {
            0..=2 => "vun bun",
            3 => "vun",
            _ => "",
        };
        if self.leaves { format!("la {dirt}") } else { dirt.to_owned() }
    }

    /// Nó đang thế nào, đứng ngay sau tên nó: "Mận thèm ăn".
    pub fn how(&self) -> &'static str {
        match self.want() {
            _ if self.away => t!("đang đi xa"),
            _ if self.asleep => t!("đang ngủ"),
            _ if self.working => t!("đang ngồi làm cùng bạn"),
            Some(FULL) => t!("thèm ăn"),
            Some(FUN) => t!("muốn chơi"),
            Some(CLEAN) => t!("đang lấm lem"),
            Some(_) => t!("buồn ngủ"),
            None => t!("đang ổn"),
        }
    }
}

/// Điều đã biết về một con: để trống là chưa khám phá ra.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub love: Option<&'static Food>,
    pub hate: Option<&'static Food>,
    /// Chỗ thích được gãi, biết sau ba lần vuốt lâu.
    pub itch: Option<&'static Itch>,
    /// Việc chăm đã làm với nó.
    pub cares: usize,
}

/// Cuốn sổ: mọi thứ đã gặp, của mọi con.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub foods: HashSet<&'static str>,
    pub moments: HashSet<&'static str>,
    pub whims: HashSet<&'static str>,
    /// Điểm cao nhất của từng trò, và con đã được điểm đó.
    pub best: BTreeMap<&'static str, (i64, Id)>,
    /// Mã các dạng đã thấy: loài và dạng.
    pub forms: HashSet<(&'static str, &'static str)>,
    pub species: HashSet<&'static str>,
    /// Từng loài đã nghe được mấy chuyện.
    pub stories: BTreeMap<&'static str, usize>,
    /// Đồ đeo đã mở, theo thứ tự trong [`WEARS`], cùng đã làm được bao nhiêu và cần bao nhiêu.
    pub wears: Vec<(&'static Wear, usize, usize)>,
}

/// Một việc chăm có tính, gộp từ [`Care`] và [`Meal`].
#[derive(Clone, Copy)]
struct Act<'a> {
    at: Millis,
    id: &'a str,
    pet: &'a str,
    act: CareAct,
    item: &'a str,
    n: i64,
    rare: Option<&'a str>,
    treat: bool,
}

/// Mọi việc chăm có tính, việc cũ đứng trước.
fn acts(data: &Data) -> Vec<Act<'_>> {
    let cared = data.cares.values().filter(|c| !matches!(c.act, CareAct::Home | CareAct::Spit)).map(|c| Act {
        at: c.created.unwrap_or_default(),
        id: &c.id,
        pet: &c.pet,
        act: c.act,
        item: &c.item,
        n: c.n,
        rare: c.rare.as_deref(),
        treat: false,
    });
    let fed = data.meals.values().map(|m| Act {
        at: m.created.unwrap_or_default(),
        id: &m.id,
        pet: &m.pet,
        act: CareAct::Eat,
        item: &m.food,
        n: 0,
        rare: m.rare.as_deref(),
        treat: true,
    });
    let mut all: Vec<_> = cared.chain(fed).collect();
    all.sort_by(|a, b| (a.at, a.id).cmp(&(b.at, b.id)));
    all
}

/// Những lần mời vào nhà, lần cũ đứng trước.
fn homes(data: &Data) -> Vec<(Millis, &str)> {
    let mut all: Vec<_> = data.cares.values().filter(|c| c.act == CareAct::Home).map(|c| (c.created.unwrap_or_default(), &*c.id, &*c.pet)).collect();
    all.sort_unstable();
    all.into_iter().map(|(at, _, pet)| (at, pet)).collect()
}

/// Các lượt làm Pomodoro, để các thanh đứng yên trong lúc đó.
fn worked(data: &Data, now: Millis) -> Vec<(Millis, Millis)> {
    let mut all: Vec<_> = data
        .pomos
        .values()
        .filter(|p| p.kind.is_work())
        .filter_map(|p| p.created.map(|from| (from, from + p.worked(now))))
        .filter(|(from, to)| to > from)
        .collect();
    all.sort_unstable();
    all
}

fn is_night(at: Millis, clock: &Clock) -> bool {
    let minute = minute_of(at, clock);
    !(i64::from(PET_WAKES)..i64::from(PET_SLEEPS)).contains(&minute)
}

fn minute_of(at: Millis, clock: &Clock) -> i64 {
    (at + i64::from(clock.tz) * MINUTE_MS).rem_euclid(DAY_MS) / MINUTE_MS
}

/// Lần tới đồng hồ treo tường chỉ phút này.
fn next(at: Millis, minute: Minute, clock: &Clock) -> Millis {
    let into = (at + i64::from(clock.tz) * MINUTE_MS).rem_euclid(DAY_MS);
    let ahead = i64::from(minute) * MINUTE_MS - into;
    at + if ahead > 0 { ahead } else { ahead + DAY_MS }
}

/// Một con thú, chạy từ lúc nở tới bây giờ.
struct Life<'a> {
    clock: &'a Clock,
    work: &'a [(Millis, Millis)],
    gauges: Gauges,
    home: bool,
    away: bool,
    minded: bool,
    /// Lần cuối có người chăm.
    last: Millis,
    /// Ngủ vì tắt đèn, tới lúc này.
    bed: Millis,
    poop: usize,
    leaves: bool,
    eaten: usize,
}

impl Life<'_> {
    /// Thời gian trôi mà không có việc gì.
    fn pass(&mut self, from: Millis, to: Millis) {
        if !self.home || self.away || to <= from {
            return;
        }
        let alone = self.last + MINDED_AFTER * HOUR_MS;
        self.wear_off(from, to.min(alone));
        if to > alone {
            self.minded = true;
            self.gauges = self.gauges.map(|g| g.max(GAUGE_MINDED));
        }
    }

    /// Các thanh vơi đi, trừ những lượt làm Pomodoro.
    fn wear_off(&mut self, mut from: Millis, to: Millis) {
        let first = self.work.partition_point(|w| w.1 <= from);
        for &(start, end) in &self.work[first..] {
            if start >= to {
                break;
            }
            self.drain(from, start.min(to));
            from = from.max(end);
        }
        self.drain(from, to);
    }

    fn drain(&mut self, mut from: Millis, to: Millis) {
        while from < to {
            let asleep = from < self.bed || is_night(from, self.clock);
            let edge = if from < self.bed { self.bed } else { next(from, PET_WAKES, self.clock).min(next(from, PET_SLEEPS, self.clock)) };
            let until = edge.min(to);
            let hours = (until - from) as f64 / HOUR_MS as f64;
            self.add(if asleep { GAUGE_ASLEEP } else { GAUGE_AWAKE }.map(|rate| rate * hours));
            from = until;
        }
    }

    fn add(&mut self, gain: Gauges) {
        for (gauge, gain) in self.gauges.iter_mut().zip(gain) {
            *gauge = (*gauge + gain).clamp(GAUGE_LEAST, 100.0);
        }
    }

    fn cared(&mut self, a: &Act) {
        (self.last, self.minded) = (a.at, false);
        match a.act {
            CareAct::Eat if a.treat => self.add(GAIN_TREAT),
            CareAct::Eat if food_of(a.item).is_some_and(|f| f.course == Course::Snack) => self.add(GAIN_SNACK),
            CareAct::Eat => {
                self.add(GAIN_FULL);
                self.eaten += 1;
                if self.eaten.is_multiple_of(MEALS_PER_POOP) {
                    self.poop = (self.poop + 1).min(POOP_MOST);
                }
            }
            CareAct::Play => self.add(GAIN_PLAY),
            CareAct::Wash => {
                self.add([0.0, 0.0, 0.0, a.n as f64]);
                self.leaves = false;
            }
            CareAct::Sleep => self.bed = next(a.at, PET_WAKES, self.clock),
            CareAct::Nap => {
                self.add(GAIN_NAP);
                self.bed = self.bed.max(a.at + NAP_MINUTES * MINUTE_MS);
            }
            CareAct::Stroke => self.add(GAIN_STROKE),
            CareAct::Sweep => self.poop = self.poop.saturating_sub(1),
            CareAct::Whim => self.add(GAIN_WHIM),
            CareAct::Home | CareAct::Spit => {}
        }
    }
}

enum Turn<'a> {
    Home(bool),
    Care(&'a Act<'a>),
    Leave,
    Back,
}

fn live<'a>(data: &Data, clock: &'a Clock, work: &'a [(Millis, Millis)], homes: &[(Millis, &str)], acts: &[Act], pet: &Pet) -> Life<'a> {
    let born = pet.hatches.unwrap_or(clock.now);
    // Đảo có từ bản 0.1 chưa có lần mời nào, nên con chưa từng được mời thì coi như ở nhà từ lúc nở.
    let first = !homes.iter().any(|h| h.1 == pet.id);
    let mut life = Life { clock, work, gauges: GAUGE_START, home: first, away: false, minded: false, last: born, bed: 0, poop: 0, leaves: false, eaten: 0 };
    let mut turns: Vec<(Millis, Turn)> = homes.iter().map(|(at, who)| (*at, Turn::Home(*who == pet.id))).collect();
    turns.extend(acts.iter().filter(|a| a.pet == pet.id).map(|a| (a.at, Turn::Care(a))));
    for t in data.trips.values().filter(|t| t.crew.contains(&pet.id)) {
        turns.push((t.created.unwrap_or_default(), Turn::Leave));
        turns.extend(t.opened.map(|at| (at, Turn::Back)));
    }
    turns.sort_by_key(|(at, _)| *at);
    let mut from = born;
    for (at, turn) in turns {
        let at = at.clamp(from, clock.now.max(from));
        life.pass(from, at);
        from = at;
        match turn {
            Turn::Home(mine) => {
                if mine {
                    (life.last, life.minded) = (at, false);
                }
                life.home = mine;
            }
            Turn::Care(a) => life.cared(a),
            Turn::Leave => life.away = true,
            Turn::Back => {
                life.away = false;
                (life.last, life.minded) = (at, false);
                life.add([0.0, 0.0, 0.0, -DIRT_TRIP]);
                life.leaves = true;
            }
        }
    }
    life.pass(from, clock.now);
    life
}

/// Con đang ở nhà là con được mời gần nhất. Chưa mời con nào thì là con nở gần nhất đã có tên: con chưa có tên còn đứng
/// ngoài đảo đợi, để nó ở nhà thì căn nhà của con khác bị giấu mất.
fn at_home<'a>(homes: &[(Millis, &str)], pets: &'a [Member]) -> Option<&'a Member> {
    let asked = homes.iter().rev().find_map(|(_, id)| pets.iter().find(|m| m.pet.id == *id));
    asked.or_else(|| pets.iter().rev().find(|m| !m.pet.name.is_empty())).or_else(|| pets.last())
}

pub(super) fn house(data: &Data, clock: &Clock, pets: &[Member]) -> Option<House> {
    let homes = homes(data);
    let m = at_home(&homes, pets)?;
    let (pet, now) = (&m.pet, clock.now);
    let (acts, work) = (acts(data), worked(data, now));
    let life = live(data, clock, &work, &homes, &acts, pet);
    let mine: Vec<&Act> = acts.iter().filter(|a| a.pet == pet.id).collect();
    let today = clock.today();
    let eaten: Vec<&&Act> = mine.iter().filter(|a| a.act == CareAct::Eat && clock.day_of(a.at) == today).collect();
    let last = eaten.last().map_or("", |a| a.item);
    let streak = eaten.iter().rev().take_while(|a| a.item == last).count();
    let (love, hate) = (loves(&pet.id), hates(&pet.id));
    let crave = craves(&pet.id, today);
    let known = page_of(data, &mine, &pet.id);
    let minute = minute_of(now, clock);
    let asleep = !life.away && (now < life.bed || is_night(now, clock));
    let working = data.pomo_now().is_some_and(|p| p.kind.is_work() && p.ends.is_some());
    let quiet = asleep || life.away || working;
    Some(House {
        pet: pet.id.clone(),
        gauges: life.gauges,
        asleep,
        away: life.away,
        minded: life.minded,
        working,
        tucked: now < life.bed,
        evening: minute >= i64::from(PET_YAWNS) || minute < i64::from(PET_WAKES),
        poop: life.poop,
        leaves: life.leaves,
        menu: menu(today, crave, &known),
        crave: eaten.iter().all(|a| a.item != crave.code).then_some(crave),
        whim: whim(&pet.id, &mine).filter(|_| !quiet),
        lean: if m.teen() { lean(&mine, clock) } else { "" },
        stroke: mine.iter().rev().find(|a| a.act == CareAct::Stroke).is_none_or(|a| now - a.at >= STROKE_EVERY * MINUTE_MS),
        love,
        hate,
        treats: m.today,
        streak: (last.to_owned(), streak),
    })
}

// ---- Khẩu vị và tính nết, bốc từ id

fn loves(pet: &str) -> &'static str {
    FOODS[id::roll(&["love", pet], TASTED)].code
}

fn hates(pet: &str) -> &'static str {
    let (love, at) = (loves(pet), id::roll(&["hate", pet], TASTED - 1));
    let mut rest = FOODS[..TASTED].iter().filter(|f| f.code != love);
    rest.nth(at).expect("bốc trong số món còn lại").code
}

/// Món thèm hôm nay, không bao giờ là món nó chê.
fn craves(pet: &str, day: Day) -> &'static Food {
    let hate = hates(pet);
    let mut can = FOODS.iter().filter(|f| f.code != hate);
    can.nth(id::roll(&["crave", pet, &day.to_string()], FOODS.len() - 1)).expect("bốc trong số món còn lại")
}

pub fn mind(pet: &str) -> &'static Trait {
    &TRAITS[id::roll(&["mind", pet], TRAITS.len())]
}

pub fn itch(pet: &str) -> &'static Itch {
    &ITCHES[id::roll(&["itch", pet], ITCHES.len())]
}

/// Quầy bếp mỗi ngày đổi ba món mỗi ngăn. Món thèm hôm nay và món ưa đã biết thì luôn có, món chê đã biết thì thôi bày.
fn menu(day: Day, crave: &'static Food, known: &Page) -> Vec<&'static Food> {
    let day = day.to_string();
    let first = |f: &Food| if f == crave { 0 } else if Some(f) == known.love { 1 } else { 2 };
    let pick = |course: Course| {
        let mut all: Vec<&'static Food> = FOODS.iter().filter(|f| f.course == course && Some(*f) != known.hate).collect();
        all.sort_by_key(|f| (first(f), id::roll(&["menu", &day, f.code], 1 << 20)));
        all.truncate(3);
        // Món thèm không đứng mãi một chỗ.
        all.sort_by_key(|f| id::roll(&["seat", &day, f.code], 1 << 20));
        all
    };
    Course::ALL.into_iter().flat_map(pick).collect()
}

fn page_of(data: &Data, mine: &[&Act], pet: &str) -> Page {
    let (love, hate) = (loves(pet), hates(pet));
    let ate = |code: &str| mine.iter().any(|a| a.act == CareAct::Eat && a.item == code);
    let spat = data.cares.values().any(|c| c.act == CareAct::Spit && c.pet == pet);
    Page {
        love: food_of(love).filter(|_| ate(love)),
        hate: food_of(hate).filter(|_| spat),
        itch: (mine.iter().filter(|a| a.act == CareAct::Stroke).count() >= 3).then(|| itch(pet)),
        cares: mine.len(),
    }
}

pub fn page(data: &Data, pet: &str) -> Page {
    let acts = acts(data);
    page_of(data, &acts.iter().filter(|a| a.pet == pet).collect::<Vec<_>>(), pet)
}

// ---- Ý riêng của nó

/// Cứ vài việc chăm thì nó giở một trò. Trò chỉ còn đó tới việc chăm kế tiếp, nên lờ đi thì nó tự thôi.
fn whim(pet: &str, mine: &[&Act]) -> Option<(i64, &'static Whim)> {
    let done = mine.iter().filter(|a| a.act == CareAct::Whim);
    let count = mine.len() - done.clone().count();
    let (least, most) = WHIM_EVERY;
    let (mut turn, mut at) = (0, 0);
    while at < count {
        at += least + id::roll(&["whim", pet, &turn.to_string()], most - least + 1);
        turn += 1;
    }
    let mut done = done;
    let here = count > 0 && at == count && !done.any(|a| a.n == turn);
    here.then(|| (turn, &WHIMS[id::roll(&["which whim", pet, &turn.to_string()], WHIMS.len())]))
}

/// Khoảnh khắc hiếm của việc sắp ghi, nếu có. Ưu tiên cảnh chưa thấy; nhóm nào thấy hết rồi thì thỉnh thoảng gặp lại.
pub(crate) fn rare(data: &Data, act: CareAct, id: &str) -> Option<String> {
    let act = if act == CareAct::Nap { CareAct::Sleep } else { act };
    let past = acts(data);
    let seen: HashSet<&str> = past.iter().filter_map(|a| a.rare).collect();
    let lucky = id::roll(&["rare", id], MOMENT_ODDS) == 0;
    let due = past.iter().rev().take_while(|a| a.rare.is_none()).count() >= MOMENT_PITY;
    let group: Vec<&Moment> = MOMENTS.iter().filter(|m| m.act == act).collect();
    let fresh: Vec<&Moment> = group.iter().copied().filter(|m| !seen.contains(m.code)).collect();
    let from = if !fresh.is_empty() && (lucky || due) {
        fresh
    } else if fresh.is_empty() && lucky {
        group
    } else {
        return None;
    };
    (!from.is_empty()).then(|| from[id::roll(&["which moment", id], from.len())].code.to_owned())
}

// ---- Lớn lên và thân

/// Ba số đếm lúc còn nhỡ, mỗi số tăng có hạn mỗi ngày: đồ vặt, chơi, vuốt cùng tắt đèn.
fn lean(mine: &[&Act], clock: &Clock) -> &'static str {
    let from = mine.iter().filter(|a| a.treat).nth(MEALS_TO_TEEN - 1).map_or(Millis::MAX, |a| a.at);
    let kind = |a: &&&Act| match a.act {
        CareAct::Eat if !a.treat && food_of(a.item).is_some_and(|f| f.course == Course::Snack) => Some(0),
        CareAct::Play => Some(1),
        CareAct::Stroke | CareAct::Sleep | CareAct::Nap => Some(2),
        _ => None,
    };
    let mut days: BTreeMap<(usize, Day), usize> = BTreeMap::new();
    for a in mine.iter().filter(|a| a.at >= from) {
        if let Some(kind) = kind(&a) {
            *days.entry((kind, clock.day_of(a.at))).or_default() += 1;
        }
    }
    let mut score = [0, 1, 2].map(|k| (days.iter().filter(|(key, _)| key.0 == k).map(|(_, n)| (*n).min(LEAN_A_DAY)).sum::<usize>(), k));
    score.sort_unstable();
    let [_, second, best] = score;
    if best.0 >= second.0 + FORM_LEAD { FORMS[best.1 + 1].code } else { "" }
}

/// Dạng nó ra khi vừa ăn món ngon cuối cùng.
pub(crate) fn grown_form(data: &Data, clock: &Clock, pet: &str) -> String {
    let acts = acts(data);
    lean(&acts.iter().filter(|a| a.pet == pet).collect::<Vec<_>>(), clock).to_owned()
}

/// Số ngày bên nhau của từng con: ngày nào có chăm hoặc đón về thì thêm một.
pub(super) fn bonds(data: &Data, clock: &Clock) -> BTreeMap<String, usize> {
    let mut days: BTreeMap<String, HashSet<Day>> = BTreeMap::new();
    let cared = acts(data).into_iter().map(|a| (a.pet.to_owned(), a.at));
    let met = data.trips.values().filter_map(|t| t.opened.map(|at| (t, at))).flat_map(|(t, at)| t.crew.iter().map(move |id| (id.clone(), at)));
    for (pet, at) in cared.chain(met) {
        days.entry(pet).or_default().insert(clock.day_of(at));
    }
    days.into_iter().map(|(pet, days)| (pet, days.len())).collect()
}

/// Hôm nay đã quét mấy đống. Mỗi đống là một khóm hoa nở trên đảo tới hôm sau.
pub(super) fn blooms(data: &Data, clock: &Clock) -> usize {
    let swept = |c: &&Care| c.act == CareAct::Sweep && c.created.is_some_and(|at| clock.day_of(at) == clock.today());
    data.cares.values().filter(swept).count()
}

pub fn book(data: &Data, clock: &Clock) -> Book {
    let acts = acts(data);
    let Some(scene) = scene(data, clock) else { return Book::default() };
    let count = |act: CareAct| acts.iter().filter(|a| a.act == act).count();
    let of = |act: CareAct| acts.iter().filter(move |a| a.act == act);
    let mut book = Book {
        foods: of(CareAct::Eat).filter_map(|a| food_of(a.item)).map(|f| f.code).collect(),
        moments: acts.iter().filter_map(|a| moment_of(a.rare?)).map(|m| m.code).collect(),
        whims: of(CareAct::Whim).filter_map(|a| whim_of(a.item)).map(|w| w.code).collect(),
        ..Book::default()
    };
    for a in of(CareAct::Play) {
        let Some(g) = game(a.item) else { continue };
        let best = book.best.entry(g.code).or_insert((a.n, a.pet.to_owned()));
        if a.n > best.0 {
            *best = (a.n, a.pet.to_owned());
        }
    }
    let mut longest = 0;
    for m in &scene.pets {
        let Some(s) = species(&m.pet.sp) else { continue };
        book.species.insert(s.code);
        if m.adult() {
            book.forms.insert((s.code, form(&m.pet.form).code));
        }
        let heard = STORY_DAYS.iter().filter(|need| m.days >= **need).count();
        let told = book.stories.entry(s.code).or_default();
        *told = heard.max(*told);
        longest = longest.max(m.days);
    }
    // Hai lần tắt đèn trong một đêm vẫn là một tối.
    let nights = of(CareAct::Sleep).map(|a| clock.day_of(a.at)).collect::<HashSet<_>>().len();
    let grown = scene.pets.iter().filter(|m| m.adult()).count();
    let opened = data.trips.values().filter(|t| t.opened.is_some()).count();
    let level = progress::level(data).level as usize;
    let locks = shop::locks(data);
    let have = |need: Need| match need {
        Need::Foods(n) => (book.foods.len(), n),
        Need::Washes(n) => (count(CareAct::Wash), n),
        Need::EveryGame => (book.best.len(), GAMES.len()),
        Need::Score(code, n) => (book.best.get(code).map_or(0, |b| b.0.max(0) as usize), n as usize),
        Need::Nights(n) => (nights, n),
        Need::Strokes(n) => (count(CareAct::Stroke), n),
        Need::Sweeps(n) => (count(CareAct::Sweep), n),
        Need::Whims(n) => (count(CareAct::Whim), n),
        Need::Moments(n) => (book.moments.len(), n),
        Need::Days(n) => (longest, n),
        Need::Trips(n) => (opened, n),
        Need::Grown(n) => (grown, n),
        Need::Gift(code) => (level, rewards::level_of(Gift::Wear(code)).map_or(usize::MAX, |n| n as usize)),
        Need::Shop(code) => (usize::from(locks(Gift::Wear(code)).is_none()), 1),
    };
    let wears = WEARS.iter().map(|w| (w, have(w.need))).map(|(w, (now, goal))| (w, now.min(goal), goal)).collect();
    Book { wears, ..book }
}

impl Book {
    pub fn has_wear(&self, code: &str) -> bool {
        self.wears.iter().any(|(w, now, goal)| w.code == code && now >= goal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pet_has_a_taste_a_dislike_and_never_craves_what_it_dislikes() {
        let day = Day::from_ymd_opt(2026, 12, 26).unwrap();
        for n in 0..300 {
            let pet = format!("con {n}");
            assert_ne!(loves(&pet), hates(&pet));
            assert_ne!(craves(&pet, day).code, hates(&pet));
        }
    }

    #[test]
    fn the_counter_always_has_three_of_each_and_what_it_craves() {
        let mut shown = HashSet::new();
        for n in 1..=28 {
            let day = Day::from_ymd_opt(2026, 11, n).unwrap();
            let (crave, love) = (craves("một con", day), food_of(loves("một con")).unwrap());
            let known = Page { love: Some(love), hate: food_of(hates("một con")), ..Page::default() };
            let menu = menu(day, crave, &known);
            for course in Course::ALL {
                assert_eq!(menu.iter().filter(|f| f.course == course).count(), 3);
            }
            assert!(menu.contains(&crave) && menu.contains(&love) && !menu.contains(&known.hate.unwrap()));
            shown.extend(menu.into_iter().map(|f| f.code));
        }
        // Cả tháng thì gần như món nào cũng đã lên quầy.
        assert!(shown.len() >= 27, "{}", shown.len());
    }

    #[test]
    fn a_gauge_shows_as_one_to_four_notches() {
        assert_eq!([25.0, 26.0, 50.0, 65.0, 75.0, 79.0, 100.0].map(notch), [1, 2, 2, 3, 3, 4, 4]);
    }
}
