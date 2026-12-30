//! Trên điện thoại app không chạy ngầm được lâu, nên lời nhắc được giao trước cho Android đặt giờ.
//!
//! Ở đây tính ra cả danh sách, còn `Reminders.kt` đặt giờ và hiện thẻ nhắc khi tới giờ. Mỗi lần giao là thay trọn lần
//! trước. App đang mở thì [`plan`] giao qua plugin `ring`. App đã tắt, hoặc còn chạy mà không còn màn nào, thì [`cold`]
//! tính ra, và `Widgets.kt` giao. Chữ, nút của thông báo và tấm nhắc ở đáy màn hình nằm ở `widget/card.rs`.

use blitz_core::t;
use crate::home::Home;
use crate::widget::bridge;
use crate::{Shell, lock};
use blitz_core::act::Action;
use blitz_core::remind::{self, Reminder, What};
use blitz_core::time::DAY_MS;
use blitz_core::wire::{Go, Oops};
use blitz_core::{Id, Millis};
use serde::de::IgnoredAny;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::plugin::{PluginHandle, TauriPlugin};
use tauri::{Manager, Wry};
use tauri_plugin_notification::{NotificationExt, PermissionState};

/// Giao trước bao nhiêu ngày, và tối đa bao nhiêu lời nhắc. Mở app lần nào thì giao lại lần đó.
const AHEAD: i64 = 14 * DAY_MS;
const MOST: usize = 120;

/// Những lời nhắc Android đang giữ, để lần sau biết thẻ nào đã hiện lúc app đang tắt.
const GIVEN: &str = "given";

/// Có thay đổi thì đợi chừng này rồi mới giao.
const SOON: Duration = Duration::from_secs(1);
/// Thay đổi chỉ ở Board thì đợi lâu hơn, xem [`plan_later`].
const LATER: Duration = Duration::from_secs(30);

static WAITING: AtomicBool = AtomicBool::new(false);
static DAWDLING: AtomicBool = AtomicBool::new(false);

/// Cửa sang `RingPlugin` trong `Reminders.kt`.
struct Ring(PluginHandle<Wry>);

/// Cũng cửa đó, cho [`crate::vault`]: nơi cần khóa không cầm app trong tay.
static VAULT: Mutex<Option<PluginHandle<Wry>>> = Mutex::new(None);

pub fn plugin() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("ring")
        .setup(|app, api| {
            let ring = api.register_android_plugin("app.blitzblitz", "RingPlugin")?;
            *lock(&VAULT) = Some(ring.clone());
            app.manage(Ring(ring));
            Ok(())
        })
        .build()
}

/// Danh sách giao cho Android.
#[derive(Debug, serde::Serialize)]
pub struct Bells {
    /// Hiện tấm nhắc đè lên màn hình, hay chỉ thông báo thường.
    full: bool,
    /// Tiếng nhắc người dùng chọn, cùng tiếng với bản máy tính.
    tune: blitz_core::model::Bell,
    /// Tên kênh thông báo trong Cài đặt của Android, và của kênh không kêu.
    channel: &'static str,
    quiet: &'static str,
    set: Vec<Bell>,
}

#[derive(Debug, serde::Serialize)]
struct Bell {
    title: String,
    body: String,
    at: Millis,
    what: What,
    id: Id,
    /// Mở app ở đâu khi không có tấm nhắc.
    go: Go,
    /// Tới trong giờ im lặng: hiện mà không kêu, không rung.
    silent: bool,
}

/// Giao lại toàn bộ lời nhắc sắp tới, và vẽ lại các widget. Đổi liên tục thì gom lại, mỗi [`SOON`] chỉ giao một lần.
pub fn plan(shell: &Shell) {
    plan_in(shell, SOON, &WAITING);
}

