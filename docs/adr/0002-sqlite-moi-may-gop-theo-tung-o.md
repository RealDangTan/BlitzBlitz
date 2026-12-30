# Mỗi máy một SQLite đầy đủ, gộp theo từng ô

Mỗi Device giữ trọn dữ liệu chữ trong một file SQLite, nên app chạy được khi mất mạng và luôn lưu vào máy trước. Khi hai máy cùng sửa một Task, ta gộp theo từng ô (tên, ngày, priority...). Nếu trùng đúng một ô thì lần sửa sau thắng, giá trị cũ nằm trong lịch sử, và không bao giờ sinh ra bản sao.

## Các lựa chọn đã xét

- **Mỗi Task là một file `.md`, đồng bộ cả file**: mở được bằng app khác, nhưng hai máy cùng sửa một file là đụng nhau. Người dùng đang gặp đúng lỗi này với Obsidian + Syncthing, nơi mỗi lần đụng lại đẻ ra một bản sao.
- **Chỉ lưu trên server**: đơn giản hơn, nhưng mất mạng là không dùng được.

## Hệ quả

- Mỗi thay đổi được ghi vào một nhật ký để gửi sang máy khác. Bản desktop đầu tiên cũng phải ghi nhật ký này, dù chưa có đồng bộ.
- Ta lưu sự việc, không lưu điểm. Mỗi lần xong việc là một Completion được đồng bộ; XP và Level luôn được tính lại từ đó (Streak của Habit cũng vậy, xem [development-note.md](../development-note.md)). Hai máy cùng cộng vào một con số thì sẽ sai, và luật tính điểm đổi lúc nào cũng áp dụng được cho dữ liệu cũ.
- Completion tự chứa đủ dữ kiện để tính điểm và đọc lại về sau: loại việc (Task, Sub-task hay Habit), tên, Effort và Skill khi đó, Effort do người chọn hay do mặc định, tên Task folder và Project khi đó, mức tối thiểu hay đầy đủ (Habit), lúc làm và lúc ghi (ghi bù thì hai lúc khác nhau), và ngày theo giờ bắt đầu ngày mới lúc đó. Nhờ vậy xóa Task hay cả Task folder không làm mất XP. Bỏ tick thì Completion đó mất.
- "Sửa sau thắng" tính theo một đồng hồ lai: giờ máy, cộng số đếm khi giờ máy trùng hoặc chạy lùi, rồi tới tên máy. Máy nào nhận thay đổi mang giờ mới hơn thì đồng hồ của nó nhảy theo, nên sửa sau khi đã thấy thay đổi của máy kia luôn thắng.
- Ngôn ngữ của app là ngoại lệ lúc nối máy. Máy đi nối coi ngôn ngữ của mình là ô tạm (`Ledger::loosen`): dữ liệu của máy kia nói gì thì theo, không nói gì thì là tiếng Việt, vì dữ liệu có từ trước 1.5.2 không có ô này. Ô tạm không được gửi đi. Nếu để "sửa sau thắng" thì một máy mới, mặc định tiếng Anh, sẽ đổi luôn ngôn ngữ của PC đang dùng.
- Thứ có thể đổi độc lập thì nằm ở ô riêng. Vì vậy cách sắp xếp của Inbox, Today, All và từng Task folder là các ô khác nhau, không gộp vào một bảng chung: hai máy đổi hai nơi thì cả hai cùng còn. Riêng thứ tự tự kéo của Today và All là một danh sách trong một ô, nên máy kéo sau thắng cả danh sách.
- Xóa cũng là một lần ghi, nằm trong ô riêng của bản ghi. Một máy xóa trong khi máy kia sửa thì bản ghi vẫn ở Thùng rác, lấy lại là có cả phần sửa.
- Giá trị cũ nằm trong nhật ký 60 ngày. Phần chưa gửi được sang máy khác thì giữ tới khi gửi xong.
- Không đặt file SQLite đang chạy vào thư mục được Syncthing hay Drive đồng bộ, vì file dễ hỏng.

## Đổi ngày 25/12/2026: không phải thứ gì cũng rời máy

Người dùng muốn tự duyệt board nào được lên cloud, và Profile thì không lên. Vậy nên nhật ký vẫn ghi mọi thay đổi, nhưng lúc sắp gửi thì hỏi `core/src/cloud.rs` xem thay đổi đó có được đi không:

| Thứ | Có gửi không |
|---|---|
| Board, và các món trên đó | Chỉ khi board đang trên cloud |
| Thư mục board | Khi thư mục, hoặc một board trong đó, đang trên cloud |
| Project, dấu trên file của Profile, các khối và phần đầu trang (ảnh bìa, liên hệ) của Main | Không bao giờ |
| Ảnh và file | Khi một thứ được gửi đang dùng tới nó |
| Mọi thứ khác | Luôn gửi |

- Riêng việc tắt cloud, xóa và xóa hẳn thì luôn được gửi, vì máy khác có thể còn giữ một bản từ trước.
- Thay đổi không được đi thì ra khỏi hộp gửi. Khi người dùng đưa board lên cloud, app gửi lại từ đầu cả board, thư mục, các món và ảnh của nó, kèm giờ sửa thật, nên luật "sửa sau thắng" không đổi.
- Board có từ trước ngày này đều thành "chỉ ở máy này" cho tới khi người dùng đưa lên.
