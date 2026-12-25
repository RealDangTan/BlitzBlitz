use crate::testing::{Dir, NOW, Pc, clock, task};
use crate::*;
use blitz_core::ledger::{Ledger, Write};
use blitz_core::model::{Media, Priority, Task};
use std::fs;

#[test]
fn what_was_saved_comes_back_after_reopening() {
    let dir = Dir::new();
    let mut pc = Pc::open(&dir.join("data"));
    pc.put("a", Task { note: "Mua “bún chả” 🍜\n\nở phố Hàng Mành".into(), ..task("t1", "Đặt bàn cho 4 người, ngõ 12") });
    pc.put("b", Task { priority: Priority::High, ..task("t1", "Đặt bàn") });
    pc.put("c", task("t2", ""));
    pc.write("d", vec![Write::Gone(Kind::Task, "t2".into())]);
    let (before, device) = (pc.ledger.data().clone(), pc.store.device_id().to_owned());
    drop(pc);

    let pc = Pc::open(&dir.join("data"));
    assert_eq!(pc.ledger.data(), &before);
    assert_eq!(pc.ledger.data().tasks["t1"].note, "", "sửa lần sau đã xóa mô tả");
    assert!(!pc.ledger.data().tasks.contains_key("t2"));
    assert_eq!(pc.store.device_id(), device);
    assert!(!device.contains('-') && device.len() == 12);
}

#[test]
fn null_values_survive_storage() {
    let dir = Dir::new();
    let mut pc = Pc::open(&dir.join("data"));
    pc.put("a", Task { parent: Some("p".into()), ..task("t", "Việc con") });
    let back = pc.put("b", task("t", "Việc con"));
    assert_eq!(back.changes[0].value, Value::Null);
    assert_eq!(pc.store.batch("b").unwrap(), back.changes);
    assert_eq!(Pc::open(&dir.join("data")).ledger.data().tasks["t"].parent, None);
}

#[test]
fn an_action_can_be_undone_after_reopening_the_app() {
    let dir = Dir::new();
    let mut pc = Pc::open(&dir.join("data"));
    pc.put("a", task("t", "Gọi mẹ"));
    pc.put("b", task("t", "Gọi cho mẹ"));
    drop(pc);

    let mut pc = Pc::open(&dir.join("data"));
    let done = pc.store.batch("b").unwrap();
    let undone = pc.ledger.undo(NOW + 60_000, "u".into(), &done);
    pc.store.save(&undone).unwrap();
    assert_eq!(Pc::open(&dir.join("data")).title("t"), Some("Gọi mẹ"));
}

#[test]
fn the_outbox_holds_only_unsent_changes_of_this_device() {
    let dir = Dir::new();
    let mut pc = Pc::open(&dir.join("data"));
    let first = pc.put("a", task("t", "Gọi mẹ")).changes;
    let second = pc.put("b", task("t", "Gọi cho mẹ")).changes;

    let mut phone = Ledger::new("phone");
    phone.merge(NOW, first.clone());
    let theirs = phone.commit(NOW + 9_000, "p".into(), vec![Write::put(task("x", "Từ điện thoại"))]);
    let merged = pc.ledger.merge(NOW + 9_000, theirs.changes);
    pc.store.receive(&merged, 7).unwrap();

    assert_eq!(pc.store.seq().unwrap(), 7);
    assert_eq!(pc.store.outbox(2).unwrap(), first);
    pc.store.mark_sent(&first.iter().map(|c| c.at.clone()).collect::<Vec<_>>()).unwrap();
    assert_eq!(pc.store.outbox(100).unwrap(), second);
    assert_eq!(Pc::open(&dir.join("data")).title("x"), Some("Từ điện thoại"));
    pc.store.mark_all_sent().unwrap();
    assert!(pc.store.outbox(100).unwrap().is_empty());
}

#[test]
fn an_older_value_never_replaces_a_newer_one_on_disk() {
    let dir = Dir::new();
    let mut pc = Pc::open(&dir.join("data"));
    let old = pc.put("a", task("t", "Cũ"));
    pc.put("b", task("t", "Mới"));
    pc.store.save(&old).unwrap();
    assert_eq!(Pc::open(&dir.join("data")).title("t"), Some("Mới"));
}

#[test]
fn trimming_the_log_keeps_the_data_and_what_a_paired_device_still_has_to_send() {
    let dir = Dir::new();
    let mut pc = Pc::open(&dir.join("data"));
    pc.put("a", task("t", "Gọi mẹ"));
    let later = NOW + 61 * DAY_MS;
    assert_eq!(pc.store.trim_log(NOW + 59 * DAY_MS, false).unwrap(), 0);
    assert_eq!(pc.store.trim_log(later, true).unwrap(), 0);
    assert_eq!(pc.store.trim_log(later, false).unwrap(), 2);
    assert_eq!(Pc::open(&dir.join("data")).title("t"), Some("Gọi mẹ"));
}