/// Như [`plan`], cho thay đổi chỉ ở Board. Board không có lời nhắc nào, chỉ widget Board cần vẽ lại, mà rời app thì widget
/// cũng đã được vẽ lại ngay. Mỗi nét bút là một thay đổi, nên giao dồn dập là làm chậm máy đúng lúc người dùng đang vẽ.
pub fn plan_later(shell: &Shell) {
    plan_in(shell, LATER, &DAWDLING);
}

fn plan_in(shell: &Shell, wait: Duration, waiting: &'static AtomicBool) {
    if waiting.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = shell.app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(wait);
        waiting.store(false, Ordering::SeqCst);
        let shell = app.state::<Arc<Shell>>().inner().clone();
        // Không còn màn nào thì không gọi được `RingPlugin`. `Keep.kt` thấy có thay đổi sẽ hỏi lại, và nhận lời nhắc trong câu
        // trả lời, xem `widget/bridge.rs`.
        if is_closed(&shell) {
            return bridge::stir();
        }
        match note_shown(&shell) {
            // Vừa ghi thêm thì `change` đã gọi `plan` lần nữa, để lần đó giao.
            Ok(true) => return,
            Ok(false) => {}
            Err(e) => eprintln!("ghi lời nhắc đã hiện: {}", e.0),
        }
        if let Err(e) = give(&shell) {
            eprintln!("đặt giờ nhắc: {e}");
            // Màn chính có thể vừa bị hủy đúng lúc này.
            bridge::stir();
        }
    });
}

/// Tiến trình còn sống mà Android đã hủy màn chính, xem `window::on_run`.
pub fn is_closed(shell: &Shell) -> bool {
    shell.app.webview_windows().is_empty()
}

/// Ghi lại những thẻ Habit mà Android đã hiện từ lần giao trước. Trả về có ghi thêm gì không.
fn note_shown(shell: &Shell) -> Result<bool, Oops> {
    let shown = shown(&shell.home())?;
    Ok(!shell.change(|h| h.act(shown))?.touched.is_empty())
}

fn shown(home: &Home) -> Result<Action, Oops> {
    let now = home.clock().now;
    let given: Vec<Reminder> = home.store.get(GIVEN)?.unwrap_or_default();
    let past = given.into_iter().filter(|r| r.what == What::Habit && r.at <= now);
    Ok(Action::Many(past.map(|r| Action::Nudged { habit: r.id, at: r.at }).collect()))
}

/// Các lời nhắc sắp tới, cùng tên và câu trên thẻ.
fn coming(home: &Home) -> Vec<(Reminder, String, String)> {
    let (data, clock) = (home.data(), home.clock());
    let title = |r: &Reminder| match r.what {
        What::Task => data.tasks.get(&r.id).map(|t| (t.title.clone(), remind::words(&clock, t, r.at))),
        What::Habit => data.habits.get(&r.id).map(|h| (h.name.clone(), t!("Tới giờ của habit này rồi.").into())),
    };
    let all = remind::between(data, &clock, clock.now, clock.now + AHEAD);
    all.into_iter().filter_map(|r| title(&r).map(|(t, body)| (r, t, body))).take(MOST).collect()
}

/// Gói danh sách lại để giao. `seen` là người dùng sẽ thấy được thẻ, để lần sau biết thẻ nào đã hiện.
fn bells(home: &mut Home, coming: Vec<(Reminder, String, String)>, seen: bool) -> Result<Bells, Oops> {
    let given: Vec<&Reminder> = coming.iter().filter(|_| seen).map(|(r, ..)| r).collect();
    home.store.set(GIVEN, &given)?;
    let (data, clock) = (home.data(), home.clock());
    let set = coming
        .into_iter()
        .map(|(r, title, body)| {
            let go = match r.what {
                What::Task => Go::Task(r.id.clone()),
                What::Habit => Go::Habit(r.id.clone()),
            };
            let silent = remind::is_silent(data, &clock, &r);
            Bell { title, body, at: r.at, what: r.what, id: r.id, go, silent }
        })
        .collect();
    let prefs = data.prefs();
    Ok(Bells { full: prefs.card, tune: prefs.bell, channel: t!("Nhắc giờ"), quiet: t!("Nhắc giờ, không kêu"), set })
}

