//! Từ CountPaper.dc.html của bản vẽ: mặt của một đếm ngày, gồm icon, tên, con số thật to và ngày của nó. Thẻ trên bảng
//! ([`CountCard`]), hình xem trước của [`CountPicker`] và đầu bảng chi tiết đều vẽ bằng nó.
use crate::prelude::*;
use blitz_core::{Count, fmt};
use kit::view::Word;

/// Những gì cần để vẽ một đếm ngày. Con số do `core` tính ở `Count::read`.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct CountFace {
    /// Từng con số và đơn vị của nó, nhiều nhất hai.
    pub parts: Vec<(i64, String)>,
    /// Đang đếm lên từ một ngày đã qua.
    pub up: bool,
    /// Hôm nay đúng là ngày đó.
    pub today: bool,
    /// "Còn tới 6/2/2027"
    pub line: String,
    pub icon: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub look: Word, // ["plain","full","frame","dots","soft","stripes","check","fade","stitch","lined","calendar","ticket","candy","waves","chalk","night","neon","gold","snow","wood","sakura","circuit","aurora","glass","holo","airmail","melon","comic","cloud"]
}

/// Icon của một đếm ngày ở những nơi phải có icon: đầu bảng chi tiết, dòng chữ, ô lịch. Chưa chọn thì là đồng hồ cát.
pub fn count_icon(own: &str) -> &str {
    if own.is_empty() { "hourglass" } else { own }
}

impl CountFace {
    pub fn of(t: &blitz_core::Task, today: Day) -> Option<CountFace> {
        t.counting().map(|c| CountFace::read(c, today))
    }

    pub fn read(c: &Count, today: Day) -> CountFace {
        let r = c.read(today);
        let parts = r.parts.iter().map(|(n, unit)| (*n, (*unit).to_owned())).collect();
        CountFace { parts, up: r.up, today: r.today, line: r.line, icon: c.icon.clone(), look: c.look.as_str() }
    }

    /// Đúng ngày mà không có con số nào để đọc. Ngày kỷ niệm của một thứ đang đếm lên thì vẫn có: "2 năm".
    fn bare(&self) -> bool {
        self.today && self.parts.iter().all(|(n, _)| *n == 0)
    }
}

/// Một con số đã thành chữ, và đơn vị của nó.
#[derive(Clone, PartialEq)]
struct Part {
    n: String,
    unit: String,
}

/// Mặt giấy của một kiểu thẻ. Mọi màu chữ đều đủ đậm trên nền của nó.
#[derive(Clone, Copy)]
struct Skin {
    /// Nền, màu viền, và những gì khác của lớp ngoài.
    face: &'static str,
    /// Tờ giấy bên trong khung. Trống là kiểu này không có khung.
    sheet: &'static str,
    pad: &'static str,
    radius: u8,
    ink: &'static str,
    /// Chữ nhỏ: dòng ngày, tên thư mục, chuông.
    quiet: &'static str,
    number: &'static str,
    /// Nền tròn sau icon, và màu trong icon.
    badge: &'static str,
    glyph: &'static str,
}

