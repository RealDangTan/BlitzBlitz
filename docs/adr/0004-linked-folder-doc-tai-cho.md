# Linked folder được đọc tại chỗ và mặc định chỉ ở PC

Ảnh, video và file thiết kế rất nặng, mà người dùng đã có sẵn thư mục cho chúng. App đọc các thư mục được chỉ định ngay tại chỗ, như Obsidian mở một vault, và chỉ giữ đường dẫn cùng ảnh thu nhỏ. File chỉ lên Cloudflare khi người dùng tự bật Synced cho file hoặc thư mục đó.

## Hệ quả

- App không tự xóa hay di chuyển file gốc.
- Đường dẫn chỉ đúng trên một máy, nên nó không được đồng bộ. Máy khác thấy tên thư mục và các file đã Synced, không thấy file PC-only.
- Thư mục biến mất, ví dụ do rút ổ cứng, không được coi là người dùng đã xóa file.
- Bỏ qua các thư mục máy tự sinh như `node_modules`, `target` và `.git`.
- File app không xem được thì mở bằng phần mềm gốc.

## Đổi ngày 25/12/2026: Profile chỉ ở máy này

Người dùng chốt rằng thư mục và file trong Profile không lên cloud, nên app không còn cách bật Synced cho chúng. Tên Project cũng ở lại máy, khác với dòng "Máy khác thấy tên thư mục" ở trên. Ô `synced` cũ vẫn còn trong dữ liệu để đọc được bản app trước, nhưng không ai dùng nữa. Ảnh lấy từ Profile đặt lên board chỉ là id Project và đường dẫn tương đối, nên máy khác không thấy ảnh đó, kể cả khi board ở trên cloud. Ảnh dán, thả hoặc chọn từ máy thì được cất một bản riêng và đi theo board.
