//! Ảnh thu nhỏ của file trong Linked folder, bản nén của ảnh đưa vào app, và chữ trong mã QR trên ảnh.

use crate::browse::{in_cloud, modified};
use crate::error::{Error, Result, at};
use blitz_core::id::derived;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{DynamicImage, GrayImage, ImageDecoder, ImageEncoder, ImageError, ImageFormat, ImageReader, Limits, Luma, imageops};
use rqrr::PreparedImage;
use std::borrow::Cow;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Cursor, Seek};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, PoisonError};

/// Bộ nhớ tối đa để giải mã một ảnh, đủ cho ảnh khoảng 130 triệu điểm.
const MEMORY: u64 = 400 << 20;
/// Mỗi ảnh lớn cần tới vài trăm MB, nên chỉ mở chừng này ảnh cùng lúc.
const AT_ONCE: usize = 3;

/// Giới hạn của ảnh trong Board và ghi chú (ADR 0003).
const SIDE: u32 = 2_560;
const BYTES: usize = 8_000_000;
/// Ảnh chụp màn hình giữ dạng PNG cho nét, miễn là chưa quá chừng này.
const SHARP_BYTES: usize = 2_000_000;

struct Photo {
    pixels: DynamicImage,
    /// Bảng màu đi kèm, để ảnh từ điện thoại và phần mềm thiết kế không bị nhạt màu.
    profile: Option<Vec<u8>>,
}

/// Ảnh thu nhỏ có cạnh dài tối đa `side`, nằm trong `cache`. Ảnh gốc chưa đổi thì trả ngay bản đã có. Ảnh có
/// nền trong ra PNG, còn lại ra JPEG.
///
/// Đọc được PNG, JPEG, WebP, GIF (khung đầu) và BMP. Loại khác, như SVG, trả về [`Error::BadImage`].
pub fn thumb(cache: &Path, file: &Path, side: u32) -> Result<PathBuf> {
    let meta = file.metadata().map_err(at(file))?;
    let id = derived(&[
        &file.to_string_lossy(),
        &modified(&meta).to_string(),
        &meta.len().to_string(),
        &side.to_string(),
    ]);
    let ready = || ["jpg", "png"].map(|ext| cache.join(format!("{id}.{ext}"))).into_iter().find(|p| p.is_file());
    if let Some(path) = ready() {
        return Ok(path);
    }
    if in_cloud(&meta) {
        return Err(Error::InCloud);
    }
    let _turn = Turn::wait();
    // Trong lúc đợi, một luồng khác có thể đã làm xong đúng ảnh này.
    if let Some(path) = ready() {
        return Ok(path);
    }
    let mut photo = decode(BufReader::new(File::open(file).map_err(at(file))?))?;
    if photo.pixels.width().max(photo.pixels.height()) > side {
        photo.pixels = photo.pixels.thumbnail(side, side);
    }
    let clear = is_clear(&photo.pixels);
    let bytes = if clear { png(&photo)? } else { jpeg(&photo, 82)? };
    let path = cache.join(format!("{id}.{}", if clear { "png" } else { "jpg" }));
    settle(&path, &bytes)?;
    Ok(path)
}

/// Bỏ các ảnh thu nhỏ cũ nhất cho tới khi cả thư mục còn dưới 80% của `max` byte. Chưa quá `max` thì không làm
/// gì. Trả về số byte đã dọn.
pub fn sweep_thumbs(cache: &Path, max: u64) -> Result<u64> {
    let mut all: Vec<_> = match fs::read_dir(cache) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        r => r.map_err(at(cache))?,
    }
    .flatten()
    .filter_map(|e| Some((e.metadata().ok().filter(|m| m.is_file())?, e.path())))
    .map(|(m, path)| (modified(&m), m.len(), path))
    .collect();
    let total: u64 = all.iter().map(|f| f.1).sum();
    if total <= max {
        return Ok(0);
    }
    all.sort();
    let mut freed = 0;
    for (_, size, path) in all {
        if total - freed <= max / 5 * 4 {
            break;
        }
        // File đang được một cửa sổ khác đọc thì để lần sau.
        if fs::remove_file(path).is_ok() {
            freed += size;
        }
    }
    Ok(freed)
}

/// Ảnh hoặc file đã sẵn sàng để cất vào kho ảnh và gửi sang máy khác.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packed {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
    /// Đuôi file: của ảnh thì ứng với `mime`, của file khác thì lấy từ tên. Có thể trống.
    pub ext: Cow<'static, str>,
    /// File không phải ảnh thì cả hai là 0.
    pub w: u32,
    pub h: u32,
}