fn give(shell: &Shell) -> Result<(), Box<dyn std::error::Error>> {
    let coming = coming(&shell.home());
    let bell = shell.app.notification();
    // Hỏi quyền đúng lúc có lời nhắc đầu tiên, không hỏi ngay khi mở app. Chưa có quyền thì không thông báo nào hiện được.
    let allowed = |state| state == PermissionState::Granted;
    let seen = !coming.is_empty() && (allowed(bell.permission_state()?) || allowed(bell.request_permission()?));
    let bells = bells(&mut shell.home(), coming, seen)?;
    let cover = bells.full && !bells.set.is_empty();
    shell.app.state::<Ring>().0.run_mobile_plugin::<IgnoredAny>("set", bells)?;
    if cover {
        allow(shell, false)?;
    }
    Ok(())
}

/// Xin các quyền để tấm nhắc hiện được ở màn hình chính và trên màn hình khóa, xem `Reminders.kt`. App tự hỏi đúng một
/// lần; `asked` là người dùng bấm "Cấp quyền" trong Cài đặt, khi đó mở thẳng trang của Android.
pub fn allow(shell: &Shell, asked: bool) -> Result<(), Oops> {
    let words = serde_json::json!({
        "asked": asked,
        "title": t!("Cho thẻ nhắc hiện ở màn hình chính"),
        "text": t!("Tới giờ, thẻ nhắc trượt lên khi máy đang khóa, tắt màn hình hay ở màn hình chính. Đang dùng app khác thì chỉ có thông báo. Android cần bạn bật quyền cho BlitzBlitz ở trang sắp mở."),
        "yes": t!("Mở cài đặt"),
        "no": t!("Để sau"),
    });
    let ring = shell.app.state::<Ring>();
    ring.0.run_mobile_plugin::<IgnoredAny>("allow", words).map_err(|e| Oops(e.to_string()))?;
    Ok(())
}

/// Mở trang của Android để app chạy không giới hạn pin, xem `Keep.kt`.
pub fn power(shell: &Shell) -> Result<(), Oops> {
    let ring = shell.app.state::<Ring>();
    ring.0.run_mobile_plugin::<IgnoredAny>("power", ()).map_err(|e| Oops(e.to_string()))?;
    Ok(())
}

/// Mở một link bằng app khác của máy. Gọi được từ luồng chính của Android, nên không đợi trả lời.
pub fn open_web(app: &tauri::AppHandle, address: &str) {
    let (app, words) = (app.clone(), serde_json::json!({ "address": address }));
    std::thread::spawn(move || {
        if let Err(e) = app.state::<Ring>().0.run_mobile_plugin::<IgnoredAny>("openWeb", words) {
            eprintln!("mở link: {e}");
        }
    });
}

/// Lưu ảnh PNG ở `path` vào thư viện ảnh của máy, xem `Pictures.kt`. Đợi tới khi lưu xong.
pub fn picture(shell: &Shell, path: &Path, name: &str) -> Result<(), Oops> {
    #[derive(serde::Deserialize)]
    struct Told {
        able: bool,
    }
    let words = serde_json::json!({ "path": path, "name": name });
    let told: Told = shell.app.state::<Ring>().0.run_mobile_plugin("picture", words).map_err(|e| {
        eprintln!("lưu ảnh: {e}");
        Oops(t!("Không lưu được ảnh vào thư viện ảnh. Bạn xem máy còn chỗ trống không rồi thử lại nhé.").into())
    })?;
    if told.able { Ok(()) } else { Err(Oops(t!("Máy này cần Android 10 trở lên mới lưu được ảnh vào thư viện ảnh.").into())) }
}

