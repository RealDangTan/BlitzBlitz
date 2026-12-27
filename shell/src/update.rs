//! App tự cập nhật: hỏi trang Release trên GitHub, tải sẵn file cài, và cài khi người dùng bấm. Tin về bản mới và chữ ký của nó
//! nằm ở `blitz_ai::update`.
//!
//! App không bao giờ tự cài: lúc cài thì app phải tắt, và tắt sai lúc là lỡ một lời nhắc.
//!
//! Bản thử (`BLITZ_DATA`) không tự hỏi. Muốn thử cả phần này thì đặt thêm `BLITZ_UPDATE` là địa chỉ của một thư mục web có
//! `ban-moi.json` và các file cài; chữ ký vẫn phải là chữ ký thật.

use crate::commands::{Me, away};
use crate::{Shell, commands, lock, sandbox};
use blitz_ai::update::{Release, Source, tidy};
use blitz_core::t;
use blitz_core::wire::{Event, Fresh, Oops, Stage, Update};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::Manager;

/// Bao lâu thì tự hỏi lại một lần. Hỏi hỏng, như lúc mất mạng, thì nhịp dọn dẹp kế tiếp hỏi lại.
const EVERY: Duration = Duration::from_secs(6 * 3600);

#[derive(Default)]
pub struct Updates {
    state: Mutex<Update>,
    found: Mutex<Option<Release>>,
    /// Hỏi, tải và cài chạy lần lượt.
    turn: Mutex<()>,
    asked: Mutex<Option<Instant>>,
}

impl Updates {
    pub fn new(now: String) -> Updates {
        Updates { state: Mutex::new(Update { now, by_hand: is_loose(), ..Update::default() }), ..Updates::default() }
    }

    pub fn state(&self) -> Update {
        lock(&self.state).clone()
    }
}

/// Bản `BlitzBlitz.exe` chạy thẳng: không nằm cạnh trình gỡ của bộ cài, nên bộ cài sẽ đặt bản mới ở chỗ khác.
fn is_loose() -> bool {
    cfg!(desktop) && !std::env::current_exe().is_ok_and(|exe| exe.with_file_name("uninstall.exe").is_file())
}

fn set(shell: &Shell, f: impl FnOnce(&mut Update)) {
    let now = {
        let mut state = lock(&shell.updates.state);
        let old = state.clone();
        f(&mut state);
        if *state == old {
            return;
        }
        state.clone()
    };
    shell.tell_main(Event::Update(Box::new(now)));
}

fn dir(shell: &Shell) -> PathBuf {
    shell.places.cache.join("update")
}

fn other_source() -> Option<String> {
    std::env::var("BLITZ_UPDATE").ok().filter(|v| !v.is_empty())
}

/// Tự hỏi, nếu đã tới lúc. Gọi từ nhịp dọn dẹp mỗi giờ, nên không bắt ai đợi.
pub fn look(shell: &Shell) {
    if sandbox().is_some() && other_source().is_none() {
        return;
    }
    // Không còn màn nào thì không hỏi được Android đang dùng mạng gì.
    #[cfg(target_os = "android")]
    if crate::phone::is_closed(shell) {
        return;
    }
    {
        let mut asked = lock(&shell.updates.asked);
        if asked.is_some_and(|at| at.elapsed() < EVERY) {
            return;
        }
        *asked = Some(Instant::now());
    }
    let shell = shell.app.state::<Arc<Shell>>().inner().clone();
    std::thread::spawn(move || {
        let _turn = lock(&shell.updates.turn);
        if let Err(e) = find(&shell) {
            eprintln!("tìm bản mới: {}", e.0);
            *lock(&shell.updates.asked) = None;
        }
    });
}

/// Hỏi có bản mới không, rồi tải luôn nếu được phép.
fn find(shell: &Shell) -> Result<(), Oops> {
    let before = shell.updates.state();
    if before.fresh.is_none() {
        set(shell, |u| u.stage = Stage::Asking);
    }
    let source = other_source().map_or_else(Source::default, |base| Source::at(&base));
    let found = source.newer(&before.now).inspect_err(|_| set(shell, |u| u.stage = before.stage))?;
    tidy(&dir(shell), found.as_ref());
    lock(&shell.updates.found).clone_from(&found);
    let Some(release) = found else {
        set(shell, |u| (u.fresh, u.stage) = (None, Stage::Idle));
        return Ok(());
    };
    let ready = !before.by_hand && release.is_in(&dir(shell));
    let get = !before.by_hand && !ready && shell.home().local.auto_update && !is_metered(shell);
    let fresh = Fresh {
        version: release.version.clone(),
        notes: release.notes.clone(),
        bytes: release.bytes(),
        page: release.page.clone(),
    };
    set(shell, |u| {
        // Người dùng gác lại bản trước chứ chưa thấy bản này.
        u.later &= u.fresh.as_ref().is_some_and(|old| old.version == fresh.version);
        u.fresh = Some(fresh);
        u.stage = match (ready, get) {
            (true, _) => Stage::Ready,
            (_, true) => Stage::Getting(0),
            _ => Stage::Found,
        };
    });
    if get { download(shell, &release) } else { Ok(()) }
}

