# Code của người khác

## tinyasr

Bộ nghe giọng nói của Telegram, chạy ngay trong app trên cả Windows lẫn Android. `ai/src/voice.rs` là nơi duy nhất gọi nó.

- Nguồn: https://github.com/dkaraush/tinyasr, commit `c2e03f26442ab2e4b9e14c3919a85eede2f86d84` (29/12/2026), giấy phép Apache 2.0.
- `LICENSE` giữ y nguyên. `Cargo.toml` được viết gọn lại: bỏ bản `staticlib` và phần đăng lên crates.io, tắt cảnh báo.
- `src/` chỉ sửa một điều: `Word` có thêm `lp`, cho biết model chắc tới đâu về từ đó. App cần nó để ghép hai tiếng trong một câu. Bản gốc tính số này trong `text.rs` nhưng không đưa ra ngoài, và chỉ tính cho mẩu cuối của từ. Tìm chữ `BlitzBlitz` và `lp` trong `src/` là thấy mọi chỗ sửa.
- Chép vào đây vì hai lý do. Bản 0.1.0 trên crates.io ra trước khi tác giả đổi giấy phép nên vẫn là GPL, không đi cùng app MIT được. Kho git của họ nặng 2 GB vì chứa cả model, nên không trỏ thẳng tới đó.
- Lên bản mới: chép lại `src/` và `LICENSE` của commit mới, thêm lại `lp`, đổi commit ở trên, rồi xem lại địa chỉ model trong `ai/src/voice.rs` và danh sách tiếng trong `core/src/tongue.rs`.
