//! Từ đầu tới cuối với server thật chạy bằng `wrangler dev`. Chạy qua `npm run e2e` trong `server/`.

mod common;

use blitz_core::ledger::Write;
use blitz_core::model::{Media, Priority};
use blitz_core::wire::{DeviceInfo, SyncState};
use blitz_core::{Data, Kind};
use blitz_sync::{Client, Config, Handle, News, Used};
use common::{Machine, wait};
use serde_json::json;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

/// Đoạn dây mạng cắt được ở giữa máy và server.
struct Cable {
    port: u16,
    plugged: watch::Sender<bool>,
}

impl Cable {
    fn to(server: &str) -> Cable {
        let server = server.to_owned();
        let (plugged, mut seen) = watch::channel(true);
        let (tell, port) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            runtime.block_on(async {
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                tell.send(listener.local_addr().unwrap().port()).unwrap();
                while seen.wait_for(|on| *on).await.is_ok() {
                    let (mut near, _) = listener.accept().await.unwrap();
                    if !*seen.borrow() {
                        continue;
                    }
                    let (mut seen, server) = (seen.clone(), server.clone());
                    tokio::spawn(async move {
                        let mut far = TcpStream::connect(server).await.unwrap();
                        tokio::select! {
                            _ = copy_bidirectional(&mut near, &mut far) => {}
                            _ = seen.wait_for(|on| !*on) => {}
                        }
                    });
                }
            });
        });
        Cable { port: port.recv().unwrap(), plugged }
    }
}

fn room(m: &Machine) -> Option<(Vec<DeviceInfo>, Used)> {
    let m = m.look();
    m.news.iter().rev().find_map(|n| match n {
        News::Room { devices, used } => Some((devices.clone(), *used)),
        _ => None,
    })
}

fn same(all: &[&Machine]) -> bool {
    let first: Data = all[0].data();
    all.iter().all(|m| m.settled() && m.data() == first)
}

fn photo(id: &str, bytes: u64) -> Media {
    Media { id: id.into(), created: Some(1), name: "anh.webp".into(), bytes, ..Media::default() }
}

