//! Thư viện hình của Board: có những hình nào, và mỗi hình trông ra sao ở một cỡ cho trước.
//!
//! Màn Board, hình thu nhỏ, chỗ mũi tên bám và widget đều lấy đường nét ở đây, nên một hình ở đâu cũng giống nhau. Thêm
//! hình thì thêm một dòng vào [`LIBRARY`] và một nhánh vào [`outline`]; hình là icon thì chỉ cần dòng trong [`LIBRARY`].

use crate::vi;
use std::fmt::Write;

/// Hình là một icon có chữ bên dưới thì `look` là phần này rồi tới tên icon trong bộ của app.
const ICON: &str = "icon:";
/// Chỗ dưới một icon để dành cho chữ.
const LABEL: f64 = 26.0;
/// Hình dùng khi `look` trống, hoặc là hình của một bản app mới hơn.
pub const PLAIN: &str = "round";

/// Một nhóm trong thư viện: tên nhóm, rồi từng hình với `look` và tên của nó.
pub type Shelf = (&'static str, &'static [(&'static str, &'static str)]);

pub static LIBRARY: [Shelf; 4] = [
    (
        vi!("Cơ bản"),
        &[
            ("round", vi!("Ô bo góc")),
            ("rect", vi!("Chữ nhật")),
            ("oval", vi!("Tròn")),
            ("diamond", vi!("Hình thoi, để hỏi")),
            ("triangle", vi!("Tam giác")),
            ("down", vi!("Tam giác ngược")),
            ("pentagon", vi!("Ngũ giác")),
            ("hexagon", vi!("Lục giác")),
            ("octagon", vi!("Bát giác")),
            ("star", vi!("Ngôi sao")),
            ("heart", vi!("Trái tim")),
            ("plus", vi!("Dấu cộng")),
            ("cloud", vi!("Đám mây")),
            ("bubble", vi!("Bong bóng thoại")),
            ("to-right", vi!("Mũi tên sang phải")),
            ("to-left", vi!("Mũi tên sang trái")),
            ("both-ways", vi!("Mũi tên hai chiều")),
        ],
    ),
    (
        vi!("Sơ đồ luồng"),
        &[
            ("pill", vi!("Bắt đầu, kết thúc")),
            ("lean-right", vi!("Dữ liệu vào, ra")),
            ("lean-left", vi!("Hình bình hành")),
            ("doc", vi!("Tài liệu")),
            ("docs", vi!("Nhiều tài liệu")),
            ("folder", vi!("Thư mục")),
            ("cylinder", vi!("Kho dữ liệu")),
            ("tube", vi!("Hàng đợi")),
            ("process", vi!("Quy trình có sẵn")),
            ("store", vi!("Bộ nhớ trong")),
            ("input", vi!("Nhập bằng tay")),
            ("trapezoid", vi!("Làm bằng tay")),
            ("card", vi!("Thẻ cắt góc")),
            ("delay", vi!("Chờ")),
            ("display", vi!("Hiện ra màn hình")),
            ("page", vi!("Sang trang khác")),
            ("sum", vi!("Gộp lại")),
            ("or", vi!("Hoặc")),
        ],
    ),
    (
        vi!("Kỹ thuật"),
        &[
            ("icon:server", vi!("Máy chủ")),
            ("icon:database", vi!("Cơ sở dữ liệu")),
            ("icon:cloud", vi!("Dịch vụ cloud")),
            ("icon:monitor", vi!("Máy tính bàn")),
            ("icon:laptop", "Laptop"),
            ("icon:smartphone", vi!("Điện thoại")),
            ("icon:tablet", vi!("Máy tính bảng")),
            ("icon:app-window", vi!("Ứng dụng")),
            ("icon:globe", vi!("Trang web")),
            ("icon:code-xml", vi!("Mã nguồn")),
            ("icon:square-terminal", vi!("Dòng lệnh")),
            ("icon:git-branch", vi!("Nhánh code")),
            ("icon:cpu", vi!("Bộ xử lý")),
            ("icon:hard-drive", vi!("Ổ đĩa")),
            ("icon:layers", vi!("Các lớp")),
            ("icon:package", vi!("Gói")),
            ("icon:workflow", vi!("Luồng tự chạy")),
            ("icon:plug", vi!("Kết nối")),
            ("icon:wifi", vi!("Mạng")),
            ("icon:bot", vi!("Trợ lý AI")),
            ("icon:lock", vi!("Khóa")),
            ("icon:key-round", vi!("Chìa khóa")),
            ("icon:shield-check", vi!("Bảo mật")),
            ("icon:settings", vi!("Cài đặt")),
            ("icon:refresh-cw", vi!("Đồng bộ")),
            ("icon:credit-card", vi!("Thanh toán")),
        ],
    ),
    (
        vi!("Công việc"),
        &[
            ("icon:square-check", vi!("Xong việc")),
            ("icon:list-checks", vi!("Danh sách việc")),
            ("icon:square-kanban", vi!("Bảng Kanban")),
            ("icon:clipboard-check", vi!("Kiểm tra")),
            ("icon:calendar-days", vi!("Lịch")),
            ("icon:clock", vi!("Đồng hồ")),
            ("icon:hourglass", vi!("Đang đợi")),
            ("icon:flag", vi!("Cột mốc")),
            ("icon:target", vi!("Mục tiêu")),
            ("icon:rocket", vi!("Ra mắt")),
            ("icon:trophy", vi!("Thành tích")),
            ("icon:lightbulb", vi!("Ý tưởng")),
            ("icon:zap", vi!("Việc gấp")),
            ("icon:ban", vi!("Bị chặn")),
            ("icon:puzzle", vi!("Mảnh ghép")),
            ("icon:search", vi!("Tìm hiểu")),
            ("icon:user-round", vi!("Một người")),
            ("icon:users-round", vi!("Cả nhóm")),
            ("icon:message-circle", vi!("Trao đổi")),
            ("icon:mail", vi!("Thư")),
            ("icon:phone", vi!("Gọi điện")),
            ("icon:megaphone", vi!("Thông báo")),
            ("icon:presentation", vi!("Thuyết trình")),
            ("icon:chart-column", vi!("Biểu đồ")),
            ("icon:trending-up", vi!("Tăng trưởng")),
            ("icon:briefcase", vi!("Công việc")),
            ("icon:handshake", vi!("Hợp tác")),
            ("icon:file-text", vi!("Văn bản")),
            ("icon:map-pin", vi!("Địa điểm")),
            ("icon:shopping-cart", vi!("Mua sắm")),
            ("icon:banknote", vi!("Tiền")),
            ("icon:gift", vi!("Quà")),
            ("icon:coffee", vi!("Nghỉ giải lao")),
            ("icon:house", vi!("Nhà")),
        ],
    ),
];

