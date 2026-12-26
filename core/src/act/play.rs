//! Chơi trên Đảo nhỏ. Cách tính nằm ở `isle.rs`, ở đây chỉ xem có làm được không rồi ghi lại.

use super::*;
use crate::coins;
use crate::isle::{self, Course, House, Scene, Taste};
use crate::rewards::Gift;
use crate::shop;

/// Một việc làm trên đảo. Đặt tên cho thú và dời món đồ không có luật gì, nên dùng [`Action::Save`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Play {
    /// Mở đảo lần đầu và chọn một trong hai quả trứng. Quả đó nở ngay, quả kia ở lại đợi.
    Start { sp: String },
    /// Đặt một quả trứng vào ổ.
    Nest { pet: Id },
    /// Đưa một món tới miệng con thú, xem [`House::taste`]. Con ở ngoài đảo thì chỉ nhận món ngon.
    Feed { pet: Id, food: String },
    /// Một việc chăm khác với con đang ở nhà.
    Care { act: CareAct, item: String, n: i64 },
    /// Mời một con vào nhà.
    Invite { pet: Id },
    /// Đeo một món trong tủ, hoặc cởi ra nếu đang đeo.
    Wear { pet: Id, item: String },
    /// Cử một đội tới Đồng Lá Non.
    Send { len: TripLen, crew: Vec<Id> },
    /// Mở túi của đội đã về.
    Open { trip: Id },
    /// Mua một món trong Shop theo giá hôm nay, xem [`shop::wares`]. Chưa mở đảo cũng mua được.
    Buy { item: String },
    /// Trả một món, nhận đúng số xu đã trả.
    GiveBack { decor: Id },
    /// Giữ một món ở lại Sạp cho tới khi mua. Mỗi lúc chỉ giữ một món. `None` là thôi giữ.
    Keep { item: Option<String> },
    /// Mua ô đất kế tiếp.
    Plot,
}

