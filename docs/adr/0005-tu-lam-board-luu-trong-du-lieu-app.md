# Tự làm Board bằng Rust, lưu trong dữ liệu của app

Board cần gắn được với Task thật và mở được trên mọi Device. Ta tự làm một mặt vẽ nhỏ với đúng 8 món trong khay: bút, ghi chú, hình, chữ, mũi tên, sticker, ảnh, task. (Sticker thêm ngày 27/12/2026. Bản đầu có thêm món "chọn"; người dùng bỏ ngày 24/12/2026 vì không cầm gì đã là chọn.) Từng nét và từng món được lưu trong SQLite như mọi dữ liệu khác, và người dùng xuất ra file khi cần.

## Các lựa chọn đã xét

- **Nhúng Excalidraw**: có ngay mọi tính năng, nhưng thừa so với nhu cầu, bắt buộc kéo theo React, và font viết tay mặc định thiếu nhiều chữ tiếng Việt (ơ, ư, ạ, ế).
- **Mỗi Board là một file trên ổ đĩa**: dễ mang đi, nhưng hai máy cùng vẽ thì đụng nhau ở mức cả file, đúng lỗi đã tránh trong ADR 0002.

## Hệ quả

- Luồng 5.4 trong bản thiết kế ghi "Tự lưu thành một file board". ADR này thay cho bước đó.
- Trong dock, Board vẫn hiện theo thư mục và file như bản vẽ, nhưng đó là cách sắp xếp trong app.
- Xóa ghi chú trên Board thì Task sinh ra từ nó vẫn còn.
- Hình và sticker lưu bằng tên (`look`), còn nét vẽ nằm trong app, ở `core/src/shape.rs` và `core/src/stamp.rs`. Bản app cũ gặp tên lạ thì vẽ một hình thay thế, nên thêm hình không cần đổi dữ liệu; nhưng đã phát hành rồi thì không đổi tên `look` nữa.
- Board mặc định chỉ ở máy này; người dùng đưa từng board hoặc cả thư mục lên cloud (25/12/2026). Lý do và luật gửi ở [ADR 0002](0002-sqlite-moi-may-gop-theo-tung-o.md).
