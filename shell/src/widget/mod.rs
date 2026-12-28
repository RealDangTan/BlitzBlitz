//! Widget ở màn hình chính của Android.
//!
//! Android vẽ widget bằng app khác (launcher), nên không dùng lại được giao diện của app. Ở đây tính ra một danh sách nét
//! vẽ cùng những chỗ bấm được, rồi `Widgets.kt` và `Painter.kt` trong `gen/android`
//! biến nó thành một tấm ảnh có vài nút trong suốt.
//!
//! - [`serve`]: một lần Kotlin hỏi, gồm cả bấm và vẽ lại
//! - [`faces`]: mười hai widget theo các mẫu W1 tới W12 của bản vẽ, và Flashcard
//! - [`pet`]: nuôi thú; `svg` đọc hình con thú, dùng chung với widget Đảo nhỏ trên desktop
//! - [`card`]: thông báo và tấm nhắc khi tới giờ, dùng chung đường hỏi đáp và bộ vẽ
//! - [`hold`]: tấm nhắc phủ cả màn hình của Habit, có bong bóng để nhấn giữ và chỗ kể nhật ký
//! - [`paint`]: nét vẽ, màu, icon
//! - `bridge`: cửa nối với Kotlin, chỉ có trên Android
//!
//! Widget sống cả khi app đã tắt, nên mỗi lần hỏi có thể phải tự mở dữ liệu: xem [`House`].

mod board;
#[cfg(target_os = "android")]
pub mod bridge;
mod card;
mod faces;
mod hold;
mod paint;
mod pet;
mod svg;

#[allow(dead_code)]
#[path = "../../../ui/kit/src/parts/icons.rs"]
mod icons;

#[allow(dead_code)]
#[path = "../../../ui/widgets/src/parts/ink.rs"]
mod ink;

use crate::Shell;
use crate::home::Home;
use blitz_core::act::{Action, Dealing, Later, Play};
use blitz_core::model::CareAct;
use blitz_core::remind::Reminder;
use blitz_core::time::add_days;
use blitz_core::wire::{Done, Go, Oops};
use blitz_core::{Clock, Data, Day, Id, Millis};
use paint::{Op, Pen, Spot};
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::sync::Arc;

/// Vừa tick xong thì việc còn đứng đó bấy lâu, để thấy dấu xong và kịp hoàn tác.
const LINGER: Millis = 6_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Zet,
    Add,
    Next,
    Lot,
    Week,
    Matrix,
    Habit,
    Bubbles,
    Profile,
    Board,
    Photo,
    Count,
    Pet,
    Flash,
}

impl Kind {
    /// Cỡ trong bản vẽ.
    fn size(self) -> (f32, f32) {
        match self {
            Kind::Add => (380.0, 84.0),
            Kind::Zet | Kind::Week | Kind::Matrix | Kind::Bubbles | Kind::Profile | Kind::Pet => (380.0, 184.0),
            Kind::Next | Kind::Lot | Kind::Habit | Kind::Board | Kind::Photo | Kind::Count | Kind::Flash => (184.0, 184.0),
        }
    }
}

/// Bấm vào một chỗ thì làm gì.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tap {
    /// Mở app, ở đúng chỗ này nếu có.
    Open(Option<Go>),
    Done(Id),
    Press(Id),
    /// Bớt một lần làm Habit hôm nay.
    Unpress(Id),
    /// Lưu một Completion vào Profile.
    Keep(Id),
    /// Hoàn tác lần tick hoặc lần lưu vừa rồi.
    Undo,
    /// Xem ngày này, ở Tuần này.
    Day(Day),
    /// Xem ô này, ở Priority Matrix.
    Zone(usize),
    /// Xem món này: đếm ngày, ảnh, việc vừa bốc, hoặc mặt sau của Flashcard này. Trống là thôi xem.
    Show(Id),
    /// Trả lời một Flashcard, hoặc xin học thêm.
    Deck(Dealing),
    /// Chăm con thú đang ở nhà. Trống là chỉ vuốt cho vui: nó vẫn thích, nhưng không ghi thêm gì.
    Pet(Option<Play>),
    /// Mở các lựa chọn "Báo lại" trên thẻ nhắc. `RemindActivity.kt` tự lo, không về tới đây.
    Pick,
    /// "Báo lại" trên thẻ nhắc.
    Snooze(Later),
    /// Đóng thẻ nhắc, không đổi gì ở việc đó. Đang kể nhật ký thì giữ phần đã viết.
    Close,
    /// Chọn mức sức khi kể nhật ký trên tấm nhắc, 0 là bỏ chọn. `RemindActivity.kt` tự nhớ, như `Pick`.
    Feel(u8),
    /// Đóng tấm nhắc và bỏ phần nhật ký vừa viết. Cũng do `RemindActivity.kt` lo.
    Skip,
    /// Lưu nhật ký của Habit trên tấm nhắc.
    Log { day: Day, feel: u8, text: String },
}

