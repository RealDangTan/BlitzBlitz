//! Hình dán (Stamp) của Board: có những hình nào, vẽ ra sao. Màn Board, hình thu nhỏ và widget đều vẽ từ bảng này.
//!
//! Mỗi hình vẽ trên lưới 24 × 24, gồm vài lớp chồng lên nhau, màu viết thẳng vì hình dán không đổi theo Sáng, Tối. Viền
//! giấy trắng quanh hình thì nơi vẽ tự thêm, bằng cách vẽ các lớp với nét trắng dày [`PAPER`] ở dưới cùng. Vài đường nét
//! lấy từ Lucide (lucide.dev, giấy phép ISC).

use crate::vi;

/// Cạnh của lưới vẽ.
pub const GRID: f64 = 24.0;
/// Nét trắng dày chừng này, vẽ dưới cùng, thành viền giấy của hình dán.
pub const PAPER: f64 = 5.0;

pub struct Layer {
    pub d: &'static str,
    /// Màu tô và màu nét. Trống là không có.
    pub fill: &'static str,
    pub line: &'static str,
    pub wide: f64,
}

pub struct Stamp {
    pub look: &'static str,
    /// Tên tiếng Việt, còn phải qua `t!`.
    pub name: &'static str,
    pub art: &'static [Layer],
}

/// Mảng màu có viền.
const fn body(d: &'static str, fill: &'static str, line: &'static str) -> Layer {
    Layer { d, fill, line, wide: 1.4 }
}

/// Nét không tô.
const fn line(d: &'static str, line: &'static str, wide: f64) -> Layer {
    Layer { d, fill: "", line, wide }
}

const DISC: &str = "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0z";
const WHITE: &str = "#ffffff";
const DARK: &str = "#23284a";
const YELLOW: &str = "#ffd21f";
const GOLD: &str = "#d99a00";
const CORAL: &str = "#ff8a65";
const BRICK: &str = "#d2512b";
const RED: &str = "#ff5a5f";
const WINE: &str = "#b3262f";
const MINT: &str = "#5fdd9d";
const MOSS: &str = "#1f8a56";
const SKY: &str = "#4cc3ff";
const SEA: &str = "#1a7dbd";
const GRAPE: &str = "#c794ff";
const PLUM: &str = "#7a3fd1";
const PINK: &str = "#ff8fc0";

