//! Các bản ghi mà app lưu. Tên gọi theo GLOSSARY.md.
//!
//! Mỗi bản ghi được lưu theo **từng ô**: thay đổi là "ô X của bản ghi Y thành Z", và hai máy cùng
//! sửa một bản ghi thì gộp theo ô (ADR 0002). Vì vậy mọi ô ở đây đều phải đọc được khi thiếu
//! (`serde(default)`), và một bản ghi chỉ được coi là có thật khi ô `created` có giá trị.

use crate::t;
pub use crate::count::{Again, Count, CountLook, CountUnits};
use crate::list::Sort;
use crate::time::{Day, Hours, Millis, Minute};
use crate::lang::Lang;
use serde::{Deserialize, Serialize};

pub type Id = String;

/// Màu của app. Mỗi màu ứng với một `data-hue` trong CSS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hue {
    Yellow,
    #[default]
    Sky,
    Coral,
    Grape,
    Mint,
    Pink,
    Gray,
}

impl Hue {
    /// Sáu màu cho người dùng chọn. Xám dành cho thứ không có màu riêng.
    pub const PICK: [Hue; 6] = [Hue::Yellow, Hue::Sky, Hue::Coral, Hue::Grape, Hue::Mint, Hue::Pink];

    pub fn as_str(self) -> &'static str {
        match self {
            Hue::Yellow => "yellow",
            Hue::Sky => "sky",
            Hue::Coral => "coral",
            Hue::Grape => "grape",
            Hue::Mint => "mint",
            Hue::Pink => "pink",
            Hue::Gray => "gray",
        }
    }

    pub fn parse(s: &str) -> Option<Hue> {
        [Hue::Gray].into_iter().chain(Hue::PICK).find(|h| h.as_str() == s)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    #[default]
    None,
    Low,
    Medium,
    High,
}

impl Priority {
    /// Từ cao xuống thấp, đúng thứ tự hiện trên màn hình.
    pub const ALL: [Priority; 4] = [Priority::High, Priority::Medium, Priority::Low, Priority::None];

    pub fn as_str(self) -> &'static str {
        match self {
            Priority::None => "none",
            Priority::Low => "low",
            Priority::Medium => "medium",
            Priority::High => "high",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Priority::None => "None",
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Effort {
    #[default]
    #[serde(rename = "15m")]
    Quarter,
    #[serde(rename = "1h")]
    Hour,
    #[serde(rename = "half")]
    HalfDay,
    #[serde(rename = "day")]
    FullDay,
}

impl Effort {
    pub const ALL: [Effort; 4] = [Effort::Quarter, Effort::Hour, Effort::HalfDay, Effort::FullDay];

    pub fn label(self) -> &'static str {
        match self {
            Effort::Quarter => t!("15 phút"),
            Effort::Hour => t!("1 tiếng"),
            Effort::HalfDay => t!("nửa ngày"),
            Effort::FullDay => t!("cả ngày"),
        }
    }

    /// Quy ra giờ để cộng tổng Effort trong ngày.
    pub fn hours(self) -> f64 {
        match self {
            Effort::Quarter => 0.25,
            Effort::Hour => 1.0,
            Effort::HalfDay => 4.0,
            Effort::FullDay => 8.0,
        }
    }

    pub fn minutes(self) -> Minute {
        (self.hours() * 60.0) as Minute
    }

    /// Việc lớn: từ nửa ngày trở lên.
    pub fn is_big(self) -> bool {
        self >= Effort::HalfDay
    }

    /// Mức gần nhất với độ dài trên lịch; đứng giữa hai mức thì lấy mức nhỏ hơn. Chưa có giờ kết thúc thì chưa biết việc
    /// dài bao lâu.
    pub fn of_hours((from, until): Hours) -> Option<Effort> {
        let long = until?.checked_sub(from?).filter(|m| *m > 0)?;
        Effort::ALL.into_iter().min_by_key(|e| e.minutes().abs_diff(long))
    }
}

/// Khoảng ngày định làm. Một ngày thì `start == end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub start: Day,
    pub end: Day,
}

impl Plan {
    pub fn on(day: Day) -> Self {
        Self { start: day, end: day }
    }

    /// Hai đầu đưa vào ngược nhau cũng được.
    pub fn span(a: Day, b: Day) -> Self {
        Self { start: a.min(b), end: a.max(b) }
    }

    pub fn covers(&self, day: Day) -> bool {
        self.start <= day && day <= self.end
    }

    pub fn days(&self) -> i64 {
        (self.end - self.start).num_days() + 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Every {
    Day,
    Week,
    Month,
    Year,
}

/// Kiểu lặp của Repeating task.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repeat {
    pub every: Every,
    /// Cứ mấy ngày, tuần, tháng hoặc năm một lần.
    #[serde(default = "one")]
    pub n: u16,
    /// Những thứ trong tuần, thứ Hai là 0. Chỉ dùng với [`Every::Week`]; trống là đúng thứ của lượt đang có.
    #[serde(default)]
    pub days: Vec<u8>,
    /// Ngày trong tháng gốc, để 31/1 → 28/2 → 31/3 không bị trôi thành ngày 28.
    #[serde(default)]
    pub anchor: Option<u8>,
}

fn one() -> u16 {
    1
}

impl Repeat {
    pub fn every(every: Every) -> Self {
        Self { every, n: 1, days: vec![], anchor: None }
    }
}

/// Nhắc trước giờ bắt đầu bao nhiêu phút. Không có ô này thì theo cài đặt chung.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Remind {
    Off,
    Before(u16),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Open,
    Someday,
    Dropped,
}

/// Dáng của một Task. Ghi chú và đếm ngày vẫn là Task, đủ tên, mô tả, Sub-task, tag và ngày, nhưng không phải việc phải
/// làm: không có ô tick, không bao giờ xong, và ở lại trên bảng cho tới khi bị xóa.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    #[default]
    Todo,
    Note,
    Count,
}

impl Form {
    pub const ALL: [Form; 3] = [Form::Todo, Form::Note, Form::Count];

    pub fn as_str(self) -> &'static str {
        match self {
            Form::Todo => "todo",
            Form::Note => "note",
            Form::Count => "count",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Form::Todo => "Task",
            Form::Note => t!("Ghi chú"),
            Form::Count => t!("Đếm ngày"),
        }
    }
}

