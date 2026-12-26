//! Đảo nhỏ: trò nuôi thú. Luật ở docs/game-nuoi-thu.md, con số ở `rules.rs`. Nội dung ở `isle/pack.rs` (loài, đồ lạ, đồ
//! bán) và `isle/life.rs` (món ăn, trò chơi, khoảnh khắc...). Luật chăm con thú ở nhà nằm ở `isle/care.rs`.
//!
//! Dữ liệu chỉ giữ sự việc: [`Isle`], [`Pet`], [`Meal`], [`Care`], [`Trip`], [`Decor`], [`Plot`]. Còn bao nhiêu năng lượng
//! và xu, con nào đã lớn, đội nào đang đi, thú đang đói hay no đều tính lại ở [`scene`], nên máy nào nhìn cũng ra cùng
//! một hòn đảo. Làm gì trên đảo thì qua [`crate::act::Play`].

mod care;
mod life;
mod pack;

pub use care::*;
pub use life::*;
pub use pack::*;

use crate::data::Data;
use crate::id;
use crate::model::*;
use crate::progress::{self, Level};
use crate::rewards;
use crate::rules::*;
use crate::shop;
use crate::time::{Clock, MINUTE_MS, Millis, Minute};
use std::collections::BTreeSet;

/// Id của bản ghi [`Isle`] duy nhất.
pub const ISLE: &str = "isle";

/// Hai quả trứng đầu tiên có id cố định, để hai máy cùng mở đảo lúc mất mạng thì vẫn chỉ có hai quả.
pub(crate) fn egg_id(sp: &str) -> Id {
    id::derived(&["egg", sp])
}

pub(crate) fn meal_id(pet: &str, turn: usize) -> Id {
    id::derived(&["meal", pet, &turn.to_string()])
}

pub(crate) fn plot_id(turn: usize) -> Id {
    id::derived(&["plot", &turn.to_string()])
}

/// Quả trứng nhặt được trong một chuyến.
pub(crate) fn found_egg_id(trip: &str) -> Id {
    id::derived(&["egg", trip])
}

/// Quả trứng tặng ở một Level.
fn gift_egg_id(level: i64) -> Id {
    id::derived(&["egg", "level", &level.to_string()])
}

/// Quả trứng mua ở Shop.
fn shop_egg_id(item: &str) -> Id {
    id::derived(&["egg", "shop", item])
}

/// Con thú nở ra, hay sắp nở, từ quả trứng mua ở Shop. `None` là quả đó chưa vào ổ.
pub(crate) fn bought_egg<'a>(data: &'a Data, item: &str) -> Option<&'a Pet> {
    data.pets.get(&shop_egg_id(item))
}

/// Lúc một việc trên đảo xong, `minutes` phút kể từ đầu phút này. Đồng hồ của giao diện chỉ nhảy khi sang phút mới, nên
/// tính từ giữa phút thì quả trứng nở ngay vẫn phải đợi, và chuyến 30 phút lại hiện là 31.
pub(crate) fn due(now: Millis, minutes: i64) -> Millis {
    now - now.rem_euclid(MINUTE_MS) + minutes * MINUTE_MS
}

/// Một con thú đã nở.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Member {
    pub pet: Pet,
    /// Đã ăn mấy món ngon, và trong đó hôm nay mấy món.
    pub meals: usize,
    pub today: usize,
    /// Số ngày bên nhau.
    pub days: usize,
}

impl Member {
    pub fn adult(&self) -> bool {
        self.meals >= MEALS_TO_GROW
    }

    /// Đã qua tuổi bé mà chưa lớn.
    pub fn teen(&self) -> bool {
        (MEALS_TO_TEEN..MEALS_TO_GROW).contains(&self.meals)
    }

