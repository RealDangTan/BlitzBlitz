//! Mọi lệnh phần nền nhận, ngoài `open`, `act`, `undo`, `set_local` mà [`App`](crate::app::App) đã lo.
//!
//! Lỗi luôn là một câu tiếng Việt nói được cho người dùng. Trong trình duyệt thường, phần lớn lệnh trả lỗi
//! "Chỗ này chỉ chạy trong app trên máy".

use super::{broken, call, photo, send_bytes};
use blitz_core::act::{Draft, Later};
use blitz_core::remind::Reminder;
pub use blitz_core::wire::*;
use blitz_core::{Id, Millis};
use serde_json::json;
use wasm_bindgen_futures::JsFuture;

type Got<T> = Result<T, Oops>;

// ---- File trong Linked folder

/// Các ổ đĩa, Desktop, Documents.
pub async fn roots() -> Got<Vec<Root>> {
    call("roots", json!({})).await
}

/// Thư mục con của một thư mục trên máy.
pub async fn dirs(path: &str) -> Got<Vec<DirInfo>> {
    call("dirs", json!({ "path": path })).await
}

/// Nối một Project với thư mục trên máy này. `None` là bỏ nối; file trong đó không bị đụng tới.
pub async fn link(project: &str, path: Option<&str>) -> Got<()> {
    call("link", json!({ "project": project, "path": path })).await
}

pub async fn tree(project: &str) -> Got<Tree> {
    call("tree", json!({ "project": project })).await
}

pub async fn read_text(project: &str, path: &str) -> Got<TextFile> {
    call("read_text", json!({ "project": project, "path": path })).await
}

/// Mở bằng app mặc định của máy.
pub async fn open_file(project: &str, path: &str) -> Got<()> {
    call("open_file", json!({ "project": project, "path": path })).await
}

/// Mở thư mục chứa file và chọn sẵn file đó.
pub async fn reveal_file(project: &str, path: &str) -> Got<()> {
    call("reveal_file", json!({ "project": project, "path": path })).await
}

/// Chép một file người dùng vừa kéo vào Linked folder, từng khúc để file lớn không chiếm hết bộ nhớ.
/// Trả về đường dẫn của file mới, tính từ gốc.
pub async fn import(project: &str, file: &web_sys::File) -> Got<String> {
    const PIECE: f64 = 4_000_000.0;
    let ticket: String = call("import_start", json!({ "project": project, "name": file.name() })).await?;
    let mut at = 0.0;
    while at < file.size() {
        let end = (at + PIECE).min(file.size());
        let piece = file.slice_with_f64_and_f64(at, end).map_err(broken)?;
        let bytes = js_sys::Uint8Array::new(&JsFuture::from(piece.array_buffer()).await.map_err(broken)?).to_vec();
        let _: () = send_bytes("import_piece", &ticket, &bytes).await?;
        at = end;
    }
    call("import_end", json!({ "ticket": ticket })).await
}

// ---- Ảnh và file cất trong app: ảnh đại diện, ảnh dán vào task hay Board

/// Cất một ảnh hoặc một file nhỏ, trả về id của bản ghi `Media`. Ảnh thì hiện lại bằng `bridge::url("media/<id>")`.
pub async fn media_add(file: &web_sys::Blob, name: &str) -> Got<Id> {
    send_bytes("media_add", name, &photo::ready(file, name).await?).await
}

/// Lưu một ảnh PNG vào thư viện ảnh của điện thoại. Chỉ app Android có lệnh này.
pub async fn picture_save(file: &web_sys::Blob, name: &str) -> Got<()> {
    let bytes = js_sys::Uint8Array::new(&JsFuture::from(file.array_buffer()).await.map_err(broken)?).to_vec();
    send_bytes("picture_save", name, &bytes).await
}

/// Mở một file đã cất bằng app mặc định của máy.
pub async fn open_media(id: &str) -> Got<()> {
    call("open_media", json!({ "id": id })).await
}

/// Kéo một file đã cất ra app khác. Gọi lúc người dùng còn đang giữ chuột; thả xong thì mới có câu trả lời.
pub async fn drag_out(id: &str) -> Got<()> {
    call("drag_out", json!({ "id": id })).await
}