/// Điều một widget nhớ giữa hai lần vẽ. Nằm trong máy này, không đồng bộ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stay {
    /// Món đang xem: habit đã chọn, đếm ngày, ảnh, việc vừa bốc, Flashcard đang lật.
    pub item: Option<Id>,
    /// Ngày đang xem và ngày đã chọn nó: sang hôm sau thì về lại hôm nay.
    pub day: Option<(Day, Day)>,
    pub zone: usize,
    pub last: Option<Last>,
    /// Lần chăm thú vừa rồi.
    pub cared: Option<pet::Cared>,
}

/// Lần tick hoặc lần lưu vừa rồi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Last {
    pub id: Id,
    pub batch: Id,
    pub at: Millis,
}

/// Một widget đang nằm trên màn hình chính.
#[derive(Clone, Debug, Deserialize)]
pub struct Slot {
    pub id: i32,
    pub kind: Kind,
    /// Các cỡ launcher có thể dùng, tính bằng dp: máy đứng, rồi máy nằm nếu khác.
    pub sizes: Vec<(f32, f32)>,
    /// Góc bo mà máy muốn, tính bằng dp. 0 là theo bản vẽ.
    pub corner: f32,
}

/// Một lần Kotlin hỏi. Làm lần lượt từ trên xuống.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Ask {
    /// Những widget vừa bị gỡ.
    pub gone: Vec<i32>,
    /// Chọn Habit cho một widget.
    pub choose: Option<(i32, Id)>,
    pub tap: Option<(i32, Tap)>,
    /// Kể tên các Habit, để chọn.
    pub habits: bool,
    /// App được hiện thông báo.
    pub allowed: bool,
    /// Máy vừa khởi động lại, nên Android đã quên các lời nhắc đặt giờ.
    pub lost: bool,
    /// Vẽ tấm nhắc, hoặc trả lời nó.
    pub card: Option<card::Ask>,
    /// Chữ và nút của thông báo cho một lời nhắc vừa tới.
    pub note: Option<Reminder>,
    /// Những lời nhắc đang hiện, ở khay thông báo hay trên tấm nhắc.
    pub posted: Vec<Reminder>,
    /// Đợi nhận nốt thay đổi từ máy khác rồi mới trả lời, nhiều nhất chừng này mili giây.
    pub fresh: u64,
    pub draw: Vec<Slot>,
}

#[derive(Debug, Default, Serialize)]
pub struct Reply {
    pub drawn: Vec<Drawn>,
    /// Sáng, tối, hay theo máy: `light`, `dark`, `auto`.
    pub theme: &'static str,
    /// Lúc cần vẽ lại dù không ai đổi gì.
    pub next: Option<Millis>,
    pub habits: Vec<(Id, String)>,
    /// Tấm nhắc. Được hỏi mà trống thì không còn gì để hiện.
    pub card: Option<card::Sheet>,
    /// Vừa ghi một Habit từ tấm nhắc hay từ thông báo.
    pub won: Option<card::Won>,
    /// Thông báo của lời nhắc được hỏi. Được hỏi mà trống thì không còn gì để nhắc.
    pub note: Option<card::Note>,
    /// Những lời nhắc trong `Ask::posted` không còn gì để nhắc nữa: đã xong, đã dời hay đã trả lời, có thể ở máy khác.
    pub over: Vec<Reminder>,
    /// App đã đóng thì vẫn cần giữ đồng bộ, xem `Keep.kt`.
    pub keep: bool,
    /// Lời nhắc cần đặt giờ lại, khi app không chạy để tự làm hoặc thẻ phủ màn hình vừa được trả lời.
    #[cfg(target_os = "android")]
    pub bells: Option<crate::phone::Bells>,
}

#[derive(Debug, Serialize)]
pub struct Drawn {
    pub id: i32,
    pub faces: Vec<Face>,
}

/// Hình của một widget ở một cỡ.
#[derive(Debug, Serialize)]
pub struct Face {
    /// Cỡ của cả ô, theo px của bản vẽ.
    pub w: f32,
    pub h: f32,
    /// Cho trình đọc màn hình.
    pub say: String,
    pub ops: Vec<Op>,
    pub taps: Vec<Spot>,
}

