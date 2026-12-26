//! Câu vừa nói, từ lúc đủ chữ tới lúc Zét đọc xong. Zét đọc mất vài giây, và trong lúc đó người dùng làm gì cũng được: bấm
//! chỗ khác, sang màn khác, nói câu nữa, hay thêm luôn task. Kết quả vẫn về đúng chỗ của nó.
use super::ear::join;
use super::voice::to_the_bar;
use crate::prelude::*;
use blitz_core::wire::Go;
use blitz_core::{Repeat, Task};
use kit::bridge::api;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

thread_local! {
    /// Lần nhờ Zét đọc thứ mấy.
    static JOB: Cell<u32> = const { Cell::new(0) };
    /// Những câu đã thành task trên bảng khi Zét còn đang đọc.
    static EARLY: RefCell<HashMap<u32, Early>> = RefCell::default();
}

/// Có đủ cả hai phần thì mới điền tiếp được. Phần nào tới trước cũng đợi phần kia.
#[derive(Default)]
struct Early {
    added: Option<Added>,
    tasks: Option<Vec<Draft>>,
}

/// Task được thêm khi Zét còn đang đọc câu của nó.
pub struct Added {
    pub spoken: Spoken,
    /// Bản nháp và nơi đã chọn lúc bấm thêm.
    pub draft: Draft,
    pub seat: Option<Seat>,
    /// Chỗ đang mở lúc đó, xem [`State::home_draft`].
    pub home: Draft,
    /// Task lúc vừa vào bảng. Bây giờ khác đi là người dùng đã sửa.
    pub task: Task,
    /// Những task khác được thêm cùng lúc: bản nháp, và task lúc vừa vào bảng.
    pub more: Vec<(Draft, Task)>,
}

/// Đọc câu nói ngay trên máy.
pub(super) async fn read(said: &str) -> Draft {
    api::spoken(said).await.unwrap_or_else(|_| Draft { title: said.into(), ..Draft::default() })
}

/// Nhờ Zét đọc câu `text`, đang nằm trong thanh Add task. `base` là bản nháp trước khi nói, `kept` là những task đã tách sẵn
/// từ câu trước đó.
pub(super) fn ask_zet(s: State, text: String, base: Draft, kept: Vec<Draft>) {
    let job = JOB.get() + 1;
    JOB.set(job);
    s.spoken.set(Some(Spoken {
        job,
        text: text.clone(),
        base,
        kept,
        draft: s.draft.get_untracked(),
        seat: s.seat.get_untracked(),
        more: s.more.get_untracked(),
        busy: true,
    }));
    spawn_local(async move {
        let tasks = tasks_in(&text).await;
        if s.spoken.with_untracked(|x| x.as_ref().is_some_and(|x| x.job == job)) {
            return land(s, tasks);
        }
        EARLY.with_borrow_mut(|all| {
            if let Some(early) = all.get_mut(&job) {
                early.tasks = Some(tasks);
            }
        });
        meet(s, job);
    });
}

/// Những task trong câu, theo thứ tự đã nói. Trống là Zét không trả lời được, khi đó bản đọc trên máy là đủ. Zét trả lời
/// được thì không trộn thêm bản đọc trên máy: "đọc truyện Ba giờ sáng" hay "8 giờ họp, à thôi, gọi Lan" thì máy đọc ra giờ
/// sai.
async fn tasks_in(text: &str) -> Vec<Draft> {
    let Ok(plan) = api::ai_draft(text).await else { return vec![] };
    plan.actions.into_iter().filter_map(|a| if let Action::Add(d) = a { Some(d) } else { None }).collect()
}