/// Một điểm: mỗi trục từ 0 tới 1 trên priority matrix, theo px trên Board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub id: Id,
    pub created: Option<Millis>,
    pub title: String,
    /// Mô tả Markdown. Dòng `- [ ] Tên ^id` là một Sub-task, xem [`crate::note`].
    pub note: String,
    /// `None` là Inbox. Thư mục có thể đã bị xóa: muốn biết việc đang nằm đâu thì hỏi [`crate::Data::folder_of`].
    pub folder: Option<Id>,
    /// Muốn biết việc đang nằm ở Section nào thì hỏi [`crate::Data::section_of`].
    pub section: Option<Id>,
    /// Có giá trị thì đây là một Sub-task.
    pub parent: Option<Id>,
    pub order: f64,
    pub priority: Priority,
    pub effort: Effort,
    /// Effort do người dùng chọn. Không thì nó đi theo giờ trên lịch, chưa từng có giờ thì là mức mặc định 15 phút.
    pub effort_chosen: bool,
    pub plan: Option<Plan>,
    /// Giờ bắt đầu trong ngày.
    pub time: Option<Minute>,
    /// Giờ kết thúc, chỉ có khi người dùng kéo cạnh trên lịch ngày.
    pub until: Option<Minute>,
    pub deadline: Option<Day>,
    pub repeat: Option<Repeat>,
    pub remind: Option<Remind>,
    /// Người dùng bấm Dời ở thẻ nhắc: nhắc lại đúng lúc này.
    pub snoozed: Option<Millis>,
    /// Lời nhắc từ lúc này trở về trước đã được trả lời. Trả lời ở máy nào thì thẻ và thông báo ở mọi máy cũng đi theo.
    pub heard: Option<Millis>,
    pub status: Status,
    /// Lúc người dùng tick. Completion tương ứng có id `c-<id task>`.
    pub done_at: Option<Millis>,
    pub tags: Vec<Id>,
    pub skill: Option<Id>,
    /// Chỗ đứng trên priority matrix, từ 0 tới 1.
    pub spot: Option<Spot>,
    /// Lượt trước của Repeating task này.
    pub from: Option<Id>,
    pub touched_at: Option<Millis>,
    /// Lần cuối app hỏi về việc này (Cold task).
    pub asked_at: Option<Millis>,
    /// "Lần sau bắt đầu từ..."
    pub next_from: String,
    /// Đồ mẫu tạo ở lần đầu mở app.
    pub sample: bool,
    pub trashed: Option<Millis>,
    pub form: Form,
    /// Màu giấy của ghi chú, màu nền của đếm ngày. Lấy để vẽ thì dùng [`Task::paper`].
    pub hue: Option<Hue>,
    /// Chỉ có nghĩa khi `form` là [`Form::Count`]; đổi lại thành việc thì vẫn giữ. Hỏi qua [`Task::counting`].
    pub count: Option<Count>,
    /// Nhắc to: tới giờ thì lời nhắc phủ cả màn hình, cho việc không được lỡ như một cuộc gọi.
    pub loud: bool,
}

impl Task {
    /// Còn phải làm: chưa xong, chưa để sau, chưa thôi, chưa xóa. Ghi chú và đếm ngày không bao giờ là việc phải làm.
    pub fn is_open(&self) -> bool {
        self.is_todo() && self.is_listed()
    }

    pub fn is_done(&self) -> bool {
        self.is_todo() && self.trashed.is_none() && self.done_at.is_some()
    }

    /// Là việc để làm, không phải ghi chú hay đếm ngày.
    pub fn is_todo(&self) -> bool {
        self.form == Form::Todo
    }

    /// Có mặt trong danh sách: việc còn phải làm, và mọi ghi chú, đếm ngày. Một máy tick xong trong khi máy kia đổi việc
    /// đó thành ghi chú thì dấu đã xong còn sót lại, nên chỉ xét dấu đó với việc.
    pub fn is_listed(&self) -> bool {
        let done = self.is_todo() && self.done_at.is_some();
        self.trashed.is_none() && !done && self.status == Status::Open
    }

    pub fn is_sub(&self) -> bool {
        self.parent.is_some()
    }

    /// Effort biết chắc: người dùng chọn, hoặc đọc ra từ giờ trên lịch. `None` là mới chỉ có mức mặc định.
    pub fn known_effort(&self) -> Option<Effort> {
        (self.effort_chosen || Effort::of_hours((self.time, self.until)).is_some()).then_some(self.effort)
    }