    /// Tuổi của nó, như tên trong bộ hình vẽ.
    pub fn stage(&self) -> &'static str {
        if self.adult() {
            "adult"
        } else if self.teen() {
            "teen"
        } else {
            "baby"
        }
    }

    /// Con nhỡ chỉ đi được chuyến ngắn nhất.
    pub fn can_go(&self, len: TripLen) -> bool {
        self.adult() || (self.teen() && len == TripLen::Short)
    }

    /// Hôm nay còn ăn được mấy món ngon.
    pub fn treats_left(&self) -> usize {
        TREATS_A_DAY.saturating_sub(self.today)
    }

    /// Các trò nó đã học được.
    pub fn tricks(&self) -> impl Iterator<Item = &'static Trick> + use<> {
        let days = self.days;
        TRICKS.iter().filter(move |t| t.days <= days)
    }
}

/// Hòn đảo lúc này.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    /// Bỏ tick một việc mà năng lượng của nó đã dùng thì ở đây là 0, và việc xong sau đó bù phần thiếu trước. Xu cũng vậy.
    pub energy: i64,
    pub coins: i64,
    /// Thú đã nở, con nở trước đứng trước.
    pub pets: Vec<Member>,
    /// Trứng chưa vào ổ, kể cả trứng tặng ở những Level đã tới và trứng mua ở Shop.
    pub eggs: Vec<Pet>,
    /// Trứng đang nằm trong ổ.
    pub nest: Option<Pet>,
    /// Chuyến chưa mở túi. Hai máy cùng cử đội lúc mất mạng thì có hai chuyến, mở xong chuyến này mới thấy chuyến kia.
    pub trip: Option<Trip>,
    /// Chuyến đó đã về tới cổng.
    pub back: bool,
    /// Mã các đồ lạ đã cất vào đảo.
    pub curios: BTreeSet<String>,
    /// Đồ đã mua mà chưa trả, kể cả món đang cất.
    pub decor: Vec<Decor>,
    pub plots: usize,
    /// Đã cử đội đi lần nào chưa. Cửa hàng mở từ lúc đó.
    pub sent: bool,
    /// Con đang ở nhà. `None` khi chưa con nào nở.
    pub house: Option<House>,
    /// Bấy nhiêu khóm hoa đang nở trên đảo, nhờ quét dọn trong hôm nay.
    pub blooms: usize,
}

impl Scene {
    pub fn member(&self, id: &str) -> Option<&Member> {
        self.pets.iter().find(|m| m.pet.id == id)
    }

    /// Có con nào đi được chuyến ngắn nhất chưa.
    pub fn can_go(&self) -> bool {
        self.pets.iter().any(|m| m.can_go(TripLen::Short))
    }

    /// Con đang ở nhà, cùng tuổi và số ngày bên nhau của nó.
    pub fn resident(&self) -> Option<&Member> {
        self.member(&self.house.as_ref()?.pet)
    }

    /// Giá của ô đất kế tiếp. `None` là đã mua hết.
    pub fn next_plot(&self) -> Option<i64> {
        PLOT_PRICES.get(self.plots.checked_sub(PLOTS_FREE)?).copied()
    }

    /// Xu một đội đem về từ Đồng Lá Non.
    pub fn pay(&self, len: TripLen, crew: &[Id]) -> i64 {
        let fits = |id: &&Id| self.member(id).and_then(|m| species(&m.pet.sp)).is_some_and(|s| s.home == MEADOW);
        let percent = 100 + CREW_BONUS * crew.iter().filter(fits).count() as i64;
        (trip_rule(len).coins * percent + 99) / 100
    }

    /// Không còn gì đợi người chơi, chỉ còn ngắm và sắp đồ.
    pub fn calm(&self) -> bool {
        let baby = self.pets.iter().any(|m| !m.adult() && m.treats_left() > 0);
        let waiting = self.back
            || self.pets.iter().any(|m| m.pet.name.is_empty())
            || (baby && self.energy > 0)
            || (self.nest.is_none() && !self.eggs.is_empty() && self.energy >= NEST_ENERGY)
            || (self.trip.is_none() && self.can_go() && self.energy >= trip_rule(TripLen::Short).energy);
        !waiting
    }
}

