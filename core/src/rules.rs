//! Mọi con số của luật chơi nằm ở đây, và chỉ ở đây (docs/development-note.md).
//!
//! Thread Gamification chọn các số này làm mặc định; người dùng chưa duyệt từng số.

use crate::model::{Effort, TripLen};
use crate::time::Minute;

/// XP cho mỗi giờ công sức.
pub const XP_PER_HOUR: f64 = 40.0;
/// XP cho ngày đầu tiên nhấn một Habit trong ngày.
pub const XP_HABIT_DAY: i64 = 10;
/// Mừng quay lại: cộng bấy nhiêu...
pub const XP_WELCOME_BACK: i64 = 20;
/// ...sau ít nhất chừng này ngày trọn không có việc nào xong...
pub const WELCOME_AFTER_DAYS: i64 = 3;
/// ...và nhiều nhất một lần trong chừng này ngày.
pub const WELCOME_EVERY_DAYS: i64 = 7;
/// Level n cần tổng cộng `LEVEL_STEP × n × (n − 1)` XP.
pub const LEVEL_STEP: i64 = 100;

/// Số Pick tối đa mỗi ngày trên một Device.
pub const PICKS_A_DAY: usize = 3;
/// Việc nhỏ vào Today khi còn chừng này ngày tới Deadline.
pub const DEADLINE_NEAR: i64 = 1;
/// Việc từ nửa ngày trở lên thì sớm hơn.
pub const DEADLINE_NEAR_BIG: i64 = 3;
/// Tổng Effort trong ngày vượt chừng này giờ thì hỏi "Việc nào chờ được?".
pub const FULL_DAY_HOURS: f64 = 6.0;

/// Cold task: dời bấy nhiêu lần kể từ lần hỏi trước...
pub const COLD_POSTPONES: usize = 3;
/// ...hoặc bấy nhiêu ngày không ai đụng tới.
pub const COLD_DAYS: i64 = 14;
/// Đã hỏi về một Task thì ít nhất bấy nhiêu ngày sau mới hỏi lại.
pub const COLD_ASK_AGAIN: i64 = 30;
/// Số Cold task xử lý trong một Weekly review.
pub const COLD_IN_REVIEW: usize = 10;

/// Daily goal cao nhất đặt được.
pub const DAILY_GOAL_MOST: u8 = 48;
/// Đủ bấy nhiêu ngày có làm thì hỏi Habit đã thành nếp chưa.
pub const SETTLE_DAYS: u32 = 60;
/// Trả lời "Chưa" thì hỏi lại sau bấy nhiêu ngày có làm nữa.
pub const SETTLE_ASK_AGAIN: u32 = 30;
/// Thẻ nhắc của một Habit bị lờ bấy nhiêu lần liền thì thôi hiện.
pub const NUDGES_TO_REST: usize = 3;
/// Đủ bấy nhiêu ngày có làm thì nhắc theo giờ thường làm, và giờ đó tính từ bấy nhiêu ngày gần nhất.
pub const STEADY_DAYS: usize = 14;

/// Sức của một ngày trong lời kể Habit đi từ 1 tới mức này.
pub const FEELS: u8 = 5;

/// Xong việc lớn thì đợi bấy nhiêu giây không tick thêm gì rồi mới hỏi Result.
pub const RESULT_WAIT_SECS: i64 = 60;
/// Số Result hiện trên Main cùng lúc.
pub const RESULTS_ON_MAIN: usize = 3;
/// Khối Thành tích trên Main rộng một, hai hay ba cột thì khoe được nhiều nhất bấy nhiêu cái, để không cái nào bị cắt.
pub const WINS_BY_WIDTH: [usize; 3] = [1, 5, 8];
/// Hỏi lại "Có kết quả gì thêm không?" sau bấy nhiêu ngày.
pub const ASK_AGAIN_DAYS: i64 = 21;
/// Số câu app tự hỏi mỗi ngày.
pub const ASKS_A_DAY: usize = 1;
/// Bỏ qua cùng một loại câu hỏi bấy nhiêu lần liền...
pub const SKIPS_TO_REST: usize = 3;
/// ...thì loại đó nghỉ bấy nhiêu ngày.
pub const SKIP_REST_DAYS: i64 = 14;

/// Đếm ngày không chọn giờ thì nhắc lúc này, tính bằng phút trong ngày.
pub const COUNT_AT: Minute = 9 * 60;

/// Một lượt làm Pomodoro dài ít nhất và nhiều nhất bấy nhiêu phút, thêm bớt từng nấc.
pub const POMO_LEAST: u16 = 5;
pub const POMO_MOST: u16 = 180;
pub const POMO_STEP: u16 = 5;
/// Các độ dài bấm một cái là chọn được, cho lượt làm và cho giờ nghỉ.
pub const POMO_WORKS: [u16; 4] = [15, 25, 45, 60];
pub const POMO_RESTS: [u16; 3] = [5, 10, 15];

