# BlitzBlitz

App quản lý công việc cá nhân kiểu TickTick, viết bằng Rust, nhẹ, chạy trên Windows rồi tới Android; macOS và Linux có bản thử nghiệm (docs/adr/0012-ban-mac-va-linux.md). Điểm riêng: xong việc thật thì lên level thật, giao diện vui như Duolingo. App làm cho người ngoài dùng (người dùng chốt 26/12/2026), nên luật chơi, xu và lời hướng dẫn phải đủ cho người mới mở app lần đầu, không chỉ cho chủ dự án.

## Đọc trước khi làm

- [docs/context.md](docs/context.md): phạm vi sản phẩm, khung code, thứ tự làm, điều còn để ngỏ. Đọc trước mọi việc trong repo này.
- [GLOSSARY.md](GLOSSARY.md): tên gọi chuẩn. Đọc trước khi đặt tên cho kiểu dữ liệu, bảng, màn hình, issue hay test.
- [docs/adr/](docs/adr/): các quyết định kỹ thuật và lý do. Đọc file liên quan trước khi đụng tới lưu trữ, đồng bộ, thư mục trên máy, Board, AI hoặc công nghệ.

## Lệnh

Chạy ở thư mục này. Mọi thứ sinh ra đều nằm trong đây, bộ công cụ ở `.tools/`.

```bash
node scripts/live.mjs               # bản nháp: app thật, tự tải lại khi sửa, có bảng chỉnh animation (docs/phat-trien.md)
node scripts/build.mjs exe          # dist/BlitzBlitz.exe và bộ cài
node scripts/build.mjs apk          # dist/BlitzBlitz.apk, cần cài một lần theo docs/android.md
node scripts/build.mjs dmg          # bản macOS, chỉ chạy trên máy Mac; linux thì chạy trên Linux. Thường để GitHub build (ADR 0012)
node scripts/build.mjs ui --fast    # chỉ giao diện, vào ui/dist
bash .tools/check.sh core           # clippy và test một crate: core store files sync ai shell
node scripts/lang.mjs               # kể câu chưa có bản tiếng Anh; --new in ra để dịch
node scripts/bells.mjs              # đổi nốt tiếng nhắc thì tạo lại file tiếng cho Android
node scripts/icons.mjs              # vẽ thêm hay sửa icon app thì tạo lại file icon cho Windows và Android
node scripts/release.mjs --vi "…" --en "…"  # ký bản phát hành: dist/ban-moi.json, đưa lên Release cùng các file cài (docs/phat-trien.md)
node scripts/clean.mjs              # dọn đệm build, chạy khi xong việc; --all để bỏ hết, --dry để xem trước
```

- Gọi `cargo` trực tiếp trong Git Bash thì `source .tools/env.sh` trước.
- Chạy app với dữ liệu riêng, không đụng dữ liệu thật: đặt biến `BLITZ_DATA` là một thư mục trống.
- Giao diện: [ui/README.md](ui/README.md). Server: [server/README.md](server/README.md).

## Luật cứng

- **Miễn phí hoàn toàn.** Chỉ dùng dịch vụ không thể tính tiền. Thứ gì có thể phát sinh phí thì hỏi người dùng trước.
- **Lưu vào máy trước.** Mọi thao tác chạy được khi mất mạng.
- **File gốc của người dùng là bất khả xâm phạm.** App đọc tại chỗ; chỉ thêm file khi người dùng kéo vào.
- **Dùng xong thì xóa đệm.** Ổ D nhỏ, đệm từng dồn tới hơn 30 GB. `build.mjs` và bản nháp tự dọn phần của chúng. Bạn tự chạy `cargo`, `check.sh` hay `show.sh` thì trước khi kết thúc lượt phải chạy `node scripts/clean.mjs`, và xóa file tạm bạn tạo trong `.tools/tmp` và `.tools/pw`. Không tạo thư mục target riêng trong repo.
- **Thêm chữ thì thêm bản dịch.** Chữ hiện ra viết `t!("câu tiếng Việt")` và thêm một dòng vào `core/src/en.tsv`. Màu chỉ viết `var(--…)`, để bản tối cũng đúng. Cách viết ở [ui/README.md](ui/README.md).
- **Không phạt.** Trễ việc hay đứt streak thì không trừ gì và không trách người dùng.

## Ai làm gì

Dự án chia thành nhiều thread. Người dùng nói thread này làm phần nào; nếu chưa rõ thì hỏi.

| Thread | Phụ trách |
|---|---|
| **Khung và backend** | Cấu trúc repo, dữ liệu, đồng bộ, đọc thư mục, nhắc giờ, server, AI, `docs/adr/`, file này |
| **Frontend** | Màn hình, component, CSS, mascot, bản thiết kế |
| **Gamification** | Luật XP, level, streak, thành tích, kể cả phần code của các luật đó trong `core` |

`docs/context.md` và `GLOSSARY.md` là của chung: thread nào chốt điều gì thì thread đó ghi vào. Cần đổi phần của thread khác thì viết ra điều cần đổi cho người dùng, để thread đó sửa.

## Làm việc với người dùng

- Trả lời bằng tiếng Việt, từ ngữ đơn giản. Người dùng hay đọc cho máy gõ nên có từ nghe nhầm: "tinh tếch" hay "TikTok" là TickTick, "text" có thể là task.
- Trình bày hướng đi và đợi người dùng chốt rồi mới dựng màn hình, bản mẫu hay viết code.
- Người dùng góp ý giao diện trên app nháp. Thread nào sửa góp ý đó thì sửa cả code lẫn component trên bản vẽ trong cùng đợt, theo [ui/README.md](ui/README.md). Góp ý cụ thể thì làm luôn, không cần trình bày hướng đi trước.
- Khi một quyết định thay đổi, sửa ngay tài liệu chứa nó trong cùng lượt đó.
