//! Shop trong Profile: đang bán gì, giá hôm nay, và món nào đã là của người dùng.
//!
//! Đồ cho đảo lấy từ [`GOODS`], widget và đồ làm đẹp thì nằm ở đây. Cửa hàng bên trong widget Đảo nhỏ cũng hỏi giá ở
//! đây, nên một món không bao giờ có hai giá. Mua gì cũng thành một [`Decor`](crate::model::Decor).

use crate::data::Data;
use crate::id;
use crate::isle::{self, GOODS, Good, ISLE};
use crate::model::{CountLook, Decor, Hue, Id};
use crate::progress;
use crate::rewards::{self, Gift};
use crate::rules::{SALE_OFF, STALL_SIZE};
use crate::time::Clock;
use crate::wire::{Local, WidgetKind};
use crate::{t, vi};

/// Widget giúp làm việc thì ai cũng có sẵn, không bán. Bản 1.5.0 trở về trước còn bán chúng, nên xu ai đã trả thì tự về lại
/// ví, xem [`crate::coins::purse`]. Tên lấy từ [`WidgetKind::label`], ở đây chỉ có câu tả.
pub const FREE: [(WidgetKind, &str); 20] = [
    (WidgetKind::Now, vi!("Luôn thấy việc đang làm, xong thì tick ngay tại chỗ.")),
    (WidgetKind::Three, vi!("Ba việc trọng tâm của hôm nay, to và dễ thấy.")),
    (WidgetKind::Resume, vi!("Dừng tay thì ghi một câu, lần sau biết làm tiếp từ đâu.")),
    (WidgetKind::Pile, vi!("Có việc chen ngang thì việc cũ nằm chờ ở đây.")),
    (WidgetKind::Free, vi!("Chọn bạn còn bao lâu, app đưa một việc vừa khít.")),
    (WidgetKind::Flow, vi!("Làm tới khi muốn nghỉ, không cần đặt giờ trước.")),
    (WidgetKind::Soon, vi!("Việc có giờ kế tiếp, đổi màu khi gần tới.")),
    (WidgetKind::Line, vi!("Một vạch mảnh ở mép trên màn hình, chạy theo lượt đang làm.")),
    (WidgetKind::Day, vi!("Hôm nay đã đi tới đâu, việc có giờ nằm ở đoạn nào.")),
    (WidgetKind::Pace, vi!("Mỗi habit còn mấy ngày nữa là đủ tuần này.")),
    (WidgetKind::Days, vi!("Còn bao nhiêu ngày nữa tới Tết, sinh nhật hay ngày nộp bài.")),
    (WidgetKind::Week, vi!("Bảy ngày trên một hàng, bấm ngày nào thì xem việc ngày đó.")),
    (WidgetKind::Park, vi!("Ghi vội một ý lúc đang làm, hết lượt mới xem lại.")),
    (WidgetKind::Log, vi!("Viết một dòng về việc vừa làm được.")),
    (WidgetKind::Month, vi!("Lịch tháng nhỏ, bấm một ngày để xem việc hôm đó.")),
    (WidgetKind::Board, vi!("Board vừa sửa, bấm là mở đúng board đó.")),
    (WidgetKind::Shelf, vi!("Kéo file lại gần để gửi tạm, lúc cần thì mở.")),
    (WidgetKind::Done, vi!("Những việc và habit đã xong hôm nay, mới nhất ở trên.")),
    (WidgetKind::Old, vi!("Mỗi ngày hỏi về một việc cũ: làm, để sau hay thôi.")),
    (WidgetKind::Close, vi!("Từ 18:00, nhìn lại việc đã xong rồi chọn việc cho ngày mai.")),
];

