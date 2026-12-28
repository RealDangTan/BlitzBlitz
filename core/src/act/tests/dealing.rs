use super::*;
use crate::deck::{self, Face, card_id, face, round, want};

impl App {
    fn deal(&mut self, what: Dealing) -> (Commit, Reply) {
        self.go(Action::Deck(what))
    }

    fn study(&mut self, tongue: Tongue, words_a_day: u8) {
        let prefs = Prefs { tongue: Some(tongue), words_a_day, ..self.data().prefs() };
        self.go(Action::Save(vec![prefs.into()]));
    }

    /// Cất sẵn `n` từ, đánh số từ `from`.
    fn stock(&mut self, from: u32, n: u32) {
        let card = |rank: u32| {
            let front = format!("w{rank:03}");
            Flashcard { id: card_id(Tongue::En, &front), tongue: Tongue::En, rank, back: format!("nghĩa {rank}"), front, ..Flashcard::default() }
        };
        self.deal(Dealing::Stock((from..from + n).map(card).collect()));
    }

    fn queue(&self) -> Vec<String> {
        round(self.data(), &self.clock).cards.into_iter().map(|c| c.front.clone()).collect()
    }

    fn answer(&mut self, knew: bool) {
        let card = round(self.data(), &self.clock).cards[0].id.clone();
        self.deal(Dealing::Answer { card, knew });
    }

    fn know_all(&mut self) -> usize {
        let n = self.queue().len();
        for _ in 0..n {
            self.answer(true);
        }
        assert!(self.queue().is_empty());
        n
    }

    fn sleep(&mut self, days: i64) {
        self.clock.now += days * DAY_MS;
    }
}

#[test]
fn a_new_user_is_asked_first_and_waits_for_the_first_words() {
    let mut a = app();
    assert_eq!(face(a.data(), &round(a.data(), &a.clock)), Face::Ask);
    assert_eq!(want(a.data()), None);
    a.study(Tongue::Own, 5);
    assert_eq!((face(a.data(), &round(a.data(), &a.clock)), want(a.data())), (Face::Empty, None));
    a.study(Tongue::En, 5);
    assert_eq!(face(a.data(), &round(a.data(), &a.clock)), Face::Waiting);
    let first = want(a.data()).unwrap();
    assert_eq!((first.from, first.count), (None, 5 * STOCK_FULL));
    a.stock(0, 50);
    assert_eq!(want(a.data()), None);
    assert_eq!(a.queue(), ["w000", "w001", "w002", "w003", "w004"]);
}

#[test]
fn a_missed_card_comes_back_last_and_again_tomorrow() {
    let mut a = app();
    a.study(Tongue::En, 3);
    a.stock(0, 30);
    a.answer(false);
    assert_eq!(a.queue(), ["w001", "w002", "w000"]);
    a.know_all();
    let r = round(a.data(), &a.clock);
    assert_eq!((r.knew, face(a.data(), &r)), (3, Face::Over));
    a.sleep(1);
    assert_eq!(a.queue(), ["w000", "w001", "w002", "w003", "w004", "w005"]);
}

#[test]
fn a_known_card_waits_longer_each_time_until_it_is_learned() {
    let mut a = app();
    a.study(Tongue::Own, 5);
    let id = a.deal(Dealing::Write { front: " 椅子 ".into(), back: "cái ghế".into() }).1.made[0].clone();
    assert_eq!(a.queue(), ["椅子"]);
    a.answer(true);
    for days in CARD_STEPS {
        a.sleep(days - 1);
        assert!(a.queue().is_empty(), "chưa đủ {days} ngày");
        a.sleep(1);
        a.answer(true);
    }
    assert_eq!(a.data().flashcards[&id].due, None);
    a.sleep(400);
    assert!(a.queue().is_empty());
}

#[test]
fn answering_twice_counts_once() {
    let mut a = app();
    a.study(Tongue::En, 2);
    a.stock(0, 20);
    let card = card_id(Tongue::En, "w000");
    a.deal(Dealing::Answer { card: card.clone(), knew: true });
    let once = a.data().flashcards[&card].clone();
    a.deal(Dealing::Answer { card: card.clone(), knew: true });
    a.deal(Dealing::Answer { card: card.clone(), knew: false });
    assert_eq!(a.data().flashcards[&card], once);
    let gone = Action::Deck(Dealing::Answer { card: "không có".into(), knew: true });
    assert_eq!(a.try_go(gone).unwrap_err(), Refused::Missing);
}