/// Đếm xuôi dừng hẳn sau bấy nhiêu phút, để quên tắt thì cũng không chạy qua đêm.
pub const FLOW_MOST: u16 = 12 * 60;
/// Đếm xuôi làm bấy nhiêu phút thì được nghỉ một phút, và mỗi lần nghỉ dài ít nhất, nhiều nhất bấy nhiêu phút.
pub const FLOW_PER_REST: u16 = 5;
pub const FLOW_REST_LEAST: u16 = 3;
pub const FLOW_REST_MOST: u16 = 30;

/// Đồ trong Thùng rác được giữ bấy nhiêu ngày.
pub const TRASH_DAYS: i64 = 30;

// ---- Đảo nhỏ, theo mục 3 của docs/game-nuoi-thu.md

/// Bấy nhiêu XP có từ lúc mở đảo thì được một năng lượng.
pub const XP_PER_ENERGY: i64 = 10;
/// Năng lượng tặng lúc mở đảo lần đầu.
pub const GIFT_ENERGY: i64 = 20;
/// Ấp một quả trứng tốn bấy nhiêu năng lượng, và nằm trong ổ bấy nhiêu phút.
pub const NEST_ENERGY: i64 = 8;
pub const NEST_MINUTES: i64 = 12 * 60;
/// Con non ăn bấy nhiêu món ngon, mỗi món một năng lượng, thì thành con nhỡ, rồi thành con lớn. Mỗi ngày một con chỉ ăn
/// được bấy nhiêu món ngon.
pub const MEALS_TO_TEEN: usize = 2;
pub const MEALS_TO_GROW: usize = 8;
pub const TREATS_A_DAY: usize = 2;
/// Trên đảo có nhiều nhất bấy nhiêu con, tính cả trứng.
pub const PETS_MOST: usize = 14;
/// Một đội có nhiều nhất bấy nhiêu con.
pub const CREW_MOST: usize = 3;
/// Mỗi con đúng sở trường thêm bấy nhiêu phần trăm xu. Cộng hết rồi mới làm tròn lên một lần.
pub const CREW_BONUS: i64 = 10;
/// Vùng đã đủ đồ lạ thì mỗi lần gặp đổi thành bấy nhiêu xu.
pub const CURIO_COINS: i64 = 8;
/// Tiêu bấy nhiêu năng lượng ở Đồng Lá Non mà chưa gặp đồ lạ thì chuyến sau chắc chắn có.
pub const MEADOW_PITY: i64 = 32;
/// Tiêu bấy nhiêu năng lượng cho các chuyến đi mà chưa nhặt được trứng thì chuyến sau chắc chắn có.
pub const EGG_PITY: i64 = 80;
/// Số ô đất có sẵn, và giá các ô sau.
pub const PLOTS_FREE: usize = 2;
pub const PLOT_PRICES: [i64; 2] = [200, 300];
/// Sạp hôm nay bày bấy nhiêu món, mỗi món bớt bấy nhiêu phần trăm.
pub const STALL_SIZE: usize = 3;
pub const SALE_OFF: i64 = 25;

/// Một cỡ chuyến thám hiểm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TripRule {
    pub minutes: i64,
    pub energy: i64,
    pub coins: i64,
    /// Khả năng gặp đồ lạ, phần trăm.
    pub find: usize,
    /// Khả năng nhặt được trứng, phần trăm.
    pub egg: usize,
}

pub fn trip_rule(len: TripLen) -> TripRule {
    match len {
        TripLen::Short => TripRule { minutes: 30, energy: 2, coins: 5, find: 10, egg: 2 },
        TripLen::Medium => TripRule { minutes: 3 * 60, energy: 5, coins: 15, find: 30, egg: 8 },
        TripLen::Long => TripRule { minutes: 8 * 60, energy: 8, coins: 26, find: 50, egg: 15 },
    }
}

// ---- Nhà của thú, theo mục 2 của docs/game-nuoi-thu.md. Mỗi thanh từ 0 tới 100, bốn nấc.