/// Widget cho vui, bán bằng Xu. Món đứng đầu là món Shop bày sẵn trên bục, và nó vừa đúng số xu ai cũng có từ đầu
/// ([`START_COINS`](crate::rules::START_COINS)). Thêm một widget vào app thì ghi nó vào đúng một trong hai danh sách này;
/// widget có từ đầu, Flashcard, Mã xác thực, ô thêm nhanh và thẻ nhắc to thì Cài đặt tự có câu tả riêng.
pub const WIDGETS: [(WidgetKind, Good); 10] = [
    sold(WidgetKind::Break, "widget-break", vi!("Zét rủ nghỉ"), vi!("Làm lâu thì Zét rủ nghỉ, và chờ tới khi bạn ngừng gõ."), 40),
    sold(WidgetKind::Dice, "widget-dice", vi!("Bốc một việc"), vi!("Chưa biết làm gì thì bốc thử một việc nhỏ."), 200),
    sold(WidgetKind::Sound, "widget-sound", vi!("Âm nền"), vi!("Tiếng mưa, sóng biển, quán cà phê để nghe lúc làm việc."), 160),
    sold(WidgetKind::Music, "widget-music", vi!("Nút nhạc"), vi!("Bài đang phát trên máy, kèm nút dừng và chuyển bài."), 160),
    sold(WidgetKind::Mate, "widget-mate", vi!("Zét ngồi làm cùng"), vi!("Zét ngồi làm việc cạnh bạn trong lượt tập trung."), 200),
    sold(WidgetKind::Jar, "widget-jar", vi!("Hũ quà"), vi!("Để dành giờ công sức cho một món quà thật."), 100),
    sold(WidgetKind::Year, "widget-year", vi!("Năm của tôi"), vi!("Mỗi ô một ngày, càng nhiều việc xong càng đậm."), 180),
    sold(WidgetKind::Weeks, "widget-weeks", vi!("Đời theo tuần"), vi!("Mỗi ô một tuần, tô theo Project được làm nhiều nhất."), 240),
    sold(WidgetKind::Photo, "widget-photo", vi!("Khung ảnh"), vi!("Ảnh bạn đã thêm vào Habit, Task hay Profile. Bấm vào để đổi tấm khác."), 150),
    sold(WidgetKind::Strip, "widget-strip", vi!("Đảo nhỏ ở mép dưới"), vi!("Mấy con thú của bạn đi lại ở mép dưới màn hình."), 240),
];

const fn sold(kind: WidgetKind, code: &'static str, name: &'static str, line: &'static str, price: i64) -> (WidgetKind, Good) {
    (kind, Good { code, name, line, price })
}

