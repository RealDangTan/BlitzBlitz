//! Nội dung của nhà thú: món ăn, trò chơi, khoảnh khắc hiếm, trò nũng, trò học được, đồ đeo và chuyện nhỏ. Chép từ mục
//! 5.10 tới 5.18 của docs/game-nuoi-thu.md.
//!
//! Như `pack.rs`: mã đã phát hành thì không đổi, thêm nội dung là thêm một dòng ở cuối bảng. Hình của món ăn, đồ đeo và
//! vật nhỏ nằm trong `ui/widgets/src/parts/art`.

use crate::model::CareAct;
use crate::vi;

/// Một đoạn diễn: con thú làm nét mặt này trong bấy nhiêu mili giây. Tên nét mặt ở mục 5.13.
pub type Beat = (&'static str, u32);

/// Loại món ăn, cũng là ngăn trên mặt quầy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Course {
    /// Món no: miễn phí, cho no.
    Full,
    /// Đồ vặt: miễn phí, cho vui.
    Snack,
    /// Món ngon: một năng lượng, cho lớn.
    Treat,
}

impl Course {
    pub const ALL: [Course; 3] = [Course::Full, Course::Snack, Course::Treat];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Food {
    pub code: &'static str,
    pub name: &'static str,
    pub course: Course,
    /// Ăn vào thì sao.
    pub line: &'static str,
}

const fn food(code: &'static str, course: Course, name: &'static str, line: &'static str) -> Food {
    Food { code, name, course, line }
}

/// Món ưa và món chê của mỗi con bốc trong bấy nhiêu món đầu của [`FOODS`]. Thêm món thì giữ nguyên số này, không thì mọi
/// con đang sống đổi khẩu vị.
pub(super) const TASTED: usize = 30;

pub const FOODS: [Food; 30] = [
    food("com-nam", Course::Full, vi!("Cơm nắm"), vi!("Dính một hạt trên mũi, nó để dành.")),
    food("khoai-nuong", Course::Full, vi!("Khoai nướng"), vi!("Vừa thổi vừa ăn, vừa kêu nóng.")),
    food("la-non", Course::Full, vi!("Lá non"), vi!("Nhai rau ráu, nghe như đi trên lá khô.")),
    food("banh-mi", Course::Full, vi!("Bánh mì"), vi!("Cắn một miếng, vụn bay khắp bếp.")),
    food("pho", Course::Full, vi!("Phở"), vi!("Hút một sợi dài mãi không hết.")),
    food("xoi-gac", Course::Full, vi!("Xôi gấc"), vi!("Miệng đỏ như vừa tô son.")),
    food("ngo-luoc", Course::Full, vi!("Ngô luộc"), vi!("Gặm thẳng hàng như máy đánh chữ.")),
    food("trung-op", Course::Full, vi!("Trứng ốp"), vi!("Ăn hết lòng trắng, ngắm lòng đỏ một lúc.")),
    food("banh-chung", Course::Full, vi!("Bánh chưng"), vi!("Bóc lá xong thì trên người toàn nếp.")),
    food("goi-cuon", Course::Full, vi!("Gỏi cuốn"), vi!("Cầm như ống nhòm, nhìn bạn rồi mới ăn.")),
    food("hat-rang", Course::Snack, vi!("Hạt rang"), vi!("Tung lên rồi đớp. Trượt một hạt, coi như không có.")),
    food("qua-mong", Course::Snack, vi!("Quả mọng"), vi!("Miệng tím tới tận mang tai.")),
    food("keo-mam", Course::Snack, vi!("Kẹo mầm"), vi!("Kéo sợi dài, rồi vướng luôn vào sợi kẹo.")),
    food("bong-ngo", Course::Snack, vi!("Bắp rang"), vi!("Một hạt nổ muộn, nó nhảy dựng lên.")),
    food("banh-quy", Course::Snack, vi!("Bánh quy"), vi!("Vặn đôi ra, liếm phần kem trước.")),
    food("chuoi", Course::Snack, vi!("Chuối"), vi!("Bóc vỏ rất khéo, rồi suýt trượt vì cái vỏ.")),
    food("dau-tay", Course::Snack, vi!("Dâu tây"), vi!("Nhổ cái cuống ra như nhổ neo.")),
    food("tao-do", Course::Snack, vi!("Táo đỏ"), vi!("Cắn một miếng, soi mình vào phần còn bóng.")),
    food("keo-bong", Course::Snack, vi!("Kẹo bông"), vi!("Tan trước khi nó kịp nhai, nên nó nhai không khí.")),
    food("banh-gao", Course::Snack, vi!("Bánh gạo"), vi!("Rộp một tiếng, nó tưởng ai gõ cửa.")),
    food("banh-mat", Course::Treat, vi!("Bánh mật"), vi!("Nhắm tịt mắt, không cho ai nói gì.")),
    food("nam-nuong", Course::Treat, vi!("Nấm nướng"), vi!("Rưng rưng vì ngon.")),
    food("dua-mat", Course::Treat, vi!("Dưa mát"), vi!("Phun hạt, đếm xem được mấy hạt.")),
    food("che-dau", Course::Treat, vi!("Chè đậu"), vi!("Húp sạch rồi úp bát lên đầu.")),
    food("sup-bi", Course::Treat, vi!("Súp bí"), vi!("Quanh miệng có bộ râu màu cam.")),
    food("kem-tuyet", Course::Treat, vi!("Kem tuyết"), vi!("Buốt đầu, nhăn mặt, rồi ăn tiếp.")),
    food("banh-flan", Course::Treat, vi!("Bánh flan"), vi!("Chọc nhẹ cho nó rung, cười, rồi mới ăn.")),
    food("banh-trung-thu", Course::Treat, vi!("Bánh trung thu"), vi!("Tìm lòng đỏ như tìm kho báu.")),
    food("tra-sua", Course::Treat, vi!("Trà sữa"), vi!("Hút trúng ba viên một lúc, hai má phồng lên.")),
    food("banh-kem", Course::Treat, vi!("Bánh kem"), vi!("Thổi nến trước, dù không có cây nến nào.")),
];

pub fn food_of(code: &str) -> Option<&'static Food> {
    FOODS.iter().find(|f| f.code == code)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Game {
    pub code: &'static str,
    pub name: &'static str,
    /// Chơi thế nào, một câu.
    pub line: &'static str,
    /// Điểm đếm bằng gì.
    pub unit: &'static str,
}

pub const GAMES: [Game; 6] = [
    Game { code: "nem-bong", name: vi!("Ném bóng"), line: vi!("Quăng bóng đi, nó chạy theo đội đầu."), unit: vi!("lần đội trúng") },
    Game { code: "hung-qua", name: vi!("Hứng quả"), line: vi!("Đưa chuột qua lại, nó chạy theo hứng quả rơi."), unit: vi!("quả") },
    Game { code: "nhay-may", name: vi!("Nhảy mây"), line: vi!("Nó tự nhún, bạn lái trái phải để lên thật cao."), unit: vi!("đám mây") },
    Game { code: "doan-ben", name: vi!("Đoán bên"), line: vi!("Nó sắp nhìn sang đâu? Nhìn kỹ thì có dấu hiệu."), unit: vi!("lần đúng") },
    Game { code: "trao-vo", name: vi!("Tráo vỏ ốc"), line: vi!("Nó trốn dưới một vỏ ốc. Nhìn theo cái vỏ đó."), unit: vi!("lượt tìm ra") },
    Game { code: "nho-tieng", name: vi!("Nhớ tiếng"), line: vi!("Nó hát vài nốt, bạn bấm lại đúng thứ tự."), unit: vi!("nốt") },
];

pub fn game(code: &str) -> Option<&'static Game> {
    GAMES.iter().find(|g| g.code == code)
}

/// Một cảnh không thấy lần nào cũng gặp. Thấy rồi thì nằm trong sổ, bấm vào là xem lại.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub code: &'static str,
    /// Gặp lúc đang làm việc này.
    pub act: CareAct,
    pub name: &'static str,
    pub line: &'static str,
    pub beats: &'static [Beat],
    /// Vật nhỏ hiện cạnh nó. Trống là không có.
    pub prop: &'static str,
}

