//! Widget Mã xác thực: cất khóa của từng tài khoản và tính mã. Vì sao cất như vậy thì xem `docs/adr/0011`.
//!
//! Khóa chỉ nằm trong kho mật khẩu của Windows, mỗi tài khoản một mục. Giao diện chỉ nhận tên tài khoản và mã đang đúng;
//! riêng mã QR để chép sang máy khác có khóa bên trong, nên phải qua Windows Hello mới lấy được. Không ghi khóa, link hay
//! mã vào log và câu báo lỗi.

use crate::commands::{Me, away, raw_or_unnamed};
use crate::{Shell, vault};
use blitz_core::otp::{self, Found, Otp};
use blitz_core::wire::{CodeAccount, CodeNow, CodesAdded, Event, Oops};
use blitz_core::{Id, t};
#[cfg(windows)]
use tauri::WebviewWindow;
use tauri::ipc::Request;

/// Tên của khóa trong kho. Ai mở kho cũng thấy tên này, nên nó không nói đây là tài khoản nào.
fn place(id: &str) -> String {
    format!("otp/{id}")
}

fn kept(id: &str) -> Option<Otp> {
    otp::read(&vault::get(&place(id))?, "").ok()?.list.pop()
}

fn need(id: &str) -> Result<Otp, Oops> {
    kept(id).ok_or_else(|| Oops(t!("Khóa của tài khoản này không còn trên máy. Bạn thêm lại bằng mã QR hoặc khóa của trang web nhé.").into()))
}

/// Thêm những tài khoản vừa đọc được. Một khóa cất không được thì không thêm tài khoản nào.
fn add(shell: &Shell, found: Found) -> Result<CodesAdded, Oops> {
    let mut done = CodesAdded { skipped: found.skipped, parts: found.parts, ..CodesAdded::default() };
    let mut fresh = vec![];
    let mut home = shell.home();
    let mut local = home.local.clone();
    let saved = fill(&mut local.codes, found.list, &mut done, &mut fresh).and_then(|()| home.set_local(local.clone()));
    drop(home);
    if let Err(e) = saved {
        for id in &fresh {
            let _ = vault::set(&place(id), None);
        }
        return Err(e);
    }
    shell.tell(Event::Local(Box::new(local)));
    Ok(done)
}

/// Cất từng khóa và ghi tên vào danh sách. `fresh` là những khóa vừa cất, để nơi gọi dọn khi có lỗi giữa chừng.
fn fill(rows: &mut Vec<CodeAccount>, list: Vec<Otp>, done: &mut CodesAdded, fresh: &mut Vec<Id>) -> Result<(), Oops> {
    let mut keys: Vec<(Id, Otp)> = rows.iter().filter_map(|c| Some((c.id.clone(), kept(&c.id)?))).collect();
    for otp in list {
        if keys.iter().any(|(_, key)| key.same_key(&otp)) {
            done.had += 1;
            continue;
        }
        // Dữ liệu vừa được khôi phục từ máy khác thì có tên mà chưa có khóa: thêm lại là điền vào đúng dòng đó.
        let lost = rows.iter().find(|c| (&c.issuer, &c.name) == (&otp.issuer, &otp.name) && keys.iter().all(|(id, _)| *id != c.id));
        let id = match lost {
            Some(row) => row.id.clone(),
            None => format!("{:016x}", crate::home::seed()?),
        };
        vault::set(&place(&id), Some(&otp.link()))?;
        fresh.push(id.clone());
        let row = CodeAccount { id: id.clone(), issuer: otp.issuer.clone(), name: otp.name.clone(), digits: otp.digits() };
        done.names.push(row.title().0.to_owned());
        match rows.iter_mut().find(|c| c.id == id) {
            Some(old) => *old = row,
            None => rows.push(row),
        }
        keys.push((id, otp));
    }
    Ok(())
}

/// Thêm bằng thứ người dùng dán vào: khóa, hay link `otpauth://`.
#[tauri::command]
pub async fn otp_add(shell: Me<'_>, name: String, text: String) -> Result<CodesAdded, Oops> {
    let me = shell.inner().clone();
    away(move || add(&me, otp::read(&text, &name)?)).await
}

/// Thêm bằng ảnh có mã QR. Ảnh chỉ được đọc trong bộ nhớ, không cất lại. Tên đi kèm là tên người dùng đã gõ, dùng khi mã
/// QR không ghi tên.
#[tauri::command]
pub async fn otp_photo(shell: Me<'_>, request: Request<'_>) -> Result<CodesAdded, Oops> {
    let (name, bytes) = raw_or_unnamed(&request)?;
    let me = shell.inner().clone();
    away(move || {
        let mut all = Found { list: vec![], skipped: 0, parts: 0 };
        for text in blitz_files::read_qr(&bytes)?.iter().filter(|text| otp::is_link(text)) {
            let one = otp::read(text, &name)?;
            all.list.extend(one.list);
            all.skipped += one.skipped;
            all.parts = all.parts.max(one.parts);
        }
        if all.parts == 0 {
            return Err(Oops(t!("Mã QR trong ảnh này không phải mã xác thực hai lớp.").into()));
        }
        add(&me, all)
    })
    .await
}

/// Mã đang đúng của một tài khoản, chép luôn vào clipboard.
#[tauri::command]
pub async fn otp_code(id: Id) -> Result<CodeNow, Oops> {
    away(move || {
        let otp = need(&id)?;
        let (code, until) = otp.code(crate::home::now().now);
        let copied = copy(&code);
        Ok(CodeNow { code, until, whole: otp.period_ms(), copied })
    })
    .await
}

