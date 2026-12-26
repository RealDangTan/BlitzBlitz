<div align="center">

<img src="docs/anh/bia.png" alt="BlitzBlitz: xong việc thật, lên level thật" width="100%">

<br><br>

[![Bản mới nhất](https://img.shields.io/github/v/release/RealDangTan/BlitzBlitz?style=for-the-badge&label=b%E1%BA%A3n%20m%E1%BB%9Bi%20nh%E1%BA%A5t&labelColor=23284a&color=ffd21f)](https://github.com/RealDangTan/BlitzBlitz/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/RealDangTan/BlitzBlitz/build.yml?branch=main&style=for-the-badge&label=build&labelColor=23284a&color=5fdd9d)](https://github.com/RealDangTan/BlitzBlitz/actions/workflows/build.yml)
[![Rust](https://img.shields.io/badge/vi%E1%BA%BFt%20b%E1%BA%B1ng-Rust-ff8a65?style=for-the-badge&labelColor=23284a)](#bên-trong)
[![Miễn phí](https://img.shields.io/badge/gi%C3%A1-0%C4%91-c794ff?style=for-the-badge&labelColor=23284a)](#dữ-liệu-là-của-bạn)

**[Tải về](#tải-về)** · **[Bốn màn](#bốn-màn)** · **[Lên level](#xong-việc-thật-lên-level-thật)** · **[Nuôi thú](#một-con-thú-lớn-lên-nhờ-việc-bạn-làm)** · **[Widget](#widget-trên-desktop)** · **[Dữ liệu](#dữ-liệu-là-của-bạn)** · **[Bên trong](#bên-trong)**

</div>

BlitzBlitz là app quản lý công việc cá nhân cho Windows và Android. Nó giữ việc cần làm, thói quen, bảng vẽ ý tưởng và hồ sơ những gì bạn đã làm được. Mỗi việc xong ngoài đời thành XP, level, và bữa ăn cho một con thú sống trên desktop.

App lưu mọi thứ vào máy bạn trước, chạy được khi mất mạng, không cần tài khoản và không có quảng cáo.

<div align="center">
<img src="docs/anh/habit.webp" alt="Nhấn giữ bong bóng thói quen cho tới khi vòng viền đầy, rồi đường nối chạy sang thói quen kế tiếp" width="100%">
<br>
<sub>Nhấn giữ bong bóng là ghi xong hôm nay. Thói quen nối nhau thì đường nối sáng lên và chỉ sang cái kế tiếp.</sub>
<br><br>
</div>

> **English:** BlitzBlitz is a local-first to-do, habit, whiteboard and personal-profile app for Windows and Android, written in Rust. Finish real tasks, level up, and raise a pet on your desktop. The app speaks both Vietnamese and English.

## Tải về

| Máy của bạn | File | Ghi chú |
|---|---|---|
| **Windows** | [**BlitzBlitz-cai-dat.exe**](https://github.com/RealDangTan/BlitzBlitz/releases/latest/download/BlitzBlitz-cai-dat.exe) | Bộ cài, khoảng 11 MB |
| **Windows**, không cài | [BlitzBlitz.exe](https://github.com/RealDangTan/BlitzBlitz/releases/latest/download/BlitzBlitz.exe) | Mở là chạy |
| **Android 7 trở lên**, 64-bit | [BlitzBlitz.apk](https://github.com/RealDangTan/BlitzBlitz/releases/latest/download/BlitzBlitz.apk) | Điện thoại và tablet |

File chưa mua chữ ký số nên Windows có thể hiện "Windows protected your PC": bấm **More info**, rồi **Run anyway**. Android sẽ hỏi có cho cài từ nguồn này không. Có gì mới trong từng bản thì xem ở [Releases](https://github.com/RealDangTan/BlitzBlitz/releases).

## Bốn màn

### Tasks: việc cần làm

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/anh/tasks-toi.webp">
  <img src="docs/anh/tasks.webp" alt="Màn Tasks xem kiểu Kanban, có task, sticky note và thẻ đếm ngày" width="100%">
</picture>

- **Gõ rồi Enter là xong.** Ngày, giờ nhắc, lặp lại, hạn chót, tag, Sub-task và ảnh thì thêm khi cần. Mô tả viết bằng Markdown.
- **Bốn kiểu xem:** danh sách, Kanban, ma trận ưu tiên, và lịch theo ngày, tháng, năm.
- **Sticky note và thẻ đếm ngày** nằm chung với task, kể cả ngày âm lịch như Tết.
- **Tới giờ là nhắc.** Trên PC, một thẻ nhỏ nảy lên ngoài desktop. Trên Android, thông báo có sẵn nút Xong, 10 phút và 1 tiếng, bấm được cả khi app đã tắt.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/ma-tran.webp" alt="Ma trận ưu tiên với mỗi việc là một chấm màu">
<h3>Ma trận ưu tiên</h3>
Mỗi việc là một chấm: càng cao càng quan trọng, càng sang phải càng tốn sức. Kéo chấm là đổi cả hai.
</td>
<td width="50%" valign="top">
<img src="docs/anh/board.webp" alt="Màn Board với ghi chú, sơ đồ, hình vẽ tay và một task thật">
<h3>Board: bảng vẽ ý tưởng</h3>
Bút, ghi chú, hình, mũi tên, ảnh, và 31 mẫu dựng sẵn như persona hay user flow. Ghi chú nào chốt rồi thì biến thành task thật.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/profile.webp" alt="Trang Main trong Profile với giới thiệu, kinh nghiệm, kỹ năng và level">
<h3>Profile: những gì bạn đã làm được</h3>
Làm hết dự án này tới dự án khác rồi quên, tới lúc viết CV thì không nhớ gì. Xong việc lớn, app hỏi kết quả bằng đúng một câu và giữ lại giúp bạn.
</td>
<td width="50%" valign="top">
<img src="docs/anh/shop.webp" alt="Shop trong Profile với sân khấu và các món giảm giá hôm nay">
<h3>Shop: tiêu Xu kiếm được</h3>
Đồ trang trí cho đảo và 30 widget. Trả bằng Xu trong game, không bán gì bằng tiền thật.
</td>
</tr>
</table>

**Habit** là màn có những bong bóng ở đầu trang: làm càng nhiều ngày, bong bóng càng to. Bạn đặt được ảnh và ghi chú cạnh chúng, và nối các thói quen thành một chuỗi.

## Xong việc thật, lên level thật

| Bạn làm | Bạn được |
|---|---|
| Xong một việc 15 phút | 10 XP |
| Xong một việc 1 tiếng | 40 XP |
| Xong một việc cả ngày | 320 XP |
| Làm một thói quen hôm nay | 10 XP |

XP tính theo thời gian bỏ ra, nên chia nhỏ việc hay gộp lại cũng không lời hơn. Đi kèm là 24 thành tích, 4 bí mật, và hũ quà để dành giờ công cho một món đồ thật bạn muốn tự thưởng.

**App không phạt.** Trễ việc hay đứt chuỗi thì không bị trừ gì và không bị trách. Nghỉ từ 3 ngày rồi quay lại còn được cộng 20 XP.

## Một con thú lớn lên nhờ việc bạn làm

<table>
<tr>
<td width="52%"><img src="docs/anh/cho-thu-an.webp" alt="Kéo xiên thịt cho thú ăn, nó nhai rồi hắt hơi"></td>
<td width="48%" valign="middle">

Việc thật cho năng lượng. Năng lượng đổi thành món ngon, và món ngon giúp thú lớn. Bạn chăm nó thế nào thì nó lớn thành dạng đó, dạng nào cũng dễ thương.

- **8 loài**, 30 món ăn, 18 món đồ mặc
- **6 trò chơi ngắn**, không trò nào có thua
- **44 khoảnh khắc hiếm** để bắt gặp, như cú hắt hơi bên cạnh
- **Không bao giờ ốm, chết hay bỏ đi**, kể cả khi bạn bận cả tuần

</td>
</tr>
</table>

<img src="docs/anh/phong.webp" alt="Bốn phòng trong nhà thú: bếp, phòng chơi, phòng tắm, phòng ngủ" width="100%">

## Widget trên desktop

<img src="docs/anh/widget.webp" alt="Các widget Pomodoro, Hôm nay, lịch tháng, âm nền, nhà thú và đếm ngày trên desktop" width="100%">

39 widget ghim thẳng ra desktop: Pomodoro, việc hôm nay, lịch tháng, âm nền, ô ghi vội, kệ thả file, và Zét, tia sét vàng làm linh vật của app. Chín cái có sẵn, còn lại mua bằng Xu.

## Trên điện thoại và tablet

<img src="docs/anh/dien-thoai.webp" alt="Bốn màn trên điện thoại: Tasks, Habit, Board và bản tối" width="100%">

Đủ cả bốn màn, thêm 13 widget cho màn hình chính. Tablet cầm dọc dùng bố cục điện thoại, xoay ngang thì đổi sang bố cục máy tính. Có giao diện sáng và tối, tiếng Việt và tiếng Anh.

## Zét và AI, chỉ khi bạn muốn

Trên PC, bấm vào Zét để nhờ: tách một câu nói thành task có ngày giờ, dời cả nhóm việc sang ngày khác, vẽ sơ đồ lên Board.

- **Dùng gói bạn đang có.** Zét chạy bằng Claude Code hoặc Codex đã cài trên máy. Muốn dùng API như OpenRouter hay Ollama thì tự bật; app không bao giờ tự chuyển sang chỗ tính tiền.
- **Bạn là người bấm.** AI chỉ đề nghị thay đổi với task, bấm "Làm đi" mới đổi. Lỡ đổi rồi vẫn hoàn tác được.
- **Nói thay cho gõ.** Giọng nói đổi thành chữ ngay trên máy bằng whisper.cpp, chỉ cần tải gói nghe một lần.
- **MCP hai chiều.** AI khác trên máy thêm được task vào BlitzBlitz, và Zét dùng được công cụ của hệ thống khác. Mặc định tắt.

Không bật AI thì mọi phần còn lại vẫn chạy bình thường.

## Dữ liệu là của bạn

- **Nằm trên máy bạn**, trong một file SQLite và một thư mục ảnh. PC tự sao lưu mỗi ngày.
- **File gốc không bị đụng tới.** Profile đọc thư mục dự án ngay tại chỗ, không chép đi và không sửa.
- **Đồng bộ là tùy chọn, qua server của chính bạn** trên gói miễn phí của Cloudflare. Máy khác quét mã QR để ghép. Dữ liệu mã hóa trước khi rời máy, server không đọc được.
- **Không sinh bản sao.** Hai máy cùng sửa một việc thì app gộp từng ô: máy này đổi tên, máy kia đổi ngày, cả hai đều còn.

Dựng server một lần theo [server/README.md](server/README.md), không cần nhập thẻ. Chỉ dùng một máy thì bỏ qua bước này.

## Bên trong

Khoảng 120.000 dòng Rust, từ luật tính XP tới giao diện.

```mermaid
flowchart LR
  subgraph may["Máy của bạn"]
    ui["<b>ui</b><br/>Leptos, WebAssembly"] <--> shell["<b>shell</b><br/>Tauri 2: cửa sổ, khay,<br/>nhắc giờ, widget"]
    shell --> core["<b>core</b><br/>luật của Task, Habit, XP, thú"]
    shell --> store[("<b>store</b><br/>SQLite")]
    shell --> files["<b>files</b><br/>đọc thư mục tại chỗ"]
    shell --> ai["<b>ai</b><br/>Claude, Codex, API, MCP"]
    shell --> sync["<b>sync</b><br/>mã hóa, gộp từng ô"]
  end
  sync <-->|bản mã| server["<b>server</b><br/>Cloudflare Durable Object"]
  server <-->|bản mã| other["Điện thoại, tablet"]
```

Hơn 900 bài test chạy trên GitHub Actions. Ngoài ra còn các lượt thử mở exe thật trên Windows, bấm qua từng màn trong trình duyệt, và đợi lời nhắc kêu trên một máy Android ảo.

| Muốn xem | Ở đâu |
|---|---|
| Chạy bản nháp, sửa code, build | [docs/phat-trien.md](docs/phat-trien.md) |
| Giao diện viết thế nào | [ui/README.md](ui/README.md) |
| App làm gì và vì sao | [docs/context.md](docs/context.md) |
| Các quyết định kỹ thuật | [docs/adr/](docs/adr/) |
| Luật của game nuôi thú | [docs/game-nuoi-thu.md](docs/game-nuoi-thu.md) |
| Bản Android | [docs/android.md](docs/android.md) |
| Tên gọi dùng trong code | [GLOSSARY.md](GLOSSARY.md) |

## Ghi công

Dựng trên [Tauri](https://tauri.app), [Leptos](https://leptos.dev), [SQLite](https://sqlite.org) và [whisper.cpp](https://github.com/ggml-org/whisper.cpp). Icon của [Lucide](https://lucide.dev). Phông chữ Baloo 2, Nunito và Patrick Hand, giấy phép OFL.
