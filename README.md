# BlitzBlitz

App quản lý công việc cá nhân cho Windows và Android, viết bằng Rust. Xong việc thật thì lên level thật.

**Tải về:** [bản mới nhất](https://github.com/RealDangTan/BlitzBlitz/releases/latest) có bộ cài Windows, file exe và APK.

## Sửa và xem ngay: bản nháp

Bấm đúp [ban-nhap.cmd](ban-nhap.cmd), hoặc chạy:

```powershell
node scripts/live.mjs
```

App nháp là app Windows thật, có dữ liệu riêng trong `.tools/live/data`, nên không đụng dữ liệu của app chính. Để nó mở trong lúc sửa. Đóng cửa sổ thì app thu xuống khay; muốn tắt hẳn thì chọn thoát ở khay hoặc đóng cửa sổ dòng lệnh.

| Sửa gì | Bao lâu thì thấy (đo ngày 24/12/2026) |
|---|---|
| CSS trong `ui/app/assets` | Khoảng 0,3 giây, không tải lại trang |
| Giao diện trong `ui/` | 20–45 giây, tự tải lại và về đúng màn đang xem |
| `core`, `shell` và phần nền | Lâu hơn, app tự đóng rồi mở lại |

Xem bản điện thoại: để bản nháp chạy, mở `http://127.0.0.1:4180/?sample&phone` trong trình duyệt. Thay `phone` bằng `tablet` để xem bản tablet; kéo cửa sổ rộng hơn cao thì ra bố cục máy tính, cao hơn rộng thì ra bố cục điện thoại.

### Bảng chỉnh animation

Bấm nút **Bản nháp** ở đỉnh cửa sổ (kéo nó để dời đi):

1. Làm thao tác cần xem trong app. Chuyển động vừa chạy hiện trong danh sách.
2. Chọn nó, kéo độ dài, thời gian đợi, độ mạnh, hoặc đổi kiểu. App áp dụng ngay cho mọi chỗ dùng cùng chuyển động đó.
3. Xem chậm bằng 50%, 25% hoặc 10%.
4. Bấm **Lưu cho Claude**. Thông số vào `.tools/live/animation.json`, còn code chưa đổi cho tới khi Claude ghi vào.

Bảng chỉ thấy chuyển động làm bằng CSS. Chuyển động do code tự tính từng khung hình, như lúc đang kéo hay trò Zét nhảy, thì phải sửa trong code.

Bản nháp chưa tối ưu, nên độ mượt phải xem trên bản chính thức.

## Quy trình feedback giao diện

1. Người dùng góp ý trên app nháp: ảnh hoặc video ngắn, kèm "đang thế này, muốn thế kia".
2. Claude sửa code, xem lại trên bản nháp.
3. Góp ý nào làm đổi hình, chữ, bố cục hoặc chuyển động thì Claude sửa luôn component cùng tên trên [bản vẽ](https://claude.ai/artifact/7DowZsNeVWgGy7CPkyXdwQ), trong cùng đợt. Lỗi thuần code thì không cần.
4. Màn mới hoặc đổi luồng lớn thì vẽ trước, chốt rồi mới code.
5. Chốt xong một đợt mới build bản chính thức.

Cách đồng bộ với bản vẽ nằm ở [ui/README.md](ui/README.md).

## Bản chính thức

```powershell
node scripts/build.mjs exe
```

```powershell
node scripts/build.mjs apk --skip-ui
```

File ra ở `dist/`. `--skip-ui` dùng lại giao diện vừa dựng cho exe. Dựng xong, đệm của lượt đó được xóa để đỡ tốn ổ đĩa, nên mỗi lần đều dựng lại từ đầu, khoảng 7 phút trở lên. Lần đầu build Android: [docs/android.md](docs/android.md).

## Tài liệu

- [docs/context.md](docs/context.md): phạm vi sản phẩm và khung code
- [GLOSSARY.md](GLOSSARY.md): tên gọi chuẩn
- [server/README.md](server/README.md): server đồng bộ
- [reports/nghiem-thu-24-12-2026.md](reports/nghiem-thu-24-12-2026.md): đã thử gì, chưa có gì
