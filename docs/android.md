# Bản Android

Cùng một code với bản Windows. Điện thoại dùng bố cục điện thoại. Tablet cầm dọc cũng vậy, còn nằm ngang thì dùng bố cục máy tính, xoay là đổi ngay. Còn phần nền bỏ khay, widget desktop, phím tắt, Codex, Claude Code và MCP vì những thứ đó chỉ chạy trên PC. AI chạy qua API, như OpenRouter. Giọng nói thì nghe ngay trên máy. Điện thoại có widget riêng ở màn hình chính.

## Cài một lần

Mở PowerShell trong thư mục này:

```powershell
node scripts/setup-android.mjs
```

Script giải thích sẽ tải gì, rồi đợi bạn gõ `dong y`. Google hỏi thêm vài giấy phép, gõ `y` rồi Enter cho từng cái. Mọi thứ nằm trong `.tools/`, xóa thư mục đó là sạch. Cần khoảng 8 GB trống ở ổ D.

## Tạo file APK

```powershell
node scripts/build.mjs apk
```

File nằm ở `dist/BlitzBlitz.apk`. Chép sang điện thoại rồi bấm vào để cài; Android sẽ hỏi có cho cài từ nguồn này không. Từ bản đầu tiên có phần tự cập nhật, chỉ cần cài tay một lần.

APK được ký bằng khóa mà Android tự tạo trên PC này, nằm ở `.tools/android-home/debug.keystore`. Giữ file đó: mất nó thì bản mới không cài đè lên bản cũ được, phải gỡ app cũ trước (dữ liệu trên điện thoại mất theo, trừ khi đã ghép máy). Chép nó ra một chỗ ngoài PC này, cùng với khóa cập nhật `.tools/khoa-cap-nhat.pem`.

## Khác bản Windows