/// Zét đọc xong một câu còn nằm trong thanh Add task.
fn land(s: State, tasks: Vec<Draft>) {
    let Some(spoken) = s.spoken.get_untracked() else { return };
    // Đang nói câu tiếp theo thì bản nháp thật nằm ở `base`, còn trong thanh là cả chữ đang nghe dở.
    let before = s.voice.with_untracked(|v| v.as_ref().map(|v| v.base.clone()));
    let shown = s.draft.get_untracked();
    let now = match before {
        Some(base) => Draft { note: shown.note, ..base },
        None => shown,
    };
    let seat = s.seat.get_untracked();
    batch(|| match spoken.finish(&now, seat.as_ref(), tasks) {
        None => s.spoken.set(Some(Spoken { busy: false, ..spoken })),
        Some((draft, new)) => {
            let (kept, new) = spoken.others(&s.more.get_untracked(), new);
            let more: Vec<Draft> = kept.iter().cloned().chain(new).collect();
            s.voice.update(|v| {
                if let Some(v) = v {
                    v.base = draft.clone();
                }
            });
            s.draft.set(draft.clone());
            s.more.set(more.clone());
            s.spoken.set(Some(Spoken { kept, draft, seat, more, busy: false, ..spoken }));
        }
    });
    call_back(s);
}

/// Thanh Add task đang mở trước mặt người dùng, không phải đã thu lại hay nằm ở màn khác.
pub(super) fn in_sight(s: State) -> bool {
    s.bar.get_untracked() && s.bar_box.get_untracked().is_some_and(|b| b.is_connected())
}

/// Người dùng đã bỏ đi chỗ khác thì cho họ biết câu vừa nói đang đợi ở đâu.
pub(super) fn call_back(s: State) {
    if in_sight(s) || s.voice.with_untracked(Option::is_some) || !s.draft.with_untracked(Draft::is_ready) {
        return;
    }
    let n = s.more.with_untracked(Vec::len) + 1;
    let text = if n > 1 { t!("Zét tách câu bạn vừa nói thành {n} task, đang đợi ở thanh Add task.", n) } else { t!("Câu bạn vừa nói đang đợi ở thanh Add task.").into() };
    s.app.say_button(text, t!("Xem"), move |()| {
        to_the_bar(s);
        batch(|| {
            s.zet.set(false);
            s.bar.set(true);
            s.app.go.set(Some(Go::QuickAdd));
        });
    });
}

// ---- Thêm trước khi Zét đọc xong

/// Bản nháp sắp rời thanh. Zét còn đang đọc câu của nó thì đưa câu đó ra, để gọi [`added`] khi task đã vào bảng.
pub fn hand_over(s: State) -> Option<Spoken> {
    let spoken = s.spoken.get_untracked().filter(|x| x.busy && s.draft.with_untracked(Draft::is_ready));
    s.spoken.set(None);
    if let Some(x) = &spoken {
        EARLY.with_borrow_mut(|all| all.insert(x.job, Early::default()));
    }
    spoken
}

/// Task đã vào bảng. Zét đọc xong thì điền tiếp vào chính nó, và thêm những task còn lại của câu.
pub fn added(s: State, it: Added) {
    let job = it.spoken.job;
    EARLY.with_borrow_mut(|all| {
        if let Some(early) = all.get_mut(&job) {
            early.added = Some(it);
        }
    });
    meet(s, job);
}

fn meet(s: State, job: u32) {
    let both = EARLY.with_borrow_mut(|all| {
        let ready = all.get(&job).is_some_and(|x| x.added.is_some() && x.tasks.is_some());
        if ready { all.remove(&job) } else { None }
    });
    if let Some(Early { added: Some(it), tasks: Some(tasks) }) = both {
        refine(s, it, tasks);
    }
}