const fn moment(act: CareAct, code: &'static str, name: &'static str, line: &'static str, prop: &'static str, beats: &'static [Beat]) -> Moment {
    Moment { code, act, name, line, beats, prop }
}

pub const MOMENTS: [Moment; 44] = [
    // Ăn
    moment(CareAct::Eat, "hat-hoi", vi!("Hắt hơi"), vi!("Nó hắt hơi. Miếng ăn bay lên, rồi rơi trúng miệng."), "banh", &[("ngac-nhien", 900), ("giu-nuoc", 500), ("ha-mieng", 1100), ("nhai", 1500), ("vui", 1200)]),
    moment(CareAct::Eat, "chia-ban", vi!("Phần của bạn"), vi!("Nó bẻ đôi miếng bánh, đẩy một nửa về phía bạn."), "nua-banh", &[("nhai", 1200), ("idle", 1000), ("them-choi", 1400), ("vui", 1800)]),
    moment(CareAct::Eat, "ngu-guc", vi!("Ngủ gục"), vi!("Đang nhai thì nó ngủ luôn, mặt úp vào bát."), "bat", &[("nhai", 1200), ("buon-ngu", 1800), ("ngu", 2600), ("ngac-nhien", 700), ("nhai", 900)]),
    moment(CareAct::Eat, "bong-bong", vi!("Bong bóng"), vi!("Nó ợ ra một cái bong bóng, rồi ngồi nhìn theo mãi."), "bong-bong", &[("no-cang", 1200), ("ngac-nhien", 900), ("ha-mieng", 1500), ("mung", 1500)]),
    moment(CareAct::Eat, "doi-bat", vi!("Cái mũ mới"), vi!("Nó úp bát lên đầu và tin đó là mũ."), "mu-bat", &[("nhai", 900), ("vui", 1200), ("mua", 2200), ("happy", 1000)]),
    moment(CareAct::Eat, "kien-khieng", vi!("Của để dành"), vi!("Nó giấu một miếng sau lưng. Quay lại thì kiến đã khiêng đi."), "kien", &[("them-an", 1200), ("quay-lung", 1500), ("ngac-nhien", 1000), ("doi", 1800)]),
    moment(CareAct::Eat, "nhai-nhip", vi!("Nhai có nhịp"), vi!("Nó nhai đúng nhịp một bài hát mà chỉ nó nghe thấy."), "not-nhac", &[("nhai", 1200), ("mua", 1800), ("nhai", 1000), ("mua", 1400)]),
    moment(CareAct::Eat, "hat-tieu", vi!("Hạt tiêu"), vi!("Nó cắn trúng một hạt tiêu. Cả mặt nóng bừng."), "lua", &[("nhai", 900), ("ngac-nhien", 700), ("le", 1700), ("giu-nuoc", 700), ("nhai", 1000)]),
    moment(CareAct::Eat, "chim-xin", vi!("Khách không mời"), vi!("Một con chim đậu xuống, xin đúng một hạt rồi bay."), "chim", &[("nhai", 900), ("ngac-nhien", 900), ("lim-dim", 1500), ("vui", 1500)]),
    moment(CareAct::Eat, "liem-guong", vi!("Soi vào thìa"), vi!("Nó thấy mặt mình trong cái thìa, lộn ngược. Nó cúi đầu chào."), "thia", &[("them-an", 1000), ("tron-mat", 1400), ("che", 900), ("vui", 1500)]),
    // Chơi
    moment(CareAct::Play, "bong-dinh", vi!("Bóng ở đâu?"), vi!("Quả bóng kẹt trên đầu, mà nó đi tìm khắp nơi."), "bong", &[("ngac-nhien", 900), ("lam", 1500), ("tron-mat", 1400), ("doi", 1200), ("vui", 1200)]),
    moment(CareAct::Play, "nga-dep", vi!("Cố ý đấy"), vi!("Nó vấp, lộn một vòng, rồi đứng dậy như đã tập từ trước."), "sao", &[("ngac-nhien", 500), ("lan", 900), ("idle", 900), ("vui", 1800)]),
    moment(CareAct::Play, "tha-nham", vi!("Gần giống bóng"), vi!("Nó tha về một chiếc giày, đặt xuống rất tự hào."), "giay", &[("mung", 1200), ("vui", 1300), ("tron-mat", 1200), ("lim-dim", 1300)]),
    moment(CareAct::Play, "hai-bong", vi!("Bóng đẻ bóng"), vi!("Bóng nảy lên một quả, rơi xuống hai quả. Chính nó cũng không hiểu."), "hai-bong", &[("tron-mat", 1500), ("ngac-nhien", 800), ("tron-mat", 1200), ("mung", 1300)]),
    moment(CareAct::Play, "buom-dau", vi!("Đừng thở"), vi!("Một con bướm đậu lên mũi. Nó nín thở tới khi bướm bay."), "buom", &[("ngac-nhien", 700), ("phong", 2600), ("giu-nuoc", 500), ("vui", 1300)]),
    moment(CareAct::Play, "thi-bong", vi!("Về nhì"), vi!("Nó chạy thi với cái bóng của mình, và về nhì."), "co", &[("mung", 1500), ("happy", 1500), ("ngac-nhien", 700), ("doi", 1500)]),
    moment(CareAct::Play, "an-mung", vi!("Ăn mừng"), vi!("Chưa ghi bàn nào mà nó đã chạy một vòng ăn mừng."), "phao", &[("mung", 1300), ("lan", 900), ("mua", 1800), ("vui", 1000)]),
    moment(CareAct::Play, "chong-mat", vi!("Chóng mặt"), vi!("Nó đuổi theo cái đuôi năm vòng, rồi cả căn phòng quay tiếp."), "sao-quay", &[("lan", 900), ("lan", 900), ("buon-ngu", 1600), ("le", 1200)]),
    moment(CareAct::Play, "tu-choi", vi!("Trốn tìm một mình"), vi!("Nó tự trốn, tự đi tìm, rồi mừng rỡ khi tìm ra mình."), "dau-hoi", &[("quay-lung", 1500), ("tron-mat", 1300), ("ngac-nhien", 600), ("mung", 1500)]),
    // Tắm
    moment(CareAct::Wash, "rau-bot", vi!("Cụ già"), vi!("Bọt dính thành bộ râu. Nó vuốt râu, gật gù."), "rau", &[("idle", 900), ("lim-dim", 1700), ("no-cang", 1500), ("vui", 1200)]),
    moment(CareAct::Wash, "vit-la", vi!("Vịt lạ"), vi!("Một con vịt lạ bơi ngang bồn tắm, không nói gì."), "vit", &[("idle", 900), ("tron-mat", 2200), ("ngac-nhien", 800), ("vui", 1200)]),
    moment(CareAct::Wash, "toc-dung", vi!("Kiểu tóc mới"), vi!("Bọt dựng đứng trên đầu. Nó đòi để nguyên vậy đi ngủ."), "bot-cao", &[("cuoi", 1300), ("mua", 1700), ("vui", 1500)]),
    moment(CareAct::Wash, "hat-tam", vi!("Ca sĩ phòng tắm"), vi!("Nó hát một bài, chỉ có một chữ, từ đầu tới cuối."), "not-nhac", &[("ngap", 1200), ("mua", 1800), ("ngap", 1300), ("vui", 1200)]),
    moment(CareAct::Wash, "cau-vong", vi!("Cầu vồng nhỏ"), vi!("Nước bắn lên thành một cái cầu vồng vừa đúng cỡ của nó."), "cau-vong", &[("ngac-nhien", 800), ("ha-mieng", 1700), ("suong", 900), ("mung", 1400)]),
    moment(CareAct::Wash, "khan-choang", vi!("Đức vua"), vi!("Nó quấn khăn tắm quanh vai và đi lại rất chậm."), "vuong-mien", &[("no-cang", 1700), ("lim-dim", 1500), ("cuoi", 1300)]),
    moment(CareAct::Wash, "ban-lai", vi!("Bắn trả"), vi!("Nó phồng má, rồi phun nước về phía bạn. Trúng cái đèn."), "giot", &[("phong", 1500), ("giu-nuoc", 500), ("ngac-nhien", 700), ("cuoi", 1500)]),
    moment(CareAct::Wash, "thuyen-xa-phong", vi!("Ra khơi"), vi!("Nó thả miếng xà phòng xuống nước và vẫy tay chào con tàu."), "thuyen", &[("tron-mat", 1200), ("vay", 1900), ("lim-dim", 1200)]),
    // Ngủ
    moment(CareAct::Sleep, "noi-mo", vi!("Nói mơ"), vi!("Nó nói mơ tên một món ăn, rồi nhai trong lúc ngủ."), "com-mo", &[("ngu", 1500), ("nhai", 1600), ("ngu", 1800)]),
    moment(CareAct::Sleep, "mong-du", vi!("Đi dạo"), vi!("Nó mộng du một vòng quanh phòng, rồi về đúng chỗ cũ."), "chan", &[("ngu", 1300), ("mua", 2400), ("ngu", 1700)]),
    moment(CareAct::Sleep, "bong-mui", vi!("Bong bóng mũi"), vi!("Một cái bong bóng phồng lên ở mũi, xẹp xuống, rồi lại phồng lên."), "bong-bong", &[("ngu", 2600), ("ngac-nhien", 500), ("ngu", 1700)]),
    moment(CareAct::Sleep, "chay-mo", vi!("Chạy trong mơ"), vi!("Bốn chân nó đạp đạp. Chắc trong mơ nó đang thắng."), "co", &[("ngu", 1200), ("suong", 1800), ("cuoi", 1000), ("ngu", 1500)]),
    moment(CareAct::Sleep, "sao-roi", vi!("Sao rơi"), vi!("Có sao rơi ngoài cửa sổ. Nó ước một điều, và nhìn sang bếp."), "sao", &[("tron-mat", 1400), ("lim-dim", 1500), ("them-an", 1300), ("ngu", 1300)]),
    moment(CareAct::Sleep, "om-goi", vi!("Ôm gối"), vi!("Nó ôm cái gối chặt tới mức cái gối thành hình số tám."), "goi", &[("lim-dim", 1500), ("ngu", 2600)]),
    moment(CareAct::Sleep, "hat-ru", vi!("Hát ru ngược"), vi!("Nó hát ru bạn. Hát được nửa câu thì nó ngủ trước."), "not-nhac", &[("vui", 1200), ("ngap", 1500), ("buon-ngu", 1500), ("ngu", 1500)]),
    moment(CareAct::Sleep, "dem-cuu", vi!("Đếm cừu"), vi!("Nó đếm cừu tới ba. Con thứ tư quay lại nhìn nó."), "cuu", &[("nua", 1300), ("buon-ngu", 1500), ("ngac-nhien", 800), ("ngu", 1600)]),
    // Vuốt
    moment(CareAct::Stroke, "ngu-tren-tay", vi!("Ngủ trên tay"), vi!("Đang được vuốt thì nó ngủ luôn."), "zzz", &[("lim-dim", 1500), ("buon-ngu", 1500), ("ngu", 2800)]),
    moment(CareAct::Stroke, "vuot-lai", vi!("Tới lượt bạn"), vi!("Nó giơ chân lên, vuốt lại con trỏ chuột."), "tim", &[("cuoi", 1200), ("vay", 2000), ("lim-dim", 1300)]),
    moment(CareAct::Stroke, "tang-la", vi!("Một chiếc lá"), vi!("Nó đi lấy một chiếc lá, đặt xuống trước mặt bạn."), "la", &[("idle", 800), ("quay-lung", 1200), ("mung", 900), ("vui", 1800)]),
    moment(CareAct::Stroke, "nam-ngua", vi!("Cái bụng"), vi!("Nó lăn ngửa ra, chìa bụng, và đợi."), "tim", &[("lan", 900), ("suong", 1900), ("cuoi", 1300)]),
    moment(CareAct::Stroke, "rung-nha", vi!("Rù rù"), vi!("Nó rù rù to tới mức cái cốc trên bàn cũng rung."), "coc", &[("lim-dim", 1300), ("suong", 2200), ("vui", 1100)]),
    moment(CareAct::Stroke, "giu-tay", vi!("Khoan đã"), vi!("Bạn định thôi thì nó níu lại. Thêm một chút nữa thôi."), "tim", &[("lim-dim", 1400), ("tron-mat", 1300), ("them-choi", 1300), ("lim-dim", 1500)]),
    moment(CareAct::Stroke, "hoa-no", vi!("Nở hoa"), vi!("Một bông hoa bé xíu mọc lên trên đầu nó, rồi ngượng nên cụp lại."), "hoa", &[("suong", 1000), ("ngac-nhien", 900), ("cuoi", 1700), ("lim-dim", 1100)]),
    moment(CareAct::Stroke, "nhin-lau", vi!("Nhìn nhau"), vi!("Nó nhìn bạn rất lâu. Không có gì cả, nó chỉ thích nhìn vậy thôi."), "tim", &[("tron-mat", 2600), ("cuoi", 1700)]),
    moment(CareAct::Stroke, "giat-tinh-dien", vi!("Tích điện"), vi!("Vuốt nhiều quá, lông nó dựng lên. Chạm mũi thì nghe tách một cái."), "set", &[("lim-dim", 1300), ("ngac-nhien", 700), ("giu-nuoc", 700), ("cuoi", 1500)]),
];