    /// Chưa ai chọn Effort thì Effort đi theo giờ trên lịch. Bỏ giờ thì giữ mức đã đọc được, vì việc vẫn to chừng đó. Việc
    /// đã xong giữ mức lúc xong, như XP của nó.
    pub fn settle_effort(&mut self) {
        if let Some(effort) = Effort::of_hours((self.time, self.until))
            && !self.effort_chosen
            && self.done_at.is_none()
        {
            self.effort = effort;
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Folder {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    /// Trống là icon thư mục. Lấy để vẽ thì dùng [`Folder::icon`].
    pub icon: String,
    pub hue: Hue,
    pub order: f64,
    /// Cách sắp xếp việc trong thư mục này.
    pub sort: Sort,
    /// Project mà Task folder này gắn vào.
    pub project: Option<Id>,
    pub trashed: Option<Millis>,
}

impl Folder {
    pub const ICON: &str = "folder";

    /// Icon để vẽ.
    pub fn icon(&self) -> &str {
        or_folder(&self.icon)
    }
}

/// Mọi loại thư mục chưa chọn icon thì vẽ icon thư mục.
pub fn or_folder(icon: &str) -> &str {
    if icon.is_empty() { Folder::ICON } else { icon }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Section {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub hue: Hue,
    /// `None` là Inbox.
    pub folder: Option<Id>,
    pub order: f64,
    pub trashed: Option<Millis>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tag {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub icon: String,
    pub hue: Hue,
    pub order: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Skill {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub hue: Hue,
    pub order: f64,
    pub trashed: Option<Millis>,
}

/// Ảnh hoặc file kéo từ góc Zét vào màn Tasks. Nằm trong một Section, hoặc ngoài mọi Section khi `section` trống.
/// Ghi chú kiểu cũ cũng là Memo, với `src` trống; [`crate::act::Action::Roll`] đổi chúng thành Task dáng [`Form::Note`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memo {
    pub id: Id,
    pub created: Option<Millis>,
    /// `None` là Inbox.
    pub folder: Option<Id>,
    pub section: Option<Id>,
    pub order: f64,
    /// Chữ trên ghi chú, hoặc tên ảnh.
    pub text: String,
    pub hue: Hue,
    /// Nguồn ảnh, cùng cách viết với ảnh trong mô tả của Task: `media:<id>`. Trống thì đây là ghi chú.
    pub src: String,
    /// Loại file hiện trên ảnh, như `PNG`.
    pub label: String,
}

/// Một lần dời: ngày cuối của Planned date bị đẩy muộn hơn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Postpone {
    pub id: Id,
    pub created: Option<Millis>,
    pub task: Id,
    pub from: Day,
    pub to: Day,
}

impl Default for Postpone {
    fn default() -> Self {
        Self { id: Id::new(), created: None, task: Id::new(), from: Day::MIN, to: Day::MIN }
    }
}

/// Một Task được chọn làm trọng tâm của một ngày. Id là `p-<ngày>-<id task>`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pick {
    pub id: Id,
    pub created: Option<Millis>,
    pub task: Id,
    pub day: Day,
    pub order: f64,
}

impl Default for Pick {
    fn default() -> Self {
        Self { id: Id::new(), created: None, task: Id::new(), day: Day::MIN, order: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Did {
    #[default]
    Task,
    Sub,
    Habit,
}

/// Mức làm của một lần nhấn Habit. Hai mức như nhau về bong bóng, XP và Weekly goal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Amount {
    Least,
    #[default]
    Full,
}

/// Tên và id của một thứ vào lúc việc được làm xong, để còn đọc được sau khi nó bị xóa.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Then {
    pub id: Id,
    pub name: String,
}

/// Một lần làm xong. Tự chứa đủ dữ kiện để tính điểm về sau, kể cả khi việc gốc đã bị xóa.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Completion {
    pub id: Id,
    /// Lúc ghi lại. Ghi bù thì muộn hơn lúc làm.
    pub created: Option<Millis>,
    pub what: Did,
    /// Task hoặc Habit nào.
    pub of: Id,
    pub title: String,
    /// Lúc làm.
    pub at: Millis,
    /// Múi giờ lúc làm, tính bằng phút.
    pub tz: i32,
    /// Thuộc ngày nào, theo mốc bắt đầu ngày của lúc đó.
    pub day: Day,
    pub effort: Effort,
    pub effort_chosen: bool,
    pub priority: Priority,
    pub skill: Option<Then>,
    pub folder: Option<Then>,
    pub project: Option<Then>,
    pub amount: Amount,
    /// Habit này lúc đó có tính XP không.
    pub xp: bool,
    /// Daily goal và Weekly goal lúc đó, để sau này đổi mục tiêu thì ngày cũ vẫn giữ nguyên. Lượt ghi từ trước khi có
    /// hai ô này thì là 0 và trống.
    pub daily_goal: u8,
    pub weekly_goal: Option<u8>,
    pub sample: bool,
}

impl Default for Completion {
    fn default() -> Self {
        Self {
            id: Id::new(),
            created: None,
            what: Did::Task,
            of: Id::new(),
            title: String::new(),
            at: 0,
            tz: 0,
            day: Day::MIN,
            effort: Effort::Quarter,
            effort_chosen: false,
            priority: Priority::None,
            skill: None,
            folder: None,
            project: None,
            amount: Amount::Full,
            xp: true,
            daily_goal: 0,
            weekly_goal: None,
            sample: false,
        }
    }
}

/// Mốc gợi nhớ của Habit. Chỉ kiểu giờ mới tạo nhắc giờ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cue {
    /// Một hoặc nhiều giờ trong ngày, sớm trước. Không bao giờ trống: xem [`Cue::times`].
    #[serde(with = "minutes")]
    Time(Vec<Minute>),
    Text(String),
    After(Id),
}

impl Cue {
    /// Các giờ nhắc, đã xếp và bỏ giờ trùng. Không có giờ nào thì không có Cue.
    pub fn times(all: impl IntoIterator<Item = Minute>) -> Option<Cue> {
        let all: std::collections::BTreeSet<Minute> = all.into_iter().filter(|m| *m < 1440).collect();
        (!all.is_empty()).then(|| Cue::Time(all.into_iter().collect()))
    }
}

/// Một giờ thì ghi thành một số, như bản app chỉ có một giờ nhắc. Nhiều giờ thì ghi thành danh sách.
mod minutes {
    use super::Minute;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        One(Minute),
        Many(Vec<Minute>),
    }

    pub fn serialize<S: Serializer>(all: &[Minute], s: S) -> Result<S::Ok, S::Error> {
        match all {
            [one] => one.serialize(s),
            _ => all.serialize(s),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Minute>, D::Error> {
        Ok(match Saved::deserialize(d)? {
            Saved::One(m) => vec![m],
            Saved::Many(all) => all,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Habit {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub icon: String,
    pub hue: Hue,
    /// Nhóm bong bóng trên màn Habit.
    pub group: Option<Id>,
    pub order: f64,
    pub cue: Option<Cue>,
    /// Lúc gần nhất đổi Cue, hoặc bấm bật lại lời nhắc. Luật nhắc đếm lại từ đây.
    pub cue_at: Option<Millis>,
    /// Lúc Weekly review hỏi "Đổi sang lúc nào?" gần nhất.
    pub cue_asked: Option<Millis>,
    /// Người dùng bấm "Báo lại" ở thẻ nhắc: nhắc thêm một lần lúc này.
    pub snoozed: Option<Millis>,
    /// Như [`Task::heard`].
    pub heard: Option<Millis>,
    /// "đọc 1 trang"
    pub least: String,
    /// "đọc 20 phút"
    pub full: String,
    /// Số ngày muốn làm trong một tuần.
    pub weekly_goal: Option<u8>,
    /// Những thứ muốn làm khi có Weekly goal, 0 là thứ Hai. Trống là ngày nào cũng được.
    pub weekdays: Vec<u8>,
    /// Số lần muốn làm trong một ngày. Đọc qua [`Habit::per_day`].
    pub daily_goal: u8,
    /// "Làm kiểu nào thì bạn thấy vui?"
    pub fun: String,
    /// "Mình là người..."
    pub identity: String,
    pub note: String,
    pub xp: bool,
    /// Đã thành nếp từ ngày này.
    pub settled: Option<Day>,
    /// Số ngày có làm vào lần cuối hỏi "đã thành nếp chưa".
    pub settle_asked: u32,
    /// Cất đi: không hiện bong bóng, vẫn giữ mọi lần đã làm.
    pub stowed: bool,
    /// Làm xong thì mời ghi [`HabitLog`]. Người dùng tự bật cho từng Habit.
    pub journal: bool,
    /// Chỗ người dùng đã đặt trên canvas, tính từ tên section của nó. Trống thì app tự xếp.
    pub at: Option<Spot>,
    pub sample: bool,
    pub trashed: Option<Millis>,
}

impl Default for Habit {
    fn default() -> Self {
        Self {
            id: Id::new(),
            created: None,
            name: String::new(),
            icon: "leaf".into(),
            hue: Hue::Coral,
            group: None,
            order: 0.0,
            cue: None,
            cue_at: None,
            cue_asked: None,
            snoozed: None,
            heard: None,
            least: String::new(),
            full: String::new(),
            weekly_goal: None,
            weekdays: vec![],
            daily_goal: 1,
            fun: String::new(),
            identity: String::new(),
            note: String::new(),
            xp: true,
            settled: None,
            settle_asked: 0,
            stowed: false,
            journal: false,
            at: None,
            sample: false,
            trashed: None,
        }
    }
}

impl Habit {
    /// Làm bấy nhiêu lần là đủ một ngày. Ít nhất là 1.
    pub fn per_day(&self) -> u32 {
        self.daily_goal.max(1).into()
    }

    pub fn is_live(&self) -> bool {
        self.trashed.is_none() && !self.stowed
    }
}

/// Một nhóm bong bóng trên màn Habit, như "Cơ thể".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HabitGroup {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub hue: Hue,
    pub order: f64,
    /// Chỗ người dùng đã đặt tên section trên canvas. Trống thì app tự xếp.
    pub at: Option<Spot>,
    pub trashed: Option<Millis>,
}

/// Giấy nhớ hoặc ảnh dán trên canvas Habit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HabitPin {
    pub id: Id,
    pub created: Option<Millis>,
    pub group: Option<Id>,
    pub text: String,
    /// Id trong kho ảnh của app. Trống thì đây là giấy nhớ.
    pub media: Option<Id>,
    pub hue: Hue,
    pub tilt: f64,
    /// Chỗ cũ, từ lúc màn Habit chưa là canvas: tỉ lệ theo khung. Chỉ còn để đoán chỗ khi chưa có `at`.
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// Góc trên trái trên canvas. Trống thì app tự tìm chỗ cạnh section.
    pub at: Option<Spot>,
    /// Người dùng đã tự kéo cỡ: giữ đúng cỡ đó, chữ dài hơn thì cắt bớt.
    pub fixed: bool,
}

/// Lời kể của một ngày làm Habit, chỉ có khi người dùng bật cho Habit đó. Id là `l-<id habit>-<ngày>`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HabitLog {
    pub id: Id,
    pub created: Option<Millis>,
    pub habit: Id,
    pub day: Day,
    /// Sức hôm đó, từ 1 (cạn) tới 5 (căng tràn). 0 là không chọn.
    pub feel: u8,
    /// Markdown.
    pub text: String,
}

impl Default for HabitLog {
    fn default() -> Self {
        Self { id: Id::new(), created: None, habit: Id::new(), day: Day::MIN, feel: 0, text: String::new() }
    }
}

/// Một ngày chủ ý nghỉ một Habit. Id là `r-<id habit>-<ngày>`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestDay {
    pub id: Id,
    pub created: Option<Millis>,
    pub habit: Id,
    pub day: Day,
}

impl Default for RestDay {
    fn default() -> Self {
        Self { id: Id::new(), created: None, habit: Id::new(), day: Day::MIN }
    }
}

/// Thẻ nhắc của một Habit đã hiện trong một ngày. Id xem [`crate::nudge::id`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Nudge {
    pub id: Id,
    pub created: Option<Millis>,
    pub habit: Id,
    pub day: Day,
    /// Lúc thẻ hiện. Điện thoại nhắc khi app đang tắt thì ghi lại sau, nên `created` muộn hơn.
    pub at: Millis,
}

impl Default for Nudge {
    fn default() -> Self {
        Self { id: Id::new(), created: None, habit: Id::new(), day: Day::MIN, at: 0 }
    }
}

/// Điều người dùng ghi lại khi xong một việc lớn hoặc khép một Project.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outcome {
    pub id: Id,
    pub created: Option<Millis>,
    pub completion: Option<Id>,
    pub project: Option<Id>,
    pub text: String,
    /// Câu hỏi đã chọn để trả lời.
    pub question: String,
    /// "Đưa vào CV"
    pub cv: bool,
    /// Ngày của việc đó, để xếp theo thời gian.
    pub day: Option<Day>,
    /// Đã hỏi lại sau 21 ngày chưa.
    pub asked_again: bool,
    /// Câu trả lời của lần hỏi lại.
    pub later: String,
    /// Chuyện phía sau: đã làm gì, khó ở đâu, làm cùng ai. Dòng nào trống cũng được.
    pub did: String,
    pub hard: String,
    pub with: String,
    /// Ảnh người dùng chọn cho kết quả này, viết như [`Cover::photo`]. Trống thì app tự tìm.
    pub photo: String,
    /// Người dùng muốn nó đứng trên Main hay không. `None` là chưa nói gì, xem [`crate::blocks::on_main`].
    pub main: Option<bool>,
    pub trashed: Option<Millis>,
}

/// Loại câu hỏi mà app tự đưa ra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AskKind {
    #[default]
    Result,
    Again,
    Cold,
    Settled,
    /// "Mai định làm gì?" của widget Khép ngày.
    Close,
    /// "Bạn đã nhận quà chưa?", từ hôm sau khi hũ quà đầy.
    Gift,
}