/// Đảo lúc này. `None` là chưa mở đảo lần nào.
pub fn scene(data: &Data, clock: &Clock) -> Option<Scene> {
    let isle = data.isles.get(ISLE)?;
    let now = clock.now;
    let (energy, coins) = purse(data, isle);
    let hatched = |p: &Pet| p.hatches.is_some_and(|at| at <= now);
    let bonds = bonds(data, clock);
    let member = |p: &Pet| {
        let meals = || data.meals.values().filter(|m| m.pet == p.id);
        let today = meals().filter(|m| m.created.is_some_and(|at| clock.day_of(at) == clock.today())).count();
        Member { meals: meals().count(), today, days: bonds.get(&p.id).copied().unwrap_or_default(), pet: p.clone() }
    };
    let mut pets: Vec<Member> = data.pets.values().filter(|p| hatched(p)).map(member).collect();
    pets.sort_by(|a, b| (a.pet.hatches, &a.pet.id).cmp(&(b.pet.hatches, &b.pet.id)));
    let trip = data.trips.values().filter(|t| t.opened.is_none()).min_by_key(|t| (t.back, &t.id)).cloned();
    let mut decor: Vec<Decor> = data.decors.values().filter(|d| d.returned.is_none() && good(&d.item).is_some()).cloned().collect();
    decor.sort_by(|a, b| (a.created, &a.id).cmp(&(b.created, &b.id)));
    let house = house(data, clock, &pets);
    Some(Scene {
        house,
        blooms: blooms(data, clock),
        energy: energy.max(0),
        coins: coins.max(0),
        pets,
        eggs: data.pets.values().filter(|p| p.hatches.is_none()).cloned().chain(fresh_eggs(data)).collect(),
        nest: data.pets.values().filter(|p| p.hatches.is_some_and(|at| at > now)).min_by_key(|p| p.hatches).cloned(),
        back: trip.as_ref().is_some_and(|t| t.back <= now),
        trip,
        curios: data.trips.values().filter(|t| t.opened.is_some()).filter_map(|t| t.curio.clone()).collect(),
        decor,
        plots: PLOTS_FREE + data.plots.len(),
        sent: !data.trips.is_empty(),
    })
}

/// Trứng tặng ở những Level đã tới và trứng mua ở Shop, mà chưa vào ổ. Nó chỉ thành bản ghi lúc vào ổ, với id tính ra được,
/// nên hai máy cùng ấp thì vẫn là một quả.
fn fresh_eggs(data: &Data) -> Vec<Pet> {
    let given = rewards::eggs(progress::level(data).level).into_iter().map(|(level, sp)| (gift_egg_id(level), sp));
    let bought = shop::eggs(data).map(|(item, sp)| (shop_egg_id(item), sp));
    let eggs = given.chain(bought).map(|(id, sp)| Pet { id, sp: sp.into(), ..Pet::default() });
    eggs.filter(|p| !data.pets.contains_key(&p.id)).collect()
}

/// XP có trước, và từ lúc mở đảo.
fn earned(data: &Data, isle: &Isle) -> (i64, i64) {
    let (mut before, mut since) = (0, 0);
    for (c, xp, _) in progress::gains(data) {
        if c.created < isle.created {
            before += xp;
        } else {
            since += xp;
        }
    }
    (before, since)
}

/// Level lúc mở đảo. Hộp xu chỉ tính những Level lên sau đó. `None` là chưa mở đảo.
pub fn opening_level(data: &Data) -> Option<i64> {
    data.isles.get(ISLE).map(|isle| Level::of(earned(data, isle).0).level)
}