pub fn moment_of(code: &str) -> Option<&'static Moment> {
    MOMENTS.iter().find(|m| m.code == code)
}

/// Nó giở trò không vì thiếu gì. Bấm vào thì nó làm nốt, lờ đi thì nó tự thôi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Whim {
    pub code: &'static str,
    /// Đang giở trò gì.
    pub line: &'static str,
    /// Bấm vào thì sao.
    pub done: &'static str,
    /// Dáng lúc đang giở trò.
    pub mood: &'static str,
    pub prop: &'static str,
    /// Bấm vào thì diễn thế này.
    pub beats: &'static [Beat],
}

const fn whim(code: &'static str, mood: &'static str, prop: &'static str, line: &'static str, done: &'static str, beats: &'static [Beat]) -> Whim {
    Whim { code, line, done, mood, prop, beats }
}

pub const WHIMS: [Whim; 20] = [
    whim("khoe-soi", "vui", "soi", vi!("Nó khoe một viên sỏi rất bình thường."), vi!("Nó cất đi như của quý."), &[("cuoi", 1200), ("quay-lung", 900), ("vui", 900)]),
    whim("tron", "quay-lung", "rem", vi!("Nó nấp, nhưng thò cái đuôi ra."), vi!("Nó ùa ra, tưởng bạn không thấy."), &[("ngac-nhien", 600), ("mung", 1500)]),
    whim("ngam-ban", "tron-mat", "", vi!("Nó nhìn bạn không chớp mắt. Hình như là thi."), vi!("Nó chớp trước, thua, đòi chơi lại."), &[("nhan", 700), ("doi", 1000), ("tron-mat", 1200)]),
    whim("nhai-day", "nhai", "day", vi!("Nó đang nhai cái dây đèn."), vi!("Nó làm như chưa có gì xảy ra."), &[("ngac-nhien", 700), ("no-cang", 1500)]),
    whim("duoi-bui", "them-choi", "bui", vi!("Nó đuổi theo một hạt bụi."), vi!("Bắt được rồi! Mở tay ra thì không có gì."), &[("happy", 900), ("tron-mat", 1300), ("lam", 900)]),
    whim("doi-xo", "lam", "xo", vi!("Nó đội cái xô lên đầu rồi không ra được."), vi!("Bạn nhấc xô ra. Nó cảm ơn bằng cách đội lại."), &[("ngac-nhien", 800), ("mung", 1000), ("cuoi", 900)]),
    whim("xep-hang", "idle", "hang-hat", vi!("Nó xếp đồ ăn thành hàng rồi đếm."), vi!("Đếm thiếu một. Nó nhìn bạn."), &[("tron-mat", 1200), ("doi", 1200), ("nhai", 800)]),
    whim("soi-guong", "che", "guong", vi!("Nó làm mặt xấu với cái gương."), vi!("Trong gương có thêm bạn. Nó giật mình."), &[("ngac-nhien", 900), ("cuoi", 1300)]),
    whim("lam-tuong", "phong", "", vi!("Nó đứng yên giả làm tượng."), vi!("Tượng phì cười."), &[("cuoi", 1000), ("mung", 1000)]),
    whim("ban-thu", "vui", "to-giay", vi!("Nó dúi cho bạn một mẩu giấy vẽ nguệch ngoạc."), vi!("Trong tranh có hai người. Người to hơn là bạn."), &[("lim-dim", 1300), ("mung", 1000)]),
    whim("tap-ta", "phong", "ta", vi!("Nó nâng một quả tạ làm bằng hai quả táo."), vi!("Nâng xong thì nó ăn luôn quả tạ."), &[("nhan", 900), ("nhai", 1200), ("vui", 800)]),
    whim("lam-nha", "no-cang", "hop", vi!("Nó chui vào cái hộp giấy và tuyên bố đây là nhà mới."), vi!("Hộp bục đáy. Nó dọn về nhà cũ."), &[("ngac-nhien", 800), ("lam", 900), ("vui", 900)]),
    whim("hoc-bay", "happy", "canh", vi!("Nó vỗ hai chân, hình như đang học bay."), vi!("Bay được đúng một gang tay. Kỷ lục mới."), &[("happy", 1100), ("mung", 1300)]),
    whim("lam-bao-ve", "doi", "phu-hieu", vi!("Nó canh cửa bếp, không cho ai vào."), vi!("Nó xem giấy tờ của bạn rồi cho qua."), &[("tron-mat", 1000), ("cuoi", 1200)]),
    whim("trong-cay", "vui", "mam", vi!("Nó trồng một hạt bắp rang và ngồi đợi."), vi!("Nó dặn bạn đừng nói to, cây đang ngủ."), &[("nham", 1200), ("lim-dim", 1200)]),
    whim("nghe-oc", "lim-dim", "oc", vi!("Nó áp vỏ ốc vào tai, nghe rất chăm chú."), vi!("Nó nói lại với bạn: biển hỏi thăm bạn."), &[("cuoi", 1300), ("vay", 1300)]),
    whim("dan-nhac", "mua", "not-nhac", vi!("Nó gõ thìa vào mọi thứ để tìm nốt hay nhất."), vi!("Nốt hay nhất là cái bụng của nó."), &[("no-cang", 1100), ("mua", 1500)]),
    whim("gio-bat", "ha-mieng", "bat", vi!("Nó giơ cái bát không lên. Nó không đói, chỉ thử thôi."), vi!("Nó úp bát xuống, coi như chưa hỏi."), &[("cuoi", 1000), ("quay-lung", 900), ("vui", 800)]),
    whim("cuoi-mot-minh", "cuoi", "", vi!("Nó đang cười một mình."), vi!("Nó kể lại chuyện đó. Bạn không hiểu, nhưng nó cười thêm lần nữa."), &[("cuoi", 1500), ("suong", 900), ("cuoi", 900)]),
    whim("ghen-chuot", "doi", "chuot", vi!("Nó lườm con trỏ chuột."), vi!("Nó quyết định làm bạn với con chuột."), &[("tron-mat", 900), ("vay", 1300), ("vui", 900)]),
];

