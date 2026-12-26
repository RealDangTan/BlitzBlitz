//! Nhà của thú, theo bảng ví dụ ở mục 10 của docs/game-nuoi-thu.md.

use super::isle::{hare, opened, turtle};
use super::*;
use crate::isle::{self, CLEAN, Course, FOODS, FULL, FUN, House, MOMENTS, REST, Taste, notch};

impl App {
    fn house(&self) -> House {
        self.isle().house.expect("đã có con ở nhà")
    }

    /// Một món thuộc ngăn này mà con ở nhà chịu ăn ngay lúc này.
    fn dish(&self, course: Course) -> &'static str {
        let (h, energy) = (self.house(), self.isle().energy);
        FOODS.iter().find(|f| f.course == course && h.taste(f, energy).eats()).expect("phải có món ăn được").code
    }

    pub(super) fn good_treat(&self) -> &'static str {
        self.dish(Course::Treat)
    }

    fn eat(&mut self, course: Course) {
        let (pet, food) = (self.house().pet, self.dish(course).to_owned());
        self.play(Play::Feed { pet, food });
    }

    fn care(&mut self, act: CareAct) {
        let n = if act == CareAct::Wash { 100 } else { 3 };
        self.play(Play::Care { act, item: if act == CareAct::Play { "nem-bong".into() } else { String::new() }, n });
    }

    fn hour(&mut self, day: u32, hour: u16) {
        self.clock.now = self.clock.at(d(day), hour * 60);
    }

    /// Ghi một việc chăm đúng lúc này, không qua luật nào.
    fn note(&mut self, act: CareAct, item: &str) {
        let c = Care { id: format!("ghi {}", self.seed), created: Some(self.clock.now), pet: turtle(), act, item: item.into(), n: 100, rare: None };
        self.go(Action::Save(vec![c.into()]));
    }

    /// Đặt thanh No đầy lúc 8 giờ sáng ngày 26.
    fn full_at_eight(&mut self) {
        self.hour(26, 8);
        for _ in 0..5 {
            self.note(CareAct::Eat, "com-nam");
        }
        assert!(self.house().gauges[FULL] > 99.0);
        self.hour(26, 8);
    }

    fn work(&mut self, day: u32, from: u16, hours: i64) {
        let created = Some(self.clock.at(d(day), from * 60));
        let ended = created.map(|at| at + hours * HOUR_MS);
        let pomo = Pomo { id: format!("lượt {from}"), kind: PomoKind::Work, created, length: hours * HOUR_MS, left: 0, ended, full: true, ..Pomo::default() };
        self.go(Action::Save(vec![pomo.into()]));
    }
}

/// Lệch một nhịp vì mỗi thao tác trong test trôi một giây.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.1
}

#[test]
fn a_newborn_is_at_home_and_wants_food_first() {
    let a = opened();
    let h = a.house();
    assert_eq!((h.pet.clone(), h.want(), h.asleep, h.away, h.poop), (turtle(), Some(FULL), false, false, 0));
    assert_eq!(h.gauges.map(notch), [2, 2, 4, 3]);
    assert_eq!(h.menu.len(), 9);
}

#[test]
fn a_full_belly_lasts_a_working_morning() {
    let mut a = opened();
    a.full_at_eight();
    a.hour(26, 13);
    assert!(near(a.house().gauges[FULL], 65.0), "{:?}", a.house().gauges);
    a.hour(26, 22);
    assert!(near(a.house().gauges[FULL], 25.0));
    // Trong hai giờ làm Pomodoro thì các thanh đứng yên.
    let mut b = opened();
    b.full_at_eight();
    b.work(26, 9, 2);
    b.hour(26, 13);
    assert!(near(b.house().gauges[FULL], 79.0), "{:?}", b.house().gauges);
}

#[test]
fn a_night_of_sleep_fills_the_energy_and_hardly_makes_it_hungry() {
    let mut a = opened();
    a.full_at_eight();
    a.hour(26, 21);
    let before = a.house().gauges;
    assert!(!a.house().asleep && a.house().evening);
    a.care(CareAct::Sleep);
    assert!(a.house().asleep);
    // Tắt đèn hai lần thì lần sau không tính.
    assert_eq!(a.no(Play::Care { act: CareAct::Sleep, item: String::new(), n: 0 }), Refused::NotNow);
    a.hour(27, 6);
    assert!(a.house().asleep && a.house().gauges[REST] > 99.0 && a.house().gauges[FULL] >= before[FULL] - 20.0);
    a.hour(27, 8);
    assert!(!a.house().asleep);
}

