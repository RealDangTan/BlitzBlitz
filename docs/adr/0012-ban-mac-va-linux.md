# Bản macOS và Linux: thử nghiệm, build trên GitHub, bỏ qua phần chưa làm được

Ngày 30/12/2026 người dùng muốn có bản macOS và Linux để đăng lên GitHub. Người dùng không có máy Mac, nên việc thử kỹ và sửa lỗi trông vào cộng đồng. Hai bản này vì vậy phát hành dạng **bản thử nghiệm** (prerelease), và bản Windows không được đổi cách chạy vì chúng.

## Cách làm

- Phần gọi thẳng hệ điều hành được tách theo hệ. Lớp widget: `shell/src/desk/windows.rs` giữ nguyên code cũ, `desk/macos.rs` viết mới, còn Linux dùng `desk_off.rs`.
- macOS: một file `.dmg` cho cả chip Apple lẫn Intel, từ macOS 13. App chỉ được ký tạm (ad-hoc), vì chứng chỉ của Apple tốn 99 USD một năm. Lần đầu mở, người dùng phải vào System Settings, Privacy & Security rồi bấm Open Anyway.
- Linux: `.AppImage` và `.deb`, build trên Ubuntu 22.04.
- Khóa API và khóa mã xác thực nằm trong Keychain (macOS) hay Secret Service (Linux), qua thư viện `keyring`.
- Mọi việc build nằm ở `.github/workflows/build.yml`. Máy đó mở app lên và chụp màn hình (`scripts/mo-thu.sh`).

## Phần chưa có

| | macOS | Linux |
|---|---|---|
| Thanh widget, widget ghim, thẻ nhắc trên app khác | Có | Chưa: Wayland không cho app tự đặt chỗ cửa sổ. Tới giờ nhắc thì cửa sổ chính tự mở |
| Widget nhạc | Chưa: macOS không cho hỏi app khác đang phát gì | Chưa |
| Kéo file ra ngoài | Chưa | Chưa |
| Chép tài khoản mã xác thực sang máy khác | Chưa: chưa có bước hỏi Touch ID | Chưa |
| Gói nghe trên máy | Có, TinyASR chạy cùng một code như Windows. Chưa ai thử bằng micro thật | Như macOS |
| Tự cập nhật | Chỉ báo có bản mới rồi mở trang tải | Như macOS |

Shop và Cài đặt không bày những widget mà máy đó chưa dùng được.

## Hệ quả

- Tọa độ của lớp widget trên macOS tính bằng điểm chứ không phải px thật, vì mỗi màn hình có thể nét khác nhau.
- Trên macOS, phím tắt ghi "Ctrl" trong dữ liệu là phím Command. Đổi chỗ này thì phải đổi cả `ui/kit/src/keys.rs` lẫn `shell/src/keys.rs`.
- Sửa `shell/src/desk.rs` là sửa cho cả Windows lẫn macOS. Lời gọi hệ điều hành mới thì thêm vào cả hai file trong `desk/`.