pub fn whim_of(code: &str) -> Option<&'static Whim> {
    WHIMS.iter().find(|w| w.code == code)
}

/// Trò nó học được khi ở bên nhau đủ lâu. Bấm vào tên trò là nó làm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trick {
    pub code: &'static str,
    /// Số ngày bên nhau thì biết.
    pub days: usize,
    pub name: &'static str,
    pub line: &'static str,
    pub beats: &'static [Beat],
    pub prop: &'static str,
}

const fn trick(days: usize, code: &'static str, name: &'static str, line: &'static str, prop: &'static str, beats: &'static [Beat]) -> Trick {
    Trick { code, days, name, line, beats, prop }
}

pub const TRICKS: [Trick; 12] = [
    trick(1, "nho-ten", vi!("Nhớ tên"), vi!("Gọi tên thì nó quay lại nhìn bạn."), "", &[("quay-lung", 700), ("tron-mat", 900), ("vui", 1300)]),
    trick(3, "dap-tay", vi!("Đập tay"), vi!("Nó giơ chân lên, đợi con trỏ của bạn."), "sao", &[("vay", 1500), ("mung", 1100)]),
    trick(5, "chao", vi!("Vẫy chào"), vi!("Chào cả hai tay, vì chào một tay thì ngã."), "", &[("vay", 2000), ("vui", 900)]),
    trick(7, "lan-tron", vi!("Lăn tròn"), vi!("Lăn một vòng, đứng dậy đúng chỗ cũ."), "", &[("lan", 900), ("lan", 900), ("cuoi", 1000)]),
    trick(10, "giu-thang-bang", vi!("Giữ thăng bằng"), vi!("Đặt gì lên đầu nó cũng giữ được, trong ba giây."), "chong-dia", &[("phong", 2600), ("ngac-nhien", 600), ("cuoi", 1000)]),
    trick(14, "gia-vo-ngu", vi!("Giả vờ ngủ"), vi!("Ngáy rất to, và hé một mắt xem bạn có tin không."), "zzz", &[("ngu", 1700), ("nua", 900), ("ngu", 900), ("cuoi", 1000)]),
    trick(20, "ao-thuat", vi!("Ảo thuật"), vi!("Nó làm một viên kẹo biến mất. Kẹo vào bụng nó."), "keo", &[("tron-mat", 1000), ("quay-lung", 900), ("nhai", 1000), ("vui", 1000)]),
    trick(30, "mua", vi!("Điệu nhảy riêng"), vi!("Nó tự nghĩ ra điệu này, và không ai được sửa."), "not-nhac", &[("mua", 2200), ("lan", 900), ("mua", 1300)]),
    trick(45, "bat-chuoc", vi!("Bắt chước bạn"), vi!("Nó đeo kính, nhìn màn hình, thở dài. Giống lắm."), "may-tinh", &[("lam-viec", 1900), ("ngap", 1000), ("cuoi", 1100)]),
    trick(60, "mang-bong", vi!("Mang bóng tới"), vi!("Nó đặt quả bóng trước mặt bạn rồi lùi lại hai bước."), "bong", &[("mung", 1100), ("tron-mat", 1100), ("happy", 1200)]),
    trick(80, "phao-hoa", vi!("Pháo giấy"), vi!("Nó để dành giấy vụn cả tháng cho đúng lúc này."), "phao", &[("phong", 900), ("mung", 1500), ("mua", 1500)]),
    trick(100, "ve-ban", vi!("Vẽ chân dung bạn"), vi!("Bạn có hai mắt, một nụ cười, và rất nhiều tay."), "tranh", &[("lam-viec", 1700), ("lech", 900), ("mung", 1300)]),
];

/// Lúc bạn không làm gì, nó tự tìm việc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Idle {
    pub line: &'static str,
    pub beats: &'static [Beat],
    pub prop: &'static str,
    /// Mã tính, xem [`TRAITS`]. Trống thì con nào cũng làm.
    pub mind: &'static str,
}

const fn idle(mind: &'static str, prop: &'static str, line: &'static str, beats: &'static [Beat]) -> Idle {
    Idle { line, beats, prop, mind }
}

