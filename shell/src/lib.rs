//! Vỏ Tauri: mở cửa sổ, giữ dữ liệu, và nối giao diện với các crate làm việc thật.
//!
//! - [`home`]: dữ liệu đang mở
//! - [`commands`]: lệnh giao diện gọi được
//! - [`scheme`]: ảnh và file cho thẻ `<img>`, `<video>`
//! - [`tick`]: nhắc giờ, Pomodoro, sang ngày mới, sao lưu
//! - [`peer`]: nối đồng bộ với dữ liệu
//! - [`brain`]: AI và giọng nói
//! - [`vault`]: khóa API và mã truy cập
//! - [`badge`]: icon của app
//! - [`update`]: tìm, tải và cài bản mới
//! - [`words`]: lấy sẵn từ mới cho Flashcard
//! - chỉ trên máy tính: [`desk`] (lớp trong suốt trên desktop), [`tray`], [`keys`], [`music`] (app nghe nhạc của máy), [`codes`] (mã xác thực hai lớp), [`door`] (cửa MCP cho hệ
//!   thống khác gọi vào)
//! - chỉ trên Android: [`phone`] (lời nhắc đặt giờ trước), [`night`] (đồng bộ khi app đã đóng), [`widget`] (widget ở màn hình chính và thẻ nhắc phủ màn hình)

mod badge;
mod brain;
mod commands;
mod home;
mod peer;
mod scheme;
mod tick;
mod update;
mod vault;
mod window;
mod words;

#[cfg(desktop)]
mod codes;
#[cfg(desktop)]
#[cfg_attr(target_os = "linux", path = "desk_off.rs")]
mod desk;
#[cfg(desktop)]
mod door;
#[cfg(desktop)]
#[cfg_attr(not(windows), path = "drag_off.rs")]
mod drag;
#[cfg(desktop)]
mod keys;
#[cfg(desktop)]
#[cfg_attr(not(windows), path = "music_off.rs")]
mod music;
#[cfg(desktop)]
mod tray;

#[cfg(target_os = "android")]
mod night;
#[cfg(target_os = "android")]
mod phone;
// Phần vẽ không cần Android, nên test của nó chạy trên PC.
#[cfg(any(target_os = "android", test))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod widget;

#[cfg(any(windows, target_os = "macos"))]
use blitz_core::t;
use blitz_core::Id;
use blitz_core::remind::Reminder;
use blitz_core::wire::{DeviceInfo, Done, Event, Go, Oops, SyncState};
use home::Home;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::webview::{PermissionKind, PermissionResponse};
use tauri::{AppHandle, Emitter, Manager};

/// Các thư mục của app trên máy này.
pub struct Places {
    pub data: PathBuf,
    /// Xóa lúc nào cũng được.
    pub cache: PathBuf,
}

/// Một file đang được kéo vào Linked folder, chưa chép xong.
pub struct Import {
    pub project: Id,
    pub file: PathBuf,
}

pub struct Shell {
    pub app: AppHandle,
    pub places: Places,
    home: Mutex<Home>,
    pub sync: Mutex<Option<blitz_sync::Handle>>,
    pub sync_state: Mutex<SyncState>,
    pub room: Mutex<(Vec<DeviceInfo>, blitz_sync::Used)>,
    pub watcher: Mutex<Option<blitz_files::Watcher>>,
    pub imports: Mutex<HashMap<String, Import>>,
    /// Lời nhắc đang chờ người dùng trả lời.
    pub due: Mutex<Vec<Reminder>>,
    /// Nơi cần mở ngay khi cửa sổ chính sẵn sàng.
    pub go: Mutex<Option<Go>>,
    pub brain: brain::Brain,
    pub updates: update::Updates,
    pub words: words::Words,
    /// Mã icon app đang hiện. `None` là app vừa mở, chưa xem tới.
    pub badge: Mutex<Option<String>>,
    #[cfg(desktop)]
    pub worn: Mutex<badge::Worn>,
    #[cfg(desktop)]
    pub door: door::Doorway,
    #[cfg(desktop)]
    pub desks: desk::Desks,
    #[cfg(desktop)]
    pub hidden: Mutex<Option<std::time::Instant>>,
}