/// Cất một thứ người dùng gắn vào app. Ảnh thì nén như [`pack`]. Loại khác, như PDF, giữ nguyên từng byte và chỉ nhận
/// tới cỡ mà đồng bộ gửi được (ADR 0003).
pub fn keep(name: &str, mut bytes: Vec<u8>) -> Result<Packed> {
    let ext = name.rsplit_once('.').map(|(_, ext)| ext.trim().to_lowercase()).unwrap_or_default();
    let known = matches!(
        image::guess_format(&bytes),
        Ok(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Gif | ImageFormat::Bmp)
    );
    let named = PICTURES.contains(&ext.as_str());
    if known {
        // File chữ mở đầu bằng "BM" trông y như một ảnh BMP, nên mở không được thì coi nó là file thường.
        let spare = (!named && bytes.starts_with(b"BM")).then(|| bytes.clone());
        match (pack(bytes), spare) {
            (Err(Error::BadImage), Some(back)) => bytes = back,
            (got, _) => return got,
        }
    }
    if is_heic(&bytes) || ["heic", "heif"].contains(&ext.as_str()) {
        return Err(Error::Heic);
    }
    if named {
        return Err(Error::BadImage);
    }
    if bytes.is_empty() {
        return Err(Error::Empty);
    }
    if bytes.len() > BYTES {
        return Err(Error::TooHeavy(bytes.len()));
    }
    Ok(Packed { bytes, mime: "application/octet-stream", ext: ext.into(), w: 0, h: 0 })
}

/// Đuôi của những file mà người dùng coi là ảnh. Giao diện đã đổi SVG, AVIF, ICO sang PNG hay WebP trước khi gửi, nên
/// tới đây mà vẫn chưa đọc được thì là file hỏng.
const PICTURES: &[&str] =
    &["png", "jpg", "jpeg", "jfif", "webp", "gif", "bmp", "svg", "avif", "ico", "tif", "tiff", "jxl"];

/// Đầu file ISO: 4 byte độ dài, `ftyp`, rồi tên loại.
fn is_heic(bytes: &[u8]) -> bool {
    let kinds: [&[u8]; 6] = [b"heic", b"heix", b"hevc", b"heim", b"heis", b"mif1"];
    bytes.get(4..8) == Some(b"ftyp") && bytes.get(8..12).is_some_and(|k| kinds.contains(&k))
}

/// Viền trắng thêm quanh ảnh trước khi tìm mã QR, px.
const RIM: u32 = 16;

/// Chữ trong các mã QR nằm trên một ảnh. Ảnh cắt sát mép mã, nền trong, và mã trắng trên nền tối đều đọc được. Ảnh chụp bằng
/// điện thoại mà mờ hay lấm tấm thì thu còn một nửa rồi đọc lại: các điểm lấm tấm trộn vào nhau, mã lại rõ.
pub fn read_qr(bytes: &[u8]) -> Result<Vec<String>> {
    if is_heic(bytes) {
        return Err(Error::Heic);
    }
    let _turn = Turn::wait();
    let photo = decode(Cursor::new(bytes))?.pixels.into_luma_alpha8();
    let (w, h) = photo.dimensions();
    let sheet = |dark: bool| {
        GrayImage::from_fn(w + 2 * RIM, h + 2 * RIM, |x, y| {
            if !(RIM..RIM + w).contains(&x) || !(RIM..RIM + h).contains(&y) {
                return Luma([255]);
            }
            let [light, solid] = photo.get_pixel(x - RIM, y - RIM).0.map(u16::from);
            let light = if dark { 255 - light } else { light };
            Luma([((light * solid + 255 * (255 - solid)) / 255) as u8])
        })
    };
    let whole = [false, true].into_iter().map(|dark| codes_on(&sheet(dark)));
    let half = [false, true].into_iter().map(|dark| {
        let sheet = sheet(dark);
        codes_on(&imageops::thumbnail(&sheet, sheet.width() / 2, sheet.height() / 2))
    });
    whole.chain(half).find(|found| !found.is_empty()).ok_or(Error::NoQr)
}

fn codes_on(sheet: &GrayImage) -> Vec<String> {
    let dot = |x: usize, y: usize| sheet.get_pixel(x as u32, y as u32).0[0];
    let mut image = PreparedImage::prepare_from_greyscale(sheet.width() as usize, sheet.height() as usize, dot);
    let mut found: Vec<String> = image.detect_grids().iter().filter_map(|code| Some(code.decode().ok()?.1)).collect();
    found.sort();
    found.dedup();
    found
}