impl Run<'_> {
    pub(super) fn play(&mut self, play: Play) -> Result<(), Refused> {
        let now = self.now();
        match play {
            Play::Start { sp } => self.open_isle(&sp),
            Play::Nest { pet } => {
                let scene = self.isle()?;
                let egg = scene.eggs.iter().find(|p| p.id == pet).filter(|_| scene.nest.is_none()).ok_or(Refused::IsleMoved)?;
                // Trứng tặng khi lên Level hay mua ở Shop thì tới lúc này mới thành bản ghi.
                let egg = Pet { created: egg.created.or(Some(now)), hatches: Some(isle::due(now, NEST_MINUTES)), cost: NEST_ENERGY, ..egg.clone() };
                spend_energy(&scene, NEST_ENERGY)?;
                self.put(egg);
                Ok(())
            }
            Play::Feed { pet, food } => self.feed(pet, food),
            Play::Care { act, item, n } => self.care(act, item, n),
            Play::Invite { pet } => {
                let scene = self.isle()?;
                scene.member(&pet).ok_or(Refused::IsleMoved)?;
                if scene.house.is_some_and(|h| h.pet != pet) {
                    let id = self.made();
                    self.put(Care { id, created: Some(now), pet, act: CareAct::Home, ..Care::default() });
                }
                Ok(())
            }
            Play::Wear { pet, item } => {
                let mut p = self.data().pets.get(&pet).cloned().ok_or(Refused::Missing)?;
                let new = isle::wear_of(&item).ok_or(Refused::Missing)?;
                if p.wear.contains(&item) {
                    p.wear.retain(|w| *w != item);
                } else {
                    if !isle::book(self.data(), &self.ctx.clock).has_wear(&item) {
                        return Err(Refused::Missing);
                    }
                    p.wear.retain(|w| isle::wear_of(w).is_some_and(|w| w.slot != new.slot));
                    p.wear.push(item);
                }
                self.put(p);
                Ok(())
            }
            Play::Send { len, crew } => {
                let scene = self.isle()?;
                let ready = |id: &Id| scene.member(id).is_some_and(|m| m.can_go(len));
                let one_each = crew.iter().collect::<BTreeSet<_>>().len() == crew.len();
                if scene.trip.is_some() || !(1..=CREW_MOST).contains(&crew.len()) || !one_each || !crew.iter().all(ready) {
                    return Err(Refused::IsleMoved);
                }
                spend_energy(&scene, trip_rule(len).energy)?;
                let id = self.made();
                let trip = isle::depart(self.data(), &scene, id, len, crew, now);
                self.put(trip);
                Ok(())
            }
            Play::Open { trip } => {
                let t = self.data().trips.get(&trip).cloned().ok_or(Refused::Missing)?;
                if t.back > now {
                    return Err(Refused::IsleMoved);
                }
                // Bấm hai lần liền thì lần sau không làm gì.
                if t.opened.is_none() {
                    if let Some(sp) = t.egg.clone() {
                        self.put(Pet { id: isle::found_egg_id(&t.id), created: Some(now), sp, ..Pet::default() });
                    }
                    self.put(Trip { opened: Some(now), ..t });
                }
                Ok(())
            }
            Play::Buy { item } => {
                let ware = shop::ware(self.data(), &self.ctx.clock, &item).ok_or(Refused::Missing)?;
                // Bấm hai lần liền thì món chỉ có một cái vẫn chỉ mua một lần.
                if ware.is_mine() {
                    return Ok(());
                }
                self.spend(ware.price)?;
                let id = if ware.thing.is_some() { shop::single_id(&item) } else { self.made() };
                self.put(Decor { id, created: Some(now), item, paid: ware.price, ..Decor::default() });
                Ok(())
            }
            Play::GiveBack { decor } => {
                let d = self.data().decors.get(&decor).cloned().ok_or(Refused::Missing)?;
                if d.returned.is_none() {
                    self.take_off(&d.item)?;
                    self.put(Decor { returned: Some(now), at: None, ..d });
                }
                Ok(())
            }
            Play::Keep { item } => {
                let isle = self.data().isles.get(isle::ISLE).cloned().ok_or(Refused::Missing)?;
                let there = |code: &String| shop::stall(self.data(), &self.ctx.clock).contains(&code.as_str());
                if !item.as_ref().is_none_or(there) {
                    return Err(Refused::Missing);
                }
                self.put(Isle { kept: item.unwrap_or_default(), ..isle });
                Ok(())
            }
            Play::Plot => {
                let scene = self.isle()?;
                let paid = scene.next_plot().ok_or(Refused::IsleMoved)?;
                self.spend(paid)?;
                self.put(Plot { id: isle::plot_id(scene.plots), created: Some(now), paid });
                Ok(())
            }
        }
    }

    /// Món sắp trả thì cất khỏi mọi chỗ đang dùng nó. Trứng đã vào ổ thì không trả được nữa.
    fn take_off(&mut self, item: &str) -> Result<(), Refused> {
        match shop::thing_of(item) {
            Some(Gift::Egg(_)) if isle::bought_egg(self.data(), item).is_some() => return Err(Refused::IsleMoved),
            Some(Gift::Wall { code, .. }) => {
                let p = self.data().prefs();
                if p.wall == code {
                    self.put_prefs(Prefs { wall: String::new(), ..p });
                }
            }
            Some(Gift::Cover { code, .. }) => {
                let f = self.data().front();
                if f.cover.art == code {
                    let cover = Cover { art: Cover::default().art, ..f.cover.clone() };
                    self.put(Front { cover, ..f });
                }
            }
            Some(Gift::Look(look)) => {
                let used: Vec<Task> = self.data().tasks.values().filter(|t| t.count.as_ref().is_some_and(|c| c.look == look)).cloned().collect();
                for t in used {
                    let count = t.count.clone().map(|c| Count { look: CountLook::default(), ..c });
                    self.put(Task { count, ..t });
                }
            }
            Some(Gift::Wear(code)) => {
                let worn: Vec<Pet> = self.data().pets.values().filter(|p| p.wear.iter().any(|w| w == code)).cloned().collect();
                for mut p in worn {
                    p.wear.retain(|w| w != code);
                    self.put(p);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Nó chịu ăn thì mới ghi. Món nó chê thì chỉ ghi lần đầu, để từ đó sổ biết.
    fn feed(&mut self, pet: Id, code: String) -> Result<(), Refused> {
        let (now, scene) = (self.now(), self.isle()?);
        let m = scene.member(&pet).ok_or(Refused::IsleMoved)?;
        let food = isle::food_of(&code).ok_or(Refused::Missing)?;
        let treat = food.course == Course::Treat;
        match scene.house.as_ref().filter(|h| h.pet == pet) {
            Some(h) if h.away => return Err(Refused::IsleMoved),
            Some(h) => match h.taste(food, scene.energy) {
                Taste::Hates => return self.spit(pet),
                Taste::NoEnergy => return Err(Refused::NoEnergy),
                taste if !taste.eats() => return Err(Refused::NotNow),
                _ => {}
            },
            // Con non ngoài đảo cũng lớn được, để nuôi nhiều con mà không phải chăm từng con.
            None if !treat || m.adult() => return Err(Refused::IsleMoved),
            None if m.treats_left() == 0 => return Err(Refused::NotNow),
            None => spend_energy(&scene, 1)?,
        }
        if !treat {
            let id = self.made();
            let rare = isle::rare(self.data(), CareAct::Eat, &id);
            self.put(Care { id, created: Some(now), pet, act: CareAct::Eat, item: code, n: 0, rare });
            return Ok(());
        }
        let id = isle::meal_id(&pet, m.meals);
        let (grows, was) = (m.meals + 1 == MEALS_TO_GROW, m.pet.clone());
        // Chỉ con ở nhà mới diễn cho người dùng xem, nên con ngoài đảo không lấy mất cảnh nào.
        let watched = scene.house.as_ref().is_some_and(|h| h.pet == pet);
        let rare = if watched { isle::rare(self.data(), CareAct::Eat, &id) } else { None };
        self.reply.made.push(id.clone());
        self.put(Meal { id, created: Some(now), pet: pet.clone(), food: code, rare });
        if grows {
            let form = isle::grown_form(self.data(), &self.ctx.clock, &pet);
            self.put(Pet { form, ..was });
        }
        Ok(())
    }

    fn spit(&mut self, pet: Id) -> Result<(), Refused> {
        let known = self.data().cares.values().any(|c| c.act == CareAct::Spit && c.pet == pet);
        if !known {
            let (id, created) = (self.made(), Some(self.now()));
            self.put(Care { id, created, pet, act: CareAct::Spit, ..Care::default() });
        }
        Ok(())
    }

    fn care(&mut self, act: CareAct, item: String, n: i64) -> Result<(), Refused> {
        let house = self.isle()?.house.filter(|h| !h.away).ok_or(Refused::IsleMoved)?;
        let (item, n) = allowed(&house, act, item, n)?;
        let id = self.made();
        let rare = isle::rare(self.data(), act, &id);
        self.put(Care { id, created: Some(self.now()), pet: house.pet, act, item, n, rare });
        Ok(())
    }

    /// Trong ví có đủ bấy nhiêu xu không.
    fn spend(&self, cost: i64) -> Result<(), Refused> {
        if coins::purse(self.data()).left() >= cost { Ok(()) } else { Err(Refused::NoCoins) }
    }

    fn isle(&self) -> Result<Scene, Refused> {
        isle::scene(self.data(), &self.ctx.clock).ok_or(Refused::Missing)
    }

    /// Đảo đã mở rồi thì thôi, vì có thể người dùng vừa bấm hai lần liền.
    fn open_isle(&mut self, sp: &str) -> Result<(), Refused> {
        if !isle::FIRST_EGGS.contains(&sp) {
            return Err(Refused::Missing);
        }
        if self.data().isles.contains_key(isle::ISLE) {
            return Ok(());
        }
        let now = self.now();
        let created = Some(now);
        self.put(Isle { id: isle::ISLE.into(), created, ..Isle::default() });
        for code in isle::FIRST_EGGS {
            let hatches = (code == sp).then(|| isle::due(now, 0));
            self.put(Pet { id: isle::egg_id(code), created, sp: code.into(), hatches, ..Pet::default() });
        }
        let home = Care { id: id::derived(&["home", isle::ISLE]), created, pet: isle::egg_id(sp), act: CareAct::Home, ..Care::default() };
        self.put(home);
        Ok(())
    }
}

/// Lúc này làm việc chăm đó được không, và ghi lại món gì, bao nhiêu.
fn allowed(house: &House, act: CareAct, item: String, n: i64) -> Result<(String, i64), Refused> {
    let ok = match act {
        CareAct::Play => return if isle::game(&item).is_some() { Ok((item, n.max(0))) } else { Err(Refused::Missing) },
        CareAct::Whim => return house.whim.filter(|(_, w)| w.code == item).map(|(turn, _)| (item, turn)).ok_or(Refused::NotNow),
        CareAct::Wash => return Ok((String::new(), n.clamp(0, 100))),
        CareAct::Sleep => house.evening && !house.tucked,
        CareAct::Nap => !house.evening && !house.asleep && house.naps(),
        CareAct::Stroke => house.stroke,
        CareAct::Sweep => house.poop > 0,
        // Ăn thì qua `Feed`, mời vào nhà thì qua `Invite`.
        CareAct::Eat | CareAct::Spit | CareAct::Home => return Err(Refused::Missing),
    };
    if ok { Ok((String::new(), 0)) } else { Err(Refused::NotNow) }
}

fn spend_energy(scene: &Scene, cost: i64) -> Result<(), Refused> {
    if scene.energy >= cost { Ok(()) } else { Err(Refused::NoEnergy) }
}