/// Dữ liệu để widget đọc và ghi.
pub enum House {
    /// App đang chạy: đi qua nó, để màn hình đang mở và đồng bộ đều biết.
    Live(Arc<Shell>),
    /// App đã đóng nhưng máy vẫn đang giữ đồng bộ.
    #[cfg(target_os = "android")]
    Night(Arc<crate::night::Night>),
    /// App đã tắt: tự mở dữ liệu trong lần hỏi này.
    Cold(Box<RefCell<Home>>),
}

impl House {
    fn with<T>(&self, f: impl FnOnce(&Home) -> T) -> T {
        match self {
            House::Live(shell) => f(&shell.home()),
            #[cfg(target_os = "android")]
            House::Night(night) => f(&crate::peer::Host::home(&**night)),
            House::Cold(home) => f(&home.borrow()),
        }
    }

    fn change(&self, f: impl FnOnce(&mut Home) -> Result<Done, Oops>) -> Result<Done, Oops> {
        match self {
            House::Live(shell) => shell.change(f),
            #[cfg(target_os = "android")]
            House::Night(night) => night.change(f),
            House::Cold(home) => f(&mut home.borrow_mut()),
        }
    }

    fn stay(&self, id: i32) -> Result<Stay, Oops> {
        Ok(self.with(|h| h.store.get(&key(id)))?.unwrap_or_default())
    }

    fn keep(&self, id: i32, stay: &Stay) -> Result<(), Oops> {
        Ok(self.with(|h| h.store.set(&key(id), stay))?)
    }
}

fn key(id: i32) -> String {
    format!("widget:{id}")
}

pub fn serve(house: &House, ask: Ask) -> Result<Reply, Oops> {
    for id in ask.gone {
        house.with(|h| h.store.remove(&key(id)))?;
    }
    if let Some((id, habit)) = ask.choose {
        house.keep(id, &Stay { item: Some(habit), ..Stay::default() })?;
    }
    if let Some((id, tap)) = ask.tap {
        // Việc đó có thể vừa bị xóa ở máy khác. Khi ấy chỉ cần vẽ lại cho đúng.
        if let Err(e) = hit(house, id, tap) {
            eprintln!("bấm widget: {}", e.0);
        }
    }
    let mut out = Reply::default();
    if let Some(ask) = ask.card {
        (out.card, out.won) = card::serve(house, ask)?;
    }
    let stays = ask.draw.iter().map(|s| house.stay(s.id)).collect::<Result<Vec<_>, _>>()?;
    house.with(|home| {
        let (data, clock) = (home.data(), home.clock());
        out.theme = data.prefs().theme.as_str();
        out.note = ask.note.and_then(|r| card::note(data, &clock, &r));
        out.over = ask.posted.into_iter().filter(|r| !r.still_due(data, &clock)).collect();
        if ask.habits {
            out.habits = data.live_habits().into_iter().map(|h| (h.id.clone(), h.name.clone())).collect();
        }
        let file = |id: &str| home.store.media_path(id).map(|p| p.to_string_lossy().into_owned());
        for (slot, stay) in ask.draw.iter().zip(&stays) {
            let look = Look::new(data, clock, stay, &file);
            let faces = slot.sizes.iter().map(|size| draw(&look, slot.kind, *size, slot.corner)).collect();
            out.drawn.push(Drawn { id: slot.id, faces });
            let next = look.next.get();
            out.next = Some(out.next.map_or(next, |n| n.min(next)));
        }
    });
    Ok(out)
}

/// Làm điều vừa bấm, và nhớ lại những gì widget cần cho lần vẽ tới.
fn hit(house: &House, id: i32, tap: Tap) -> Result<(), Oops> {
    let mut stay = house.stay(id)?;
    let clock = house.with(Home::clock);
    let act = |action| house.change(|h| h.act(action));
    // Bấm hai lần liền thì lần sau không đổi gì, và không được xóa mất chỗ để hoàn tác lần đầu.
    let last = |id: Id, done: Done| Some(Last { id, batch: done.reply.batch, at: clock.now }).filter(|l| !l.batch.is_empty());
    match tap {
        // Trừ cái đầu, những cái này chỉ có trên tấm nhắc, xem `card`.
        Tap::Open(_) | Tap::Pick | Tap::Snooze(_) | Tap::Close | Tap::Feel(_) | Tap::Skip | Tap::Log { .. } => return Ok(()),
        Tap::Done(task) => {
            let done = act(Action::Done { id: task.clone(), on: None })?;
            stay.last = last(task, done).or(stay.last);
        }
        Tap::Keep(completion) => {
            let title = house.with(|h| h.data().completions.get(&completion).map(|c| c.title.clone()));
            let text = title.unwrap_or_default();
            let done = act(Action::Answer { completion: completion.clone(), question: String::new(), text, cv: true })?;
            stay.last = last(completion, done).or(stay.last);
        }
        Tap::Undo => {
            if let Some(last) = stay.last.take() {
                house.change(|h| h.undo(&last.batch))?;
            }
        }
        Tap::Press(habit) => {
            act(Action::Press { habit, amount: Default::default(), on: None })?;
        }
        Tap::Unpress(habit) => {
            act(Action::Unpress { habit, day: clock.today() })?;
        }
        Tap::Day(day) => stay.day = Some((day, clock.today())),
        Tap::Zone(zone) => stay.zone = zone,
        Tap::Show(item) => stay.item = Some(item),
        Tap::Deck(what) => {
            act(Action::Deck(what))?;
            // Còn đúng một thẻ mà chưa nhớ thì chính nó hiện lại, và phải hiện từ mặt trước.
            stay.item = None;
        }
        Tap::Pet(play) => {
            let what = match &play {
                Some(Play::Care { act, .. }) => *act,
                Some(_) => CareAct::Eat,
                None => CareAct::Stroke,
            };
            let made = match play {
                Some(play) => act(Action::Isle(play))?.reply.made,
                None => vec![],
            };
            stay.cared = Some(pet::Cared { act: what, at: clock.now, id: made.into_iter().next_back().unwrap_or_default() });
        }
    }
    house.keep(id, &stay)
}

