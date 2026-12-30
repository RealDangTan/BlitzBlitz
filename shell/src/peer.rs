//! Đồng bộ: nối [`blitz_sync`] với dữ liệu đang mở, và các lệnh ghép máy.

use blitz_core::t;
use blitz_core::{Id, Kind};
use crate::commands::{Me, away};
use crate::home::Home;
use crate::{Shell, lock};
use blitz_core::cloud::Gate;
use blitz_core::ledger::{Change, Stamp, Stored};
use blitz_core::wire::{DeviceInfo, Done, Event, Oops, PairCode, Pairing, SyncState};
use blitz_sync::{Client, Config, Handle, Local, MediaList, News};
use std::sync::{Arc, MutexGuard, Weak};
use std::time::Duration;

/// Có khóa bí mật bên trong. Khóa bắt đầu bằng `sync` thì không bị một lần lấy lại bản sao lưu ghi đè.
pub const CONFIG: &str = "sync.config";
const ROOM: &str = "sync.room";

/// Nơi đang giữ dữ liệu: app đang mở, hoặc phần chạy nền trên Android khi app đã đóng (`night.rs`).
pub trait Host: Send + Sync + 'static {
    fn home(&self) -> MutexGuard<'_, Home>;

    /// Dữ liệu vừa đổi vì máy khác.
    fn changed(&self, done: &Done);

    fn news(&self, news: News);
}

struct Peer<H>(Weak<H>);

impl<H: Host> Peer<H> {
    fn host(&self) -> Result<Arc<H>, Oops> {
        self.0.upgrade().ok_or_else(|| Oops(t!("App đang tắt.").into()))
    }
}

impl<H: Host> Local for Peer<H> {
    fn place(&self) -> Result<(String, i64), Oops> {
        let host = self.host()?;
        let home = host.home();
        Ok((home.store.get(ROOM)?.unwrap_or_default(), home.store.seq()?))
    }

    fn joined(&self, room: &str) -> Result<(), Oops> {
        Ok(self.host()?.home().store.set(ROOM, room)?)
    }

    fn receive(&self, changes: Vec<Change>, seq: i64) -> Result<(), Oops> {
        let host = self.host()?;
        let done = host.home().receive(changes, seq)?;
        host.changed(&done);
        Ok(())
    }

    fn outbox(&self, limit: usize) -> Result<Vec<Change>, Oops> {
        self.host()?.home().outbox(limit)
    }

    fn mark_sent(&self, stamps: &[Stamp]) -> Result<(), Oops> {
        Ok(self.host()?.home().store.mark_sent(stamps)?)
    }

    fn everything(&self) -> Result<Vec<Stored>, Oops> {
        let host = self.host()?;
        let done = host.home().settle_lang()?;
        if let Some(done) = done {
            host.changed(&done);
        }
        let all = host.home().everything();
        Ok(all)
    }

    fn media(&self) -> Result<MediaList, Oops> {
        let host = self.host()?;
        let home = host.home();
        let mut list = MediaList::default();
        let gate = Gate::new(home.ledger());
        for m in home.data().media.values() {
            if m.created.is_none() {
                list.gone.push(m.id.clone());
            } else if gate.open(Kind::Media, &m.id) || home.store.media_path(&m.id).is_none() {
                // Ảnh chỉ dùng ở thứ không lên cloud thì ở lại máy. Ảnh máy này chưa có thì vẫn hỏi, vì chỉ là tải về.
                list.keep.push(m.id.clone());
            }
        }
        Ok(list)
    }

    fn media_has(&self, id: &str) -> bool {
        self.host().is_ok_and(|h| h.home().store.media_path(id).is_some())
    }

    fn media_get(&self, id: &str) -> Result<Option<Vec<u8>>, Oops> {
        Ok(self.host()?.home().store.media_get(id)?)
    }

