//! Nội dung ngoài đảo: loài, đồ lạ và đồ trong cửa hàng. Chép từ mục 5 của docs/game-nuoi-thu.md. Nội dung trong nhà của
//! thú nằm ở `life.rs`.
//!
//! Mã là thứ được cất trong dữ liệu, nên không đổi mã đã phát hành. Thêm một loài hay một món là thêm một dòng ở đây và
//! hình vẽ của nó bên `ui/widgets`, không đụng tới luật.

use crate::vi;

/// Vùng thám hiểm duy nhất đã mở.
pub const MEADOW: &str = "dong-la-non";
pub const MEADOW_NAME: &str = vi!("Đồng Lá Non");
/// Ba vùng chưa mở. Trứng của các loài ở đó thỉnh thoảng lạc tới Đồng Lá Non.
const LANTERN: &str = "rung-den-long";
const TIDE: &str = "bai-thuy-trieu";
const CLOUD: &str = "dinh-may-ngu";

/// Tên và lời kể là câu tiếng Việt, nơi dùng gọi `t!(x.name)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Species {
    pub code: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    /// Vùng sở trường.
    pub home: &'static str,
    /// Tên gợi ý lúc nó vừa nở. Tên riêng nên không dịch.
    pub nick: &'static str,
    /// Trứng của loài này có lạc tới Đồng Lá Non không. Không thì nó chỉ đến từ quà lên Level hoặc từ Shop.
    pub wild: bool,
    /// Lời kể riêng cho ba dạng Ú, Lanh, Êm, theo thứ tự trong [`super::FORMS`] sau dạng Gốc.
    pub forms: [&'static str; 3],
}

impl Species {
    /// Lời kể khi nó đã lớn thành dạng này. Dạng Gốc thì là lời kể của loài.
    pub fn form_line(&self, form: &str) -> &'static str {
        let at = super::FORMS.iter().position(|f| f.code == form).unwrap_or(0);
        at.checked_sub(1).map_or(self.line, |i| self.forms[i])
    }
}