/// Những gì một widget nhìn thấy khi vẽ.
pub struct Look<'a> {
    pub data: &'a Data,
    /// Như `data`, nhưng việc vừa tick vẫn còn đứng trong danh sách.
    pub seen: std::borrow::Cow<'a, Data>,
    pub clock: Clock,
    pub today: Day,
    pub stay: &'a Stay,
    /// Lần tick vừa rồi, khi còn trong [`LINGER`].
    pub last: Option<&'a Last>,
    file: &'a dyn Fn(&str) -> Option<String>,
    next: Cell<Millis>,
}

impl<'a> Look<'a> {
    fn new(data: &'a Data, clock: Clock, stay: &'a Stay, file: &'a dyn Fn(&str) -> Option<String>) -> Look<'a> {
        let today = clock.today();
        // Đếm ngày sang ngày lúc nửa đêm, mọi thứ khác theo mốc bắt đầu ngày của người dùng.
        let turn = clock.start_of(add_days(today, 1)).min(clock.at(add_days(clock.wall_day(), 1), 0));
        let last = stay.last.as_ref().filter(|l| (0..LINGER).contains(&(clock.now - l.at)));
        let mut look = Look { data, seen: std::borrow::Cow::Borrowed(data), clock, today, stay, last, file, next: Cell::new(turn) };
        if let Some(last) = last {
            look.until(last.at + LINGER);
            if let Some(task) = data.tasks.get(&last.id).filter(|t| t.is_done()) {
                let open = blitz_core::Task { done_at: None, ..task.clone() };
                look.seen.to_mut().put(open.into());
            }
        }
        look
    }

    /// Hình này chỉ đúng tới lúc `at`.
    fn until(&self, at: Millis) {
        if at > self.clock.now && at < self.next.get() {
            self.next.set(at);
        }
    }

    /// Việc hoặc Completion này vừa được bấm ở chính widget này.
    fn is_last(&self, id: &str) -> bool {
        self.last.is_some_and(|l| l.id == id)
    }

    /// Chỗ của một ảnh trong máy. `None` là máy này chưa có nó.
    fn file(&self, id: &str) -> Option<String> {
        (self.file)(id)
    }
}

fn draw(look: &Look, kind: Kind, dp: (f32, f32), corner: f32) -> Face {
    let (w0, h0) = kind.size();
    let (dw, dh) = (dp.0.max(1.0), dp.1.max(1.0));
    let scale = (dw / w0).min(dh / h0);
    let (w, h) = (dw / scale, dh / scale);
    // Ô của launcher hiếm khi vuông như bản vẽ. Giãn ra một ít cho vừa, còn dư nữa thì để trống đều hai bên.
    let (tw, th) = (w.min(w0 * 1.3), h.min(h0 * 1.35));
    let (x, y) = ((w - tw) / 2.0, (h - th) / 2.0);
    let r = if corner > 0.0 { corner / scale } else { 22.0 };
    let mut pen = Pen::default();
    let say = faces::face(look, kind, &mut pen, faces::Tile { x, y, w: tw, h: th, r });
    // Các chỗ bấm được tính từ mép trong của viền.
    for spot in &mut pen.taps {
        spot.at[0] += x + faces::RIM;
        spot.at[1] += y + faces::RIM;
    }
    Face { w, h, say, ops: pen.ops, taps: pen.taps }
}

#[cfg(test)]
mod tests;