/// Hai lỗ của tờ lịch bóc, và dải màu ở đầu tờ.
const TORN: &str = "background: radial-gradient(circle at 27% 9px, var(--paper) 0 4px, transparent 4.5px), radial-gradient(circle at 73% 9px, var(--paper) 0 4px, transparent 4.5px), linear-gradient(var(--face) 0 18px, var(--edge) 18px 21px, var(--paper) 21px); border-color: var(--line)";
/// Khuyết tròn ở hai bên cuống vé. Khoét cả viền, nên dùng mặt nạ.
const STUB: &str = "background: var(--face); border-color: var(--edge); mask: radial-gradient(circle 10px at 0 50%, transparent 96%, #000) left / 51% 100% no-repeat, radial-gradient(circle 10px at 100% 50%, transparent 96%, #000) right / 51% 100% no-repeat";
const STUB_WIDE: &str = "background: var(--face); border-color: var(--edge); mask: radial-gradient(circle 7px at 0 50%, transparent 95%, #000) left / 51% 100% no-repeat, radial-gradient(circle 7px at 100% 50%, transparent 95%, #000) right / 51% 100% no-repeat";
const STARS: &str = "background: radial-gradient(circle at 11% 24%, #ffffff 0 1.3px, transparent 1.9px), radial-gradient(circle at 24% 72%, #ffffff 0 1px, transparent 1.6px), radial-gradient(circle at 38% 12%, #ffe9a6 0 1.4px, transparent 2px), radial-gradient(circle at 62% 86%, #ffffff 0 1.2px, transparent 1.8px), radial-gradient(circle at 78% 34%, #ffffff 0 1px, transparent 1.6px), radial-gradient(circle at 90% 74%, #ffe9a6 0 1.4px, transparent 2px), radial-gradient(circle at 93% 15%, #ffe9a6 0 7px, transparent 7.6px), linear-gradient(#171c46, #3b4088); border-color: #0f1233";
const SNOW: &str = "background: radial-gradient(circle at 9% 18%, #ffffff 0 2.6px, transparent 3.2px), radial-gradient(circle at 20% 52%, #ffffff 0 1.8px, transparent 2.4px), radial-gradient(circle at 35% 9%, #ffffff 0 2px, transparent 2.6px), radial-gradient(circle at 66% 12%, #ffffff 0 2.6px, transparent 3.2px), radial-gradient(circle at 81% 44%, #ffffff 0 1.8px, transparent 2.4px), radial-gradient(circle at 92% 16%, #ffffff 0 2.2px, transparent 2.8px), radial-gradient(60% 22px at 18% 100%, #ffffff 97%, transparent), radial-gradient(70% 17px at 76% 100%, #e4f0ff 97%, transparent), linear-gradient(#26417c, #456aad); border-color: #1a2f5e";
const SNOW_WIDE: &str = "background: radial-gradient(circle at 3% 16%, #ffffff 0 1.8px, transparent 2.4px), radial-gradient(circle at 38% 18%, #ffffff 0 2px, transparent 2.6px), radial-gradient(circle at 47% 58%, #ffffff 0 1.6px, transparent 2.2px), radial-gradient(circle at 57% 24%, #ffffff 0 1.8px, transparent 2.4px), linear-gradient(transparent calc(100% - 4px), #ffffff calc(100% - 4px)), linear-gradient(#26417c, #456aad); border-color: #1a2f5e";
const PETALS: &str = "background: radial-gradient(7px 4px at 8% 20%, #ff86b4 94%, transparent), radial-gradient(4px 7px at 15% 66%, #ff9dc3 94%, transparent), radial-gradient(6px 4px at 30% 8%, #ff9dc3 94%, transparent), radial-gradient(4px 6px at 71% 9%, #ff86b4 94%, transparent), radial-gradient(7px 4px at 90% 30%, #ff9dc3 94%, transparent), radial-gradient(5px 7px at 86% 80%, #ff86b4 94%, transparent), radial-gradient(7px 4px at 26% 95%, #ff86b4 94%, transparent), linear-gradient(#fff3f8, #ffd3e4); border-color: #e0609a";
const PETALS_WIDE: &str = "background: radial-gradient(7px 4px at 38% 24%, #ff86b4 94%, transparent), radial-gradient(4px 6px at 45% 72%, #ff9dc3 94%, transparent), radial-gradient(6px 4px at 52% 30%, #ff9dc3 94%, transparent), radial-gradient(7px 4px at 58% 90%, #ff86b4 94%, transparent), linear-gradient(#fff3f8, #ffd3e4); border-color: #e0609a";
const TRACES: &str = "background: radial-gradient(circle at 24px 24px, rgba(123, 224, 176, .5) 0 3px, transparent 3.6px) 0 0 / 48px 48px, linear-gradient(90deg, transparent 23px, rgba(123, 224, 176, .17) 23px 25px, transparent 25px) 0 0 / 48px 48px, linear-gradient(transparent 23px, rgba(123, 224, 176, .17) 23px 25px, transparent 25px) 0 0 / 96px 48px, #0c3a2d; border-color: #06231b";
const AURORA: &str = "background: radial-gradient(circle at 12% 16%, #ffffff 0 1px, transparent 1.6px), radial-gradient(circle at 88% 22%, #ffffff 0 1.2px, transparent 1.8px), radial-gradient(circle at 52% 7%, #ffffff 0 1px, transparent 1.6px), radial-gradient(60% 34% at 22% 40%, rgba(72, 214, 160, .55), transparent), radial-gradient(55% 40% at 76% 30%, rgba(167, 112, 255, .5), transparent), radial-gradient(70% 26% at 55% 62%, rgba(56, 176, 214, .42), transparent), linear-gradient(#0c1536, #17264f); border-color: #070d24";
const PANES: &str = "background: linear-gradient(118deg, transparent 31%, #2a2140 31% 33%, transparent 33% 66%, #2a2140 66% 68%, transparent 68%), linear-gradient(62deg, #ff8a65 0 27%, #2a2140 27% 29%, #ffd21f 29% 48%, #2a2140 48% 50%, #5fdd9d 50% 71%, #2a2140 71% 73%, #4cc3ff 73%); border-color: #2a2140";
const SKY: &str = "background: radial-gradient(circle at 5% 45%, #ffffff 0 7px, transparent 7.6px), radial-gradient(circle at 9% 41%, #ffffff 0 10px, transparent 10.6px), radial-gradient(circle at 13.5% 46%, #ffffff 0 6px, transparent 6.6px), radial-gradient(circle at 91% 33%, #ffffff 0 8px, transparent 8.6px), radial-gradient(circle at 95.5% 36%, #ffffff 0 6px, transparent 6.6px), radial-gradient(circle at 17px 20px, #ffffff 0 16px, transparent 16.6px) 0 100% / 34px 20px repeat-x, linear-gradient(#8fd6ff, #d6f1ff); border-color: #1e9bdb";
const SKY_WIDE: &str = "background: radial-gradient(circle at 10px 13px, #ffffff 0 9px, transparent 9.6px) 0 100% / 20px 9px repeat-x, linear-gradient(#8fd6ff, #d6f1ff); border-color: #1e9bdb";

