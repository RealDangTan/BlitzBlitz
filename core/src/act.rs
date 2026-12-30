//! Mọi thứ người dùng làm được, và luật đi kèm.
//!
//! [`run`] nhận một [`Action`], áp luật rồi ghi vào sổ cái. Một Action luôn là một lần hoàn tác, kể cả khi nó
//! đụng tới nhiều bản ghi.

use crate::t;
use crate::ask;
use crate::blocks;
use crate::coins;
use crate::data::{Data, Kind, ME, Record};
use crate::flow::Flow;
use crate::habits;
use crate::id::{self, Ctx};
use crate::lang::Lang;
use crate::ledger::{Change, Commit, Ledger, Write};
use crate::list::{self, Group, Order, Place, Sort, View};
use crate::model::*;
use crate::note::{self, LineKind};
use crate::nudge;
use crate::progress;
use crate::remind::{Reminder, What};
use crate::rewards;
use crate::rules::*;
use crate::samples;
use crate::scene::Scene;
use crate::time::*;
use crate::today;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Một việc sắp được thêm. Chỉ `title` là bắt buộc.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub title: String,
    pub note: String,
    pub folder: Option<Id>,
    pub section: Option<Id>,
    pub parent: Option<Id>,
    pub priority: Priority,
    /// `None` là chưa chọn: đi theo giờ trên lịch, chưa có giờ kết thúc thì lấy mặc định 15 phút.
    pub effort: Option<Effort>,
    pub plan: Option<Plan>,
    pub time: Option<Minute>,
    pub until: Option<Minute>,
    pub deadline: Option<Day>,
    pub repeat: Option<Repeat>,
    pub remind: Option<Remind>,
    pub tags: Vec<Id>,
    pub skill: Option<Id>,
    pub spot: Option<Spot>,
    /// Sub-task thì luôn là việc.
    pub form: Form,
    pub hue: Option<Hue>,
    /// Trống mà `form` là đếm ngày thì đếm tới `plan`, hoặc từ hôm nay.
    pub count: Option<Box<Count>>,
}

impl Draft {
    /// Effort biết chắc: đã chọn, hoặc đọc ra từ giờ. Cùng luật với [`Task::known_effort`].
    pub fn known_effort(&self) -> Option<Effort> {
        self.effort.or_else(|| Effort::of_hours((self.time, self.until)))
    }

    /// Đặt hình tròn trên priority matrix nhỏ. Cùng luật với [`Task::on_map`].
    pub fn put_on_map(&mut self, priority: Priority, effort: Effort, spot: Spot) {
        if self.known_effort() != Some(effort) {
            self.effort = Some(effort);
        }
        (self.priority, self.spot) = (priority, Some(spot));
    }
}

impl Task {
    /// Cần sửa gì khi chấm trên priority matrix được đặt ở `spot`. Chỉ dời lên xuống thì Effort không thành mức chọn tay,
    /// để nó còn đi theo giờ trên lịch.
    pub fn on_map(&self, priority: Priority, effort: Effort, spot: Spot) -> Vec<Edit> {
        let sized = (self.known_effort() != Some(effort)).then_some(Edit::Effort(effort));
        [Edit::Priority(priority), Edit::Spot(Some(spot))].into_iter().chain(sized).collect()
    }
}

/// Một chỗ sửa trên Task. Gửi nhiều chỗ một lượt được.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edit {
    Title(String),
    /// Mô tả Markdown. Các dòng Sub-task được đối chiếu với bản ghi.
    Note(String),
    Priority(Priority),
    Effort(Effort),
    Plan(Option<Plan>),
    /// Giờ bắt đầu và giờ kết thúc.
    Time(Option<Minute>, Option<Minute>),
    Deadline(Option<Day>),
    Repeat(Option<Repeat>),
    Remind(Option<Remind>),
    Tags(Vec<Id>),
    Skill(Option<Id>),
    Place { folder: Option<Id>, section: Option<Id> },
    /// Chỗ đứng trên priority matrix. Priority và Effort đi kèm do nơi gọi tính từ chỗ đứng.
    Spot(Option<Spot>),
    NextFrom(String),
    /// Đổi giữa việc, ghi chú và đếm ngày. Mọi thứ khác giữ nguyên, chỉ việc đã xong thì mở lại.
    Form(Form),
    /// Màu giấy của ghi chú, màu nền của đếm ngày.
    Hue(Option<Hue>),
    /// Sửa phần đếm ngày. Chưa phải đếm ngày thì thành đếm ngày.
    Count(Count),
    /// Nhắc to.
    Loud(bool),
}

/// Các lựa chọn của nút Báo lại trên thẻ nhắc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Later {
    /// 5 phút nữa.
    Moment,
    /// 10 phút nữa.
    Soon,
    Hour,
    Evening,
    Tomorrow,
}

impl Later {
    /// Nhắc lại lúc nào.
    pub fn at(self, prefs: &Prefs, clock: &Clock) -> Millis {
        let evening = clock.at(clock.today(), prefs.evening as Minute * 60);
        match self {
            Later::Moment => clock.now + 5 * MINUTE_MS,
            Later::Soon => clock.now + 10 * MINUTE_MS,
            Later::Evening if evening > clock.now => evening,
            // Đã quá giờ "tối nay" thì dời thêm một tiếng.
            Later::Hour | Later::Evening => clock.now + HOUR_MS,
            Later::Tomorrow => clock.at(add_days(clock.today(), 1), prefs.morning as Minute * 60),
        }
    }
}

/// Cách trả lời câu hỏi "Còn muốn làm việc này không?".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Thaw {
    /// "Làm thử 15 phút": một Sub-task 15 phút cho hôm nay.
    Try,
    /// "Cắt nhỏ": không ghi gì ngoài việc đã hỏi, giao diện mở bảng chi tiết.
    Split,
    /// "Làm hôm nay": đặt lại ngày định làm là hôm nay.
    Today,
    Someday,
    Drop,
    Skip,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    // ---- Task
    Add(Draft),
    Edit { ids: Vec<Id>, edits: Vec<Edit> },
    /// Xếp một việc vào ngay trước `before`, hoặc xuống cuối khi `before` là `None`, ở nơi đang xem. Nơi đó chưa
    /// "Tự kéo" thì giữ nguyên thứ tự đang thấy rồi chuyển sang tự kéo.
    Reorder { id: Id, before: Option<Id>, place: Place, group: Group },
    /// Đổi cách sắp xếp ở nơi đang xem. Sang "Tự kéo" thì chưa việc nào đổi chỗ. Trong All là đổi cho mọi Task folder.
    SortBy { place: Place, group: Group, sort: Sort },
    /// Xếp một Section vào ngay trước `before` ở cùng nơi, hoặc xuống cuối khi `before` là `None`.
    ReorderSection { id: Id, before: Option<Id> },
    /// Xếp lại Task folder, thư mục board, board trong một thư mục hoặc Project đúng theo dãy này. `ids` là cả dãy đang
    /// thấy, nên một chỗ đang xếp theo tên cũng kéo được mà những thứ khác vẫn đứng yên.
    Arrange { kind: Kind, ids: Vec<Id> },
    /// Tick. `on` là ngày đã làm, khi ghi muộn.
    Done { id: Id, on: Option<Day> },
    Undone { id: Id },
    Someday { ids: Vec<Id> },
    Drop { ids: Vec<Id> },
    /// Lấy lại một việc Someday hoặc Dropped.
    Reopen { id: Id },
    /// "Báo lại" ở thẻ nhắc của một Task hay một Habit.
    Snooze { id: Id, to: Later },
    /// Lời nhắc này đã được trả lời hoặc đóng, nên máy nào còn hiện nó thì cất đi.
    Heard(Reminder),
    Pick { task: Id, day: Day },
    Unpick { task: Id, day: Day },
    /// Xếp lại các Pick của một ngày.
    OrderPicks { day: Day, tasks: Vec<Id> },
    /// "Tất cả sang hôm nay" cho các việc từ hôm trước.
    CarryAll,

    // ---- Habit
    Press { habit: Id, amount: Amount, on: Option<Day> },
    /// Đổi mức của lần vừa nhấn.
    Amount { completion: Id, amount: Amount },
    /// Bỏ lần nhấn gần nhất trong một ngày.
    Unpress { habit: Id, day: Day },
    Rest { habit: Id, day: Day, on: bool },
    /// Kể lại một ngày làm Habit, hoặc sửa lời đã kể. Không chọn sức và không viết gì thì bỏ lời kể của ngày đó.
    Log { habit: Id, day: Day, feel: u8, text: String },
    /// Trả lời "Bạn có làm việc này mà không cần nghĩ không?".
    Settle { habit: Id, yes: bool },
    /// Đưa một Habit đã thành nếp về lại màn Habit.
    Unsettle { habit: Id },
    /// Thẻ nhắc của Habit vừa hiện, lúc `at`.
    Nudged { habit: Id, at: Millis },
    /// Bật lại lời nhắc đang thôi hiện.
    NudgeAgain { habit: Id },
    /// Weekly review đã hỏi "Đổi sang lúc nào?", kể cả khi người dùng bỏ qua.
    NudgeAsked { habit: Id },

    // ---- Câu hỏi của app
    /// Ghi Result. Để trống `text` là bỏ qua câu hỏi.
    Answer { completion: Id, question: String, text: String, cv: bool },
    /// Trả lời câu hỏi lại sau 21 ngày, cho một Result.
    AnswerAgain { outcome: Id, text: String },
    Thaw { task: Id, how: Thaw },
    CloseProject { id: Id },
    /// Khép ngày. `skipped` là đóng câu hỏi lại mà không trả lời.
    CloseDay { skipped: bool },

    // ---- Pomodoro
    /// Bắt đầu một lượt làm. `minutes` là độ dài vừa chọn, và được nhớ cho các lượt sau. Để trống thì theo độ dài đã nhớ.
    PomoStart { task: Option<Id>, minutes: Option<u16> },
    /// Đổi việc của lượt đang mở. `None` là không gắn việc nào.
    PomoTask { task: Option<Id> },
    PomoPause,
    PomoResume,
    /// Bỏ lượt này, sang giờ nghỉ hoặc lượt làm kế tiếp.
    PomoNext,
    PomoStop,
    /// Bắt đầu đếm xuôi. Muốn nghỉ thì [`Action::PomoNext`], giờ nghỉ dài theo lúc đã làm.
    FlowStart { task: Option<Id> },

    // ---- Widget trên desktop
    /// Chồng việc bị ngắt.
    Pile(Piling),
    /// Ý chợt nghĩ ra, và nhật ký công việc.
    Jot(Jot),
    /// Hũ quà.
    Jar(Saving),
    /// Flashcard.
    Deck(Dealing),

    // ---- Board và ghi chú dán
    /// Đưa một board hay một thư mục board lên cloud, hoặc để nó chỉ ở máy này. Thư mục thì kéo theo mọi board trong đó.
    Cloud { kind: Kind, id: Id, on: bool },
    /// Vẽ một sơ đồ vào chỗ trống của `board`, hoặc lên một board mới. Chỉ thêm món, không đụng món nào đang có.
    Draw { flow: Flow, board: Option<Id> },
    /// Đặt cả một hình đã có chỗ đứng (ghi chú, chữ, hình, khung) vào chỗ trống của `board`, hoặc lên một board mới. Cũng
    /// chỉ thêm món.
    Stage { scene: Scene, board: Option<Id> },
    /// Viết chữ mới vào những món đang có trên `board`: id của món, và toàn bộ chữ mới. Món vừa bị xóa thì bỏ qua.
    Rewrite { board: Id, texts: Vec<(Id, String)> },
    /// Biến các ghi chú trên Board thành Task, mỗi ghi chú một Task.
    NotesToTasks { items: Vec<Id> },
    StickyToTask { id: Id },

    // ---- Xóa và lấy lại
    /// Cho vào Thùng rác.
    Trash { kind: Kind, id: Id },
    Restore { kind: Kind, id: Id },
    EmptyTrash,
    /// Xóa hẳn những thứ không qua Thùng rác: tag, sở thích, món trên Board, ghim...
    Remove { items: Vec<(Kind, Id)> },

    // ---- Lần đầu mở app
    /// `lang` là `None` khi máy vừa nối với máy khác: ngôn ngữ nằm trong dữ liệu đang về, đừng đè lên.
    Welcome { name: String, face: String, hue: Hue, photo: Option<Id>, samples: bool, lang: Option<Lang> },
    KeepSamples,
    ClearSamples,

    // ---- Main của Profile
    /// Viết và xếp các khối, nối sở thích với Habit, chọn Result để hiện.
    Main(MainEdit),

    /// Tìm ra một thành tích bí mật, chọn thành tích để khoe.
    Win(Winning),

    // ---- Đảo nhỏ và Shop
    Isle(Play),

    // ---- Chung
    /// Ghi trọn những bản ghi không có luật riêng: thư mục, Section, tag, Skill, Habit, món trên Board, cài đặt...
    /// Bản ghi mới thì để `id` trống.
    Save(Vec<Record>),
    /// Việc dọn dẹp khi mở app và khi sang ngày mới.
    Roll,
    Many(Vec<Action>),
}