fn all() -> impl Iterator<Item = &'static (&'static str, &'static str)> {
    LIBRARY.iter().flat_map(|(_, shapes)| shapes.iter())
}

/// `look` này là hình nào trong thư viện. Không có trong đó thì là ô bo góc.
pub fn known(look: &str) -> &'static str {
    all().map(|(l, _)| *l).find(|l| *l == look).unwrap_or(PLAIN)
}

/// Tên tiếng Việt của hình, còn phải qua `t!`.
pub fn name(look: &str) -> &'static str {
    let look = known(look);
    all().find(|(l, _)| *l == look).map_or("", |(_, name)| *name)
}

/// Tên icon, khi hình là một icon có chữ bên dưới.
pub fn icon(look: &str) -> Option<&str> {
    look.strip_prefix(ICON)
}

/// Cỡ của hình lúc mới đặt lên board.
pub fn size(look: &str) -> (f64, f64) {
    match look {
        "oval" => (150.0, 84.0),
        "diamond" => (150.0, 120.0),
        "triangle" | "down" | "heart" => (130.0, 112.0),
        "star" => (132.0, 126.0),
        "pentagon" => (124.0, 118.0),
        "octagon" | "plus" | "cylinder" => (110.0, 110.0),
        "sum" | "or" => (72.0, 72.0),
        "cloud" => (170.0, 108.0),
        "bubble" => (160.0, 84.0),
        "to-right" | "to-left" | "both-ways" => (160.0, 84.0),
        "hexagon" | "lean-right" | "lean-left" | "trapezoid" | "tube" | "delay" | "display" => (160.0, 72.0),
        "doc" | "input" | "card" | "store" => (150.0, 88.0),
        "docs" | "folder" => (150.0, 100.0),
        "page" => (120.0, 104.0),
        _ if icon(look).is_some() => (108.0, 104.0),
        _ => (150.0, 64.0),
    }
}