/// Đồ làm đẹp: hình nền, kiểu thẻ, ảnh bìa, đồ đeo, trứng và icon app, mỗi món mua một lần. Món nào đã ở đây thì không
/// Level nào tặng, để quà lên Level vẫn là thứ chỉ có được nhờ làm việc. Tên phải trùng với tên ở nơi vẽ món đó. Loại nào
/// cũng có món rẻ mua được trong tuần đầu và món đắt để dành, xem mục 3.11 của docs/game-nuoi-thu.md.
pub const DRESS: [(Gift, Good); 33] = [
    wall("hoa-cuc", "wall-hoa-cuc", vi!("Cúc trắng"), vi!("Cúc trắng rắc đều, nhìn là thấy sáng sủa."), 120),
    wall("trai-cay", "wall-trai-cay", vi!("Trái cây"), vi!("Cam, dưa, dâu và một quả chuối lạc bầy."), 160),
    wall("meo-ngu", "wall-meo-ngu", vi!("Mèo ngủ"), vi!("Mấy chục con mèo, không con nào chịu dậy."), 220),
    wall("zet", "wall-zet", vi!("Zét khắp nơi"), vi!("Zét, Zét, và thêm vài Zét nữa."), 300),
    wall("ruong-lua", "wall-ruong-lua", vi!("Ruộng lúa"), vi!("Lúa đang trổ, gió chạy từng luống."), 360),
    wall("vinh-dao", "wall-vinh-dao", vi!("Vịnh đảo"), vi!("Đảo đá, buồm nâu, nước lặng như gương."), 450),
    wall("dem-tuyet", "wall-dem-tuyet", vi!("Đêm tuyết"), vi!("Tuyết phủ mái nhà, cửa sổ nào cũng sáng đèn."), 600),
    dress(Gift::Look(CountLook::Airmail), "look-airmail", vi!("Bưu thiếp"), vi!("Viền xanh đỏ như phong bì gửi từ xa về."), 100),
    dress(Gift::Look(CountLook::Melon), "look-melon", vi!("Dưa hấu"), vi!("Mỗi ngày trôi qua là một miếng."), 140),
    dress(Gift::Look(CountLook::Comic), "look-comic", vi!("Truyện tranh"), vi!("Chấm in, viền đậm, con số nói rất to."), 200),
    dress(Gift::Look(CountLook::Cloud), "look-cloud", vi!("Mây bồng"), vi!("Đếm ngày trên một bầu trời quang."), 280),
    cover("ca-phe", "cover-ca-phe", vi!("Quán cà phê"), vi!("Bàn cạnh cửa sổ, ly còn bốc khói."), 120),
    cover("ruong-bac-thang", "cover-ruong-bac-thang", vi!("Ruộng bậc thang"), vi!("Từng bậc nước, bậc nào cũng có một mảnh trời."), 180),
    cover("thu-vien", "cover-thu-vien", vi!("Thư viện"), vi!("Kệ sách cao tới trần, và một cái thang."), 240),
    cover("cho-noi", "cover-cho-noi", vi!("Chợ nổi"), vi!("Ghe đầy trái cây, chợ tan trước khi nắng gắt."), 320),
    cover("trung-thu", "cover-trung-thu", vi!("Đêm Trung thu"), vi!("Trăng tròn và một hàng đèn lồng."), 450),
    dress(Gift::Wear("non-la"), "wear-non-la", vi!("Nón lá"), vi!("Che nắng, che mưa, quạt cũng được."), 90),
    dress(Gift::Wear("khan-ran"), "wear-khan-ran", vi!("Khăn rằn"), vi!("Ca rô trắng đen, quàng vào là thấy miền Tây."), 90),
    dress(Gift::Wear("kinh-hoa"), "wear-kinh-hoa", vi!("Kính bông hoa"), vi!("Nhìn đời qua hai bông hoa."), 100),
    dress(Gift::Wear("mu-nam"), "wear-mu-nam", vi!("Mũ nấm"), vi!("Đứng yên trong rừng thì không ai nhận ra."), 120),
    dress(Gift::Wear("vong-co-hoa"), "wear-vong-co-hoa", vi!("Vòng cổ hoa"), vi!("Đeo vào là đi nghỉ, dù vẫn ở nhà."), 140),
    dress(Gift::Wear("kinh-cau-vong"), "wear-kinh-cau-vong", vi!("Kính cầu vồng"), vi!("Bảy màu, thiếu màu nào thì tự tưởng tượng."), 180),
    dress(Gift::Wear("tai-tho"), "wear-tai-tho", vi!("Băng đô tai thỏ"), vi!("Thỏ Lá đeo vào thì có bốn cái tai."), 220),
    dress(Gift::Wear("phao-boi"), "wear-phao-boi", vi!("Phao bơi"), vi!("Phòng khi trong nhà có nước."), 260),
    dress(Gift::Egg("ech-mua"), "egg-ech-mua", vi!("Trứng Ếch Mưa"), vi!("Vỏ trứng lúc nào cũng hơi ướt."), 500),
    dress(Gift::Egg("nhim-dau"), "egg-nhim-dau", vi!("Trứng Nhím Dâu"), vi!("Thơm mùi dâu, và hơi nhọn."), 800),
    icon("keo", "icon-keo", vi!("Tiệm kẹo"), vi!("Hồng, ngọt, và một rừng cốm màu."), 150),
    icon("meo", "icon-meo", vi!("Mèo mướp"), vi!("Có tai, có ria, và rất hay làm ngơ."), 220),
    icon("phu-thuy", "icon-phu-thuy", vi!("Phù thủy"), vi!("Đội mũ nhọn, tick một cái là việc biến mất."), 280),
    icon("tra-sua", "icon-tra-sua", vi!("Trà sữa"), vi!("Ít đường, nhiều trân châu."), 360),
    icon("pixel", "icon-pixel", vi!("Tám bit"), vi!("Zét bước ra từ một cái máy chơi game cũ."), 480),
    icon("tet", "icon-tet", vi!("Mùng Một"), vi!("Nền đỏ, hoa mai, và một phong bao."), 650),
    icon("pho", "icon-pho", vi!("Tô phở"), vi!("Tô phở nóng, Zét ngồi trong đó."), 900),
];

