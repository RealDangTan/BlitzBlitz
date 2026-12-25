//! Đảo nhỏ, theo bảng ví dụ ở mục 10 của docs/game-nuoi-thu.md.

use super::*;
use crate::isle::{self, CURIOS, GOODS, ISLE, MEADOW, Scene};

impl App {
    fn play(&mut self, play: Play) -> Reply {
        self.go(Action::Isle(play)).1
    }

    fn no(&mut self, play: Play) -> Refused {
        self.try_go(Action::Isle(play)).expect_err("việc này phải bị từ chối")
    }

    fn isle(&self) -> Scene {
        isle::scene(self.data(), &self.clock).expect("đảo đã mở")
    }

    fn money(&self) -> (i64, i64) {
        let s = self.isle();
        (s.energy, s.coins)
    }

    fn done(&mut self, effort: Effort) -> Id {
        let id = self.add(Draft { effort: Some(effort), ..named("Việc") });
        self.go(Action::Done { id: id.clone(), on: None });
        id
    }

    /// Cho một con ăn tới lớn.
    fn raise(&mut self, pet: &str) {
        for _ in 0..MEALS_TO_GROW {
            self.play(Play::Feed { pet: pet.into() });
        }
    }

    /// Ghi thẳng một chuyến đã xong, để dựng sẵn tình huống.
    fn past(&mut self, id: &str, len: TripLen, curio: Option<&str>) {
        let created = Some(self.clock.now);
        let curio = curio.map(Into::into);
        let trip = Trip { id: id.into(), created, land: MEADOW.into(), len, cost: trip_rule(len).energy, curio, opened: created, ..Trip::default() };
        self.go(Action::Save(vec![trip.into()]));
    }

    fn depart(&self, id: &str, len: TripLen, crew: &[Id]) -> Trip {
        isle::depart(self.data(), &self.isle(), id.into(), len, crew.to_vec(), self.clock.now)
    }
}

fn turtle() -> Id {
    isle::egg_id("rua-reu")
}

fn hare() -> Id {
    isle::egg_id("tho-la")
}

/// Đảo vừa mở, chọn Rùa Rêu.
fn opened() -> App {
    let mut a = app();
    a.play(Play::Start { sp: "rua-reu".into() });
    a
}

/// Đảo có một con Rùa Rêu đã lớn, và nhiều năng lượng.
fn grown() -> App {
    let mut a = opened();
    a.raise(&turtle());
    for _ in 0..4 {
        a.done(Effort::FullDay);
    }
    a
}

#[test]
fn the_first_egg_hatches_at_once_and_the_other_waits() {
    let mut a = app();
    assert!(isle::scene(a.data(), &a.clock).is_none());
    a.play(Play::Start { sp: "tho-la".into() });
    let s = a.isle();
    assert_eq!((s.energy, s.coins, s.plots, s.sent), (20, 40, 2, false));
    assert_eq!(s.pets.iter().map(|m| m.pet.sp.as_str()).collect::<Vec<_>>(), ["tho-la"]);
    assert_eq!(s.eggs.iter().map(|p| p.sp.as_str()).collect::<Vec<_>>(), ["rua-reu"]);
    // Bấm hai lần liền thì lần sau không làm gì, và không có loài nào khác để chọn.
    assert!(a.go(Action::Isle(Play::Start { sp: "rua-reu".into() })).0.changes.is_empty());
    assert_eq!(a.no(Play::Start { sp: "cu-den".into() }), Refused::Missing);
}

#[test]
fn the_second_egg_takes_twelve_hours_and_eight_energy() {
    let mut a = opened();
    a.play(Play::Nest { pet: hare() });
    let s = a.isle();
    assert_eq!((s.energy, s.eggs.len(), s.pets.len()), (12, 0, 1));
    assert_eq!(s.nest.unwrap().hatches, Some(isle::due(a.clock.now, 12 * 60)));
    assert_eq!(a.no(Play::Nest { pet: hare() }), Refused::IsleMoved);
    a.clock.now += 12 * HOUR_MS;
    let s = a.isle();
    assert_eq!((s.nest, s.pets.len()), (None, 2));
}