/// Một lần app đã hỏi, để giữ ngân sách "một câu mỗi ngày".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Asked {
    pub id: Id,
    pub created: Option<Millis>,
    pub kind: AskKind,
    pub about: Id,
    pub day: Day,
    pub skipped: bool,
}

impl Default for Asked {
    fn default() -> Self {
        Self { id: Id::new(), created: None, kind: AskKind::Result, about: Id::new(), day: Day::MIN, skipped: false }
    }
}

/// Một Linked folder trong Profile, kể về một dự án. Đường dẫn chỉ đúng trên một máy nên không nằm ở đây
/// mà nằm trong dữ liệu riêng của máy (ADR 0004).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub icon: String,
    pub hue: Hue,
    pub order: f64,
    /// Ngày bấm "Xong Project".
    pub closed: Option<Day>,
    pub did: String,
    pub outcome: String,
    pub hard: String,
    pub with: String,
    pub cv: bool,
    pub skills: Vec<Id>,
    /// Thứ tự người dùng tự xếp cho thư mục con ở mọi tầng và các dòng dưới tên Project trong dock. Thứ không có ở đây
    /// thì đứng sau.
    pub rows: Vec<String>,
    pub asked_again: bool,
    /// Của bản cũ. Profile giờ chỉ ở trên máy (ADR 0004).
    pub synced: bool,
    pub trashed: Option<Millis>,
}

impl Project {
    /// Icon để vẽ.
    pub fn icon(&self) -> &str {
        or_folder(&self.icon)
    }
}

/// Dấu người dùng gắn lên một file hay một thư mục con trong Linked folder. Id là
/// `f-<id project>-<băm của đường dẫn tương đối>`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileMark {
    pub id: Id,
    pub created: Option<Millis>,
    pub project: Id,
    /// Đường dẫn tính từ gốc Linked folder, dùng dấu `/`.
    pub path: String,
    /// Của bản cũ, như [`Project::synced`].
    pub synced: bool,
    pub cv: bool,
    pub pinned: bool,
    /// Bản sao nằm trong kho ảnh của app.
    pub media: Option<Id>,
    /// Chỉ thư mục con có: icon người dùng chọn cho nó. Trống là icon thư mục.
    pub icon: String,
    /// Như `icon`. `None` là theo màu của Project.
    pub hue: Option<Hue>,
}