/// Khóa một Mutex. Luồng khác từng chết giữa chừng cũng không làm app đứng theo.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shell {
    pub fn home(&self) -> MutexGuard<'_, Home> {
        lock(&self.home)
    }

    /// Báo cho mọi cửa sổ.
    pub fn tell(&self, event: Event) {
        let _ = self.app.emit("blitz", event);
    }

    /// Báo cho đúng một cửa sổ.
    pub fn tell_to(&self, window: &str, event: Event) {
        let _ = self.app.emit_to(window, "blitz", event);
    }

    /// Báo cho cửa sổ chính. Trên điện thoại chỉ có nó, mà tên thì đổi theo từng lần mở, nên cứ báo chung.
    pub fn tell_main(&self, event: Event) {
        #[cfg(desktop)]
        self.tell_to(window::MAIN, event);
        #[cfg(mobile)]
        self.tell(event);
    }

    /// Đổi dữ liệu rồi báo cho mọi nơi cần biết.
    pub fn change(&self, f: impl FnOnce(&mut Home) -> Result<Done, Oops>) -> Result<Done, Oops> {
        let done = f(&mut self.home())?;
        self.changed(&done);
        Ok(done)
    }

    pub fn changed(&self, done: &Done) {
        if done.touched.is_empty() {
            return;
        }
        if done.touched.iter().any(|t| t.kind == blitz_core::Kind::Prefs) {
            self.look();
        }
        // Trả lại icon đang dùng, ở máy này hay máy khác, thì app về icon gốc.
        if done.touched.iter().any(|t| t.kind == blitz_core::Kind::Decor) {
            badge::set(self);
        }
        self.tell(Event::Changed { rev: done.rev, touched: done.touched.clone() });
        if let Some(sync) = lock(&self.sync).as_ref() {
            sync.nudge();
        }
        #[cfg(target_os = "android")]
        {
            use blitz_core::Kind;
            let only_boards = done.touched.iter().all(|t| matches!(t.kind, Kind::Board | Kind::BoardItem | Kind::BoardFolder));
            if only_boards { phone::plan_later(self) } else { phone::plan(self) }
        }
    }

    /// Phần nằm ngoài trang cũng theo cài đặt: thanh tiêu đề và hộp thoại của Windows sáng hay tối, menu ở khay
    /// theo ngôn ngữ. Trên điện thoại thì `look.js` lo thanh trạng thái.
    pub fn look(&self) {
        #[cfg(desktop)]
        {
            let theme = self.home().data().prefs().theme;
            self.app.set_theme(match theme {
                blitz_core::Theme::Auto => None,
                blitz_core::Theme::Light => Some(tauri::Theme::Light),
                blitz_core::Theme::Dark => Some(tauri::Theme::Dark),
            });
            if let Err(e) = tray::rename(&self.app) {
                eprintln!("menu khay: {e}");
            }
        }
    }

    pub fn backup_dir(&self) -> PathBuf {
        let home = self.home();
        match home.local.backup_dir.trim() {
            "" => self.places.data.join("backups"),
            dir => dir.into(),
        }
    }

    /// Theo dõi đúng những Linked folder đang nối trên máy này.
    pub fn watch(&self) {
        let folders = self.home().paths.iter().map(|(id, p)| (id.clone(), p.into())).collect();
        if let Some(w) = lock(&self.watcher).as_ref() {
            w.set(folders);
        }
    }
}

