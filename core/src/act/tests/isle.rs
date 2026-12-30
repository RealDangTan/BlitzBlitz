//! Đảo nhỏ, theo bảng ví dụ ở mục 10 của docs/game-nuoi-thu.md.

use super::*;
use crate::coins::{self, Purse};
use crate::isle::{self, CURIOS, GOODS, ISLE, MEADOW, Scene};
use crate::rewards::{self, Gift};
use crate::shop::{self, Ware};
use crate::wire::{Local, WidgetKind};

impl App {
    pub(super) fn play(&mut self, play: Play) -> Reply {
        self.go(Action::Isle(play)).1
    }

    pub(super) fn no(&mut self, play: Play) -> Refused {
        self.try_go(Action::Isle(play)).expect_err("việc này phải bị từ chối")
    }

    pub(super) fn isle(&self) -> Scene {
        isle::scene(self.data(), &self.clock).expect("đảo đã mở")
    }

    pub(super) fn money(&self) -> (i64, i64) {
        let s = self.isle();
        (s.energy, s.coins)
    }

    pub(super) fn done(&mut self, effort: Effort) -> Id {
        let id = self.add(Draft { effort: Some(effort), ..named("Việc") });
        self.go(Action::Done { id: id.clone(), on: None });
        id
    }

    /// Ghi thẳng tám món ngon, vì cho ăn thật thì mất bốn ngày.
    pub(super) fn raise(&mut self, pet: &str) {
        let created = Some(self.clock.now);
        let meal = |n| Meal { id: isle::meal_id(pet, n), created, pet: pet.into(), ..Meal::default() }.into();
        self.go(Action::Save((0..MEALS_TO_GROW).map(meal).collect()));
    }

    /// Ghi thẳng một chuyến đã xong, để dựng sẵn tình huống.
    fn past(&mut self, id: &str, len: TripLen, curio: Option<&str>) {
        let created = Some(self.clock.now);
        let curio = curio.map(Into::into);
        let rule = trip_rule(len);
        let trip = Trip { id: id.into(), created, land: MEADOW.into(), len, cost: rule.energy, coins: rule.coins, curio, opened: created, ..Trip::default() };
        self.go(Action::Save(vec![trip.into()]));
    }

    fn depart(&self, id: &str, len: TripLen, crew: &[Id]) -> Trip {
        isle::depart(self.data(), &self.isle(), id.into(), len, crew.to_vec(), self.clock.now)
    }
}

pub(super) fn turtle() -> Id {
    isle::egg_id("rua-reu")
}

pub(super) fn hare() -> Id {
    isle::egg_id("tho-la")
}