/// Nén một ảnh người dùng đưa vào app: cạnh dài tối đa 2.560 px, dưới 8 MB, đã xoay đúng chiều. Ảnh vốn đã vừa
/// thì giữ nguyên từng byte, nên GIF động vẫn động.
pub fn pack(bytes: Vec<u8>) -> Result<Packed> {
    let reader = ImageReader::new(Cursor::new(&bytes)).with_guessed_format().map_err(|_| Error::BadImage)?;
    let format = reader.format().ok_or(Error::BadImage)?;
    let kept = match format {
        ImageFormat::Png => Some(("image/png", "png")),
        ImageFormat::Jpeg => Some(("image/jpeg", "jpg")),
        ImageFormat::WebP => Some(("image/webp", "webp")),
        ImageFormat::Gif => Some(("image/gif", "gif")),
        _ => None,
    };
    if let Some((mime, ext)) = kept {
        let mut decoder = reader.into_decoder().map_err(broken)?;
        let (w, h) = decoder.dimensions();
        let straight = decoder.orientation().is_ok_and(|o| o == Orientation::NoTransforms);
        if straight && w.max(h) <= SIDE && bytes.len() <= BYTES {
            drop(decoder);
            return Ok(Packed { bytes, mime, ext: ext.into(), w, h });
        }
    }

    let _turn = Turn::wait();
    let mut photo = decode(Cursor::new(&bytes))?;
    let clear = is_clear(&photo.pixels);
    let sharp = matches!(format, ImageFormat::Png | ImageFormat::Bmp | ImageFormat::Gif);
    let mut side = SIDE;
    loop {
        if photo.pixels.width().max(photo.pixels.height()) > side {
            photo.pixels = photo.pixels.resize(side, side, FilterType::CatmullRom);
        }
        let (w, h) = (photo.pixels.width(), photo.pixels.height());
        if clear || sharp {
            let bytes = png(&photo)?;
            if bytes.len() <= if clear { BYTES } else { SHARP_BYTES } {
                return Ok(Packed { bytes, mime: "image/png", ext: "png".into(), w, h });
            }
        }
        if !clear {
            let bytes = jpeg(&photo, 88)?;
            if bytes.len() <= BYTES {
                return Ok(Packed { bytes, mime: "image/jpeg", ext: "jpg".into(), w, h });
            }
        }
        side = side / 4 * 3;
    }
}

fn decode(source: impl BufRead + Seek) -> Result<Photo> {
    let reader = ImageReader::new(source).with_guessed_format().map_err(|_| Error::BadImage)?;
    let mut decoder = reader.into_decoder().map_err(broken)?;
    let mut limits = Limits::no_limits();
    limits.max_alloc = Some(MEMORY);
    limits.reserve(decoder.total_bytes()).map_err(broken)?;
    decoder.set_limits(limits).map_err(broken)?;
    let turn = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    // Ảnh ra luôn là RGB, nên bảng màu của ảnh in (CMYK) hay ảnh xám không còn đúng nữa.
    let profile = decoder.icc_profile().ok().flatten().filter(|p| p.get(16..20) == Some(b"RGB "));
    let mut pixels = DynamicImage::from_decoder(decoder).map_err(broken)?;
    pixels.apply_orientation(turn);
    Ok(Photo { pixels, profile })
}

fn is_clear(pixels: &DynamicImage) -> bool {
    pixels.color().has_alpha() && pixels.to_rgba8().pixels().any(|p| p[3] < 255)
}

fn jpeg(photo: &Photo, quality: u8) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut out, quality);
    encode(encoder, &photo.pixels.to_rgb8().into(), photo)?;
    Ok(out)
}

fn png(photo: &Photo) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let pixels = if photo.pixels.color().has_alpha() {
        photo.pixels.to_rgba8().into()
    } else {
        photo.pixels.to_rgb8().into()
    };
    encode(PngEncoder::new(&mut out), &pixels, photo)?;
    Ok(out)
}

fn encode(mut encoder: impl ImageEncoder, pixels: &DynamicImage, photo: &Photo) -> Result<()> {
    if let Some(profile) = &photo.profile {
        // Loại ảnh không chứa được bảng màu thì vẫn dùng được ảnh.
        let _ = encoder.set_icc_profile(profile.clone());
    }
    pixels.write_with_encoder(encoder).map_err(broken)
}

