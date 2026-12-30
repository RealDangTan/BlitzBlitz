//! Icon của app trên máy này, theo món người dùng chọn trong Cài đặt.
//!
//! Trên Windows, icon hiện ở cửa sổ, thanh tác vụ, khay và những lối tắt mà bộ cài đã tạo. Icon nằm sẵn trong file .exe thì
//! không đổi được. Trên Android thì `Icons.kt` đổi, khi người dùng rời app.
//!
//! File icon do `node scripts/icons.mjs` tạo ra từ tranh trong `ui/parts/src/art`.

use crate::{Shell, lock};
use blitz_core::shop;

#[cfg(all(desktop, not(windows)))]
use other as pc;
#[cfg(desktop)]
pub use pc::{Worn, wear};

/// Cho icon đang hiện khớp với cài đặt. Gọi lúc mở app, và mỗi khi thứ quyết định icon có thể đã đổi.
pub fn set(shell: &Shell) {
    let code = {
        let home = shell.home();
        shop::app_icon(home.data(), &home.local).to_owned()
    };
    {
        let mut now = lock(&shell.badge);
        if now.as_ref() == Some(&code) {
            return;
        }
        *now = Some(code.clone());
    }
    #[cfg(desktop)]
    pc::show(shell, &code);
    #[cfg(target_os = "android")]
    crate::phone::icon(&shell.app, &code);
}

#[cfg(desktop)]
const PLAIN: &[u8] = include_bytes!("../icons/looks/goc.ico");

#[cfg(desktop)]
macro_rules! looks {
    ($($code:literal),+ $(,)?) => { [$(($code, include_bytes!(concat!("../icons/looks/", $code, ".ico")))),+] };
}
/// Mã của từng icon, đúng như trong `blitz_core::rewards` và `blitz_core::shop`.
#[cfg(desktop)]
const LOOKS: [(&str, &[u8]); 19] = looks![
    "dem", "giay", "xanh", "ech", "song", "muc", "cau-vong", "tuyet", "vu-tru", "neon", "vang", "kim-cuong", "keo", "meo", "phu-thuy", "tra-sua", "pixel", "tet",
    "pho",
];

/// Ảnh PNG cạnh `size` nằm trong một file .ico do `scripts/icons.mjs` tạo.
#[cfg(desktop)]
fn picture(ico: &[u8], size: u8) -> Option<&[u8]> {
    let count = u16::from_le_bytes(ico.get(4..6)?.try_into().ok()?) as usize;
    let row = ico.get(6..6 + 16 * count)?.chunks(16).find(|row| row[0] == size)?;
    let number = |at: usize| u32::from_le_bytes([row[at], row[at + 1], row[at + 2], row[at + 3]]) as usize;
    ico.get(number(12)..number(12) + number(8)).filter(|png| png.starts_with(b"\x89PNG"))
}

/// Trên macOS, icon hiện ở Dock và menu bar; trên Linux thì chỉ ở khay. Icon của chính file app không đổi được.
#[cfg(all(desktop, not(windows)))]
mod other {
    use super::*;
    use tauri::WebviewWindow;

    /// Đang mang một icon khác icon gốc.
    pub type Worn = bool;

    pub(super) fn show(shell: &Shell, code: &str) {
        let look = LOOKS.iter().find(|l| l.0 == code);
        let changed = std::mem::replace(&mut *lock(&shell.worn), look.is_some());
        if look.is_none() && !changed {
            return;
        }
        let ico = look.map_or(PLAIN, |l| l.1);
        if let Some(png) = picture(ico, 32)
            && let Err(e) = crate::tray::paint(&shell.app, png)
        {
            eprintln!("icon ở khay: {e}");
        }
        #[cfg(target_os = "macos")]
        if let Some(png) = picture(ico, 0) {
            let _ = shell.app.run_on_main_thread(move || dock(png));
        }
    }