/// Tám hình đầu nằm trên vòng chọn nhanh, theo chiều kim đồng hồ từ trên xuống.
pub static ALL: [Stamp; 30] = [
    Stamp {
        look: "like",
        name: vi!("Thích"),
        art: &[
            body("M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88z", YELLOW, GOLD),
            body("M4 10h3v12H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2z", SKY, SEA),
        ],
    },
    Stamp { look: "plus-one", name: vi!("Cộng một"), art: &[body(DISC, SKY, SEA), line("M4.9 12.4h6.2M8 9.3v6.2M13.8 9.5l2.7-1.9v8.8", WHITE, 2.4)] },
    Stamp {
        look: "star",
        name: vi!("Ngôi sao"),
        art: &[
            body(
                "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.12 2.12 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.12 2.12 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16z",
                YELLOW,
                GOLD,
            ),
            line("M9.8 10.8v.9M14.2 10.8v.9M10.5 14.1q1.5 1.3 3 0", DARK, 1.4),
        ],
    },
    Stamp { look: "question", name: vi!("Câu hỏi"), art: &[body(DISC, GRAPE, PLUM), line("M9 9.4a3 3 0 1 1 4.5 2.6c-1 .6-1.5 1.1-1.5 2.1M12 17.4h.01", WHITE, 2.6)] },
    Stamp {
        look: "dislike",
        name: vi!("Chưa ưng"),
        art: &[
            body("M9 18.12 10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88z", YELLOW, GOLD),
            body("M20 14h-3V2h3a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2z", CORAL, BRICK),
        ],
    },
    Stamp {
        look: "heart",
        name: vi!("Trái tim"),
        art: &[
            body("M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5z", RED, WINE),
            line("M5.4 9.2a2.4 2.4 0 0 1 1.9-2.3", WHITE, 1.6),
        ],
    },
    Stamp { look: "check", name: vi!("Đồng ý"), art: &[body(DISC, MINT, MOSS), line("M7.2 12.5l3.2 3.2 6.4-6.8", WHITE, 2.8)] },
    Stamp {
        look: "fire",
        name: vi!("Cháy quá"),
        art: &[
            body("M12 3q1 4 4 6.5t3 5.5a1 1 0 0 1-14 0 5 5 0 0 1 1-3 1 1 0 0 0 5 0c0-2-1.5-3-1.5-5q0-2 2.5-4z", CORAL, BRICK),
            Layer { d: "M12.4 12.6q.5 1.7 1.7 2.6a3 3 0 1 1-4.7 1.2q1.3.4 2-.6t1-3.2z", fill: YELLOW, line: "", wide: 0.0 },
        ],
    },
    Stamp { look: "cross", name: vi!("Không ổn"), art: &[body(DISC, RED, WINE), line("M8 8l8 8M16 8l-8 8", WHITE, 2.8)] },
    Stamp {
        look: "alert",
        name: vi!("Chú ý"),
        art: &[body("M10.3 3.9 1.9 18a2 2 0 0 0 1.7 3h16.8a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z", YELLOW, GOLD), line("M12 9v4.4M12 17.2h.01", DARK, 2.4)],
    },
    Stamp {
        look: "idea",
        name: vi!("Ý hay"),
        art: &[
            body("M9 17.5c-.1-1.6-.7-2.4-1.5-3.2a6.6 6.6 0 1 1 9 0c-.8.8-1.4 1.6-1.5 3.2z", YELLOW, GOLD),
            body("M9.2 17.5h5.6v2.4a1.6 1.6 0 0 1-1.6 1.6h-2.4a1.6 1.6 0 0 1-1.6-1.6z", "#c9cfe6", "#6b7196"),
            line("M8.6 9.2a3.4 3.4 0 0 1 2.6-3", WHITE, 1.5),
        ],
    },
    Stamp {
        look: "party",
        name: vi!("Pháo giấy"),
        art: &[
            body("M6.591 8.465a1 1 0 0 1 1.585-.249l7.595 7.454a1 1 0 0 1-.341 1.646l-12.134 4.68A1 1 0 0 1 2 20.713z", GRAPE, PLUM),
            line("M5 12.4l6.6 6.4M3.6 16.4l4 4", WHITE, 1.5),
            line("M10 2a3 3 0 0 1 .8 3.2M22 11.8a3 3 0 0 0-4.2.2", CORAL, 1.8),
            line("M14.5 8.8c0-.8.4-1.6 1.8-1.6 1.1 0 1.8-.5 1.8-1.6C18.1 3 20.6 2 22 2", SEA, 1.8),
            line("M15 2.4h.01M21 16h.01M6 3h.01M21.6 7h.01", GOLD, 2.4),
        ],
    },
    Stamp {
        look: "laugh",
        name: vi!("Cười lớn"),
        art: &[body(DISC, YELLOW, GOLD), line("M6.8 10q1.3-1.9 2.6 0M14.6 10q1.3-1.9 2.6 0", DARK, 1.5), body("M7.2 13.2h9.6a4.8 4.8 0 0 1-9.6 0z", WINE, DARK)],
    },
    Stamp {
        look: "love",
        name: vi!("Mê quá"),
        art: &[
            body(DISC, YELLOW, GOLD),
            body("M8 12 5.6 9.6A1.5 1.5 0 0 1 8 7.9a1.5 1.5 0 0 1 2.4 1.7zM16 12l-2.4-2.4A1.5 1.5 0 0 1 16 7.9a1.5 1.5 0 0 1 2.4 1.7z", RED, RED),
            line("M8.4 15.4q3.6 2.9 7.2 0", DARK, 1.5),
        ],
    },
    Stamp {
        look: "wow",
        name: vi!("Bất ngờ"),
        art: &[body(DISC, YELLOW, GOLD), line("M8.3 9v.9M15.7 9v.9", DARK, 2.0), body("M9.9 15.4a2.1 2.6 0 1 0 4.2 0a2.1 2.6 0 1 0 -4.2 0z", WINE, DARK)],
    },
    Stamp {
        look: "sad",
        name: vi!("Buồn"),
        art: &[
            body(DISC, SKY, SEA),
            line("M8.3 9.6v.9M15.7 9.6v.9M8.8 16.9q3.2-2.6 6.4 0", DARK, 1.6),
            body("M17.6 12.4q1.6 2.2 1.6 3.3a1.6 1.6 0 0 1-3.2 0q0-1.1 1.6-3.3z", WHITE, SEA),
        ],
    },
    Stamp {
        look: "eyes",
        name: vi!("Để mắt tới"),
        art: &[
            body("M2.8 12a4.3 6.6 0 1 0 8.6 0a4.3 6.6 0 1 0 -8.6 0zM12.6 12a4.3 6.6 0 1 0 8.6 0a4.3 6.6 0 1 0 -8.6 0z", WHITE, DARK),
            Layer { d: "M6.4 13a2.1 2.9 0 1 0 4.2 0a2.1 2.9 0 1 0 -4.2 0zM16.2 13a2.1 2.9 0 1 0 4.2 0a2.1 2.9 0 1 0 -4.2 0z", fill: DARK, line: "", wide: 0.0 },
        ],
    },
    Stamp {
        look: "hundred",
        name: vi!("Trăm điểm"),
        art: &[line("M3.4 7.8l2.3-1.9v8.6M9 10.2a2.2 4.2 0 1 0 4.4 0a2.2 4.2 0 1 0 -4.4 0zM16.4 10.2a2.2 4.2 0 1 0 4.4 0a2.2 4.2 0 1 0 -4.4 0z", RED, 2.6), line("M5 18.6q7-1.7 14.4-.5", RED, 2.0)],
    },
    Stamp {
        look: "rocket",
        name: vi!("Phóng thôi"),
        art: &[
            body("M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z", CORAL, BRICK),
            body("M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5zM9 12H4s.55-3.03 2-4c1.62-1.08 5 .05 5 .05z", RED, WINE),
            body("M9 12a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.4 22.4 0 0 1-4 2z", "#f1f4fd", "#4b5178"),
            body("M14.2 8.2a1.7 1.7 0 1 0 3.4 0a1.7 1.7 0 1 0 -3.4 0z", SKY, SEA),
        ],
    },
    Stamp {
        look: "trophy",
        name: vi!("Vô địch"),
        art: &[
            line("M18 10h1.5A2.5 2.5 0 0 0 22 7.5V5a1 1 0 0 0-1-1h-3M6 10H4.5A2.5 2.5 0 0 1 2 7.5V5a1 1 0 0 1 1-1h3", GOLD, 1.8),
            body("M10 14.2h4v3.4l2.6 2.6V22H7.4v-1.8l2.6-2.6z", CORAL, BRICK),
            body("M6 9a6 6 0 0 0 12 0V3a1 1 0 0 0-1-1H7a1 1 0 0 0-1 1z", YELLOW, GOLD),
            line("M8.8 5v3.6", WHITE, 1.6),
        ],
    },
    Stamp {
        look: "gem",
        name: vi!("Quý giá"),
        art: &[
            body("M17 3a2 2 0 0 1 1.6.8l3 4a2 2 0 0 1 .013 2.382l-7.99 10.986a2 2 0 0 1-3.247 0l-7.99-10.986A2 2 0 0 1 2.4 7.8l2.998-3.997A2 2 0 0 1 7 3z", SKY, SEA),
            line("M10.5 3 8 9l4 13 4-13-2.5-6M2 9h20", WHITE, 1.1),
        ],
    },
    Stamp {
        look: "crown",
        name: vi!("Số một"),
        art: &[
            body("M11.562 3.266a.5.5 0 0 1 .876 0L15.39 8.87a1 1 0 0 0 1.516.294L21.183 5.5a.5.5 0 0 1 .798.519l-2.834 10.246a1 1 0 0 1-.956.734H5.81a1 1 0 0 1-.957-.734L2.02 6.02a.5.5 0 0 1 .798-.519l4.276 3.664a1 1 0 0 0 1.516-.294z", YELLOW, GOLD),
            line("M5.4 20.6h13.2", GOLD, 2.0),
            line("M12 12.4h.01M8.2 13h.01M15.8 13h.01", RED, 2.2),
        ],
    },
    Stamp {
        look: "zap",
        name: vi!("Làm gấp"),
        art: &[body("M15.914 4a1.5 1.5 0 0 0-2.474-1.561l-9 9A1.5 1.5 0 0 0 5.5 14h4.002a.5.5 0 0 1 .471.666L8.086 20a1.5 1.5 0 0 0 2.475 1.56l9-9A1.5 1.5 0 0 0 18.5 10h-3.997a.5.5 0 0 1-.472-.667z", YELLOW, GOLD)],
    },
    Stamp {
        look: "flag",
        name: vi!("Đánh dấu"),
        art: &[body("M4 15.5V4a1 1 0 0 1 .4-.8A6 6 0 0 1 8 2c3 0 5 2 7.333 2q2 0 3.067-.8A1 1 0 0 1 20 4v10a1 1 0 0 1-.4.8A6 6 0 0 1 16 16c-3 0-5-2-8-2a6 6 0 0 0-4 1.5z", CORAL, BRICK), line("M4 3v19", DARK, 2.0)],
    },
    Stamp {
        look: "gift",
        name: vi!("Quà"),
        art: &[
            line("M7.5 7a1 1 0 0 1 0-5A4.8 8 0 0 1 12 7a4.8 8 0 0 1 4.5-5 1 1 0 0 1 0 5", PLUM, 1.8),
            body("M4 10h16v9a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z", PINK, "#c74583"),
            body("M4 7h16a1 1 0 0 1 1 1v2a1 1 0 0 1 -1 1h-16a1 1 0 0 1 -1 -1v-2a1 1 0 0 1 1 -1z", PINK, "#c74583"),
            line("M12 7.6v12.8", GRAPE, 3.0),
        ],
    },
    Stamp {
        look: "coffee",
        name: vi!("Nghỉ tí"),
        art: &[
            line("M17 9.6h1a3 3 0 1 1 0 6h-1", BRICK, 2.0),
            body("M4 8h12a1 1 0 0 1 1 1v8a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4V9a1 1 0 0 1 1-1z", CORAL, BRICK),
            line("M6.4 2.4v2.6M10 2.4v2.6M13.6 2.4v2.6", "#9399b5", 1.7),
        ],
    },
    Stamp {
        look: "hourglass",
        name: vi!("Chờ chút"),
        art: &[
            body("M7 2.6v3.6a2 2 0 0 0 .586 1.414L12 12l4.414-4.386A2 2 0 0 0 17 6.2V2.6zM17 21.4v-3.6a2 2 0 0 0-.586-1.414L12 12l-4.414 4.386A2 2 0 0 0 7 17.8v3.6z", "#dcf2ff", SEA),
            Layer { d: "M9.4 7.2h5.2L12 9.9zM8.6 20.4v-1.8l3.4-2.4 3.4 2.4v1.8z", fill: YELLOW, line: "", wide: 0.0 },
            line("M5 22h14M5 2h14", BRICK, 2.2),
        ],
    },
    Stamp {
        look: "clover",
        name: vi!("May mắn"),
        art: &[
            line("M12.4 12.6q-2.4 5-7.4 8.6", MOSS, 2.0),
            body("M4.02 12a2.827 2.827 0 1 1 3.81-4.17A2.827 2.827 0 1 1 12 4.02a2.827 2.827 0 1 1 4.17 3.81A2.827 2.827 0 1 1 19.98 12a2.827 2.827 0 1 1-3.81 4.17A2.827 2.827 0 1 1 12 19.98a2.827 2.827 0 1 1-4.17-3.81A1 1 0 1 1 4 12z", MINT, MOSS),
            line("M9 9l6 6M15 9l-6 6", MOSS, 1.1),
        ],
    },
    Stamp {
        look: "paw",
        name: vi!("Dấu chân"),
        art: &[body(
            "M9 4a2 2 0 1 0 4 0a2 2 0 1 0 -4 0zM16 8a2 2 0 1 0 4 0a2 2 0 1 0 -4 0zM18 16a2 2 0 1 0 4 0a2 2 0 1 0 -4 0zM9 10a5 5 0 0 1 5 5v3.5a3.5 3.5 0 0 1-6.84 1.045q-.64-2.065-2.7-2.705A3.5 3.5 0 0 1 5.5 10z",
            GRAPE,
            PLUM,
        )],
    },
    Stamp {
        look: "cat",
        name: vi!("Mèo con"),
        art: &[
            body("M12 5c.67 0 1.35.09 2 .26 1.78-2 5.03-2.84 6.42-2.26 1.4.58-.42 7-.42 7 .57 1.07 1 2.24 1 3.44C21 17.9 16.97 21 12 21s-9-3-9-7.56c0-1.25.5-2.4 1-3.44 0 0-1.89-6.42-.5-7s4.72.23 6.5 2.23A9 9 0 0 1 12 5z", CORAL, BRICK),
            line("M8 12.6v.9M16 12.6v.9", DARK, 1.8),
            body("M11.25 16.25h1.5L12 17z", DARK, DARK),
            line("M10 18.2q1 .7 2-.4 1 1.1 2 .4", DARK, 1.2),
        ],
    },
];

/// Hình dán có `look` này. Hình của một bản app mới hơn thì thành ngôi sao, để chỗ đó không trống.
pub fn known(look: &str) -> &'static Stamp {
    ALL.iter().find(|s| s.look == look).unwrap_or(&ALL[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_stamp_has_its_own_look_and_name() {
        assert_eq!(ALL.iter().map(|s| s.look).collect::<HashSet<_>>().len(), ALL.len());
        assert_eq!(ALL.iter().map(|s| s.name).collect::<HashSet<_>>().len(), ALL.len());
        assert!(ALL.iter().all(|s| s.art.iter().all(|l| l.d.starts_with('M') && !(l.fill.is_empty() && l.line.is_empty()))));
    }

    #[test]
    fn a_stamp_from_a_newer_app_is_a_star() {
        assert_eq!((known("fire").look, known("lạ").look), ("fire", "star"));
    }
}
