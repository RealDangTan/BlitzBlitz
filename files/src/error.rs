use blitz_core::t;
use blitz_core::wire::Oops;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Có thể chỉ là ổ cứng chưa cắm, nên không được coi là người dùng đã xóa file.
    #[error("{}", t!("Không thấy thư mục {}. Nếu nó nằm trên ổ cứng rời thì hãy cắm ổ vào.", .0.display()))]
    NoFolder(PathBuf),
    #[error("{}", t!("Không thấy file {}. Có thể nó đã được đổi tên hoặc chuyển đi.", .0.display()))]
    NoFile(PathBuf),
    #[error("{}", if cfg!(any(target_os = "macos", target_os = "linux")) { t!("Máy không cho app mở {}.", .0.display()) } else { t!("Windows không cho app mở {}.", .0.display()) })]
    Denied(PathBuf),
    #[error("{}", t!("Đường dẫn này nằm ngoài thư mục đã chọn nên app không mở."))]
    Outside,
    #[error("{}", t!("Chỉ thêm được từng file, chưa thêm được cả thư mục."))]
    NotAFile,
    #[error("{}", t!("File này không phải là chữ nên không xem trong app được."))]
    NotText,
    #[error("{}", t!("App chưa đọc được loại ảnh này, hoặc file ảnh đã hỏng."))]
    BadImage,
    /// Điện thoại hay chụp loại này. Windows và Android WebView đều không đọc được.
    #[error("{}", t!("App chưa đọc được ảnh HEIC. Bạn đổi nó sang JPG rồi thêm lại nhé."))]
    Heic,
    #[error("{}", t!("App không thấy mã QR nào đọc được trong ảnh này. Bạn chụp lại cho rõ và lấy trọn cả mã nhé."))]
    NoQr,
    #[error("{}", t!("Ảnh này quá lớn để mở trong app."))]
    TooLarge,
    #[error("{}", t!("File này nặng {} MB. App chỉ cất được file tới 8 MB.", .0.div_ceil(1_000_000)))]
    TooHeavy(usize),
    #[error("{}", t!("File này trống, không có gì bên trong."))]
    Empty,
    #[error("{}", t!("File này đang nằm trên đám mây, chưa tải về máy."))]
    InCloud,
    #[error("{}", t!("Ổ đĩa đã đầy. Hãy dọn bớt chỗ trống rồi thử lại."))]
    Full,
    #[error("{}", t!("Không đọc hoặc ghi được {}: {err}", path.display(), err))]
    File { path: PathBuf, err: io::Error },
    #[error("{}", t!("Chỉ mở được file này trên PC."))]
    PcOnly,
    #[error("{}", t!("Không theo dõi được thư mục: {}", .0))]
    Watch(io::Error),
}

impl From<Error> for Oops {
    fn from(err: Error) -> Self {
        Oops(err.to_string())
    }
}

/// Lỗi khi đụng tới một file.
pub(crate) fn at(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
    move |err| match err.kind() {
        ErrorKind::NotFound => Error::NoFile(path.to_owned()),
        ErrorKind::PermissionDenied => Error::Denied(path.to_owned()),
        ErrorKind::StorageFull => Error::Full,
        _ => Error::File { path: path.to_owned(), err },
    }
}

/// Lỗi khi mở một thư mục gốc. Rút ổ đĩa ra thì mỗi loại ổ báo một mã lỗi khác nhau, nên ngoài lỗi quyền thì đều
/// là "không thấy".
pub(crate) fn at_folder(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
    move |err| match err.kind() {
        ErrorKind::PermissionDenied => Error::Denied(path.to_owned()),
        _ => Error::NoFolder(path.to_owned()),
    }
}