/// Một ảnh hoặc file mà người dùng đưa vào app (dán, kéo thả). Nội dung nằm trong kho ảnh của máy.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Media {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub mime: String,
    pub bytes: u64,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoardFolder {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    /// Trống là icon thư mục. Lấy để vẽ thì dùng [`BoardFolder::icon`].
    pub icon: String,
    /// `None` là màu mặc định của thư mục board.
    pub hue: Option<Hue>,
    pub order: f64,
    /// Mọi board trong thư mục đều lên cloud, kể cả board thêm vào sau.
    pub cloud: bool,
    pub trashed: Option<Millis>,
}

impl BoardFolder {
    /// Icon để vẽ.
    pub fn icon(&self) -> &str {
        or_folder(&self.icon)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Board {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub folder: Id,
    pub project: Option<Id>,
    pub order: f64,
    pub touched_at: Option<Millis>,
    pub sample: bool,
    /// Người dùng đã đưa board này lên cloud. Chưa thì nó chỉ nằm trên máy này (xem [`crate::cloud`]).
    pub cloud: bool,
    pub trashed: Option<Millis>,
}

/// Một món trên Board. Các ô không dùng cho loại đó thì để mặc định.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoardItem {
    pub id: Id,
    pub created: Option<Millis>,
    pub board: Id,
    pub kind: ItemKind,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// Thứ tự chồng lên nhau, lớn hơn là nằm trên.
    pub z: f64,
    /// Góc xoay quanh tâm, tính bằng độ, theo chiều kim đồng hồ. Với ghi chú thì chỉ là hơi nghiêng cho vui mắt.
    pub tilt: f64,
    pub text: String,
    /// Món loại [`ItemKind::Task`] có màu là ghi chú đã thành Task, vẫn vẽ như tờ giấy; không màu là thẻ của một
    /// Task có sẵn.
    pub hue: Option<Hue>,
    /// Màu tự chọn `#rrggbb`, thay cho `hue`. Khi đó `hue` là màu có sẵn gần nhất, cho những chỗ chỉ biết màu có sẵn.
    pub paint: String,
    /// Màu mực `#rrggbb`: của nét, của chữ, và của viền với [`ItemKind::Shape`]. Trống là màu có sẵn của loại đó.
    pub ink: String,
    /// Độ dày với `Ink` và `Arrow`, cỡ chữ với các loại khác. 0 là cỡ có sẵn.
    pub size: f64,
    /// Chữ viết tay.
    pub hand: bool,
    /// Phông khi không viết tay: trống là phông của app, `inter`, `marker`.
    pub font: String,
    /// Canh chữ: `left`, `center`, `right`. Trống là kiểu có sẵn: hình canh giữa, chữ và ghi chú canh trái.
    pub align: String,
    /// Hình gì với [`ItemKind::Shape`]: một `look` trong [`crate::shape::LIBRARY`], hoặc `dot` là chấm màu `ink`.
    /// Bút gì với `Ink`: `pen`, `marker`. Đường gì với `Arrow`: `curve`, `straight`, `elbow`. Hình dán nào với `Stamp`.
    /// Với `Image` không có `media` lẫn `file` thì đây là tên ảnh vẽ sẵn; trống là ô đang chờ ảnh.
    pub look: String,
    /// Kiểu nét của mũi tên và của viền hình: trống là liền, `dash`, `dot`. Viền hình còn có `none` là không viền.
    pub line: String,
    /// Độ dày viền của hình. 0 là viền có sẵn.
    pub rim: f64,
    /// Hình không tô nền.
    pub hollow: bool,
    /// Hình trơn: không có đáy dày, và góc nào cũng nhọn.
    pub raw: bool,
    /// Đuôi và mũi của mũi tên: `none`, `arrow`, `triangle`, `circle`, `diamond`, `bar`. Trống là kiểu có sẵn: đuôi trơn,
    /// mũi tam giác.
    pub start: String,
    pub end: String,
    /// Đường nét SVG của bút, tính từ góc trên trái của món.
    pub path: String,
    /// Mũi tên nối từ món nào tới món nào. Không nối thì dùng điểm `a` và `b`.
    pub from: Option<Id>,
    pub to: Option<Id>,
    pub a: Option<Spot>,
    pub b: Option<Spot>,
    pub task: Option<Id>,
    pub media: Option<Id>,
    /// Ảnh lấy từ Linked folder: id Project và đường dẫn tương đối.
    pub file: Option<(Id, String)>,
    /// Phần còn lại của ảnh sau khi cắt. Trống là cả tấm. Ảnh gốc không bao giờ bị sửa.
    pub crop: Option<Crop>,
    /// Nằm trong khung nào.
    pub frame: Option<Id>,
    /// Ghi chú người dùng đã tự kéo cỡ: giữ đúng cỡ đó, chữ dài hơn thì cắt bớt.
    pub fixed: bool,
}

impl BoardItem {
    /// Món mang chữ của riêng nó. Thẻ Task thì mang tên việc, chấm màu và nét bút thì không có chữ.
    pub fn has_words(&self) -> bool {
        matches!(self.kind, ItemKind::Note | ItemKind::Text | ItemKind::Frame) || self.kind == ItemKind::Shape && self.look != "dot"
    }

    /// Phần ảnh được giữ lại. `None` khi chưa cắt, hoặc khi số đo trong bản ghi không dùng được.
    pub fn cropped(&self) -> Option<Crop> {
        self.crop.filter(|c| self.kind == ItemKind::Image && c.w > 0.0 && c.h > 0.0)
    }
}

/// Một phần của tấm ảnh, tính theo bề ngang và bề cao của cả tấm: 0 là mép trái hay mép trên, 1 là mép bên kia.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Crop {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Crop {
    /// Phần này đang lấp đầy một khung (trái, trên, rộng, cao) thì cả tấm ảnh nằm ở đâu.
    pub fn whole(&self, [x, y, w, h]: [f64; 4]) -> [f64; 4] {
        let (wide, tall) = (w / self.w, h / self.h);
        [x - self.x * wide, y - self.y * tall, wide, tall]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    #[default]
    Note,
    Ink,
    Shape,
    Text,
    Arrow,
    Image,
    Task,
    Frame,
    /// Hình dán. App chưa biết loại này thì đọc thành ghi chú trống.
    Stamp,
}

/// Người dùng. Chỉ có một bản ghi, id là `me`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Me {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub intro: String,
    /// Nhân vật có sẵn: `meo`, `tho`...
    pub face: String,
    pub hue: Hue,
    /// Ảnh của người dùng, nằm trong kho ảnh. Có thì dùng thay nhân vật.
    pub photo: Option<Id>,
    /// Đã qua lần đầu mở app.
    pub onboarded: Option<Millis>,
    /// Đã trả lời "giữ lại hay xóa hết việc mẫu".
    pub samples_settled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hobby {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub icon: String,
    pub hue: Hue,
    pub order: f64,
    /// Habit mà nó nối tới, để hiện số ngày đã làm.
    pub habit: Option<Id>,
    /// Nằm trong [`Block`] nào. Trống là khối "Sở thích" có sẵn.
    pub block: Option<Id>,
}

/// Một khối trên Main. Khối do app tự điền (Level, Kết quả nổi bật, Project) chỉ có bản ghi khi người dùng đã đổi chỗ, đổi
/// độ rộng hay cất nó. Cách xếp và những khối có sẵn nằm ở [`crate::blocks`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Block {
    pub id: Id,
    pub created: Option<Millis>,
    /// Trống thì dùng tên có sẵn của khối.
    pub title: String,
    pub kind: BlockKind,
    /// Đoạn chữ, mỗi dòng một đoạn. `**đậm**` thì in đậm.
    pub text: String,
    /// Các mốc thời gian, mới nhất trước.
    pub stops: Vec<Stop>,
    /// Nhóm thẻ ("Design" và "Figma, Icon") hoặc hai cột ("Tiếng Anh" và "đọc tốt").
    pub pairs: Vec<Pair>,
    /// Chỗ đứng người dùng đã xếp. `None` là theo thứ tự mặc định.
    pub order: Option<f64>,
    /// Rộng mấy cột, từ 1 tới 3. `None` là theo mặc định.
    pub span: Option<u8>,
    /// Đang cất trong khay, không hiện trên Main.
    pub hidden: bool,
    pub trashed: Option<Millis>,
}

