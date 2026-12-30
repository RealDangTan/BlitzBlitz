# MCP hai chiều

MCP là cách chung để các hệ thống AI dùng công cụ của nhau. Người dùng muốn nối app với những hệ thống khác về sau, và ngày 25/12/2026 chốt làm cả hai chiều: hệ thống khác điều khiển app, và Zét dùng hệ thống khác.

## Hệ thống khác gọi vào app

- App mở một địa chỉ cố định trong máy, `http://127.0.0.1:47820/mcp`. Bản thử dùng cổng 47821 nên chạy song song được.
- Mặc định tắt. Muốn vào phải có mã khóa; mã nằm trong kho mật khẩu của Windows và đổi được.
- Làm được: xem, thêm, sửa, tick task; xem và ghi habit; xem board, vẽ sơ đồ và dựng cả một board; đọc và viết khối trong Profile. Không xóa hẳn được gì và không đụng tới cài đặt.
- Dựng cả một board (`draw_board`, người dùng chốt 30/12/2026): bên kia tự chọn chỗ đứng cho ghi chú, chữ, hình và khung. Bên đó không đo được chữ, nên `core/src/scene.rs` nới món cho vừa chữ, nới khung cho ôm hết món bên trong, rồi đẩy xuống món nào bị đè. Chỉ thêm món mới, không dời hay sửa món đang có.
- Viết Profile (`write_profile`, cùng ngày) nhận một trang theo khung MYSELF.md rồi đi đúng đường của nút đưa MYSELF.md vào: khối trùng tên thì thay, khối khác giữ nguyên. Nhờ vậy AI ngoài đọc CV rồi tự xếp thành khối, không phải trông vào phần tách chữ của app. `read_profile` trả lại cũng khung đó, gồm cả tên và dòng liên hệ, để AI biết mình sắp thay gì.
- AI ngoài chưa tạo được widget mới: việc đó cần một chỗ chạy widget an toàn, để dành cho bản sau.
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

Cả hai chiều dùng chung một cách vẽ sơ đồ, ở `core/src/flow.rs`. AI chỉ kể có những bước nào và bước nào dẫn tới bước nào; app tính chỗ đứng của từng ô. Nhờ vậy model yếu cũng vẽ được hình ngay ngắn.

Thứ Zét ghi lên Board là việc duy nhất không đợi "Làm đi", vì người dùng thấy ngay và hoàn tác được bằng một nút: vẽ sơ đồ mới, và từ 27/12/2026 là viết lại chữ của những món đang có (`Action::Rewrite`). AI chỉ sửa được món mà app đã gửi trọn chữ cho nó; ghi chú quá dài và thẻ Task thì chỉ để đọc. Nó không dời hay xóa món được. Thêm, sửa hay tick task vẫn phải đợi (người dùng chốt 25/12/2026).

Mỗi câu nhớ nó được gửi từ màn Board nào (`Msg::board`). Câu gửi từ Board dùng lời nhắc riêng (`board_prompt` trong `ai/src/chat.rs`): chỉ có luật vẽ, board đang mở, ngày hôm nay và cuộc nói chuyện. Việc, thư mục, nhãn, Habit, lịch và công cụ ngoài không được gửi. Khi câu hỏi đụng tới những thứ đó thì AI trả `need_tasks`, và app hỏi lại một lần bằng lời nhắc đầy đủ. Trước 27/12/2026 mọi màn dùng chung lời nhắc đầy đủ, nên "xây lộ trình học" gửi từ Board bị hiểu là chuyện xếp việc. Cái giá là hỏi về việc ngay trên Board thì phải gọi AI hai lần.

## Zét đọc link người dùng gửi

Link nằm trong lời người dùng thì app tự đọc (`ai/src/page.rs`) rồi đưa chữ của trang vào lời nhắc, cách này chạy được với mọi model (27/12/2026). AI không tự mở trang nào: nếu được mở, một trang có chữ độc có thể xui nó mở tiếp một địa chỉ khác để mang dữ liệu của người dùng ra ngoài.

- Mỗi lượt đọc nhiều nhất hai link, ở câu gần nhất có link.
- Trang trong máy hay trong mạng nhà thì không đọc, kể cả khi một trang ngoài chuyển sang đó.
- Đã đọc một trang thì lượt đó mọi công cụ của hệ thống ngoài đều phải hỏi người dùng trước, theo cùng luật với kết quả công cụ.
- App xét địa chỉ của máy chủ rồi mới nối tới, và lúc nối thì hỏi lại địa chỉ một lần nữa. Một tên miền cố ý đổi địa chỉ giữa hai lần đó vẫn lọt qua được; chấp nhận vì link do chính người dùng gửi.

## Phiên bản giao thức

Bản mới nhất là 2026-07-28, bỏ bước chào `initialize`. Nhiều hệ thống còn ở bản cũ, nên cả hai chiều đều nói được bản mới lẫn các bản từ 2024-11-05 tới 2025-11-25.

## Các lựa chọn đã xét

- **Một chương trình riêng đọc thẳng SQLite**: chạy được cả khi app tắt, nhưng đi vòng qua luật của `core`, và app đang mở không biết dữ liệu vừa đổi.
- **Mở cửa cho cả mạng trong nhà**: để máy khác gọi vào được, nhưng thêm rủi ro mà chưa ai cần.
