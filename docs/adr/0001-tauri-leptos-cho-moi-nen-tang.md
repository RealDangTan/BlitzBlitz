# Tauri 2 + Leptos cho cả desktop và Android

BlitzBlitz phải nhẹ, chạy trên Windows rồi tới Android, và người dùng muốn viết bằng Rust. Ta dùng Tauri 2 làm vỏ và Leptos làm giao diện, nên cả luật chơi lẫn màn hình đều là Rust. Desktop làm trước vì dễ kiểm thử hơn.

## Các lựa chọn đã xét

- **Dioxus**: cũng là Rust cho cả hai nền tảng, nhưng hướng dẫn mobile không nói gì về thông báo, mà nhắc việc là phần cốt lõi.
- **Tauri + React**: dễ tìm thư viện hơn, nhưng giao diện không còn là Rust.

## Hệ quả

- Vẫn có phần không phải Rust: HTML/CSS cho hình thức, JavaScript cho mascot (dựng trên open-bot-avatar), và có thể thêm ít Kotlin trên Android.
- Plugin thông báo của Tauri chỉ hẹn giờ được trên mobile. Trên Windows app phải tự đếm giờ, nên nó chạy ngầm ở khay hệ thống và mở cùng Windows; người dùng tắt được trong cài đặt.
- Trên Android, plugin đó cũng không dùng được thông báo toàn màn hình để mở thẻ nhắc khi máy đang khóa, nên từ 25/12/2026 app tự đặt giờ bằng Kotlin (`Reminders.kt`). Plugin chỉ còn xin quyền thông báo.
- Nhắc giờ trên Android là rủi ro lớn nhất, nên phải thử một lời nhắc trên điện thoại thật ngay sau bản desktop đầu tiên.
