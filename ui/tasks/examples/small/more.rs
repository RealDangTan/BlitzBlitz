//! Priority matrix, thẻ giọng nói và khung chat với dữ liệu mẫu của bản vẽ.
use kit::demo::Props;
use tasks::prelude::*;

pub fn show(name: &str, p: &Props) -> Option<AnyView> {
    let phone = p.flag("phone");
    Some(match name {
        "PriorityMap" => view! {
            <PriorityMap tasks=dots() groups=groups() by=p.text("by") scope=p.text("scope") over=p.text("over") dragging=p.flag("dragging") slim=p.flag("slim") empty_text=p.text("emptyText") phone=phone />
        }
        .into_any(),
        "VoiceCard" => {
            let data = VoiceData { text: "Ngày mai ba giờ chiều gọi cho khách Company A".into(), ..Default::default() };
            view! { <VoiceCard data=data phone=phone /> }.into_any()
        }
        "ZetChat" => {
            let ask = ChatLine { id: "a".into(), me: true, text: "Dời gửi báo giá sang mai nhé".into(), ..Default::default() };
            let row = ChatRow { title: "Gửi báo giá Company A".into(), was: "Hôm nay, 14:00".into(), now: "Ngày mai, 14:00".into(), bits: vec![] };
            let plan = ChatPlan { rows: vec![row], open: true, ..Default::default() };
            let answer = ChatLine { id: "b".into(), text: "Dời sang ngày mai nhé?".into(), plan: Some(plan), ..Default::default() };
            view! { <ZetChat log=vec![ask, answer] tail=p.num("tail") as i32 phone=phone /> }.into_any()
        }
        "ZetTalk" => view! {
            <ZetTalk compact=p.flag("compact") lift=p.flag("lift") mood=p.word("mood") bubble=p.num("bubble") as i32 on_zet=p.on("onZet") phone=phone>
                <ZetBubble />
            </ZetTalk>
        }
        .into_any(),
        _ => return None,
    })
}

const GROUPS: [(&str, &str, &str); 4] = [("a", "Quan trọng", "coral"), ("b", "Tuần này", "sky"), ("c", "Nhà cửa", "mint"), ("d", "Học", "grape")];

fn groups() -> Vec<MapGroup> {
    GROUPS.map(|(id, title, hue)| MapGroup { id: id.into(), title: title.into(), hue }).into()
}

fn dots() -> Vec<MapDot> {
    let all = [
        ("Gửi báo giá Company A", 0.3, 0.1, 0, "Hôm nay, 14:00"),
        ("Vẽ 3 phương án màn", 0.42, 0.06, 0, "Hôm nay, 15:00"),
        ("Họp quán đầu tiên", 0.46, 0.2, 0, "26/12"),
        ("Viết study case", 0.86, 0.1, 1, "28/12"),
        ("Mua vé về quê", 0.15, 0.16, 1, "Ngày mai"),
        ("Đóng tiền nhà", 0.05, 0.08, 2, "25/12"),
        ("Đặt lịch khám răng", 0.11, 0.34, 0, ""),
        ("Chốt màu nhận diện", 0.36, 0.3, 0, ""),
        ("Cập nhật CV", 0.44, 0.4, 1, ""),
        ("Bài Rust chương 4", 0.47, 0.47, 3, ""),
        ("Sửa vòi nước", 0.31, 0.45, 2, ""),
        ("Trả sách thư viện", 0.16, 0.64, 1, ""),
        ("Nghe 15 phút", 0.22, 0.54, 3, ""),
        ("Dọn file trên máy", 0.08, 0.89, 1, ""),
        ("Mua bóng đèn bàn", 0.086, 0.9, 2, ""),
        ("Đổi mật khẩu wifi", 0.076, 0.905, 2, ""),
        ("Vlog một ngày", 0.62, 0.84, 3, ""),
    ];
    let dot = |(i, (title, x, y, g, date)): (usize, (&str, f64, f64, usize, &str))| {
        let (spot, (id, name, hue)) = (Spot { x, y }, GROUPS[g]);
        let (priority, effort) = mark(spot);
        MapDot { id: format!("m{i}"), title: title.into(), spot: Some(spot), priority, effort, group: id.into(), hue, date: date.into(), place: format!("Inbox, {name}"), ..Default::default() }
    };
    all.into_iter().enumerate().map(dot).collect()
}