    fn media_put(&self, id: &str, bytes: Vec<u8>) -> Result<(), Oops> {
        let host = self.host()?;
        let home = host.home();
        let ext = home.data().media.get(id).map(|m| ext(&m.mime, &m.name)).unwrap_or_default();
        if home.store.media_put(&bytes, &ext)? != id {
            return Err(Oops(t!("Ảnh tải về không khớp với bản gốc.").into()));
        }
        Ok(())
    }

    fn news(&self, news: News) {
        if let Ok(host) = self.host() {
            host.news(news);
        }
    }
}

impl Host for Shell {
    fn home(&self) -> MutexGuard<'_, Home> {
        Shell::home(self)
    }

    fn changed(&self, done: &Done) {
        Shell::changed(self, done);
    }

    fn news(&self, news: News) {
        match news {
            News::State(state) => set_state(self, state),
            News::Room { devices, used } => {
                *lock(&self.room) = (devices, used);
                self.tell(Event::Sync(lock(&self.sync_state).clone()));
            }
            News::Media(id) => {
                // Ảnh vừa về tới máy: báo như bản ghi của nó vừa đổi, để chỗ đang hiện ô trống vẽ lại.
                let done = Shell::home(self).again(Kind::Media, &id);
                self.tell(Event::Changed { rev: done.rev, touched: done.touched });
            }
            News::TooLong { .. } => set_state(
                self,
                SyncState::Failed(t!("Có một ghi chú quá dài nên chỉ nằm trên máy này. Bạn chia nó ra nhé.").into()),
            ),
            News::Removed => {
                forget(self);
                set_state(self, SyncState::Off);
            }
            // Bản đầu chưa vẽ con trỏ của máy khác.
            News::Live { .. } => {}
        }
    }
}

/// Đuôi file của thứ vừa tải về. Ảnh thì theo loại thật của nó, file khác thì theo tên lúc người dùng đưa vào.
fn ext(mime: &str, name: &str) -> String {
    match mime {
        "image/png" => "png".into(),
        "image/jpeg" => "jpg".into(),
        "image/webp" => "webp".into(),
        "image/gif" => "gif".into(),
        "image/bmp" => "bmp".into(),
        _ => name.rsplit_once('.').map(|(_, ext)| ext.trim().to_lowercase()).unwrap_or_default(),
    }
}

fn set_state(shell: &Shell, state: SyncState) {
    *lock(&shell.sync_state) = state.clone();
    shell.tell(Event::Sync(state));
}

fn config(shell: &Shell) -> Option<Config> {
    shell.home().store.get(CONFIG).ok().flatten()
}

/// Nối với phòng chung nếu máy này đã ghép. `None` là chưa ghép.
pub fn connect<H: Host>(host: &Arc<H>) -> Option<Handle> {
    let config: Config = host.home().store.get(CONFIG).ok().flatten()?;
    Some(Client::start(config, Peer(Arc::downgrade(host))))
}

/// Người dùng muốn máy này vẫn nối khi app đã đóng, và máy này có ai để nối.
#[cfg(target_os = "android")]
pub fn nonstop(home: &Home) -> bool {
    home.local.nonstop && home.store.get::<Config>(CONFIG).ok().flatten().is_some()
}

/// Bắt đầu đồng bộ nếu máy này đã ghép.
pub fn start(shell: &Arc<Shell>) {
    let Some(handle) = connect(shell) else { return };
    let old = lock(&shell.sync).replace(handle);
    drop(old);
}

/// Dừng hẳn và đợi xong. Không gọi khi đang giữ khóa dữ liệu, cũng không gọi từ luồng đồng bộ.
fn stop(shell: &Shell) {
    let old = lock(&shell.sync).take();
    if let Some(handle) = old {
        handle.stop();
    }
}

/// Quên lần ghép này. Dữ liệu trên máy còn nguyên.
pub fn unpair(home: &Home) {
    let _ = home.store.remove(CONFIG);
    let _ = home.store.remove(ROOM);
    let _ = home.store.set_seq(0);
}

