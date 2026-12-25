//! Câu hỏi mà app tự đưa ra, và ngân sách "một câu mỗi ngày" (docs/development-note.md, K3).

use crate::data::Data;
use crate::habits;
use crate::jar;
use crate::model::*;
use crate::rules::*;
use crate::time::*;
use serde::{Deserialize, Serialize};

/// Câu app muốn hỏi lúc này.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Question {
    /// Vừa xong một việc lớn: "Kết quả là gì?". Id của Completion.
    Result(Id),
    /// 21 ngày sau một Result: "Có kết quả gì thêm không?". Id của Outcome.
    Again(Id),
    /// Hũ quà đầy từ hôm trước: "Bạn đã nhận quà chưa?". Id của Jar.
    Gift(Id),
    /// Cold task: "Còn muốn làm việc này không?". Id của Task.
    Cold(Id),
    /// "Bạn có làm việc này mà không cần nghĩ không?". Id của Habit.
    Settled(Id),
}

/// Còn được hỏi loại câu này hôm nay không.
pub fn may_ask(data: &Data, clock: &Clock, kind: AskKind) -> bool {
    let today = clock.today();
    if data.asked.values().filter(|a| a.day == today).count() >= ASKS_A_DAY {
        return false;
    }
    let mut same: Vec<&Asked> = data.asked.values().filter(|a| a.kind == kind).collect();
    same.sort_by_key(|a| std::cmp::Reverse(a.created));
    let tired = same.len() >= SKIPS_TO_REST && same.iter().take(SKIPS_TO_REST).all(|a| a.skipped);
    !tired || days_between(same[0].day, today) >= SKIP_REST_DAYS
}

/// Việc có Deadline và Repeating task thì không bao giờ là Cold task. Sub-task thì hỏi ở việc mẹ.
fn can_be_cold(t: &Task) -> bool {
    t.is_open() && !t.is_sub() && t.deadline.is_none() && t.repeat.is_none()
}

/// Đã dời đủ số lần kể từ lần hỏi trước.
pub fn is_cold_by_postpones(data: &Data, t: &Task) -> bool {
    let since = t.asked_at.unwrap_or(Millis::MIN);
    let times = data.postpones.values().filter(|p| p.task == t.id && p.created.is_some_and(|c| c > since)).count();
    can_be_cold(t) && times >= COLD_POSTPONES
}

fn asked_lately(t: &Task, clock: &Clock) -> bool {
    t.asked_at.is_some_and(|at| days_between(clock.day_of(at), clock.today()) < COLD_ASK_AGAIN)
}

/// Các Cold task cho Weekly review, việc nằm lâu nhất trước.
pub fn cold(data: &Data, clock: &Clock) -> Vec<Task> {
    let today = clock.today();
    let idle = |t: &Task| {
        let last = t.touched_at.or(t.created).unwrap_or(clock.now);
        // Việc đã có ngày ở phía trước thì không phải là bị bỏ quên.
        let ahead = t.plan.is_some_and(|p| p.end >= today);
        !ahead && days_between(clock.day_of(last), today) >= COLD_DAYS
    };
    let mut out: Vec<Task> = data
        .open_tasks()
        .filter(|t| can_be_cold(t) && !asked_lately(t, clock))
        .filter(|t| idle(t) || is_cold_by_postpones(data, t))
        .cloned()
        .collect();
    out.sort_by_key(|t| t.touched_at.or(t.created));
    out.truncate(COLD_IN_REVIEW);
    out
}

/// Việc lớn vừa xong mà chưa có Result. Xong nhiều việc thì chỉ lấy việc có Effort lớn nhất.
fn result(data: &Data, clock: &Clock) -> Option<Id> {
    let least = data.prefs().ask_result?;
    let today = clock.today();
    let last = data.completions.values().filter(|c| c.what != Did::Habit).filter_map(|c| c.created).max()?;
    if clock.now - last < RESULT_WAIT_SECS * 1000 {
        return None;
    }
    data.completions
        .values()
        .filter(|c| c.what == Did::Task && c.day == today && c.effort >= least && !c.sample)
        .filter(|c| !data.asked.values().any(|a| a.about == c.id))
        .filter(|c| !data.outcomes.values().any(|o| o.completion.as_ref() == Some(&c.id)))
        .max_by_key(|c| (c.effort, c.at))
        .map(|c| c.id.clone())
}

fn again(data: &Data, clock: &Clock) -> Option<Id> {
    let today = clock.today();
    data.outcomes
        .values()
        .filter(|o| o.cv && !o.asked_again && o.trashed.is_none())
        .filter(|o| o.day.is_some_and(|d| days_between(d, today) >= ASK_AGAIN_DAYS))
        .min_by_key(|o| o.day)
        .map(|o| o.id.clone())
}

/// Hũ quà đã đầy từ hôm trước mà chưa nhận. Hôm nó đầy thì Zét chỉ báo, không hỏi.
fn gift(data: &Data, clock: &Clock) -> Option<Id> {
    let s = jar::open(data)?;
    s.full.is_some_and(|at| clock.day_of(at) < clock.today()).then_some(s.jar.id)
}