/// Báo cho `Icons.kt` icon người dùng muốn. Cũng gọi được từ luồng chính, nên không đợi trả lời.
pub fn icon(app: &tauri::AppHandle, code: &str) {
    let (app, words) = (app.clone(), serde_json::json!({ "code": code }));
    std::thread::spawn(move || {
        if let Err(e) = app.state::<Ring>().0.run_mobile_plugin::<IgnoredAny>("icon", words) {
            eprintln!("đổi icon: {e}");
        }
    });
}

/// Máy đang dùng mạng tính tiền theo dung lượng, xem `Updates.kt`. Android không trả lời thì coi như có.
pub fn is_metered(shell: &Shell) -> bool {
    #[derive(serde::Deserialize)]
    struct Net {
        metered: bool,
    }
    let ring = shell.app.state::<Ring>();
    ring.0.run_mobile_plugin::<Net>("metered", ()).map_or(true, |net| net.metered)
}

/// Nhờ Android cài bản mới từ file này. Cài được thì Android tắt app ngay tại đây, nên hàm chỉ trả về khi chưa cài được. Người dùng
/// tự bỏ ngang thì không phải lỗi.
pub fn install(shell: &Shell, file: &Path) -> Result<(), Oops> {
    #[derive(serde::Deserialize)]
    struct End {
        end: String,
        why: Option<String>,
    }
    let ring = shell.app.state::<Ring>();
    let words = serde_json::json!({ "file": file });
    let End { end, why } = ring.0.run_mobile_plugin("install", words).map_err(|e| Oops(e.to_string()))?;
    match end.as_str() {
        "stopped" => Ok(()),
        "denied" => Err(Oops(t!("Android chưa cho BlitzBlitz cài ứng dụng. Bấm Cập nhật lần nữa rồi bật quyền đó nhé.").into())),
        _ => {
            let why = why.unwrap_or_default();
            Err(Oops(t!("Android chưa cài được bản mới: {why}", why)))
        }
    }
}

/// Hỏi `Vault.kt`. Lỗi trả về không bao giờ kèm khóa.
fn ask_vault<T: serde::de::DeserializeOwned>(command: &str, words: serde_json::Value) -> Result<T, String> {
    let vault = lock(&VAULT).clone().ok_or("app chưa mở xong")?;
    vault.run_mobile_plugin(command, words).map_err(|e| e.to_string())
}

pub fn secret(name: &str) -> Result<Option<String>, String> {
    #[derive(serde::Deserialize)]
    struct Kept {
        secret: Option<String>,
    }
    ask_vault::<Kept>("secretGet", serde_json::json!({ "name": name })).map(|k| k.secret)
}

/// Khóa trống là bỏ khóa đang có.
pub fn keep_secret(name: &str, secret: &str) -> Result<(), String> {
    ask_vault::<IgnoredAny>("secretSet", serde_json::json!({ "name": name, "secret": secret })).map(|_| ())
}

/// Danh sách mới ngay sau khi tấm nhắc được trả lời lúc app đang mở, để bên hỏi giao luôn, khỏi đợi [`plan`].
pub fn live(shell: &Shell, allowed: bool) -> Result<Bells, Oops> {
    let coming = coming(&shell.home());
    bells(&mut shell.home(), coming, allowed)
}

/// Lời nhắc sau khi widget hay thẻ nhắc chạy mà app đang tắt. `allowed` là app được hiện thông báo, `lost` là Android vừa
/// khởi động lại nên đã quên mọi giờ hẹn. `None` là không có gì phải đặt lại.
pub fn cold(home: &mut Home, allowed: bool, lost: bool) -> Result<Option<Bells>, Oops> {
    let shown = shown(home)?;
    home.act(shown)?;
    let clock = home.clock();
    let given: Vec<Reminder> = home.store.get(GIVEN)?.unwrap_or_default();
    let left: Vec<Reminder> = given.into_iter().filter(|r| r.at > clock.now).collect();
    let coming = if allowed { coming(home) } else { Vec::new() };
    if !lost && coming.iter().map(|(r, ..)| r).eq(&left) {
        return Ok(None);
    }
    bells(home, coming, true).map(Some)
}