impl Reply {
    /// Phần thưởng để nối sau câu báo xong việc: ". +40 XP, vì 1 tiếng. +4 xu. Lên Level 9". Trống khi không có gì.
    pub fn reward(&self) -> String {
        let gains = self.gains.iter().map(|(xp, why)| format!("+{xp} XP, {why}")).collect::<Vec<_>>().join(", ");
        let gains = if gains.is_empty() { gains } else { format!(". {gains}") };
        let coins = if self.coins > 0 { t!(". +{} xu", self.coins) } else { String::new() };
        gains + &coins + &self.news()
    }

    /// Tin vui để nối sau câu báo: ". Lên Level 9, nhận Cà vạt, 140 xu. Thành tích mới: Mười giờ". Trống khi không có gì.
    pub fn news(&self) -> String {
        let gifts = self.gifts.join(", ");
        let level = match self.level_up {
            None => String::new(),
            Some(n) if gifts.is_empty() => t!(". Lên Level {n}", n),
            Some(n) => t!(". Lên Level {n}, nhận {gifts}", n, gifts),
        };
        let wins = self.wins.join(", ");
        if wins.is_empty() { level } else { level + &t!(". Thành tích mới: {wins}", wins) }
    }
}

/// Điều giao diện cần biết sau một Action.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reply {
    /// Đưa lại số này để hoàn tác. Trống khi không có gì đổi.
    pub batch: Id,
    /// Những bản ghi vừa được tạo, theo thứ tự.
    pub made: Vec<Id>,
    /// Mỗi sơ đồ vừa vẽ: nằm trên board nào, và khung của nó là món nào. Viết lại chữ trên một board thì là món đầu tiên
    /// vừa đổi.
    pub drawn: Vec<(Id, Id)>,
    /// XP vừa có và lý do, để nói "+40 XP, vì 1 tiếng".
    pub gains: Vec<(i64, String)>,
    /// Xu vừa có nhờ xong việc. Hộp xu của Level thì nằm trong `gifts`.
    pub coins: i64,
    /// Vừa lên Level này.
    pub level_up: Option<i64>,
    /// Tên những món quà mà các Level vừa lên mở ra, xem [`crate::rewards`].
    pub gifts: Vec<String>,
    /// Tên những thành tích vừa đạt.
    pub wins: Vec<String>,
    /// Lượt kế tiếp của Repeating task vừa xong.
    pub next: Option<Day>,
    /// Việc này vừa bị dời lần thứ ba và app được phép hỏi.
    pub cold: Option<Id>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
pub enum Refused {
    #[error("{}", t!("Việc này cần có tên"))]
    NoTitle,
    #[error("{}", t!("Đặt tên trước đã nhé"))]
    NoName,
    #[error("{}", t!("Main đã đủ {RESULTS_ON_MAIN} kết quả. Gỡ bớt một cái rồi bật lại nhé", RESULTS_ON_MAIN))]
    MainFull,
    #[error("{}", t!("Kệ trên Main đã đủ. Chọn một cái để thay nhé"))]
    ShelfFull,
    #[error("{}", t!("Không tìm thấy, có thể nó vừa bị xóa ở máy khác"))]
    Missing,
    #[error("{}", t!("Hôm đó đã có đủ {PICKS_A_DAY} việc trọng tâm", PICKS_A_DAY))]
    PicksFull,
    #[error("{}", t!("Cần giữ lại ít nhất một thư mục board"))]
    LastBoardFolder,
    #[error("{}", t!("Sơ đồ này chưa có bước nào để vẽ"))]
    NothingToDraw,
    #[error("{}", t!("Chưa đủ năng lượng. Lúc nào có thì làm tiếp."))]
    NoEnergy,
    #[error("{}", t!("Chưa đủ xu. Giá để nguyên cho bạn."))]
    NoCoins,
    #[error("{}", t!("Nó lắc đầu. Để lúc khác nhé."))]
    NotNow,
    /// Nơi gọi đang nhìn một hòn đảo cũ: ổ vừa có trứng, đội vừa đi mất.
    #[error("{}", t!("Đảo vừa đổi khác rồi, bạn xem lại nhé"))]
    IsleMoved,
}

/// Áp một Action. Khi bị từ chối thì không có gì được ghi.
pub fn run(ledger: &mut Ledger, ctx: &mut Ctx, action: Action) -> Result<(Commit, Reply), Refused> {
    let batch = ctx.id();
    let now = ctx.clock.now;
    let before = progress::level(ledger.data()).level;
    let mut out = Run { ledger, ctx, batch: batch.clone(), commit: Commit::default(), reply: Reply::default(), dones: vec![] };
    let rolling = action == Action::Roll;
    if let Err(no) = out.act(action) {
        let changes = std::mem::take(&mut out.commit.changes);
        out.ledger.undo(now, batch, &changes);
        return Err(no);
    }
    out.notice(rolling);
    let Run { commit, mut reply, dones, ledger, .. } = out;
    if !dones.is_empty() {
        reply.coins = coins::gained(ledger.data(), &dones);
    }
    for id in dones {
        reply.gains.extend(progress::gain_of(ledger.data(), &id).into_iter().map(|(xp, why)| (xp, why.label())));
    }
    let after = progress::level(ledger.data()).level;
    if after > before {
        reply.level_up = Some(after);
        reply.gifts = rewards::told(before, after);
    }
    if !commit.changes.is_empty() {
        reply.batch = batch;
    }
    Ok((commit, reply))
}

/// Hoàn tác một thao tác. Trả về Commit mới, và hoàn tác Commit đó nghĩa là làm lại.
pub fn undo(ledger: &mut Ledger, ctx: &mut Ctx, changes: &[Change]) -> Commit {
    let batch = ctx.id();
    ledger.undo(ctx.clock.now, batch, changes)
}

struct Run<'a> {
    ledger: &'a mut Ledger,
    ctx: &'a mut Ctx,
    batch: Id,
    commit: Commit,
    reply: Reply,
    /// Các Completion vừa tạo, để tính XP một lần ở cuối.
    dones: Vec<Id>,
}