pub const IDLES: [Idle; 28] = [
    idle("", "bui", vi!("Nó ngắm một hạt bụi trong nắng."), &[("tron-mat", 1900), ("vui", 900)]),
    idle("", "", vi!("Nó vươn vai một cái thật dài."), &[("ngap", 1500), ("giu-nuoc", 500), ("vui", 900)]),
    idle("", "", vi!("Nó gãi đúng chỗ ngứa."), &[("suong", 1500), ("cuoi", 900)]),
    idle("", "not-nhac", vi!("Nó ngân nga một bài không có lời."), &[("mua", 2300), ("vui", 700)]),
    idle("", "buom", vi!("Một con bướm bay qua. Nó gật đầu chào."), &[("tron-mat", 1500), ("lim-dim", 900), ("vui", 800)]),
    idle("", "", vi!("Nó đếm ngón chân. Vẫn đủ."), &[("lech", 1500), ("vui", 1000)]),
    idle("", "bong-bong", vi!("Nó thổi một cái bong bóng rồi đợi xem nó có vỡ không."), &[("phong", 1600), ("ngac-nhien", 600), ("cuoi", 900)]),
    idle("", "dau-hoi", vi!("Nó quên mất mình định làm gì."), &[("tron-mat", 1200), ("lech", 1300), ("vui", 700)]),
    idle("", "la", vi!("Nó tìm được một chiếc lá và không biết để đâu."), &[("tron-mat", 1200), ("vui", 1400)]),
    idle("", "", vi!("Nó ngã nhẹ một cái, không vì lý do gì."), &[("lan", 900), ("ngac-nhien", 600), ("cuoi", 900)]),
    idle("to-mo", "kinh-lup", vi!("Nó soi từng góc phòng bằng cái kính lúp."), &[("tron-mat", 2200), ("ngac-nhien", 700)]),
    idle("to-mo", "chuot", vi!("Nó dí mũi vào con trỏ chuột xem có mùi gì."), &[("tron-mat", 1200), ("che", 700), ("vui", 900)]),
    idle("to-mo", "dau-hoi", vi!("Nó thử xem tường có rỗng không. Không rỗng. Đau."), &[("tron-mat", 1100), ("nhan", 800), ("lam", 900)]),
    idle("ham-an", "com-mo", vi!("Nó nhìn vào chỗ không có gì và thấy một cái bánh."), &[("them-an", 1900), ("nhai", 900)]),
    idle("ham-an", "bat", vi!("Nó lau cái bát lần thứ ba, bằng lưỡi."), &[("them-an", 1400), ("le", 1200)]),
    idle("ham-an", "banh", vi!("Nó tìm thấy vụn bánh từ hôm qua. Vẫn ngon."), &[("tron-mat", 700), ("nhai", 1500), ("vui", 700)]),
    idle("nhanh-chan", "gio", vi!("Nó chạy tại chỗ cho đỡ cuồng chân."), &[("happy", 2300)]),
    idle("nhanh-chan", "co", vi!("Nó vừa phá kỷ lục chạy từ đây tới đây."), &[("mung", 1300), ("cuoi", 1000)]),
    idle("nhanh-chan", "", vi!("Nó đổi chỗ đứng bốn lần rồi quay lại chỗ đầu."), &[("happy", 1100), ("lan", 900), ("idle", 600)]),
    idle("nghich", "giay", vi!("Nó giấu một thứ gì đó sau lưng."), &[("liec", 1700), ("cuoi", 1000)]),
    idle("nghich", "set", vi!("Nó vừa thử bấm một cái nút. Không ai thấy đâu."), &[("tron-mat", 900), ("ngac-nhien", 600), ("no-cang", 1200)]),
    idle("nghich", "nuoc-ban", vi!("Nó giẫm vào vũng nước để nghe tiếng bì bõm."), &[("happy", 1500), ("cuoi", 900)]),
    idle("mo-mang", "may", vi!("Nó thấy đám mây giống một con thú khác, đang nhìn nó."), &[("nua", 1700), ("lim-dim", 1300)]),
    idle("mo-mang", "sao", vi!("Nó đang nghĩ xem ban ngày sao đi đâu."), &[("tron-mat", 1600), ("nua", 1300)]),
    idle("mo-mang", "", vi!("Nó mơ mà mắt vẫn mở."), &[("nua", 2400), ("ngac-nhien", 500)]),
    idle("nhat", "rem", vi!("Có tiếng động. Là tiếng của chính nó."), &[("ngac-nhien", 800), ("quay-lung", 1200), ("vui", 800)]),
    idle("nhat", "tim", vi!("Nó thò ra nhìn xem bạn còn đó không. Còn."), &[("quay-lung", 900), ("liec", 1100), ("cuoi", 1100)]),
    idle("nhat", "goi", vi!("Nó đứng sát cái gối cho yên tâm."), &[("lim-dim", 1900), ("vui", 700)]),
];

/// Tính nết, bốc lúc nở và không đổi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trait {
    pub code: &'static str,
    pub name: &'static str,
    pub line: &'static str,
}

pub const TRAITS: [Trait; 6] = [
    Trait { code: "to-mo", name: vi!("Tò mò"), line: vi!("Cái gì cũng phải ngửi thử một lần.") },
    Trait { code: "ham-an", name: vi!("Ham ăn"), line: vi!("Nghe tiếng mở nắp nồi từ phòng bên.") },
    Trait { code: "nhanh-chan", name: vi!("Nhanh chân"), line: vi!("Tới nơi rồi mới nhớ ra mình đi đâu.") },
    Trait { code: "nghich", name: vi!("Nghịch"), line: vi!("Yên lặng quá lâu là có chuyện.") },
    Trait { code: "mo-mang", name: vi!("Mơ màng"), line: vi!("Ở đây, nhưng cũng đang ở chỗ khác.") },
    Trait { code: "nhat", name: vi!("Nhát"), line: vi!("Dũng cảm nhất khi có bạn ở cạnh.") },
];

pub fn trait_of(code: &str) -> Option<&'static Trait> {
    TRAITS.iter().find(|t| t.code == code)
}

/// Chỗ thích được gãi: mã, tên, và khoảng cao thấp trên người, từ 0 ở đỉnh đầu tới 1 ở chân.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Itch {
    pub code: &'static str,
    pub name: &'static str,
    pub from: f64,
    pub to: f64,
}

pub const ITCHES: [Itch; 4] = [
    Itch { code: "dinh-dau", name: vi!("đỉnh đầu"), from: -0.4, to: 0.28 },
    Itch { code: "ma", name: vi!("hai má"), from: 0.28, to: 0.56 },
    Itch { code: "cam", name: vi!("dưới cằm"), from: 0.56, to: 0.76 },
    Itch { code: "bung", name: vi!("cái bụng"), from: 0.76, to: 1.2 },
];

/// Dạng lúc lớn, tùy cách chăm lúc còn nhỡ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PetForm {
    /// Mã cất trong [`crate::Pet::form`]. Dạng Gốc là chữ trống.
    pub code: &'static str,
    pub name: &'static str,
    pub line: &'static str,
}

pub const FORMS: [PetForm; 4] = [
    PetForm { code: "", name: vi!("Gốc"), line: vi!("Mỗi thứ một chút, và rất hài lòng với điều đó.") },
    PetForm { code: "u", name: vi!("Ú"), line: vi!("Đi lạch bạch, ngồi đâu lún đó.") },
    PetForm { code: "lanh", name: vi!("Lanh"), line: vi!("Chạy thay vì đi, ngủ mà chân vẫn đạp.") },
    PetForm { code: "em", name: vi!("Êm"), line: vi!("Hay dựa vào thứ gì đó, ngáp lây sang bạn.") },
];

pub fn form(code: &str) -> &'static PetForm {
    FORMS.iter().find(|f| f.code == code).unwrap_or(&FORMS[0])
}

/// Mặc ở đâu. Mỗi chỗ nhiều nhất một món.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Head,
    Eyes,
    Neck,
}