/// Mỗi kiểu là một bộ nền và màu chữ. Chữ và chỗ đứng của chúng thì kiểu nào cũng như nhau.
fn skin(look: Word, wide: bool) -> Skin {
    // Phủ kín màu: mực của chính màu đó.
    let full = Skin {
        face: "background: var(--face); border-color: var(--edge)",
        sheet: "",
        pad: if wide { "7px 12px 7px 10px" } else { "15px 12px 13px" },
        radius: if wide { 12 } else { 16 },
        ink: "var(--hink)",
        quiet: "var(--hink)",
        number: "color: var(--hink)",
        badge: "rgba(255, 255, 255, .55)",
        glyph: "var(--face)",
    };
    // Giấy: vàng trên giấy trắng thì con số phải pha với màu mực của chính màu đó.
    let paper = Skin {
        face: "background: var(--paper); border-color: var(--line)",
        ink: "var(--ink)",
        quiet: "var(--ink-3)",
        number: "color: color-mix(in srgb, var(--edge) 60%, var(--tink))",
        badge: "var(--face)",
        glyph: "#ffffff",
        ..full
    };
    // Nền tối ở cả bản sáng lẫn bản tối của app.
    let dark = Skin { ink: "#ffffff", quiet: "rgba(255, 255, 255, .82)", number: "color: #ffffff", badge: "var(--face)", glyph: "#ffffff", ..full };
    match look {
        "full" => full,
        "dots" => Skin {
            face: if wide {
                "background: radial-gradient(circle, rgba(255, 255, 255, .34) 0 4px, transparent 4.5px) 0 0 / 18px 18px, var(--face); border-color: var(--edge)"
            } else {
                "background: radial-gradient(circle, rgba(255, 255, 255, .3) 0 8px, transparent 8.5px) 0 0 / 34px 34px, radial-gradient(circle, rgba(255, 255, 255, .3) 0 8px, transparent 8.5px) 17px 17px / 34px 34px, var(--face); border-color: var(--edge)"
            },
            number: "color: #ffffff; text-shadow: 2px 0 var(--hink), -2px 0 var(--hink), 0 2px var(--hink), 0 -2px var(--hink), 1.5px 1.5px var(--hink), -1.5px 1.5px var(--hink), 1.5px -1.5px var(--hink), -1.5px -1.5px var(--hink), 0 4px var(--hink)",
            ..full
        },
        // Viền răng cưa như màn hình máy cũ: bốn bóng cứng lệch bốn phía chừa lại góc, hai bóng nữa là bóng đổ.
        "frame" => Skin {
            pad: if wide { "6px" } else { "14px 14px 17px" },
            sheet: if wide {
                "margin: 3px; padding: 3px 9px 3px 7px; background: #fffbef; box-shadow: 0 -3px var(--hink), 0 3px var(--hink), -3px 0 var(--hink), 3px 0 var(--hink)"
            } else {
                "margin: 0 4px 4px 0; padding: 10px 6px 9px; background: #fffbef; box-shadow: 0 -4px var(--hink), 0 4px var(--hink), -4px 0 var(--hink), 4px 0 var(--hink), 4px 8px var(--edge), 8px 4px var(--edge)"
            },
            ..full
        },
        "soft" => Skin { face: "background: var(--tint); border-color: var(--face)", ..paper },
        "stripes" => Skin { face: "background: repeating-linear-gradient(135deg, rgba(255, 255, 255, .28) 0 11px, transparent 11px 24px), var(--face); border-color: var(--edge)", ..full },
        "check" => Skin {
            face: "background: repeating-linear-gradient(rgba(255, 255, 255, .3) 0 13px, transparent 13px 26px), repeating-linear-gradient(90deg, rgba(255, 255, 255, .3) 0 13px, transparent 13px 26px), var(--face); border-color: var(--edge)",
            ..full
        },
        "fade" => Skin { face: "background: linear-gradient(165deg, color-mix(in srgb, var(--face) 28%, #ffffff), var(--face) 78%); border-color: var(--edge)", ..full },
        "stitch" => Skin {
            pad: if wide { "4px" } else { "6px" },
            sheet: if wide {
                "padding: 1px 6px 1px 4px; border: 2px dashed rgba(255, 255, 255, .85); border-radius: 8px"
            } else {
                "padding: 9px 5px 7px; border: 2px dashed rgba(255, 255, 255, .85); border-radius: 11px"
            },
            ..full
        },
        "lined" => Skin {
            face: "background: linear-gradient(90deg, transparent 21px, rgba(255, 107, 107, .5) 21px 23px, transparent 23px), repeating-linear-gradient(transparent 0 20px, color-mix(in srgb, var(--face) 42%, transparent) 20px 22px), var(--paper); border-color: var(--line)",
            pad: if wide { "7px 12px 7px 30px" } else { "15px 12px 13px 30px" },
            ..paper
        },
        "calendar" if wide => Skin { face: "background: linear-gradient(90deg, var(--face) 0 9px, var(--edge) 9px 11px, var(--paper) 11px); border-color: var(--line)", pad: "7px 12px 7px 20px", ..paper },
        "calendar" => Skin { face: TORN, pad: "29px 12px 12px", ..paper },
        "ticket" if wide => Skin { face: STUB_WIDE, pad: "7px 10px", sheet: "padding: 0 8px; border: dashed rgba(255, 255, 255, .8); border-width: 0 2px", ..full },
        "ticket" => Skin { face: STUB, pad: "13px 14px 11px", sheet: "padding: 2px 8px; border: dashed rgba(255, 255, 255, .8); border-width: 0 2px", ..full },
        "candy" => Skin {
            face: "background: linear-gradient(rgba(255, 255, 255, .66), rgba(255, 255, 255, .16) 44%, transparent 45%), radial-gradient(90% 46% at 50% 104%, rgba(255, 255, 255, .5), transparent), var(--face); border-color: var(--edge)",
            radius: if wide { 22 } else { 28 },
            ..full
        },
        "waves" if wide => Skin {
            face: "background: radial-gradient(circle at 9px 13px, rgba(255, 255, 255, .5) 0 9px, transparent 9.5px) 0 100% / 18px 9px repeat-x, var(--face); border-color: var(--edge)",
            ..full
        },
        "waves" => Skin {
            face: "background: radial-gradient(circle at 15px 21px, var(--edge) 0 14px, transparent 14.5px) 15px 100% / 30px 13px repeat-x, radial-gradient(circle at 15px 21px, rgba(255, 255, 255, .6) 0 14px, transparent 14.5px) 0 100% / 30px 21px repeat-x, var(--face); border-color: var(--edge)",
            pad: "13px 12px 28px",
            ..full
        },
        "chalk" => Skin {
            face: "background: radial-gradient(70% 55% at 28% 24%, rgba(255, 255, 255, .13), transparent), radial-gradient(60% 40% at 78% 82%, rgba(255, 255, 255, .09), transparent), #2c5a4b; border-color: #a86f3a; box-shadow: inset 0 0 0 3px #c98e55",
            number: "color: color-mix(in srgb, var(--face) 55%, #ffffff); text-shadow: 0 0 2px rgba(255, 255, 255, .45)",
            ..dark
        },
        "night" => Skin { face: STARS, number: "color: color-mix(in srgb, var(--face) 38%, #ffffff)", ..dark },
        "neon" => Skin {
            face: "background: #15131f; border-color: var(--face); box-shadow: inset 0 0 20px color-mix(in srgb, var(--face) 46%, transparent)",
            number: "color: #ffffff; text-shadow: 0 0 4px var(--face), 0 0 13px var(--face), 0 0 26px var(--face)",
            ..dark
        },
        "gold" => Skin {
            face: "background: linear-gradient(115deg, transparent 36%, rgba(255, 255, 255, .7) 45% 51%, transparent 60%), linear-gradient(160deg, #ffeaa3, #f5c440 55%, #e0a52a); border-color: #a86f0c",
            ink: "#4a3100",
            quiet: "#4a3100",
            number: "color: #4a3100; text-shadow: 0 1px 0 rgba(255, 255, 255, .7)",
            ..full
        },
        "snow" => Skin { face: if wide { SNOW_WIDE } else { SNOW }, pad: if wide { "7px 12px 7px 10px" } else { "13px 12px 26px" }, number: "color: color-mix(in srgb, var(--face) 26%, #ffffff)", ..dark },
        "wood" => Skin {
            face: "background: repeating-linear-gradient(transparent 0 31px, rgba(92, 50, 16, .5) 31px 33px), repeating-linear-gradient(178deg, rgba(120, 70, 26, .2) 0 2px, transparent 2px 8px), linear-gradient(100deg, #e6b377, #d39a5b); border-color: #8a5526",
            ink: "#3a1d08",
            quiet: "#3a1d08",
            number: "color: #3a1d08; text-shadow: 0 1px 0 rgba(255, 255, 255, .5)",
            ..full
        },
        "sakura" => Skin { face: if wide { PETALS_WIDE } else { PETALS }, ink: "#5c0a34", quiet: "#5c0a34", number: "color: color-mix(in srgb, var(--hink) 60%, #5c0a34)", badge: "var(--face)", glyph: "#ffffff", ..full },
        "circuit" => Skin {
            face: TRACES,
            number: "color: color-mix(in srgb, var(--face) 40%, #ffffff); text-shadow: 0 0 6px #0c3a2d, 0 0 3px #0c3a2d",
            ..dark
        },
        "aurora" => Skin { face: AURORA, number: "color: color-mix(in srgb, var(--face) 24%, #ffffff); text-shadow: 0 0 12px rgba(12, 21, 54, .8)", ..dark },
        // Màu kính rực quá thì khó đọc, nên chữ đứng trên một ô kính trắng ở giữa.
        "glass" => Skin {
            face: PANES,
            pad: if wide { "5px" } else { "10px" },
            sheet: if wide {
                "padding: 0 8px 0 6px; border: 2px solid #2a2140; border-radius: 8px; background: rgba(255, 255, 255, .93)"
            } else {
                "padding: 7px 6px 6px; border: 3px solid #2a2140; border-radius: 10px; background: rgba(255, 255, 255, .9)"
            },
            badge: "var(--face)",
            glyph: "#ffffff",
            ..full
        },
        "holo" => Skin {
            face: "background: linear-gradient(112deg, transparent 30%, rgba(255, 255, 255, .75) 40% 44%, transparent 54%), linear-gradient(135deg, #ffc4e6, #d6c8ff 26%, #b9e6ff 48%, #c3f7dd 68%, #fff3b8 86%, #ffd0c2); border-color: #a48be0",
            ink: "#2d2057",
            quiet: "#2d2057",
            number: "color: #2d2057; text-shadow: 0 1px 0 #ffffff",
            badge: "var(--face)",
            glyph: "#ffffff",
            ..full
        },
        "airmail" => Skin {
            face: "background: repeating-linear-gradient(135deg, #e5484d 0 12px, #fffdf6 12px 22px, #2f6fd0 22px 34px, #fffdf6 34px 44px); border-color: #b9bfd6",
            pad: if wide { "5px" } else { "8px" },
            sheet: if wide {
                "padding: 2px 8px 2px 6px; border-radius: 7px; background: #fffdf6"
            } else {
                "padding: 9px 5px 7px; border-radius: 8px; background: #fffdf6"
            },
            badge: "var(--face)",
            glyph: "#ffffff",
            ..full
        },
        "melon" => Skin {
            face: if wide {
                "background: linear-gradient(90deg, #2f8f4e 0 7px, #d9f5c8 7px 11px, transparent 11px), radial-gradient(2px 4px at 46% 28%, #3a0d12 92%, transparent), radial-gradient(2px 4px at 58% 74%, #3a0d12 92%, transparent), #ff7f7f; border-color: #1f6b38"
            } else {
                "background: radial-gradient(3px 5px at 9% 24%, #3a0d12 94%, transparent), radial-gradient(3px 5px at 14% 60%, #3a0d12 94%, transparent), radial-gradient(3px 5px at 91% 22%, #3a0d12 94%, transparent), radial-gradient(3px 5px at 86% 62%, #3a0d12 94%, transparent), linear-gradient(transparent calc(100% - 17px), #d9f5c8 calc(100% - 17px) calc(100% - 11px), #2f8f4e calc(100% - 11px)), linear-gradient(#ff8f8f, #ff7272); border-color: #1f6b38"
            },
            pad: if wide { "7px 12px 7px 20px" } else { "13px 12px 25px" },
            ink: "#45060f",
            quiet: "#45060f",
            number: "color: #45060f",
            ..full
        },
        "comic" => Skin {
            face: if wide {
                "background: radial-gradient(circle, var(--edge) 0 2.4px, transparent 3px) 0 0 / 10px 10px, var(--face); border-color: #17131f"
            } else {
                "background: linear-gradient(155deg, transparent 30%, var(--face) 62%), radial-gradient(circle, var(--edge) 0 3px, transparent 3.6px) 0 0 / 11px 11px, var(--face); border-color: #17131f; box-shadow: inset 0 0 0 2px #17131f"
            },
            sheet: if wide { "padding: 0 7px 0 5px; border-radius: 8px; background: color-mix(in srgb, var(--face) 86%, transparent)" } else { "" },
            number: "color: #ffffff; text-shadow: 2px 0 #17131f, -2px 0 #17131f, 0 2px #17131f, 0 -2px #17131f, 1.5px 1.5px #17131f, -1.5px 1.5px #17131f, 1.5px -1.5px #17131f, -1.5px -1.5px #17131f, 3px 4px #17131f",
            ..full
        },
        "cloud" => Skin {
            face: if wide { SKY_WIDE } else { SKY },
            pad: if wide { "7px 12px 7px 10px" } else { "13px 12px 27px" },
            ink: "#06364f",
            quiet: "#06364f",
            number: "color: color-mix(in srgb, var(--hink) 50%, #06364f)",
            badge: "var(--face)",
            glyph: "#ffffff",
            ..full
        },
        // "plain", và kiểu mà bản app này chưa biết.
        _ => paper,
    }
}