/// Đảo vừa mở, chọn Rùa Rêu.
pub(super) fn opened() -> App {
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
fn work_brings_coins_even_before_the_isle_is_opened() {
    let mut a = app();
    let left = |a: &App| coins::purse(a.data()).left();
    assert_eq!(left(&a), START_COINS);
    // 200 XP là Level 2: 40 xu có sẵn, 20 nhờ XP, 5 của ngày, 70 trong hộp.
    a.done(Effort::HalfDay);
    a.done(Effort::Hour);
    assert_eq!((progress::level(a.data()).level, left(&a)), (2, 135));
    // Mở đảo không làm ví thay đổi.
    a.play(Play::Start { sp: "rua-reu".into() });
    assert_eq!(a.money().1, 135);
    // Hôm sau thành 680 XP, qua mốc 600 của Level 3.
    a.on(26);
    a.done(Effort::FullDay);
    a.done(Effort::HalfDay);
    assert_eq!(coins::purse(a.data()), Purse { work: 68, days: 10, levels: 150, trips: 0, spent: 0 });
    assert_eq!((level_box(2), level_box(10), left(&a)), (70, 150, 268));
}

#[test]
fn finishing_a_task_tells_the_coins_it_brought() {
    let mut a = app();
    let coins = |a: &mut App, effort| {
        let id = a.add(Draft { effort: Some(effort), ..named("Việc") });
        a.go(Action::Done { id, on: None }).1.coins
    };
    // Việc đầu tiên của một ngày có thêm 5 xu.
    assert_eq!([Effort::Hour, Effort::Hour, Effort::Quarter].map(|e| coins(&mut a, e)), [9, 4, 1]);
    a.on(26);
    assert_eq!(coins(&mut a, Effort::Quarter), 6);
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
    a.no(Play::Feed { pet: hare(), food: "banh-mat".into() });
    a.no(Play::Send { len: TripLen::Long, crew: vec![turtle()] });
    assert_eq!(*a.data(), before);
    // Chưa mở đảo thì chưa làm được gì.
    let mut b = app();
    assert_eq!(b.no(Play::Feed { pet: turtle(), food: "banh-mat".into() }), Refused::Missing);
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
    let treat = a.good_treat();
    let mut from_a = a.go(Action::Isle(Play::Feed { pet: turtle(), food: treat.into() })).0.changes;
    let mut from_b = b.go(Action::Isle(Play::Feed { pet: turtle(), food: treat.into() })).0.changes;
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

// ---- Shop

impl App {
    fn ware(&self, code: &str) -> Ware {
        shop::ware(self.data(), &self.clock, code).unwrap()
    }

    fn stall(&self) -> Vec<&'static str> {
        shop::stall(self.data(), &self.clock)
    }

    fn buy(&mut self, code: &str) {
        self.play(Play::Buy { item: code.into() });
    }

    /// Thêm xu bằng những chuyến đã xong.
    fn rich(&mut self) {
        (0..40).for_each(|i| self.past(&format!("giàu {i}"), TripLen::Long, None));
    }
}

#[test]
fn the_stall_changes_at_four_and_only_sells_what_was_never_bought() {
    let mut a = opened();
    a.rich();
    let first = a.stall();
    assert_eq!(first.len(), STALL_SIZE);
    let w = a.ware(first[0]);
    assert_eq!((w.sale, w.price), (true, w.good.price * 75 / 100));
    // Mua xong thì chỗ đó trống tới hôm sau, và món đó về giá thường.
    let coins = a.money().1;
    a.buy(first[0]);
    assert_eq!(a.money().1, coins - w.price);
    assert_eq!(a.stall(), first[1..]);
    assert!(!a.ware(first[0]).sale && a.ware(first[0]).have == 1);
    // Ba giờ sáng vẫn là sạp hôm qua, và trả lại rồi thì món đó cũng không lên sạp nữa.
    a.clock.now = a.clock.at(d(26), 3 * 60);
    assert_eq!(a.stall(), first[1..]);
    let decor = shop::to_return(a.data(), first[0]).unwrap().clone();
    assert_eq!(decor.paid, w.price);
    a.play(Play::GiveBack { decor: decor.id });
    assert_eq!(a.money().1, coins);
    for day in 26..=31 {
        a.on(day);
        assert_eq!(a.stall().len(), STALL_SIZE);
        assert!(!a.stall().contains(&first[0]));
    }
}

#[test]
fn a_kept_good_waits_at_the_stall_until_it_is_bought() {
    let mut a = opened();
    a.rich();
    let code = a.stall()[1];
    let other = GOODS.iter().map(|g| g.code).find(|c| !a.stall().contains(c)).unwrap();
    assert_eq!(a.no(Play::Keep { item: Some(other.into()) }), Refused::Missing);
    a.play(Play::Keep { item: Some(code.into()) });
    for day in 25..=31 {
        a.on(day);
        assert!(a.ware(code).kept && a.stall().len() == STALL_SIZE, "ngày {day}");
    }
    a.buy(code);
    assert!(!a.ware(code).kept && !a.stall().contains(&code));
    let next = a.stall()[0];
    a.play(Play::Keep { item: Some(next.into()) });
    a.play(Play::Keep { item: None });
    assert!(!a.ware(next).kept);
}

#[test]
fn a_widget_is_bought_once_and_never_lands_on_the_isle() {
    let mut a = opened();
    a.rich();
    let local = Local::default();
    let has = |a: &App, kind| shop::has_widget(a.data(), &local, kind);
    assert!(has(&a, WidgetKind::Note) && !has(&a, WidgetKind::Dice));
    let coins = a.money().1;
    a.buy("widget-dice");
    a.buy("widget-dice");
    assert_eq!(a.money().1, coins - 200);
    assert!(has(&a, WidgetKind::Dice) && a.ware("widget-dice").is_mine() && a.isle().decor.is_empty());
    let id = shop::to_return(a.data(), "widget-dice").unwrap().id.clone();
    a.play(Play::GiveBack { decor: id });
    assert!(!has(&a, WidgetKind::Dice) && a.money().1 == coins);
    a.buy("widget-dice");
    assert!(has(&a, WidgetKind::Dice));
    // Đang bật từ trước khi có Shop thì vẫn là của người dùng.
    let given = Local { given: vec![WidgetKind::Photo], ..Local::default() };
    assert!(shop::has_widget(a.data(), &given, WidgetKind::Photo) && !has(&a, WidgetKind::Photo));
}

#[test]
fn a_widget_that_became_free_pays_its_coins_back_once() {
    let mut a = opened();
    a.rich();
    let coins = a.money().1;
    let has_week = |a: &App| shop::has_widget(a.data(), &Local::default(), WidgetKind::Week);
    assert!(has_week(&a));
    assert_eq!(a.no(Play::Buy { item: "widget-week".into() }), Refused::Missing);
    // Bản ghi từ lúc hai widget này còn bán: một cái đang giữ, một cái đã trả lại.
    let old = |code: &str, paid, returned| Decor { id: shop::single_id(code), created: Some(1), item: code.into(), paid, returned, ..Decor::default() };
    a.go(Action::Save(vec![old("widget-week", 180, None).into(), old("widget-now", 40, Some(2)).into()]));
    assert_eq!(a.money().1, coins);
    // Máy còn bản cũ bấm trả lại món đó thì xu cũng không về thêm lần nữa, và widget vẫn dùng được.
    a.play(Play::GiveBack { decor: shop::single_id("widget-week") });
    assert_eq!(a.money().1, coins);
    assert!(has_week(&a) && a.isle().decor.is_empty());
}

#[test]
fn the_shop_is_open_before_the_isle_is() {
    let mut a = app();
    assert_eq!(a.no(Play::Buy { item: "widget-dice".into() }), Refused::NoCoins);
    a.buy("widget-break");
    assert!(shop::has_widget(a.data(), &Local::default(), WidgetKind::Break));
    assert_eq!(coins::purse(a.data()).left(), 0);
    // Giữ một món lại ở Sạp thì phải có đảo.
    let first = a.stall()[0];
    assert_eq!(a.no(Play::Keep { item: Some(first.into()) }), Refused::Missing);
    assert_eq!((a.stall().len(), shop::wares(a.data(), &a.clock, &[]).len()), (STALL_SIZE, GOODS.len() + shop::WIDGETS.len() + shop::DRESS.len()));
}

#[test]
fn a_dress_good_is_bought_once_and_leaves_every_place_when_returned() {
    let mut a = opened();
    a.rich();
    let wall = Gift::Wall { code: "zet", name: "Zét khắp nơi" };
    let shut = |a: &App, thing| shop::locks(a.data())(thing);
    assert!(matches!(shut(&a, wall), Some(shop::Lock::Shop(g)) if g.price == 300));
    assert!(matches!(shut(&a, Gift::Look(CountLook::Candy)), Some(shop::Lock::Level(3))));
    assert_eq!(shut(&a, Gift::Look(CountLook::Plain)), None);
    let coins = a.money().1;
    let codes = ["wall-zet", "cover-ca-phe", "look-melon", "wear-non-la"];
    let paid: i64 = codes.iter().map(|c| a.ware(c).price).sum();
    for code in codes {
        a.buy(code);
        a.buy(code);
    }
    assert_eq!(a.money().1, coins - paid);
    assert!(a.isle().decor.is_empty() && codes.iter().all(|c| a.ware(c).is_mine()));
    assert_eq!(shut(&a, wall), None);
    // Đem ra dùng hết, rồi trả lại hết.
    let day = a.add(named("Sinh nhật"));
    let count = Some(Count { look: CountLook::Melon, ..Count::default() });
    a.go(Action::Save(vec![
        Prefs { wall: "zet".into(), ..a.data().prefs() }.into(),
        Front { cover: Cover { art: "ca-phe".into(), y: 20.0, ..Cover::default() }, ..a.data().front() }.into(),
        Task { count, ..a.data().tasks[&day].clone() }.into(),
    ]));
    a.play(Play::Wear { pet: turtle(), item: "non-la".into() });
    for code in codes {
        let id = shop::to_return(a.data(), code).unwrap().id.clone();
        a.play(Play::GiveBack { decor: id });
    }
    assert_eq!(a.money().1, coins);
    let front = a.data().front();
    assert_eq!((a.data().prefs().wall.as_str(), front.cover.art.as_str(), front.cover.y), ("", "nang", 20.0));
    assert_eq!(a.data().tasks[&day].count.as_ref().map(|c| c.look), Some(CountLook::Plain));
    assert!(a.data().pets[&turtle()].wear.is_empty());
    assert_eq!(a.no(Play::Wear { pet: turtle(), item: "non-la".into() }), Refused::Missing);
}

#[test]
fn a_bought_egg_can_go_back_until_it_is_in_the_nest() {
    let mut a = opened();
    // Chỉ thêm xu, vì những chuyến đi thật thì tiêu hết năng lượng để ấp.
    let rich = Trip { id: "giàu".into(), coins: 900, opened: Some(1), ..Trip::default() };
    a.go(Action::Save(vec![rich.into()]));
    let coins = a.money().1;
    let back = |a: &App| Play::GiveBack { decor: shop::to_return(a.data(), "egg-ech-mua").unwrap().id.clone() };
    let egg = |a: &App| a.isle().eggs.into_iter().find(|p| p.sp == "ech-mua").map(|p| p.id);
    assert_eq!(egg(&a), None);
    a.buy("egg-ech-mua");
    assert!(egg(&a).is_some() && a.data().pets.len() == 2);
    a.play(back(&a));
    assert_eq!((egg(&a), a.money().1), (None, coins));
    a.buy("egg-ech-mua");
    a.play(Play::Nest { pet: egg(&a).unwrap() });
    assert!(a.ware("egg-ech-mua").nested && egg(&a).is_none());
    assert_eq!(a.no(back(&a)), Refused::IsleMoved);
}

// ---- Quà lên Level, xem `rewards.rs`

impl App {
    fn climb(&mut self, level: i64) {
        while progress::level(self.data()).level < level {
            self.done(Effort::FullDay);
        }
    }
}

#[test]
fn a_level_egg_waits_without_a_record_until_it_goes_in_the_nest() {
    let mut a = opened();
    a.climb(4);
    assert_eq!(a.isle().eggs.len(), 1);
    a.climb(5);
    let eggs = a.isle().eggs;
    assert_eq!(eggs.iter().map(|p| p.sp.as_str()).collect::<Vec<_>>(), ["tho-la", "cu-den"]);
    assert_eq!(a.data().pets.len(), 2);
    a.play(Play::Nest { pet: eggs[1].id.clone() });
    let s = a.isle();
    assert_eq!((s.eggs.len(), s.nest.map(|p| p.sp)), (1, Some("cu-den".to_owned())));
    let nested = &a.data().pets[&eggs[1].id];
    assert!(nested.created.is_some() && nested.cost == NEST_ENERGY);
}

#[test]
fn buying_a_widget_before_its_level_costs_nothing_in_the_end() {
    let mut a = opened();
    a.rich();
    let start = a.money().1;
    a.buy("widget-jar");
    assert_eq!(a.money().1, start - 100);
    let photo = a.ware("widget-photo");
    assert_eq!((photo.gift, photo.gifted, photo.is_mine()), (Some(15), false, false));
    a.climb(10);
    let purse = coins::purse(a.data());
    assert_eq!((purse.spent, purse.levels), (0, (2..=10).map(level_box).sum()));
    let full = a.money().1;
    // Trả hay mua lại món được tặng đều không làm xu đổi, và món đó vẫn là của mình.
    let id = shop::to_return(a.data(), "widget-jar").unwrap().id.clone();
    a.play(Play::GiveBack { decor: id });
    a.buy("widget-jar");
    assert_eq!(a.money().1, full);
    let has = |kind| shop::has_widget(a.data(), &Local::default(), kind);
    assert!(a.ware("widget-jar").is_mine() && has(WidgetKind::Jar) && !has(WidgetKind::Photo));
}

#[test]
fn a_wear_from_the_ladder_opens_with_its_level() {
    let mut a = opened();
    let put = || Play::Wear { pet: turtle(), item: "mu-ech".into() };
    assert_eq!(a.no(put()), Refused::Missing);
    a.climb(4);
    a.play(put());
    assert_eq!(a.data().pets[&turtle()].wear, ["mu-ech"]);
    let book = isle::book(a.data(), &a.clock);
    let far = |code: &str| book.wears.iter().find(|w| w.0.code == code).map(|w| (w.1, w.2)).unwrap();
    assert_eq!((far("mu-ech"), far("kinh-tim")), ((4, 4), (4, 6)));
}

#[test]
fn reaching_a_level_names_its_gifts_and_its_coins() {
    let mut a = app();
    let id = a.add(Draft { effort: Some(Effort::FullDay), ..named("Việc") });
    let first = a.go(Action::Done { id, on: None }).1;
    assert_eq!((first.level_up, first.gifts.as_slice()), (Some(2), ["Ảnh bìa Cầu vồng".to_owned(), "70 xu".into()].as_slice()));
    assert!(first.news().starts_with(". Lên Level 2, nhận Ảnh bìa Cầu vồng, 70 xu. Thành tích mới: "), "{}", first.news());
    let said = first.reward();
    assert!(said.starts_with(". +320 XP, ") && said.contains(". +37 xu. Lên Level 2"), "{said}");
}

#[test]
fn every_rung_of_the_path_has_a_box_of_coins() {
    let mut a = app();
    a.climb(4);
    let path = rewards::path(a.data());
    assert_eq!((path[0].level, path.last().map(|r| r.level)), (2, Some(rewards::LAST)));
    assert_eq!(path.iter().filter(|r| r.done).count(), 3);
    assert!(path.iter().all(|r| r.done == (r.left == 0) && r.gifts.last() == Some(&Gift::Coins(level_box(r.level)))));
}