/// Bên trong một khối có gì.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockKind {
    #[default]
    Text,
    /// Mốc thời gian: việc đã làm, trường đã học.
    Stops,
    /// Nhóm thẻ.
    Chips,
    /// Hai cột.
    Pairs,
    /// Ô nhỏ, mỗi ô là một [`Hobby`].
    Tiles,
}

/// Một mốc trong khối mốc thời gian.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stop {
    pub title: String,
    /// Nơi làm, trường học.
    pub place: String,
    /// "6/2026 tới nay"
    pub when: String,
    /// Đã làm được gì, mỗi dòng một ý.
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pair {
    pub name: String,
    pub text: String,
}

/// Phần đầu trang Main. Chỉ có một bản ghi, id là `front`. Nó tách khỏi [`Me`] vì chỉ ở trên máy này, còn `Me` thì đồng bộ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Front {
    pub id: Id,
    pub created: Option<Millis>,
    pub cover: Cover,
    /// Các dòng liên hệ: "Email", "Web", "Nơi ở".
    pub links: Vec<Pair>,
}

/// Ảnh bìa.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cover {
    /// Mẫu có sẵn: `nang`, `doi`, `bien`, `dem`, `gach`, `pho`, `giay`, `hoa`, các mẫu tặng khi lên Level
    /// ([`crate::rewards`]) và các mẫu mua ở Shop ([`crate::shop`]).
    pub art: String,
    /// Ảnh của người dùng, dùng thay mẫu: `media:<id>` hoặc `file:<id project>/<đường dẫn>`.
    pub photo: String,
    /// Phần ảnh được chọn, tính theo phần trăm: 0 là trên cùng.
    pub y: f64,
    /// Zét đứng trên ảnh bìa.
    pub zet: bool,
}

impl Default for Cover {
    fn default() -> Self {
        Self { art: "nang".into(), photo: String::new(), y: 50.0, zet: true }
    }
}

/// Ghi chú dán của widget.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sticky {
    pub id: Id,
    pub created: Option<Millis>,
    pub text: String,
    pub hue: Hue,
    pub tilt: f64,
    pub order: f64,
    /// Đã biến thành Task này.
    pub task: Option<Id>,
    pub trashed: Option<Millis>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PomoKind {
    #[default]
    Work,
    Rest,
    Long,
    /// Đếm xuôi: làm tới lúc nào muốn nghỉ thì nghỉ, không đặt trước độ dài. `length` là mức nhiều nhất để không chạy mãi.
    Flow,
}

impl PomoKind {
    /// Đang làm việc, không phải đang nghỉ.
    pub fn is_work(self) -> bool {
        matches!(self, PomoKind::Work | PomoKind::Flow)
    }
}

/// Một lượt Pomodoro. Lượt đang chạy là lượt chưa có `ended`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pomo {
    pub id: Id,
    pub created: Option<Millis>,
    pub kind: PomoKind,
    pub task: Option<Id>,
    /// Lượt làm việc thứ mấy, đếm từ 1.
    pub round: u8,
    /// Độ dài đã đặt.
    pub length: Millis,
    /// Đang chạy thì sẽ hết lúc này. Đang dừng thì `None`.
    pub ends: Option<Millis>,
    /// Đang dừng thì còn bấy nhiêu.
    pub left: Millis,
    pub ended: Option<Millis>,
    /// Chạy hết giờ, không phải bị bỏ giữa chừng.
    pub full: bool,
}

impl Pomo {
    /// Đã chạy được bao lâu tính tới `now`, không kể những lúc tạm dừng.
    pub fn worked(&self, now: Millis) -> Millis {
        let left = self.ends.map_or(self.left, |ends| ends - self.ended.unwrap_or(now));
        (self.length - left).clamp(0, self.length.max(0))
    }
}

/// Một tầng trong Chồng việc: việc đang làm, hoặc việc bị thứ khác chen vào nên phải chờ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Halt {
    pub id: Id,
    pub created: Option<Millis>,
    pub title: String,
    /// Việc này là Task nào, nếu có.
    pub task: Option<Id>,
    /// Bị ngắt lúc này. `None` là đang làm.
    pub at: Option<Millis>,
    /// Đã xong hoặc đã bỏ khỏi chồng.
    pub ended: Option<Millis>,
}

/// Một ý chợt nghĩ ra lúc đang làm việc khác, đậu ở đây cho tới khi hết lượt.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Idea {
    pub id: Id,
    pub created: Option<Millis>,
    pub text: String,
    /// Người dùng đã trả lời: giữ lại thành Task, hoặc bỏ.
    pub settled: Option<Millis>,
    /// Đã thành Task này.
    pub task: Option<Id>,
}

/// Một dòng trong nhật ký công việc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LogLine {
    pub id: Id,
    pub created: Option<Millis>,
    pub at: Millis,
    /// Múi giờ lúc viết, tính bằng phút.
    pub tz: i32,
    pub day: Day,
    pub text: String,
    pub project: Option<Id>,
}

impl Default for LogLine {
    fn default() -> Self {
        Self { id: Id::new(), created: None, at: 0, tz: 0, day: Day::MIN, text: String::new(), project: None }
    }
}

/// Thẻ học ngôn ngữ nào.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tongue {
    /// Thẻ người dùng tự viết. Trong [`Prefs::tongue`] thì nghĩa là chỉ dùng thẻ tự viết.
    #[default]
    Own,
    En,
    Zh,
    Ja,
    Ko,
    Fr,
    De,
    Es,
}