/// Món đeo mở ra khi nào. Đếm chung cho mọi con, không cần liên tục, và không bao giờ mất.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// Đã nếm bấy nhiêu món khác nhau.
    Foods(usize),
    Washes(usize),
    /// Chơi mỗi trò một ván.
    EveryGame,
    /// Một ván được bấy nhiêu điểm.
    Score(&'static str, i64),
    /// Tự tay tắt đèn bấy nhiêu tối.
    Nights(usize),
    Strokes(usize),
    Sweeps(usize),
    Whims(usize),
    Moments(usize),
    /// Ở bên một con đủ bấy nhiêu ngày.
    Days(usize),
    /// Mở bấy nhiêu túi thám hiểm.
    Trips(usize),
    /// Nuôi lớn bấy nhiêu con.
    Grown(usize),
    /// Quà lên Level của món mang mã này, xem [`crate::rewards`].
    Gift(&'static str),
    /// Mua món mang mã này ở [`crate::shop`].
    Shop(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wear {
    pub code: &'static str,
    pub slot: Slot,
    pub name: &'static str,
    /// Làm gì thì có.
    pub how: &'static str,
    pub need: Need,
}

const fn wear(code: &'static str, slot: Slot, name: &'static str, need: Need, how: &'static str) -> Wear {
    Wear { code, slot, name, how, need }
}

/// Món tặng ở một Level. Level nào thì chỉ ghi trong [`crate::rewards`].
const fn gift(code: &'static str, slot: Slot, name: &'static str) -> Wear {
    wear(code, slot, name, Need::Gift(code), vi!("Quà lên Level"))
}

/// Món bán bằng Xu. Giá thì chỉ ghi trong [`crate::shop::DRESS`].
const fn sold(code: &'static str, slot: Slot, name: &'static str) -> Wear {
    wear(code, slot, name, Need::Shop(code), vi!("Có bán trong Shop"))
}

pub const WEARS: [Wear; 45] = [
    wear("khan-do", Slot::Neck, vi!("Khăn đỏ"), Need::Days(1), vi!("Ở bên nhau ngày đầu tiên")),
    wear("mu-dau-bep", Slot::Head, vi!("Mũ đầu bếp"), Need::Foods(12), vi!("Cho nếm 12 món khác nhau")),
    wear("mu-la", Slot::Head, vi!("Mũ lá"), Need::Trips(3), vi!("Mở 3 túi thám hiểm")),
    wear("bang-do", Slot::Head, vi!("Băng đô"), Need::EveryGame, vi!("Chơi mỗi trò một ván")),
    wear("kinh-boi", Slot::Eyes, vi!("Kính bơi"), Need::Washes(10), vi!("Tắm 10 lần")),
    wear("mu-ngu", Slot::Head, vi!("Mũ ngủ"), Need::Nights(7), vi!("Tự tay tắt đèn 7 tối")),
    wear("no-cham-bi", Slot::Neck, vi!("Nơ chấm bi"), Need::Strokes(10), vi!("Vuốt lâu 10 lần")),
    wear("vong-hoa", Slot::Head, vi!("Vòng hoa"), Need::Sweeps(8), vi!("Quét 8 đống phân, hoa mọc lên từ đó")),
    wear("chuong-co", Slot::Neck, vi!("Chuông cổ"), Need::Whims(6), vi!("Hưởng ứng 6 lần nó làm nũng")),
    wear("mu-phi-hanh", Slot::Head, vi!("Mũ phi hành"), Need::Score("nhay-may", 25), vi!("Nhảy qua 25 đám mây trong một ván")),
    wear("kinh-ram", Slot::Eyes, vi!("Kính râm"), Need::Score("hung-qua", 30), vi!("Hứng 30 quả trong một ván")),
    wear("kinh-mot-mat", Slot::Eyes, vi!("Kính một mắt"), Need::Score("doan-ben", 5), vi!("Đoán đúng cả 5 lần")),
    wear("kinh-tron", Slot::Eyes, vi!("Kính tròn"), Need::Moments(8), vi!("Dán 8 khoảnh khắc vào sổ")),
    wear("khan-len", Slot::Neck, vi!("Khăn len"), Need::Days(10), vi!("Ở bên một con đủ 10 ngày")),
    wear("mu-sinh-nhat", Slot::Head, vi!("Mũ sinh nhật"), Need::Grown(1), vi!("Nuôi con đầu tiên tới lớn")),
    wear("huy-chuong", Slot::Neck, vi!("Huy chương"), Need::Grown(4), vi!("Nuôi lớn 4 con")),
    wear("vuong-mien", Slot::Head, vi!("Vương miện"), Need::Days(25), vi!("Ở bên một con đủ 25 ngày")),
    wear("quang-sao", Slot::Head, vi!("Vòng sao"), Need::Moments(30), vi!("Dán 30 khoảnh khắc vào sổ")),
    gift("mu-ech", Slot::Head, vi!("Mũ ếch")),
    gift("kinh-tim", Slot::Eyes, vi!("Kính trái tim")),
    gift("ca-vat", Slot::Neck, vi!("Cà vạt")),
    gift("mu-phu-thuy", Slot::Head, vi!("Mũ phù thủy")),
    gift("kinh-pixel", Slot::Eyes, vi!("Kính ô vuông")),
    gift("tai-nghe", Slot::Head, vi!("Tai nghe mèo")),
    gift("ao-choang", Slot::Neck, vi!("Áo choàng")),
    gift("sung-ky-lan", Slot::Head, vi!("Sừng kỳ lân")),
    gift("mu-cao-boi", Slot::Head, vi!("Mũ cao bồi")),
    gift("kinh-sao", Slot::Eyes, vi!("Kính ngôi sao")),
    gift("vong-hat", Slot::Neck, vi!("Vòng hạt gỗ")),
    gift("mu-len", Slot::Head, vi!("Mũ len")),
    gift("kinh-3d", Slot::Eyes, vi!("Kính 3D")),
    gift("vong-den", Slot::Neck, vi!("Vòng đèn nháy")),
    gift("mu-cuop-bien", Slot::Head, vi!("Mũ cướp biển")),
    gift("kinh-mat-meo", Slot::Eyes, vi!("Kính mắt mèo")),
    gift("khan-sao", Slot::Neck, vi!("Khăn choàng sao")),
    gift("sung-rong", Slot::Head, vi!("Sừng rồng")),
    gift("nguyet-que", Slot::Head, vi!("Vòng nguyệt quế")),
    sold("non-la", Slot::Head, vi!("Nón lá")),
    sold("khan-ran", Slot::Neck, vi!("Khăn rằn")),
    sold("kinh-hoa", Slot::Eyes, vi!("Kính bông hoa")),
    sold("mu-nam", Slot::Head, vi!("Mũ nấm")),
    sold("vong-co-hoa", Slot::Neck, vi!("Vòng cổ hoa")),
    sold("kinh-cau-vong", Slot::Eyes, vi!("Kính cầu vồng")),
    sold("tai-tho", Slot::Head, vi!("Băng đô tai thỏ")),
    sold("phao-boi", Slot::Neck, vi!("Phao bơi")),
];

pub fn wear_of(code: &str) -> Option<&'static Wear> {
    WEARS.iter().find(|w| w.code == code)
}

/// Chuyện nhỏ của một loài, nghe lần lượt khi có một con đủ [`crate::rules::STORY_DAYS`] ngày bên nhau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Story {
    pub sp: &'static str,
    pub name: &'static str,
    pub text: &'static str,
}

const fn story(sp: &'static str, name: &'static str, text: &'static str) -> Story {
    Story { sp, name, text }
}

pub const STORIES: [Story; 42] = [
    story("rua-reu", vi!("Bông hoa trên mai"), vi!("Một sáng, rêu trên mai Rùa Rêu nở một bông hoa. Cả đảo đều thấy, trừ nó. Con nào đi ngang cũng khen hôm nay trông nó tươi thế. Nó về nhà soi nước mãi, không hiểu mình vừa đổi kiểu cười hay sao.")),
    story("rua-reu", vi!("Đi tới gốc cây"), vi!("Bên kia đảo có một gốc cây rất đẹp. Rùa Rêu dậy sớm, đi cả ngày để tới đó. Tới nơi thì trời tối, chẳng thấy gì. Nó ngồi xuống, bảo rằng đi đường vui lắm, mai nó kể.")),
    story("rua-reu", vi!("Hai con rùa"), vi!("Ở gốc cây có một con rùa khác. Hóa ra con đó cũng đi từ bên kia đảo sang, vì nghe nói bên này đẹp. Hai con ngồi cạnh nhau cả đêm. Sáng ra, mỗi con đi về nhà của con kia, để xem cho biết.")),
    story("tho-la", vi!("Bên tai đổi màu"), vi!("Mùa thu, một bên tai của Thỏ Lá ngả vàng. Nó không nói với ai, chỉ đứng nghiêng cho mọi người thấy bên còn xanh. Đứng nghiêng ba ngày thì mỏi cổ. Mỏi cổ thì phải ngả vào ai đó.")),
    story("tho-la", vi!("Giấu tai"), vi!("Thỏ Lá lấy khăn buộc hai tai lại vì sợ rụng. Gió thổi, nó ôm đầu chạy. Mưa rơi, nó ôm đầu chạy. Tối đến nó mới nhớ ra là cả ngày chưa nghe thấy tiếng chim nào.")),
    story("tho-la", vi!("Tai không rụng"), vi!("Nó tháo khăn ra. Hai tai vàng rực, vẫn dính rất chắc, và nghe được cả tiếng kiến đi. Mùa xuân tai xanh lại. Từ đó cứ tới thu là nó đi khoe, bên nào vàng trước thì khoe bên đó trước.")),
    story("cu-den", vi!("Con cú sợ tối"), vi!("Cú Đèn sợ bóng tối. Chuyện này hơi khó nói, vì nó là cú. Đêm nào nó cũng bảo mình thức để canh. Thật ra nó đợi trời sáng rồi mới dám ngủ.")),
    story("cu-den", vi!("Bật bụng sáng"), vi!("Một đêm buồn ngủ quá, nó bật cái bụng sáng lên cho đỡ sợ. Ánh sáng vàng, vừa đủ thấy đường về. Mấy con khác lần theo tới, nằm quanh nó, ngủ hết. Nó đếm từng con rồi cũng ngủ theo.")),
    story("cu-den", vi!("Đêm bụng tắt"), vi!("Có đêm cái bụng không chịu sáng. Cú Đèn ngồi im, không dám gọi ai. Rồi một ngọn nến tới, một con đom đóm tới, một cái đèn lồng rách tới. Hóa ra ai cũng để dành sẵn một chút sáng cho nó.")),
    story("cao-tro", vi!("Đồ biến mất"), vi!("Trên đảo cứ mất đồ. Một chiếc thìa, một cái cúc, nửa cây bút chì. Cáo Tro đi điều tra rất hăng, hỏi từng con một. Nó ghi hết vào sổ, bằng nửa cây bút chì.")),
    story("cao-tro", vi!("Cái kho"), vi!("Người ta tìm ra kho của Cáo Tro dưới gốc cây. Mọi món đều ở đó, lau sạch, xếp thẳng hàng, cách nhau đúng một ngón chân. Không ai giận nổi. Có con còn xin gửi thêm đồ vào cho gọn.")),
    story("cao-tro", vi!("Những cái nhãn"), vi!("Món nào cũng có một mảnh giấy buộc vào. Trên giấy là tên một con, và một ngày. Nó định tặng lại đúng hôm sinh nhật, vì nó tin mất rồi mà có lại thì vui gấp đôi. Của bạn là cây bút chì.")),
    story("tac-ke-hoa", vi!("Tàng hình"), vi!("Tắc Kè Hoa đứng giữa sân, nhắm mắt. Nó tin là nhắm mắt thì không ai thấy mình. Nó đứng rất lâu, mặt nghiêm. Trên đầu nó có một con chim đang ngủ.")),
    story("tac-ke-hoa", vi!("Không ai thấy"), vi!("Mọi con đi vòng qua nó, vừa đi vừa hỏi to: Tắc Kè Hoa đâu rồi nhỉ? Có con còn thở dài, bảo thiếu nó thì chán lắm. Nó đứng im, nhưng cái đuôi thì cuộn lại vì vui.")),
    story("tac-ke-hoa", vi!("Nó biết từ đầu"), vi!("Một hôm bạn hỏi nhỏ, nó mở một mắt ra. Nó biết thừa là ai cũng thấy. Nhưng đứng đó một lúc là nghe được bao nhiêu câu người ta nhớ mình. Nó nhắm mắt lại: chơi tiếp đi.")),
    story("rai-ca-song", vi!("Mất viên sỏi"), vi!("Rái Cá Sóng đánh rơi viên sỏi yêu thích. Nó lặn cả buổi chiều, mang lên bảy cái vỏ ốc và một chiếc dép. Tối đó nó ôm hai tay không mà ngủ. Trông trống lắm.")),
    story("rai-ca-song", vi!("Không viên nào đúng"), vi!("Sáng hôm sau, trước cửa nhà nó có một hàng sỏi. Viên tròn, viên dẹt, viên giống củ khoai. Nó nhấc từng viên lên, áp vào má, rồi lắc đầu. Lần nào nó cũng nói cảm ơn trước khi lắc.")),
    story("rai-ca-song", vi!("Rất nhiều viên"), vi!("Nó không tìm lại được viên cũ. Nhưng nó cũng không trả lại viên nào. Giờ mỗi ngày nó ôm một viên khác, và gọi đúng tên con đã mang tới. Hôm nay là viên giống củ khoai, viên của bạn.")),
    story("meo-may", vi!("Bay lên"), vi!("Mèo Mây vui quá nên bay lên. Lúc đầu cách đất một gang, rồi tới ngang cửa sổ. Nó nhìn xuống, thấy mọi con bé như hạt đậu, càng buồn cười, càng lên cao.")),
    story("meo-may", vi!("Chuyện buồn"), vi!("Muốn Mèo Mây hạ xuống thì phải kể chuyện buồn. Cả đảo họp lại, nghĩ mãi. Cáo Tro kể chuyện mất thìa, ai cũng cười, nó lên thêm một mét. Thỏ Lá mới nói được chữ ngày xưa thì đã nấc.")),
    story("meo-may", vi!("Sợi dây"), vi!("Không ai nỡ kể nữa. Họ buộc vào chân nó một sợi dây mềm, thay phiên nhau cầm. Mèo Mây ngủ trên trời, ấm, và không trôi đi đâu cả. Từ đó hôm nào vui quá, nó tự mang dây tới cho bạn.")),
    story("de-suong", vi!("Chỗ cao nhất"), vi!("Dê Sương luôn đứng ở chỗ cao nhất. Đảo có tảng đá, nó đứng trên tảng đá. Đặt cái ghế lên tảng đá, nó đứng trên cái ghế. Không ai thấy nó trèo lên lúc nào.")),
    story("de-suong", vi!("Không chịu nói"), vi!("Hỏi vì sao thì nó nói để ngắm cảnh. Nhưng nó quay lưng ra biển. Hỏi nữa thì nó nói trên này mát. Râu nó đọng sương thành giọt, rơi tí tách như đếm.")),
    story("de-suong", vi!("Người canh"), vi!("Một đêm sương dày, có con lạc đường và nghe tiếng tí tách từ trên cao. Cứ đi theo tiếng đó thì về tới nhà. Hóa ra đêm nào Dê Sương cũng đếm: đủ rồi thì nó mới ngủ, vẫn đứng.")),
    story("gau-mat", vi!("Vết dính"), vi!("Sáng nào trên đảo cũng có dấu chân dính mật, đi từ nhà này sang nhà khác. Gấu Mật bảo nó ngủ cả đêm, không biết gì hết. Nói xong nó đứng dậy, và cái ghế đứng dậy theo.")),
    story("gau-mat", vi!("Trước cửa mỗi nhà"), vi!("Cả đảo lần theo dấu chân. Trước cửa mỗi nhà có một hũ mật bé bằng quả sồi, nắp buộc dây cẩn thận. Hũ nào cũng vơi một chút. Gấu Mật nói nó phải nếm trước, lỡ ngọt quá thì sao.")),
    story("gau-mat", vi!("Hũ to cạn"), vi!("Mùa đông, hũ to của Gấu Mật hết sạch. Nó không kể với ai. Sáng ra, trước cửa nhà nó xếp đầy hũ bé, hũ nào cũng vơi một chút, vì ai cũng đã nếm trước. Nó cười, rồi dính luôn vào cánh cửa.")),
    story("cut-tuyet", vi!("Nhúm tuyết không tan"), vi!("Cụt Tuyết tới đảo với một nhúm tuyết trên đầu. Giữa hè nắng chang chang, nhúm tuyết vẫn còn nguyên. Nó đi rất thẳng, không cúi chào ai bao giờ. Ai cũng tưởng nó nghiêm. Hóa ra nó sợ rơi.")),
    story("cut-tuyet", vi!("Che nắng"), vi!("Có con hỏi sao không phủi đi cho nhẹ. Cụt Tuyết kể đó là tuyết ở nhà cũ, mẹ đặt lên đầu nó hôm nó lên đường. Từ đó cứ tới trưa là có con cầm chiếc lá to đi bên cạnh, bảo là tiện đường.")),
    story("cut-tuyet", vi!("Đêm có tuyết"), vi!("Một đêm đảo có tuyết thật. Cụt Tuyết đặt nhúm tuyết trên đầu xuống giữa sân, cho nó chơi cùng tuyết mới. Sáng ra không tài nào phân biệt được nữa. Nó chọn đại một nhúm, đội lên, rồi cúi xuống chào bạn, lần đầu tiên.")),
    story("huou-sao", vi!("Đếm thiếu một"), vi!("Tối nào Hươu Sao cũng đếm đốm trên lưng trước khi ngủ. Nó vừa đếm vừa xoay vòng, nên lần nào cũng ra một số khác. Hôm nay đếm thiếu một. Nó ngước lên trời, thấy hình như thừa một ngôi.")),
    story("huou-sao", vi!("Gọi sao về"), vi!("Nó leo lên đồi, giơ chân vẫy ngôi sao xuống. Ngôi sao nháy một cái rồi ở yên. Hươu Sao ngồi đợi, tiện thể kể cho sao nghe hôm nay đảo có gì. Kể tới chuyện cái thìa thì trời sáng.")),
    story("huou-sao", vi!("Ngôi sao quen"), vi!("Đếm kỹ lại thì đủ cả, có một đốm nấp sau tai. Nhưng ngôi sao kia đã quen nghe chuyện, nên tối nào nó vẫn lên đồi. Dạo này nó hay kể về bạn. Hôm nào thấy một ngôi sao nháy mãi, là sao đang cười đấy.")),
    story("rong-than", vi!("Tập phun lửa"), vi!("Sáng nào Rồng Than cũng tập phun lửa. Nó hít một hơi thật sâu, phồng má, nhắm tịt mắt. Ra được một cụm khói tròn như cái bánh. Nó vẫy chào cụm khói bay đi, rồi hít hơi tiếp theo.")),
    story("rong-than", vi!("Buổi diễn"), vi!("Nó mời cả đảo tới xem phun lửa, ghế xếp ba hàng. Nó hít thật sâu, rồi nấc. Năm cụm khói bay lên, nối nhau thành hình con cá. Cả đảo vỗ tay, đòi xem lại con cá. Từ hôm đó nó tập nấc.")),
    story("rong-than", vi!("Đốm lửa bé"), vi!("Đêm lạnh nhất năm, bếp nhà nào cũng tắt. Rồng Than thở nhẹ vào đống củi, quên cả phồng má. Một đốm lửa bé xíu hiện ra. Cả đảo ngồi quanh tới sáng. Hỏi thì nó bảo không phải nó đâu, chắc đống củi đang vui.")),
    story("ech-mua", vi!("Đoán mưa"), vi!("Ếch Mưa ngồi giữa sân, bảo hôm nay sẽ mưa. Trời xanh ngắt. Hôm sau nó cũng bảo vậy, hôm sau nữa cũng vậy. Tới ngày thứ chín thì mưa thật. Nó quay sang gật đầu với từng con: đấy, đã bảo mà.")),
    story("ech-mua", vi!("Cái ô"), vi!("Mưa xuống, con nào cũng chạy vào hiên. Ếch Mưa ở lại ngoài sân, hát một bài chỉ có hai nốt. Có con mang ô ra cho nó. Nó cảm ơn, lật ngược cái ô lại, đợi nước đầy rồi ngồi vào trong.")),
    story("ech-mua", vi!("Mưa cười khúc khích"), vi!("Có một tháng trời không rơi giọt nào. Ếch Mưa ngồi im, quên cả hát. Thế là cả đảo trèo lên mái nhà, mỗi con một cái gáo, cùng tưới xuống. Mưa thật thì không cười khúc khích. Nhưng nó vẫn hát, hát tới tối.")),
    story("nhim-dau", vi!("Hái nhầm"), vi!("Nhím Dâu hay ngủ trong vườn dâu, và đã bị hái nhầm ba lần. Lần nào nó cũng nằm im trong rổ, đợi về tới bếp mới ngáp một cái. Cả bếp giật mình. Nó chào mọi người, rồi xin một cốc sữa.")),
    story("nhim-dau", vi!("Dâu trên gai"), vi!("Nó muốn tặng mỗi con một quả dâu, nên cắm hết lên gai mang đi. Tới nơi thì chẳng ai thấy quả nào, vì dâu với nó cùng một màu. Nó quay lưng lại cho cả đảo tìm. Tìm tới chiều, vui như đi hội.")),
    story("nhim-dau", vi!("Áo bông"), vi!("Nhím Dâu thích được ôm mà ngại gai. Nó đứng xa xa, dang tay ra, coi như ôm rồi. Hôm sau cả đảo tới, con nào cũng mặc áo bông thật dày. Ôm xong, áo thủng lỗ chỗ và thơm mùi dâu. Không ai chịu mang đi vá.")),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isle::SPECIES;
    use std::collections::BTreeSet;

    #[test]
    fn no_code_is_used_twice() {
        let count = |codes: Vec<&str>| {
            let all = codes.len();
            assert_eq!(codes.into_iter().collect::<BTreeSet<_>>().len(), all);
        };
        count(FOODS.iter().map(|x| x.code).collect());
        count(GAMES.iter().map(|x| x.code).collect());
        count(MOMENTS.iter().map(|x| x.code).collect());
        count(WHIMS.iter().map(|x| x.code).collect());
        count(TRICKS.iter().map(|x| x.code).collect());
        count(WEARS.iter().map(|x| x.code).collect());
        count(TRAITS.iter().map(|x| x.code).collect());
        count(FORMS.iter().map(|x| x.code).collect());
    }

    #[test]
    fn every_course_has_enough_for_a_changing_menu_and_every_species_has_three_stories() {
        for course in Course::ALL {
            assert_eq!(FOODS[..TASTED].iter().filter(|f| f.course == course).count(), 10, "{course:?}");
        }
        for s in SPECIES {
            assert_eq!(STORIES.iter().filter(|x| x.sp == s.code).count(), 3, "{}", s.code);
        }
        assert!(TRAITS.iter().all(|t| IDLES.iter().filter(|i| i.mind == t.code).count() == 3));
        assert!(TRICKS.windows(2).all(|w| w[0].days < w[1].days));
    }

    /// Món nào cũng phải mở được: điều kiện không đòi nhiều hơn những gì có trong game.
    #[test]
    fn every_wear_can_be_reached() {
        for w in WEARS {
            match w.need {
                Need::Foods(n) => assert!(n <= FOODS.len()),
                Need::Moments(n) => assert!(n <= MOMENTS.len()),
                Need::Score(code, n) => assert!(game(code).is_some() && n > 0),
                _ => {}
            }
        }
    }
}
