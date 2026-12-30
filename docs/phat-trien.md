# Sửa code BlitzBlitz

Dành cho người sửa app. Muốn biết app có gì thì xem [README](../README.md); trước khi đụng vào code thì đọc [context.md](context.md) và [GLOSSARY.md](../GLOSSARY.md).

## Sửa và xem ngay: bản nháp

Bấm đúp [ban-nhap.cmd](../ban-nhap.cmd), hoặc chạy:

```powershell
node scripts/live.mjs
```

App nháp là app Windows thật, có dữ liệu riêng trong `.tools/live/data`, nên không đụng dữ liệu của app chính. Để nó mở trong lúc sửa. Đóng cửa sổ thì app thu xuống khay; muốn tắt hẳn thì chọn thoát ở khay hoặc đóng cửa sổ dòng lệnh.

| Sửa gì | Bao lâu thì thấy (đo ngày 24/12/2026) |
|---|---|
| CSS trong `ui/app/assets` | Khoảng 0,3 giây, không tải lại trang |
| Giao diện trong `ui/` | 20–45 giây, tự tải lại và về đúng màn đang xem |
| `core`, `shell` và phần nền | Lâu hơn, app tự đóng rồi mở lại |

Chạy app với `BLITZ_DATA` riêng thì Flashcard không tự lấy từ trên mạng, trừ khi đặt thêm `BLITZ_WORDS=net`. Bản nháp đã đặt sẵn.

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

Cách đồng bộ với bản vẽ nằm ở [ui/README.md](../ui/README.md).

## Test và bản chính thức

Test và build chạy trên GitHub Actions, nên máy của bạn không phải chứa đệm build.

| Lượt chạy | Khi nào | Làm gì |
|---|---|---|
| [build.yml](../.github/workflows/build.yml) | Mỗi lần đẩy code lên `main`; sửa riêng tài liệu thì không chạy | Test, clippy, rồi build exe, bộ cài, APK, và bản thử nghiệm cho macOS, Linux ([ADR 0012](adr/0012-ban-mac-va-linux.md)) |
| [thu-app.yml](../.github/workflows/thu-app.yml) | Bấm tay | Mở exe vừa build trên máy Windows, thử lời nhắc, Shop và dữ liệu của bản cũ |
| [thu-demo.yml](../.github/workflows/thu-demo.yml) | Bấm tay | Tự bấm qua các màn trong trình duyệt |
| [thu-dien-thoai.yml](../.github/workflows/thu-dien-thoai.yml) | Bấm tay | Thử lời nhắc trên Android ảo |

File ra nằm ở phần Artifacts của lượt chạy. APK ở đó ký bằng khóa tạm, phải ký lại bằng khóa giữ trên PC mới cài đè lên bản cũ được: [android.md](android.md).

### Phát hành

App đã cài tự tìm bản mới ở Release mới nhất ([ADR 0009](adr/0009-tu-cap-nhat-qua-github.md)), nên Release nào cũng phải có `ban-moi.json`. Thiếu file đó thì không máy nào biết có bản mới.

1. Chép bộ cài, exe và APK đã ký lại vào `dist/`.
2. Ký bản phát hành. Mỗi cặp câu là một dòng "có gì mới" hiện trên thẻ báo, viết ngắn, nói điều người dùng thấy:

   ```powershell
   node scripts/release.mjs --vi "App tự cập nhật" --en "The app updates itself"
   ```

   Script dừng nếu file trong `dist/` là của bản khác, hoặc APK chưa ký bằng khóa trên PC này.
3. Đưa cả bốn file lên trong cùng một lệnh `gh release create`; script in sẵn lệnh đó. Sửa file nào sau bước 2 thì ký lại, vì băm đã khác.

Khóa ký nằm ở `.tools/khoa-cap-nhat.pem`, git không giữ. Đừng đưa nó lên GitHub, và giữ một bản chép ngoài PC này.

**Bản macOS và Linux** phát hành riêng: `gh release create` có thêm `--prerelease --latest=false`, không kèm `ban-moi.json`. Như vậy app Windows và Android đang chạy không nhìn thấy nó.

Vẫn build được trên máy khi cần. File ra ở `dist/`, mỗi lần dựng lại từ đầu, khoảng 7 phút trở lên:

```powershell
node scripts/build.mjs exe
```

```powershell
node scripts/build.mjs apk --skip-ui
```

`--skip-ui` dùng lại giao diện vừa dựng cho exe. Lần đầu build Android: [android.md](android.md).

## Dọn đệm

```powershell
node scripts/clean.mjs --all
```

Bỏ mọi thứ dựng lại được, giữ bộ công cụ và dữ liệu của bản nháp. Bỏ `--all` thì giữ thêm phần giúp bản nháp mở nhanh; thêm `--dry` thì chỉ xem trước.

## Ảnh trong README

Nằm ở `docs/anh/`, chữ trong ảnh là tiếng Anh. Ảnh lấy từ hai nơi, đều dùng dữ liệu mẫu:

- Bản demo: `node scripts/build.mjs ui --demo`, rồi mở `ui/dist-demo` với `?sample&lang=en`. Ba đoạn động (`habit`, `note-to-task`, `feeding`) cũng quay ở đây.
- Các màn trên bản vẽ, thư mục `.tools/design/`, cho những lúc khó bày ra trong bản demo. Chữ trên bản vẽ là tiếng Việt nên phải dịch trước khi chụp.

Giao diện đổi nhiều thì chụp lại. Không chụp từ app đang dùng, vì repo này công khai.