impl Run<'_> {
    fn data(&self) -> &Data {
        self.ledger.data()
    }

    fn now(&self) -> Millis {
        self.ctx.clock.now
    }

    fn today(&self) -> Day {
        self.ctx.clock.today()
    }

    fn write(&mut self, writes: Vec<Write>) {
        let now = self.now();
        let more = self.ledger.commit(now, self.batch.clone(), writes);
        self.took(more);
    }

    fn took(&mut self, more: Commit) {
        self.commit.batch = more.batch;
        self.commit.changes.extend(more.changes);
        for t in more.touched {
            self.commit.touched.retain(|old| old.kind != t.kind || old.id != t.id);
            self.commit.touched.push(t);
        }
    }

    fn put(&mut self, r: impl Into<Record>) {
        self.write(vec![Write::put(r)]);
    }

    fn gone(&mut self, kind: Kind, id: impl Into<Id>) {
        self.write(vec![Write::Gone(kind, id.into())]);
    }

    fn task(&self, id: &str) -> Result<Task, Refused> {
        self.data().tasks.get(id).cloned().ok_or(Refused::Missing)
    }

    fn habit(&self, id: &str) -> Result<Habit, Refused> {
        self.data().habits.get(id).cloned().ok_or(Refused::Missing)
    }

    fn act(&mut self, action: Action) -> Result<(), Refused> {
        match action {
            Action::Many(all) => all.into_iter().try_for_each(|a| self.act(a)),
            Action::Add(draft) => self.add(draft).map(|_| ()),
            Action::Edit { ids, edits } => ids.iter().try_for_each(|id| self.edit(id, &edits)),
            Action::Reorder { id, before, place, group } => self.reorder(&id, before.as_deref(), &place, group),
            Action::SortBy { place, group, sort } => {
                self.sort_by(&place, group, sort);
                Ok(())
            }
            Action::ReorderSection { id, before } => self.reorder_section(&id, before.as_deref()),
            Action::Arrange { kind, ids } => {
                self.arrange(kind, &ids);
                Ok(())
            }
            Action::Done { id, on } => self.done(&id, on),
            Action::Undone { id } => self.undone(&id),
            Action::Someday { ids } => ids.iter().try_for_each(|id| self.someday(id)),
            Action::Drop { ids } => ids.iter().try_for_each(|id| self.drop_task(id)),
            Action::Reopen { id } => {
                let mut t = self.task(&id)?;
                t.status = Status::Open;
                self.touch(t);
                Ok(())
            }
            Action::Snooze { id, to } => self.snooze(&id, to),
            Action::Heard(r) => {
                self.heard(&r);
                Ok(())
            }
            Action::Pick { task, day } => self.pick(&task, day),
            Action::Unpick { task, day } => {
                self.gone(Kind::Pick, pick_id(&task, day));
                Ok(())
            }
            Action::OrderPicks { day, tasks } => {
                for (i, task) in tasks.iter().enumerate() {
                    if let Some(p) = self.data().picks.get(&pick_id(task, day)).cloned() {
                        self.put(Pick { order: i as f64, ..p });
                    }
                }
                Ok(())
            }
            Action::CarryAll => {
                let day = self.today();
                let ids: Vec<Id> = today::today(self.data(), &self.ctx.clock).carried.into_iter().map(|t| t.id).collect();
                ids.iter().try_for_each(|id| self.edit(id, &[Edit::Plan(Some(Plan::on(day)))]))
            }
            Action::Press { habit, amount, on } => self.press(&habit, amount, on),
            Action::Amount { completion, amount } => {
                let c = self.data().completions.get(&completion).cloned().ok_or(Refused::Missing)?;
                self.put(Completion { amount, ..c });
                Ok(())
            }
            Action::Unpress { habit, day } => {
                let last = habits::presses(self.data(), &habit).filter(|c| c.day == day).max_by_key(|c| c.at);
                let id = last.map(|c| c.id.clone()).ok_or(Refused::Missing)?;
                self.gone(Kind::Completion, id);
                Ok(())
            }
            Action::Rest { habit, day, on } => {
                let id = habits::rest_id(&habit, day);
                if on {
                    let created = Some(self.now());
                    self.put(RestDay { id, created, habit, day });
                } else {
                    self.gone(Kind::RestDay, id);
                }
                Ok(())
            }
            Action::Log { habit, day, feel, text } => {
                self.habit(&habit)?;
                let id = habits::log_id(&habit, day);
                let text = text.trim().to_owned();
                if feel == 0 && text.is_empty() {
                    if self.data().habit_logs.contains_key(&id) {
                        self.gone(Kind::HabitLog, id);
                    }
                } else {
                    let created = self.data().habit_logs.get(&id).and_then(|l| l.created).or(Some(self.now()));
                    self.put(HabitLog { id, created, habit, day, feel: feel.min(FEELS), text });
                }
                Ok(())
            }
            Action::Settle { habit, yes } => {
                let mut h = self.habit(&habit)?;
                h.settle_asked = habits::days_done(self.data(), &h, self.today());
                h.settled = yes.then(|| self.today());
                self.put(h);
                self.asked(AskKind::Settled, &habit, false);
                Ok(())
            }
            Action::Unsettle { habit } => {
                let h = self.habit(&habit)?;
                self.put(Habit { settled: None, ..h });
                Ok(())
            }
            Action::Nudged { habit, at } => {
                self.nudged(habit, at);
                Ok(())
            }
            Action::NudgeAgain { habit } => {
                let h = self.habit(&habit)?;
                self.put(Habit { cue_at: Some(self.now()), ..h });
                Ok(())
            }
            Action::NudgeAsked { habit } => {
                let h = self.habit(&habit)?;
                self.put(Habit { cue_asked: Some(self.now()), ..h });
                Ok(())
            }
            Action::Answer { completion, question, text, cv } => {
                let text = text.trim().to_owned();
                self.asked(AskKind::Result, &completion, text.is_empty());
                if !text.is_empty() {
                    let day = self.data().completions.get(&completion).map(|c| c.day);
                    let id = self.made();
                    let created = Some(self.now());
                    self.put(Outcome { id, created, completion: Some(completion), text, question, cv, day, ..Outcome::default() });
                }
                Ok(())
            }
            Action::AnswerAgain { outcome, text } => {
                let o = self.data().outcomes.get(&outcome).cloned().ok_or(Refused::Missing)?;
                self.asked(AskKind::Again, &outcome, text.trim().is_empty());
                self.put(Outcome { asked_again: true, later: text.trim().to_owned(), ..o });
                Ok(())
            }
            Action::Thaw { task, how } => self.thaw(&task, how),
            Action::CloseProject { id } => {
                let p = self.data().projects.get(&id).cloned().ok_or(Refused::Missing)?;
                let closed = Some(self.today());
                self.put(Project { closed, ..p });
                Ok(())
            }
            Action::PomoStart { task, minutes } => {
                if let Some(m) = minutes {
                    let prefs = self.data().prefs();
                    let created = prefs.created.or(Some(self.now()));
                    self.put(Prefs { created, pomo_work: m.clamp(POMO_LEAST, POMO_MOST), ..prefs });
                }
                self.pomo_start(PomoKind::Work, task)
            }
            Action::PomoTask { task } => {
                let p = self.data().pomo_now().cloned().ok_or(Refused::Missing)?;
                if let Some(id) = task.as_deref().filter(|_| p.kind.is_work()) {
                    let t = self.task(id)?;
                    self.touch(t);
                }
                self.put(Pomo { task, ..p });
                Ok(())
            }
            Action::PomoPause => {
                let p = self.data().pomo_now().cloned().ok_or(Refused::Missing)?;
                let left = p.ends.map_or(p.left, |e| (e - self.now()).max(0));
                self.put(Pomo { ends: None, left, ..p });
                Ok(())
            }
            Action::PomoResume => {
                let p = self.data().pomo_now().cloned().ok_or(Refused::Missing)?;
                let ends = Some(self.now() + p.left);
                self.put(Pomo { ends, ..p });
                Ok(())
            }
            Action::PomoNext => {
                let p = self.data().pomo_now().cloned().ok_or(Refused::Missing)?;
                let kind = after_pomo(&p);
                // Giờ nghỉ vẫn nhớ việc vừa làm, để hỏi đã xong chưa. Lượt làm mới thì không gắn với việc đã xong.
                let open = |id: &Id| self.data().tasks.get(id).is_some_and(|t| self.data().is_active(t));
                let task = p.task.clone().filter(|id| kind != PomoKind::Work || open(id));
                if p.kind == PomoKind::Flow {
                    let minutes = flow_rest(p.worked(self.now()));
                    return self.pomo_begin(kind, task, minutes);
                }
                self.pomo_start(kind, task)
            }
            Action::PomoStop => {
                self.pomo_end();
                Ok(())
            }
            Action::FlowStart { task } => self.pomo_begin(PomoKind::Flow, task, FLOW_MOST),
            Action::Pile(what) => self.piling(what),
            Action::Jot(what) => self.jot(what),
            Action::Jar(what) => self.saving(what),
            Action::Deck(what) => self.dealing(what),
            Action::CloseDay { skipped } => {
                self.asked(AskKind::Close, "", skipped);
                Ok(())
            }
            Action::Cloud { kind, id, on } => self.cloud(kind, &id, on),
            Action::Draw { flow, board } => self.draw(&flow, board.as_deref()),
            Action::Stage { scene, board } => self.stage(&scene, board.as_deref()),
            Action::Rewrite { board, texts } => self.rewrite(&board, texts),
            Action::NotesToTasks { items } => items.iter().try_for_each(|id| self.note_to_task(id)),
            Action::StickyToTask { id } => {
                let s = self.data().stickies.get(&id).cloned().ok_or(Refused::Missing)?;
                let task = self.add(draft_from_text(&s.text))?;
                self.put(Sticky { task: Some(task), ..s });
                Ok(())
            }
            Action::Trash { kind, id } => self.trash(kind, &id),
            Action::Restore { kind, id } => {
                let r = self.data().get(kind, &id).ok_or(Refused::Missing)?;
                self.put(with_trashed(r, None));
                self.sync_line(&id);
                Ok(())
            }
            Action::EmptyTrash => {
                self.purge(Millis::MAX);
                Ok(())
            }
            Action::Remove { items } => {
                self.write(items.into_iter().map(|(kind, id)| Write::Gone(kind, id)).collect());
                Ok(())
            }
            Action::Welcome { name, face, hue, photo, samples, lang } => {
                let me = Me { name, face, hue, photo, onboarded: Some(self.now()), samples_settled: !samples, ..self.data().me() };
                self.put(Me { id: ME.into(), created: me.created.or(Some(self.now())), ..me });
                if let Some(lang) = lang {
                    let prefs = self.data().prefs();
                    self.put_prefs(Prefs { lang, ..prefs });
                }
                if samples {
                    let clock = self.ctx.clock;
                    self.write(samples::first_day(&clock).into_iter().map(Write::put).collect());
                }
                Ok(())
            }
            Action::KeepSamples => {
                let me = self.data().me();
                self.put(Me { samples_settled: true, ..me });
                Ok(())
            }
            Action::ClearSamples => {
                let mine: Vec<Id> = self.data().tasks.values().filter(|t| t.sample && t.trashed.is_none()).map(|t| t.id.clone()).collect();
                let now = self.now();
                for id in mine {
                    let t = self.task(&id)?;
                    self.put(Task { trashed: Some(now), ..t });
                }
                let empty: Vec<Section> = self
                    .data()
                    .sections
                    .values()
                    .filter(|s| s.id.starts_with(samples::PREFIX) && s.trashed.is_none())
                    .filter(|s| !self.data().live_tasks().any(|t| self.data().section_of(t) == Some(&s.id)))
                    .cloned()
                    .collect();
                for s in empty {
                    self.put(Section { trashed: Some(now), ..s });
                }
                self.act(Action::KeepSamples)
            }
            Action::Main(what) => self.main_edit(what),
            Action::Win(what) => self.winning(what),
            Action::Isle(play) => self.play(play),
            Action::Save(records) => {
                let now = self.now();
                for mut r in records {
                    if r.id().is_empty() {
                        r.set_id(self.made());
                    }
                    if r.created().is_none() {
                        r.set_created(now);
                    }
                    if let Record::Habit(h) = &mut r
                        && self.data().habits.get(&h.id).is_some_and(|old| old.cue != h.cue)
                    {
                        h.cue_at = Some(now);
                    }
                    if let Record::Board(b) = &mut r {
                        let old = self.data().boards.get(&b.id);
                        // Board mới, bản nhân đôi hay board vừa đổi thư mục: thư mục đã lên cloud thì nó cũng lên.
                        if old.is_none_or(|old| old.folder != b.folder) {
                            let shared = self.data().board_folders.get(&b.folder).is_some_and(|f| f.cloud);
                            b.cloud = shared || old.is_some_and(|old| old.cloud);
                        }
                    }
                    self.write(vec![Write::Put(Box::new(r))]);
                }
                Ok(())
            }
            Action::Roll => self.roll(),
        }
    }

    fn made(&mut self) -> Id {
        let id = self.ctx.id();
        self.reply.made.push(id.clone());
        id
    }

    /// Ghi một Task và nhớ là vừa có người đụng tới nó.
    fn touch(&mut self, mut t: Task) {
        t.touched_at = Some(self.now());
        t.settle_effort();
        self.put(t);
    }

    // ---- Task

    fn add(&mut self, d: Draft) -> Result<Id, Refused> {
        let mut title = d.title.split_whitespace().collect::<Vec<_>>().join(" ");
        let form = if d.parent.is_some() { Form::Todo } else { d.form };
        if title.is_empty() {
            // Ghi chú vừa thả xuống bảng thì chưa có chữ nào.
            if form == Form::Todo {
                return Err(Refused::NoTitle);
            }
            title = form.label().into();
        }
        let id = self.made();
        let now = self.now();
        // Ảnh đứng xen với việc, nên việc mới phải ở trên cả ảnh.
        let (tasks, media) = (self.data().tasks.values().map(|t| t.order), self.data().memos.values().map(|m| m.order));
        let top = tasks.chain(media).fold(0.0, f64::min);
        let parent = d.parent.as_ref().and_then(|p| self.data().tasks.get(p)).cloned();
        let effort = d.known_effort().unwrap_or_default();
        let (folder, section) = match &parent {
            Some(p) => (p.folder.clone(), p.section.clone()),
            None => (d.folder, d.section),
        };
        let first = || d.plan.map_or(self.today(), |p| p.start);
        let count = (form == Form::Count).then(|| d.count.map_or_else(|| Count::on(first()), |c| *c));
        let plan = match count {
            // Ngày của đếm ngày nằm trong phần đếm.
            Some(_) => None,
            None => d.plan.or_else(|| (d.time.is_some() || d.repeat.is_some()).then(|| Plan::on(self.today()))),
        };
        let plan = self.timed(plan, d.time);
        self.put(Task {
            id: id.clone(),
            created: Some(now),
            title,
            folder,
            section,
            parent: d.parent,
            order: top - 1.0,
            priority: d.priority,
            effort,
            effort_chosen: d.effort.is_some(),
            plan,
            time: d.time,
            until: d.until.filter(|_| d.time.is_some()),
            deadline: d.deadline,
            repeat: d.repeat.filter(|_| plan.is_some()).map(|r| anchored(r, plan)),
            remind: d.remind,
            tags: d.tags,
            skill: d.skill,
            spot: d.spot,
            form,
            hue: d.hue,
            count,
            touched_at: Some(now),
            ..Task::default()
        });
        if !d.note.is_empty() {
            self.set_note(&id, &d.note)?;
        }
        self.sync_line(&id);
        Ok(id)
    }

    /// Ngày thật để ghi cho một việc có giờ, xem [`Clock::day_for`]. Đặt giờ hay đổi ngày đều qua đây, nên bấm cái nào
    /// trước cũng ra cùng một kết quả.
    fn timed(&self, plan: Option<Plan>, time: Option<Minute>) -> Option<Plan> {
        match (plan, time) {
            (Some(p), Some(m)) if p.start == p.end => Some(Plan::on(self.ctx.clock.day_for(p.start, m))),
            _ => plan,
        }
    }

    fn edit(&mut self, id: &str, edits: &[Edit]) -> Result<(), Refused> {
        for e in edits {
            let mut t = self.task(id)?;
            match e.clone() {
                Edit::Title(s) => {
                    let s = s.replace('\n', " ");
                    if s.trim().is_empty() {
                        return Err(Refused::NoTitle);
                    }
                    t.title = s.trim().to_owned();
                }
                Edit::Note(s) => {
                    self.set_note(id, &s)?;
                    continue;
                }
                Edit::Priority(p) => t.priority = p,
                Edit::Effort(e) => (t.effort, t.effort_chosen) = (e, true),
                Edit::Plan(asked) => {
                    // Lần dời tính theo ngày người dùng bấm: bấm "Hôm nay" mà phải ghi sang ngày lịch kế tiếp thì không
                    // phải là dời.
                    self.postpone(&t, asked);
                    // Cùng đợt còn đổi giờ thì để giờ mới quyết, vì giờ cũ sắp bỏ.
                    let retimed = edits.iter().any(|e| matches!(e, Edit::Time(Some(_), _)));
                    let plan = if retimed { asked } else { self.timed(asked, t.time) };
                    t.plan = plan;
                    t.snoozed = None;
                    match plan {
                        None => (t.time, t.until, t.repeat) = (None, None, None),
                        // giờ kết thúc chỉ có nghĩa trong một ngày
                        Some(p) if p.start != p.end => t.until = None,
                        Some(_) => {}
                    }
                    t.repeat = t.repeat.map(|r| anchored(Repeat { anchor: None, ..r }, plan));
                }
                Edit::Time(a, b) => {
                    // Đổi giờ bắt đầu mà không nói gì về giờ kết thúc thì giữ nguyên độ dài.
                    (t.time, t.until) = retime((t.time, t.until), (a, b));
                    t.plan = t.plan.or_else(|| a.filter(|_| t.form != Form::Count).map(|a| Plan::on(self.ctx.clock.next_day(a))));
                    t.snoozed = None;
                    let plan = self.timed(t.plan, a);
                    if plan != t.plan {
                        (t.plan, t.repeat) = (plan, t.repeat.map(|r| anchored(Repeat { anchor: None, ..r }, plan)));
                    }
                    // Giờ của một Sub-task chỉ để nhắc, nên vẫn nhắc dù cài đặt chung đang tắt.
                    if a.is_some() && t.is_sub() && t.remind.is_none() && self.data().prefs().lead.is_none() {
                        t.remind = Some(Remind::Before(0));
                    }
                }
                Edit::Deadline(d) => t.deadline = d,
                Edit::Repeat(r) => {
                    t.plan = t.plan.or_else(|| r.as_ref().map(|_| Plan::on(self.today())));
                    t.repeat = r.map(|r| anchored(r, t.plan));
                }
                Edit::Remind(r) => (t.remind, t.snoozed) = (r, None),
                Edit::Tags(tags) => t.tags = tags,
                Edit::Skill(s) => t.skill = s,
                Edit::Place { folder, section } => (t.folder, t.section) = (folder, section),
                Edit::Spot(s) => t.spot = s,
                Edit::NextFrom(s) => t.next_from = s,
                Edit::Hue(h) => t.hue = h,
                Edit::Loud(on) => t.loud = on,
                Edit::Form(form) => {
                    self.set_form(id, form)?;
                    continue;
                }
                Edit::Count(c) => {
                    self.set_count(id, c)?;
                    continue;
                }
            }
            // Chọn lại Effort ngay sau khi tick thì XP của lần đó tính theo mức mới.
            if let (Edit::Effort(effort), Some(c)) = (e, self.data().completions.get(&today::completion_id(id)).cloned()) {
                self.put(Completion { effort: *effort, effort_chosen: true, ..c });
                self.dones.push(today::completion_id(id));
            }
            let moved = matches!(e, Edit::Place { .. });
            let renamed = matches!(e, Edit::Title(_));
            let (folder, section) = (t.folder.clone(), t.section.clone());
            self.touch(t);
            if renamed {
                self.sync_line(id);
            }
            if moved {
                let subs: Vec<Task> = self.data().subs(id).cloned().collect();
                for s in subs {
                    self.put(Task { folder: folder.clone(), section: section.clone(), ..s });
                }
            }
        }
        self.reply.cold = self.reply.cold.take().or_else(|| {
            let t = self.data().tasks.get(id)?;
            let asks = edits.iter().any(|e| matches!(e, Edit::Plan(_))) && ask::is_cold_by_postpones(self.data(), t);
            (asks && ask::may_ask(self.data(), &self.ctx.clock, AskKind::Cold)).then(|| id.to_owned())
        });
        Ok(())
    }

    /// Dời là khi ngày cuối của Planned date bị đẩy muộn hơn.
    fn postpone(&mut self, t: &Task, to: Option<Plan>) {
        if let (Some(from), Some(to)) = (t.plan, to)
            && t.is_todo()
            && to.end > from.end
        {
            let id = self.ctx.id();
            self.put(Postpone { id, created: Some(self.now()), task: t.id.clone(), from: from.end, to: to.end });
        }
    }

    // ---- Thứ tự

    fn reorder(&mut self, id: &str, before: Option<&str>, place: &Place, group: Group) -> Result<(), Refused> {
        let data = self.data();
        let folder = match (data.tasks.get(id), data.memos.get(id)) {
            (Some(t), _) => data.folder_of(t),
            (None, Some(m)) => data.folder_of_memo(m),
            (None, None) => return Err(Refused::Missing),
        }
        .map(str::to_owned);
        let day = self.today();
        if *place == Place::Today && group == Group::Section && self.data().picks.contains_key(&pick_id(id, day)) {
            let tasks = today::picks_on(self.data(), day).into_iter().map(|p| p.task.clone()).collect();
            return self.act(Action::OrderPicks { day, tasks: moved(tasks, id, before) });
        }
        let place = place.order_home(group, folder.as_deref());
        let gathered = matches!(place, Place::All | Place::Today);
        // Ảnh không có mặt trong các danh sách gộp nhiều thư mục.
        if gathered && !self.data().tasks.contains_key(id) {
            return Err(Refused::Missing);
        }
        self.by_hand(&place, group);
        if gathered {
            let list = moved(self.gathered(&place, group), id, before);
            self.set_gathered(&place, list);
            return Ok(());
        }
        let mut rest = self.in_folder(&place);
        rest.retain(|x| x.0 != id);
        let at = rest.iter().position(|x| Some(x.0.as_str()) == before).unwrap_or(rest.len());
        match between(rest.iter().map(|x| x.1), at) {
            Some(order) => self.set_order(id, order),
            None => {
                rest.insert(at, (id.to_owned(), 0.0));
                self.number(rest);
            }
        }
        Ok(())
    }

    fn reorder_section(&mut self, id: &str, before: Option<&str>) -> Result<(), Refused> {
        let s = self.data().sections.get(id).filter(|s| s.trashed.is_none()).cloned().ok_or(Refused::Missing)?;
        let mut rest: Vec<Section> = self.data().sections_of(s.folder.as_deref()).into_iter().filter(|x| x.id != id).cloned().collect();
        let at = rest.iter().position(|x| Some(x.id.as_str()) == before).unwrap_or(rest.len());
        match between(rest.iter().map(|x| x.order), at) {
            Some(order) => self.put(Section { order, ..s }),
            None => {
                rest.insert(at, s);
                for (i, s) in rest.into_iter().enumerate() {
                    self.put(Section { order: i as f64, ..s });
                }
            }
        }
        Ok(())
    }

    fn arrange(&mut self, kind: Kind, ids: &[Id]) {
        for (i, id) in ids.iter().enumerate() {
            let (d, order) = (self.data(), i as f64);
            let r: Option<Record> = match kind {
                Kind::Folder => d.folders.get(id).cloned().map(|x| Folder { order, ..x }.into()),
                Kind::BoardFolder => d.board_folders.get(id).cloned().map(|x| BoardFolder { order, ..x }.into()),
                Kind::Board => d.boards.get(id).cloned().map(|x| Board { order, ..x }.into()),
                Kind::Project => d.projects.get(id).cloned().map(|x| Project { order, ..x }.into()),
                _ => None,
            };
            if let Some(r) = r {
                self.put(r);
            }
        }
    }

    fn sort_by(&mut self, place: &Place, group: Group, sort: Sort) {
        let folders = if *place == Place::All && group == Group::Section { list::folder_places(self.data()) } else { vec![] };
        for p in folders.iter().chain([place]) {
            if sort == Sort::Manual { self.by_hand(p, group) } else { self.set_sort(p, sort) }
        }
    }

    /// Chuyển một nơi sang "Tự kéo" mà không việc nào đổi chỗ.
    fn by_hand(&mut self, place: &Place, group: Group) {
        if list::sort_of(self.data(), place) == Sort::Manual {
            return;
        }
        if matches!(place, Place::All | Place::Today) {
            let seen = self.gathered(place, group);
            self.set_gathered(place, seen);
        } else {
            let seen = self.in_folder(place);
            self.number(seen);
        }
        self.set_sort(place, Sort::Manual);
    }

    /// Mọi thứ đang nằm trong Inbox hoặc một Task folder, theo thứ tự của nơi đó, kèm số thứ tự. Ghi chú, đếm ngày, ảnh và
    /// file đứng xen với việc nên cũng được xếp cùng.
    fn in_folder(&self, place: &Place) -> Vec<(Id, f64)> {
        let (data, order) = (self.data(), Order::of(self.data(), place));
        let here = |t: &&Task| t.is_listed() && t.parent.is_none() && data.folder_of(t) == place.folder();
        let mut tasks: Vec<&Task> = data.live_tasks().filter(here).collect();
        tasks.sort_by(|a, b| order.cmp(a, b));
        let all = list::with_media(data, place, tasks, data.media_of(place.folder()));
        all.iter().map(|x| (x.id().clone(), x.order())).collect()
    }

    /// Mọi việc ở Today hoặc All, theo thứ tự đang thấy.
    fn gathered(&self, place: &Place, group: Group) -> Vec<Id> {
        let (data, order) = (self.data(), Order::of(self.data(), place));
        let view = View { place: place.clone(), group, ..View::default() };
        let mut all: Vec<Task> = list::lanes(data, &self.ctx.clock, &view).into_iter().flat_map(|l| l.tasks).collect();
        if list::sort_of(data, place) == Sort::Manual {
            all.sort_by(|a, b| order.cmp(a, b));
        }
        all.into_iter().map(|t| t.id).collect()
    }

    fn set_gathered(&mut self, place: &Place, list: Vec<Id>) {
        let p = self.data().prefs();
        self.put_prefs(if *place == Place::Today { Prefs { today_order: list, ..p } } else { Prefs { all_order: list, ..p } });
    }

    fn number(&mut self, list: Vec<(Id, f64)>) {
        for (i, (id, _)) in list.iter().enumerate() {
            self.set_order(id, i as f64);
        }
    }

    fn set_order(&mut self, id: &str, order: f64) {
        if let Some(t) = self.data().tasks.get(id).cloned() {
            self.put(Task { order, ..t });
        } else if let Some(m) = self.data().memos.get(id).cloned() {
            self.put(Memo { order, ..m });
        }
    }

    fn set_sort(&mut self, place: &Place, sort: Sort) {
        if let Some(f) = place.folder().and_then(|id| self.data().folders.get(id)).cloned() {
            self.put(Folder { sort, ..f });
            return;
        }
        let p = self.data().prefs();
        match place {
            Place::Inbox => self.put_prefs(Prefs { inbox_sort: sort, ..p }),
            Place::Today => self.put_prefs(Prefs { today_sort: sort, ..p }),
            Place::All => self.put_prefs(Prefs { all_sort: sort, ..p }),
            _ => {}
        }
    }

    fn put_prefs(&mut self, p: Prefs) {
        let created = p.created.or(Some(self.now()));
        self.put(Prefs { created, ..p });
    }

    // ---- Tick

    fn done(&mut self, id: &str, on: Option<Day>) -> Result<(), Refused> {
        let t = self.task(id)?;
        if t.done_at.is_some() || !t.is_todo() {
            return Ok(());
        }
        let clock = self.ctx.clock;
        let day = on.unwrap_or(clock.today());
        let at = if day == clock.today() { clock.now } else { clock.at(day, 12 * 60) };
        let data = self.data();
        let then = |id: Option<&str>, name: Option<&String>| {
            id.zip(name).map(|(id, name)| Then { id: id.to_owned(), name: name.clone() })
        };
        let folder = data.folder_of(&t);
        // Việc mẹ đã xong thì Sub-task lặp cũng dừng: lượt mới của việc mẹ có bản riêng của nó.
        let over = t.parent.as_ref().and_then(|p| data.tasks.get(p)).is_some_and(|p| !data.is_shown(p));
        let c = Completion {
            id: today::completion_id(id),
            created: Some(clock.now),
            what: if t.is_sub() { Did::Sub } else { Did::Task },
            of: t.id.clone(),
            title: t.title.clone(),
            at,
            tz: clock.tz,
            day,
            effort: t.effort,
            effort_chosen: t.known_effort().is_some(),
            priority: t.priority,
            skill: then(t.skill.as_deref(), t.skill.as_ref().and_then(|s| data.skills.get(s)).map(|s| &s.name)),
            folder: then(folder, folder.and_then(|f| data.folders.get(f)).map(|f| &f.name)),
            project: data.project_of(&t).map(|p| Then { id: p.id.clone(), name: p.name.clone() }),
            sample: t.sample,
            ..Completion::default()
        };
        self.dones.push(c.id.clone());
        self.put(c);
        self.touch(Task { done_at: Some(at), snoozed: None, status: Status::Open, ..t.clone() });
        self.sync_line(id);
        if let Some(repeat) = t.repeat.clone().filter(|_| !over) {
            self.next_turn(&t, &repeat, day);
        }
        Ok(())
    }

    /// Tạo lượt kế tiếp. Lượt bị lỡ thì gộp lại, chỉ còn lượt gần nhất.
    fn next_turn(&mut self, t: &Task, repeat: &Repeat, done_on: Day) {
        let from = t.plan.map_or(done_on, |p| p.start);
        let start = repeat.latest(repeat.next(from), self.today());
        let shift = days_between(from, start);
        let id = id::turn(&t.id, start);
        let now = Some(self.now());
        let mut note = t.note.clone();
        let mut subs = Vec::new();
        let steps: Vec<&Task> = self.data().subs(&t.id).collect();
        for s in &steps {
            // Sub-task lặp đã tick thì chỉ lượt sau của nó đi tiếp.
            if steps.iter().any(|n| n.from.as_ref() == Some(&s.id)) {
                let own = format!(" ^{}", s.id);
                note = note.split('\n').filter(|l| !l.ends_with(&own)).collect::<Vec<_>>().join("\n");
                continue;
            }
            let sub = id::turn(&s.id, start);
            note = note.replace(&format!(" ^{}", s.id), &format!(" ^{sub}")).replace(
                &note::todo_line(None, true, &s.title, &sub),
                &note::todo_line(None, false, &s.title, &sub),
            );
            subs.push(Task {
                id: sub,
                created: now,
                parent: Some(id.clone()),
                done_at: None,
                snoozed: None,
                plan: s.plan.map(|p| shifted(p, shift)),
                deadline: s.deadline.map(|d| add_days(d, shift)),
                from: None,
                touched_at: now,
                ..(*s).clone()
            });
        }
        self.put(Task {
            id: id.clone(),
            created: now,
            note,
            plan: Some(t.plan.map_or(Plan::on(start), |p| shifted(p, shift))),
            deadline: t.deadline.map(|d| add_days(d, shift)),
            done_at: None,
            snoozed: None,
            from: Some(t.id.clone()),
            touched_at: now,
            asked_at: None,
            ..t.clone()
        });
        for s in subs {
            let id = s.id.clone();
            self.put(s);
            self.sync_line(&id);
        }
        self.sync_line(&id);
        self.reply.made.push(id);
        self.reply.next = Some(start);
    }

    fn undone(&mut self, id: &str) -> Result<(), Refused> {
        let t = self.task(id)?;
        self.gone(Kind::Completion, today::completion_id(id));
        // Lượt kế tiếp mà chưa ai đụng tới thì thôi, để không còn hai lượt cùng mở.
        let next: Vec<Id> = self
            .data()
            .tasks
            .values()
            .filter(|n| n.from.as_deref() == Some(id) && n.is_open() && n.touched_at == n.created)
            .map(|n| n.id.clone())
            .collect();
        for n in next {
            // Lượt sau của một Sub-task còn một dòng trong mô tả của việc mẹ: xóa để dòng ấy đi theo.
            if t.is_sub() {
                self.trash(Kind::Task, &n)?;
            }
            let subs: Vec<Id> = self.data().subs(&n).map(|s| s.id.clone()).collect();
            subs.into_iter().chain([n]).for_each(|id| self.gone(Kind::Task, id));
        }
        self.touch(Task { done_at: None, ..t });
        self.sync_line(id);
        Ok(())
    }

    // Ghi chú và đếm ngày luôn ở lại trên bảng, nên để sau, thôi hay chọn làm trọng tâm đều bỏ qua chúng. Không từ chối:
    // người dùng có thể đang chọn chung chúng với vài việc khác.

    fn someday(&mut self, id: &str) -> Result<(), Refused> {
        let t = self.task(id)?;
        if !t.is_todo() {
            return Ok(());
        }
        self.touch(Task { status: Status::Someday, plan: None, time: None, until: None, deadline: None, repeat: None, snoozed: None, ..t });
        Ok(())
    }

    fn drop_task(&mut self, id: &str) -> Result<(), Refused> {
        let t = self.task(id)?;
        if !t.is_todo() {
            return Ok(());
        }
        if let Some(repeat) = t.repeat.clone() {
            // Thôi một lượt thì lượt sau vẫn đến.
            let from = t.plan.map_or(self.today(), |p| p.start);
            self.next_turn(&t, &repeat, from);
        }
        self.touch(Task { status: Status::Dropped, snoozed: None, ..t });
        let subs: Vec<Task> = self.data().subs(id).filter(|s| s.is_open()).cloned().collect();
        for s in subs {
            self.put(Task { status: Status::Dropped, ..s });
        }
        Ok(())
    }

    fn snooze(&mut self, id: &str, to: Later) -> Result<(), Refused> {
        let at = to.at(&self.data().prefs(), &self.ctx.clock);
        let heard = Some(self.now());
        if let Some(h) = self.data().habits.get(id).cloned() {
            self.put(Habit { snoozed: Some(at), heard, ..h });
            return Ok(());
        }
        if to == Later::Tomorrow {
            let t = self.task(id)?;
            let day = add_days(self.today(), 1);
            // Dời lời nhắc của một đếm ngày thì ngày của nó vẫn vậy.
            if t.form != Form::Count {
                let long = t.plan.map_or(0, |p| p.days() - 1);
                self.edit(id, &[Edit::Plan(Some(Plan::span(day, add_days(day, long))))])?;
            }
        }
        let t = self.task(id)?;
        self.touch(Task { snoozed: Some(at), heard, ..t });
        Ok(())
    }

    /// Không tính là đụng tới việc đó, và trả lời muộn không xóa dấu của một lời nhắc mới hơn. Bản ghi vừa bị xóa ở máy
    /// khác thì bỏ qua.
    fn heard(&mut self, r: &Reminder) {
        let newer = |old: Option<Millis>| old.is_none_or(|old| old < r.at);
        match r.what {
            What::Task => {
                if let Some(t) = self.data().tasks.get(&r.id).filter(|t| newer(t.heard)).cloned() {
                    self.put(Task { heard: Some(r.at), ..t });
                }
            }
            What::Habit => {
                if let Some(h) = self.data().habits.get(&r.id).filter(|h| newer(h.heard)).cloned() {
                    self.put(Habit { heard: Some(r.at), ..h });
                }
            }
        }
    }

    fn pick(&mut self, task: &str, day: Day) -> Result<(), Refused> {
        let t = self.task(task)?;
        if !t.is_todo() {
            return Ok(());
        }
        let id = pick_id(task, day);
        let open = today::picks_on(self.data(), day)
            .iter()
            .filter(|p| p.id != id && self.data().tasks.get(&p.task).is_some_and(Task::is_open))
            .count();
        if open >= PICKS_A_DAY {
            return Err(Refused::PicksFull);
        }
        let last = today::picks_on(self.data(), day).last().map_or(0.0, |p| p.order + 1.0);
        self.put(Pick { id, created: Some(self.now()), task: task.to_owned(), day, order: last });
        if t.plan.is_none_or(|p| p.end < day) {
            self.edit(task, &[Edit::Plan(Some(Plan::on(day)))])?;
        } else {
            self.touch(t);
        }
        Ok(())
    }

    fn thaw(&mut self, id: &str, how: Thaw) -> Result<(), Refused> {
        let t = self.task(id)?;
        let asked_at = Some(self.now());
        self.put(Task { asked_at, ..t.clone() });
        self.asked(AskKind::Cold, id, how == Thaw::Skip);
        match how {
            Thaw::Try => {
                let plan = Some(Plan::on(self.today()));
                let title = t!("Làm thử 15 phút: {}", t.title);
                self.add(Draft { title, parent: Some(id.to_owned()), effort: Some(Effort::Quarter), plan, ..Draft::default() })?;
                Ok(())
            }
            Thaw::Today => self.edit(id, &[Edit::Plan(Some(Plan::on(self.today())))]),
            Thaw::Someday => self.someday(id),
            Thaw::Drop => self.drop_task(id),
            Thaw::Split | Thaw::Skip => Ok(()),
        }
    }

    fn asked(&mut self, kind: AskKind, about: &str, skipped: bool) {
        let id = self.ctx.id();
        self.put(Asked { id, created: Some(self.now()), kind, about: about.to_owned(), day: self.today(), skipped });
    }

    // ---- Mô tả và Sub-task

    /// Lưu mô tả và đối chiếu các dòng `- [ ]` với bản ghi Sub-task.
    fn set_note(&mut self, id: &str, text: &str) -> Result<(), Refused> {
        let t = self.task(id)?;
        let mut lines = note::parse(text);
        let mut seen: BTreeSet<Id> = BTreeSet::new();
        let mut ticks: Vec<(Id, bool)> = Vec::new();
        // Sub-task không có Sub-task con: trong mô tả của nó, dòng tick chỉ là chữ.
        let nested = t.is_sub();
        for (i, line) in lines.iter_mut().enumerate() {
            let LineKind::Todo { done, id: old } = line.kind.clone() else { continue };
            let title = line.body.trim().to_owned();
            if title.is_empty() || nested {
                continue;
            }
            let known = old.and_then(|s| self.data().tasks.get(&s)).filter(|s| s.parent.as_deref() == Some(id) && !seen.contains(&s.id)).cloned();
            let sub = match known {
                Some(s) => {
                    let new = Task { title: title.clone(), order: i as f64, trashed: None, ..s.clone() };
                    if new.title != s.title || new.trashed != s.trashed {
                        self.touch(new);
                    } else if new != s {
                        self.put(new);
                    }
                    s
                }
                None => {
                    let s = Task {
                        id: self.made(),
                        created: Some(self.now()),
                        title: title.clone(),
                        folder: t.folder.clone(),
                        section: t.section.clone(),
                        parent: Some(id.to_owned()),
                        order: i as f64,
                        touched_at: Some(self.now()),
                        sample: t.sample,
                        ..Task::default()
                    };
                    self.put(s.clone());
                    s
                }
            };
            seen.insert(sub.id.clone());
            *line = note::parse_line(&note::todo_line(Some(line), done, &title, &sub.id));
            if sub.done_at.is_some() != done {
                ticks.push((sub.id, done));
            }
        }
        let lost: Vec<Task> = self.data().subs(id).filter(|s| !seen.contains(&s.id)).cloned().collect();
        let now = self.now();
        for s in lost {
            self.put(Task { trashed: Some(now), ..s });
        }
        let note = lines.iter().map(note::Line::raw).collect::<Vec<_>>().join("\n");
        let t = self.task(id)?;
        if note != t.note {
            self.touch(Task { note, ..t });
        }
        // Tick sau khi trang đã lưu, vì Sub-task lặp còn thêm hoặc bớt dòng của lượt sau.
        for (sub, done) in ticks {
            if done { self.done(&sub, None)? } else { self.undone(&sub)? }
        }
        Ok(())
    }

    /// Sub-task đổi ở nơi khác (tick trên thẻ, đổi tên, xóa, lấy lại) thì sửa dòng của nó trong mô tả của việc mẹ.
    fn sync_line(&mut self, id: &str) {
        let Some(s) = self.data().tasks.get(id).cloned() else { return };
        let Some(parent) = s.parent.as_ref().and_then(|p| self.data().tasks.get(p)).cloned() else { return };
        let mut lines = note::parse(&parent.note);
        let mine = |l: &note::Line| matches!(&l.kind, LineKind::Todo { id: Some(x), .. } if *x == s.id);
        let at = lines.iter().position(mine);
        match (at, s.trashed.is_none()) {
            (Some(i), true) => {
                lines[i] = note::parse_line(&note::todo_line(Some(&lines[i]), s.done_at.is_some(), &s.title, &s.id));
            }
            (Some(i), false) => {
                lines.remove(i);
            }
            (None, true) => {
                // Lượt sau của Sub-task lặp đứng ngay dưới lượt trước.
                let before = lines.iter().position(|l| matches!(&l.kind, LineKind::Todo { id: Some(x), .. } if s.from.as_ref() == Some(x)));
                let line = note::parse_line(&note::todo_line(before.map(|i| &lines[i]), s.done_at.is_some(), &s.title, &s.id));
                let last = before.or_else(|| lines.iter().rposition(|l| matches!(l.kind, LineKind::Todo { .. })));
                if parent.note.is_empty() {
                    lines = vec![line];
                } else {
                    lines.insert(last.map_or(lines.len(), |i| i + 1), line);
                }
            }
            (None, false) => {}
        }
        let note = lines.iter().map(note::Line::raw).collect::<Vec<_>>().join("\n");
        if note != parent.note {
            self.touch(Task { note, ..parent });
        }
    }

    // ---- Habit

    fn press(&mut self, id: &str, amount: Amount, on: Option<Day>) -> Result<(), Refused> {
        let h = self.habit(id)?;
        let clock = self.ctx.clock;
        let day = on.unwrap_or(clock.today());
        let at = if day == clock.today() { clock.now } else { clock.at(day, 12 * 60) };
        let c = Completion {
            id: self.made(),
            created: Some(clock.now),
            what: Did::Habit,
            of: h.id.clone(),
            title: h.name.clone(),
            at,
            tz: clock.tz,
            day,
            amount,
            xp: h.xp,
            daily_goal: h.daily_goal,
            weekly_goal: h.weekly_goal,
            ..Completion::default()
        };
        self.dones.push(c.id.clone());
        self.put(c);
        if habits::is_rest(self.data(), id, day) {
            self.gone(Kind::RestDay, habits::rest_id(id, day));
        }
        Ok(())
    }

    /// Mỗi ngày nhớ một thẻ. Đổi giờ nhắc trong ngày rồi thẻ lại hiện thì nhớ thẻ sau. Habit đã bị xóa thì bỏ qua.
    fn nudged(&mut self, habit: Id, at: Millis) {
        let Some(since) = self.data().habits.get(&habit).map(|h| h.cue_at.unwrap_or(0)) else { return };
        let day = self.ctx.clock.day_of(at);
        let id = nudge::id(&habit, day);
        // Ghi hai lần cùng một thẻ thì lần sau không đổi gì.
        if self.data().nudges.get(&id).is_none_or(|old| old.at < since && since <= at) {
            self.put(Nudge { id, created: Some(self.now()), habit, day, at });
        }
    }

    // ---- Pomodoro

    /// Khép lượt đang mở. Hai máy cùng bấm lúc mất mạng thì có hai lượt mở: khép cả hai, không thì lượt cũ sống dậy
    /// ngay sau khi lượt mới xong và chuông kêu thêm lần nữa.
    fn pomo_end(&mut self) {
        let now = self.now();
        let open: Vec<Pomo> = self.data().pomos.values().filter(|p| p.ended.is_none()).cloned().collect();
        for p in open {
            let full = p.ends.is_some_and(|e| e <= now);
            self.put(Pomo { ended: Some(p.ends.map_or(now, |e| e.min(now))), full, ..p });
        }
    }

    fn pomo_start(&mut self, kind: PomoKind, task: Option<Id>) -> Result<(), Refused> {
        let prefs = self.data().prefs();
        let minutes = match kind {
            PomoKind::Work => prefs.pomo_work,
            PomoKind::Rest => prefs.pomo_rest,
            PomoKind::Long => prefs.pomo_long,
            PomoKind::Flow => FLOW_MOST,
        };
        self.pomo_begin(kind, task, minutes)
    }

    fn pomo_begin(&mut self, kind: PomoKind, task: Option<Id>, minutes: u16) -> Result<(), Refused> {
        let round = match self.data().pomo_now() {
            None => pomo_round(self.data(), &self.ctx.clock),
            Some(p) if kind.is_work() && !p.kind.is_work() => p.round % 4 + 1,
            Some(p) => p.round,
        };
        self.pomo_end();
        let length = minutes as i64 * MINUTE_MS;
        let id = self.made();
        let now = self.now();
        self.put(Pomo { id, created: Some(now), kind, task: task.clone(), round, length, ends: Some(now + length), left: length, ..Pomo::default() });
        if let Some(t) = task.and_then(|t| self.task(&t).ok()).filter(|_| kind.is_work()) {
            self.touch(t);
        }
        Ok(())
    }

    // ---- Board

    fn cloud(&mut self, kind: Kind, id: &str, on: bool) -> Result<(), Refused> {
        if kind == Kind::Board {
            let b = self.data().boards.get(id).cloned().ok_or(Refused::Missing)?;
            self.keep_local(&b.folder, on);
            self.put(Board { cloud: on, ..b });
            return Ok(());
        }
        let f = self.data().board_folders.get(id).cloned().ok_or(Refused::Missing)?;
        self.put(BoardFolder { cloud: on, ..f });
        let boards: Vec<Board> = self.data().boards_in(id).into_iter().cloned().collect();
        for b in boards {
            self.put(Board { cloud: on, ..b });
        }
        Ok(())
    }

    /// Thư mục có một board không lên cloud (`on` là `false`) thì thôi tự đưa cả thư mục lên.
    fn keep_local(&mut self, folder: &str, on: bool) {
        if let Some(f) = self.data().board_folders.get(folder).filter(|f| f.cloud && !on).cloned() {
            self.put(BoardFolder { cloud: false, ..f });
        }
    }

    fn note_to_task(&mut self, id: &str) -> Result<(), Refused> {
        let item = self.data().board_items.get(id).cloned().ok_or(Refused::Missing)?;
        let board = self.data().boards.get(&item.board);
        let folder = board.and_then(|b| self.data().folder_for(b)).map(|f| f.id.clone());
        let task = self.add(Draft { folder, ..draft_from_text(&item.text) })?;
        self.put(BoardItem { kind: ItemKind::Task, task: Some(task), ..item });
        Ok(())
    }

    // ---- Xóa

    fn trash(&mut self, kind: Kind, id: &str) -> Result<(), Refused> {
        let now = self.now();
        if kind == Kind::BoardFolder {
            let next = self.data().live_board_folders().into_iter().find(|f| f.id != id).map(|f| f.id.clone());
            let next = next.ok_or(Refused::LastBoardFolder)?;
            let boards: Vec<Board> = self.data().boards_in(id).into_iter().cloned().collect();
            for b in boards {
                // Người dùng xóa thư mục chứ không đưa board nào lên cloud, nên thư mục mới nhận nó đúng như nó đang là.
                self.keep_local(&next, b.cloud);
                self.put(Board { folder: next.clone(), ..b });
            }
        }
        if kind == Kind::Habit {
            // Habit khác đang lấy Habit này làm Cue thì giữ lại tên của nó bằng chữ.
            let name = self.habit(id)?.name.to_lowercase();
            let after: Vec<Habit> = self.data().habits.values().filter(|h| h.cue == Some(Cue::After(id.to_owned()))).cloned().collect();
            for h in after {
                self.put(Habit { cue: Some(Cue::Text(name.clone())), ..h });
            }
        }
        // Khối "Sở thích" có sẵn chưa có bản ghi cho tới khi người dùng đụng vào nó.
        let r = if kind == Kind::Block { self.block(id)?.into() } else { self.data().get(kind, id).ok_or(Refused::Missing)? };
        self.put(with_trashed(r, Some(now)));
        if kind == Kind::Task {
            self.sync_line(id);
        }
        Ok(())
    }

    /// Xóa hẳn những gì vào Thùng rác trước `until`.
    fn purge(&mut self, until: Millis) {
        let old = |at: Option<Millis>| at.is_some_and(|t| t < until);
        let mut gone: Vec<(Kind, Id)> = self
            .data()
            .records()
            .into_iter()
            .filter(|r| old(trashed_at(r)))
            .map(|r| (r.kind(), r.id().to_owned()))
            .collect();
        let extra: Vec<(Kind, Id)> = gone
            .iter()
            .flat_map(|(kind, id)| match kind {
                Kind::Task => self.data().tasks.values().filter(|t| t.parent.as_ref() == Some(id)).map(|t| (Kind::Task, t.id.clone())).collect(),
                Kind::Board => self.data().items_of(id).into_iter().map(|i| (Kind::BoardItem, i.id.clone())).collect(),
                Kind::Block => blocks::gone_with(self.data(), id).into_iter().map(|h| (Kind::Hobby, h.id.clone())).collect(),
                Kind::Habit => {
                    let logs = habits::logs(self.data(), id).into_iter().map(|l| (Kind::HabitLog, l.id.clone()));
                    let nudges = self.data().nudges.values().filter(|n| &n.habit == id).map(|n| (Kind::Nudge, n.id.clone()));
                    logs.chain(nudges).collect()
                }
                _ => vec![],
            })
            .collect();
        gone.extend(extra);
        gone.sort();
        gone.dedup();
        self.write(gone.into_iter().map(|(kind, id)| Write::Gone(kind, id)).collect());
    }

    // ---- Dọn dẹp

    fn roll(&mut self) -> Result<(), Refused> {
        let today = self.today();
        self.purge(self.now() - TRASH_DAYS * DAY_MS);
        self.adopt_memos();
        // Việc có từ trước khi app biết đọc Effort từ giờ trên lịch, hoặc đến từ một máy chưa cập nhật.
        let known = |t: &&Task| Effort::of_hours((t.time, t.until)).is_some();
        let timed: Vec<Task> = self.data().tasks.values().filter(known).cloned().collect();
        for mut t in timed {
            t.settle_effort();
            self.put(t);
        }
        let missed: Vec<Task> = self
            .data()
            .tasks
            .values()
            .filter(|t| t.is_listed() && t.form != Form::Count && t.repeat.is_some() && t.plan.is_some_and(|p| p.end < today))
            .cloned()
            .collect();
        for t in missed {
            let (Some(plan), Some(repeat)) = (t.plan, &t.repeat) else { continue };
            let shift = days_between(plan.start, repeat.latest(plan.start, today));
            if shift == 0 {
                continue;
            }
            // Hạn đã qua thì giữ, để hóa đơn chưa đóng không tự biến mất.
            let deadline = t.deadline.map(|d| if d < today { d } else { add_days(d, shift) });
            // Giờ nhắc đã lỡ của Sub-task đi cùng sang lượt mới. Sub-task có kiểu lặp riêng thì tự đi.
            let late = |s: &&Task| s.is_open() && s.repeat.is_none() && s.plan.is_some_and(|p| p.end < today);
            let subs: Vec<Task> = self.data().subs(&t.id).filter(late).cloned().collect();
            for s in subs {
                self.put(Task { plan: s.plan.map(|p| shifted(p, shift)), snoozed: None, ..s });
            }
            self.put(Task { plan: Some(shifted(plan, shift)), deadline, snoozed: None, ..t });
        }
        if self.data().pomo_now().is_some_and(|p| p.ends.is_some_and(|e| e < self.now() - HOUR_MS)) {
            self.pomo_end();
        }
        Ok(())
    }
}

