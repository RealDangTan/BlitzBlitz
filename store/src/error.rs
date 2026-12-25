use blitz_core::t;
use blitz_core::wire::Oops;
use rusqlite::ErrorCode;
use std::io;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{}", t!("File dữ liệu của app bị hỏng nên không mở được. File đó vẫn còn nguyên trên máy, và bạn có thể lấy lại dữ liệu từ một bản sao lưu."))]
    Broken,
    #[error("{}", t!("Bản sao lưu này bị hỏng hoặc không phải của BlitzBlitz. Dữ liệu đang có không bị thay đổi."))]
    BadBackup,
    #[error("{}", t!("Dữ liệu này do một bản BlitzBlitz mới hơn tạo ra. Hãy cập nhật app rồi mở lại."))]
    Newer,
    #[error("{}", t!("Ổ đĩa đã đầy nên app chưa lưu được. Hãy dọn bớt chỗ trống rồi thử lại."))]
    Full,
    #[error("{}", t!("File dữ liệu đang bị một chương trình khác giữ. Hãy thử lại sau ít giây."))]
    Busy,
    #[error("{}", t!("Không đọc hoặc ghi được {}: {err}", path.display(), err))]
    File { path: PathBuf, err: io::Error },
    #[error("{}", t!("Dữ liệu trên máy gặp lỗi: {}", .0))]
    Sql(rusqlite::Error),
    #[error("{}", t!("Máy không cấp được số ngẫu nhiên: {}", .0))]
    Random(getrandom::Error),
}

impl From<rusqlite::Error> for Error {
    fn from(err: rusqlite::Error) -> Self {
        match err.sqlite_error_code() {
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => Error::Broken,
            Some(ErrorCode::DiskFull) => Error::Full,
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Error::Busy,
            _ => Error::Sql(err),
        }
    }
}

impl From<Error> for Oops {
    fn from(err: Error) -> Self {
        Oops(err.to_string())
    }
}

/// Gắn đường dẫn vào lỗi đọc ghi file.
pub(crate) fn at(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
    move |err| match err.kind() {
        io::ErrorKind::StorageFull => Error::Full,
        _ => Error::File { path: path.to_owned(), err },
    }
}