fn refine(s: State, it: Added, tasks: Vec<Draft>) {
    let n = tasks.len();
    let extra = tasks.first().map(|t| t.note.trim().to_owned()).unwrap_or_default();
    let Some((first, new)) = it.spoken.finish(&it.draft, it.seat.as_ref(), tasks) else { return };
    // Đã xong, đã xóa hay đã hoàn tác thì người dùng không cần nữa.
    let alive = |id: &str| s.app.peek(|d| d.tasks.get(id).filter(|t| t.is_open() && t.trashed.is_none()).cloned());
    let Some(task) = alive(&it.task.id) else { return };
    let (was, now) = (draft_of(&it.task), draft_of(&task));
    // Đã tự viết lại tên thì không biết cái tên đó gồm những task nào của câu.
    if was.title != now.title && !new.is_empty() {
        return;
    }
    // Lần đọc trước của câu này đã tách ra vài task, và chúng cũng vừa được thêm. Bản mới thay cho chúng, trừ khi người dùng
    // đã đụng vào.
    let (drafts, tasks): (Vec<Draft>, Vec<Task>) = it.more.into_iter().unzip();
    let (_, mut new) = it.spoken.others(&drafts, new);
    let mut stale = vec![];
    for (d, t) in drafts.iter().zip(&tasks).filter(|(d, _)| it.spoken.split().contains(d)) {
        if let Some(same) = new.iter().position(|x| x == d) {
            new.remove(same);
        } else if alive(&t.id).is_some_and(|now| draft_of(&now) == draft_of(t)) {
            stale.push(Action::Trash { kind: Kind::Task, id: t.id.clone() });
        } else {
            return;
        }
    }
    let next = fill(&s.housed(it.draft, &it.home), s.housed(first, &it.home), &was, &now);
    let mut edits = changes(&now, &next);
    if !extra.is_empty() {
        edits.push(Edit::Note(paragraphs(&task.note, &extra)));
    }
    let mut steps = stale;
    if !edits.is_empty() {
        steps.push(Action::Edit { ids: vec![task.id], edits });
    }
    let split = !new.is_empty();
    steps.extend(new.into_iter().map(|d| Action::Add(s.housed(d, &it.home))));
    if steps.is_empty() {
        return;
    }
    let title = next.title;
    let said = if split { t!("Zét tách câu vừa nói thành {n} task", n) } else { t!("Zét đọc lại và điền thêm cho “{title}”", title) };
    s.app.send_undoable(Action::Many(steps), move |_| said);
}

/// Task sau khi Zét đọc xong. `sent` là bản nháp lúc bấm thêm, `first` là bản của Zét. Điều nào hai bản giống nhau thì giữ
/// như app đã ghi, điều nào người dùng đã sửa trên bảng (`now` khác `was`) thì giữ của họ.
fn fill(sent: &Draft, first: Draft, was: &Draft, now: &Draft) -> Draft {
    merge(was, now, merge(sent, &first, was.clone()))
}

/// Phần của một Task mà câu nói đụng tới được. Mô tả thì không: nó chỉ được nối thêm.
fn draft_of(t: &Task) -> Draft {
    Draft {
        title: t.title.clone(),
        folder: t.folder.clone(),
        section: t.section.clone(),
        priority: t.priority,
        effort: t.effort_chosen.then_some(t.effort),
        spot: t.spot,
        plan: t.plan,
        time: t.time,
        until: t.until,
        deadline: t.deadline,
        // Ngày gốc của việc lặp do app tự tính từ ngày làm.
        repeat: t.repeat.clone().map(|r| Repeat { anchor: None, ..r }),
        tags: t.tags.clone(),
        ..Draft::default()
    }
}

/// Những chỗ cần sửa trên Task để `from` thành `to`.
fn changes(from: &Draft, to: &Draft) -> Vec<Edit> {
    let mut out = vec![];
    if from.title != to.title {
        out.push(Edit::Title(to.title.clone()));
    }
    if (&from.folder, &from.section) != (&to.folder, &to.section) {
        out.push(Edit::Place { folder: to.folder.clone(), section: to.section.clone() });
    }
    if from.priority != to.priority {
        out.push(Edit::Priority(to.priority));
    }
    if let Some(effort) = to.effort.filter(|_| from.effort != to.effort) {
        out.push(Edit::Effort(effort));
    }
    if from.spot != to.spot {
        out.push(Edit::Spot(to.spot));
    }
    if (from.plan, from.time, from.until, &from.repeat) != (to.plan, to.time, to.until, &to.repeat) {
        // Bỏ ngày cũ rồi mới đặt ngày mới, kẻo app ghi là người dùng vừa dời việc.
        out.extend([Edit::Plan(None), Edit::Plan(to.plan), Edit::Time(to.time, to.until), Edit::Repeat(to.repeat.clone())]);
    }
    if from.deadline != to.deadline {
        out.push(Edit::Deadline(to.deadline));
    }
    if from.tags != to.tags {
        out.push(Edit::Tags(to.tags.clone()));
    }
    out
}

// ---- Ghép các bản nháp

