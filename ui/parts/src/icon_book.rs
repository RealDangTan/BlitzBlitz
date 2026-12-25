//! Kho icon cho Habit, Tag và Task folder, chia nhóm. Muốn thêm icon: thêm hình vào `kit::parts::icons`, rồi thêm một mục
//! `tên Lucide|nhãn|màu|từ khóa` vào nhóm hợp với nó.

use blitz_core::{t, vi};
use blitz_core::fmt::fold;
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub icon: &'static str,
    pub label: &'static str,
    pub hue: &'static str,
    /// Nhãn và từ khóa, viết thường, còn dấu.
    said: String,
    /// Như trên nhưng bỏ dấu, thêm tên icon và tên nhóm.
    bare: String,
}

pub struct Group {
    pub title: &'static str,
    pub icon: &'static str,
    pub hue: &'static str,
    pub items: Vec<Glyph>,
}

#[rustfmt::skip]
const BOOK: [(&str, &str, &str, &str); 13] = [
    (vi!("Sức khỏe"), "heart-pulse", "p", "glass-water|Cốc nước|s|uống nước;pill|Viên thuốc|c|uống thuốc;bed-double|Giường ngủ|g|đi ngủ, ngủ sớm;alarm-clock|Đồng hồ báo thức|y|dậy sớm;toothbrush|Bàn chải đánh răng|m;heart-pulse|Nhịp tim|p|tim mạch;moon|Mặt trăng|g|ngủ sớm, đi ngủ;shower-head|Vòi sen|s|tắm, gội đầu;tube-lotion|Kem dưỡng|p|chăm da, mỹ phẩm;soap-dispenser-droplet|Nước rửa tay|m|xà phòng;weight|Cân nặng|y|cân, giảm cân;brain|Bộ não|g|trí não, thiền;eye|Mắt|s|nghỉ mắt;thermometer|Nhiệt kế|c|sốt, nhiệt độ;stethoscope|Ống nghe|s|khám bệnh, bác sĩ;bandage|Băng cá nhân|y|vết thương;hospital|Bệnh viện|p|khám bệnh;cigarette-off|Bỏ thuốc lá|c|hút thuốc;candy-off|Bớt đồ ngọt|p|đường, kẹo;wine-off|Bỏ rượu bia|g|cồn;phone-off|Bớt điện thoại|s|mạng xã hội"),
    (vi!("Thể thao"), "dumbbell", "c", "dumbbell|Tạ|c|tập gym;person-running|Chạy bộ|s;footprints|Bước chân|m|đi bộ;person-cycling|Đạp xe|y|xe đạp;person-swimming|Bơi|s|bơi lội;biceps-flexed|Bắp tay|p|tập cơ, hít đất, chống đẩy;person-walking|Đi bộ|g;person-arms-spread|Giãn cơ|m|yoga, khởi động, thể dục, duỗi người;sport-shoe|Giày thể thao|c;football|Bóng đá|m|đá banh;basketball|Bóng rổ|c;volleyball|Bóng chuyền|y;tennis-ball|Bóng tennis|m|quần vợt;shuttlecock|Cầu lông|s;boxing-glove|Găng đấm bốc|p|võ;timer|Đồng hồ bấm giờ|g;target|Bia ngắm|c|mục tiêu;trophy|Cúp|y|thắng, giải;medal|Huy chương|g|giải"),
    (vi!("Ăn uống"), "apple", "c", "utensils|Dao nĩa|s|ăn cơm, nhà hàng;apple|Táo|c|trái cây, hoa quả;bowl-chopsticks|Bát đũa|y|ăn cơm, phở, bún;salad|Salad|m|ăn rau;cooking-pot|Nồi|g|nấu ăn;coffee|Cà phê|c|trà;banana|Chuối|y|trái cây;carrot|Cà rốt|c|rau củ;leafy-green|Rau xanh|m|ăn rau;milk|Sữa|s;egg-fried|Trứng|y|ăn sáng;fish|Cá|s;beef|Thịt|c|bò, heo;drumstick|Đùi gà|y;cherry|Anh đào|p|trái cây;grape|Nho|g|trái cây;citrus|Cam|y|chanh, trái cây;avocado|Quả bơ|m|trái cây;cup-soda|Nước ngọt|p|trà sữa;beer|Bia|y;sandwich|Bánh mì|c;hamburger|Hamburger|y|đồ ăn nhanh;pizza|Pizza|c;cookie|Bánh quy|c;cake-slice|Bánh ngọt|p;ice-cream-cone|Kem|s|cà rem;candy|Kẹo|p;popcorn|Bắp rang|y|bỏng ngô"),
    (vi!("Học và đọc"), "book-open", "s", "book-open|Sách|s|đọc sách;pencil|Bút chì|y|viết;notebook-pen|Sổ tay|c|viết nhật ký, ghi chép;graduation-cap|Mũ tốt nghiệp|g|học;languages|Ngoại ngữ|m|tiếng Anh, dịch;headphones|Tai nghe|p|nghe nhạc, podcast;book-bookmark|Sách đánh dấu|m|đọc sách;backpack|Ba lô|c|đi học;newspaper|Báo|s|tin tức;speech|Luyện nói|g|tiếng Anh, nói;lightbulb|Bóng đèn|y|ý tưởng;puzzle|Mảnh ghép|m|giải đố;calculator|Máy tính bỏ túi|s|toán;ruler|Thước kẻ|c;highlighter|Bút dạ quang|y;glasses|Kính|g|đọc;flask-conical|Bình thí nghiệm|m|hóa học, khoa học;atom|Nguyên tử|s|vật lý, khoa học;telescope|Kính thiên văn|c|thiên văn;mic-signal|Podcast|p|nghe;globe|Quả địa cầu|s|địa lý"),
    (vi!("Sáng tạo"), "palette", "g", "brush|Cọ vẽ|s|vẽ;palette|Bảng màu|c|vẽ, tô màu;camera|Máy ảnh|m|chụp ảnh;eighth-notes|Nốt nhạc|g|âm nhạc;guitar|Đàn ghi ta|y|nhạc;piano|Đàn piano|p|nhạc;feather|Bút lông|s|viết văn, thơ;pen-tool|Bút thiết kế|g|đồ họa, design;video|Máy quay|c|quay phim;image|Bức ảnh|m|tranh;scissors|Kéo|p|cắt tóc, thủ công;spool|Cuộn chỉ|c|may vá, thêu;mic-vocal|Micro hát|g|ca hát, karaoke;mic|Micro|s|thu âm;wand-sparkles|Đũa phép|y|phép thuật;sparkles|Lấp lánh|m;origami|Gấp giấy|p|thủ công;sticker|Nhãn dán|y|sticker"),
    (vi!("Công việc"), "briefcase", "s", "briefcase|Cặp đi làm|s|công việc;laptop|Máy tính xách tay|g|làm việc;mail|Thư|y|email;phone|Gọi điện|m|điện thoại;calendar|Lịch|c;clock|Đồng hồ|p|giờ;clipboard-check|Bảng việc|m|danh sách, kiểm tra;presentation|Thuyết trình|g|họp;handshake|Bắt tay|y|khách hàng, hợp tác;megaphone|Loa|c|quảng cáo, thông báo;rocket|Tên lửa|p|dự án, ra mắt;code-xml|Lập trình|s|code;chart-column|Biểu đồ cột|m|báo cáo;folder|Thư mục|y;file-text|Tài liệu|s|văn bản;sticky-note|Giấy ghi chú|y|note;calendar-check|Lịch hẹn|g|cuộc hẹn;hourglass|Đồng hồ cát|c|chờ;monitor|Màn hình|m|máy tính;smartphone|Điện thoại|s;building-complex|Tòa nhà|g|công ty, văn phòng;package|Gói hàng|c|bưu kiện;shield-check|An toàn|s|bảo vệ;flag|Lá cờ|c|cột mốc;settings|Cài đặt|g"),
    (vi!("Nhà cửa"), "house", "m", "house|Ngôi nhà|s|ở nhà;broom|Chổi|c|quét nhà, dọn dẹp;washing-machine|Máy giặt|g|giặt đồ;shirt|Áo|y|quần áo, ủi đồ;trash|Thùng rác|m|đổ rác;plant-pot|Chậu cây|p|tưới cây;sofa|Ghế sofa|c|phòng khách;lamp|Đèn|y;mop|Cây lau nhà|s|lau nhà;faucet|Vòi nước|c|rửa chén, sửa nước;toilet|Bồn cầu|g|nhà vệ sinh;fan|Quạt|m;plug|Phích cắm|y|sạc điện;hammer|Búa|p|sửa chữa;wrench|Cờ lê|s|sửa chữa;paint-roller|Con lăn sơn|m|sơn nhà;key-round|Chìa khóa|y;lock|Ổ khóa|g|bảo mật;bell|Chuông|c|nhắc nhở"),
    (vi!("Tiền và mua sắm"), "piggy-bank", "p", "piggy-bank|Heo đất|p|tiết kiệm, tiền;wallet-minimal|Ví|c|tiền, chi tiêu;banknote|Tiền giấy|m|lương;credit-card|Thẻ ngân hàng|s|tiền;receipt-text|Hóa đơn|g|chi tiêu, trả tiền;hand-coins|Trả tiền|y|cho vay, nợ;trending-up|Tăng lên|m|đầu tư;shopping-cart|Xe đẩy|c|mua sắm, siêu thị;shopping-basket|Giỏ đi chợ|g|đi chợ;shopping-bag|Túi mua sắm|m|mua đồ;store|Cửa hàng|y|tiệm;tag|Thẻ giá|s|nhãn;gift|Hộp quà|p|quà tặng, sinh nhật;gem|Đá quý|s|trang sức"),
    (vi!("Đi lại"), "car", "s", "car|Ô tô|s|xe hơi;motorbike|Xe máy|c;bus|Xe buýt|y;train-front|Tàu hỏa|m|xe lửa;plane|Máy bay|s|du lịch;ship|Tàu thủy|g;map|Bản đồ|y;map-pin|Địa điểm|c|vị trí;compass|La bàn|s|khám phá;luggage|Va li|g|du lịch;tickets-plane|Vé máy bay|m;tent-tree|Cắm trại|m|lều;parasol|Ô bãi biển|c|đi biển;fuel|Đổ xăng|y|cây xăng;hot-air-balloon|Khinh khí cầu|p"),
    (vi!("Thiên nhiên"), "leaf", "m", "leaf|Chiếc lá|m|thiền, thư giãn;sun|Mặt trời|y|nắng, sáng;flower|Bông hoa|p;flame|Ngọn lửa|c;star|Ngôi sao|y;cloud|Đám mây|s;sprout|Mầm cây|m|trồng cây;flower-2|Cây hoa|g|trồng hoa;tree-deciduous|Cái cây|m;tree-palm|Cây dừa|y|biển;rose|Hoa hồng|p;clover|Cỏ bốn lá|m|may mắn;wheat|Bông lúa|y;mountain|Núi|g|leo núi;waves-horizontal|Sóng nước|s|biển;sunrise|Bình minh|c|dậy sớm, buổi sáng;moon-star|Trăng sao|g|buổi tối;cloud-sun|Nắng nhẹ|y|thời tiết;cloud-rain|Mưa|s;umbrella|Ô che mưa|c|dù;rainbow|Cầu vồng|p;snowflake|Bông tuyết|s|lạnh;zap|Tia chớp|y|năng lượng;earth|Trái đất|m|thế giới"),
    (vi!("Người và thú cưng"), "cat", "y", "user-round|Một người|s|bạn;users-round|Nhóm bạn|c|bạn bè, nhóm;baby|Em bé|y|con;persons-holding-hands|Nắm tay nhau|p|gia đình, người yêu;message-circle|Trò chuyện|m|nhắn tin;phone-call|Cuộc gọi|g|gọi điện cho gia đình;hand-heart|Trao yêu thương|c|giúp đỡ, từ thiện;heart-handshake|Thân thiết|p|bạn bè, giúp đỡ;calendar-heart|Ngày kỷ niệm|s|sinh nhật, hẹn hò;cat|Con mèo|y|thú cưng;dog|Con chó|c|dắt chó, thú cưng;paw-print|Dấu chân thú|g|thú cưng;rabbit|Con thỏ|p;bird|Con chim|s;turtle|Con rùa|m;squirrel|Con sóc|c;panda|Gấu trúc|g"),
    (vi!("Giải trí"), "gamepad-2", "g", "gamepad-2|Tay cầm chơi game|g|điện tử;tv|Ti vi|m|xem phim;film|Cuộn phim|s|xem phim;ticket|Vé|p|xem phim, sự kiện;dices|Xúc xắc|c|board game;playing-cards|Bài lá|s|đánh bài;chess-knight|Quân cờ|y|cờ vua;party-popper|Pháo giấy|p|tiệc, ăn mừng;cake|Bánh sinh nhật|c|tiệc;balloon|Bóng bay|s|tiệc;drama|Mặt nạ kịch|g|sân khấu;disc-3|Đĩa nhạc|m|nghe nhạc;boom-box|Đài cát xét|y|nghe nhạc, radio;toy-brick|Khối đồ chơi|c|lego;fishing-rod|Cần câu|s|câu cá;crown|Vương miện|y;ghost|Con ma|m;bot|Rô bốt|s|AI"),
    (vi!("Cảm xúc"), "face-slightly-smiling", "y", "heart|Trái tim|p|yêu;face-slightly-smiling|Mặt cười|y|vui;face-grinning|Cười tươi|c|vui;face-neutral|Bình thường|s;face-slightly-frowning|Mặt buồn|g;face-angry|Tức giận|c;thumbs-up|Thích|m|tốt, khen;heart-crack|Tan vỡ|p|buồn;award|Huy hiệu|y|khen thưởng;life-buoy|Phao cứu sinh|c|cần giúp;ban|Kiêng|s|không, dừng;church|Nhà thờ|m|đi lễ"),
];