// ---- Mã xác thực hai lớp

/// Thêm bằng khóa hoặc link `otpauth://`. `name` là tên người dùng gõ, dùng khi trong đó không ghi tên.
pub async fn otp_add(name: &str, text: &str) -> Got<CodesAdded> {
    call("otp_add", json!({ "name": name, "text": text })).await
}

/// Thêm bằng ảnh có mã QR. Ảnh chỉ được đọc, không cất lại.
pub async fn otp_photo(name: &str, photo: &web_sys::File) -> Got<CodesAdded> {
    send_bytes("otp_photo", name, &photo::ready(photo, &photo.name()).await?).await
}

/// Mã đang đúng. Phần nền chép luôn nó vào clipboard.
pub async fn otp_code(id: &str) -> Got<CodeNow> {
    call("otp_code", json!({ "id": id })).await
}

pub async fn otp_remove(id: &str) -> Got<()> {
    call("otp_remove", json!({ "id": id })).await
}

/// Mã QR để chép sang app xác thực khác, dạng SVG. Có khóa bên trong nên Windows Hello hỏi trước.
pub async fn otp_export(id: &str) -> Got<String> {
    call("otp_export", json!({ "id": id })).await
}

// ---- AI

/// Mỗi công cụ đã đăng nhập chưa. Mất vài giây.
pub async fn ai_state() -> Got<AiState> {
    call("ai_state", json!({})).await
}

/// Mở trang đăng nhập chính chủ của công cụ và đợi xong.
pub async fn ai_login(kind: AiTool) -> Got<AiLogin> {
    call("ai_login", json!({ "kind": kind })).await
}

/// Đọc ngày, giờ, tag trong một câu gõ nhanh. Không cần AI, chạy ngay trên máy.
pub async fn quick(text: &str) -> Got<Draft> {
    call("quick", json!({ "text": text })).await
}

/// `board` là board đang mở lúc gửi, để AI vẽ vào đúng chỗ; `Some("")` là ở màn Board mà chưa mở board nào. `calls` là những lần dùng công cụ ngoài mà người dùng vừa cho phép.
pub async fn ai_chat(turns: &[Turn], board: Option<&str>, calls: &[LinkCall]) -> Got<Plan> {
    call("ai_chat", json!({ "turns": turns, "board": board, "calls": calls })).await
}

/// Đọc một câu vừa nói ngay trên máy: ngày giờ, mức quan trọng, thư mục, tag. Không cần AI.
pub async fn spoken(said: &str) -> Got<Draft> {
    call("spoken", json!({ "said": said })).await
}

/// Nhờ AI đọc lại câu nói đó, mỗi task trong câu là một lệnh thêm. Không có lệnh nào là AI không trả lời được.
pub async fn ai_draft(said: &str) -> Got<Plan> {
    call("ai_draft", json!({ "said": said })).await
}

/// Sắp một file viết về mình theo khung của MYSELF.md, trả về Markdown.
pub async fn ai_myself(text: &str) -> Got<String> {
    call("ai_myself", json!({ "text": text })).await
}

/// Dừng câu trả lời đang chờ.
pub async fn ai_stop() -> Got<()> {
    call("ai_stop", json!({})).await
}

/// Những cuộc trò chuyện với Zét đã cất trên máy này, cuộc vừa nói đứng trước.
pub async fn chats() -> Got<Vec<ChatSaved>> {
    call("chats", json!({})).await
}

pub async fn chat_keep(chat: &ChatSaved) -> Got<()> {
    call("chat_keep", json!({ "chat": chat })).await
}

pub async fn chat_forget(id: &str) -> Got<()> {
    call("chat_forget", json!({ "id": id })).await
}

/// Những lần gọi AI gần đây, cho nút Tracing.
pub async fn ai_traces() -> Got<Tracing> {
    call("ai_traces", json!({})).await
}

// ---- AI qua API

/// Thử khóa với máy chủ rồi cất vào nơi giữ khóa của máy. Khóa trống là bỏ khóa đang có.
pub async fn api_key(base: &str, key: &str) -> Got<AiLogin> {
    call("api_key", json!({ "base": base, "key": key })).await
}