/// Đồng hồ của giao diện chỉ nhảy khi sang phút mới, nên lúc bấm nó đang chậm tới gần một phút.
#[test]
fn a_screen_whose_clock_lags_sees_the_egg_hatch_and_round_times() {
    let mut a = app();
    let mut screen = a.clock;
    a.clock.now += 40_000;
    a.play(Play::Start { sp: "rua-reu".into() });
    let s = isle::scene(a.data(), &screen).unwrap();
    assert_eq!((s.pets.len(), s.nest), (1, None));
    a.raise(&turtle());
    a.play(Play::Nest { pet: hare() });
    a.play(Play::Send { len: TripLen::Short, crew: vec![turtle()] });
    let s = isle::scene(a.data(), &screen).unwrap();
    assert_eq!(s.nest.unwrap().hatches, Some(screen.now + 12 * HOUR_MS));
    assert_eq!(s.trip.unwrap().back, screen.now + HOUR_MS / 2);
    // Giao diện báo đội đã về thì bấm mở túi phải được.
    screen.now += HOUR_MS / 2;
    a.clock.now += HOUR_MS / 2;
    let s = isle::scene(a.data(), &screen).unwrap();
    assert!(s.back);
    a.play(Play::Open { trip: s.trip.unwrap().id });
}

#[test]
fn energy_comes_from_work_done_after_the_isle_was_opened() {
    let mut a = app();
    a.done(Effort::FullDay);
    a.play(Play::Start { sp: "rua-reu".into() });
    assert_eq!(a.money().0, 20);
    // Cộng lại là 220 XP.
    a.done(Effort::HalfDay);
    a.done(Effort::Hour);
    a.done(Effort::Quarter);
    a.done(Effort::Quarter);
    assert_eq!(a.money().0, 42);
}

#[test]
fn unticking_never_shows_less_than_nothing_and_the_debt_is_paid_first() {
    let mut a = opened();
    a.raise(&turtle());
    let hour = a.done(Effort::Hour);
    a.play(Play::Nest { pet: hare() });
    a.play(Play::Send { len: TripLen::Medium, crew: vec![turtle()] });
    // 20 + 4 - 8 - 8 - 5.
    assert_eq!(a.money().0, 3);
    a.go(Action::Undone { id: hour });
    assert_eq!(a.money().0, 0);
    a.done(Effort::Hour);
    assert_eq!(a.money().0, 3);
}

#[test]
fn a_baby_grows_after_eight_meals_and_then_stops_eating() {
    let mut a = opened();
    let crew = vec![turtle()];
    for n in 0..8 {
        assert!(!a.isle().has_adult(), "{n}");
        assert_eq!(a.no(Play::Send { len: TripLen::Short, crew: crew.clone() }), Refused::IsleMoved);
        a.play(Play::Feed { pet: turtle() });
    }
    assert!(a.isle().has_adult());
    assert_eq!(a.no(Play::Feed { pet: turtle() }), Refused::IsleMoved);
    assert_eq!(a.money().0, 12);
}

#[test]
fn a_team_is_one_to_three_different_grown_pets() {
    let mut a = grown();
    let send = |crew: Vec<Id>| Play::Send { len: TripLen::Short, crew };
    assert_eq!(a.no(send(vec![])), Refused::IsleMoved);
    assert_eq!(a.no(send(vec![turtle(), turtle()])), Refused::IsleMoved);
    assert_eq!(a.no(send(vec![turtle(), hare()])), Refused::IsleMoved);
    a.play(send(vec![turtle()]));
    // Chỉ có một đội.
    assert_eq!(a.no(send(vec![turtle()])), Refused::IsleMoved);
}

#[test]
fn each_pet_that_knows_the_land_brings_ten_percent_more() {
    let mut a = grown();
    let more: Vec<Record> = ["b", "c"]
        .into_iter()
        .map(|id| Pet { id: id.into(), sp: "tho-la".into(), hatches: Some(a.clock.now), ..Pet::default() }.into())
        .collect();
    a.go(Action::Save(more));
    let (s, all) = (a.isle(), [turtle(), "b".into(), "c".into()]);
    // 26 × 1,3 = 33,8.
    assert_eq!(s.pay(TripLen::Long, &all), 34);
    assert_eq!((s.pay(TripLen::Short, &all[..1]), s.pay(TripLen::Medium, &all[..2])), (6, 18));
}