fn broken(err: ImageError) -> Error {
    if matches!(err, ImageError::Limits(_)) { Error::TooLarge } else { Error::BadImage }
}

/// Ghi vào file tạm rồi đổi tên, để không ai đọc phải ảnh mới ghi được một nửa.
fn settle(path: &Path, bytes: &[u8]) -> Result<()> {
    static N: AtomicU64 = AtomicU64::new(0);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(at(dir))?;
    }
    let tmp = path.with_extension(format!("{}-{}.part", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    fs::write(&tmp, bytes).and_then(|()| fs::rename(&tmp, path)).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        at(path)(e)
    })
}

static OPEN: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());

/// Một lượt giải mã ảnh; trả lại khi bị hủy.
struct Turn;

impl Turn {
    fn wait() -> Turn {
        let open = OPEN.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut open = OPEN.1.wait_while(open, |n| *n >= AT_ONCE).unwrap_or_else(PoisonError::into_inner);
        *open += 1;
        Turn
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        *OPEN.0.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        OPEN.1.notify_one();
    }
}

/// Ảnh JPEG nửa trái đỏ, nửa phải xanh, kèm dấu "xoay 90 độ" như ảnh chụp dọc bằng điện thoại.
#[cfg(test)]
pub(crate) fn turned_jpeg(w: u32, h: u32) -> Vec<u8> {
    let pixels = image::RgbImage::from_fn(w, h, |x, _| image::Rgb(if x < w / 2 { [220, 0, 0] } else { [0, 0, 220] }));
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, 95);
    let turn = b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    encoder.set_exif_metadata(turn.to_vec()).unwrap();
    DynamicImage::from(pixels).write_with_encoder(encoder).unwrap();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Dir;
    use image::{Rgb, RgbImage, Rgba, RgbaImage};

    fn save(image: impl Into<DynamicImage>, format: ImageFormat) -> Vec<u8> {
        let mut out = Vec::new();
        image.into().write_to(&mut Cursor::new(&mut out), format).unwrap();
        out
    }

    /// Ảnh nhiễu, gần như không nén được.
    fn noise(w: u32, h: u32) -> RgbaImage {
        let mut n = 7u32;
        RgbaImage::from_fn(w, h, |_, _| {
            n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            Rgba([(n >> 24) as u8, (n >> 16) as u8, (n >> 8) as u8, 200])
        })
    }

    /// Mã QR vẽ bằng hai màu cho sẵn, mỗi ô 4 px, viền rộng `rim` ô.
    fn qr(text: &str, rim: usize, dark: Rgba<u8>, light: Rgba<u8>) -> RgbaImage {
        let code = qrcode::QrCode::new(text).unwrap();
        let (cells, wide) = (code.to_colors(), code.width());
        let side = ((wide + 2 * rim) * 4) as u32;
        RgbaImage::from_fn(side, side, |x, y| {
            let at = |px: u32| (px as usize / 4).checked_sub(rim).filter(|n| *n < wide);
            let on = at(x).zip(at(y)).is_some_and(|(x, y)| cells[y * wide + x] == qrcode::Color::Dark);
            if on { dark } else { light }
        })
    }

    #[test]
    fn a_qr_code_is_read_from_any_kind_of_screenshot() {
        const TEXT: &str = "otpauth://totp/Vi%20du:an?secret=GEZDGNBVGY3TQOJQ&issuer=Vi%20du";
        let (black, white, clear) = (Rgba([0, 0, 0, 255]), Rgba([255; 4]), Rgba([0; 4]));
        let all = [
            ("thường", qr(TEXT, 4, black, white)),
            ("cắt sát mép", qr(TEXT, 0, black, white)),
            ("nền trong", qr(TEXT, 4, black, clear)),
            ("nền tối", qr(TEXT, 4, white, black)),
            ("nền tối và trong", qr(TEXT, 0, white, clear)),
        ];
        for (name, image) in all {
            assert_eq!(read_qr(&save(image, ImageFormat::Png)).unwrap(), [TEXT], "{name}");
        }
    }

    /// Mã trên màn hình khác, chụp nghiêng, mờ và lấm tấm. Đọc ở cỡ thật thì trượt.
    #[test]
    fn a_blurry_phone_photo_is_read_at_half_size() {
        let text = "otpauth://totp/GitHub:RealTester?secret=JBSWY3DPEHPK3PXP&issuer=GitHub";
        assert_eq!(read_qr(include_bytes!("qr-mo.jpg")).unwrap(), [text]);
    }

    #[test]
    fn a_photo_without_a_qr_code_says_so() {
        assert!(matches!(read_qr(&save(RgbImage::new(200, 100), ImageFormat::Png)), Err(Error::NoQr)));
        assert!(matches!(read_qr("chữ".as_bytes()), Err(Error::BadImage)));
        assert!(matches!(read_qr(b"\0\0\0\x18ftypheic"), Err(Error::Heic)));
    }

    #[test]
    fn thumbs_are_made_once_until_the_photo_changes() {
        let dir = Dir::new();
        let (cache, file) = (dir.path("cache"), dir.write("Ảnh/bìa sách.png", &save(RgbImage::new(400, 200), ImageFormat::Png)));
        let first = thumb(&cache, &file, 100).unwrap();
        assert_eq!(image::image_dimensions(&first).unwrap(), (100, 50));
        assert_eq!(first.extension().unwrap(), "jpg");
        fs::write(&first, b"dau").unwrap();
        assert_eq!(fs::read(thumb(&cache, &file, 100).unwrap()).unwrap(), b"dau");
        assert_ne!(thumb(&cache, &file, 60).unwrap(), first);

        dir.write("Ảnh/bìa sách.png", &save(RgbImage::new(300, 300), ImageFormat::Png));
        assert_eq!(image::image_dimensions(thumb(&cache, &file, 100).unwrap()).unwrap(), (100, 100));
        assert!(fs::read_dir(&cache).unwrap().flatten().all(|e| !e.path().to_string_lossy().ends_with(".part")));
    }

    #[test]
    fn every_supported_kind_gets_a_thumb_and_small_photos_are_not_blown_up() {
        let dir = Dir::new();
        let formats = [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP, ImageFormat::Gif, ImageFormat::Bmp];
        for (n, format) in formats.into_iter().enumerate() {
            // Đuôi file cố ý sai: loại ảnh được nhận ra từ nội dung.
            let file = dir.write(&format!("{n}.dat"), &save(RgbImage::from_pixel(30, 20, Rgb([200, 40, 40])), format));
            let got = image::open(thumb(&dir.path("cache"), &file, 100).unwrap()).unwrap().to_rgb8();
            assert_eq!(got.dimensions(), (30, 20), "{format:?}");
            assert!(got.get_pixel(15, 10)[0].abs_diff(200) < 12, "{format:?}");
        }
        for bad in [&b"<svg/>"[..], b"", b"\x89PNG\r\n\x1a\nhong"] {
            let file = dir.write("hỏng.png", bad);
            assert!(matches!(thumb(&dir.path("cache"), &file, 100), Err(Error::BadImage)));
        }
        assert!(matches!(thumb(&dir.path("cache"), &dir.path("mất.png"), 100), Err(Error::NoFile(_))));
    }

    #[test]
    fn transparency_is_kept() {
        let dir = Dir::new();
        let mut logo = RgbaImage::from_pixel(200, 200, Rgba([10, 20, 30, 255]));
        logo.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
        let solid = dir.write("đặc.png", &save(RgbaImage::from_pixel(9, 9, Rgba([1, 2, 3, 255])), ImageFormat::Png));
        let clear = dir.write("trong.webp", &save(logo, ImageFormat::WebP));
        assert_eq!(thumb(&dir.path("cache"), &solid, 100).unwrap().extension().unwrap(), "jpg");
        let got = thumb(&dir.path("cache"), &clear, 200).unwrap();
        assert_eq!(got.extension().unwrap(), "png");
        assert_eq!(image::open(got).unwrap().to_rgba8().get_pixel(0, 0)[3], 0);
    }

    #[test]
    fn portrait_photos_stand_upright() {
        let dir = Dir::new();
        let bytes = turned_jpeg(80, 40);
        let file = dir.write("a.jpg", &bytes);
        let upright = |p: DynamicImage| {
            let p = p.to_rgb8();
            assert_eq!(p.dimensions(), (40, 80));
            assert!(p.get_pixel(20, 10)[0] > 150 && p.get_pixel(20, 70)[2] > 150);
        };
        upright(image::open(thumb(&dir.path("cache"), &file, 100).unwrap()).unwrap());
        let packed = pack(bytes).unwrap();
        assert_eq!((packed.w, packed.h), (40, 80));
        upright(image::load_from_memory(&packed.bytes).unwrap());
    }

    #[test]
    fn a_file_that_claims_to_be_huge_is_refused_before_decoding() {
        let mut bytes = save(RgbImage::new(1, 1), ImageFormat::Bmp);
        bytes[18..22].copy_from_slice(&60_000u32.to_le_bytes());
        bytes[22..26].copy_from_slice(&60_000u32.to_le_bytes());
        assert!(matches!(pack(bytes), Err(Error::TooLarge)));
    }

    #[test]
    fn photos_that_already_fit_keep_every_byte() {
        let bytes = save(RgbImage::new(SIDE, 10), ImageFormat::Gif);
        let got = pack(bytes.clone()).unwrap();
        assert_eq!(got, Packed { bytes, mime: "image/gif", ext: "gif".into(), w: SIDE, h: 10 });
        assert!(matches!(pack(b"khong phai anh".to_vec()), Err(Error::BadImage)));
    }

    #[test]
    fn files_that_are_not_photos_are_kept_as_they_are() {
        let pdf = b"%PDF-1.7 noi dung".to_vec();
        let got = keep("Báo giá v2.PDF", pdf.clone()).unwrap();
        assert_eq!(got, Packed { bytes: pdf, mime: "application/octet-stream", ext: "pdf".into(), w: 0, h: 0 });
        assert_eq!(keep("xe.txt", b"BMW X5".to_vec()).unwrap().ext, "txt");
        assert_eq!(keep("README", b"BM la gi".to_vec()).unwrap().ext, "");
        assert!(matches!(keep("xe.bmp", b"BMW X5".to_vec()), Err(Error::BadImage)));
        assert!(matches!(keep("a.txt", vec![]), Err(Error::Empty)));
        assert!(matches!(keep("phim.mp4", vec![1; BYTES + 1]), Err(Error::TooHeavy(_))));
        assert!(Error::TooHeavy(8_000_001).to_string().contains("9 MB"));
    }

    #[test]
    fn photos_are_known_by_their_content_and_bad_ones_are_refused() {
        // Điện thoại có khi đưa ảnh mà không kèm đuôi file, và ảnh tải về hay mang đuôi sai.
        let photo = save(RgbImage::new(4, 3), ImageFormat::WebP);
        for name in ["1000012345", "a.jpg", "a.dat"] {
            let got = keep(name, photo.clone()).unwrap();
            assert_eq!((got.mime, &*got.ext, got.w, got.h), ("image/webp", "webp", 4, 3), "{name}");
        }
        for name in ["a.jpg", "a.SVG", "a.avif", "a.tiff"] {
            assert!(matches!(keep(name, b"hong roi".to_vec()), Err(Error::BadImage)), "{name}");
        }
        assert!(matches!(keep("a.jpg", b"\0\0\0\x18ftypheic\0\0\0\0".to_vec()), Err(Error::Heic)));
        assert!(matches!(keep("a.HEIC", b"gi do".to_vec()), Err(Error::Heic)));
    }

    #[test]
    fn large_photos_shrink_to_the_limits() {
        let flat = pack(save(RgbImage::from_pixel(4000, 1000, Rgb([250, 250, 250])), ImageFormat::Bmp)).unwrap();
        assert_eq!((flat.mime, flat.w, flat.h), ("image/png", 2560, 640));

        let busy = DynamicImage::from(noise(3000, 1500)).to_rgb8();
        let busy = pack(save(busy, ImageFormat::Png)).unwrap();
        assert_eq!((busy.mime, busy.w), ("image/jpeg", 2560));

        let clear = pack(save(noise(2560, 1600), ImageFormat::Png)).unwrap();
        assert_eq!(clear.mime, "image/png");
        assert!(clear.bytes.len() <= BYTES && clear.w < 2560, "{} {}", clear.bytes.len(), clear.w);
    }

    #[test]
    fn a_full_cache_drops_its_oldest_thumbs_first() {
        let dir = Dir::new();
        let now = std::time::SystemTime::now();
        for n in 0..10u64 {
            let path = dir.write(&format!("cache/{n}.jpg"), &[0; 100]);
            let file = File::options().write(true).open(path).unwrap();
            file.set_modified(now - std::time::Duration::from_secs(100 - n)).unwrap();
        }
        assert_eq!(sweep_thumbs(&dir.path("cache"), 1000).unwrap(), 0);
        assert_eq!(sweep_thumbs(&dir.path("cache"), 900).unwrap(), 300);
        assert!(!dir.path("cache/2.jpg").exists() && dir.path("cache/3.jpg").exists());
        assert_eq!(sweep_thumbs(&dir.path("chưa có"), 1).unwrap(), 0);
    }
}