/// Icon của hình nằm trong ô vuông nào: `x`, `y`, cạnh. Chỗ dưới nó là của chữ.
pub fn glyph(w: f64, h: f64) -> (f64, f64, f64) {
    let side = (h - LABEL).min(w).max(12.0);
    ((w - side) / 2.0, ((h - LABEL - side) / 2.0).max(0.0), side)
}

/// Hình rộng `w` phải cao bao nhiêu để chứa chữ, ít nhất là `h`. Dùng khi app tự dựng hình mà chưa đo được chữ: `tall` ước
/// lượng bề cao của chữ khi mỗi dòng rộng chừng đó. Lúc người dùng gõ thì màn Board đo chữ thật.
pub fn tall_for(look: &str, w: f64, h: f64, tall: impl Fn(f64) -> f64) -> f64 {
    let fits = |h: f64| {
        let [top, right, bottom, left] = inset(look, w, h);
        tall((w - left - right - 4.0).max(10.0)) + 12.0 <= h - top - bottom
    };
    // Hình cao lên thì chỗ cho chữ đổi theo cách riêng của từng loại, nên cứ cao dần tới khi vừa.
    (0..500).map(|n| h + f64::from(n) * 8.0).find(|h| fits(*h)).unwrap_or(h)
}

/// Chữ phải đứng cách mép trên, phải, dưới và trái của khung chừng này, để nằm lọt trong hình.
pub fn inset(look: &str, w: f64, h: f64) -> [f64; 4] {
    let even = |x: f64| [0.0, x, 0.0, x];
    // Hình hẹp dần về hai đầu: chữ càng lấn sang hai bên thì trên dưới càng ít chỗ. Bốn góc của khối chữ ít khi kín chữ, nên
    // cho chúng chớm qua viền một chút, kẻo chữ bị cắt oan.
    let taper = |x: f64, y: f64| [y * 0.8, x, y * 0.8, x];
    match look {
        "oval" | "sum" | "or" => {
            let x = (w * 0.14).max(if look == "oval" { 21.0 } else { 11.0 });
            let far = (1.0 - 2.0 * x / w).max(0.0);
            taper(x, h / 2.0 * (1.0 - (1.0 - far * far).sqrt()))
        }
        "diamond" => {
            let x = (w * 0.2).max(34.0);
            taper(x, h / 2.0 * (1.0 - 2.0 * x / w).max(0.0))
        }
        "pill" => {
            let r = w.min(h) / 2.0;
            let x = (r * 0.3).max(11.0);
            let far = (r - x).max(0.0);
            taper(x, r - (r * r - far * far).sqrt())
        }
        "octagon" => {
            let c = 0.29 * w.min(h);
            let x = (c * 0.4).max(11.0);
            taper(x, (c - x).max(0.0))
        }
        "plus" => [h * 0.32, 11.0, h * 0.32, 11.0],
        "triangle" => [h * 0.5, w * 0.25, 6.0, w * 0.25],
        "down" => [6.0, w * 0.25, h * 0.5, w * 0.25],
        "pentagon" => [h * 0.25, w * 0.17, h * 0.07, w * 0.17],
        "star" => [h * 0.34, w * 0.24, h * 0.2, w * 0.24],
        "heart" => [h * 0.17, w * 0.14, h * 0.34, w * 0.14],
        "cloud" => [h * 0.3, w * 0.2, 4.0, w * 0.17],
        "bubble" => [0.0, 11.0, tail(h), 11.0],
        "to-right" => [h * 0.22, head(w, h) * 0.6, h * 0.22, 11.0],
        "to-left" => [h * 0.22, 11.0, h * 0.22, head(w, h) * 0.6],
        "both-ways" => [h * 0.22, head(w, h) * 0.6, h * 0.22, head(w, h) * 0.6],
        "hexagon" | "lean-right" | "lean-left" | "trapezoid" => even(lean(w, h).max(lean(w, h) * 0.7 + 8.0)),
        "cylinder" => [lid(w, h) * 2.0, 11.0, lid(w, h) * 0.5, 11.0],
        "tube" => [0.0, cap(w, h) * 2.0, 0.0, cap(w, h)],
        "doc" => [0.0, 11.0, h * 0.2, 11.0],
        "docs" => [step(w) * 2.0, step(w) * 2.0 + 8.0, h * 0.2, 11.0],
        "folder" => [flap(h), 11.0, 0.0, 11.0],
        "process" => even(rail(w) + 8.0),
        "store" => [rail(w), 11.0, 0.0, rail(w) + 6.0],
        "input" => [h * 0.22, 11.0, 0.0, 11.0],
        "delay" => [0.0, h.min(w) * 0.3, 0.0, 11.0],
        "display" => [0.0, (h * 0.3).min(w * 0.2), 0.0, w * 0.14],
        "page" => [0.0, 11.0, h * 0.26, 11.0],
        _ if icon(look).is_some() => {
            let (_, y, side) = glyph(w, h);
            [y + side, 2.0, 0.0, 2.0]
        }
        _ => even(11.0),
    }
}