#[test]
fn local_settings_are_json_and_unreadable_ones_count_as_unset() {
    let dir = Dir::new();
    let store = Store::open(&dir.join("data")).unwrap();
    assert_eq!(store.get::<String>("path.p1").unwrap(), None);
    store.set("path.p1", r"D:\Dự án\Quán Gió").unwrap();
    assert_eq!(store.get::<String>("path.p1").unwrap().as_deref(), Some(r"D:\Dự án\Quán Gió"));
    assert_eq!(store.get::<u32>("path.p1").unwrap(), None);
    store.remove("path.p1").unwrap();
    assert_eq!(store.get::<String>("path.p1").unwrap(), None);
}

#[test]
fn a_broken_or_foreign_file_is_reported_and_left_untouched() {
    let dir = Dir::new();
    let data = dir.join("data");
    fs::create_dir_all(&data).unwrap();
    let file = data.join(FILE);

    let junk = "đây không phải SQLite ".repeat(500);
    fs::write(&file, &junk).unwrap();
    assert!(matches!(Store::open(&data), Err(Error::Broken)));
    assert_eq!(fs::read_to_string(&file).unwrap(), junk);

    fs::remove_file(&file).unwrap();
    Connection::open(&file).unwrap().execute_batch("CREATE TABLE other(x)").unwrap();
    let before = fs::read(&file).unwrap();
    assert!(matches!(Store::open(&data), Err(Error::Broken)));
    assert_eq!(fs::read(&file).unwrap(), before);

    let aside = set_aside(&data, clock(0)).unwrap();
    assert_eq!(fs::read(aside).unwrap(), before);
    assert!(Store::open(&data).unwrap().load().unwrap().is_empty());
}

#[test]
fn data_from_a_newer_app_is_refused() {
    let dir = Dir::new();
    let data = dir.join("data");
    drop(Store::open(&data).unwrap());
    Connection::open(data.join(FILE)).unwrap().pragma_update(None, "user_version", 99).unwrap();
    assert!(matches!(Store::open(&data), Err(Error::Newer)));
}

#[test]
fn the_same_photo_is_stored_once_and_ids_cannot_escape_the_folder() {
    let dir = Dir::new();
    let store = Store::open(&dir.join("data")).unwrap();
    let id = store.media_put(b"anh", "PNG").unwrap();
    assert_eq!(store.media_put(b"anh", "jpg").unwrap(), id);
    let path = store.media_path(&id).unwrap();
    assert_eq!(path.extension().unwrap(), "png");
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    assert_eq!(store.media_get(&id).unwrap().as_deref(), Some(&b"anh"[..]));
    assert_eq!(store.media_path(r"..\..\blitz.db"), None);
    assert_eq!(store.media_get(&"0".repeat(32)).unwrap(), None);
}

#[test]
fn unused_photos_are_deleted_only_after_a_month() {
    let dir = Dir::new();
    let mut pc = Pc::open(&dir.join("data"));
    let kept = pc.store.media_put(b"giu", "png").unwrap();
    let lost = pc.store.media_put(b"bo", "png").unwrap();
    pc.write("a", vec![Write::put(Media { id: kept.clone(), created: Some(NOW), ..Media::default() })]);
    let data = pc.ledger.data();
    assert_eq!(pc.store.media_sweep(data, NOW).unwrap(), 0);
    assert_eq!(pc.store.media_sweep(data, NOW + 29 * DAY_MS).unwrap(), 0);
    assert!(pc.store.media_path(&lost).is_some());
    assert_eq!(pc.store.media_sweep(data, NOW + 31 * DAY_MS).unwrap(), 1);
    assert!(pc.store.media_path(&lost).is_none());
    assert!(pc.store.media_path(&kept).is_some());
}