fn download(shell: &Shell, release: &Release) -> Result<(), Oops> {
    let done = release.download(&dir(shell), &mut |part| set(shell, |u| u.stage = Stage::Getting(part)));
    set(shell, |u| u.stage = if done.is_ok() { Stage::Ready } else { Stage::Found });
    done
}

/// Điện thoại đang dùng mạng tính tiền theo dung lượng. Không hỏi được thì coi như có.
fn is_metered(_shell: &Shell) -> bool {
    #[cfg(target_os = "android")]
    return crate::phone::is_metered(_shell);
    #[cfg(not(target_os = "android"))]
    false
}

/// "Kiểm tra" trong Cài đặt. Trả về có bản mới hay không.
#[tauri::command]
pub async fn update_check(shell: Me<'_>) -> Result<bool, Oops> {
    let me = shell.inner().clone();
    away(move || {
        let _turn = lock(&me.updates.turn);
        find(&me)?;
        Ok(me.updates.state().fresh.is_some())
    })
    .await
}

/// "Để sau" trên thẻ báo.
#[tauri::command]
pub fn update_later(shell: Me<'_>) {
    set(&shell, |u| u.later = true);
}

/// "Cập nhật": tải nốt nếu chưa có, sao lưu, rồi cài. Đang tự tải dở thì đợi nó xong.
#[tauri::command]
pub async fn update_go(shell: Me<'_>) -> Result<(), Oops> {
    let me = shell.inner().clone();
    away(move || {
        set(&me, |u| (u.asked, u.later) = (!u.by_hand, false));
        let _turn = lock(&me.updates.turn);
        let done = go(&me);
        set(&me, |u| u.asked = false);
        done
    })
    .await
}

fn go(shell: &Shell) -> Result<(), Oops> {
    let found = lock(&shell.updates.found).clone();
    let release = found.ok_or_else(|| Oops(t!("Bạn đang dùng bản mới nhất.").into()))?;
    if shell.updates.state().by_hand {
        return Ok(blitz_files::open_web(&release.page)?);
    }
    // Soát lại băm ngay trước khi cài: file có thể đã nằm đây nhiều ngày.
    if !release.is_in(&dir(shell)) {
        download(shell, &release)?;
    }
    set(shell, |u| u.stage = Stage::Installing);
    let done = save(shell).and_then(|()| install(shell, &release.file(&dir(shell))));
    // Trên máy tính, bộ cài đã chạy thì app đang tắt.
    if done.is_err() || cfg!(target_os = "android") {
        set(shell, |u| u.stage = Stage::Ready);
    }
    done
}

/// Bản mới có thể đổi cách lưu dữ liệu, nên phải có một bản sao lưu của lúc này đã. Ổ mà người dùng chọn để sao lưu đang rút ra
/// thì cất cạnh dữ liệu.
fn save(shell: &Shell) -> Result<(), Oops> {
    if let Err(e) = commands::make_backup(shell) {
        eprintln!("sao lưu trước khi cập nhật: {}", e.0);
        blitz_store::backup(&shell.places.data, &shell.places.data.join("backups"), crate::home::now())?;
    }
    Ok(())
}

/// Bộ cài chạy với một cửa sổ nhỏ, không hỏi gì, không đặt lại lối tắt, rồi tự mở app.
#[cfg(desktop)]
fn install(shell: &Shell, file: &Path) -> Result<(), Oops> {
    let ran = std::process::Command::new(file).args(["/P", "/UPDATE", "/R"]).spawn();
    ran.map_err(|e| Oops(t!("Windows chưa cho chạy bộ cài: {e}", e)))?;
    shell.app.exit(0);
    Ok(())
}

#[cfg(target_os = "android")]
fn install(shell: &Shell, file: &Path) -> Result<(), Oops> {
    crate::phone::install(shell, file)
}