#[test]
#[ignore = "cần server: chạy `npm run e2e` trong server/"]
fn three_devices_live_through_a_day() {
    let server = std::env::var("BLITZ_SERVER").expect("BLITZ_SERVER là địa chỉ của wrangler dev");
    let pc_config = Config::first(&server, "PC của tôi", "monitor").unwrap();
    let start = |c: &Config, m: &Machine| -> Handle { Client::start(c.clone(), m.clone()) };

    // Hai máy đã có dữ liệu riêng, cùng nối vào một phòng mới.
    let (pc, phone) = (Machine::new("pc"), Machine::new("phone"));
    for i in 0..300 {
        pc.add(&format!("pc{i}"), &format!("Việc {i} trên PC"));
    }
    phone.add("p1", "Việc trên điện thoại");
    let cable = Cable::to(&server);
    let mut phone_config = Config::join(&pc_config.pair_text(), "Điện thoại", "smartphone").unwrap();
    phone_config.server = format!("127.0.0.1:{}", cable.port);
    let pc_run = start(&pc_config, &pc);
    let phone_run = start(&phone_config, &phone);
    wait("hai máy giống nhau", || same(&[&pc, &phone]) && pc.data().tasks.len() == 301);

    // Cùng sửa một lúc: khác ô thì giữ cả hai, trùng ô thì lần sau thắng.
    pc.edit("pc1", |t| t.title = "PC đổi tên".into());
    phone.edit("pc1", |t| t.priority = Priority::High);
    pc.edit("pc2", |t| t.title = "PC sửa trước".into());
    std::thread::sleep(std::time::Duration::from_millis(5));
    phone.edit("pc2", |t| t.title = "Điện thoại sửa sau".into());
    pc_run.nudge();
    phone_run.nudge();
    wait("gộp xong", || same(&[&pc, &phone]));
    let data = pc.data();
    assert_eq!((data.tasks["pc1"].title.as_str(), data.tasks["pc1"].priority), ("PC đổi tên", Priority::High));
    assert_eq!(data.tasks["pc2"].title, "Điện thoại sửa sau");

    // Điều đang kéo tới nơi mà không để lại gì.
    pc_run.live(json!({"task": "pc1", "x": 12}));
    let dragged = |m: &Machine| m.look().news.iter().any(|n| matches!(n, News::Live { from, value } if *from == pc_config.seat && value["x"] == 12));
    wait("thấy máy kia đang kéo", || dragged(&phone));

    // Điện thoại mất mạng, cả hai vẫn sửa, rồi có mạng lại.
    cable.plugged.send(false).unwrap();
    wait("điện thoại biết mình mất mạng", || phone.state() == Some(SyncState::Offline));
    for i in 0..20 {
        phone.edit("p1", |t| t.title = format!("Sửa trên tàu {i}"));
    }
    phone.write(vec![Write::Gone(Kind::Task, "pc3".into())]);
    phone_run.nudge();
    pc.edit("pc4", |t| t.note = "Viết khi điện thoại vắng mặt".into());
    pc_run.nudge();
    wait("PC gửi xong", || pc.settled());
    assert_eq!(pc.title("p1").as_deref(), Some("Việc trên điện thoại"));
    cable.plugged.send(true).unwrap();
    phone_run.retry();
    wait("nhận bù hai chiều", || same(&[&pc, &phone]) && pc.title("p1").as_deref() == Some("Sửa trên tàu 19"));
    assert!(pc.title("pc3").is_none());
    assert_eq!(phone.data().tasks["pc4"].note, "Viết khi điện thoại vắng mặt");

    // Máy thứ ba vào sau, chưa có gì.
    let tablet = Machine::new("tablet");
    let tablet_config = Config::join(&pc_config.pair_text(), "Tablet", "tablet").unwrap();
    let _tablet_run = start(&tablet_config, &tablet);
    wait("máy thứ ba có đủ", || same(&[&pc, &phone, &tablet]) && !tablet.data().tasks.is_empty());
    wait("danh sách ba máy", || room(&pc).is_some_and(|(d, _)| d.len() == 3));
    let (devices, _) = room(&pc).unwrap();
    let mut names: Vec<_> = devices.iter().map(|d| (d.name.as_str(), d.icon.as_str(), d.me)).collect();
    names.sort();
    assert_eq!(names, [("PC của tôi", "monitor", true), ("Tablet", "tablet", false), ("Điện thoại", "smartphone", false)]);

    // Một ảnh nhiều khúc đi tới mọi máy, rồi bị xóa hẳn.
    let bytes: Vec<u8> = (0..1_300_000u32).flat_map(|i| [(i.wrapping_mul(2_654_435_761) >> 24) as u8]).collect();
    pc.look().files.insert("anh1".into(), bytes.clone());
    pc.write(vec![Write::put(photo("anh1", bytes.len() as u64))]);
    pc_run.nudge();
    let has = |m: &Machine| m.look().files.get("anh1") == Some(&bytes);
    wait("ảnh tới hai máy kia", || has(&phone) && has(&tablet));
    assert!(phone.look().news.contains(&News::Media("anh1".into())));
    wait("tính dung lượng", || room(&pc).is_some_and(|(_, used)| used.media > 1_300_000 && used.media < 1_301_000));
    pc.write(vec![Write::Gone(Kind::Media, "anh1".into())]);
    pc_run.nudge();
    wait("lấy lại chỗ", || room(&pc).is_some_and(|(_, used)| used.media == 0));

    // Gỡ điện thoại: nó dừng hẳn và không vào lại được, nhưng ghép lại từ đầu thì được.
    wait("yên trước khi gỡ", || same(&[&pc, &phone, &tablet]));
    pc_run.remove(&phone_config.seat);
    wait("điện thoại biết mình bị gỡ", || phone.look().news.contains(&News::Removed));
    wait("còn hai máy", || room(&pc).is_some_and(|(d, _)| d.len() == 2));
    pc.edit("pc5", |t| t.title = "Sau khi gỡ".into());
    pc_run.nudge();
    wait("tablet nhận", || tablet.title("pc5").as_deref() == Some("Sau khi gỡ"));
    phone.look().news.clear();
    let again = start(&phone_config, &phone);
    wait("vẫn bị từ chối", || phone.look().news.contains(&News::Removed));
    again.stop();
    assert_eq!(phone.title("pc5").as_deref(), Some("Việc 5 trên PC"));
    let _phone_run = start(&Config::join(&pc_config.pair_text(), "Điện thoại", "smartphone").unwrap(), &phone);
    wait("ghép lại thì đủ dữ liệu", || same(&[&pc, &phone, &tablet]));
    assert_eq!(phone.title("pc5").as_deref(), Some("Sau khi gỡ"));
}