/// Một máy đã có vài thứ, đã sao lưu, rồi đổi tiếp.
fn changed_after_backup(dir: &Dir) -> (Pc, Backup, blitz_core::Data) {
    let mut pc = Pc::open(&dir.join("data"));
    let photo = pc.store.media_put(b"anh bia", "jpg").unwrap();
    pc.write("m", vec![Write::put(Media { id: photo, created: Some(NOW), ..Media::default() })]);
    pc.put("a", task("t1", "Vẽ poster"));
    pc.put("b", task("t2", "Gửi báo giá"));
    pc.store.set("path.p1", "D:/Dự án").unwrap();
    pc.store.set("sync.key", "bí mật").unwrap();
    let saved = backup(pc.store.dir(), &dir.join("Sao lưu"), clock(1)).unwrap();
    let then = pc.ledger.data().clone();

    pc.put("c", Task { note: "Khổ A3".into(), ..task("t1", "Vẽ lại poster") });
    pc.write("d", vec![Write::Gone(Kind::Task, "t2".into())]);
    pc.put("e", task("t3", "Việc mới"));
    pc.store.remove("path.p1").unwrap();
    pc.store.remove("sync.key").unwrap();
    pc.store.set("local", "máy này").unwrap();
    (pc, saved, then)
}

#[test]
fn restoring_brings_back_exactly_what_was_backed_up_and_can_be_undone() {
    let dir = Dir::new();
    let (mut pc, saved, then) = changed_after_backup(&dir);
    let now = pc.ledger.data().clone();
    let keep = dir.join("Sao lưu");

    let commit = pc.store.restore(&mut pc.ledger, &saved.path, &keep, clock(5), "r".into()).unwrap();
    assert_eq!(pc.ledger.data(), &then);
    assert_eq!(commit.touched.len(), 3);
    assert_eq!(Pc::open(&dir.join("data")).ledger.data(), &then);
    assert_eq!(pc.store.get::<String>("path.p1").unwrap().as_deref(), Some("D:/Dự án"));
    assert_eq!(pc.store.get::<String>("local").unwrap().as_deref(), Some("máy này"));
    assert_eq!(pc.store.get::<String>("sync.key").unwrap(), None);

    // Dữ liệu ngay trước khi lấy lại có một bản riêng, và lấy lại từ bản đó thì về như cũ.
    let list = backups(&keep).unwrap();
    assert_eq!(list.iter().map(|b| b.before_restore).collect::<Vec<_>>(), [true, false]);
    pc.store.restore(&mut pc.ledger, &list[0].path, &keep, clock(6), "r2".into()).unwrap();
    assert_eq!(pc.ledger.data(), &now);

    let done = pc.store.batch("r2").unwrap();
    pc.ledger.undo(clock(7).now, "u".into(), &done);
    assert_eq!(pc.ledger.data(), &then);
}

#[test]
fn a_restore_wins_over_what_other_devices_already_have() {
    let dir = Dir::new();
    let (mut pc, saved, then) = changed_after_backup(&dir);
    let mut phone = Ledger::new("phone");
    phone.merge(clock(2).now, pc.store.outbox(1000).unwrap());
    assert_eq!(phone.data(), pc.ledger.data());

    let commit = pc.store.restore(&mut pc.ledger, &saved.path, &dir.join("Sao lưu"), clock(5), "r".into()).unwrap();
    phone.merge(clock(6).now, commit.changes);
    assert_eq!(phone.data(), &then);
}

#[test]
fn on_a_new_pc_a_restore_brings_photos_but_does_not_beat_newer_edits_from_the_phone() {
    let dir = Dir::new();
    let (pc, saved, then) = changed_after_backup(&dir);
    let mut new = Pc::open(&dir.join("máy mới"));
    let device = new.store.device_id().to_owned();
    new.store.restore(&mut new.ledger, &saved.path, &dir.join("Sao lưu"), clock(9), "r".into()).unwrap();
    assert_eq!(new.ledger.data(), &then);
    assert_eq!(new.store.device_id(), device);
    let photo = then.media.keys().next().unwrap();
    assert_eq!(new.store.media_get(photo).unwrap().as_deref(), Some(&b"anh bia"[..]));

    let edits = pc.store.outbox(1000).unwrap();
    new.ledger.merge(clock(10).now, edits);
    assert_eq!(new.ledger.data(), pc.ledger.data());
}

#[test]
fn a_damaged_backup_changes_nothing() {
    let dir = Dir::new();
    let (mut pc, saved, _) = changed_after_backup(&dir);
    let before = pc.ledger.data().clone();
    let keep = dir.join("Sao lưu");

    let mut bytes = fs::read(&saved.path).unwrap();
    let half = bytes.len() / 2;
    bytes[half..].fill(0xAB);
    let bad = keep.join("BlitzBlitz 2026-12-01 04.00.00 +0700.db");
    fs::write(&bad, &bytes).unwrap();
    fs::write(dir.join("rỗng.db"), b"").unwrap();
    fs::write(dir.join("chữ.db"), "không phải bản sao lưu".repeat(100)).unwrap();

    for file in [bad, dir.join("rỗng.db"), dir.join("chữ.db"), dir.join("không có.db")] {
        let got = pc.store.restore(&mut pc.ledger, &file, &keep, clock(5), "r".into());
        assert!(matches!(got, Err(Error::BadBackup | Error::File { .. })), "{file:?}: {got:?}");
        assert_eq!(pc.ledger.data(), &before);
        assert_eq!(Pc::open(&dir.join("data")).ledger.data(), &before);
    }
    assert!(!dir.join("data").join("restore.part").exists());
}