#[test]
fn a_bag_waits_at_the_gate_for_as_long_as_it_takes() {
    let mut a = grown();
    let trip = a.play(Play::Send { len: TripLen::Long, crew: vec![turtle()] }).made[0].clone();
    let before = a.money();
    assert_eq!(a.no(Play::Open { trip: trip.clone() }), Refused::IsleMoved);
    a.clock.now += 92 * DAY_MS;
    let s = a.isle();
    assert!(s.back && s.sent && s.trip.is_some());
    assert_eq!(a.money(), before);
    let inside = s.trip.unwrap();
    a.play(Play::Open { trip: trip.clone() });
    let s = a.isle();
    assert_eq!((s.energy, s.coins), (before.0, before.1 + inside.coins + inside.extra));
    assert_eq!(s.curios.into_iter().collect::<Vec<_>>(), inside.curio.into_iter().collect::<Vec<_>>());
    assert!(s.trip.is_none());
    // Mở hai lần thì vẫn chỉ được một túi.
    let after = a.money();
    a.play(Play::Open { trip });
    assert_eq!(a.money(), after);
}

#[test]
fn thirty_two_energy_without_a_curio_makes_the_next_one_certain() {
    let crew = [turtle()];
    let lucky = |a: &App| (0..200).filter(|n| a.depart(&n.to_string(), TripLen::Short, &crew).curio.is_some()).count();
    // Bốn chuyến Đi xa là 32.
    let mut a = grown();
    for n in 0..4 {
        a.past(&format!("t{n}"), TripLen::Long, None);
    }
    assert_eq!(lucky(&a), 200);
    // Bốn chuyến Dạo mới là 8, nên vẫn chừng một phần mười.
    let mut a = grown();
    for n in 0..4 {
        a.past(&format!("t{n}"), TripLen::Short, None);
    }
    assert!((5..45).contains(&lucky(&a)), "{}", lucky(&a));
    // Gặp một lần thì tính lại từ đầu.
    let mut a = grown();
    for (n, curio) in [None, None, None, None, Some("co-bon-la")].into_iter().enumerate() {
        a.past(&format!("t{n}"), TripLen::Long, curio);
    }
    assert!((5..45).contains(&lucky(&a)), "{}", lucky(&a));
}

#[test]
fn a_curio_is_always_new_and_a_full_land_gives_coins_instead() {
    let mut a = grown();
    let crew = [turtle()];
    for c in &CURIOS[..5] {
        a.past(c.code, TripLen::Long, Some(c.code));
    }
    let found: BTreeSet<_> = (0..200).filter_map(|n| a.depart(&n.to_string(), TripLen::Long, &crew).curio).collect();
    assert_eq!(found.into_iter().collect::<Vec<_>>(), [CURIOS[5].code]);
    a.past("cuối", TripLen::Long, Some(CURIOS[5].code));
    let trips: Vec<Trip> = (0..200).map(|n| a.depart(&n.to_string(), TripLen::Long, &crew)).collect();
    assert!(trips.iter().all(|t| t.curio.is_none() && [0, 8].contains(&t.extra)));
    assert!((60..140).contains(&trips.iter().filter(|t| t.extra == 8).count()));
}

#[test]
fn what_is_in_the_bag_does_not_depend_on_who_looks() {
    let a = grown();
    let go = || a.depart("một chuyến", TripLen::Long, &[turtle()]);
    assert_eq!(go(), go());
}

#[test]
fn giving_a_thing_back_returns_exactly_what_was_paid() {
    let mut a = opened();
    a.play(Play::Buy { item: "bui-co".into() });
    assert_eq!(a.money().1, 0);
    assert_eq!(a.no(Play::Buy { item: "bui-co".into() }), Refused::NoCoins);
    let bush = a.isle().decor[0].clone();
    assert_eq!((bush.item.as_str(), bush.paid, bush.at), ("bui-co", 40, None));
    a.play(Play::GiveBack { decor: bush.id.clone() });
    a.play(Play::GiveBack { decor: bush.id.clone() });
    assert_eq!((a.money().1, a.isle().decor.len()), (40, 0));
    // Vẫn nhớ là đã từng mua.
    assert!(a.data().decors.contains_key(&bush.id));
}