pub const SPECIES: [Species; 14] = [
    Species {
        code: "rua-reu",
        name: vi!("Rùa Rêu"),
        line: vi!("Mai phủ rêu, đi chậm, hay ngủ gật."),
        home: MEADOW,
        nick: "Mận",
        wild: true,
        forms: [
            vi!("Mai phồng như cái bánh bao."),
            vi!("Con rùa đầu tiên chạy thắng chính cái bóng của nó."),
            vi!("Rêu trên mai nở hoa kín."),
        ],
    },
    Species {
        code: "tho-la",
        name: vi!("Thỏ Lá"),
        line: vi!("Tai như hai chiếc lá, nghe gì cũng vểnh lên."),
        home: MEADOW,
        nick: "Bông",
        wild: true,
        forms: [
            vi!("Hai má lúc nào cũng còn để dành."),
            vi!("Buộc hai tai ra sau cho khỏi vướng."),
            vi!("Tai rũ xuống như hai tấm chăn."),
        ],
    },
    Species {
        code: "cu-den",
        name: vi!("Cú Đèn"),
        line: vi!("Tròn vo, bụng sáng như đèn ngủ."),
        home: LANTERN,
        nick: "Nến",
        wild: true,
        forms: [vi!("Tròn tới mức lăn nhanh hơn bay."), vi!("Bay vòng quanh phòng, quên mất là mình đang ở trong nhà."), vi!("Bụng sáng dịu, đọc sách cạnh nó được.")],
    },
    Species {
        code: "cao-tro",
        name: vi!("Cáo Tro"),
        line: vi!("Chân lấm tro, thích giấu đồ."),
        home: LANTERN,
        nick: "Tro",
        wild: true,
        forms: [vi!("Giấu đồ ăn vào bụng, chỗ không ai tìm."), vi!("Vừa thấy đó đã ở bên kia, và cái thìa cũng vậy."), vi!("Lấy đuôi làm gối, cho bạn mượn một nửa.")],
    },
    Species {
        code: "tac-ke-hoa",
        name: vi!("Tắc Kè Hoa"),
        line: vi!("Nghĩ là mình đang tàng hình."),
        home: LANTERN,
        nick: "Màu",
        wild: true,
        forms: [vi!("Tàng hình được, trừ cái bụng."), vi!("Đổi chỗ nhanh hơn đổi màu."), vi!("Nằm đâu thì thành màu của chỗ đó, kể cả tay bạn.")],
    },
    Species {
        code: "rai-ca-song",
        name: vi!("Rái Cá Sóng"),
        line: vi!("Luôn ôm một viên sỏi yêu thích."),
        home: TIDE,
        nick: "Sóng",
        wild: true,
        forms: [vi!("Nổi rất tốt, không cần bơi."), vi!("Trượt từ cửa bếp tới phòng tắm trong một hơi."), vi!("Nằm ngửa, đặt viên sỏi lên bụng, kể chuyện cho nó nghe.")],
    },
    Species {
        code: "meo-may",
        name: vi!("Mèo Mây"),
        line: vi!("Mềm tới mức hơi bay lên khi vui."),
        home: CLOUD,
        nick: "Bồng",
        wild: true,
        forms: [vi!("Một đám mây đã ăn no."), vi!("Mây trước cơn gió."), vi!("Chạm vào thì như không chạm vào gì, nhưng ấm.")],
    },
    Species {
        code: "de-suong",
        name: vi!("Dê Sương"),
        line: vi!("Râu đọng sương, đứng chỗ nào cũng vững."),
        home: CLOUD,
        nick: "Sương",
        wild: true,
        forms: [vi!("Đứng trên cái ghế, cái ghế xin nghỉ."), vi!("Nhảy lên nóc tủ để lấy đà nhảy xuống."), vi!("Râu dài thêm, sương trên râu rơi chậm lại.")],
    },
    Species {
        code: "gau-mat",
        name: vi!("Gấu Mật"),
        line: vi!("Má dính mật, hỏi thì bảo má tự ngọt."),
        home: MEADOW,
        nick: "Nếp",
        wild: false,
        forms: [vi!("Bụng tròn như hũ mật, lắc nhẹ nghe óc ách."), vi!("Chạy trước đàn ong đúng một bước."), vi!("Ôm ai cũng dính, nên ôm hơi lâu.")],
    },
    Species {
        code: "cut-tuyet",
        name: vi!("Cụt Tuyết"),
        line: vi!("Mặc lễ phục cả ngày, trên đầu vẫn còn tuyết."),
        home: CLOUD,
        nick: "Kem",
        wild: false,
        forms: [vi!("Trượt bằng bụng, hãm cũng bằng bụng."), vi!("Lạch bạch nhanh tới mức trông như đang bay."), vi!("Lông dày thêm một lớp, cho bạn áp tay vào.")],
    },
    Species {
        code: "huou-sao",
        name: vi!("Hươu Sao"),
        line: vi!("Mỗi đốm trên lưng là một ngôi sao, nó bảo thế."),
        home: LANTERN,
        nick: "Đốm",
        wild: false,
        forms: [vi!("Không béo lên, chỉ là các đốm xa nhau ra."), vi!("Vụt qua một cái, như sao băng có bốn chân."), vi!("Đứng yên thì chim tưởng sừng là cành cây.")],
    },
    Species {
        code: "rong-than",
        name: vi!("Rồng Than"),
        line: vi!("Định phun lửa, chỉ ra một cụm khói tròn."),
        home: LANTERN,
        nick: "Khói",
        wild: false,
        forms: [vi!("Bụng ấm như cái lò, lúc nào cũng có con tới dựa nhờ."), vi!("Hai cánh bé đập rất hăng, chân thì vẫn chạm đất."), vi!("Than hồng âm ỉ, nướng một củ khoai thì vừa.")],
    },
    Species {
        code: "ech-mua",
        name: vi!("Ếch Mưa"),
        line: vi!("Trời chưa mưa mà nó đã ngồi đợi sẵn."),
        home: TIDE,
        nick: "Ộp",
        wild: false,
        forms: [vi!("Nhảy vào vũng nước là hết vũng nước."), vi!("Nhảy giữa hai giọt mưa mà không ướt."), vi!("Kêu nho nhỏ, nghe như mưa ngoài hiên.")],
    },
    Species {
        code: "nhim-dau",
        name: vi!("Nhím Dâu"),
        line: vi!("Trông như quả dâu, ngày nào cũng có con ngửi nhầm."),
        home: MEADOW,
        nick: "Mứt",
        wild: false,
        forms: [vi!("Quả dâu to nhất vườn, và biết đi."), vi!("Cuộn tròn lại rồi lăn, khỏi cần chạy."), vi!("Gai mềm ra rồi, giờ thì ôm được.")],
    },
];