const fn dress(thing: Gift, code: &'static str, name: &'static str, line: &'static str, price: i64) -> (Gift, Good) {
    (thing, Good { code, name, line, price })
}

const fn wall(art: &'static str, code: &'static str, name: &'static str, line: &'static str, price: i64) -> (Gift, Good) {
    dress(Gift::Wall { code: art, name }, code, name, line, price)
}

const fn cover(art: &'static str, code: &'static str, name: &'static str, line: &'static str, price: i64) -> (Gift, Good) {
    dress(Gift::Cover { code: art, name }, code, name, line, price)
}

const fn icon(art: &'static str, code: &'static str, name: &'static str, line: &'static str, price: i64) -> (Gift, Good) {
    dress(Gift::Icon { code: art, name }, code, name, line, price)
}

/// Widget này bán dưới tên và giá nào. `None` là có sẵn.
pub fn good(kind: WidgetKind) -> Option<Good> {
    WIDGETS.iter().find(|w| w.0 == kind).map(|w| w.1)
}

/// Câu tả của một widget, dùng chung cho Shop và Cài đặt. `None` là widget Cài đặt tự tả.
pub fn line(kind: WidgetKind) -> Option<&'static str> {
    FREE.iter().find(|w| w.0 == kind).map(|w| w.1).or_else(|| good(kind).map(|g| g.line))
}

/// Mã này là của một widget từng bán mà nay ai cũng có sẵn.
pub(crate) fn is_freed(code: &str) -> bool {
    code.strip_prefix("widget-").is_some_and(|name| FREE.iter().any(|w| w.0.as_str() == name))
}

/// Món mang mã này là thứ gì. `None` là đồ cho đảo.
pub fn thing_of(code: &str) -> Option<Gift> {
    let widget = WIDGETS.iter().find(|w| w.1.code == code).map(|w| Gift::Widget(w.0));
    widget.or_else(|| DRESS.iter().find(|d| d.1.code == code).map(|d| d.0))
}

/// Thứ này bán dưới tên và giá nào. `None` là Shop không bán.
fn sold_as(thing: Gift) -> Option<Good> {
    match thing {
        Gift::Widget(kind) => good(kind),
        _ => DRESS.iter().find(|d| d.0 == thing).map(|d| d.1),
    }
}

/// Level tặng món này, xem [`rewards`]. `None` là không Level nào tặng.
pub fn gift_level(code: &str) -> Option<i64> {
    thing_of(code).and_then(rewards::level_of)
}

/// Một thứ chưa dùng được, và cách để có nó.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// Quà của Level này.
    Level(i64),
    /// Mua ở Shop.
    Shop(Good),
}

impl Lock {
    /// Chữ ngắn để dán lên hình mẫu: "Level 14", "120 xu".
    pub fn tag(&self) -> String {
        match self {
            Lock::Level(n) => format!("Level {n}"),
            Lock::Shop(good) => t!("{} xu", good.price),
        }
    }

    /// Câu trả lời khi người dùng bấm vào món đang khóa.
    pub fn tell(&self, name: &str) -> String {
        match self {
            Lock::Level(level) => t!("“{}” là quà của Level {level}", name, level),
            Lock::Shop(good) => t!("“{}” có bán trong Shop, giá {} xu", name, good.price),
        }
    }
}

/// Hỏi từng thứ xem còn khóa không. `None` là dùng được: ai cũng có, Level đã tặng, hoặc đã mua. Level chỉ tính một lần cho
/// cả loạt câu hỏi.
pub fn locks(data: &Data) -> impl Fn(Gift) -> Option<Lock> + '_ {
    let level = progress::level(data).level;
    move |thing| {
        let gift = rewards::level_of(thing);
        let good = sold_as(thing);
        if gift.is_some_and(|n| level >= n) || good.is_some_and(|g| owned(data, g.code).next().is_some()) {
            return None;
        }
        good.map(Lock::Shop).or(gift.map(Lock::Level))
    }
}

