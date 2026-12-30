//! Lệnh giao diện gọi được. Tên và ô của từng lệnh ghi trong `ui/kit/src/bridge/api.rs`.
//!
//! Lệnh đổi dữ liệu chạy lần lượt trên luồng chính, nên hai lần bấm liền nhau không bao giờ đảo thứ tự. Lệnh nào
//! phải đợi ổ đĩa hay mạng thì chạy ở luồng khác.

use blitz_core::t;
use crate::{Import, Shell, lock};
use blitz_core::act::{Action, Later, Refused};
use blitz_core::remind::Reminder;
use blitz_core::time::Millis;
use blitz_core::wire::{Backup, ChatSaved, DirInfo, Done, Event, Local, Oops, Root, Snapshot, TextFile, Tree};
use blitz_core::Id;
use data_encoding::BASE64;
use serde_json::Value;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use tauri::http::HeaderMap;
use tauri::ipc::{InvokeBody, Request};
use tauri::{State, WebviewWindow};

pub type Me<'a> = State<'a, Arc<Shell>>;

/// Xem một file chữ thì lấy tối đa chừng này byte.
const TEXT_MAX: usize = 2_000_000;

/// Chạy một việc phải đợi, ở luồng khác.
pub async fn away<T: Send + 'static>(f: impl FnOnce() -> Result<T, Oops> + Send + 'static) -> Result<T, Oops> {
    let done = tauri::async_runtime::spawn_blocking(f).await;
    done.map_err(|_| Oops(t!("App vừa gặp lỗi. Thử lại nhé.").into()))?
}

#[tauri::command]
pub fn open(shell: Me<'_>, window: WebviewWindow) -> Snapshot {
    let snapshot = shell.home().snapshot();
    shell.tell_to(window.label(), Event::Sync(lock(&shell.sync_state).clone()));
    if crate::window::is_main(window.label()) {
        shell.tell_to(window.label(), Event::Update(Box::new(shell.updates.state())));
        let go = lock(&shell.go).take();
        #[cfg(target_os = "android")]
        let go = crate::widget::bridge::listening().or(go);
        if let Some(go) = go {
            shell.tell_to(window.label(), Event::Go(go));
        }
    }
    snapshot
}

#[tauri::command]
pub fn act(shell: Me<'_>, action: Action) -> Result<Done, Oops> {
    shell.change(|h| h.act(action))
}

#[tauri::command]
pub fn undo(shell: Me<'_>, batch: Id) -> Result<Done, Oops> {
    shell.change(|h| h.undo(&batch))
}

/// Trả về những phím mà app khác đang giữ.
#[tauri::command]
pub fn set_local(shell: Me<'_>, mut local: Local) -> Result<Vec<String>, Oops> {
    let old = {
        let mut home = shell.home();
        let old = home.local.clone();
        // Danh sách này đi cùng các khóa trong kho mật khẩu, nên chỉ `codes.rs` được đổi nó.
        local.codes = old.codes.clone();
        home.set_local(local.clone())?;
        old
    };
    shell.tell(Event::Local(Box::new(local.clone())));
    if old.first_lang != local.first_lang {
        shell.look();
    }
    if old.icon != local.icon {
        crate::badge::set(&shell);
    }
    #[cfg(target_os = "android")]
    if old.nonstop != local.nonstop {
        crate::phone::plan(&shell);
    }
    #[cfg(desktop)]
    {
        if old.boot != local.boot {
            crate::keys::boot(&shell);
        }
        shell.desks.refresh();
        if old.mcp != local.mcp {
            crate::door::set(&shell);
        }
        if old.keys != local.keys {
            return Ok(crate::keys::set(&shell));
        }
    }
    let _ = old;
    Ok(Vec::new())
}

// ---- Lịch sử trò chuyện với Zét. Ghi chạy lần lượt trên luồng chính, nên bản sau luôn đè bản trước.

#[tauri::command]
pub fn chats(shell: Me<'_>) -> Vec<ChatSaved> {
    shell.home().chats()
}

#[tauri::command]
pub fn chat_keep(shell: Me<'_>, chat: ChatSaved) -> Result<(), Oops> {
    shell.home().keep_chat(chat)
}

#[tauri::command]
pub fn chat_forget(shell: Me<'_>, id: Id) -> Result<(), Oops> {
    shell.home().forget_chat(&id)
}

#[tauri::command]
pub async fn roots() -> Result<Vec<Root>, Oops> {
    away(|| Ok(blitz_files::roots())).await
}

#[tauri::command]
pub async fn dirs(path: PathBuf) -> Result<Vec<DirInfo>, Oops> {
    away(move || Ok(blitz_files::dirs(&path)?)).await
}