/// Đưa `id` tới ngay trước `before`, hoặc xuống cuối.
fn moved(mut list: Vec<Id>, id: &str, before: Option<&str>) -> Vec<Id> {
    list.retain(|x| x != id);
    let at = list.iter().position(|x| Some(x.as_str()) == before).unwrap_or(list.len());
    list.insert(at, id.to_owned());
    list
}

/// Số thứ tự để đứng vào chỗ `at` giữa một dãy đã xếp. `None` khi hai bên bằng nhau hay đã sát quá, phải đánh số lại.
fn between(orders: impl Iterator<Item = f64>, at: usize) -> Option<f64> {
    let orders: Vec<f64> = orders.collect();
    let (prev, next) = (at.checked_sub(1).map(|i| orders[i]), orders.get(at).copied());
    let new = match (prev, next) {
        (None, None) => 0.0,
        (Some(p), None) => p + 1.0,
        (None, Some(n)) => n - 1.0,
        (Some(p), Some(n)) => (p + n) / 2.0,
    };
    (prev.is_none_or(|p| p < new) && next.is_none_or(|n| new < n)).then_some(new)
}

/// Lượt làm việc sắp tới là lượt thứ mấy, khi chưa có lượt nào đang chạy. Sang ngày mới thì đếm lại từ 1.
pub fn pomo_round(data: &Data, clock: &Clock) -> u8 {
    let last = data.pomos.values().filter(|p| p.ended.is_some_and(|e| clock.day_of(e) == clock.today())).max_by_key(|p| p.ended);
    match last {
        None => 1,
        Some(p) if p.kind.is_work() && !p.full => p.round,
        Some(p) => p.round % 4 + 1,
    }
}