impl Spoken {
    /// Trong thanh vẫn y như app đã điền, nên câu nói tiếp theo nối được vào câu này. Mô tả thì không tính.
    pub(super) fn is_untouched(&self, now: &Draft, seat: Option<&Seat>, more: &[Draft]) -> bool {
        let bare = |d: &Draft| Draft { note: String::new(), ..d.clone() };
        bare(&self.draft) == bare(now) && self.seat.as_ref() == seat && self.more == more
    }

    /// Những task đã tách từ chính câu này ở lần đọc trước. Câu được nói thêm thì cả câu được đọc lại, nên bản mới thay chúng.
    fn split(&self) -> &[Draft] {
        self.more.get(self.kept.len()..).unwrap_or_default()
    }

    /// Các task ngoài task đầu, khi thanh đang có `now` và Zét vừa đọc ra `new`: những task không thuộc câu này, rồi những
    /// task của câu. Task nào người dùng đã bỏ thì không hiện lại.
    fn others(&self, now: &[Draft], new: Vec<Draft>) -> (Vec<Draft>, Vec<Draft>) {
        let old = self.split();
        let dropped = |d: &Draft| old.iter().any(|o| o.title == d.title && !now.contains(o));
        let kept = now.iter().filter(|d| !old.contains(d)).cloned().collect();
        (kept, new.into_iter().filter(|d| !dropped(d)).collect())
    }

    /// Ghép những task Zét đọc ra vào bản nháp `now`. Điều nào người dùng đã sửa từ lúc nói xong thì giữ của họ. Trả về
    /// bản nháp mới và những task còn lại. `None` là để nguyên: Zét không đọc được, hoặc cái tên đã bị xóa hay viết lại nên
    /// không còn khớp với câu đã nói.
    fn finish(&self, now: &Draft, seat: Option<&Seat>, tasks: Vec<Draft>) -> Option<(Draft, Vec<Draft>)> {
        let mut tasks = tasks.into_iter();
        let first = tasks.next()?;
        let more: Vec<Draft> = tasks.collect();
        let renamed = now.title != self.draft.title;
        if now.title.trim().is_empty() || renamed && !more.is_empty() {
            return None;
        }
        let note = paragraphs(&now.note, &first.note);
        let mut out = Draft { note, ..merge(&self.draft, now, lay(&self.base, first)) };
        // Sang thư mục khác thì nơi đã chọn tự về trống, đó không phải là người dùng vừa chọn.
        if seat.is_some() && self.seat.as_ref() != seat {
            (out.folder, out.section) = (now.folder.clone(), now.section.clone());
        }
        Some((out, more))
    }
}

/// `new` thay cho `now`, trừ những chỗ người dùng đã sửa: chỗ nào của `now` khác `was` thì giữ nguyên.
fn merge(was: &Draft, now: &Draft, new: Draft) -> Draft {
    fn take<T: PartialEq>(was: T, now: T, new: T) -> T {
        if was == now { new } else { now }
    }
    let place = |d: &Draft| (d.folder.clone(), d.section.clone());
    let level = |d: &Draft| (d.priority, d.effort, d.spot);
    let hours = |d: &Draft| (d.time, d.until);
    let (folder, section) = take(place(was), place(now), place(&new));
    let (priority, effort, spot) = take(level(was), level(now), level(&new));
    let (time, until) = take(hours(was), hours(now), hours(&new));
    Draft {
        title: take(was.title.clone(), now.title.clone(), new.title),
        folder,
        section,
        priority,
        effort,
        spot,
        plan: take(was.plan, now.plan, new.plan),
        time,
        until,
        deadline: take(was.deadline, now.deadline, new.deadline),
        repeat: take(was.repeat.clone(), now.repeat.clone(), new.repeat),
        tags: take(was.tags.clone(), now.tags.clone(), new.tags),
        ..now.clone()
    }
}

/// Nối `more` thành một đoạn mới ở cuối mô tả.
fn paragraphs(note: &str, more: &str) -> String {
    match (note.trim_end(), more.trim()) {
        (_, "") => note.to_owned(),
        ("", more) => more.to_owned(),
        (note, more) => format!("{note}\n\n{more}"),
    }
}