/// Đường nét SVG của một hình, trong khung bắt đầu từ gốc tọa độ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    /// Viền khép kín.
    pub edge: String,
    /// Nét bên trong, không tô. Phần lớn hình không có.
    pub lines: String,
}

/// Đường nét của hình `look` khi nó rộng `w`, cao `h`. Hình trơn (`raw`) thì góc nào bo cho mềm cũng thành góc nhọn; cung
/// vốn là dáng của hình, như hình tròn hay hai đầu viên thuốc, thì vẫn cong.
pub fn outline(look: &str, w: f64, h: f64, raw: bool) -> Outline {
    let (w, h) = (w.max(1.0), h.max(1.0));
    let soft = |r: f64| if raw { 0.0 } else { r };
    let corners = |p: &[(f64, f64)], r: f64| corners(p, soft(r));
    let at = |all: &[(f64, f64)], round: f64| corners(&all.iter().map(|(x, y)| (x * w, y * h)).collect::<Vec<_>>(), round);
    let d = lean(w, h);
    let edge = match look {
        "rect" | "process" | "store" => rounded(w, h, soft(5.0)),
        "oval" | "sum" | "or" => oval(w, h),
        "diamond" => at(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)], 0.0),
        "triangle" => at(&[(0.5, 0.0), (1.0, 1.0), (0.0, 1.0)], 8.0),
        "down" => at(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)], 8.0),
        "pentagon" => at(&[(0.5, 0.0), (1.0, 0.38), (0.81, 1.0), (0.19, 1.0), (0.0, 0.38)], 6.0),
        "hexagon" => corners(&[(d, 0.0), (w - d, 0.0), (w, h / 2.0), (w - d, h), (d, h), (0.0, h / 2.0)], 6.0),
        "octagon" => {
            let c = 0.29 * w.min(h);
            corners(&[(c, 0.0), (w - c, 0.0), (w, c), (w, h - c), (w - c, h), (c, h), (0.0, h - c), (0.0, c)], 5.0)
        }
        "star" => star(w, h, soft(5.0)),
        "heart" => curves(&HEART, w, h),
        "plus" => {
            let (a, b) = (0.32, 0.68);
            at(&[(a, 0.0), (b, 0.0), (b, a), (1.0, a), (1.0, b), (b, b), (b, 1.0), (a, 1.0), (a, b), (0.0, b), (0.0, a), (a, a)], 5.0)
        }
        "cloud" => curves(&CLOUD, w, h),
        "bubble" => bubble(w, h, soft(18.0)),
        "to-right" => arrow(w, h, (false, true), soft(4.0)),
        "to-left" => arrow(w, h, (true, false), soft(4.0)),
        "both-ways" => arrow(w, h, (true, true), soft(4.0)),
        "pill" => rounded(w, h, h / 2.0),
        "lean-right" => corners(&[(d, 0.0), (w, 0.0), (w - d, h), (0.0, h)], 5.0),
        "lean-left" => corners(&[(0.0, 0.0), (w - d, 0.0), (w, h), (d, h)], 5.0),
        "trapezoid" => corners(&[(0.0, 0.0), (w, 0.0), (w - d, h), (d, h)], 5.0),
        "input" => at(&[(0.0, 0.24), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 5.0),
        "page" => at(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.68), (0.5, 1.0), (0.0, 0.68)], 5.0),
        "card" => {
            let c = (0.3 * w.min(h)).min(22.0);
            corners(&[(c, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, c)], 5.0)
        }
        "folder" => {
            let t = flap(h);
            corners(&[(0.0, 0.0), (w * 0.38, 0.0), (w * 0.38 + t, t), (w, t), (w, h), (0.0, h)], 5.0)
        }
        "doc" => Pen::at(0.0, 0.0).to('H', &[w]).to('V', &[h * 0.88]).wave(w, h).close(),
        "docs" => {
            let s = step(w);
            let (x, y) = (w - 2.0 * s, h * 0.88);
            let back = [(0.0, 2.0 * s), (s, 2.0 * s), (s, s), (2.0 * s, s), (2.0 * s, 0.0), (w, 0.0), (w, y - 2.0 * s), (w - s, y - 2.0 * s), (w - s, y - s), (x, y - s), (x, y)];
            back[1..].iter().fold(Pen::at(back[0].0, back[0].1), |pen, (x, y)| pen.to('L', &[*x, *y])).wave(x, h).close()
        }
        "cylinder" => {
            let e = lid(w, h);
            Pen::at(0.0, e).arc(w / 2.0, e, 1, w, e).to('V', &[h - e]).arc(w / 2.0, e, 1, 0.0, h - e).close()
        }
        "tube" => {
            let e = cap(w, h);
            Pen::at(e, 0.0).to('H', &[w - e]).arc(e, h / 2.0, 1, w - e, h).to('H', &[e]).arc(e, h / 2.0, 1, e, 0.0).close()
        }
        "delay" => {
            let r = (h / 2.0).min(w / 2.0);
            Pen::at(0.0, 0.0).to('H', &[w - r]).arc(r, h / 2.0, 1, w - r, h).to('H', &[0.0]).close()
        }
        "display" => {
            let (r, p) = ((h / 2.0).min(w * 0.3), w * 0.14);
            Pen::at(p, 0.0).to('H', &[w - r]).arc(r, h / 2.0, 1, w - r, h).to('H', &[p]).to('L', &[0.0, h / 2.0]).close()
        }
        _ if icon(look).is_some() => rounded(w, h, 12.0),
        _ => rounded(w, h, soft(18.0)),
    };
    let lines = match look {
        "process" => Pen::at(rail(w), 0.0).to('V', &[h]).to('M', &[w - rail(w), 0.0]).to('V', &[h]).0,
        "store" => Pen::at(rail(w), 0.0).to('V', &[h]).to('M', &[0.0, rail(w)]).to('H', &[w]).0,
        "cylinder" => Pen::at(0.0, lid(w, h)).arc(w / 2.0, lid(w, h), 0, w, lid(w, h)).0,
        "tube" => Pen::at(w - cap(w, h), 0.0).arc(cap(w, h), h / 2.0, 0, w - cap(w, h), h).0,
        "docs" => {
            let (s, y) = (step(w), h * 0.88);
            Pen::at(s, 2.0 * s).to('H', &[w - 2.0 * s]).to('V', &[y - s]).to('M', &[2.0 * s, s]).to('H', &[w - s]).to('V', &[y - 2.0 * s]).0
        }
        "or" => Pen::at(w / 2.0, 0.0).to('V', &[h]).to('M', &[0.0, h / 2.0]).to('H', &[w]).0,
        "sum" => {
            let (a, b) = (0.1464, 0.8536);
            Pen::at(a * w, a * h).to('L', &[b * w, b * h]).to('M', &[b * w, a * h]).to('L', &[a * w, b * h]).0
        }
        _ => String::new(),
    };
    Outline { edge, lines }
}