/// Lượt đang chạy đã hết giờ chưa: vừa hết lượt gì, và phải làm gì tiếp. Hết giờ nghỉ thì đợi người dùng tự bắt đầu.
pub fn pomo_over(data: &Data, now: Millis) -> Option<(PomoKind, Action)> {
    let p = data.pomo_now().filter(|p| p.ends.is_some_and(|e| e <= now))?;
    Some((p.kind, if p.kind == PomoKind::Work { Action::PomoNext } else { Action::PomoStop }))
}

/// Bấm thêm hoặc bớt một nấc cho độ dài lượt làm.
pub fn pomo_step(now: u16, up: bool) -> u16 {
    let next = if up { now.saturating_add(POMO_STEP) } else { now.saturating_sub(POMO_STEP) };
    next.clamp(POMO_LEAST, POMO_MOST)
}

/// Sau lượt này là gì: làm xong thì nghỉ, lượt thứ tư thì nghỉ dài.
pub fn after_pomo(p: &Pomo) -> PomoKind {
    match p.kind {
        PomoKind::Work if p.round >= 4 => PomoKind::Long,
        PomoKind::Work | PomoKind::Flow => PomoKind::Rest,
        PomoKind::Rest | PomoKind::Long => PomoKind::Work,
    }
}

/// Đếm xuôi được chừng này thì nghỉ bao nhiêu phút: làm càng lâu nghỉ càng dài, trong một khoảng vừa phải.
pub fn flow_rest(worked: Millis) -> u16 {
    let minutes = (worked / MINUTE_MS / FLOW_PER_REST as i64).clamp(0, FLOW_REST_MOST as i64) as u16;
    minutes.max(FLOW_REST_LEAST)
}