/// Những quả trứng đã mua: mã món và loài.
pub(crate) fn eggs(data: &Data) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
    let egg = |d: &(Gift, Good)| if let Gift::Egg(sp) = d.0 { Some((d.1.code, sp)) } else { None };
    DRESS.iter().filter_map(egg).filter(move |(code, _)| owned(data, code).next().is_some())
}

const HUES: [Hue; 6] = [Hue::Yellow, Hue::Mint, Hue::Coral, Hue::Sky, Hue::Grape, Hue::Pink];

/// Màu thẻ của widget thứ `i`, khác màu của chính widget đó để hình nổi lên.
fn card_hue(i: usize, kind: WidgetKind) -> Hue {
    let hue = HUES[i % HUES.len()];
    if hue == kind.look().1 { HUES[(i + 3) % HUES.len()] } else { hue }
}

/// Một món trong Shop, giá và tình trạng tính cho lúc này.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ware {
    pub good: Good,
    /// Món này là thứ gì. `None` là đồ cho đảo, mua mấy cái cũng được. Mọi thứ khác chỉ mua một lần.
    pub thing: Option<Gift>,
    pub hue: Hue,
    /// Giá đang bán. Giá gốc là `good.price`.
    pub price: i64,
    /// Đang ở Sạp hôm nay, và đang được giữ lại ở đó.
    pub sale: bool,
    pub kept: bool,
    /// Đang có mấy cái.
    pub have: usize,
    /// Widget đang bật từ trước khi có Shop, nên khỏi mua.
    pub given: bool,
    /// Level tặng món này, và đã tới Level đó chưa.
    pub gift: Option<i64>,
    pub gifted: bool,
    /// Quả trứng đã vào ổ, nên không trả lại được nữa.
    pub nested: bool,
}

impl Ware {
    /// Đã là của người dùng, không mua thêm được nữa.
    pub fn is_mine(&self) -> bool {
        self.given || self.gifted || (self.thing.is_some() && self.have > 0)
    }

    pub fn widget(&self) -> Option<WidgetKind> {
        if let Some(Gift::Widget(kind)) = self.thing { Some(kind) } else { None }
    }

    /// Loại của món, để ghi lên thẻ và lên đầu nhóm.
    pub fn kind(&self) -> &'static str {
        match self.thing {
            Some(Gift::Widget(_)) => "Widget",
            Some(Gift::Wall { .. }) => t!("Hình nền"),
            Some(Gift::Icon { .. }) => t!("Icon app"),
            Some(Gift::Look(_)) => t!("Thẻ đếm ngày"),
            Some(Gift::Cover { .. }) => t!("Ảnh bìa"),
            Some(Gift::Wear(_)) => t!("Đồ đeo"),
            Some(Gift::Egg(_)) => t!("Trứng"),
            Some(Gift::Coins(_)) | None => t!("Đồ cho đảo"),
        }
    }
}

/// Mọi món: widget, rồi đồ làm đẹp, rồi đồ cho đảo. `given` là [`Local::given`] của máy này.
pub fn wares(data: &Data, clock: &Clock, given: &[WidgetKind]) -> Vec<Ware> {
    let (stall, kept, level) = (stall(data, clock), kept(data), progress::level(data).level);
    let ware = |good: Good, thing: Option<Gift>, hue: Hue| {
        let sale = stall.contains(&good.code);
        let price = if sale { good.price * (100 - SALE_OFF) / 100 } else { good.price };
        let gift = thing.and_then(rewards::level_of);
        Ware {
            good,
            thing,
            hue,
            price,
            sale,
            kept: sale && kept == Some(good.code),
            have: owned(data, good.code).count(),
            given: matches!(thing, Some(Gift::Widget(kind)) if given.contains(&kind)),
            gift,
            gifted: gift.is_some_and(|n| level >= n),
            nested: isle::bought_egg(data, good.code).is_some(),
        }
    };
    const ISLE_HUES: [Hue; 8] = [Hue::Yellow, Hue::Coral, Hue::Grape, Hue::Pink, Hue::Mint, Hue::Pink, Hue::Coral, Hue::Sky];
    let widgets = WIDGETS.iter().enumerate().map(|(i, (kind, good))| ware(*good, Some(Gift::Widget(*kind)), card_hue(i, *kind)));
    let dress = DRESS.iter().enumerate().map(|(i, (thing, good))| ware(*good, Some(*thing), HUES[i % HUES.len()]));
    widgets.chain(dress).chain(GOODS.iter().zip(ISLE_HUES).map(|(good, hue)| ware(*good, None, hue))).collect()
}