impl Skin {
    fn shell(self, wide: bool) -> String {
        let Skin { face, pad, radius, .. } = self;
        let rim = if wide { 3 } else { 5 };
        format!("box-sizing: border-box; width: 100%; padding: {pad}; border-width: 2px 2px {rim}px; border-style: solid; border-radius: {radius}px; {face}")
    }
}

/// Mảnh giấy màu của đúng ngày: chỗ đứng tính bằng phần trăm, độ nghiêng, màu, và có phải hình tròn không.
const BITS: [(f64, f64, i32, &str, bool); 12] = [
    (5.0, 14.0, 24, "#ffd21f", false),
    (13.0, 40.0, -18, "#4cc3ff", true),
    (6.0, 68.0, 40, "#ff8fc0", false),
    (17.0, 84.0, 12, "#5fdd9d", false),
    (23.0, 10.0, -36, "#ff8a65", false),
    (36.0, 5.0, 0, "#c794ff", true),
    (66.0, 6.0, 30, "#5fdd9d", false),
    (79.0, 13.0, -20, "#ffd21f", true),
    (92.0, 20.0, 48, "#c794ff", false),
    (87.0, 46.0, -30, "#ff8a65", false),
    (94.0, 70.0, 16, "#4cc3ff", false),
    (82.0, 86.0, 0, "#ff8fc0", true),
];

