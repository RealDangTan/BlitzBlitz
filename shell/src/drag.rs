//! Kéo một file từ giao diện ra app khác hay ra màn hình nền, đúng như kéo từ File Explorer. Trang web không tự làm được
//! việc này, vì trình duyệt chỉ cho kéo chữ và ảnh ra ngoài.

use std::path::Path;
use windows::Win32::System::Com::{IBindCtx, IDataObject};
use windows::Win32::System::Ole::{DROPEFFECT_COPY, IDropSource, OleInitialize, OleUninitialize};
use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName, SHDoDragDrop};
use windows::core::{HSTRING, Result as Asked};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};

/// Đợi tới lúc người dùng thả hoặc bấm Esc. Gọi trên luồng chính.
pub fn out(file: &Path) -> Asked<()> {
    // Người thuận tay trái có thể đã đổi hai nút chuột cho nhau.
    let held = [VK_LBUTTON, VK_RBUTTON].iter().any(|key| unsafe { GetAsyncKeyState(*key as i32) } < 0);
    // Thả tay trước khi chép xong bản tạm: kéo lúc này thì file rơi ngay xuống chỗ con chuột đang đứng.
    if !held {
        return Ok(());
    }
    // Windows chỉ hiểu đường dẫn đầy đủ, viết bằng dấu \.
    let file = std::path::absolute(file)?;
    unsafe {
        OleInitialize(None)?;
        let done = carry(&file);
        OleUninitialize();
        done
    }
}

/// Chỉ cho chép, nên app nhận không dời được file của mình đi.
unsafe fn carry(file: &Path) -> Asked<()> {
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(file), None::<&IBindCtx>)?;
        let data: IDataObject = item.BindToHandler(None::<&IBindCtx>, &BHID_DataObject)?;
        SHDoDragDrop(None, &data, None::<&IDropSource>, DROPEFFECT_COPY)?;
    }
    Ok(())
}