#[test]
fn a_failure_halfway_through_a_restore_changes_nothing() {
    let dir = Dir::new();
    let (mut pc, saved, _) = changed_after_backup(&dir);
    let before = pc.ledger.data().clone();
    let break_disk = "CREATE TEMP TRIGGER hong BEFORE INSERT ON log WHEN new.id = 't3'
        BEGIN SELECT RAISE(ABORT, 'đĩa hỏng'); END";
    pc.store.db.execute_batch(break_disk).unwrap();
    assert!(pc.store.restore(&mut pc.ledger, &saved.path, &dir.join("Sao lưu"), clock(5), "r".into()).is_err());
    assert_eq!(pc.ledger.data(), &before);
    assert_eq!(Pc::open(&dir.join("data")).ledger.data(), &before);
}

#[test]
fn when_the_current_data_cannot_be_kept_aside_nothing_is_restored() {
    let dir = Dir::new();
    let (mut pc, saved, _) = changed_after_backup(&dir);
    let before = pc.ledger.data().clone();
    fs::write(dir.join("bận"), b"").unwrap();
    assert!(pc.store.restore(&mut pc.ledger, &saved.path, &dir.join("bận"), clock(5), "r".into()).is_err());
    assert_eq!(Pc::open(&dir.join("data")).ledger.data(), &before);
}

#[test]
fn only_the_last_fourteen_backups_and_their_photos_are_kept() {
    let dir = Dir::new();
    let mut pc = Pc::open(&dir.join("data"));
    let to = dir.join("Sao lưu");
    let photo = |pc: &mut Pc, bytes: &[u8]| {
        let id = pc.store.media_put(bytes, "png").unwrap();
        pc.write("m", vec![Write::put(Media { id: id.clone(), created: Some(NOW), ..Media::default() })]);
        id
    };
    let old = photo(&mut pc, b"cu");
    backup(pc.store.dir(), &to, clock(0)).unwrap();
    // Ảnh cũ biến mất khỏi dữ liệu và khỏi kho sau bản đầu tiên.
    let path = pc.store.media_path(&old).unwrap();
    fs::remove_file(path).unwrap();
    {
        let db = Connection::open(dir.join("data").join(FILE)).unwrap();
        db.execute("DELETE FROM cells", []).unwrap();
    }
    let new = photo(&mut pc, b"moi");
    fs::write(to.join("ghi chú của tôi.db"), b"x").unwrap();
    for day in 1..14 {
        backup(pc.store.dir(), &to, clock(day * 1440)).unwrap();
    }
    assert_eq!(backups(&to).unwrap().len(), 14);
    assert!(media::find(&to.join("blitz-media"), &old).is_some());

    let last = backup(pc.store.dir(), &to, clock(14 * 1440)).unwrap();
    let list = backups(&to).unwrap();
    assert_eq!((list.len(), &list[0]), (14, &last));
    assert_eq!(last.at, clock(14 * 1440).now);
    assert_eq!(list[13].at, clock(1440).now);
    assert!(media::find(&to.join("blitz-media"), &old).is_none());
    assert!(media::find(&to.join("blitz-media"), &new).is_some());
    // Ngoài 14 bản, kho ảnh và file của người dùng thì không để lại gì khác.
    assert!(to.join("ghi chú của tôi.db").exists());
    assert_eq!(fs::read_dir(&to).unwrap().count(), 16);
}

#[test]
fn backing_up_works_while_the_app_is_writing() {
    let dir = Dir::new();
    let mut pc = Pc::open(&dir.join("data"));
    pc.put("a", task("t", "Trước"));
    let tx = pc.store.db.transaction().unwrap();
    tx.execute("UPDATE cells SET value = '\"Đang ghi dở\"' WHERE field = 'title'", []).unwrap();
    let saved = backup(&dir.join("data"), &dir.join("Sao lưu"), clock(0)).unwrap();
    tx.commit().unwrap();

    let db = Connection::open(saved.path).unwrap();
    assert_eq!(cells(&db).unwrap()[0].fields["title"], "Trước");
    fn sendable<T: Send>() {}
    sendable::<Store>();
}