/// Những model mà máy chủ này đang có.
pub async fn api_models(base: &str) -> Got<Vec<AiModel>> {
    call("api_models", json!({ "base": base })).await
}

// ---- MCP

/// Hỏi một hệ thống ngoài xem nó có công cụ gì. `secret` là mã vừa gõ; `None` thì dùng mã đã cất.
pub async fn link_read(id: &str, at: &str, secret: Option<&str>) -> Got<Vec<LinkTool>> {
    call("link_read", json!({ "id": id, "at": at, "secret": secret })).await
}

/// Xóa mã truy cập đã cất của một hệ thống ngoài.
pub async fn link_forget(id: &str, at: &str) -> Got<()> {
    call("link_forget", json!({ "id": id, "at": at })).await
}

/// Cửa cho hệ thống khác gọi vào app này.
pub async fn door() -> Got<Door> {
    call("door", json!({})).await
}

/// Đoạn chữ để dán vào nơi muốn nối. Trong đó có mã khóa, nên chỉ lấy khi người dùng bấm chép.
pub async fn door_words(how: DoorFor) -> Got<String> {
    call("door_words", json!({ "how": how })).await
}

/// Đổi mã khóa. Nơi nào đang dùng mã cũ thì phải dán lại.
pub async fn door_renew() -> Got<()> {
    call("door_renew", json!({})).await
}

// ---- Giọng nói

/// Các tiếng đi kèm lệnh, vì người dùng có thể vừa đổi mà phần nền chưa kịp nhận.
pub async fn voice_pack(tongues: &[String]) -> Got<VoicePack> {
    call("voice_pack", json!({ "tongues": tongues })).await
}

/// Tải gói nghe. Tiến độ tới qua `App::voice`.
pub async fn voice_get(tongues: &[String]) -> Got<()> {
    call("voice_get", json!({ "tongues": tongues })).await
}

pub async fn voice_stop() -> Got<()> {
    call("voice_stop", json!({})).await
}

pub async fn voice_remove() -> Got<()> {
    call("voice_remove", json!({})).await
}

/// Nghe một đoạn WAV 16 kHz một kênh và trả về chữ, bằng gói trên máy hoặc qua API tùy cài đặt.
pub async fn voice_hear(wav: &[u8]) -> Got<String> {
    send_bytes("voice_hear", "noi.wav", wav).await
}

/// Thôi nghe câu đang dở.
pub async fn voice_quiet() -> Got<()> {
    call("voice_quiet", json!({})).await
}

// ---- Ghép máy

pub async fn pairing() -> Got<Pairing> {
    call("pairing", json!({})).await
}

/// Bật đồng bộ trên máy đầu tiên.
pub async fn pair_first(server: &str) -> Got<()> {
    call("pair_first", json!({ "server": server })).await
}

pub async fn pair_code() -> Got<PairCode> {
    call("pair_code", json!({})).await
}

/// Ghép máy này vào bằng mã của máy kia.
pub async fn pair_join(code: &str) -> Got<()> {
    call("pair_join", json!({ "code": code })).await
}

pub async fn pair_rename(name: &str) -> Got<()> {
    call("pair_rename", json!({ "name": name })).await
}

/// Bỏ ghép một máy. Dữ liệu trên máy đó vẫn còn.
pub async fn pair_remove(id: &str) -> Got<()> {
    call("pair_remove", json!({ "id": id })).await
}

pub async fn sync_now() -> Got<()> {
    call("sync_now", json!({})).await
}

// ---- Sao lưu

pub async fn backup_now() -> Got<Backup> {
    call("backup_now", json!({})).await
}

pub async fn backups() -> Got<Vec<Backup>> {
    call("backups", json!({})).await
}

/// Lấy lại một bản sao lưu. App tự cất bản hiện tại trước.
pub async fn restore(path: &str) -> Got<()> {
    call("restore", json!({ "path": path })).await
}

pub async fn open_backups() -> Got<()> {
    call("open_backups", json!({})).await
}

// ---- Cửa sổ

/// Điều khiển cửa sổ đang gọi lệnh.
pub async fn win(what: Win) -> Got<()> {
    call("win", json!({ "what": what })).await
}

