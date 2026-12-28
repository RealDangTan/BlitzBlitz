# Khóa xác thực hai lớp nằm trong kho mật khẩu của Windows, không đồng bộ

Người dùng yêu cầu ngày 28/12/2026: một widget như Google Authenticator. Tính mã thì ngắn, phần khó là giữ khóa: ai có khóa của một tài khoản thì tạo được mã của nó mãi mãi. Người dùng đã duyệt cách dưới đây.

## Cách chạy

- Mã tính theo RFC 6238 ngay trên máy (`core/src/otp.rs`), không cần mạng. Nhận SHA-1, SHA-256, SHA-512, mã 6 tới 8 số, chu kỳ 5 tới 600 giây.
- **Mỗi khóa là một mục trong kho mật khẩu của Windows** (Credential Manager), cùng chỗ với khóa API. Tên mục là một số ngẫu nhiên, vì ai mở kho cũng đọc được tên mục.
- Dữ liệu của app chỉ có tên tài khoản và số chữ số của mã (`Local::codes`). Danh sách này không đồng bộ. Nó có trong bản sao lưu, còn khóa thì không.
- Chỉ phần nền (`shell/src/codes.rs`) đọc khóa và đổi danh sách. Giao diện chỉ nhận mã đang đúng. Zét và MCP không có đường nào tới khóa hay mã.
- Mã được chép kèm dấu báo Windows đừng giữ nó trong lịch sử clipboard (Win+V) và đừng gửi nó sang máy khác.
- Ảnh mã QR chỉ được đọc trong bộ nhớ, không cất lại.
- Xem mã thì không hỏi gì thêm. Hiện mã QR để chép sang app khác thì **luôn hỏi Windows Hello**, vì mã QR đó chứa khóa. Máy chưa có Windows Hello thì app không hiện mã QR.

## Cái giá phải trả

- Máy hỏng hay cài lại Windows là mất khóa. App nhắc điều này ngay sau khi thêm: cất mã khôi phục của trang web, và quét cùng mã QR đó bằng app xác thực trên điện thoại. Khôi phục bản sao lưu ở máy khác thì còn tên tài khoản, thêm lại khóa là dùng tiếp.
- Phần mềm độc hại chạy bằng chính tài khoản Windows của người dùng vẫn đọc được kho này. Windows không có chỗ nào chặn được việc đó mà vẫn cho app tính mã.
- Để mã cùng máy với mật khẩu thì lớp bảo vệ thứ hai yếu đi. Tài khoản quan trọng nhất nên để mã trên điện thoại.
- Gỡ app thì các mục trong kho vẫn còn, như khóa API. Muốn hết hẳn thì xóa từng tài khoản trong widget trước khi gỡ.
- Google không công bố dạng của mã QR "Chuyển tài khoản". Họ đổi thì phần đọc trong `otp.rs` có thể hỏng; thêm từng tài khoản vẫn chạy.

## Thư viện thêm vào

- `rqrr` đọc mã QR trong ảnh. App đã có `qrcode`, nhưng thư viện đó chỉ vẽ.
- `arboard` chép chữ vào clipboard kèm dấu không lưu lịch sử. Trang web không làm được việc này.

## Các lựa chọn đã xét

- **Đồng bộ giữa các máy**: bỏ. Ai có mã ghép máy sẽ lấy được mọi khóa, và gỡ một máy ra cũng không đổi được mã ghép đó.
- **Cất trong dữ liệu của app, tự mã hóa**: bỏ. Khóa để mở phần mã hóa đó lại phải nằm ở đâu đó trên cùng máy.
- **Hỏi Windows Hello mỗi lần xem mã**: bỏ. Chậm hơn hẳn việc cầm điện thoại lên, nên người dùng sẽ không dùng widget.
- **Bản Android**: người dùng bỏ, vì điện thoại đã có nhiều app xác thực.