/// Năng lượng và xu còn lại, tính lại từ đầu. Số âm là phần đã tiêu quá.
fn purse(data: &Data, isle: &Isle) -> (i64, i64) {
    let (before, since) = earned(data, isle);
    let eaten = data.meals.len() as i64;
    let hatched: i64 = data.pets.values().map(|p| p.cost).sum();
    let walked: i64 = data.trips.values().map(|t| t.cost).sum();
    let energy = GIFT_ENERGY + since / XP_PER_ENERGY - eaten - hatched - walked;

    let level = Level::of(before + since).level;
    let boxes: i64 = (Level::of(before).level + 1..=level).map(level_box).sum();
    let brought: i64 = data.trips.values().filter(|t| t.opened.is_some()).map(|t| t.coins + t.extra).sum();
    // Mua rồi mới tới Level tặng đúng món đó thì số xu đã trả tự về lại, nên mua sớm không bao giờ thiệt.
    let gifted = |d: &Decor| shop::gift_level(&d.item).is_some_and(|n| level >= n);
    let bought: i64 = data.decors.values().filter(|d| d.returned.is_none() && !gifted(d)).map(|d| d.paid).sum();
    let land: i64 = data.plots.values().map(|p| p.paid).sum();
    (energy, GIFT_COINS + boxes + brought - bought - land)
}

/// Chuyến sắp đi tới Đồng Lá Non. Có gặp gì không thì bốc từ `id` của chính nó.
pub(crate) fn depart(data: &Data, scene: &Scene, id: Id, len: TripLen, crew: Vec<Id>, now: Millis) -> Trip {
    let rule = trip_rule(len);
    let mut past: Vec<&Trip> = data.trips.values().filter(|t| t.land == MEADOW).collect();
    past.sort_by_key(|t| (t.created, &t.id));
    let dry: i64 = past.iter().rev().take_while(|t| t.curio.is_none() && t.extra == 0).map(|t| t.cost).sum();
    let found = dry >= MEADOW_PITY || id::roll(&["find", &id], 100) < rule.find;
    let left: Vec<&Curio> = CURIOS.iter().filter(|c| past.iter().all(|t| t.curio.as_deref() != Some(c.code))).collect();
    let curio = (found && !left.is_empty()).then(|| left[id::roll(&["which", &id], left.len())].code.to_owned());
    let egg = stray_egg(data, &id, rule.egg);
    Trip {
        created: Some(now),
        land: MEADOW.into(),
        len,
        back: due(now, rule.minutes),
        cost: rule.energy,
        coins: scene.pay(len, &crew),
        extra: if found && left.is_empty() { CURIO_COINS } else { 0 },
        curio,
        egg,
        opened: None,
        crew,
        id,
    }
}

/// Quả trứng nhặt được trong chuyến này, nếu có. Loài chưa gặp ra trước. Đảo đủ chỗ rồi thì thôi.
fn stray_egg(data: &Data, trip: &str, chance: usize) -> Option<String> {
    let mut past: Vec<&Trip> = data.trips.values().collect();
    past.sort_by_key(|t| (t.created, &t.id));
    let dry: i64 = past.iter().rev().take_while(|t| t.egg.is_none()).map(|t| t.cost).sum();
    // Trứng trong túi chưa mở cũng đã có chỗ.
    let carried: Vec<&str> = past.iter().filter(|t| t.opened.is_none()).filter_map(|t| t.egg.as_deref()).collect();
    let waiting = fresh_eggs(data);
    let full = data.pets.len() + waiting.len() + carried.len() >= PETS_MOST;
    if full || (dry < EGG_PITY && id::roll(&["stray", trip], 100) >= chance) {
        return None;
    }
    let met = |code: &str| data.pets.values().chain(&waiting).any(|p| p.sp == code) || carried.contains(&code);
    let wild = || SPECIES.iter().filter(|s| s.wild).map(|s| s.code);
    let fresh: Vec<&str> = wild().filter(|code| !met(code)).collect();
    let from = if fresh.is_empty() { wild().collect() } else { fresh };
    Some(from[id::roll(&["which egg", trip], from.len())].to_owned())
}