// ---- Vài số đo dùng ở cả đường nét lẫn chỗ đứng của chữ

/// Cạnh nghiêng lệch đi chừng này.
fn lean(w: f64, h: f64) -> f64 {
    (w * 0.2).min(h * 0.4)
}

/// Đầu nhọn của hình mũi tên dài chừng này.
fn head(w: f64, h: f64) -> f64 {
    (h * 0.55).min(w * 0.42)
}

/// Đuôi của bong bóng thoại.
fn tail(h: f64) -> f64 {
    (h * 0.22).min(18.0)
}

/// Nửa bề cao nắp hình trụ đứng, và nửa bề ngang nắp hình trụ nằm.
fn lid(w: f64, h: f64) -> f64 {
    (h * 0.14).min(w * 0.2)
}

fn cap(w: f64, h: f64) -> f64 {
    (w * 0.1).min(h * 0.3)
}

/// Tờ sau lệch tờ trước.
fn step(w: f64) -> f64 {
    (w * 0.05).min(9.0)
}

fn flap(h: f64) -> f64 {
    (h * 0.18).min(16.0)
}

fn rail(w: f64) -> f64 {
    (w * 0.1).min(14.0)
}

// ---- Viết đường SVG

/// Đường đang viết dở, mọi số làm tròn hai chữ số lẻ.
struct Pen(String);

