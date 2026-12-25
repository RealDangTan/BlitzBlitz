//! Chơi trên Đảo nhỏ. Cách tính nằm ở `isle.rs`, ở đây chỉ xem có làm được không rồi ghi lại.

use super::*;
use crate::isle::{self, Member, Scene};
use crate::shop;

/// Một việc làm trên đảo. Đặt tên cho thú và dời món đồ không có luật gì, nên dùng [`Action::Save`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Play {
    /// Mở đảo lần đầu và chọn một trong hai quả trứng. Quả đó nở ngay, quả kia ở lại đợi.
    Start { sp: String },
    /// Đặt một quả trứng vào ổ.
    Nest { pet: Id },
    Feed { pet: Id },
    /// Cử một đội tới Đồng Lá Non.
    Send { len: TripLen, crew: Vec<Id> },
    /// Mở túi của đội đã về.
    Open { trip: Id },
    /// Mua một món trong Shop theo giá hôm nay, xem [`shop::wares`].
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
                let egg = Pet { hatches: Some(isle::due(now, NEST_MINUTES)), cost: NEST_ENERGY, ..egg.clone() };
                spend_energy(&scene, NEST_ENERGY)?;
                self.put(egg);
                Ok(())
            }
            Play::Feed { pet } => {
                let scene = self.isle()?;
                let m = scene.member(&pet).filter(|m| !m.adult()).ok_or(Refused::IsleMoved)?;
                spend_energy(&scene, 1)?;
                self.put(Meal { id: isle::meal_id(&pet, m.meals), created: Some(now), pet });
                Ok(())
            }
            Play::Send { len, crew } => {
                let scene = self.isle()?;
                let ready = |id: &Id| scene.member(id).is_some_and(Member::adult);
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
                    self.put(Trip { opened: Some(now), ..t });
                }
                Ok(())
            }
            Play::Buy { item } => {
                let ware = shop::ware(self.data(), &self.ctx.clock, &item).ok_or(Refused::Missing)?;
                // Bấm hai lần liền thì widget vẫn chỉ mua một lần.
                if ware.is_mine() {
                    return Ok(());
                }
                spend_coins(&self.isle()?, ware.price)?;
                let id = if ware.widget.is_some() { shop::widget_id(&item) } else { self.made() };
                self.put(Decor { id, created: Some(now), item, paid: ware.price, ..Decor::default() });
                Ok(())
            }
            Play::GiveBack { decor } => {
                let d = self.data().decors.get(&decor).cloned().ok_or(Refused::Missing)?;
                if d.returned.is_none() {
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
                spend_coins(&scene, paid)?;
                self.put(Plot { id: isle::plot_id(scene.plots), created: Some(now), paid });
                Ok(())
            }
        }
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
        Ok(())
    }
}

fn spend_energy(scene: &Scene, cost: i64) -> Result<(), Refused> {
    if scene.energy >= cost { Ok(()) } else { Err(Refused::NoEnergy) }
}

fn spend_coins(scene: &Scene, cost: i64) -> Result<(), Refused> {
    if scene.coins >= cost { Ok(()) } else { Err(Refused::NoCoins) }
}