    #[cfg(target_os = "macos")]
    fn dock(png: &[u8]) {
        use objc2::{AnyThread, MainThreadMarker};
        use objc2_app_kit::{NSApplication, NSImage};
        use objc2_foundation::NSData;
        let Some(main) = MainThreadMarker::new() else { return };
        if let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(png)) {
            // SAFETY: đang ở luồng chính và `image` là một ảnh đã đọc được.
            unsafe { NSApplication::sharedApplication(main).setApplicationIconImage(Some(&image)) };
        }
    }

    /// Dock và khay là của cả app, nên cửa sổ không phải mặc gì thêm.
    pub fn wear(_: &Shell, _: &WebviewWindow) {}
}

#[cfg(windows)]
mod pc {
    use super::*;
    use crate::window::MAIN;
    use crate::{sandbox, tray};
    use std::path::{Path, PathBuf};
    use tauri::{Manager, WebviewWindow};
    use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, STGM_READWRITE};
    use windows::Win32::UI::Shell::{IShellLinkW, SHCNE_UPDATEITEM, SHCNF_PATHW, SHChangeNotify, SLGP_RAWPATH, ShellLink};
    use windows::core::{HSTRING, Interface, Result as Asked};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_LOADFROMFILE, LoadImageW, PostMessageW, SM_CXICON, SM_CXSMICON, WM_SETICON,
    };

    /// Hai cỡ của icon đang dùng, để cửa sổ dựng sau cũng nhận được. `None` là icon gốc, cửa sổ nào cũng tự có.
    pub type Worn = Option<(isize, isize)>;

    pub(super) fn show(shell: &Shell, code: &str) {
        let look = LOOKS.iter().find(|l| l.0 == code);
        let file = shell.places.data.join("icons").join(format!("{}.ico", look.map_or("goc", |l| l.0)));
        // Lúc mở app mà đang dùng icon gốc thì cửa sổ và khay đã đúng sẵn, chỉ còn lối tắt là có thể mang icon cũ.
        let changed = lock(&shell.worn).is_some();
        if look.is_some() || changed {
            let ico = look.map_or(PLAIN, |l| l.1);
            if let Err(e) = keep(&file, ico) {
                eprintln!("cất icon: {e}");
                return;
            }
            *lock(&shell.worn) = load(&file);
            if let Some(w) = shell.app.get_webview_window(MAIN) {
                wear(shell, &w);
            }
            if let Some(png) = picture(ico, 32)
                && let Err(e) = tray::paint(&shell.app, png)
            {
                eprintln!("icon ở khay: {e}");
            }
        }
        // Bản thử không đụng vào lối tắt của app thật.
        if sandbox().is_none() {
            let (spots, plain) = (spots(shell), look.is_none());
            std::thread::spawn(move || links(&spots, &file, plain));
        }
    }

    /// Mặc icon đang dùng cho cửa sổ này.
    pub fn wear(shell: &Shell, window: &WebviewWindow) {
        let Some((small, big)) = *lock(&shell.worn) else { return };
        let Ok(hwnd) = window.hwnd() else { return };
        // Gửi rồi đi tiếp: đợi cửa sổ trả lời trong lúc luồng chính đang bận thì cả hai cùng đứng.
        for (size, icon) in [(ICON_SMALL, small), (ICON_BIG, big)] {
            unsafe { PostMessageW(hwnd.0, WM_SETICON, size as usize, icon) };
        }
    }

    fn keep(file: &Path, ico: &[u8]) -> std::io::Result<()> {
        if std::fs::read(file).is_ok_and(|old| old == ico) {
            return Ok(());
        }
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(file, ico)
    }

    /// Icon đã đưa cho Windows thì không hủy, vì cửa sổ có thể còn đang vẽ nó. Mỗi lần đổi chỉ giữ thêm vài KB.
    fn load(file: &Path) -> Worn {
        let path = HSTRING::from(file);
        let one = |metric| unsafe {
            let size = GetSystemMetrics(metric);
            LoadImageW(std::ptr::null_mut(), path.as_ptr(), IMAGE_ICON, size, size, LR_LOADFROMFILE) as isize
        };
        let (small, big) = (one(SM_CXSMICON), one(SM_CXICON));
        (small != 0 && big != 0).then_some((small, big))
    }

    /// Những nơi có thể có lối tắt của app: menu Start, màn hình nền, và chỗ ghim trên thanh tác vụ.
    fn spots(shell: &Shell) -> Vec<PathBuf> {
        let path = shell.app.path();
        let roaming = path.data_dir().ok();
        let within = |dir: &str| roaming.as_ref().map(|r| r.join(dir));
        [
            within(r"Microsoft\Windows\Start Menu\Programs"),
            within(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"),
            path.desktop_dir().ok(),
        ]
        .into_iter()
        .flatten()
        .map(|dir| dir.join("BlitzBlitz.lnk"))
        .filter(|file| file.exists())
        .collect()
    }

    /// Đổi icon của các lối tắt. `plain` là về icon gốc, tức là icon nằm trong chính file .exe.
    fn links(spots: &[PathBuf], icon: &Path, plain: bool) {
        let Ok(exe) = std::env::current_exe() else { return };
        unsafe {
            if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
                return;
            }
            for link in spots {
                if let Err(e) = relink(link, &exe, icon, plain) {
                    eprintln!("icon của lối tắt: {e}");
                }
            }
            CoUninitialize();
        }
    }

    /// Chỉ đụng tới lối tắt trỏ về đúng app này, và chỉ khi icon của nó là icon gốc hay icon app từng đặt. Icon mà người dùng
    /// tự đặt cho lối tắt thì để nguyên.
    unsafe fn relink(link: &Path, exe: &Path, icon: &Path, plain: bool) -> Asked<()> {
        unsafe {
            let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let file: IPersistFile = shell.cast()?;
            let name = HSTRING::from(link);
            file.Load(&name, STGM_READWRITE)?;
            let (mut to, mut now, mut index) = ([0u16; 1024], [0u16; 1024], 0);
            shell.GetPath(&mut to, std::ptr::null_mut::<WIN32_FIND_DATAW>(), SLGP_RAWPATH.0 as u32)?;
            shell.GetIconLocation(&mut now, &mut index)?;
            let (to, now) = (path(&to), path(&now));
            let ours = now.as_os_str().is_empty() || same(&now, exe) || now.parent() == icon.parent();
            let want = if plain { exe } else { icon };
            // Chưa đặt icon riêng thì Windows tự lấy icon của .exe.
            let done = same(&now, want) || (plain && now.as_os_str().is_empty());
            if !same(&to, exe) || !ours || done {
                return Ok(());
            }
            shell.SetIconLocation(&HSTRING::from(want), 0)?;
            file.Save(&name, true)?;
            SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(name.as_ptr().cast()), None);
        }
        Ok(())
    }

    fn path(wide: &[u16]) -> PathBuf {
        let end = wide.iter().position(|c| *c == 0).unwrap_or(wide.len());
        String::from_utf16_lossy(&wide[..end]).into()
    }

    /// Windows không phân biệt chữ hoa chữ thường trong đường dẫn.
    fn same(a: &Path, b: &Path) -> bool {
        a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
    }
}

#[cfg(all(test, desktop))]
mod tests {
    use super::{LOOKS, PLAIN, picture};
    use blitz_core::rewards::{self, Gift, LAST};
    use blitz_core::shop::DRESS;

    #[test]
    fn every_icon_has_its_files_on_both_systems() {
        let manifest = include_str!("../gen/android/app/src/main/AndroidManifest.xml");
        assert!(picture(PLAIN, 32).is_some());
        for (code, ico) in LOOKS {
            assert!([16, 24, 32, 48, 0].iter().all(|size| picture(ico, *size).is_some()), "{code}");
            assert!(manifest.contains(&format!("\".icon.{}\"", code.replace('-', "_"))), "{code}");
        }
        assert_eq!(manifest.matches("\".icon.").count(), LOOKS.len());
        let gifts = (1..=LAST).flat_map(rewards::gifts).chain(DRESS.into_iter().map(|d| d.0));
        for gift in gifts {
            if let Gift::Icon { code, .. } = gift {
                assert!(LOOKS.iter().any(|l| l.0 == code), "{code}");
            }
        }
    }
}