#[test]
fn it_goes_to_bed_by_itself_at_eleven() {
    let mut a = opened();
    a.hour(26, 22);
    assert!(!a.house().asleep);
    a.hour(26, 23);
    assert!(a.house().asleep && !a.house().tucked);
    // Người dùng thức khuya vẫn tự tay tắt đèn được.
    a.care(CareAct::Sleep);
    assert!(a.house().tucked);
}

#[test]
fn someone_minds_it_after_a_day_and_three_months_look_the_same() {
    let mut a = opened();
    a.full_at_eight();
    a.hour(27, 9);
    let day = a.house();
    assert!(day.minded && day.gauges.iter().all(|g| notch(*g) >= 3), "{:?}", day.gauges);
    a.clock.now += 92 * DAY_MS;
    let later = a.house();
    assert_eq!((later.gauges, later.minded, later.poop), (day.gauges, true, day.poop));
    a.hour(31, 9);
    a.care(CareAct::Play);
    assert!(!a.house().minded);
}

#[test]
fn a_full_pet_turns_away_and_nothing_is_written() {
    let mut a = opened();
    a.full_at_eight();
    let food = FOODS.iter().find(|f| f.course == Course::Full && a.house().taste(f, 9) == Taste::Full).unwrap();
    let before = a.data().clone();
    assert_eq!(a.no(Play::Feed { pet: turtle(), food: food.code.into() }), Refused::NotNow);
    assert_eq!(*a.data(), before);
    // Đồ vặt thì lúc nào cũng nhận.
    a.eat(Course::Snack);
}

#[test]
fn it_spits_out_what_it_hates_for_free_and_remembers_once() {
    let mut a = opened();
    let hated = FOODS.iter().find(|f| a.house().taste(f, 9) == Taste::Hates).unwrap();
    let energy = a.money().0;
    assert!(isle::page(a.data(), &turtle()).hate.is_none());
    for _ in 0..2 {
        a.play(Play::Feed { pet: turtle(), food: hated.code.into() });
    }
    assert_eq!((a.money().0, a.data().cares.values().filter(|c| c.act == CareAct::Spit).count()), (energy, 1));
    assert_eq!(isle::page(a.data(), &turtle()).hate, Some(hated));
    assert!(!a.house().menu.contains(&hated));
    // Nhè ra không phải là một việc chăm, nên cũng chưa có ngày nào bên nhau.
    assert_eq!(a.isle().pets[0].days, 0);
}

#[test]
fn the_same_dish_three_times_in_a_row_is_boring() {
    let mut a = opened();
    let snack = a.dish(Course::Snack);
    for _ in 0..3 {
        a.play(Play::Feed { pet: turtle(), food: snack.into() });
    }
    assert_eq!(a.house().taste(isle::food_of(snack).unwrap(), 9), Taste::Bored);
    assert_eq!(a.no(Play::Feed { pet: turtle(), food: snack.into() }), Refused::NotNow);
    a.eat(Course::Snack);
    a.play(Play::Feed { pet: turtle(), food: snack.into() });
}

#[test]
fn two_treats_a_day_and_grown_on_the_fourth_day() {
    let mut a = opened();
    let trip = |len| Play::Send { len, crew: vec![turtle()] };
    for day in 25..=28 {
        a.hour(day, 9);
        assert_eq!(a.no(trip(TripLen::Medium)), Refused::IsleMoved);
        a.eat(Course::Treat);
        a.eat(Course::Treat);
        assert_eq!(a.house().treats_left(), 0);
        let more = FOODS.iter().find(|f| f.course == Course::Treat && a.house().taste(f, 9) == Taste::Enough).unwrap();
        assert_eq!(a.no(Play::Feed { pet: turtle(), food: more.code.into() }), Refused::NotNow);
        let m = &a.isle().pets[0];
        assert_eq!((m.teen(), m.adult()), (day < 28, day == 28));
    }
    assert_eq!(a.money().0, 12);
    // Lớn rồi vẫn thích món ngon, và đi được mọi chuyến.
    a.hour(29, 9);
    a.eat(Course::Treat);
    a.play(trip(TripLen::Medium));
}