/// Câu nên hỏi lúc này, theo thứ tự ưu tiên. Không có gì đáng hỏi hoặc đã hết ngân sách thì `None`.
pub fn next(data: &Data, clock: &Clock) -> Option<Question> {
    let can = |kind| may_ask(data, clock, kind);
    let ask_result = || result(data, clock).filter(|_| can(AskKind::Result)).map(Question::Result);
    let ask_again = || again(data, clock).filter(|_| can(AskKind::Again)).map(Question::Again);
    let ask_gift = || gift(data, clock).filter(|_| can(AskKind::Gift)).map(Question::Gift);
    let ask_cold = || {
        let cold = data.open_tasks().find(|t| is_cold_by_postpones(data, t) && !asked_lately(t, clock));
        cold.filter(|_| can(AskKind::Cold)).map(|t| Question::Cold(t.id.clone()))
    };
    let ask_settled = || {
        let ready = data.live_habits().into_iter().find(|h| habits::ready_to_settle(data, h, clock.today()));
        ready.filter(|_| can(AskKind::Settled)).map(|h| Question::Settled(h.id.clone()))
    };
    ask_result().or_else(ask_again).or_else(ask_gift).or_else(ask_cold).or_else(ask_settled)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock(day: i64) -> Clock {
        Clock::new(1_798_000_000_000 + day * DAY_MS, 420)
    }

    fn asked(n: i64, day: i64, kind: AskKind, skipped: bool) -> Asked {
        let c = clock(day);
        Asked { id: format!("a{n}"), created: Some(c.now), kind, about: format!("x{n}"), day: c.today(), skipped }
    }

    #[test]
    fn one_question_a_day() {
        let mut data = Data::default();
        assert!(may_ask(&data, &clock(0), AskKind::Cold));
        data.put(asked(1, 0, AskKind::Result, false).into());
        assert!(!may_ask(&data, &clock(0), AskKind::Cold));
        assert!(may_ask(&data, &clock(1), AskKind::Cold));
    }

    #[test]
    fn three_skips_in_a_row_rest_for_two_weeks() {
        let mut data = Data::default();
        (0..3).for_each(|n| data.put(asked(n, n, AskKind::Cold, true).into()));
        assert!(!may_ask(&data, &clock(10), AskKind::Cold));
        assert!(may_ask(&data, &clock(10), AskKind::Result));
        assert!(may_ask(&data, &clock(2 + SKIP_REST_DAYS), AskKind::Cold));
    }

    #[test]
    fn an_answer_breaks_the_run_of_skips() {
        let mut data = Data::default();
        data.put(asked(0, 0, AskKind::Cold, true).into());
        data.put(asked(1, 1, AskKind::Cold, false).into());
        data.put(asked(2, 2, AskKind::Cold, true).into());
        assert!(may_ask(&data, &clock(3), AskKind::Cold));
    }

    #[test]
    fn a_result_is_asked_once_the_ticking_stops() {
        let mut data = Data::default();
        let c = clock(0);
        let done = |id: &str, effort, at: Millis| Completion {
            id: id.into(),
            created: Some(at),
            at,
            effort,
            day: c.today(),
            ..Completion::default()
        };
        data.put(done("c-big", Effort::FullDay, c.now - 120_000).into());
        data.put(done("c-half", Effort::HalfDay, c.now - 30_000).into());
        assert_eq!(next(&data, &c), None);
        let later = Clock { now: c.now + 40_000, ..c };
        assert_eq!(next(&data, &later), Some(Question::Result("c-big".into())));
    }

    #[test]
    fn small_work_is_never_asked_about() {
        let mut data = Data::default();
        let c = clock(0);
        let at = c.now - HOUR_MS;
        data.put(
            Completion { id: "c-1".into(), created: Some(at), at, effort: Effort::Hour, day: c.today(), ..Completion::default() }
                .into(),
        );
        assert_eq!(next(&data, &c), None);
    }

    #[test]
    fn a_task_left_alone_for_two_weeks_is_cold() {
        let mut data = Data::default();
        let old = clock(-COLD_DAYS).now;
        let task = |id: &str| Task { id: id.into(), created: Some(old), touched_at: Some(old), ..Task::default() };
        data.put(task("quên").into());
        data.put(Task { plan: Some(Plan::on(clock(3).today())), ..task("có ngày") }.into());
        data.put(Task { touched_at: Some(clock(-2).now), ..task("mới đụng") }.into());
        data.put(Task { asked_at: Some(clock(-10).now), ..task("mới hỏi") }.into());
        let names: Vec<_> = cold(&data, &clock(0)).into_iter().map(|t| t.id).collect();
        assert_eq!(names, ["quên"]);
        // Nằm lâu thì chỉ hỏi trong Weekly review.
        assert_eq!(next(&data, &clock(0)), None);
    }
}