impl Pen {
    fn at(x: f64, y: f64) -> Pen {
        Pen(String::new()).to('M', &[x, y])
    }

    fn to(mut self, op: char, numbers: &[f64]) -> Pen {
        self.0.push(op);
        for (i, v) in numbers.iter().enumerate() {
            let gap = if i > 0 { " " } else { "" };
            let _ = write!(self.0, "{gap}{}", (v * 100.0).round() / 100.0);
        }
        self
    }

    /// Cung nửa vòng; `turn` là 1 khi đi theo chiều kim đồng hồ.
    fn arc(self, rx: f64, ry: f64, turn: u8, x: f64, y: f64) -> Pen {
        self.to('A', &[rx, ry, 0.0, 0.0, f64::from(turn), x, y])
    }

    /// Mép dưới lượn sóng của tờ giấy, từ phải sang trái, trong khung rộng `w` cao `h`.
    fn wave(self, w: f64, h: f64) -> Pen {
        let y = |k: f64| h * k;
        self.to('C', &[w * 0.8, y(0.72), w * 0.64, y(0.76), w * 0.5, y(0.88)]).to('C', &[w * 0.36, y(1.02), w * 0.16, y(1.04), 0.0, y(0.92)])
    }

    fn close(mut self) -> String {
        self.0.push('Z');
        self.0
    }
}

fn rounded(w: f64, h: f64, r: f64) -> String {
    if r <= 0.0 {
        return corners(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)], 0.0);
    }
    let q = r.min(w / 2.0).min(h / 2.0);
    Pen::at(q, 0.0).to('H', &[w - q]).arc(q, q, 1, w, q).to('V', &[h - q]).arc(q, q, 1, w - q, h).to('H', &[q]).arc(q, q, 1, 0.0, h - q).to('V', &[q]).arc(q, q, 1, q, 0.0).close()
}

fn oval(w: f64, h: f64) -> String {
    Pen::at(0.0, h / 2.0).arc(w / 2.0, h / 2.0, 1, w, h / 2.0).arc(w / 2.0, h / 2.0, 1, 0.0, h / 2.0).close()
}