/// Thanh nào cũng dừng ở nấc cuối, và Zét trông hộ thì nâng lên ba nấc.
pub const GAUGE_LEAST: f64 = 25.0;
pub const GAUGE_MINDED: f64 = 75.0;
/// Còn từ đây trở xuống là bắt đầu thèm. No trên mức kia thì thôi không ăn món no nữa.
pub const GAUGE_WANT: f64 = 50.0;
pub const GAUGE_FULL: f64 = 90.0;
/// Lúc vừa nở: no, vui, khỏe, sạch. Thấp vừa đủ để nó đòi lần lượt từng việc.
pub const GAUGE_START: [f64; 4] = [40.0, 45.0, 90.0, 70.0];
/// Mỗi giờ thức và mỗi giờ ngủ thì no, vui, khỏe, sạch đổi bấy nhiêu.
pub const GAUGE_AWAKE: [f64; 4] = [-7.0, -4.0, -3.0, 0.0];
pub const GAUGE_ASLEEP: [f64; 4] = [-2.0, 0.0, 12.0, 0.0];
/// Một việc chăm đổi các thanh bấy nhiêu.
pub const GAIN_FULL: [f64; 4] = [25.0, 0.0, 0.0, -4.0];
pub const GAIN_SNACK: [f64; 4] = [5.0, 10.0, 0.0, -4.0];
pub const GAIN_TREAT: [f64; 4] = [25.0, 15.0, 0.0, -4.0];
pub const GAIN_PLAY: [f64; 4] = [0.0, 30.0, -6.0, -12.0];
pub const GAIN_NAP: [f64; 4] = [0.0, 0.0, 40.0, 0.0];
pub const GAIN_STROKE: [f64; 4] = [0.0, 15.0, 0.0, 0.0];
pub const GAIN_WHIM: [f64; 4] = [0.0, 5.0, 0.0, 0.0];
/// Thám hiểm về thì lấm thêm bấy nhiêu.
pub const DIRT_TRIP: f64 = 40.0;
/// Thú thức dậy, bắt đầu buồn ngủ, và tự ngủ lúc mấy phút trong ngày.
pub const PET_WAKES: Minute = 7 * 60;
pub const PET_YAWNS: Minute = 21 * 60;
pub const PET_SLEEPS: Minute = 23 * 60;
pub const NAP_MINUTES: i64 = 30;
/// Không ai chăm bấy nhiêu giờ thì Zét trông hộ.
pub const MINDED_AFTER: i64 = 24;
/// Vuốt lâu tính nhiều nhất một lần trong bấy nhiêu phút.
pub const STROKE_EVERY: i64 = 60;
/// Cùng một món bấy nhiêu lần liền trong ngày thì ngán.
pub const BORED_AFTER: usize = 3;
/// Cứ bấy nhiêu món no thì có một đống phân, nhiều nhất bấy nhiêu đống.
pub const MEALS_PER_POOP: usize = 3;
pub const POOP_MOST: usize = 3;
/// Một trên bấy nhiêu việc chăm ra một khoảnh khắc hiếm. Bấy nhiêu việc liền không gặp thì việc sau chắc chắn có.
pub const MOMENT_ODDS: usize = 12;
pub const MOMENT_PITY: usize = 20;
/// Cứ từ chừng này tới chừng kia việc chăm thì nó làm nũng một lần.
pub const WHIM_EVERY: (usize, usize) = (5, 8);
/// Lúc còn nhỡ, mỗi kiểu chăm được đếm nhiều nhất bấy nhiêu mỗi ngày. Hơn kiểu đứng nhì bấy nhiêu thì ra dạng đó.
pub const LEAN_A_DAY: usize = 3;
pub const FORM_LEAD: usize = 3;
/// Số ngày bên nhau để nghe được chuyện nhỏ thứ nhất, thứ hai, thứ ba của loài.
pub const STORY_DAYS: [usize; 3] = [3, 10, 25];

// ---- Flashcard

/// Nhớ một thẻ thì gặp lại sau bấy nhiêu ngày, mỗi lần nhớ tiếp thì sang số sau. Hết dãy là đã thuộc.
pub const CARD_STEPS: [i64; 6] = [1, 3, 7, 14, 30, 60];
/// Số từ mới mỗi ngày chọn được từ chừng này tới chừng này.
pub const WORDS_LEAST: u8 = 1;
pub const WORDS_MOST: u8 = 30;
/// Từ cất sẵn còn ít hơn bấy nhiêu ngày thì lấy thêm, cho tới đủ bấy nhiêu ngày.
pub const STOCK_LOW: usize = 4;
pub const STOCK_FULL: usize = 10;

// ---- Xu, theo mục 3.11 của docs/game-nuoi-thu.md. Cách tính nằm ở `coins.rs`.

/// Ai cũng có sẵn bấy nhiêu xu, vừa đúng giá của món rẻ nhất trong Shop.
pub const START_COINS: i64 = 40;
/// Cứ bấy nhiêu XP thì được một xu. Việc nhỏ nhất được 10 XP, nên xong việc nào cũng có xu.
pub const XP_PER_COIN: i64 = 10;
/// Ngày nào có làm thì được thêm bấy nhiêu xu, làm ít hay nhiều cũng vậy.
pub const DAY_COINS: i64 = 5;

/// Xu trong Hộp Level khi vừa lên Level này.
pub fn level_box(level: i64) -> i64 {
    50 + 10 * level
}

pub fn effort_xp(effort: Effort) -> i64 {
    (effort.hours() * XP_PER_HOUR) as i64
}