#[test]
fn a_level_gained_on_the_isle_comes_with_a_box_of_coins() {
    let mut a = app();
    // 200 XP là Level 2, có trước khi mở đảo nên không có hộp.
    a.done(Effort::HalfDay);
    a.done(Effort::Hour);
    a.play(Play::Start { sp: "rua-reu".into() });
    assert_eq!((progress::level(a.data()).level, a.money().1), (2, 40));
    // Thành 680 XP, qua mốc 600 của Level 3.
    a.done(Effort::FullDay);
    a.done(Effort::HalfDay);
    assert_eq!((progress::level(a.data()).level, a.money().1), (3, 120));
    assert_eq!((level_box(2), level_box(10)), (70, 150));
}

#[test]
fn land_is_bought_one_plot_at_a_time() {
    let mut a = opened();
    assert_eq!((a.isle().next_plot(), a.no(Play::Plot)), (Some(200), Refused::NoCoins));
    let rich = Trip { id: "giàu".into(), coins: 500, opened: Some(1), ..Trip::default() };
    a.go(Action::Save(vec![rich.into()]));
    a.play(Play::Plot);
    assert_eq!((a.isle().plots, a.isle().next_plot(), a.money().1), (3, Some(300), 340));
    a.play(Play::Plot);
    assert_eq!((a.isle().plots, a.isle().next_plot(), a.money().1), (4, None, 40));
    assert_eq!(a.no(Play::Plot), Refused::IsleMoved);
}

#[test]
fn a_refused_play_writes_nothing() {
    let mut a = opened();
    let before = a.data().clone();
    a.no(Play::Buy { item: "cay-tao".into() });
    a.no(Play::Buy { item: "không có".into() });
    a.no(Play::Feed { pet: hare() });
    a.no(Play::Send { len: TripLen::Long, crew: vec![turtle()] });
    assert_eq!(*a.data(), before);
    // Chưa mở đảo thì chưa làm được gì.
    let mut b = app();
    assert_eq!(b.no(Play::Feed { pet: turtle() }), Refused::Missing);
}

#[test]
fn the_isle_is_calm_when_nothing_waits_for_the_player() {
    let mut a = opened();
    // Con vừa nở chưa có tên.
    assert!(!a.isle().calm());
    a.go(Action::Save(vec![Pet { name: "Mận".into(), ..a.data().pets[&turtle()].clone() }.into()]));
    a.raise(&turtle());
    a.play(Play::Nest { pet: hare() });
    // Còn 4 năng lượng, đủ một chuyến Dạo.
    assert!(!a.isle().calm());
    a.play(Play::Send { len: TripLen::Short, crew: vec![turtle()] });
    assert!(a.isle().calm());
    a.clock.now += HOUR_MS;
    assert!(!a.isle().calm());
}

#[test]
fn two_devices_playing_offline_keep_both_and_agree() {
    let mut a = app();
    let mut b = app();
    b.ledger = Ledger::new("máy-hai");
    b.seed = 900;
    let first = a.go(Action::Isle(Play::Start { sp: "rua-reu".into() })).0;
    b.ledger.merge(b.clock.now, first.changes);
    // Cùng cho ăn một bữa, và mỗi máy mua một bụi cỏ với cùng số xu.
    let mut from_a = a.go(Action::Isle(Play::Feed { pet: turtle() })).0.changes;
    let mut from_b = b.go(Action::Isle(Play::Feed { pet: turtle() })).0.changes;
    from_a.extend(a.go(Action::Isle(Play::Buy { item: "bui-co".into() })).0.changes);
    from_b.extend(b.go(Action::Isle(Play::Buy { item: "bui-co".into() })).0.changes);
    a.ledger.merge(a.clock.now, from_b);
    b.ledger.merge(b.clock.now, from_a);
    b.clock = a.clock;
    assert_eq!(a.isle(), b.isle());
    let s = a.isle();
    assert_eq!((s.pets[0].meals, s.energy, s.decor.len(), s.coins), (1, 19, 2, 0));
}

#[test]
fn every_code_is_unique_and_prices_only_go_up() {
    assert!(GOODS.windows(2).all(|w| w[0].price < w[1].price));
    let codes: BTreeSet<_> = GOODS.iter().map(|g| g.code).chain(CURIOS.iter().map(|c| c.code)).collect();
    assert_eq!(codes.len(), GOODS.len() + CURIOS.len());
    assert!(isle::FIRST_EGGS.iter().all(|sp| isle::species(sp).is_some()));
    assert!(isle::good(ISLE).is_none());
}