pub fn pick_id(task: &str, day: Day) -> Id {
    format!("p-{day}-{task}")
}

fn shifted(p: Plan, days: i64) -> Plan {
    Plan { start: add_days(p.start, days), end: add_days(p.end, days) }
}

/// Nhớ ngày trong tháng của lượt đầu, để cuối tháng không bị trôi.
fn anchored(r: Repeat, plan: Option<Plan>) -> Repeat {
    use chrono::Datelike;
    let monthly = matches!(r.every, Every::Month | Every::Year);
    let anchor = if monthly { r.anchor.or(plan.map(|p| p.start.day() as u8)) } else { None };
    Repeat { anchor, ..r }
}

/// Dòng đầu là tên việc, phần còn lại là mô tả.
fn draft_from_text(text: &str) -> Draft {
    let text = text.trim();
    let (title, note) = text.split_once('\n').unwrap_or((text, ""));
    Draft { title: title.to_owned(), note: note.trim().to_owned(), ..Draft::default() }
}

macro_rules! trashable {
    ($($kind:ident),+) => {
        /// Lúc bản ghi vào Thùng rác. `None` khi nó còn dùng, hoặc loại đó không qua Thùng rác.
        pub fn trashed_at(r: &Record) -> Option<Millis> {
            match r { $(Record::$kind(x) => x.trashed,)+ _ => None }
        }

        fn with_trashed(r: Record, at: Option<Millis>) -> Record {
            match r { $(Record::$kind(x) => Record::$kind($kind { trashed: at, ..x }),)+ other => other }
        }
    };
}
trashable!(Task, Folder, Section, Skill, Habit, HabitGroup, Outcome, Project, BoardFolder, Board, Sticky, Block);

/// Những gì đang nằm trong Thùng rác, mới xóa trước. Sub-task theo việc mẹ nên không hiện riêng.
pub fn bin(data: &Data) -> Vec<(Record, Millis)> {
    let hidden = |r: &Record| match r {
        Record::Task(t) => t.parent.as_ref().and_then(|p| data.tasks.get(p)).is_some_and(|p| p.trashed.is_some()),
        _ => false,
    };
    let mut out: Vec<_> =
        data.records().into_iter().filter(|r| !hidden(r)).filter_map(|r| trashed_at(&r).map(|at| (r, at))).collect();
    out.sort_by_key(|(_, at)| std::cmp::Reverse(*at));
    out
}

mod dealing;
mod draw;
mod forms;
mod jot;
mod main_edit;
mod piling;
mod play;
mod saving;
mod winning;
pub use dealing::Dealing;
pub use jot::Jot;
pub use main_edit::{MainEdit, Tile};
pub use piling::Piling;
pub use play::Play;
pub use saving::Saving;
pub use winning::Winning;

#[cfg(test)]
mod tests;
