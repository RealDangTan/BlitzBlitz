# Đồng bộ qua Cloudflare Durable Object, chỉ dùng gói miễn phí

Người dùng muốn sửa ở máy này thì máy kia thấy ngay, không cần hai máy cùng bật, và **không trả một đồng nào**. Mỗi Device giữ một WebSocket tới một Durable Object có SQLite: máy lưu tại chỗ, gửi thay đổi lên, server lưu lại rồi đẩy sang các máy khác. Máy đang tắt sẽ nhận bù khi mở lại.

## Các lựa chọn đã xét

- **Google Drive**: không cần server, nhưng người dùng thấy phiền và không có realtime.
- **Gom thay đổi, gửi mỗi 30 giây tới 2 phút (Worker + D1)**: đơn giản hơn, nhưng luôn trễ.
- **Thêm R2 để chứa ảnh và file lớn**: chứa được nhiều hơn, nhưng là phần duy nhất có thể tính tiền khi vượt mức miễn phí. Bị loại vì lý do đó.
- **Gửi thẳng giữa các máy qua Wi-Fi**: không giới hạn dung lượng, nhưng hai máy phải cùng bật. Có thể thêm sau cho file nặng.

## Hệ quả

- Ảnh và file Synced nằm trong Durable Object cùng với chữ. Giới hạn theo tài liệu Cloudflare đọc ngày 23/12/2026: 5 GB tổng, 1 GB mỗi object, 8 MB mỗi file. Vì vậy phần chữ và phần ảnh nằm ở các object khác nhau.
- Ảnh trên Board được gửi dưới dạng bản nén, cạnh dài khoảng 2.560 px. Ảnh gốc ở lại PC. File trên 8 MB, thường là video, không đồng bộ được: app nói rõ file nào quá lớn và để nó ở PC-only.
- Hết mức trong ngày thì Cloudflare báo lỗi chứ không tính tiền. App phải coi đó như mất mạng và gửi lại sau.
- Khi đang kéo, vẽ hoặc gõ thì server chỉ chuyển tiếp. Chỉ lưu lúc thả tay, hoặc ngừng gõ khoảng 1 giây.
- Không có tài khoản: PC tạo một khóa bí mật, máy khác quét mã QR để nối vào. Mã đó chính là chìa khóa, ai có là vào được.

## Chốt khi viết code (24/12/2026)

- **Server viết bằng TypeScript**, khoảng vài trăm dòng trong `server/`. Tài liệu của thư viện Rust không nói rõ cách để WebSocket ngủ mà vẫn giữ kết nối, còn bản TypeScript thì có sẵn. Server chỉ cất và chuyển gói tin nên không cần dùng chung kiểu dữ liệu với `core`.
- **Mã hóa đầu cuối ngay từ đầu** (XChaCha20-Poly1305). Cloudflare chỉ thấy các gói đã khóa và tên phòng; tên phòng là băm của khóa nên không suy ngược ra khóa được.
- Ảnh chia khúc 512 KB, nằm ở các object riêng ("kệ"), mỗi kệ tối đa 900 MB, tổng tối đa 4,5 GB, để luôn dưới mức miễn phí.
- Ảnh người dùng đưa vào được chỉnh trước khi cất: xoay đúng chiều, cạnh dài tối đa 2.560 px, dưới 8 MB. SVG, AVIF và ICO thì giao diện đổi sang PNG hoặc WebP trước, vì phần nền không đọc được ba loại đó. File gốc không bị đụng tới.
- Giữ kết nối bằng ping của giao thức WebSocket, không đánh thức object nên không tốn mức miễn phí.
- Gỡ một Device thì máy đó thôi nhận và gửi, nhưng khóa chung không đổi. Mất máy thật thì nên bật đồng bộ lại từ đầu để có khóa mới.
- Đã chạy trên Cloudflare thật ngày 24/12/2026, hai máy ảo cùng nằm trên PC của người dùng (`sync/tests/cloudflare.rs`): sửa ở máy này thì máy kia thấy sau khoảng 60 ms, ảnh 1,3 MB mất khoảng 2 giây, phòng ngủ khi yên và lần sửa đầu tiên sau đó cũng chỉ 64 ms. Chưa đo với điện thoại thật và mạng di động.

## Đổi ngày 25/12/2026

Board và Profile không còn mặc định được gửi lên. Luật nằm ở cuối [ADR 0002](0002-sqlite-moi-may-gop-theo-tung-o.md). Server không đổi: nó vẫn chỉ cất và chuyển gói đã khóa.

## Đổi ngày 26/12/2026: lời nhắc cũng đồng bộ, và điện thoại nối cả khi app đã đóng

Người dùng bấm Xong ở máy tính mà điện thoại vẫn hiện thông báo cũ, bấm lần nữa thì hai máy trái nhau. Có hai nguyên nhân: Android đóng app là đứt kết nối, và "đã trả lời lời nhắc này" chỉ nằm ở từng máy.

- **Trả lời lời nhắc là dữ liệu.** `Task::heard` và `Habit::heard` nhớ lời nhắc tới lúc nào thì đã được trả lời; "Báo lại" của Habit nằm ở `Habit::snoozed`. Đóng, Báo lại hay Xong ở máy nào thì mọi máy cất thẻ. Trước khi ghi một lần bấm, máy xem lời nhắc đó còn hiệu lực không, nên bấm trên một thông báo cũ không ghi thêm gì.
- **Android giữ kết nối bằng foreground service.** Đã xét: FCM (cần dự án Firebase và đổi server), kiểm tra theo nhịp (WorkManager nhanh nhất là 15 phút một lần), và kiểu `dataSync` (chỉ được chạy 6 giờ một ngày). Service kiểu `specialUse` không bị giới hạn đó, không cần gì ở server, đổi lại có một thông báo thường trực và tốn thêm ít pin. Người dùng tắt được.
- Server không đổi.

## Đổi ngày 30/12/2026: người dùng tự dựng server bằng vài lần bấm

Người dùng thấy phần dựng server quá kỹ thuật với người mới. Server vẫn là của riêng từng người, trên gói miễn phí của họ, vì chủ dự án không đứng ra trả hay giữ dữ liệu cho ai.

- App dẫn từng bước và mở trang "Deploy to Cloudflare" với thư mục `server/` của repo này, thay cho Wrangler và dòng lệnh.
- Đổi lại, Cloudflare bắt đăng nhập GitHub hoặc GitLab để giữ một bản chép của mã nguồn, và bản chép đó không tự cập nhật. Vì vậy đổi giao thức thì server cũ vẫn phải nói chuyện được với app mới.
- Trên màn hình, server được gọi là "kho". Trong code và tài liệu vẫn là server.
- Đã đọc tài liệu của Cloudflare, chưa bấm thử với một tài khoản mới.