/// Đặt điều vừa nói lên những gì đã soạn: tên nối vào sau, điều nào được nhắc tới thì thay.
pub(super) fn lay(base: &Draft, heard: Draft) -> Draft {
    let title = join(&base.title, &heard.title);
    Draft { title, ..over_it(base, heard) }
}

/// `top` đè lên `under`. Điều gì `top` bỏ trống thì giữ của `under`.
fn over_it(under: &Draft, top: Draft) -> Draft {
    let under = under.clone();
    let placed = top.folder.is_some() || top.section.is_some();
    let leveled = top.priority != Priority::None || top.effort.is_some();
    let mut tags = under.tags;
    for tag in top.tags {
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    Draft {
        title: if top.title.trim().is_empty() { under.title } else { top.title },
        folder: if placed { top.folder } else { under.folder },
        section: if placed { top.section } else { under.section },
        priority: if top.priority == Priority::None { under.priority } else { top.priority },
        effort: top.effort.or(under.effort),
        // Chỗ đứng trên priority matrix đi theo mức cũ, nên có mức mới thì bỏ.
        spot: if leveled { top.spot } else { under.spot },
        plan: top.plan.or(under.plan),
        until: if top.time.is_some() { top.until } else { under.until },
        time: top.time.or(under.time),
        deadline: top.deadline.or(under.deadline),
        repeat: top.repeat.or(under.repeat),
        remind: top.remind.or(under.remind),
        skill: top.skill.or(under.skill),
        tags,
        note: under.note,
        parent: under.parent,
        form: under.form,
        hue: under.hue,
        count: under.count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Option<Plan> {
        Some(Plan::on(text.parse().unwrap()))
    }

    #[test]
    fn what_was_said_joins_what_was_typed() {
        let typed = Draft { title: "Gọi".into(), note: "số ở sổ tay".into(), priority: Priority::High, tags: vec!["a".into()], ..Draft::default() };
        let heard = Draft { title: "khách".into(), plan: day("2026-12-27"), time: Some(900), tags: vec!["a".into(), "b".into()], ..Draft::default() };
        let got = lay(&typed, heard.clone());
        let want = Draft { title: "Gọi khách".into(), tags: vec!["a".into(), "b".into()], plan: heard.plan, time: heard.time, ..typed };
        assert_eq!(got, want);
    }

    #[test]
    fn what_is_not_said_stays_as_it_was() {
        let first = Draft { title: "Gọi khách mai".into(), folder: Some("viec".into()), plan: day("2026-12-27"), time: Some(900), until: Some(960), ..Draft::default() };
        let second = Draft { title: "Gọi khách".into(), priority: Priority::Medium, ..Draft::default() };
        let got = over_it(&first, second);
        assert_eq!(got, Draft { title: "Gọi khách".into(), priority: Priority::Medium, ..first.clone() });
        // Giờ mới thì giờ kết thúc cũ không còn đúng. Nơi mới thì thay cả thư mục lẫn Section.
        let second = Draft { time: Some(600), section: Some("inbox-1".into()), ..Draft::default() };
        let got = over_it(&first, second);
        assert_eq!((got.time, got.until, got.folder, got.section), (Some(600), None, None, Some("inbox-1".into())));
    }

    /// "Mai 8 giờ pha cà phê 9 giờ họp", như app đã điền ngay lúc nói xong.
    fn two_jobs() -> (Spoken, Vec<Draft>) {
        let title = "Pha cà phê 9 giờ họp".to_owned();
        let draft = Draft { title, plan: day("2026-12-27"), ..Draft::default() };
        let job = |title: &str, time| Draft { title: title.into(), plan: day("2026-12-27"), time: Some(time), ..Draft::default() };
        (Spoken { draft, ..Spoken::default() }, vec![job("Pha cà phê", 480), job("Họp", 540)])
    }

    #[test]
    fn a_sentence_with_two_jobs_becomes_two_drafts() {
        let (spoken, tasks) = two_jobs();
        let got = spoken.finish(&spoken.draft, None, tasks.clone()).unwrap();
        assert_eq!(got, (tasks[0].clone(), vec![tasks[1].clone()]));
    }

    #[test]
    fn what_the_user_changed_meanwhile_is_kept() {
        let (spoken, tasks) = two_jobs();
        let now = Draft { plan: day("2026-12-30"), note: "ảnh".into(), priority: Priority::High, ..spoken.draft.clone() };
        let first = Draft { note: "loại đậm".into(), priority: Priority::Low, ..tasks[0].clone() };
        let (got, _) = spoken.finish(&now, None, vec![first]).unwrap();
        assert_eq!((got.title.as_str(), got.time), ("Pha cà phê", Some(480)));
        assert_eq!((got.plan, got.priority, got.note.as_str()), (day("2026-12-30"), Priority::High, "ảnh\n\nloại đậm"));
        // Vừa tự chọn nơi để thì nơi Zét nghe ra không đè lên.
        let first = Draft { folder: Some("viec".into()), ..tasks[0].clone() };
        let (got, _) = spoken.finish(&spoken.draft, Some(&Seat::default()), vec![first]).unwrap();
        assert_eq!(got.folder, None);
    }

    #[test]
    fn a_rewritten_or_erased_title_is_left_alone() {
        let (spoken, tasks) = two_jobs();
        let named = |title: &str| Draft { title: title.into(), ..spoken.draft.clone() };
        assert_eq!(spoken.finish(&named("Pha trà"), None, tasks.clone()), None);
        assert_eq!(spoken.finish(&named(" "), None, tasks[..1].to_vec()), None);
        assert_eq!(spoken.finish(&spoken.draft, None, vec![]), None);
        let (got, more) = spoken.finish(&named("Pha trà"), None, tasks[..1].to_vec()).unwrap();
        assert_eq!((got.title.as_str(), got.time, more.len()), ("Pha trà", Some(480), 0));
    }

    #[test]
    fn a_sentence_read_again_replaces_what_it_was_split_into() {
        let job = |title: &str, time| Draft { title: title.into(), time, ..Draft::default() };
        let (old, tea, call) = (job("Mua sữa", None), job("Pha trà", Some(480)), job("Gọi mẹ", None));
        let spoken = Spoken { kept: vec![old.clone()], more: vec![old.clone(), tea.clone(), call.clone()], ..Spoken::default() };
        // "à không, pha trà lúc 9 giờ", trong lúc người dùng đã bỏ "Gọi mẹ".
        let late = job("Pha trà", Some(540));
        let got = spoken.others(&[old.clone(), tea], vec![late.clone(), call]);
        assert_eq!(got, (vec![old], vec![late]));
    }

    #[test]
    fn an_hour_read_for_the_wrong_task_does_not_stay_on_the_board() {
        // Máy gán "9 giờ" cho task đầu, còn Zét biết giờ đó là của task sau.
        let sent = Draft { title: "Pha cà phê 9 giờ họp".into(), plan: day("2026-12-27"), time: Some(540), ..Draft::default() };
        let first = Draft { title: "Pha cà phê".into(), plan: day("2026-12-27"), ..Draft::default() };
        let was = Draft { plan: day("2026-12-28"), ..sent.clone() };
        let got = fill(&sent, first.clone(), &was, &was);
        assert_eq!((got.title.as_str(), got.time, got.plan), ("Pha cà phê", None, day("2026-12-28")));
        // Người dùng vừa đổi giờ trên bảng thì giờ đó ở lại.
        let now = Draft { time: Some(600), ..was.clone() };
        assert_eq!(fill(&sent, first, &was, &now).time, Some(600));
    }

    #[test]
    fn a_task_already_on_the_board_gets_only_what_is_missing() {
        let (_, tasks) = two_jobs();
        let task = Task { title: "Pha cà phê 9 giờ họp".into(), plan: day("2026-12-27"), ..Task::default() };
        let from = draft_of(&task);
        assert!(changes(&from, &from).is_empty());
        let want = [
            Edit::Title("Pha cà phê".into()),
            Edit::Plan(None),
            Edit::Plan(day("2026-12-27")),
            Edit::Time(Some(480), None),
            Edit::Repeat(None),
        ];
        assert_eq!(changes(&from, &merge(&from, &from, tasks[0].clone())), want);
    }
}