/// Đa giác có góc tròn bán kính chừng `r`. Cạnh ngắn thì góc tròn ít đi.
fn corners(p: &[(f64, f64)], r: f64) -> String {
    let n = p.len();
    // Điểm trên cạnh từ `a` tới `b`, cách `a` chừng `r`.
    let toward = |a: (f64, f64), b: (f64, f64)| {
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        let k = (r / x.hypot(y).max(0.01)).min(0.5);
        [a.0 + x * k, a.1 + y * k]
    };
    let mut pen = Pen(String::new());
    for i in 0..n {
        let (before, here, after) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let op = if i == 0 { 'M' } else { 'L' };
        if r <= 0.0 {
            pen = pen.to(op, &[here.0, here.1]);
            continue;
        }
        let ([ax, ay], [bx, by]) = (toward(here, before), toward(here, after));
        pen = pen.to(op, &[ax, ay]).to('Q', &[here.0, here.1, bx, by]);
    }
    pen.close()
}

/// Điểm đầu, rồi các đường cong Bézier nối nhau, viết theo phần của khung từ 0 tới 1. Mỗi hàng là hai điểm kéo rồi tới
/// điểm đến.
type Curves = ((f64, f64), [[(f64, f64); 3]; 6]);

const HEART: Curves = ((0.5, 1.0), [
    [(0.5, 1.0), (0.0, 0.68), (0.0, 0.3)],
    [(0.0, 0.1), (0.14, 0.0), (0.28, 0.0)],
    [(0.38, 0.0), (0.46, 0.06), (0.5, 0.16)],
    [(0.54, 0.06), (0.62, 0.0), (0.72, 0.0)],
    [(0.86, 0.0), (1.0, 0.1), (1.0, 0.3)],
    [(1.0, 0.68), (0.5, 1.0), (0.5, 1.0)],
]);
const CLOUD: Curves = ((0.25, 1.0), [
    [(0.08, 1.0), (0.0, 0.88), (0.0, 0.73)],
    [(0.0, 0.58), (0.08, 0.48), (0.19, 0.46)],
    [(0.17, 0.2), (0.3, 0.0), (0.5, 0.0)],
    [(0.66, 0.0), (0.77, 0.12), (0.8, 0.3)],
    [(0.92, 0.3), (1.0, 0.45), (1.0, 0.64)],
    [(1.0, 0.86), (0.92, 1.0), (0.78, 1.0)],
]);

fn curves((start, all): &Curves, w: f64, h: f64) -> String {
    let pen = Pen::at(start.0 * w, start.1 * h);
    all.iter().fold(pen, |pen, [a, b, c]| pen.to('C', &[a.0 * w, a.1 * h, b.0 * w, b.1 * h, c.0 * w, c.1 * h])).close()
}

fn star(w: f64, h: f64, r: f64) -> String {
    use std::f64::consts::PI;
    let tip = |i: usize| {
        let (turn, long) = (PI * (i as f64 / 5.0 - 0.5), if i.is_multiple_of(2) { 1.0 } else { 0.52 });
        // Ngôi sao năm cánh không lấp đầy hình tròn quanh nó, nên giãn ra cho vừa khung.
        ((turn.cos() * long / 0.951 + 1.0) / 2.0 * w, (turn.sin() * long + 1.0) / 1.809 * h)
    };
    corners(&(0..10).map(tip).collect::<Vec<_>>(), r)
}

fn arrow(w: f64, h: f64, (left, right): (bool, bool), r: f64) -> String {
    let (d, a, b, mid) = (head(w, h), h * 0.22, h * 0.78, h / 2.0);
    let mut p = vec![];
    if left {
        p.extend([(d, b), (d, h), (0.0, mid), (d, 0.0), (d, a)]);
    } else {
        p.extend([(0.0, b), (0.0, a)]);
    }
    if right {
        p.extend([(w - d, a), (w - d, 0.0), (w, mid), (w - d, h), (w - d, b)]);
    } else {
        p.extend([(w, a), (w, b)]);
    }
    corners(&p, r)
}