pub fn ware(data: &Data, clock: &Clock, code: &str) -> Option<Ware> {
    wares(data, clock, &[]).into_iter().find(|w| w.good.code == code)
}

/// Mã của những món lên Sạp được: đồ cho đảo và đồ làm đẹp. Widget thì không, vì nó là đồ dùng, không phải đồ chơi.
fn fair() -> impl Iterator<Item = &'static str> {
    GOODS.iter().map(|g| g.code).chain(DRESS.iter().map(|d| d.1.code))
}

/// Những món bớt giá hôm nay. Sạp chỉ bày món chưa từng mua, đổi lúc bắt đầu ngày mới. Món đang giữ thì ở lại tới khi mua.
/// Mua xong thì chỗ đó để trống tới hôm sau.
pub fn stall(data: &Data, clock: &Clock) -> Vec<&'static str> {
    let today = clock.today();
    let opens = Some(clock.start_of(today));
    let bought = |code: &str| data.decors.values().filter(|d| d.item == code).map(|d| d.created).min();
    let mut out: Vec<&str> = fair().filter(|code| bought(code).is_none_or(|at| at >= opens)).collect();
    out.sort_by_key(|code| id::roll(&["stall", &today.to_string(), code], 1_000_000));
    // Món đang giữ mà hôm nay không bốc trúng thì đứng đầu, không chen vào giữa hai món mới.
    if let Some(at) = kept(data).and_then(|k| out.iter().position(|code| *code == k)).filter(|at| *at >= STALL_SIZE) {
        let k = out.remove(at);
        out.insert(0, k);
    }
    out.truncate(STALL_SIZE);
    out.retain(|code| bought(code).is_none());
    out
}

fn kept(data: &Data) -> Option<&'static str> {
    let kept = &data.isles.get(ISLE)?.kept;
    fair().find(|code| code == kept)
}

fn owned<'a>(data: &'a Data, code: &'a str) -> impl Iterator<Item = &'a Decor> {
    data.decors.values().filter(move |d| d.item == code && d.returned.is_none())
}

/// Bấm "Trả lại" ở Shop thì trả cái nào: cái đang cất trước, rồi mới tới cái đang đặt trên đảo, mới mua trước.
pub fn to_return<'a>(data: &'a Data, code: &'a str) -> Option<&'a Decor> {
    owned(data, code).max_by_key(|d| (d.at.is_none(), d.created, &d.id))
}

/// Bản ghi của một món chỉ mua một lần. Id tính ra được, nên hai máy cùng mua thì vẫn là một món và chỉ trả một lần.
pub(crate) fn single_id(code: &str) -> Id {
    id::derived(&["shop", code])
}

/// Người dùng bật được widget này chưa. Widget đang bật từ trước khi có Shop thì vẫn là của họ, và có món thì một Level tặng.
pub fn has_widget(data: &Data, local: &Local, kind: WidgetKind) -> bool {
    local.given.contains(&kind) || locks(data)(Gift::Widget(kind)).is_none()
}