/// Nuôi một con từ bé tới lớn trong bốn ngày, mỗi ngày chăm thêm theo \`more\`.
fn grown_by(more: impl Fn(&mut App, u32)) -> String {
    let mut a = opened();
    for day in 25..=28 {
        a.hour(day, 9);
        a.eat(Course::Treat);
        a.eat(Course::Treat);
        if day < 28 {
            more(&mut a, day);
        }
    }
    let m = a.isle().pets[0].clone();
    assert!(m.adult());
    m.pet.form
}

#[test]
fn how_it_was_raised_decides_its_form() {
    let play = |a: &mut App, n: usize| (0..n).for_each(|_| a.note(CareAct::Play, "nem-bong"));
    let snack = |a: &mut App, n: usize| (0..n).for_each(|_| a.note(CareAct::Eat, "hat-rang"));
    let pat = |a: &mut App, n: usize| (0..n).for_each(|_| a.note(CareAct::Stroke, ""));
    assert_eq!(grown_by(|a, _| play(a, 3)), "lanh");
    assert_eq!(grown_by(|a, _| snack(a, 2)), "u");
    assert_eq!(grown_by(|a, _| pat(a, 1)), "em");
    // Chăm đều thì ra dạng Gốc, và làm dồn trong một ngày thì chỉ tính ba.
    assert_eq!(grown_by(|_, _| {}), "");
    assert_eq!(grown_by(|a, _| (play(a, 3), snack(a, 3)).1), "");
    assert_eq!(grown_by(|a, day| if day == 25 { play(a, 9); snack(a, 1) }), "");
}

#[test]
fn a_baby_outside_grows_on_treats_alone_and_only_treats() {
    let mut a = opened();
    a.play(Play::Nest { pet: hare() });
    a.done(Effort::FullDay);
    a.hour(26, 9);
    assert_eq!(a.house().pet, turtle());
    assert_eq!(a.no(Play::Feed { pet: hare(), food: "com-nam".into() }), Refused::IsleMoved);
    for day in 26..=29 {
        a.hour(day, 9);
        a.play(Play::Feed { pet: hare(), food: "banh-mat".into() });
        a.play(Play::Feed { pet: hare(), food: "banh-mat".into() });
        // Ngày cuối thì nó đã lớn, mà con lớn ngoài đảo thì không cần ăn.
        let no = if day < 29 { Refused::NotNow } else { Refused::IsleMoved };
        assert_eq!(a.no(Play::Feed { pet: hare(), food: "banh-mat".into() }), no);
    }
    let m = a.isle().member(&hare()).unwrap().clone();
    assert!(m.adult() && m.pet.form.is_empty() && a.data().meals.values().all(|m| m.rare.is_none()));
}

#[test]
fn only_the_one_at_home_gets_hungry() {
    let mut a = opened();
    a.play(Play::Nest { pet: hare() });
    a.full_at_eight();
    a.hour(26, 10);
    let gone = a.house().gauges;
    a.play(Play::Invite { pet: hare() });
    assert_eq!(a.house().pet, hare());
    a.hour(26, 20);
    a.play(Play::Invite { pet: turtle() });
    let back = a.house().gauges;
    assert!((0..4).all(|i| near(gone[i], back[i])), "{gone:?} {back:?}");
    // Mời đúng con đang ở nhà thì không ghi gì.
    assert!(a.go(Action::Isle(Play::Invite { pet: turtle() })).0.changes.is_empty());
}

#[test]
fn an_isle_from_the_first_version_has_someone_at_home() {
    let mut a = app();
    let now = a.clock.now;
    let pet = |id: &str, hatches| Pet { id: id.into(), sp: "tho-la".into(), hatches: Some(hatches), ..Pet::default() };
    a.go(Action::Save(vec![Isle { id: isle::ISLE.into(), created: Some(now), ..Isle::default() }.into(), pet("cũ", now - DAY_MS).into(), pet("mới", now).into()]));
    assert_eq!(a.house().pet, "mới");
    a.clock.now += 5 * HOUR_MS;
    a.eat(Course::Snack);
    assert_eq!(a.house().pet, "mới");
}

