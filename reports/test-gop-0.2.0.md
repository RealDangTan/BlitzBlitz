# Đợt test gộp cho v0.2.0, 25/12/2026

## Trong đợt này

Main xếp khối, ảnh bìa và Kết quả nổi bật trong Profile. Khung chat Zét có giọng nói, Lịch sử, Tracing và ghi đúng giờ hạn. Thẻ nhắc trên desktop đứng riêng, kéo được. Thẻ nhắc phủ màn hình trên Android. Chọn thứ cho habit và viền focus chỉ quanh ô.

## Lỗi tìm thấy, đã sửa và thử lại

- Bảy chỗ trong Profile không biên dịch.
- Sửa khối mà để trống tên nhóm hoặc vị trí thì mất chữ, không báo gì. Hai chỗ cùng kiểu ở ô sở thích và liên hệ cũng đã sửa.
- Trên điện thoại, từ Kết quả về Main bị nhảy chỗ cuộn.

## Đã qua

- Clippy và test của mọi crate. Bản dịch đủ 4000 câu.
- Exe thật: mở dữ liệu của v0.1.0, tắt mở lại, Thêm nhanh, kéo xếp, thẻ nhắc và phím `. Lỡ mở lại bằng v0.1.0 thì dữ liệu vẫn còn.
- Trên bản demo: Profile ở máy tính, điện thoại, tablet, bản tối và tiếng Anh; khung chat; chọn thứ cho habit; các bài thử chung.

## Chưa thử

- **Điện thoại Android thật:** cài APK, 12 widget, thẻ nhắc phủ màn hình (khóa máy, đang dùng app khác, khởi động lại).
- **Giọng nói** với micro thật, **Tracing** với Codex, Claude và API thật, MCP.
- **Đồng bộ** qua server thật, gồm cả thứ đã chọn của habit.
- Kéo thẻ nhắc sang màn hình thứ hai.