impl Tongue {
    /// Thứ tự lúc chọn.
    pub const ALL: [Tongue; 8] = [Tongue::En, Tongue::Zh, Tongue::Ja, Tongue::Ko, Tongue::Fr, Tongue::De, Tongue::Es, Tongue::Own];

    pub fn as_str(self) -> &'static str {
        match self {
            Tongue::Own => "own",
            Tongue::En => "en",
            Tongue::Zh => "zh",
            Tongue::Ja => "ja",
            Tongue::Ko => "ko",
            Tongue::Fr => "fr",
            Tongue::De => "de",
            Tongue::Es => "es",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Tongue::Own => t!("Thẻ của tôi"),
            Tongue::En => t!("Tiếng Anh"),
            Tongue::Zh => t!("Tiếng Trung"),
            Tongue::Ja => t!("Tiếng Nhật"),
            Tongue::Ko => t!("Tiếng Hàn"),
            Tongue::Fr => t!("Tiếng Pháp"),
            Tongue::De => t!("Tiếng Đức"),
            Tongue::Es => t!("Tiếng Tây Ban Nha"),
        }
    }
}

/// Trình độ của từ mới, theo khung CEFR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WordLevel {
    #[default]
    A1,
    A2,
    B1,
    B2,
}

impl WordLevel {
    pub const ALL: [WordLevel; 4] = [WordLevel::A1, WordLevel::A2, WordLevel::B1, WordLevel::B2];

    pub fn as_str(self) -> &'static str {
        match self {
            WordLevel::A1 => "A1",
            WordLevel::A2 => "A2",
            WordLevel::B1 => "B1",
            WordLevel::B2 => "B2",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WordLevel::A1 => t!("A1, mới bắt đầu"),
            WordLevel::A2 => t!("A2, giao tiếp cơ bản"),
            WordLevel::B1 => t!("B1, trung cấp"),
            WordLevel::B2 => t!("B2, khá vững"),
        }
    }
}

/// Một thẻ Flashcard. Từ lấy trên mạng thì id tính ra từ chính từ đó, nên hai máy cùng lấy vẫn chỉ có một thẻ, và máy lấy
/// sau không xóa phần đã học ở máy trước.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Flashcard {
    pub id: Id,
    pub created: Option<Millis>,
    pub tongue: Tongue,
    /// Trình độ đang chọn lúc lấy từ này về.
    pub level: WordLevel,
    /// Chỗ của từ trong danh sách của nguồn. Từ nhỏ hơn thì học trước.
    pub rank: u32,
    pub front: String,
    /// Cách đọc, hoặc giống của danh từ.
    pub read: String,
    pub back: String,
    /// Ngày bắt đầu học. `None` là còn cất đó.
    pub first: Option<Day>,
    /// Ngày gặp lại. Đã học mà trống là đã thuộc.
    pub due: Option<Day>,
    /// Đã nhớ mấy lần liền, xem [`crate::rules::CARD_STEPS`].
    pub step: u8,
    /// Lần trả lời gần nhất.
    pub at: Option<Millis>,
}

impl Flashcard {
    /// Người dùng tự viết, chứ không phải lấy trên mạng.
    pub fn is_own(&self) -> bool {
        self.tongue == Tongue::Own
    }
}

/// Hũ quà: một món người dùng tự hứa với mình, trả bằng giờ công sức. `created` là lúc đặt.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Jar {
    pub id: Id,
    pub created: Option<Millis>,
    pub name: String,
    pub hours: u16,
    /// Đã nhận món này.
    pub got: Option<Millis>,
    /// Đã thôi không để dành cho món này nữa.
    pub dropped: Option<Millis>,
}

/// Tiếng nhắc giờ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bell {
    #[default]
    Soft,
    Wood,
    Cheer,
    Silent,
}

impl Bell {
    pub const ALL: [Bell; 4] = [Bell::Soft, Bell::Wood, Bell::Cheer, Bell::Silent];

    pub fn label(self) -> &'static str {
        match self {
            Bell::Soft => t!("Chuông nhẹ"),
            Bell::Wood => t!("Gõ gỗ"),
            Bell::Cheer => t!("Reo vui"),
            Bell::Silent => t!("Im lặng"),
        }
    }
}

/// Giao diện sáng hay tối.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Theo máy.
    #[default]
    Auto,
    Light,
    Dark,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Auto => "auto",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

/// Cài đặt chung cho mọi máy. Chỉ có một bản ghi, id là `prefs`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub id: Id,
    pub created: Option<Millis>,
    /// Ngày mới bắt đầu lúc mấy giờ. Mặc định là nửa đêm, đúng như trên lịch.
    pub day_start: u8,
    pub sunday_first: bool,
    pub theme: Theme,
    /// Mã hình nền của màn Tasks, tranh nằm ở `ui/parts/src/wall.rs`. Trống là nền trơn.
    pub wall: String,
    /// Hỏi qua [`crate::Data::lang`], vì ở màn chào thì chưa có gì trong này.
    pub lang: Lang,
    /// Zét nhảy mừng khi xong việc.
    pub cheer: bool,
    pub sound: bool,
    /// Giảm chuyển động.
    pub calm: bool,
    /// Điện thoại hiện thông báo khi tới giờ. PC thì theo [`crate::wire::Local::popup`].
    pub card: bool,
    pub bell: Bell,
    /// Nhắc trước giờ bắt đầu bao nhiêu phút. `None` là không nhắc.
    pub lead: Option<u16>,
    /// "Tối nay" là mấy giờ.
    pub evening: u8,
    /// "Mai" là mấy giờ.
    pub morning: u8,
    /// Im lặng ban đêm: từ giờ này tới giờ kia, thẻ nhắc hiện mà không kêu. Mặc định tắt:
    /// lỡ một việc vì app im là lỗi nặng hơn bị chuông đánh thức.
    pub hush: Option<(u8, u8)>,
    /// Hỏi Result với việc từ mức Effort nào. `None` là không hỏi.
    pub ask_result: Option<Effort>,
    /// Thứ của Weekly review, thứ Hai là 0. `None` là tắt.
    pub review_day: Option<u8>,
    pub pomo_work: u16,
    pub pomo_rest: u16,
    pub pomo_long: u16,
    /// Cách sắp xếp ở Inbox, Today và All. Mỗi nơi một ô, để hai máy đổi hai nơi thì không đè lên nhau.
    /// Task folder thì nhớ trong [`Folder::sort`].
    pub inbox_sort: Sort,
    pub today_sort: Sort,
    pub all_sort: Sort,
    /// Thứ tự tự kéo ở Today và ở All. Hai nơi này gom việc của mọi thư mục, nên xếp ở đây không được làm xáo thứ tự
    /// trong từng thư mục, tức là [`Task::order`].
    pub today_order: Vec<Id>,
    pub all_order: Vec<Id>,
    /// Flashcard học ngôn ngữ nào. `None` là chưa chọn, widget sẽ hỏi.
    pub tongue: Option<Tongue>,
    pub word_level: WordLevel,
    /// Số từ mới mỗi ngày.
    pub words_a_day: u8,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            id: "prefs".into(),
            created: None,
            day_start: 0,
            sunday_first: false,
            theme: Theme::Auto,
            wall: String::new(),
            lang: Lang::Vi,
            cheer: true,
            sound: true,
            calm: false,
            card: true,
            bell: Bell::Soft,
            lead: Some(0),
            evening: 20,
            morning: 9,
            hush: None,
            ask_result: Some(Effort::HalfDay),
            review_day: Some(0),
            pomo_work: 25,
            pomo_rest: 5,
            pomo_long: 15,
            inbox_sort: Sort::default(),
            today_sort: Sort::default(),
            all_sort: Sort::default(),
            today_order: vec![],
            all_order: vec![],
            tongue: None,
            word_level: WordLevel::A1,
            words_a_day: 5,
        }
    }
}