#[component]
pub fn CountPaper(
    /// Trống thì không có dòng tên, cho chỗ đã có tên ở ngay trên.
    #[prop(into, optional)]
    title: Signal<String>,
    #[prop(into)] face: Signal<CountFace>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] alarm: Signal<bool>,
    #[prop(into, optional)] where_: Signal<String>,
    /// Một dòng dài của kiểu xem danh sách.
    #[prop(into, optional)]
    wide: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Tên là một nút, cho người dùng bàn phím. Bấm vào nó thì sự kiện đi tiếp ra thẻ bọc ngoài.
    #[prop(optional)]
    keyed: bool,
) -> impl IntoView {
    let skin = move || skin(face.with(|f| f.look), wide.get());
    let shell = calc(move || skin().shell(wide.get()));
    let sheet = calc(move || skin().sheet);
    let card = calc(move || !wide.get());
    let ink = calc(move || skin().ink);
    let quiet = calc(move || skin().quiet);
    let number = calc(move || skin().number);
    let parts = Memo::new(move |_| {
        face.with(|f| {
            if f.bare() {
                return vec![Part { n: t!("Hôm nay").into(), unit: String::new() }];
            }
            f.parts.iter().map(|(n, unit)| Part { n: fmt::number(*n), unit: unit.clone() }).collect()
        })
    });
    let size = calc(move || match (wide.get(), parts.with(Vec::len), face.with(CountFace::bare)) {
        (true, ..) => 24,
        (_, _, true) => 40,
        (_, 1, _) => 58,
        _ => 46,
    });
    let unit_size = calc(move || if wide.get() { 14 } else { 20 });
    let gap = calc(move || if wide.get() { "flex-end; gap: 0 7px" } else { "center; gap: 0 11px" });
    let party = calc(move || face.with(|f| f.today));
    let party_card = calc(move || party.get() && card.get());
    // "Hôm nay" đã là chữ to rồi thì dòng dưới không nhắc lại.
    let line = calc(move || face.with(|f| if f.bare() { String::new() } else { f.line.clone() }));
    // Ngày kỷ niệm thì con số vẫn là đã bao lâu, nên phải có thêm chữ này mới biết là hôm nay.
    let jubilee = calc(move || face.with(|f| f.today && !f.bare()));
    let has_icon = calc(move || face.with(|f| !f.icon.is_empty()));
    let has_head = calc(move || has_icon.get() || title.with(|t| !t.is_empty()));
    let has_foot = calc(move || alarm.get() || !line.get().is_empty() || jubilee.get());
    let badge = calc(move || {
        let size = if wide.get() { 28 } else { 32 };
        let back = skin().badge;
        format!("flex: none; width: {size}px; height: {size}px; border-radius: 50%; background: {back}; display: flex; align-items: center; justify-content: center")
    });
    let glyph = calc(move || if wide.get() { 17.0 } else { 20.0 });
    let glyph_fill = calc(move || skin().glyph);
    let icon = calc(move || face.with(|f| f.icon.clone()));
    let name = move || {
        let named = calc(move || title.with(|t| !t.is_empty()));
        let button = "min-width: 0; padding: 0; border: 0; background: transparent; color: inherit; font: inherit; text-align: inherit; text-wrap: pretty; overflow-wrap: anywhere; cursor: pointer";
        view! {
            <Show when=yes!(named)>
                {if keyed {
                    view! {
                        <button type="button" data-cover style=button>
                            <span>{txt!(title)}</span>
                        </button>
                    }
                    .into_any()
                } else {
                    view! { <span style="min-width: 0; text-wrap: pretty; overflow-wrap: anywhere">{txt!(title)}</span> }.into_any()
                }}
            </Show>
        }
    };
    let sign = move || {
        view! {
            <Show when=yes!(has_icon)>
                <span aria-hidden="true" style=at!(badge)>
                    <Icon icon=icon size=glyph fill=glyph_fill stroke="var(--hink)" w=2.2 />
                </span>
            </Show>
        }
    };
    let digits = move || {
        view! {
            <span style=css!("display: flex; flex-wrap: wrap; align-items: baseline; justify-content: {}; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; white-space: nowrap; {}", gap, number)>
                <Each list=parts key=|i, _| i let:p>
                    <span>
                        <span style=css!("font-size: {}px; line-height: 1.06; letter-spacing: -.01em", size)>
                            <span>{txt!(p.n)}</span>
                        </span>
                        <Show when=yes!(p.unit)>
                            <span style=css!("margin-left: 5px; font-size: {}px; line-height: 1", unit_size)>
                                <span>{txt!(p.unit)}</span>
                            </span>
                        </Show>
                    </span>
                </Each>
            </span>
        }
    };
    let foot = move || {
        view! {
            <Show when=yes!(jubilee)>
                <span style="flex: none; padding: 3px 8px 2px; border-radius: 9px; background: var(--hink); color: #ffffff; font: 800 12px/1.25 Nunito, sans-serif">{t!("Hôm nay")}</span>
            </Show>
            <Show when=yes!(line)>
                <span style="min-width: 0">
                    <span>{txt!(line)}</span>
                </span>
            </Show>
            <Show when=yes!(alarm)>
                <span role="img" aria-label=t!("Có nhắc") title=t!("Có nhắc") style="flex: none">
                    <Icon icon="bell" size=14.0 fill="none" stroke=quiet w=2.8 />
                </span>
            </Show>
        }
    };
    let has_where = calc(move || where_.with(|w| !w.is_empty()));
    let place = move || {
        view! {
            <Show when=yes!(has_where)>
                <span style=css!("color: {}; font: 800 13px/1.2 Nunito, sans-serif; white-space: nowrap", quiet)>
                    <span>{txt!(where_)}</span>
                </span>
            </Show>
        }
    };
    // Điện thoại hẹp nên dòng ngày đứng dưới tên; máy tính thì cả thẻ là một dòng.
    let (stacked, single) = (calc(move || wide.get() && phone.get()), calc(move || wide.get() && !phone.get()));
    view! {
        <div>
            <div data-hue=at!(hue) style=css!("position: relative; {}; color: {}", shell, ink)>
                <Show when=yes!(party_card)>
                    <span aria-hidden="true" style="position: absolute; inset: 0; overflow: hidden; border-radius: 13px; pointer-events: none">
                        {BITS.map(|(x, y, turn, color, round)| {
                            let (w, radius) = if round { (9, "50%") } else { (6, "2px") };
                            view! { <span style=format!("position: absolute; left: {x}%; top: {y}%; width: {w}px; height: {}px; border-radius: {radius}; background: {color}; box-shadow: 0 0 0 1.5px var(--paper); transform: rotate({turn}deg)", if round { 9 } else { 12 }) /> }
                        }).collect_view()}
                    </span>
                </Show>
                <div style=css!("position: relative; {}", sheet)>
                    <Show when=yes!(card)>
                        <div style="display: flex; flex-direction: column; align-items: center; text-align: center">
                            <Show when=yes!(has_head)>
                                <div style="max-width: 100%; margin-bottom: 3px; display: flex; align-items: center; justify-content: center; gap: 8px; font: 800 17px/1.25 Nunito, sans-serif">
                                    {sign()} {name()}
                                </div>
                            </Show>
                            {digits()}
                            <Show when=yes!(has_foot)>
                                <div style=css!("max-width: 100%; margin-top: 3px; min-height: 18px; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 3px 6px; color: {}; font: 700 14px/1.3 Nunito, sans-serif", quiet)>
                                    {foot()}
                                </div>
                            </Show>
                            <Show when=yes!(has_where)>
                                <div style="margin-top: 5px">{place()}</div>
                            </Show>
                        </div>
                    </Show>
                    <Show when=yes!(wide)>
                        <div style="min-height: 30px; display: flex; align-items: center; gap: 10px">
                            {sign()}
                            <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; font: 800 16px/1.3 Nunito, sans-serif">
                                {name()}
                                <Show when=yes!(stacked)>
                                    <span style=css!("display: flex; flex-wrap: wrap; align-items: center; gap: 2px 6px; color: {}; font: 700 13px/1.3 Nunito, sans-serif", quiet)>
                                        {foot()} {place()}
                                    </span>
                                </Show>
                            </div>
                            <Show when=yes!(single)>
                                <span style=css!("flex: none; display: flex; align-items: center; gap: 6px; color: {}; font: 700 14px/1.3 Nunito, sans-serif", quiet)>
                                    {foot()}
                                </span>
                                {place()}
                            </Show>
                            <span style="flex: none; min-width: 74px">{digits()}</span>
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::CountLook;

    #[test]
    fn every_look_has_a_face_of_its_own() {
        for wide in [false, true] {
            let all: std::collections::BTreeSet<String> = CountLook::ALL.iter().map(|l| skin(l.as_str(), wide)).map(|s| s.shell(wide) + s.sheet + s.number).collect();
            assert_eq!(all.len(), CountLook::ALL.len(), "có hai kiểu thẻ trông y như nhau");
        }
    }
}