/// Mã icon app đang dùng trên máy này, trống là icon gốc. Món mua ở Shop mà đã trả lại, kể cả trả ở máy khác, thì về icon
/// gốc.
pub fn app_icon<'a>(data: &Data, local: &'a Local) -> &'a str {
    let mine = |(thing, good): &(Gift, Good)| match thing {
        Gift::Icon { code, .. } if *code == local.icon => owned(data, good.code).next().is_some(),
        _ => true,
    };
    if DRESS.iter().all(mine) { &local.icon } else { "" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::START_COINS;
    use crate::wire::WidgetGroup;

    #[test]
    fn a_widget_is_basic_or_free_or_sold_and_never_two_of_them() {
        for kind in WidgetKind::ALL {
            let basic = kind.group() == WidgetGroup::Main || matches!(kind, WidgetKind::Quick | WidgetKind::Loud | WidgetKind::Flash | WidgetKind::Codes);
            let free = FREE.iter().filter(|w| w.0 == kind).count();
            let sold = WIDGETS.iter().filter(|w| w.0 == kind).count();
            assert_eq!(usize::from(basic) + free + sold, 1, "{kind:?}");
            assert_eq!(line(kind).is_some(), !basic, "{kind:?}");
            // Có sẵn là dùng được ngay, không cần xu hay Level.
            assert_eq!(locks(&Data::default())(Gift::Widget(kind)).is_none(), sold == 0, "{kind:?}");
            if let Some(g) = good(kind) {
                assert_eq!((g.code, g.name), (format!("widget-{}", kind.as_str()).as_str(), kind.label()));
            }
        }
    }

    #[test]
    fn a_newcomer_can_buy_the_first_widget_at_once() {
        assert_eq!(WIDGETS[0].1.price, START_COINS);
        assert!(WIDGETS.iter().all(|w| w.1.price >= START_COINS));
    }

    #[test]
    fn only_a_widget_that_was_sold_before_counts_as_freed() {
        assert!(["widget-now", "widget-week", "widget-done"].into_iter().all(is_freed));
        assert!(!["widget-jar", "widget-note", "widget-", "week", "wall-zet", "cay-tao"].into_iter().any(is_freed));
    }

    #[test]
    fn dress_goods_are_real_and_never_given_by_a_level() {
        let mut codes: Vec<&str> = WIDGETS.iter().map(|w| w.1.code).chain(fair()).collect();
        for (thing, good) in DRESS {
            assert_eq!((thing_of(good.code), rewards::level_of(thing)), (Some(thing), None), "{}", good.code);
            assert_eq!(locks(&Data::default())(thing), Some(Lock::Shop(good)));
            match thing {
                Gift::Wear(code) => assert!(isle::wear_of(code).is_some_and(|w| w.name == good.name && w.need == isle::Need::Shop(code)), "{code}"),
                Gift::Egg(sp) => assert!(thing.name() == good.name && isle::species(sp).is_some_and(|s| !s.wild), "{sp}"),
                Gift::Look(look) => assert_eq!(look.label(), good.name),
                Gift::Wall { name, .. } | Gift::Cover { name, .. } | Gift::Icon { name, .. } => assert_eq!(name, good.name),
                Gift::Widget(_) | Gift::Coins(_) => panic!("{} không phải đồ làm đẹp", good.code),
            }
        }
        for w in isle::WEARS {
            assert_eq!(matches!(w.need, isle::Need::Shop(_)), sold_as(Gift::Wear(w.code)).is_some(), "{}", w.code);
        }
        codes.sort_unstable();
        assert!(codes.windows(2).all(|c| c[0] != c[1]));
    }

    #[test]
    fn an_icon_that_went_back_to_the_shop_is_no_longer_the_app_icon() {
        let mut data = Data::default();
        let on = |icon: &str| Local { icon: icon.into(), ..Local::default() };
        // Icon ai cũng có và icon của Level thì không phải mua.
        assert_eq!(["", "dem", "vang"].map(|c| app_icon(&data, &on(c)) == c), [true; 3]);
        assert_eq!(app_icon(&data, &on("pho")), "");
        let decor = Decor { id: single_id("icon-pho"), item: "icon-pho".into(), ..Decor::default() };
        data.decors.insert(decor.id.clone(), decor);
        assert_eq!(app_icon(&data, &on("pho")), "pho");
    }
}