#[test]
fn a_newborn_without_a_name_leaves_the_house_to_the_one_who_has_one() {
    let mut a = app();
    let now = a.clock.now;
    let pet = |id: &str, name: &str, hatches| Pet { id: id.into(), sp: "tho-la".into(), name: name.into(), hatches: Some(hatches), ..Pet::default() };
    a.go(Action::Save(vec![
        Isle { id: isle::ISLE.into(), created: Some(now), ..Isle::default() }.into(),
        pet("cũ", "Mận", now - DAY_MS).into(),
        pet("mới", "", now).into(),
    ]));
    assert_eq!(a.house().pet, "cũ");
    a.eat(Course::Snack);
    assert_eq!(a.house().pet, "cũ");
    // Đặt tên xong thì con nở gần nhất vào nhà, như lúc chưa mời ai.
    a.go(Action::Save(vec![pet("mới", "Bông", now).into()]));
    assert_eq!(a.house().pet, "mới");
    // Đã mời rồi thì con được mời ở lại, có thêm con mới nở cũng vậy.
    a.play(Play::Invite { pet: "cũ".into() });
    a.go(Action::Save(vec![pet("mới nữa", "", now).into()]));
    assert_eq!(a.house().pet, "cũ");
}

#[test]
fn travelling_stops_the_clock_and_brings_mud_home() {
    let mut a = opened();
    a.raise(&turtle());
    a.done(Effort::FullDay);
    a.full_at_eight();
    a.note(CareAct::Wash, "");
    let before = a.house().gauges;
    let trip = a.play(Play::Send { len: TripLen::Long, crew: vec![turtle()] }).made[0].clone();
    a.hour(26, 20);
    let h = a.house();
    assert!(h.away && !h.asleep && (0..4).all(|i| near(h.gauges[i], before[i])));
    assert_eq!(a.no(Play::Care { act: CareAct::Play, item: "nem-bong".into(), n: 1 }), Refused::IsleMoved);
    a.play(Play::Open { trip });
    let h = a.house();
    assert!(!h.away && near(h.gauges[CLEAN], before[CLEAN] - 40.0));
}

#[test]
fn every_third_meal_leaves_something_to_sweep_and_the_flowers_bloom() {
    let mut a = opened();
    a.hour(26, 8);
    for n in 0..12 {
        a.note(CareAct::Eat, "com-nam");
        assert_eq!(a.house().poop, ((n + 1) / 3).min(3));
    }
    a.care(CareAct::Sweep);
    assert_eq!((a.house().poop, a.isle().blooms), (2, 1));
    a.hour(27, 8);
    assert_eq!((a.house().poop, a.isle().blooms), (2, 0));
    a.care(CareAct::Sweep);
    a.care(CareAct::Sweep);
    assert_eq!(a.no(Play::Care { act: CareAct::Sweep, item: String::new(), n: 0 }), Refused::NotNow);
}

#[test]
fn a_long_stroke_counts_once_an_hour() {
    let mut a = opened();
    a.care(CareAct::Stroke);
    assert_eq!(a.no(Play::Care { act: CareAct::Stroke, item: String::new(), n: 0 }), Refused::NotNow);
    a.clock.now += HOUR_MS;
    a.care(CareAct::Stroke);
    assert!(a.house().gauges[FUN] > 60.0);
}

#[test]
fn a_nap_is_for_a_tired_pet() {
    let mut a = opened();
    a.hour(26, 9);
    a.note(CareAct::Play, "nem-bong");
    a.note(CareAct::Play, "nem-bong");
    let nap = Play::Care { act: CareAct::Nap, item: String::new(), n: 0 };
    assert_eq!(a.no(nap.clone()), Refused::NotNow);
    a.hour(26, 20);
    assert!(a.house().naps());
    let before = a.house().gauges[REST];
    a.play(nap);
    assert!(a.house().asleep && near(a.house().gauges[REST], before + 40.0));
    a.clock.now += HOUR_MS / 2;
    assert!(!a.house().asleep);
}

#[test]
fn a_whim_waits_for_a_click_and_leaves_with_the_next_care() {
    let mut a = opened();
    a.hour(26, 9);
    let mut seen = 0;
    for _ in 0..40 {
        if let Some((_, w)) = a.house().whim {
            seen += 1;
            assert_eq!(a.no(Play::Care { act: CareAct::Whim, item: "không phải".into(), n: 0 }), Refused::NotNow);
            if seen % 2 == 0 {
                a.play(Play::Care { act: CareAct::Whim, item: w.code.into(), n: 0 });
                assert!(a.house().whim.is_none());
            }
        }
        a.note(CareAct::Play, "nem-bong");
    }
    assert!((5..=8).contains(&seen), "{seen}");
}

