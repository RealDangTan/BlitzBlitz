# App tự cập nhật từ trang Release trên GitHub

Người dùng yêu cầu ngày 27/12/2026: khỏi phải lên GitHub tải bản mới rồi cài tay, trên cả PC lẫn điện thoại. Hướng dưới đây được chốt cùng ngày.

## Cách chạy

- Mỗi Release kèm thêm `ban-moi.json`: số bản, vài dòng "có gì mới" bằng hai thứ tiếng, cỡ và băm của từng file cài. App hỏi file này lúc mở và sau mỗi 6 giờ.
- Có bản mới thì tải sẵn ở nền. Điện thoại chỉ tự tải khi mạng không tính tiền theo dung lượng.
- **App không bao giờ tự cài.** Lúc cài thì app phải tắt, và tắt sai lúc là lỡ một lời nhắc. App hiện một thẻ, người dùng bấm "Cập nhật" mới cài.
- Trước khi cài thì sao lưu dữ liệu. Không sao lưu được thì không cài.
- Hỏi GitHub chỉ là tải một file tĩnh công khai: không cần tài khoản, không gửi gì về người dùng, không thể phát sinh tiền.

## Chữ ký

`ban-moi.json` được ký bằng một khóa ed25519 chỉ nằm trên PC của người làm app. Khóa công khai ghim trong `ai/src/update.rs`. App bỏ qua tin sai chữ ký, bản không mới hơn bản đang chạy, và file cài sai băm. Nhờ vậy ai chiếm được tài khoản GitHub cũng không đẩy được chương trình lạ vào máy người dùng.

**Mất khóa** (`.tools/khoa-cap-nhat.pem`) thì app đã cài không nhận bản mới nào nữa, mọi người phải cài tay một lần. **Lộ khóa** thì phải ra bản mới với khóa khác ngay. Vì vậy khóa không được lên GitHub, kể cả vào Secrets: CI dựng file, còn ký là việc làm trên PC.

## Từng máy

| Máy | Bấm "Cập nhật" thì |
|---|---|
| Windows, bản cài đặt | Chạy bộ cài với `/P /UPDATE /R`: một cửa sổ nhỏ, không hỏi gì, rồi tự mở lại app |
| Windows, `BlitzBlitz.exe` chạy thẳng | Mở trang tải. Nhận ra nhờ không có `uninstall.exe` nằm cạnh |
| Android 12 trở lên | Lần đầu xin quyền cài ứng dụng. Theo tài liệu Android, app tự cập nhật chính nó thì các lần sau không bị hỏi lại |
| Android 7 tới 11 | Android hỏi mỗi lần |

Android tắt app khi cài và không cho app tự mở lại. APK phải cùng khóa ký với bản đang cài, xem [android.md](../android.md).

## Các lựa chọn đã xét

- **`tauri-plugin-updater`**: không cài được trên Android, nên vẫn phải viết phần đó, và thành hai đường cập nhật khác nhau.
- **Hỏi API của GitHub** (`/releases/latest`): không có chữ ký, và giới hạn số lần hỏi theo địa chỉ mạng.
- **Google Play, Microsoft Store**: tự lo hết phần này, nhưng cần tài khoản nhà phát triển, và Play thu phí.
- **Tự cài lúc máy rảnh**: đỡ một lần bấm, nhưng có thể làm lỡ lời nhắc.

## Về sau

Google sẽ siết việc cài app ngoài Play trên toàn cầu trong năm 2027. Khi đó mọi file APK, dù cài tay hay tự cập nhật, đều cần người làm app đăng ký với Google. Loại tài khoản miễn phí chỉ cho tối đa 50 máy.