/// Mở cửa sổ chính ở một chỗ.
pub async fn open_main(go: Option<Go>) -> Got<()> {
    call("open_main", json!({ "go": go })).await
}

// ---- Desktop ngoài app. Mỗi màn hình có một cửa sổ trong suốt; chỗ trống trên đó cho chuột đi xuyên qua.

/// Cửa sổ desktop đang gọi nằm ở đâu.
pub async fn desk() -> Got<DeskInfo> {
    call("desk", json!({})).await
}

/// Những vùng nhận chuột, `[x, y, rộng, cao]` theo px giao diện. `hold` là đang kéo: cả cửa sổ nhận chuột.
/// Trống và không `hold` thì cửa sổ tự ẩn cho nhẹ máy.
pub async fn hit(zones: &[[f64; 4]], hold: bool) -> Got<()> {
    call("hit", json!({ "zones": zones, "hold": hold })).await
}

/// Thứ đang kéo ở cửa sổ này đã sang màn hình khác: nhờ cửa sổ bên đó vẽ. `None` là nó đã về, hoặc đã được thả. Trả về bên
/// đó đã có cửa sổ để vẽ chưa.
pub async fn drift(now: Option<&Drift>) -> Got<bool> {
    call("drift", json!({ "now": now })).await
}

/// Báo thanh widget của cửa sổ này đang mở hay đóng, để phần nền biết lúc nào cần báo vị trí chuột.
pub async fn bar(open: bool) -> Got<()> {
    call("bar", json!({ "open": open })).await
}

/// Lấy bàn phím về cửa sổ này, để gõ được ngay vào ghi chú.
pub async fn focus() -> Got<()> {
    call("focus", json!({})).await
}

/// Trả bàn phím về app người dùng đang dùng ngay trước lần [`focus`] gần nhất.
pub async fn give_back() -> Got<()> {
    call("give_back", json!({})).await
}

/// Người dùng đã không chạm chuột hay bàn phím bao nhiêu giây, tính trên cả máy.
pub async fn idle() -> Got<u32> {
    call("idle", json!({})).await
}

/// Bài đang phát ở app nghe nhạc của máy. `None` là không có app nào đang mở nhạc.
pub async fn song() -> Got<Option<Song>> {
    call("song", json!({})).await
}

/// Bấm nút của app nghe nhạc đó.
pub async fn dial(what: Dial) -> Got<()> {
    call("dial", json!({ "what": what })).await
}

/// Những lời nhắc đang chờ người dùng trả lời.
pub async fn due() -> Got<Vec<Reminder>> {
    call("due", json!({})).await
}

/// Người dùng đã trả lời hoặc đóng thẻ nhắc này.
pub async fn due_close(id: &str) -> Got<()> {
    call("due_close", json!({ "id": id })).await
}

/// Mở trang của Android để cho thẻ nhắc phủ màn hình. Máy tính không cần.
pub async fn ring_allow() -> Got<()> {
    call("ring_allow", json!({})).await
}

/// Mở trang của Android để app chạy không giới hạn pin. Máy tính không cần.
pub async fn power_allow() -> Got<()> {
    call("power_allow", json!({})).await
}

// ---- Bản mới của app. Tiến độ tới qua `App::update`

/// Hỏi có bản mới không, rồi tải luôn nếu được phép.
pub async fn update_check() -> Got<bool> {
    call("update_check", json!({})).await
}

/// Tải nốt nếu cần, sao lưu, rồi cài. Cài được thì app tắt trước khi hàm này kịp trả về.
pub async fn update_go() -> Got<()> {
    call("update_go", json!({})).await
}

/// Ẩn thẻ báo tới lần chạy app sau.
pub async fn update_later() -> Got<()> {
    call("update_later", json!({})).await
}

/// Báo lại một Habit. Trả về giờ sẽ nhắc. Lời nhắc đang hiện của nó coi như đã trả lời.
pub async fn habit_later(id: &str, to: Later) -> Got<Millis> {
    call("habit_later", json!({ "id": id, "to": to })).await
}

/// Báo thẻ nhắc của cửa sổ desktop này đang hiện hay không. Đang hiện thì phần nền giữ phím ` để đóng nó.
pub async fn card(open: bool) -> Got<()> {
    call("card", json!({ "open": open })).await
}