#[tauri::command]
pub async fn link(shell: Me<'_>, project: Id, path: Option<PathBuf>) -> Result<(), Oops> {
    let me = shell.inner().clone();
    away(move || {
        // Đọc thử một lần, để không nối vào chỗ không mở được.
        if let Some(p) = &path {
            blitz_files::dirs(p)?;
        }
        me.home().link(&project, path.map(|p| p.to_string_lossy().into_owned()))?;
        me.watch();
        me.tell(Event::Folder(project));
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn tree(shell: Me<'_>, project: Id) -> Result<Tree, Oops> {
    // Giữ lần đọc trước, để ảnh chưa đổi khỏi phải mở lại.
    static LAST: LazyLock<Mutex<HashMap<PathBuf, blitz_files::Scan>>> = LazyLock::new(Mutex::default);
    let root = shell.home().root(&project)?;
    away(move || {
        let before = lock(&LAST).get(&root).cloned();
        let now = blitz_files::scan(&root, before.as_ref())?;
        lock(&LAST).insert(root, now.clone());
        let blitz_files::Scan { dirs, files, skipped, unread, cut } = now;
        Ok(Tree { dirs, files, skipped, unread, cut })
    })
    .await
}

#[tauri::command]
pub async fn read_text(shell: Me<'_>, project: Id, path: String) -> Result<TextFile, Oops> {
    let root = shell.home().root(&project)?;
    away(move || {
        let blitz_files::Text { text, cut } = blitz_files::read_text(&root, &path, TEXT_MAX)?;
        Ok(TextFile { text, cut })
    })
    .await
}

#[tauri::command]
pub async fn open_file(shell: Me<'_>, project: Id, path: String) -> Result<(), Oops> {
    let root = shell.home().root(&project)?;
    away(move || Ok(blitz_files::open(&blitz_files::resolve(&root, &path)?)?)).await
}

#[tauri::command]
pub async fn reveal_file(shell: Me<'_>, project: Id, path: String) -> Result<(), Oops> {
    let root = shell.home().root(&project)?;
    away(move || Ok(blitz_files::reveal(&blitz_files::resolve(&root, &path)?)?)).await
}

// ---- Kéo file vào Linked folder: gom đủ ở thư mục tạm rồi mới chép vào, để không bao giờ có file dở dang trong đó.

#[tauri::command]
pub async fn import_start(shell: Me<'_>, project: Id, name: String) -> Result<String, Oops> {
    let me = shell.inner().clone();
    away(move || {
        me.home().root(&project)?;
        let ticket = format!("{:016x}", getrandom::u64().map_err(|e| Oops(e.to_string()))?);
        let dir = me.places.cache.join("import").join(&ticket);
        std::fs::create_dir_all(&dir).map_err(disk)?;
        let file = dir.join(plain_name(&name)?);
        std::fs::File::create(&file).map_err(disk)?;
        lock(&me.imports).insert(ticket.clone(), Import { project, file });
        Ok(ticket)
    })
    .await
}

/// Thân lệnh là các byte, vé nằm trong header.
#[tauri::command]
pub async fn import_piece(shell: Me<'_>, request: Request<'_>) -> Result<(), Oops> {
    let (ticket, bytes) = raw(&request)?;
    let file = lock(&shell.imports).get(&ticket).map(|i| i.file.clone()).ok_or_else(stale)?;
    away(move || {
        let mut out = std::fs::OpenOptions::new().append(true).open(&file).map_err(disk)?;
        out.write_all(&bytes).map_err(disk)
    })
    .await
}

#[tauri::command]
pub async fn import_end(shell: Me<'_>, ticket: String) -> Result<String, Oops> {
    let import = lock(&shell.imports).remove(&ticket).ok_or_else(stale)?;
    let root = shell.home().root(&import.project)?;
    away(move || {
        let made = blitz_files::import(&root, &import.file);
        if let Some(dir) = import.file.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
        Ok(made?)
    })
    .await
}

fn stale() -> Oops {
    Oops(t!("Lần thêm file này đã dừng. Bạn kéo file vào lại nhé.").into())
}

fn disk(e: std::io::Error) -> Oops {
    match e.kind() {
        std::io::ErrorKind::StorageFull => Oops(t!("Ổ đĩa đã đầy. Hãy dọn bớt chỗ trống rồi thử lại.").into()),
        _ => Oops(t!("App không ghi được file tạm: {e}", e)),
    }
}

/// Tên file, không kèm đường dẫn nào.
fn plain_name(name: &str) -> Result<String, Oops> {
    let bad = |c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c);
    let name = name.trim().trim_end_matches('.');
    match name {
        "" | "." | ".." => Err(Oops(t!("File này không có tên.").into())),
        n if n.contains(bad) => Err(Oops(t!("Tên file này có ký tự mà máy không nhận.").into())),
        n => Ok(n.to_owned()),
    }
}

/// Tên và các byte của một lệnh gửi thẳng byte.
pub fn raw(request: &Request<'_>) -> Result<(String, Vec<u8>), Oops> {
    unpack(request.body(), sent_name(request.headers()))
}

/// Như [`raw`], cho lệnh mà người dùng được để trống tên.
#[cfg(desktop)]
pub fn raw_or_unnamed(request: &Request<'_>) -> Result<(String, Vec<u8>), Oops> {
    unpack(request.body(), Some(name_or_blank(request.headers())))
}

fn sent_name(headers: &HeaderMap) -> Option<&str> {
    headers.get("x-name")?.to_str().ok()
}

/// Trên Windows, header trống không tới được đây, nên tên để trống thành ra không có tên.
#[cfg(desktop)]
fn name_or_blank(headers: &HeaderMap) -> &str {
    sent_name(headers).unwrap_or_default()
}

/// Có ba cách các byte tới được đây, tùy đường mà Tauri đi:
///
/// - Windows: đúng các byte đó.
/// - Android: Tauri chỉ chở được JSON, nên giao diện gửi `{"base64": "..."}`.
/// - Windows khi đường chính bị chặn: Tauri tự chuyển sang JSON và đổi các byte thành một mảng số.
///
/// Tên nằm trong header ở cả ba cách, đã đổi sang ASCII vì header không chở được chữ có dấu.
fn unpack(body: &InvokeBody, name: Option<&str>) -> Result<(String, Vec<u8>), Oops> {
    let odd = || Oops(t!("App vừa gặp lỗi. Thử lại nhé.").into());
    let name = percent_encoding::percent_decode_str(name.ok_or_else(odd)?).decode_utf8().map_err(|_| odd())?;
    let bytes = match body {
        InvokeBody::Raw(bytes) => bytes.clone(),
        InvokeBody::Json(Value::Array(all)) => {
            let byte = |v: &Value| v.as_u64().and_then(|n| u8::try_from(n).ok());
            all.iter().map(byte).collect::<Option<_>>().ok_or_else(odd)?
        }
        InvokeBody::Json(v) => {
            let text = v.get("base64").and_then(Value::as_str).ok_or_else(odd)?;
            BASE64.decode(text.as_bytes()).map_err(|_| odd())?
        }
    };
    Ok((name.into_owned(), bytes))
}

/// Cất một ảnh hoặc file. Ảnh thì được nén lại, xem [`blitz_files::keep`].
#[tauri::command]
pub async fn media_add(shell: Me<'_>, request: Request<'_>) -> Result<Id, Oops> {
    let (name, bytes) = raw(&request)?;
    let me = shell.inner().clone();
    away(move || {
        let packed = blitz_files::keep(&name, bytes)?;
        let (id, done) = me.home().add_media(&name, &packed)?;
        me.changed(&done);
        Ok(id)
    })
    .await
}

/// Lưu một ảnh PNG trang vừa dựng vào thư viện ảnh của điện thoại. Ảnh đi qua một file tạm, vì cửa sang Kotlin chỉ chở được
/// chữ. Trên PC thì trang tự lưu được vào thư mục Tải về.
#[cfg(target_os = "android")]
#[tauri::command]
pub async fn picture_save(shell: Me<'_>, request: Request<'_>) -> Result<(), Oops> {
    let (name, bytes) = raw(&request)?;
    let me = shell.inner().clone();
    away(move || {
        let name = plain_name(&name)?;
        let ticket = getrandom::u64().map_err(|e| Oops(e.to_string()))?;
        let temp = me.places.cache.join(format!("anh-{ticket:016x}.png"));
        let done = std::fs::write(&temp, &bytes).map_err(disk).and_then(|()| crate::phone::picture(&me, &temp, &name));
        let _ = std::fs::remove_file(&temp);
        done
    })
    .await
}

/// Mở một file đã cất bằng app mặc định của máy.
#[tauri::command]
pub async fn open_media(shell: Me<'_>, id: Id) -> Result<(), Oops> {
    // Android không cho app khác đọc thẳng file nằm trong app này.
    if cfg!(target_os = "android") {
        return Err(Oops(t!("Bản Android chưa mở được loại file này. Bạn mở nó trên máy tính nhé.").into()));
    }
    let copy = named_copy(&shell, &id).await?;
    away(move || Ok(blitz_files::open(&copy)?)).await
}

/// Bản chép của một file đã cất, để đưa cho app khác. Bản trong kho mang tên là băm và không được đổi, còn bản này mang
/// đúng tên cũ: app kia có lưu đè thì cũng chỉ đè lên bản chép.
pub async fn named_copy(shell: &Shell, id: &str) -> Result<PathBuf, Oops> {
    let (from, name) = {
        let home = shell.home();
        let from = home.store.media_path(id).ok_or_else(|| Oops(t!("File này chưa về tới máy này.").into()))?;
        (from, home.data().media.get(id).map(|m| m.name.clone()).unwrap_or_default())
    };
    let dir = shell.places.cache.join("mo").join(id);
    away(move || {
        std::fs::create_dir_all(&dir).map_err(disk)?;
        let copy = dir.join(shown_name(&name, &from));
        // Đang mở sẵn trong app khác thì không ghi đè được, và cũng không cần.
        if !copy.is_file() {
            std::fs::copy(&from, &copy).map_err(disk)?;
        }
        Ok(copy)
    })
    .await
}

/// Tên cho bản chép: tên người dùng thấy, với đuôi của đúng thứ đang cất (ảnh SVG được cất thành PNG).
fn shown_name(name: &str, kept: &Path) -> String {
    let kept_as = kept.file_name().unwrap_or_default().to_string_lossy();
    let name = plain_name(name).unwrap_or_default();
    match kept.extension().map(|e| e.to_string_lossy()) {
        _ if name.is_empty() => kept_as.into_owned(),
        Some(ext) if !name.to_lowercase().ends_with(&format!(".{ext}")) => {
            let stem = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem);
            format!("{stem}.{ext}")
        }
        _ => name,
    }
}

// ---- Sao lưu

fn shown(b: blitz_store::Backup) -> Backup {
    Backup { path: b.path.to_string_lossy().into_owned(), at: b.at, before_restore: b.before_restore }
}

/// Sao lưu ngay và nhớ lúc đã làm.
pub fn make_backup(shell: &Shell) -> Result<Backup, Oops> {
    let made = blitz_store::backup(&shell.places.data, &shell.backup_dir(), crate::home::now())?;
    let local = {
        let mut home = shell.home();
        let local = Local { backup_at: Some(made.at), ..home.local.clone() };
        home.set_local(local.clone())?;
        local
    };
    shell.tell(Event::Local(Box::new(local)));
    Ok(shown(made))
}

#[tauri::command]
pub async fn backup_now(shell: Me<'_>) -> Result<Backup, Oops> {
    let me = shell.inner().clone();
    away(move || make_backup(&me)).await
}

#[tauri::command]
pub async fn backups(shell: Me<'_>) -> Result<Vec<Backup>, Oops> {
    let dir = shell.backup_dir();
    away(move || Ok(blitz_store::backups(&dir)?.into_iter().map(shown).collect())).await
}

#[tauri::command]
pub async fn restore(shell: Me<'_>, path: PathBuf) -> Result<(), Oops> {
    let me = shell.inner().clone();
    away(move || {
        let dir = me.backup_dir();
        if !blitz_store::backups(&dir)?.iter().any(|b| b.path == path) {
            return Err(Oops(t!("Bản sao lưu này không còn ở đó.").into()));
        }
        let done = me.home().restore(&path, &dir)?;
        me.changed(&done);
        me.watch();
        me.tell(Event::Local(Box::new(me.home().local.clone())));
        #[cfg(desktop)]
        crate::door::set(&me);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn open_backups(shell: Me<'_>) -> Result<(), Oops> {
    let dir = shell.backup_dir();
    away(move || {
        std::fs::create_dir_all(&dir).map_err(disk)?;
        Ok(blitz_files::open(&dir)?)
    })
    .await
}

// ---- Lời nhắc

#[tauri::command]
pub fn due(shell: Me<'_>) -> Vec<Reminder> {
    let home = shell.home();
    let clock = home.clock();
    let mut due = lock(&shell.due);
    // Tiến trình trên điện thoại sống nhiều ngày, còn trang thì được dựng lại nhiều lần: đừng đưa lại thẻ quá cũ.
    due.retain(|r| r.still_due(home.data(), &clock) && (cfg!(desktop) || clock.now - r.at < crate::tick::LATE));
    due.clone()
}

#[tauri::command]
pub fn due_close(shell: Me<'_>, id: Id) {
    answered(&shell, id);
}

/// Thẻ nhắc của việc này đã được trả lời hoặc đóng. Ghi vào dữ liệu để các máy khác cũng cất thẻ và thông báo của họ.
/// Việc vừa xong, hay lời nhắc vừa được trả lời ở máy khác, thì dữ liệu đã nói đủ rồi.
pub(crate) fn answered(shell: &Shell, id: Id) {
    let old: Vec<Reminder> = lock(&shell.due).extract_if(.., |r| r.id == id).collect();
    for r in old {
        let open = {
            let home = shell.home();
            r.still_due(home.data(), &home.clock())
        };
        if open && let Err(e) = shell.change(|h| h.act(Action::Heard(r))) {
            eprintln!("ghi lời nhắc đã trả lời: {}", e.0);
        }
    }
    shell.tell(Event::Answered(id));
}

/// "Báo lại" ở thẻ nhắc của một Habit. Trả về giờ sẽ nhắc.
#[tauri::command]
pub fn habit_later(shell: Me<'_>, id: Id, to: Later) -> Result<Millis, Oops> {
    shell.change(|h| h.act(Action::Snooze { id: id.clone(), to }))?;
    let at = shell.home().data().habits.get(&id).and_then(|h| h.snoozed);
    answered(&shell, id);
    at.ok_or_else(|| Refused::Missing.into())
}

/// "Cấp quyền" để thẻ nhắc phủ được màn hình Android. Nơi khác thì không có gì để xin.
#[tauri::command]
pub async fn ring_allow(shell: Me<'_>) -> Result<(), Oops> {
    #[cfg(target_os = "android")]
    crate::phone::allow(&shell, true)?;
    let _ = shell;
    Ok(())
}

/// "Mở cài đặt pin" để Android không cắt mạng của app khi máy nằm yên lâu.
#[tauri::command]
pub async fn power_allow(shell: Me<'_>) -> Result<(), Oops> {
    #[cfg(target_os = "android")]
    crate::phone::power(&shell)?;
    let _ = shell;
    Ok(())
}

/// Dọn các file kéo vào dở dang và các bản chép để mở, từ lần chạy trước.
pub fn sweep_imports(cache: &Path) {
    let _ = std::fs::remove_dir_all(cache.join("import"));
    let _ = std::fs::remove_dir_all(cache.join("mo"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropped_file_can_never_name_another_folder() {
        assert_eq!(plain_name("Ảnh quán.png").unwrap(), "Ảnh quán.png");
        for bad in ["", "..", "../a.txt", r"..\a.txt", "C:a.txt", "a\0b"] {
            assert!(plain_name(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn bytes_arrive_whole_by_every_road() {
        let bytes: Vec<u8> = (0..=255).collect();
        let name = Some("%E1%BA%A2nh%20qu%C3%A1n%20(1).jpg");
        let roads = [
            InvokeBody::Raw(bytes.clone()),
            InvokeBody::Json(serde_json::json!({ "base64": BASE64.encode(&bytes) })),
            InvokeBody::Json(serde_json::json!(bytes)),
        ];
        for road in &roads {
            assert_eq!(unpack(road, name).unwrap(), ("Ảnh quán (1).jpg".to_owned(), bytes.clone()));
        }
        assert!(unpack(&roads[0], None).is_err());
        for bad in [serde_json::json!({}), serde_json::json!({ "base64": "a" }), serde_json::json!([1, 256]), serde_json::json!([1, "2"])] {
            assert!(unpack(&InvokeBody::Json(bad.clone()), name).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_a_command_that_allows_it_runs_without_a_name() {
        let body = InvokeBody::Raw(vec![1, 2, 3]);
        let mut headers = HeaderMap::new();
        assert!(unpack(&body, sent_name(&headers)).is_err());
        assert_eq!(unpack(&body, Some(name_or_blank(&headers))).unwrap(), (String::new(), vec![1, 2, 3]));
        for (sent, name) in [("", ""), ("T%C3%AAn%20g%C3%B5", "Tên gõ")] {
            headers.insert("x-name", sent.parse().unwrap());
            assert_eq!(unpack(&body, sent_name(&headers)).unwrap().0, name);
            assert_eq!(unpack(&body, Some(name_or_blank(&headers))).unwrap().0, name);
        }
    }

    #[test]
    fn an_opened_copy_has_the_name_the_user_knows() {
        let at = |n: &str| PathBuf::from(format!("kho/ab/{n}"));
        assert_eq!(shown_name("Báo giá v2.PDF", &at("ab12.pdf")), "Báo giá v2.PDF");
        assert_eq!(shown_name("hình vẽ.svg", &at("ab12.png")), "hình vẽ.png");
        assert_eq!(shown_name("README", &at("ab12")), "README");
        assert_eq!(shown_name("../x", &at("ab12.pdf")), "ab12.pdf");
    }
}