- Zét cần khóa API: Cài đặt, mục AI và giọng nói. Khóa trên PC không tự sang đây. Nút micro thì không cần khóa: chọn tiếng mình nói rồi tải gói nghe ở cùng trang (khoảng 39 MB cho tiếng Anh, thêm 37 MB cho tiếng Việt) là nói được, cả khi mất mạng. Muốn nghe qua API thì chọn "Qua API" ở dòng "Nghe bằng gì".
- Khóa API được mã hóa bằng Android Keystore (`Vault.kt`, gọi từ `shell/src/vault.rs`). Gỡ app là mất khóa.
- **Tự cập nhật** ([ADR 0009](adr/0009-tu-cap-nhat-qua-github.md)): `Updates.kt` đưa APK đã tải cho Android cài. Lần đầu Android mở trang quyền "Cài ứng dụng không xác định"; bật rồi bấm Back là cài tiếp. Có máy tắt app ngay lúc bật quyền đó; mở lại và bấm "Cập nhật" lần nữa, file đã tải vẫn còn. Cài xong thì tự mở lại app.
- Quét mã QR để nối với PC chạy ngay trong app (`ui/settings/src/scan.rs`), nên app xin quyền camera ở lần quét đầu tiên. Đừng đổi về ô chọn ảnh có `capture`: nó mở app camera của máy, và máy ít RAM thì Android tắt luôn BlitzBlitz trong lúc đó.
- Xuất board ra PNG đi qua `picture_save` trong `shell/src/commands.rs` rồi tới `Pictures.kt`, vì khung web của Android không tự lưu được file do trang tạo ra. Lưu qua MediaStore nên không cần xin quyền, đổi lại Android 9 trở xuống không lưu được và app nói rõ điều đó.
- Chép chữ vào bộ nhớ tạm thì gọi `to_clipboard` (`ui/kit/src/view.rs`), đừng gọi thẳng `navigator.clipboard`: khung web của Android luôn từ chối cách đó.
- Lần đầu bấm nút micro thì Android hỏi quyền ghi âm. Lỡ từ chối thì bật lại trong Thông tin ứng dụng, mục Quyền.
- Lời nhắc được giao trước cho Android (14 ngày tới, tối đa 120 lời), nên app đã tắt vẫn nhắc. Mở app, bấm widget, khởi động lại máy hay có thay đổi từ máy khác thì giao lại theo dữ liệu mới. Việc đặt giờ chạy ở luồng của widget, đừng đưa về luồng giao diện: luồng đó nhận từng điểm của bút, bận là nét vẽ bị khựng.
- Đặt giờ, báo chuông và mở tấm nhắc là code của app: `Reminders.kt` và `RemindActivity.kt`. Tấm của Task nằm ở đáy màn hình. Tấm của Habit phủ cả màn hình: Rust xếp chữ và nút (`shell/src/widget/hold.rs`), `HoldBubble.kt` vẽ phần cử động và lo việc nhấn giữ. Lúc app đang mở thì hiện bản web của cùng thẻ đó (`HabitPop`), nên sửa dáng thì sửa cả hai. Plugin thông báo của Tauri chỉ còn dùng để xin quyền thông báo, vì nó không dùng được thông báo toàn màn hình.
- Tiếng nhắc là ba file trong `res/raw`, do `node scripts/bells.mjs` tạo từ các nốt ở `ui/widgets/src/sound.rs`. Android không cho đổi tiếng của kênh thông báo đã tạo, nên mỗi tiếng có kênh riêng, và app xóa kênh của tiếng không còn chọn.
- Tấm nhắc cần quyền thông báo, quyền "Hiển thị trên ứng dụng khác" và quyền "Truy cập dữ liệu sử dụng" (để biết đang ở màn hình chính, khỏi đè lên app khác). App hỏi một lần và mở một trang; quyền còn thiếu thì bấm Cài đặt, trang Nhắc giờ, nút "Cấp quyền", mỗi lần một trang. Android 14 trở lên còn có quyền "thông báo toàn màn hình"; nếu máy chưa bật sẵn thì nút đó cũng đưa tới. Công tắc quyền bị mờ thì vào Thông tin ứng dụng, menu ⋮, bật "Cho phép chế độ cài đặt bị hạn chế". Xiaomi và vài hãng còn có quyền riêng cho cửa sổ bật lên khi chạy nền hay trên màn hình khóa, phải bật tay trong cài đặt app.
- Nút Back đóng thứ đang mở trong trang trước. Ở màn gốc thì nó đưa app xuống nền như nút Home, không đóng màn chính, để mở lại là có ngay. Cả hai việc nằm ở `AppActivity`, vì phần Back có sẵn của Tauri chỉ chạy trên màn đầu tiên của tiến trình.
- Vuốt bỏ app hay đổi icon thì Android hủy màn chính, và mặc định Tauri thoát cả tiến trình theo: mở lại ngay lúc đó thì màn mới chết cùng. Nên `window::on_run` không cho thoát, và dựng khung mới (`main-2`, `main-3`…) khi màn được mở lại. Tắt tiến trình lúc nào là việc của Android. Không còn màn nào thì Rust không gọi được `RingPlugin`; lời nhắc khi đó đi qua câu trả lời của `Core.ask`, như lúc app đã tắt.
- Bấm widget hay thông báo lúc trang còn đang nạp thì chỗ cần mở đợi trong `DOOR` (`shell/src/widget/bridge.rs`) tới khi trang gọi lệnh `open`. Đừng báo thẳng cho trang trước lúc đó: Tauri bỏ luôn tin mà chưa ai nghe.
- App đã đóng vẫn đồng bộ, khi máy đã ghép và công tắc "Giữ kết nối khi đã đóng app" (Cài đặt, Máy và sao lưu) đang bật; mặc định bật. Android bắt dịch vụ kiểu này có một thông báo thường trực, app để nó không kêu. `Keep.kt` giữ tiến trình sống. Vuốt bỏ app thì `Shell` vẫn nối tiếp; tiến trình bị tắt rồi được dựng lại thì `shell/src/night.rs` giữ dữ liệu và kết nối.
- Tới giờ nhắc thì app hỏi server trước, đợi tối đa 4 giây, rồi mới kêu: việc vừa xong ở máy khác thì không kêu nữa. Lời nhắc đang hiện mà được trả lời ở máy khác thì tự gỡ. Vuốt bỏ thông báo là đóng lời nhắc trên mọi máy.
- Android tự gộp các thông báo của app thành một nhóm. Bấm vào nhóm thì nó gỡ hết thông báo rồi mở app mà không nói là vì việc nào, nên thẻ trong app là chỗ duy nhất còn lại. Vì vậy trang nào vừa dựng xong cũng hỏi phần nền các lời nhắc chưa ai trả lời (`App::fetch_due`), và phần nền ghi chúng xuống máy (khóa `due`, `shell/src/tick.rs`) để tiến trình bị tắt rồi mở lại vẫn còn. Thẻ cũ hơn một ngày thì thôi. Trả lời ở thẻ hay ở thông báo thì nơi kia tự gỡ.
- Máy nằm yên lâu với màn hình tắt thì Android cắt mạng của app, tới khi mở màn hình mới khớp lại. Bấm "Cho phép" ở dòng "Chạy không giới hạn pin" thì hết.
- Vài hãng điện thoại tự tắt app chạy ngầm và làm trễ lời nhắc. Nếu gặp, vào cài đặt pin của máy và cho BlitzBlitz chạy không giới hạn.
- `shell/gen/android` là dự án Android. Nó được sinh từ mẫu của Tauri rồi sửa tay: `AppActivity.kt` (bàn phím và mép màn hình), `themes.xml`, quyền, chữ ký, icon, và mọi thứ của widget. Đừng chạy lại `tauri android init`.
- **Đổi icon app:** Android không cho đổi icon lúc app đang chạy, nên mỗi icon là một cửa vào riêng (`activity-alias`) trong manifest, và mỗi lúc chỉ một cửa được bật. `Icons.kt` đổi cửa khi người dùng rời app, trừ lúc app đang chờ một màn chọn ảnh. Android đóng màn được mở từ cửa vừa tắt, nên `Icons.kt` tự đóng màn đó trước rồi mới đổi. Cửa của icon gốc tên là `.MainActivity`, đừng đổi tên: icon đã đặt ở màn hình chính trỏ vào tên đó. Có máy bỏ icon cũ khỏi màn hình chính sau khi đổi, khi đó kéo lại từ danh sách app.
- Các cửa đó và file icon do `node scripts/icons.mjs` viết ra từ tranh `ui/parts/src/art/icon-*.svg`.