#[test]
fn rare_moments_are_new_until_the_group_runs_out_and_never_stay_away_long() {
    let mut a = opened();
    a.hour(26, 9);
    let (mut dry, mut seen) = (0, BTreeSet::new());
    let plays = MOMENTS.iter().filter(|m| m.act == CareAct::Play).count();
    for _ in 0..200 {
        a.care(CareAct::Play);
        let last = a.data().cares.values().max_by_key(|c| c.created).unwrap();
        match last.rare.clone() {
            None => dry += 1,
            Some(code) => {
                assert_eq!(isle::moment_of(&code).unwrap().act, CareAct::Play);
                assert!(seen.insert(code) || seen.len() == plays);
                dry = 0;
            }
        }
        assert!(dry <= MOMENT_PITY || seen.len() == plays, "{dry}");
    }
    assert_eq!(seen.len(), plays);
    assert_eq!(isle::book(a.data(), &a.clock).moments.len(), plays);
}

#[test]
fn three_days_apart_are_three_days_together() {
    let mut a = opened();
    for day in [25, 28, 31] {
        a.hour(day, 9);
        a.care(CareAct::Play);
        a.care(CareAct::Wash);
    }
    let m = a.isle().pets[0].clone();
    assert_eq!(m.days, 3);
    assert_eq!(m.tricks().map(|t| t.code).collect::<Vec<_>>(), ["nho-ten", "dap-tay"]);
    assert_eq!(isle::book(a.data(), &a.clock).stories["rua-reu"], 1);
}

#[test]
fn a_wear_opens_by_doing_and_each_place_holds_one() {
    let mut a = opened();
    let put = |item: &str| Play::Wear { pet: turtle(), item: item.into() };
    assert_eq!(a.no(put("khan-do")), Refused::Missing);
    a.care(CareAct::Play);
    a.play(put("khan-do"));
    for _ in 0..10 {
        a.care(CareAct::Wash);
        a.note(CareAct::Stroke, "");
    }
    a.play(put("kinh-boi"));
    a.play(put("no-cham-bi"));
    assert_eq!(a.data().pets[&turtle()].wear, ["kinh-boi", "no-cham-bi"]);
    a.play(put("kinh-boi"));
    assert_eq!(a.data().pets[&turtle()].wear, ["no-cham-bi"]);
}

#[test]
fn the_book_keeps_the_best_score_of_each_game() {
    let mut a = opened();
    for n in [4, 9, 6] {
        a.play(Play::Care { act: CareAct::Play, item: "hung-qua".into(), n });
    }
    assert_eq!(isle::book(a.data(), &a.clock).best["hung-qua"], (9, turtle()));
    assert_eq!(a.no(Play::Care { act: CareAct::Play, item: "cờ vua".into(), n: 1 }), Refused::Missing);
}

#[test]
fn a_found_egg_comes_ashore_when_the_bag_opens() {
    let mut a = opened();
    a.raise(&turtle());
    let trip = Trip { id: "chuyến".into(), created: Some(a.clock.now), crew: vec![turtle()], back: a.clock.now, egg: Some("cu-den".into()), ..Trip::default() };
    a.go(Action::Save(vec![trip.into()]));
    assert_eq!(a.isle().eggs.len(), 1);
    a.play(Play::Open { trip: "chuyến".into() });
    a.play(Play::Open { trip: "chuyến".into() });
    let eggs: BTreeSet<_> = a.isle().eggs.iter().map(|p| p.sp.clone()).collect();
    assert_eq!(eggs, BTreeSet::from(["cu-den".to_owned(), "tho-la".to_owned()]));
}

#[test]
fn eighty_energy_without_an_egg_makes_the_next_one_certain_and_new() {
    let mut a = opened();
    a.raise(&turtle());
    let go = |a: &App, n: usize| isle::depart(a.data(), &a.isle(), n.to_string(), TripLen::Short, vec![turtle()], a.clock.now).egg;
    let lucky = |a: &App| (0..200).filter_map(|n| go(a, n)).count();
    assert!(lucky(&a) < 15);
    for n in 0..10 {
        let t = Trip { id: format!("t{n}"), created: Some(a.clock.now), cost: 8, opened: Some(a.clock.now), ..Trip::default() };
        a.go(Action::Save(vec![t.into()]));
    }
    let eggs: BTreeSet<_> = (0..200).filter_map(|n| go(&a, n)).collect();
    assert_eq!((lucky(&a), eggs.len()), (200, 6));
    // Đủ mười bốn con thì đảo hết chỗ.
    let more = (0..12).map(|n| Pet { id: format!("p{n}"), sp: "tho-la".into(), ..Pet::default() }.into()).collect();
    a.go(Action::Save(more));
    assert_eq!(lucky(&a), 0);
}