/// Hai quả trứng trôi vào bờ lúc mở đảo. Sáu loài hoang còn lại thì nhặt được trứng lúc đi thám hiểm.
pub const FIRST_EGGS: [&str; 2] = ["rua-reu", "tho-la"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Curio {
    pub code: &'static str,
    pub name: &'static str,
    pub line: &'static str,
}

/// Đồ lạ của Đồng Lá Non.
pub const CURIOS: [Curio; 6] = [
    Curio { code: "co-bon-la", name: vi!("Cỏ bốn lá"), line: vi!("Thỏ Lá bảo nó từng thấy cỏ năm lá. Không ai tin.") },
    Curio { code: "soi-hinh-tim", name: vi!("Sỏi hình tim"), line: vi!("Nhìn nghiêng thì giống củ khoai.") },
    Curio { code: "long-vu-lac", name: vi!("Lông vũ lạc"), line: vi!("Chủ của nó chắc đang bay hơi lệch.") },
    Curio { code: "qua-soi-rong", name: vi!("Quả sồi rỗng"), line: vi!("Bên trong có một chiếc giường rất nhỏ.") },
    Curio { code: "cuc-ao-xanh", name: vi!("Cúc áo xanh"), line: vi!("Áo của ai mà to thế này?") },
    Curio { code: "chong-chong-gay", name: vi!("Chong chóng gãy"), line: vi!("Vẫn quay, chỉ là quay theo ý nó.") },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Good {
    pub code: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    pub price: i64,
}

pub const GOODS: [Good; 8] = [
    Good { code: "bui-co", name: vi!("Bụi cỏ mềm"), line: vi!("Mềm tới mức con nào đi ngang cũng muốn nằm thử."), price: 40 },
    Good { code: "da-phang", name: vi!("Đá phẳng"), line: vi!("Trưa nắng thì ấm lưng, hợp để nằm phơi."), price: 50 },
    Good { code: "khom-hoa", name: vi!("Khóm hoa dại"), line: vi!("Không ai trồng cả, tự mọc rồi tự đẹp."), price: 60 },
    Good { code: "dem-rom", name: vi!("Đệm rơm"), line: vi!("Dành cho con nào hay ngủ ngày."), price: 70 },
    Good { code: "ghe-go", name: vi!("Ghế gỗ"), line: vi!("Vừa hai con nhỏ, hoặc một con to."), price: 80 },
    Good { code: "cay-tao", name: vi!("Cây táo lùn"), line: vi!("Thấp vừa tầm với, khỏi cần leo."), price: 90 },
    Good { code: "thuyen-giay", name: vi!("Thuyền giấy"), line: vi!("Thả xuống nước là trôi."), price: 100 },
    Good { code: "tham-da-ngoai", name: vi!("Thảm dã ngoại"), line: vi!("Trải ra là thành buổi dã ngoại."), price: 110 },
];

pub fn species(code: &str) -> Option<&'static Species> {
    SPECIES.iter().find(|s| s.code == code)
}

pub fn curio(code: &str) -> Option<&'static Curio> {
    CURIOS.iter().find(|c| c.code == code)
}

pub fn good(code: &str) -> Option<&'static Good> {
    GOODS.iter().find(|g| g.code == code)
}