/// Mã không được nằm lại trong lịch sử clipboard (Win+V) hay theo clipboard sang máy khác. Chép ở đây chứ không ở giao
/// diện, vì trang web không báo được điều đó cho Windows, và cửa sổ widget thường không giữ bàn phím.
#[cfg(windows)]
fn copy(code: &str) -> bool {
    use arboard::{Clipboard, SetExtWindows};
    Clipboard::new().and_then(|mut board| board.set().exclude_from_monitoring().text(code)).is_ok()
}

/// Trên macOS thì nhờ các app giữ lịch sử clipboard bỏ qua mã này.
#[cfg(target_os = "macos")]
fn copy(code: &str) -> bool {
    use arboard::{Clipboard, SetExtApple};
    Clipboard::new().and_then(|mut board| board.set().exclude_from_history().text(code)).is_ok()
}

/// Linux chưa có widget nào để gọi tới đây.
#[cfg(target_os = "linux")]
fn copy(_: &str) -> bool {
    false
}

/// Xóa hẳn khóa rồi mới bỏ dòng trong danh sách, để không có khóa nào nằm lại mà không ai thấy.
#[tauri::command]
pub async fn otp_remove(shell: Me<'_>, id: Id) -> Result<(), Oops> {
    let me = shell.inner().clone();
    away(move || {
        let local = {
            let mut home = me.home();
            vault::set(&place(&id), None)?;
            let mut local = home.local.clone();
            local.codes.retain(|c| c.id != id);
            home.set_local(local.clone())?;
            local
        };
        me.tell(Event::Local(Box::new(local)));
        Ok(())
    })
    .await
}

/// Máy này chưa có cách hỏi đúng là người dùng, nên mã QR chứa khóa không được hiện.
#[cfg(not(windows))]
#[tauri::command]
pub async fn otp_export(_id: Id) -> Result<String, Oops> {
    Err(Oops(t!("Chép tài khoản sang máy khác mới có trên Windows.").into()))
}

/// Mã QR để chép tài khoản sang app xác thực khác. Nó chứa khóa, nên luôn hỏi Windows Hello trước.
#[cfg(windows)]
#[tauri::command]
pub async fn otp_export(window: WebviewWindow, id: Id) -> Result<String, Oops> {
    let owner = window.hwnd().map_err(|e| Oops(e.to_string()))?.0 as isize;
    away(move || {
        let otp = need(&id)?;
        confirm(owner)?;
        blitz_sync::qr_svg(&otp.link())
    })
    .await
}

/// Hỏi vân tay, khuôn mặt hoặc mã PIN của Windows. Không hỏi được thì coi như chưa đồng ý.
#[cfg(windows)]
fn confirm(owner: isize) -> Result<(), Oops> {
    use windows::Security::Credentials::UI::{UserConsentVerificationResult as Answer, UserConsentVerifier};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
    use windows::core::{HSTRING, Result as Asked, factory};
    use windows_future::IAsyncOperation;
    let ask = || -> Asked<Answer> {
        let hello = factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
        let why = HSTRING::from(t!("Mã QR này chứa khóa của tài khoản. Xác nhận đúng là bạn rồi app mới hiện nó."));
        // SAFETY: `owner` là cửa sổ vừa gọi lệnh này. Nó đã đóng thì Windows báo lỗi chứ không đọc nhầm.
        let asking: IAsyncOperation<Answer> = unsafe { hello.RequestVerificationForWindowAsync(HWND(owner as _), &why)? };
        asking.join()
    };
    let say = match ask() {
        Ok(Answer::Verified) => return Ok(()),
        Ok(Answer::Canceled) => t!("Bạn chưa xác nhận nên app không hiện mã QR."),
        Ok(Answer::DeviceBusy | Answer::RetriesExhausted) => t!("Windows Hello đang bận hoặc đã sai quá nhiều lần. Lát nữa bạn thử lại nhé."),
        _ => t!("Máy này chưa có Windows Hello. Bạn đặt mã PIN trong Cài đặt của Windows, mục Tài khoản, Tùy chọn đăng nhập, rồi thử lại."),
    };
    Err(Oops(say.into()))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_kept_once_and_fills_the_row_that_lost_it() {
        let list = |text: &str| otp::read(text, "").map(|found| found.list).unwrap_or_default();
        let link = "otpauth://totp/Vi%20du:an?secret=GEZDGNBVGY3TQOJQ&digits=8";
        let (mut rows, mut done, mut fresh) = (vec![], CodesAdded::default(), vec![]);
        fill(&mut rows, list(link), &mut done, &mut fresh).unwrap();
        // Cùng khóa mà khác tên thì vẫn là tài khoản đã có.
        fill(&mut rows, list("otpauth://totp/khac?secret=GEZDGNBVGY3TQOJQ"), &mut done, &mut fresh).unwrap();
        assert_eq!((rows.len(), done.names.as_slice(), done.had), (1, &["Vi du".to_owned()][..], 1));
        let id = rows[0].id.clone();
        assert!(!id.contains("du") && rows[0].digits == 8 && kept(&id).is_some());

        vault::set(&place(&id), None).unwrap();
        assert!(need(&id).is_err());
        fill(&mut rows, list(link), &mut done, &mut fresh).unwrap();
        assert!(rows.len() == 1 && rows[0].id == id && kept(&id).is_some());
        vault::set(&place(&id), None).unwrap();
    }
}