fn bubble(w: f64, h: f64, r: f64) -> String {
    let b = h - tail(h);
    let q = r.min(w / 2.0).min(b / 2.0);
    let x = (w * 0.18).max(q);
    let wide = (w - q - x).clamp(0.0, 24.0);
    if q <= 0.0 {
        return corners(&[(0.0, 0.0), (w, 0.0), (w, b), (x + wide, b), (x, h), (x, b), (0.0, b)], 0.0);
    }
    Pen::at(q, 0.0)
        .to('H', &[w - q])
        .arc(q, q, 1, w, q)
        .to('V', &[b - q])
        .arc(q, q, 1, w - q, b)
        .to('H', &[x + wide])
        .to('L', &[x, h])
        .to('L', &[x, b])
        .to('H', &[q])
        .arc(q, q, 1, 0.0, b - q)
        .to('V', &[q])
        .arc(q, q, 1, q, 0.0)
        .close()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_shape_has_its_own_name_and_look() {
        let looks: HashSet<_> = all().map(|(look, _)| look).collect();
        let names: HashSet<_> = LIBRARY.iter().flat_map(|(shelf, shapes)| shapes.iter().map(move |(_, name)| (shelf, name))).collect();
        assert_eq!((looks.len(), names.len()), (all().count(), all().count()));
    }

    #[test]
    fn a_shape_from_a_newer_app_is_a_plain_box() {
        assert_eq!((known("star"), known("hình lạ"), known("")), ("star", PLAIN, PLAIN));
        assert_eq!(name("icon:server"), "Máy chủ");
        assert_eq!((icon("icon:server"), icon("star")), (Some("server"), None));
    }

    #[test]
    fn every_outline_is_closed_and_leaves_room_for_words() {
        for (look, _) in all() {
            for (w, h) in [size(look), (40.0, 200.0), (300.0, 24.0)] {
                for raw in [false, true] {
                    let Outline { edge, lines } = outline(look, w, h, raw);
                    assert!(edge.starts_with('M') && edge.ends_with('Z'), "{look}: {edge}");
                    assert!(!edge.contains("NaN") && !lines.contains("NaN"), "{look}: {edge} {lines}");
                }
                let [top, right, bottom, left] = inset(look, w, h);
                assert!(top + bottom <= h.max(LABEL + 12.0) && (w < 100.0 || left + right < w), "{look} {w}x{h}");
            }
        }
    }

    #[test]
    fn words_get_less_room_where_the_shape_gets_narrow() {
        let room = |look: &str, (w, h): (f64, f64)| {
            let [top, right, bottom, left] = inset(look, w, h);
            (w - left - right, h - top - bottom)
        };
        let big = (300.0, 160.0);
        assert!(room("diamond", big).1 < room("oval", big).1 && room("oval", big).1 < room("round", big).1);
        // Hình thoi có góc nằm trên cạnh nghiêng, nên khối chữ không rộng quá phần còn lại của bề cao.
        let (w, h) = room("diamond", big);
        assert!(w / big.0 + h / big.1 < 1.15);
        // Hình cao lên thì chữ có thêm chỗ, để hình đang gõ biết phải cao tới đâu.
        for (look, _) in all() {
            assert!(room(look, (160.0, 600.0)).1 > room(look, (160.0, 200.0)).1 + 100.0, "{look}");
            assert!(room(look, (160.0, 600.0)).0 > 40.0, "{look}");
        }
    }

    #[test]
    fn the_old_shapes_keep_their_look() {
        assert_eq!(outline("diamond", 100.0, 60.0, false).edge, "M50 0L100 30L50 60L0 30Z");
        assert_eq!(outline("round", 150.0, 64.0, false).edge, "M18 0H132A18 18 0 0 1 150 18V46A18 18 0 0 1 132 64H18A18 18 0 0 1 0 46V18A18 18 0 0 1 18 0Z");
    }

    #[test]
    fn a_raw_shape_has_sharp_corners_and_keeps_its_own_curves() {
        let raw = |look: &str| outline(look, 150.0, 64.0, true).edge;
        assert_eq!((raw("round"), raw("rect")), ("M0 0L150 0L150 64L0 64Z".into(), "M0 0L150 0L150 64L0 64Z".into()));
        for look in ["triangle", "star", "hexagon", "plus", "bubble", "to-right", "folder", "card"] {
            assert!(!raw(look).contains(['A', 'Q', 'C']), "{look}: {}", raw(look));
        }
        for look in ["oval", "pill", "heart", "cylinder"] {
            assert_eq!(raw(look), outline(look, 150.0, 64.0, false).edge);
        }
    }
}
