# MCP hai chiều

MCP là cách chung để các hệ thống AI dùng công cụ của nhau. Người dùng muốn nối app với những hệ thống khác về sau, và ngày 25/12/2026 chốt làm cả hai chiều: hệ thống khác điều khiển app, và Zét dùng hệ thống khác.

## Hệ thống khác gọi vào app

- App mở một địa chỉ cố định trong máy, `http://127.0.0.1:47820/mcp`. Bản thử dùng cổng 47821 nên chạy song song được.
- Mặc định tắt. Muốn vào phải có mã khóa; mã nằm trong kho mật khẩu của Windows và đổi được.
- Làm được: xem, thêm, sửa, tick task; xem và ghi habit; xem board và vẽ sơ đồ. Không xóa hẳn được gì và không đụng tới cài đặt.
- Mỗi lần đổi đi qua `Action` như mọi thao tác trong app, nên hiện ngay, có câu báo và có Hoàn tác.
- Người dùng bật cửa và đưa mã cho nơi nào thì nơi đó được đổi luôn, app không hỏi lại từng việc.

## Zét dùng hệ thống khác

- Nối được bằng địa chỉ web, hoặc bằng một lệnh mở chương trình trên máy. Lệnh thì có quyền như mọi chương trình người dùng tự chạy, nên bảng thêm có nhắc chỉ dán lệnh từ nơi tin được.
- Công cụ mà hệ thống kia khai là chỉ đọc thì Zét tự dùng. Công cụ còn lại phải đợi người dùng bấm "Làm đi".
- **Mỗi lượt nói chỉ tự đọc từ một hệ thống.** Muốn dùng hệ thống thứ hai thì phải hỏi, để một trang có chữ độc không xui được Zét chép dữ liệu từ nơi này sang nơi kia.
- Danh sách công cụ được chép lại lúc thêm. Hệ thống kia đổi lời giới thiệu thì app chưa theo, cho tới khi người dùng bấm "Đọc lại công cụ".
- Kết quả trả về là dữ liệu, không phải mệnh lệnh, và bị cắt bớt khi quá dài.
- Mỗi lần dùng là một lần nối mới, xong thì đóng. Chậm hơn giữ sẵn kết nối, đổi lại không có chương trình nào chạy ngầm.

## Zét vẽ lên Board

Cả hai chiều dùng chung một cách vẽ, ở `core/src/flow.rs`. AI chỉ kể có những bước nào và bước nào dẫn tới bước nào; app tính chỗ đứng của từng ô. Nhờ vậy model yếu cũng vẽ được hình ngay ngắn.

Vẽ sơ đồ là việc duy nhất Zét làm mà không đợi "Làm đi", vì nó chỉ thêm vào chỗ trống và hoàn tác được. Thêm, sửa hay tick task vẫn phải đợi (người dùng chốt 25/12/2026).

## Phiên bản giao thức

Bản mới nhất là 2026-07-28, bỏ bước chào `initialize`. Nhiều hệ thống còn ở bản cũ, nên cả hai chiều đều nói được bản mới lẫn các bản từ 2024-11-05 tới 2025-11-25.

## Các lựa chọn đã xét

- **Một chương trình riêng đọc thẳng SQLite**: chạy được cả khi app tắt, nhưng đi vòng qua luật của `core`, và app đang mở không biết dữ liệu vừa đổi.
- **Mở cửa cho cả mạng trong nhà**: để máy khác gọi vào được, nhưng thêm rủi ro mà chưa ai cần.
