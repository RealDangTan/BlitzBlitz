//! Hai máy nói chuyện qua server thật trên Cloudflare, và đo xem mất bao lâu. Mỗi lần chạy để lại một phòng thử trên
//! server đó, nên chạy với một bản riêng rồi xóa bản đó đi. Cách làm nằm trong `server/README.md`.

mod common;

use blitz_core::ledger::Write;
use blitz_core::model::Media;
use blitz_core::wire::SyncState;
use blitz_sync::{Client, Config, News};
use common::{Machine, wait};
use serde_json::json;
use std::time::{Duration, Instant};

/// Đợi điều kiện đúng, trả về số mili giây đã đợi.
#[track_caller]
fn spent(what: &str, ready: impl Fn() -> bool) -> u128 {
    let start = Instant::now();
    wait(what, ready);
    start.elapsed().as_millis()
}

fn report(what: &str, mut ms: Vec<u128>) {
    ms.sort();
    println!("{what}: giữa {} ms, nhanh nhất {} ms, chậm nhất {} ms", ms[ms.len() / 2], ms[0], ms[ms.len() - 1]);
}

fn same(a: &Machine, b: &Machine) -> bool {
    a.settled() && b.settled() && a.data() == b.data()
}

#[test]
#[ignore = "cần server thật trên Cloudflare, xem server/README.md"]
fn two_devices_meet_on_the_real_server() {
    let server = std::env::var("BLITZ_SERVER").expect("BLITZ_SERVER là địa chỉ dạng ten.workers.dev");
    let pc_config = Config::first(&server, "PC thử", "monitor").unwrap();
    let phone_config = Config::join(&pc_config.pair_text(), "Điện thoại thử", "smartphone").unwrap();
    let (pc, phone) = (Machine::new("pc"), Machine::new("phone"));
    for i in 0..300 {
        pc.add(&format!("pc{i}"), &format!("Việc {i} trên PC"));
    }
    phone.add("p1", "Việc trên điện thoại");

    let pc_run = Client::start(pc_config.clone(), pc.clone());
    let phone_run = Client::start(phone_config.clone(), phone.clone());
    println!("Ghép hai máy, 301 việc: {} ms", spent("hai máy giống nhau", || same(&pc, &phone) && pc.data().tasks.len() == 301));

    let edits = (0..20).map(|i| {
        let title = format!("Sửa lần {i}");
        let (from, run, to) = if i % 2 == 0 { (&pc, &pc_run, &phone) } else { (&phone, &phone_run, &pc) };
        from.edit("pc1", |t| t.title = title.clone());
        run.nudge();
        let ms = spent("máy kia thấy", || to.title("pc1").as_deref() == Some(&title));
        wait("yên", || same(&pc, &phone));
        ms
    });
    report("Sửa ở máy này, máy kia thấy", edits.collect());

    let drags = (0..20).map(|i| {
        pc_run.live(json!({ "x": i }));
        let seen = |n: &News| matches!(n, News::Live { value, .. } if value["x"] == i);
        spent("thấy đang kéo", || phone.look().news.iter().any(seen))
    });
    report("Đang kéo ở PC, điện thoại thấy", drags.collect());

    let bytes: Vec<u8> = (0..1_300_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8).collect();
    pc.look().files.insert("anh1".into(), bytes.clone());
    pc.write(vec![Write::put(Media { id: "anh1".into(), created: Some(1), name: "anh.webp".into(), bytes: 1_300_000, ..Media::default() })]);
    pc_run.nudge();
    println!("Ảnh 1,3 MB sang điện thoại: {} ms", spent("ảnh tới nơi", || phone.look().files.get("anh1") == Some(&bytes)));

    // Phòng ngủ sau khoảng 10 giây không ai nói gì, còn dây thì vẫn nối.
    wait("yên", || same(&pc, &phone));
    let cuts = |m: &Machine| m.look().news.iter().filter(|n| matches!(n, News::State(SyncState::Offline))).count();
    let before = (cuts(&pc), cuts(&phone));
    std::thread::sleep(Duration::from_secs(45));
    assert_eq!((cuts(&pc), cuts(&phone)), before, "đứt mạng trong lúc nghỉ");
    pc.edit("pc2", |t| t.title = "Sau khi phòng ngủ".into());
    pc_run.nudge();
    let woke = spent("phòng thức dậy", || phone.title("pc2").as_deref() == Some("Sau khi phòng ngủ"));
    println!("Sửa đầu tiên sau 45 giây nghỉ: {woke} ms");

    // Điện thoại tắt hẳn, hai bên cùng sửa, PC cũng tắt trước khi điện thoại mở lại.
    phone_run.stop();
    pc.edit("pc4", |t| t.note = "Viết khi điện thoại tắt".into());
    phone.edit("p1", |t| t.title = "Viết khi mất mạng".into());
    pc_run.nudge();
    wait("PC gửi xong", || pc.look().outbox.is_empty());
    pc_run.stop();
    let _phone_run = Client::start(phone_config, phone.clone());
    let late = spent("điện thoại nhận bù", || phone.data().tasks["pc4"].note == "Viết khi điện thoại tắt");
    println!("Điện thoại mở lại lúc PC đã tắt, nhận bù: {late} ms");
    wait("điện thoại gửi xong", || phone.look().outbox.is_empty());
    let _pc_run = Client::start(pc_config, pc.clone());
    wait("PC mở lại thì hai máy giống nhau", || same(&pc, &phone) && pc.title("p1").as_deref() == Some("Viết khi mất mạng"));
}