/// Một thành tích đã đạt. Id là mã của nó trong [`crate::wins::MEDALS`]. Đạt rồi thì giữ mãi, kể cả khi bỏ tick việc cũ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Win {
    pub id: Id,
    pub created: Option<Millis>,
    /// Ngày đủ điều kiện, có khi trước ngày app ghi lại.
    pub day: Day,
    /// Người dùng muốn khoe nó trên Main hay không. `None` là chưa nói gì, xem [`crate::wins::shelf`].
    pub main: Option<bool>,
}

/// Lần đầu mở Đảo nhỏ. Chỉ có một bản ghi, id là [`crate::isle::ISLE`]. Năng lượng tính từ lúc này.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Isle {
    pub id: Id,
    pub created: Option<Millis>,
    /// Mã món đang giữ lại ở Sạp, xem [`crate::shop::stall`]. Trống là không giữ món nào.
    pub kept: String,
}

/// Một con thú, kể từ lúc còn là quả trứng.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pet {
    pub id: Id,
    pub created: Option<Millis>,
    /// Mã loài, xem [`crate::isle::SPECIES`].
    pub sp: String,
    /// Tên người dùng đặt, trống khi chưa đặt.
    pub name: String,
    /// Lúc nở. `None` là quả trứng chưa vào ổ.
    pub hatches: Option<Millis>,
    /// Năng lượng đã trả để ấp.
    pub cost: i64,
    /// Dạng lúc lớn, xem [`crate::isle::FORMS`]. Chốt một lần khi nó lớn. Trống là dạng Gốc, hoặc chưa lớn.
    pub form: String,
    /// Mã các món đang đeo, xem [`crate::isle::WEARS`]. Mỗi chỗ trên người nhiều nhất một món.
    pub wear: Vec<String>,
}

/// Một món ngon đã ăn, trả bằng một năng lượng. Id tính từ con thú và số thứ tự của bữa, nên hai máy cùng cho ăn một bữa
/// thì chỉ là một.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Meal {
    pub id: Id,
    pub created: Option<Millis>,
    pub pet: Id,
    /// Mã món, xem [`crate::isle::FOODS`]. Bữa có từ bản 0.1 thì trống.
    pub food: String,
    /// Khoảnh khắc hiếm gặp trong bữa này, xem [`crate::isle::MOMENTS`].
    pub rare: Option<String>,
}

/// Một việc người dùng làm với con thú ở nhà.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CareAct {
    /// Mời vào nhà. Con được mời gần nhất là con đang ở nhà.
    #[default]
    Home,
    /// Ăn một món miễn phí. Món ngon thì ghi thành [`Meal`].
    Eat,
    /// Nhè ra món nó chê. Chỉ để nhớ là đã biết, không tính là một việc chăm.
    Spit,
    /// Chơi xong một lượt. `item` là mã trò, `n` là điểm.
    Play,
    /// Tắm. `n` là sạch thêm bao nhiêu.
    Wash,
    /// Tắt đèn buổi tối.
    Sleep,
    /// Tắt đèn cho ngủ trưa.
    Nap,
    /// Vuốt lâu.
    Stroke,
    /// Quét một đống phân.
    Sweep,
    /// Bấm vào lúc nó làm nũng. `item` là mã trò nũng, `n` là lần nũng thứ mấy.
    Whim,
}

/// Một việc chăm. Bốn thanh, dạng lúc lớn và số ngày bên nhau đều tính lại từ các dòng này, xem `core/src/isle/care.rs`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Care {
    pub id: Id,
    pub created: Option<Millis>,
    pub pet: Id,
    pub act: CareAct,
    pub item: String,
    pub n: i64,
    /// Khoảnh khắc hiếm gặp trong việc này, chốt ngay lúc ghi.
    pub rare: Option<String>,
}

/// Độ dài của một chuyến thám hiểm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TripLen {
    /// Dạo.
    Short,
    /// Đi chơi.
    #[default]
    Medium,
    /// Đi xa.
    Long,
}

/// Một chuyến thám hiểm, `created` là lúc đi. Trong túi có gì được chốt ngay lúc đi và cất ở đây, nên máy nào mở cũng ra
/// như nhau, và sau này đổi con số hay thêm món thì chuyến cũ vẫn vậy.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Trip {
    pub id: Id,
    pub created: Option<Millis>,
    /// Mã vùng, xem [`crate::isle::MEADOW`].
    pub land: String,
    pub len: TripLen,
    pub crew: Vec<Id>,
    /// Lúc về tới cổng.
    pub back: Millis,
    pub cost: i64,
    pub coins: i64,
    /// Xu thay cho đồ lạ, khi vùng đó đã đủ món.
    pub extra: i64,
    pub curio: Option<String>,
    /// Mã loài của quả trứng nhặt được. Mở túi thì quả trứng ra đảo.
    pub egg: Option<String>,
    /// Lúc mở túi. Chưa mở thì xu và đồ lạ chưa tính.
    pub opened: Option<Millis>,
}

/// Một món đã mua bằng Xu: đồ trang trí cho đảo, một widget trong [`crate::shop::WIDGETS`], hoặc một món làm đẹp trong
/// [`crate::shop::DRESS`]. Hai loại sau thì `at` luôn trống.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Decor {
    pub id: Id,
    pub created: Option<Millis>,
    /// Mã món, xem [`crate::shop::wares`].
    pub item: String,
    pub paid: i64,
    /// Chân món đồ đứng ở đâu trên đảo, phần trăm bề ngang và bề dọc. `None` là đang cất.
    pub at: Option<(f64, f64)>,
    /// Lúc trả lại. Bản ghi vẫn giữ, để sau này Sạp biết món nào đã từng mua.
    pub returned: Option<Millis>,
}

/// Một ô đất mua thêm. Id tính từ số thứ tự của ô.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plot {
    pub id: Id,
    pub created: Option<Millis>,
    pub paid: i64,
}