fn hue(letter: &str) -> &'static str {
    match letter {
        "y" => "yellow",
        "s" => "sky",
        "c" => "coral",
        "g" => "grape",
        "m" => "mint",
        _ => "pink",
    }
}

pub static BOOKS: LazyLock<Vec<Group>> = LazyLock::new(|| {
    BOOK.iter()
        .map(|&(title, icon, h, list)| Group {
            title: t!(title),
            icon,
            hue: hue(h),
            items: list.split(';').map(|entry| glyph(entry, title)).collect(),
        })
        .collect()
});

fn glyph(entry: &'static str, group: &str) -> Glyph {
    let mut parts = entry.split('|');
    let mut next = || parts.next().unwrap_or_default();
    let (icon, vi, h, more) = (next(), next(), next(), next());
    let label = t!(vi);
    let said = format!(" {label} {vi} {more}").to_lowercase().replace(',', "");
    let bare = format!("{} {} {icon} {} {}", fold(&said), icon.replace('-', " "), fold(group), fold(t!(group)));
    Glyph { icon, label, hue: hue(h), said, bare }
}

/// Icon này có trong kho không. Dữ liệu cũ hoặc của máy khác có thể dùng icon lạ.
pub fn knows(icon: &str) -> bool {
    BOOKS.iter().any(|g| g.items.iter().any(|c| c.icon == icon))
}

