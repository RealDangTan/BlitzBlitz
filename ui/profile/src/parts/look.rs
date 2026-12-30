//! Một file trông thế nào khi chưa mở nó ra.

/// Thứ được vẽ trong khung của một file. Trống hết thì vẽ icon theo `kind`.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Look {
    /// `JPG`, `MD`, `PDF`... Trống là một thư mục.
    pub kind: String,
    /// Địa chỉ ảnh, thường là ảnh nhỏ của file.
    pub src: String,
    /// Ảnh vẽ sẵn, xem `Pic`.
    pub art: String,
    /// Mấy dòng đầu của một file chữ, và màu nền của nó.
    pub md: String,
    pub bg: String,
    pub colors: Vec<String>,
    pub sound: bool,
    /// Vẽ một trang giấy, cho PDF.
    pub page: bool,
}

impl Look {
    /// Hình của một file mẫu. Phần nền giả trong trình duyệt không có ảnh thật, nên nó đưa "look:{...}" thay cho
    /// địa chỉ ảnh.
    pub fn drawn(url: &str) -> Option<Look> {
        serde_json::from_str(url.strip_prefix("look:")?).ok()
    }

    /// Có hình để nhìn, hợp làm ảnh bìa.
    pub fn is_picture(&self) -> bool {
        !self.src.is_empty() || !self.art.is_empty() || !self.colors.is_empty()
    }

    /// Không có gì để vẽ ngoài icon, chưa tính ảnh ở `src`.
    pub fn is_bare(&self) -> bool {
        self.art.is_empty() && self.md.is_empty() && self.colors.is_empty() && !self.sound && !self.page
    }
}

/// Màu của một loại file.
pub fn kind_hue(kind: &str) -> &'static str {
    match kind {
        "FIG" | "SVG" => "grape",
        "MD" | "MARKDOWN" | "TXT" => "sky",
        "MP4" | "M4V" | "WEBM" | "MOV" => "pink",
        "MP3" | "M4A" | "WAV" | "OGG" | "OPUS" | "FLAC" | "AAC" | "BOARD" => "mint",
        "PDF" => "yellow",
        "JPG" | "JPEG" | "PNG" | "WEBP" | "GIF" | "AVIF" | "BMP" => "coral",
        _ => "gray",
    }
}

pub fn kind_icon(kind: &str) -> &'static str {
    match kind {
        "MD" | "MARKDOWN" | "TXT" => "text-align-start",
        "MP4" | "M4V" | "WEBM" | "MOV" => "video",
        "MP3" | "M4A" | "WAV" | "OGG" | "OPUS" | "FLAC" | "AAC" => "mic",
        "PDF" => "file-user",
        "FIG" => "pencil",
        "BOARD" => "presentation",
        "SVG" | "JPG" | "JPEG" | "PNG" | "WEBP" | "GIF" | "AVIF" | "BMP" => "image",
        "" => "folder",
        _ => "file",
    }
}
