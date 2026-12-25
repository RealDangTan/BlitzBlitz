//! Nội dung của Đảo nhỏ, bản 0.1: loài, đồ lạ và đồ trong cửa hàng. Chép từ mục 5 của docs/game-nuoi-thu.md.
//!
//! Mã là thứ được cất trong dữ liệu, nên không đổi mã đã phát hành. Thêm một loài hay một món là thêm một dòng ở đây và
//! hình vẽ của nó bên `ui/widgets`, không đụng tới luật.

use crate::vi;

/// Vùng thám hiểm duy nhất của bản 0.1.
pub const MEADOW: &str = "dong-la-non";
pub const MEADOW_NAME: &str = vi!("Đồng Lá Non");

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
}

pub const SPECIES: [Species; 2] = [
    Species {
        code: "rua-reu",
        name: vi!("Rùa Rêu"),
        line: vi!("Mai phủ rêu, đi chậm, hay ngủ gật."),
        home: MEADOW,
        nick: "Mận",
    },
    Species {
        code: "tho-la",
        name: vi!("Thỏ Lá"),
        line: vi!("Tai như hai chiếc lá, nghe gì cũng vểnh lên."),
        home: MEADOW,
        nick: "Bông",
    },
];

/// Hai quả trứng trôi vào bờ lúc mở đảo.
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
