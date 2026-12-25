//! App nghe nhạc của máy: đang phát bài gì, và bấm nút giúp người dùng. Hỏi thẳng Windows, không nối với app nào.
//!
//! Các hàm ở đây đợi Windows trả lời nên chỉ gọi từ luồng phụ. Luồng đó không cần mở COM trước: thư viện `windows` tự
//! làm việc đó ở lần gọi đầu.

use blitz_core::t;
use blitz_core::wire::{Dial, Oops, Song};
use data_encoding::BASE64;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamWithContentType};
use windows::core::Result as Asked;

/// Ảnh bìa nặng hơn chừng này thì bỏ qua, vì giao diện chở lại nó ở mỗi lần hỏi.
const COVER: u64 = 1024 * 1024;

/// Bài đang phát hoặc đang dừng. `None` khi không app nào mở nhạc, hay Windows không trả lời được.
pub fn song() -> Option<Song> {
    let session = session().ok()?;
    let about = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let title = about.Title().ok()?.to_string_lossy().trim().to_owned();
    if title.is_empty() {
        return None;
    }
    let play = session.GetPlaybackInfo().ok()?;
    let can = play.Controls().ok();
    Some(Song {
        title,
        artist: about.Artist().map(|a| a.to_string_lossy().trim().to_owned()).unwrap_or_default(),
        on: play.PlaybackStatus().is_ok_and(|s| s == Status::Playing),
        can_prev: can.as_ref().is_some_and(|c| c.IsPreviousEnabled().unwrap_or(false)),
        can_next: can.as_ref().is_some_and(|c| c.IsNextEnabled().unwrap_or(false)),
        // Nhiều app không gửi bìa: ô bìa trống thì giao diện vẽ nốt nhạc.
        cover: about.Thumbnail().and_then(|from| cover(from.OpenReadAsync()?.join()?)).unwrap_or_default(),
    })
}

pub fn dial(what: Dial) -> Result<(), Oops> {
    let press = || -> Asked<bool> {
        let session = session()?;
        match what {
            Dial::Toggle => session.TryTogglePlayPauseAsync()?.join(),
            Dial::Prev => session.TrySkipPreviousAsync()?.join(),
            Dial::Next => session.TrySkipNextAsync()?.join(),
        }
    };
    match press() {
        Ok(true) => Ok(()),
        _ => Err(Oops(t!("App nghe nhạc chưa nhận nút này.").into())),
    }
}

/// App mà Windows coi là đang nghe, cùng app mà phím nhạc trên bàn phím điều khiển.
fn session() -> Asked<Session> {
    Manager::RequestAsync()?.join()?.GetCurrentSession()
}

/// Ảnh bìa viết thành `data:`. Trống khi ảnh rỗng hoặc quá nặng.
fn cover(from: IRandomAccessStreamWithContentType) -> Asked<String> {
    let size = from.Size()?;
    if size == 0 || size > COVER {
        return Ok(String::new());
    }
    let kind = from.ContentType()?.to_string_lossy();
    let reader = DataReader::CreateDataReader(&from)?;
    let got = reader.LoadAsync(size as u32)?.join()?;
    let mut bytes = vec![0; got as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(format!("data:{};base64,{}", picture(&kind), BASE64.encode(&bytes)))
}

/// Loại ảnh do app kia khai, chỉ tin khi nó đúng là tên một loại ảnh. Khai sai thì trình duyệt vẫn tự nhận ra ảnh.
fn picture(kind: &str) -> &str {
    let plain = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b));
    if kind.strip_prefix("image/").is_some_and(|name| !name.is_empty() && plain(name)) { kind } else { "image/jpeg" }
}

#[cfg(test)]
mod tests {
    use super::picture;

    #[test]
    fn only_a_real_picture_kind_is_passed_on() {
        assert_eq!(picture("image/png"), "image/png");
        assert_eq!(picture("image/svg+xml"), "image/svg+xml");
        for odd in ["", "image/", "text/html", "image/png;base64,AAAA"] {
            assert_eq!(picture(odd), "image/jpeg");
        }
    }
}