## Widget ở màn hình chính

Giữ tay vào chỗ trống trên màn hình chính, chọn Widget rồi tìm BlitzBlitz. Có 14 cái, danh sách và luật ở mục "Widget trên điện thoại" trong [context.md](context.md).

- **Ai làm gì:** `shell/src/widget/` tính ra danh sách nét vẽ và chỗ bấm. `Painter.kt` biến nó thành ảnh. `Widgets.kt` đưa ảnh lên màn hình chính và chuyển mỗi lần bấm về Rust. Thêm hay sửa widget thì gần như chỉ sửa `faces.rs`; widget nuôi thú ở `pet.rs`.
- **Hình con thú:** một bản duy nhất cho mọi máy, ở `ui/widgets/src/parts/pet/draw.rs` và `parts/art/pet.txt`. Nó ra chữ SVG, `shell/src/widget/svg.rs` đọc lại thành nét vẽ. File đó chỉ hiểu những thẻ mà `draw.rs` đang dùng, nên vẽ thêm bằng thẻ khác thì phải dạy nó trước.
- **App đang tắt:** Rust tự mở dữ liệu trong lần bấm đó rồi đóng lại. Đang giữ đồng bộ nền thì nó dùng luôn dữ liệu đang mở ở đó. Khóa `LIVE` trong `bridge.rs` giữ cho không bao giờ có hai nơi cùng mở dữ liệu.
- **Khi nào vẽ lại:** lúc bấm, lúc dữ liệu đổi (chỉ đổi ở Board thì gom mỗi 30 giây một lần, để không làm chậm lúc đang vẽ), lúc rời app, lúc đổi cỡ, lúc hình sắp cũ (Rust báo giờ), và 30 phút một lần.
- **Thêm một widget mới:** thêm vào `Kind` và `faces.rs`, một lớp trong `Widgets.kt`, một `<receiver>` trong manifest, một `res/xml/widget_*.xml`, tên và câu tả trong `values` và `values-en`, một ảnh xem trước trong `drawable-hdpi` (của Nuôi thú và Flashcard là hình vẽ ở `drawable/widget_*.xml`). Đừng đổi tên lớp đã có: widget người dùng đã đặt sẽ mất.
- **Phông chữ:** `res/font/` gộp từ các file woff2 trong `ui/app/assets/fonts`, vì Android không đọc woff2.
- **Ảnh xem trước:** chụp từ bản vẽ `.tools/design/Wg*.dc.html`.
- **Xem mọi widget trên PC, không cần điện thoại:** lệnh dưới ghi ra `.tools/tmp/widget.html`, có cả bản sáng và tối.

```bash
source .tools/env.sh && cargo test -p blitz-shell --lib widget::tests::gallery -- --ignored
```