fn forget(shell: &Shell) {
    unpair(&shell.home());
    *lock(&shell.room) = Default::default();
}

fn begin(shell: &Arc<Shell>, config: Config) -> Result<(), Oops> {
    stop(shell);
    forget(shell);
    shell.home().store.set(CONFIG, &config)?;
    set_state(shell, SyncState::Working);
    start(shell);
    Ok(())
}

/// Tên và icon của máy này, để máy kia nhận ra.
fn me() -> (String, &'static str) {
    if cfg!(mobile) {
        return (t!("Điện thoại").into(), "smartphone");
    }
    let name = std::env::var("COMPUTERNAME").ok().filter(|n| !n.trim().is_empty());
    (name.unwrap_or_else(|| t!("Máy tính").into()), "monitor")
}

#[tauri::command]
pub fn pairing(shell: Me<'_>) -> Pairing {
    let Some(config) = config(&shell) else { return Pairing::default() };
    let (devices, used) = {
        let room = lock(&shell.room);
        (room.0.clone(), room.1)
    };
    // Chưa nối được lần nào thì ít nhất cũng có chính máy này.
    let alone = || DeviceInfo { id: config.seat.clone(), name: config.name.clone(), icon: config.icon.clone(), seen: None, me: true };
    Pairing {
        server: config.server.clone(),
        on: true,
        devices: if devices.is_empty() { vec![alone()] } else { devices },
        text: used.text,
        media: used.media,
        media_cap: used.media_cap,
    }
}

#[tauri::command]
pub async fn pair_first(shell: Me<'_>, server: String) -> Result<(), Oops> {
    let me_too = shell.inner().clone();
    away(move || {
        let (name, icon) = me();
        let config = Config::first(&server, &name, icon)?;
        me_too.home().own_lang()?;
        begin(&me_too, config)
    })
    .await
}

#[tauri::command]
pub fn pair_code(shell: Me<'_>) -> Result<PairCode, Oops> {
    let config = config(&shell).ok_or_else(|| Oops(t!("Máy này chưa bật đồng bộ.").into()))?;
    let text = config.pair_text();
    Ok(PairCode { svg: blitz_sync::qr_svg(&text)?, text })
}

#[tauri::command]
pub async fn pair_join(shell: Me<'_>, code: String) -> Result<(), Oops> {
    let me_too = shell.inner().clone();
    away(move || {
        let (name, icon) = me();
        let config = Config::join(&code, &name, icon)?;
        me_too.home().lend_lang()?;
        begin(&me_too, config)
    })
    .await
}

#[tauri::command]
pub async fn pair_rename(shell: Me<'_>, name: String) -> Result<(), Oops> {
    let me = shell.inner().clone();
    away(move || {
        let mut config = config(&me).ok_or_else(|| Oops(t!("Máy này chưa bật đồng bộ.").into()))?;
        let name: String = name.trim().chars().take(60).collect();
        if name.is_empty() {
            return Err(Oops(t!("Bạn đặt cho máy một cái tên nhé.").into()));
        }
        config.name = name;
        stop(&me);
        me.home().store.set(CONFIG, &config)?;
        start(&me);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn pair_remove(shell: Me<'_>, id: Id) -> Result<(), Oops> {
    let me = shell.inner().clone();
    away(move || {
        if let Some(sync) = lock(&me.sync).as_ref() {
            sync.remove(&id);
        }
        if config(&me).is_some_and(|c| c.seat == id) {
            // Chờ server kịp ghi nhận. Đang mất mạng thì vẫn gỡ ở phía máy này.
            for _ in 0..30 {
                if config(&me).is_none() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            stop(&me);
            forget(&me);
            set_state(&me, SyncState::Off);
        }
        Ok(())
    })
    .await
}

#[tauri::command]
pub fn sync_now(shell: Me<'_>) {
    if let Some(sync) = lock(&shell.sync).as_ref() {
        sync.retry();
    }
}