/// Thư mục dữ liệu riêng cho lúc thử, để không đụng vào dữ liệu thật.
pub fn sandbox() -> Option<PathBuf> {
    std::env::var_os("BLITZ_DATA").filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn places(app: &AppHandle) -> tauri::Result<Places> {
    if let Some(dir) = sandbox() {
        return Ok(Places { cache: dir.join("cache"), data: dir });
    }
    Ok(Places { data: app.path().app_data_dir()?, cache: app.path().app_cache_dir()? })
}

fn start(app: &AppHandle) -> Result<Arc<Shell>, Box<dyn std::error::Error>> {
    let places = places(app)?;
    std::fs::create_dir_all(&places.data)?;
    std::fs::create_dir_all(&places.cache)?;
    // Widget có thể đang mở cùng dữ liệu này: đợi nó xong, và từ đây nó đi qua Shell.
    #[cfg(target_os = "android")]
    let mut live = lock(&widget::bridge::LIVE);
    #[cfg(target_os = "android")]
    if let Some(night) = live.night.take() {
        night.stop();
    }
    let home = Home::open(&places.data, &places.data.join("backups"))?;
    let shell = Arc::new_cyclic(|me: &std::sync::Weak<Shell>| {
        let me = me.clone();
        let watcher = blitz_files::Watcher::new(move |id| {
            if let Some(shell) = me.upgrade() {
                shell.tell(Event::Folder(id));
            }
        });
        Shell {
            app: app.clone(),
            brain: brain::Brain::new(&places),
            places,
            home: Mutex::new(home),
            sync: Mutex::default(),
            sync_state: Mutex::default(),
            room: Mutex::default(),
            watcher: Mutex::new(watcher.ok()),
            imports: Mutex::default(),
            due: Mutex::default(),
            go: Mutex::default(),
            updates: update::Updates::new(app.package_info().version.to_string()),
            words: words::Words::default(),
            badge: Mutex::default(),
            #[cfg(desktop)]
            worn: Mutex::default(),
            #[cfg(desktop)]
            door: door::Doorway::default(),
            #[cfg(desktop)]
            desks: desk::Desks::default(),
            #[cfg(desktop)]
            hidden: Mutex::default(),
        }
    });
    #[cfg(target_os = "android")]
    {
        live.shell = Arc::downgrade(&shell);
    }
    shell.watch();
    Ok(shell)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    blitz_core::lang::load(include_str!("../../core/src/en.tsv"));
    let builder = tauri::Builder::default();

    #[cfg(desktop)]
    let builder = {
        // Bản thử có dữ liệu riêng nên chạy song song với app thật được.
        let builder = match sandbox() {
            Some(_) => builder,
            None => builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
                window::open_soon(app.state::<Arc<Shell>>().inner().clone(), None);
            })),
        };
        builder
            .plugin(tauri_plugin_global_shortcut::Builder::new().build())
            .plugin(tauri_plugin_autostart::Builder::new().arg("--tray").build())
    };
    #[cfg(target_os = "android")]
    let builder = builder.plugin(tauri_plugin_notification::init()).plugin(phone::plugin());

    let app = builder
        // Người dùng đã bấm nút micro trong app rồi, trình duyệt khỏi hỏi lại. Windows vẫn có công tắc quyền riêng của nó, còn
        // Android vẫn hỏi người dùng ở lần đầu.
        .on_permission_request(|_, kind| match kind {
            PermissionKind::Microphone => PermissionResponse::Allow,
            _ => PermissionResponse::Default,
        })
        .register_asynchronous_uri_scheme_protocol("blitz", |ctx, request, answer| {
            let shell = ctx.app_handle().state::<Arc<Shell>>().inner().clone();
            std::thread::spawn(move || answer.respond(scheme::serve(&shell, &request)));
        })
        .invoke_handler(tauri::generate_handler![
            commands::open,
            commands::act,
            commands::undo,
            commands::set_local,
            commands::chats,
            commands::chat_keep,
            commands::chat_forget,
            commands::roots,
            commands::dirs,
            commands::link,
            commands::tree,
            commands::read_text,
            commands::open_file,
            commands::reveal_file,
            commands::import_start,
            commands::import_piece,
            commands::import_end,
            commands::media_add,
            #[cfg(target_os = "android")]
            commands::picture_save,
            commands::open_media,
            brain::ai_state,
            brain::ai_login,
            brain::api_key,
            brain::api_models,
            brain::link_read,
            brain::link_forget,
            #[cfg(desktop)]
            brain::door,
            #[cfg(desktop)]
            brain::door_words,
            #[cfg(desktop)]
            brain::door_renew,
            brain::ai_chat,
            brain::ai_draft,
            brain::ai_myself,
            brain::ai_stop,
            brain::ai_traces,
            brain::quick,
            brain::spoken,
            brain::voice_pack,
            brain::voice_get,
            brain::voice_stop,
            brain::voice_remove,
            brain::voice_hear,
            brain::voice_quiet,
            peer::pairing,
            peer::pair_first,
            peer::pair_code,
            peer::pair_join,
            peer::pair_rename,
            peer::pair_remove,
            peer::sync_now,
            commands::backup_now,
            commands::backups,
            commands::restore,
            commands::open_backups,
            window::win,
            window::open_main,
            window::desk,
            window::hit,
            window::bar,
            window::focus,
            window::card,
            window::give_back,
            window::idle,
            window::song,
            window::dial,
            window::drag_out,
            #[cfg(desktop)]
            codes::otp_add,
            #[cfg(desktop)]
            codes::otp_photo,
            #[cfg(desktop)]
            codes::otp_code,
            #[cfg(desktop)]
            codes::otp_remove,
            #[cfg(desktop)]
            codes::otp_export,
            commands::due,
            commands::due_close,
            commands::habit_later,
            commands::ring_allow,
            commands::power_allow,
            update::update_check,
            update::update_later,
            update::update_go,
        ])
        .setup(|app| {
            let shell = start(app.handle())?;
            app.manage(shell.clone());
            shell.look();
            window::first(&shell)?;
            #[cfg(desktop)]
            {
                tray::build(&shell)?;
                keys::set(&shell);
                keys::boot(&shell);
                desk::start(shell.clone());
                door::set(&shell);
            }
            badge::set(&shell);
            peer::start(&shell);
            #[cfg(target_os = "android")]
            phone::plan(&shell);
            tick::start(shell);
            Ok(())
        })
        .build(tauri::generate_context!());

    match app {
        Ok(app) => app.run(window::on_run),
        Err(e) => fatal(&e.to_string()),
    }
}

/// App không mở nổi thì phải nói ra, chứ không được tắt im lặng.
fn fatal(why: &str) {
    eprintln!("{why}");
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (text, title) = (wide(&t!("BlitzBlitz chưa mở được.\n\n{why}", why)), wide("BlitzBlitz"));
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
    }
    #[cfg(target_os = "macos")]
    {
        // Lời báo đi vào như một tham số, nên chữ trong đó không chạy thành lệnh được.
        let script = ["on run argv", "display alert \"BlitzBlitz\" message (item 1 of argv) as critical", "end run"];
        let mut say = std::process::Command::new("/usr/bin/osascript");
        script.iter().for_each(|line| {
            say.args(["-e", line]);
        });
        let _ = say.arg(t!("BlitzBlitz chưa mở được.\n\n{why}", why)).status();
    }
    std::process::exit(1);
}