/// Tìm theo tên, từ khóa, tên nhóm hoặc tên tiếng Anh. `q` đã được gộp dấu (NFC).
pub fn search(q: &str) -> Vec<&'static Glyph> {
    let q = q.trim().to_lowercase();
    let bare = fold(&q);
    let words: Vec<&str> = bare.split_whitespace().collect();
    let mut seen: Vec<(u8, bool, &'static Glyph)> = BOOKS
        .iter()
        .flat_map(|g| &g.items)
        .filter(|c| words.iter().all(|w| c.bare.contains(&format!(" {w}")) || c.icon.starts_with(w)))
        .map(|c| {
            let same = c.said.contains(&format!(" {q}"));
            let rank = if c.label.to_lowercase() == q {
                0
            } else if same && format!("{} ", c.said).contains(&format!(" {q} ")) {
                1
            } else if format!(" {} ", fold(c.label)).contains(&format!(" {bare} ")) {
                2
            } else if same {
                3
            } else {
                4
            };
            (rank, same, c)
        })
        .collect();
    // Gõ có dấu thì chỉ lấy chữ đúng dấu, trừ khi không có.
    if bare != q && seen.iter().any(|s| s.1) {
        seen.retain(|s| s.1);
    }
    seen.sort_by_key(|s| s.0);
    seen.into_iter().map(|s| s.2).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(q: &str) -> Vec<&'static str> {
        search(q).into_iter().map(|c| c.label).collect()
    }

    #[test]
    fn exact_names_come_first() {
        assert_eq!(labels("sách")[0], "Sách");
        assert_eq!(labels("sach")[0], "Sách");
        assert_eq!(labels("chạy")[0], "Chạy bộ");
    }

    #[test]
    fn accents_narrow_the_search_when_they_match() {
        assert!(labels("bo").contains(&"Đi bộ"));
        assert!(!labels("bò").contains(&"Đi bộ"));
        assert!(labels("bò").contains(&"Thịt"));
    }

    #[test]
    fn english_names_and_group_names_work_too() {
        assert!(labels("moon").contains(&"Mặt trăng"));
        assert!(labels("giai tri").contains(&"Ti vi"));
        assert!(labels("khongco").is_empty());
    }

    #[test]
    fn every_icon_has_a_drawing() {
        for g in BOOKS.iter() {
            assert!(!kit::parts::icons::paths(g.icon).is_empty(), "{}", g.icon);
            for c in &g.items {
                assert!(!kit::parts::icons::paths(c.icon).is_empty(), "{}", c.icon);
            }
        }
    }
}