#[test]
fn an_answer_can_be_undone() {
    let mut a = app();
    a.study(Tongue::En, 2);
    a.stock(0, 20);
    let (commit, _) = a.deal(Dealing::Answer { card: card_id(Tongue::En, "w000"), knew: true });
    assert_eq!(a.queue(), ["w001"]);
    a.undo(&commit);
    assert_eq!(a.queue(), ["w000", "w001"]);
}

#[test]
fn learning_more_deals_one_more_round_and_no_more() {
    let mut a = app();
    a.study(Tongue::En, 4);
    a.stock(0, 40);
    a.know_all();
    a.deal(Dealing::More);
    assert_eq!(a.queue(), ["w004", "w005", "w006", "w007"]);
    a.know_all();
    // Hôm sau lại đúng số từ mới đã chọn.
    a.sleep(1);
    assert_eq!(a.queue().len(), 8 + 4);
}

#[test]
fn days_away_never_pile_up() {
    let mut a = app();
    a.study(Tongue::En, 2);
    a.stock(0, 200);
    for _ in 0..40 {
        a.know_all();
        a.sleep(1);
    }
    let usual = a.queue().len();
    a.sleep(90);
    let back = a.queue().len();
    assert!(usual <= 14 && back <= 2 * CARD_STEPS.len() + 2, "thường ngày {usual}, trở lại {back}");
    // Ôn hết phần của hôm nay thì thôi, phần còn lại để hôm sau.
    a.know_all();
    a.sleep(1);
    assert!(a.queue().len() <= 2 * CARD_STEPS.len() + 2);
}

#[test]
fn words_from_the_web_never_touch_what_was_learned() {
    let mut a = app();
    a.study(Tongue::En, 2);
    a.stock(0, 5);
    a.answer(true);
    let before = a.data().flashcards.clone();
    a.stock(0, 5);
    assert_eq!(a.data().flashcards, before);
    let bold = Flashcard { id: "x".into(), tongue: Tongue::En, front: "x".into(), back: "x".into(), step: 6, first: Some(d(1)), ..Flashcard::default() };
    let blank = Flashcard { id: "y".into(), back: String::new(), ..bold.clone() };
    let own = Flashcard { id: "z".into(), tongue: Tongue::Own, ..bold.clone() };
    a.deal(Dealing::Stock(vec![bold, blank, own]));
    assert_eq!((a.data().flashcards["x"].first, a.data().flashcards["x"].step), (None, 0));
    assert!(!a.data().flashcards.contains_key("y") && !a.data().flashcards.contains_key("z"));
}

#[test]
fn running_low_asks_for_the_next_words_of_the_list() {
    let mut a = app();
    a.study(Tongue::En, 5);
    a.stock(7, 30);
    for _ in 0..3 {
        assert_eq!(want(a.data()).map(|w| w.from), None);
        a.know_all();
        a.sleep(1);
    }
    let more = want(a.data()).unwrap();
    assert_eq!((more.from, more.count), (Some(37), 5 * STOCK_FULL - 15));
    // Đổi trình độ hay ngôn ngữ thì bắt đầu ở danh sách khác.
    let prefs = Prefs { word_level: WordLevel::B1, ..a.data().prefs() };
    a.go(Action::Save(vec![prefs.into()]));
    assert_eq!(want(a.data()).unwrap().from, None);
}

#[test]
fn own_cards_join_any_language_and_a_blank_one_is_refused() {
    let mut a = app();
    a.study(Tongue::En, 2);
    a.stock(0, 20);
    a.deal(Dealing::Write { front: "Mật khẩu wifi quán".into(), back: "hỏi chị Lan".into() });
    assert_eq!(a.queue(), ["Mật khẩu wifi quán", "w000", "w001"]);
    a.study(Tongue::Ja, 2);
    assert_eq!(a.queue(), ["Mật khẩu wifi quán"]);
    assert_eq!(a.try_go(Action::Deck(Dealing::Write { front: "a".into(), back: " ".into() })).unwrap_err(), Refused::NoTitle);
}

#[test]
fn the_number_of_new_words_stays_in_range() {
    let mut a = app();
    a.study(Tongue::En, 200);
    assert_eq!(deck::a_day(&a.data().prefs()), usize::from(WORDS_MOST));
    a.study(Tongue::En, 0);
    assert_eq!(deck::a_day(&a.data().prefs()), usize::from(WORDS_LEAST));
}
