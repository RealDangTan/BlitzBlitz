# Giao diện

Leptos (Rust, chạy trong trình duyệt nhúng của Tauri). Đây là workspace riêng vì nó build ra WebAssembly.

| Crate | Có gì |
|---|---|
| `kit` | Nền: kho dữ liệu `App`, cầu nối `bridge`, cú pháp `view.rs`, danh sách `Each`, và các component cơ bản (nút, icon, chip, Zét...) |
| `parts` | Component dùng chung cỡ lớn: dòng task, khung chi tiết, lịch chọn ngày, Markdown... |
| `tasks` `board` `habit` `profile` `settings` `widgets` | Mỗi màn một crate; `settings` có cả màn chào lần đầu |
| `app` | Khung ngoài: mở dữ liệu, chọn màn, bản máy tính hay điện thoại, lớp trên desktop. CSS và font nằm ở `app/assets` |
| `demo` | Dữ liệu của bản vẽ, để so màn và xem app trong trình duyệt |

Nhấn giữ rồi kéo để sắp xếp các dòng trong dock là `sort_in` ở `kit/src/sort.rs`; dock của Tasks, Board và Profile cùng dùng nó.

Mũi tên của Board tính ở `board/src/wire.rs`, bằng hai thư viện chạy trên máy: [kurbo](https://github.com/linebender/kurbo) cho viền hình, đường cong và điểm gần nhất; [connector-routing](https://github.com/sunsided/connector-routing) cho đường gấp khúc vòng qua hình. Độ võng của đường cong lấy theo công thức của React Flow.

## Thêm một mẫu board

Mẫu nằm ở `board/src/preset/`, mỗi mẫu một file JSON. Không cần viết code:

1. Viết `<tên>.json`. Chỉ kể món nào nằm cạnh món nào (`row`, `col`, `grid`, `frame`, `lanes`, `notes`...); chỗ đứng do `layout.rs` tính theo độ dài chữ, nên bản tiếng Anh dài ngắn khác đi vẫn không đè nhau. Danh sách các loại nằm ở đầu `layout.rs`; xem `persona.json` cho mẫu dạng thẻ, `customer-journey.json` cho dạng bảng, `user-flow.json` cho dạng có mũi tên.
2. Thêm tên file vào `FILES` trong `preset/mod.rs`. Muốn board trống mời nó thì thêm vào `OFTEN`.
3. Chạy `node scripts/lang.mjs --new`, dịch các câu in ra rồi dán vào `core/src/en.tsv`.

Các bài test trong `preset/mod.rs` soát mọi mẫu: đọc được file, mũi tên trỏ đúng chỗ, không món nào đè nhau hay tràn khỏi khung.

## Thêm hình hay sticker cho Board

- Hình: thêm một dòng `look` và tên vào `LIBRARY` trong `core/src/shape.rs`, rồi một nhánh vào `outline` cùng file. Góc bo chỉ để cho mềm thì đi qua `corners` hoặc `soft(…)`, để kiểu Hình trơn bỏ được. Hình là icon có sẵn trong app thì `look` viết `icon:<tên icon>`, không cần nhánh.
- Sticker: thêm một `Stamp` vào bảng trong `core/src/stamp.rs`, vẽ trên lưới 24 × 24. Tám cái đầu là vòng chọn nhanh. Viền giấy trắng do nơi vẽ tự thêm.
- Dịch tên trong `core/src/en.tsv`. Hình thu nhỏ của board và widget tự vẽ theo.

Phông của Board nằm ở `FONTS` trong `board/src/style.rs`, file chữ ở `app/assets/fonts` kèm giấy phép. Phông mới phải đủ dấu tiếng Việt. Chỗ hút thẳng hàng tính ở `board/src/snap.rs`.

Xuất board ra file nằm ở `board/src/export/`: nó đọc từng món đang vẽ trên trang rồi viết thành SVG, còn PNG và PDF là ảnh chụp SVG đó. Component nằm trong một món chỉ nên dùng nền trơn, viền, bóng không nhòe, ảnh nền, chữ và `<svg>`; gradient, `::before`, `::after` không ra được file.

## Bản vẽ là chuẩn

Mỗi component ứng với một file `.dc.html` cùng tên trên bản vẽ. Chuỗi `style`, tên `keyframes`, thời lượng, thứ tự thẻ và chữ được chép nguyên văn. Màn mới hoặc đổi luồng lớn thì vẽ trước rồi mới code.

Góp ý lẻ trên app nháp thì sửa code trước, rồi cập nhật bản vẽ trong cùng đợt (người dùng chốt ngày 24/12/2026):

1. Liệt kê file của bản vẽ, lưu kết quả ra file, chạy `python .tools/art-diff.py <file đó>`. File nào khác bản ở `.tools/design/` là có người vừa sửa: đọc lại file đó trước.
2. Sửa component cùng tên trong `.tools/design/`, chạy `same.mjs` để chắc hai bên khớp.
3. Gửi lên đúng những file đã đổi, rồi ghi phiên bản mới vào `.tools/design-version.txt`.

Đợt sửa ngày 24/12/2026 không gửi lên: người dùng bảo không cần cập nhật bản vẽ trên mạng. Vì vậy `.tools/design/` đang mới hơn bản trên mạng, và `art-diff.py` sẽ báo khác ở các file đó.

Ngày 25/12/2026 đã gửi lên phần Profile: Main xếp bằng khối (`Profile-main`, `Profile-khoi`) và Shop (`Profile-shop`) thay cho trang Skill, cả bản điện thoại.

Sau bảy góp ý cùng ngày, phần này đã vẽ lại, gửi lên và được người dùng duyệt. Cùng ngày `ui/profile` đã có code của Main và trang Kết quả nổi bật (`Block`, `BlockChip`, `BlockForm`, `MeSection`, `Dialog`, `Banner`, `BannerPick`, `ResultDetail`, `ResultsView`, và `ProfileHero`, `HobbyTile`, `ResultCard` viết lại), chưa so bằng `same.mjs`. Ngày 26/12/2026 có nốt code của Thành tích (`WinMedal`, `WinShelf`, `WinDetail`, `WinsView`), `MyselfPanel` và Shop (`ShopStall`, `ShopCard`, `ShopGot`, `SaleTag`), cũng chưa so. `MyselfPanel` trên bản vẽ đã vẽ lại và gửi lên cùng ngày: dán chữ, thả file, nút "Để Zét xếp". Thêm sáu màn (`Profile-bia`, `Profile-sua`, `Profile-myself`, `Profile-thanh-tich`, `Profile-ket-qua`, `Profile-shop-mua`, có cả bản `M-`) và các component `Dialog`, `Banner`, `BannerPick`, `WinMedal`, `WinShelf`, `WinDetail`, `WinsView`, `ResultDetail`, `ResultsView`, `BlockForm`, `MyselfPanel`, `SaleTag`, `ShopCard`, `ShopGot`. `Shop` thôi dùng `ShopItem`; `PetGame` vẫn dùng. Vì `bz.css` trên mạng chưa có đủ biến, các file này được đổi `var(--…)` thành mã màu sáng lúc gửi, nên `art-diff.py` sẽ báo khác dù nội dung giống nhau.

Cùng ngày đã gửi lên 30 mẫu widget desktop để chọn (`Dw*`), ba cảnh ghép (`Widget-dang-lam`, `Widget-ban-trong`, `Widget-cuoi-ngay`) và bốn mảnh dùng chung (`WidgetMini`, `DeskCut`, `EdgeBar`, `IsleStrip`). `WidgetBox` có thêm `onFold`. Cùng ngày người dùng bảo code cả 30 mẫu: code nằm trong `widgets/src/desk/more/`, mỗi mẫu một file, bảng tên ở đầu `more/mod.rs`. Ngày 26/12/2026 thêm Tuần này (`week.rs`) và Bốc một việc (`dice.rs`). Cùng ngày 30 widget thành món bán trong Shop; từ 30/12/2026 chỉ còn bán 10 cái cho vui. Câu tả của cả hai loại ở `core/src/shop.rs`, Cài đặt cũng lấy từ đó. `Shop` và `ShopArt` trên bản vẽ đã có đủ 30 món. Ba cảnh ghép thì không có code, chúng chỉ để xem thử.

Ngày 25/12/2026, mã màu trong `.tools/design/` đổi thành `var(--…)` để có bản tối. Đợt này cũng chưa gửi lên mạng. Các bản vẽ `Dw*` vẫn còn mã màu cứng; code của chúng đã dùng `var(--…)`.

Cùng ngày, `HabitScreen` và `BoardScreen` đổi theo góp ý về canvas: thanh trên của Habit phẳng và giữ luôn nút bàn tay, nút "Xem toàn bộ nội dung", cụm thu phóng; Board có thêm nút đó; thứ trên canvas Habit thôi trượt khi đổi chỗ. Cũng chưa gửi lên mạng.

Đảo nhỏ có code cùng ngày, cho bản 0.1: `PetGame`, `PetIsle`, `Pet`, `PetLand`, `Curio`, `EnergyTag`, `CoinTag`, `ShopItem`, `ShopArt`. Bản vẽ của chúng trong `.tools/design/` đã đổi màu khung và chữ sang `var(--…)`; màu của hình minh họa để nguyên, vì hòn đảo luôn là ban ngày. `WidgetArt` có thêm hình `isle`. Phần của các bản sau (ghép đôi, bản đồ, sổ, khách) chỉ có trên bản vẽ.

Bản 0.2 "nhà của thú" có code ngày 26/12/2026, trong `ui/widgets/src/desk/isle/`: `house.rs` là khung nhà, con thú và mọi cú chạm; `house/rooms.rs` là bốn phòng; `house/games.rs` là năm trò ngắn; `house/book.rs` là trang của con thú và cuốn sổ; `mini.rs` là thẻ thu nhỏ. Hình ở `parts/house_art.rs`, `parts/pet.rs`, `parts/pet/face.rs` và `parts/art/`. Trên bản vẽ là `HouseWidget`, `PetHouse`, `PetRoom`, `Food`, `HouseMini` (khung G20 tới G33). Code có nhiều nội dung hơn bản vẽ (30 món, trò chơi, sổ, đồ đeo); người dùng bảo không cần cập nhật bản vẽ, nên khi lệch thì theo code. Trong nhà luôn là cảnh sáng như ngoài đảo, chỉ các trang phủ lên (trò chơi, sổ, trang con thú) đổi theo bản tối.

Thử nhà của thú trên trình duyệt: dựng bản demo rồi gieo bản ghi qua `sessionStorage['blitz-more']` (`ui/kit/src/bridge/web/shell.rs`), như con thú đã nuôi nhiều ngày.

`NotePin` và `WidgetScreen` có thêm núm kéo đổi cỡ ghi chú (25/12/2026), cũng chưa gửi lên mạng.

`PresetTile` thay cho `StartTile`, và `BoardScreen` có lời chào mới cùng thư viện mẫu (25/12/2026), cũng chưa gửi lên mạng. Bản vẽ chỉ chứa bốn mẫu đầu; đủ bộ thì xem trong code.

`SettingsScreen` (trang AI) và `BoardScreen` có thêm phần AI qua API, nghe qua API, MCP và góc của Zét trên Board (25/12/2026), cũng chưa gửi lên mạng. Ba bảng nhập khóa, chọn model và nối hệ thống chỉ có trong code (`settings/src/screen/remote.rs`, `links.rs`), chưa có trên bản vẽ. Chưa chạy `same.mjs`.

Ngày 25/12/2026, `MarkdownDoc` đổi theo góp ý: bấm ảnh là mở `PhotoViewer` (xem to, phóng, kéo), nút "Bỏ ảnh" chuyển vào đó. Chưa gửi lên mạng, chưa chạy `same.mjs`. Trên bản vẽ, `PhotoViewer` chỉ phóng bằng nút và bấm đúp; bánh lăn, kéo và chụm hai ngón chỉ có trong code.

`ZetChat` có thêm nút lịch sử, nút Tracing, nút nói và Zét nhảy trong lúc chờ (25/12/2026), cũng chưa gửi lên mạng, chưa chạy `same.mjs`. Bảng lịch sử và bảng Tracing (`ChatPast`, `ChatTrace`) chỉ có trong code.

Ngày 26/12/2026, `TimeWheel` quay vòng và bấm đúp thì gõ được; `SectionCard` hiện nút cộng cho cả nhóm "Chưa có section"; câu dưới "Ngày mới bắt đầu lúc" ở `SettingsScreen` đổi theo mốc 0:00. Chưa gửi lên mạng, chưa chạy `same.mjs`. `TasksScreen` trên bản vẽ không có nhóm "Chưa có section", nên việc mới ở đó vẫn vào Section đầu.

Ngày 26/12/2026 thêm đường ra cho mọi hộp nổi và cảnh chuyển khi đổi màn (mục Chuyển động ở dưới). Trong `.tools/design/` đã thêm hiệu ứng mở còn thiếu ở `PriorityMap`, `YearHeat`, `SectionPill`, `PhotoViewer`, `ProfileScreen`, `BoardScreen`, thẻ `data-dock` ở `Dock`, và đường ra trong `bz.css`. Đường ra và cảnh chuyển chỉ chạy trong app. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 26/12/2026, các thứ sau mới chỉ có trong code, chưa sửa trên bản vẽ: nút Bây giờ và cộng phút (`TimeQuick`), 14 kiểu thẻ đếm ngày thêm sau cùng ổ khóa theo Level (`CountPaper`, `CountPicker`), kệ thành tích theo độ rộng, chọn ảnh cho kết quả (`PicPick`), icon và màu của thư mục ở Board và Profile, Đảo nhỏ mở trong app trên điện thoại (`IsleSheet`), widget Nuôi thú cho Android, trang Quà lên Level (`screen/levels.rs`, `GiftArt`) cùng dòng quà trong khối Level, sáu ảnh bìa và tám đồ đeo là quà lên Level, nhãn "Tặng ở Level N" trên `ShopCard`, nút "Mở đảo" ở đầu trang Shop khi dùng ngón tay (`ShopStall`), hai nút ở đầu trang Main xuống dòng khi cửa sổ hẹp (`ProfileHero`), nút "Chỉ vẽ bằng bút" ở Board khi dùng ngón tay (`ViewTools`), trang AI và giọng nói trên Android (khóa API, model, công tắc "Nghe qua API"), nút nói và nút Tracing của khung chat trên điện thoại, góc của Zét ở Board trên tablet nằm ngang.

Cũng ngày 26/12/2026, đợt thêm đồ làm đẹp cũng mới chỉ có trong code: hình nền của màn Tasks (`Wall` trong `ui/parts/src/wall.rs`, tranh ở `parts/src/art/wall-*.svg`), bảng chọn hình nền và bảng chọn icon app trong Cài đặt (`settings/src/screen/looks.rs`), icon app (`AppIcon` trong `ui/parts/src/app_icon.rs`), mục "Xu đến từ đâu?" cuối trang Shop, trang con "Làm đẹp" cùng các kệ mới của Shop, hình món hàng (`WareArt`), nút "Dùng" trên sân khấu cho mọi loại món (`ShopStall` đổi `onSet` thành `useText` và `onUse`), nhãn giá trên ảnh bìa và kiểu thẻ bán ở Shop, 14 ảnh bìa, 11 kiểu thẻ, 19 đồ đeo và 6 loài thú mới.

Thêm một hình nền: vẽ `parts/src/art/wall-<mã>.svg`, thêm một dòng vào `WALLS`, rồi cho nó một chỗ trong `core/src/rewards.rs` (quà lên Level) hoặc `core/src/shop.rs` (`DRESS`). Trong tranh, màu nào cũng viết `light-dark(#ngày,#đêm)`, và không dùng id, gradient hay `<defs>`, vì một tấm có thể hiện nhiều chỗ cùng lúc.

Thêm một icon app:
1. Vẽ `parts/src/art/icon-<mã>.svg`: đúng hai dòng, `<g>` nền rồi `<g>` hình, khung 108 × 108. Android cắt viền theo máy, nên hình phải nằm trong ô 72 × 72 ở giữa. Không dùng id hay gradient; màu viết thẳng, vì icon không đổi theo Sáng, Tối.
2. Chạy `node scripts/icons.mjs` để tạo file cho Windows và Android.
3. Thêm một dòng vào `APP_ICONS` (`ui/parts/src/app_icon.rs`) và một dòng vào `LOOKS` (`shell/src/badge.rs`).
4. Cho nó một chỗ trong `core/src/rewards.rs` hoặc `core/src/shop.rs`. Test ở `ui/parts` và `shell` báo ngay nếu còn sót chỗ nào.

Cũng ngày 26/12/2026, sửa cả code lẫn `.tools/design/`: `HabitDot` nhỏ lại (cột 68px, bong bóng bán kính 21) cho bốn cột vừa thẻ, và `HabitBubble` không có tên thì không in dòng "hôm nay" vào trong hình. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 26/12/2026, phần nói để thêm task chuyển hẳn vào thanh Add task, sửa cả code lẫn `.tools/design/`: `AddTaskBar` thay prop `micOn` bằng `hearing` (`open`, `listen`, `think`) và có hai nút Bỏ, Nói xong; bỏ component `VoiceCard`; bốn màn `Giong-nghe`, `Giong-xem` và hai bản `M-` vẽ theo cách mới. `AddTaskBar` có thêm `thought` (dòng "Zét đang đọc lại…") và `sendSay`; `TasksScreen` có phần các task tách từ một câu (`more`, trong code là `MoreTasks`), xem ở `Giong-xem` và `M-Giong-xem`. Chip Hạn, chip tag và sơ đồ `Flow1` chưa sửa trên bản vẽ. Chưa gửi lên mạng, chưa build, chưa chạy `same.mjs`.

Ngày 27/12/2026: thẻ báo bản mới (`UpdateCard`) và nhóm "Bản cập nhật" của trang Chung, cùng ở `settings/src/update.rs`, chỉ có trong code. Xem thử trên bản demo bằng tin giả: `dispatchEvent(new CustomEvent('blitz', { detail: '{"event":"update","body":{"now":"1.2.0","stage":"ready","fresh":{"version":"1.3.0","notes":[{"vi":"…","en":"…"}],"bytes":11739760,"page":""}}}' }))`.

Ngày 27/12/2026, sửa cả code lẫn `.tools/design/`: `FolderPick` đang chọn mà có thư mục con thì dấu tích đứng trước mũi tên, không chồng lên nó. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 27/12/2026, sửa cả code lẫn `.tools/design/`: `TopBar` có thêm `onTitle` và `titleOn` để tên bấm được; `BoardScreen` bỏ tên in trên mặt vẽ, ô đổi tên và chỗ để board mở ra dưới tên ở thanh trên. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 27/12/2026, sửa cả code lẫn `.tools/design/`: `HabitScreen` có dải sáu màu đứng cạnh ghi chú đang viết, và menu chuột phải cho ghi chú và ảnh. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 27/12/2026, sửa cả code lẫn `.tools/design/`: trong `TasksScreen`, Effort đi theo độ dài trên lịch khi người dùng chưa tự chọn, nên chấm trên ma trận, chip và hình tròn của thanh Add task cũng đổi theo. Luật nằm ở `Task::settle_effort` và `Draft::known_effort` trong `core`; màn hình không tự tính lại. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 27/12/2026, sửa cả code lẫn `.tools/design/`: trong `WidgetScreen`, các thẻ trên thanh kéo lên xuống để xếp chỗ và có menu chuột phải; `NoteTray`, `JumpGame` có thêm `onGrab`; `SettingsScreen` có dòng "Thứ tự trong thanh". Trong code, mỗi thẻ nằm trong một `BarCard` ở `widgets/src/desk/order.rs`, phần tự cuộn dùng `roll` của `kit/src/sort.rs`. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 27/12/2026, sửa cả code lẫn `.tools/design/`: cắt ảnh trên Board (`SelectFrame` có thêm `cuts`, `NoteBar` có nút Cắt ảnh, `Icon` có thêm `crop`) và chọn màu tự do (`FreeColor` mới, `ColorPick`, `InkRow` và `NoteBar` có thêm nút đó). Cách kéo để cắt nằm ở `board/src/screen/crop.rs` và chỉ có trong code. Màu tự do đi qua `core/src/paint.rs`, nơi tính sẵn màu cho nền sáng và nền tối; màn hình không tự pha màu. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 27/12/2026, các thứ sau của Board mới chỉ có trong code, chưa sửa trên bản vẽ: món Sticker trên khay (`ToolArt` có thêm `stamp`), vòng chọn sticker (`StampWheel`), hình của sticker và của thư viện (`StampArt`, `ShapeArt`), bảng Thư viện hình (`ShapesSide`), bảng Kiểu (`StyleCard`, `PickBox`) cùng nút Kiểu trên `NoteBar`, núm xoay của `SelectFrame`, đường kẻ lúc hút thẳng hàng (`Guides`), ba hiệu ứng `bz-dab`, `bz-burst`, `bz-wheel` trong `bz.css`. Sáu icon `cpu`, `database`, `git-branch`, `server`, `square-terminal`, `wifi` thêm tay vào `icons.rs`, chưa có trong bảng của `Icon.dc.html`, nên sinh lại file đó thì phải thêm chúng vào bảng trước.

Ngày 28/12/2026, sửa cả code lẫn `.tools/design/`: thẻ nhắc của Habit là component mới `HabitPop` trong `parts`, dùng ở app, desktop và phủ cả màn hình trên điện thoại (`full`). `HabitBubble` có thêm `fill`, `slip`, `onCharge`; `HabitLogForm` chuyển từ `habit` sang `parts` và có thêm `bare`; `ReminderCard` giờ chỉ dành cho Task nên bỏ `icon` và `hue`. Các bước chờ, mừng, kể lại và việc lưu nằm ở `HabitDue` (`ui/kit/src/due.rs`). Chưa chạy `same.mjs`.

Cũng ngày 28/12/2026, sửa cả code lẫn `.tools/design/`: `FlowBox` chưa có chữ thì để trống, bỏ chữ gợi ý "Tên bước". Chưa gửi lên mạng, chưa chạy `same.mjs`. Kiểu Hình trơn (`raw`) mới chỉ có trong code, như cả bảng Kiểu.

Cũng ngày 28/12/2026, sửa cả code lẫn `.tools/design/`: phím tắt của Board. `Menu` có thêm `keys` (phím ở cuối dòng), `KeyCap` có thêm `small`, `KeyGuide` là tấm nhắc phím mới, `Icon` có thêm `chevrons-up` và `chevrons-down`, `SettingsScreen` liệt kê đủ phím của Board, `BoardScreen` có bốn dòng đổi lớp trong menu. Mẩu phím hiện trên nút khi giữ Alt và việc giữ Alt kéo ra bản sao chỉ có trong code. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 28/12/2026, widget Flashcard (`FlashPin` trong `widgets/src/desk/more/flash.rs`) và phần tùy chỉnh của nó trong `SettingsScreen` mới chỉ có trong code, chưa có trên bản vẽ. `Go::Settings("flash")` mở thẳng phần tùy chỉnh đó.

Cũng ngày 28/12/2026, widget Mã xác thực (`CodesPin` trong `widgets/src/desk/more/codes.rs`) và phần tùy chỉnh của nó trong `SettingsScreen` mới chỉ có trong code, chưa có trên bản vẽ. Tấm mã QR của `PairCard` tách thành `QrSheet` trong `parts` để hai nơi dùng chung, hình không đổi.

Ngày 30/12/2026, sửa cả code lẫn `.tools/design/`: Avatar trong `TabItem` nhỏ bằng icon để chữ các tab thẳng hàng, và `PlaceMenu` chỉ còn một thanh cuộn cho cả bảng. Mục Ủng hộ tác giả của Cài đặt (`settings/src/screen/support.rs`) mới chỉ có trong code. Trên điện thoại, phần Giọng nói của Cài đặt giờ giống hệt máy tính (chọn "Gói trên máy" hay "Qua API", dòng Tiếng bạn nói và dòng Gói nghe), cũng mới chỉ có trong code. Chưa gửi lên mạng, chưa chạy `same.mjs`.

Cũng ngày 30/12/2026, sửa cả code lẫn `.tools/design/`: `FileRow` có một chỗ cố định ở cuối dòng, nút "…" hiện ra đúng chỗ của chữ đuôi file nên không gì bị đẩy đi, và `FolderGroup` có thêm `leaf` (`DockItem` nhận chevron `blank`) cho thư mục không có gì bên trong: bỏ mũi tên mà vẫn chừa chỗ, để icon và tên thẳng cột. Chưa gửi lên mạng, chưa chạy `same.mjs`. Các thứ sau mới chỉ có trong code: dock của Profile chỉ hiện board, Project con, thư mục con và file đã ghim (`profile/src/screen/dock.rs`); trang Widget của Cài đặt có ô tìm, chip lọc, khu Có sẵn và khu Trong Shop (`settings/src/screen/widget_list.rs`), cùng `WidgetCard` gọn hơn, dùng chung cho máy tính và điện thoại, có thêm `price` và `gift`. `Shop` và `ShopArt` trên bản vẽ vẫn còn 20 widget nay đã có sẵn.

Cũng ngày 30/12/2026, sửa cả code lẫn `.tools/design/`: `FlowBox` gõ được nhiều dòng và cắt gọn chữ dài bằng dấu "…", nhãn của `MoodFrame` cũng vậy. Chưa gửi lên mạng, chưa chạy `same.mjs`. Các thứ sau mới chỉ có trong code: bảng chọn màu của `FreeColor`, nhóm Canh chữ trong bảng Kiểu, và bảng Xuất ra file của Board (`board/src/screen/export.rs`).

Cũng ngày 30/12/2026, các thứ sau mới chỉ có trong code: bước thứ ba của `OnboardScreen` ("Dữ liệu ở trên máy bạn", `KeepPick` trong `settings/src/onboard/mod.rs`; bản vẽ vẫn là hai bước), hướng dẫn dựng kho trong bảng nối máy (`PairSetup` trong `settings/src/screen/panels.rs`), và khung quét mã QR bằng camera trong app (`settings/src/scan.rs`).

Riêng `app/assets/bz.css` là bản sao của `bz.css` trên bản vẽ.

Bản vẽ chép về máy ở `.tools/design/`. Bộ chuyển `.tools/dc2rs.mjs` dịch phần thẻ của một file sang `view!`; phần tính toán (`renderVals`) thì dịch tay.

## Cách bản vẽ dựng thẻ

App dựng đúng như vậy, bộ chuyển đã lo sẵn:

- Mỗi component là một `<div>` trống bọc ngoài, bên trong mới là thẻ của nó. Trong khung flex thì chính `<div>` này là món được xếp, nên bỏ đi là lệch bố cục. Nơi dùng muốn đặt style cho `<div>` đó thì viết `<RailItem label="Tasks" {..} style="height: 100%" />`.
- Chữ chèn vào nằm trong `<span>` (trong `<text>` của SVG thì là `<tspan>`).

## Phím tắt

- Phím của Board nằm ở một chỗ: bảng `MAP` trong `board/src/screen/keys.rs`. Bàn phím, menu, mẩu nhắc trên nút, `KeyGuide` và trang Phím tắt trong Cài đặt đều đọc từ đó, nên thêm một phím là thêm một dòng ở `MAP` và một dòng ở `key_guide`.
- Nút nào có phím thì ghi `data-keys`: `<IconButton … {..} data-keys=Cmd::Undo.keys() />`. Giữ Alt là `watch_alt` (`kit/src/keys.rs`) đặt `data-alt` lên trang, rồi `app.css` vẽ mẩu nhắc. Biến đứng ngay trước `{..}` phải nằm trong ngoặc nhọn, `on_press={go} {..}`, vì `go {..}` bị đọc thành một struct.
- Đọc phím vừa bấm thì dùng `kit::keys::pressed`, so thì dùng `kit::keys::is`: chúng tính theo vị trí phím, nên bộ gõ tiếng Việt không làm sai.

## Cú pháp

`use kit::prelude::*;` rồi viết gần như bản vẽ:

```rust
#[component]
pub fn CountBadge(
    #[prop(into)] count: Signal<f64>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let many = calc(move || count.get() > 99.0);
    view! {
        <div>
            <button type="button" data-hue=at!(hue) on:click=fire!(on_press) style=css!("width: {}px", count)>
                <Show when=yes!(many)>"99+"</Show>
                <span>{txt!(count)}</span>
            </button>
        </div>
    }
}
```

- Prop luôn là `Signal<T>` với `#[prop(into)]`, nhận được giá trị thường, `RwSignal`, `Memo`, hoặc `calc(move || ...)`. Closure trần thì không nhận, bọc bằng `calc`.
- Chữ cố định (`hue`, `kind`, `priority`) là `&'static str`; chữ của người dùng là `String`; số là `f64`.
- Việc khi bấm là `On` (sự kiện chuột) hoặc `On<T>` (giá trị được chọn). Để trống được. Gọi bằng `fire!(x)` trong `view!`, `x.call(v)` trong code.
- `calc` tính lại mỗi lần đọc. Phép tính duyệt nhiều bản ghi thì dùng `app.memo(...)` hoặc `Memo::new`.
- Nhiều biến tính ra từ cùng chỗ: gộp vào một struct, `let v = calc(...)`, rồi `css!("{}px", v.pad)`.
- Danh sách: `<Each list=rows key=|_, row| row.id.clone() let:row>`, `row` là `Signal`. Thứ có thể kéo, xóa hay đang gõ dở thì khóa bằng id.
- Thuộc tính vắng mặt: để `Option`, `at!` tự bỏ thuộc tính khi `None`.
- Ô nhập: `prop:value=...` và `on:input`, không dùng `value=`.
- Trong `<svg>`, nét tĩnh viết `d={"M1 2"}` (có ngoặc nhọn). Viết `d="M1 2"` thì Leptos bọc thêm một thẻ `<g>`, làm hỏng các luật CSS đếm con.
- Hình SVG tĩnh lớn để thành file trong `art/` rồi `inner_html=include_str!(...)`.

## Màu và chữ

Màu, cả trong code lẫn bản vẽ:

- Chỉ viết `var(--tên)`. Biến khai báo ở `bz.css` bằng `light-dark(màu sáng, màu tối)`. Thiếu màu thì thêm biến ở đó.
- Chữ mang màu nhãn: `--hink` khi nằm trên `--face`, `--tink` khi nằm trên nền nhạt hoặc trên giấy. Dùng nhầm thì chữ chìm trong nền tối.
- Thứ luôn giữ màu sáng, như giấy ghi chú, đặt `color-scheme: light`.
- Màu nét vẽ của Board lưu bằng mã gốc, lúc hiện mới qua `pen(...)`.

Chữ hiện ra màn hình:

- Viết `t!("câu tiếng Việt")`, có biến thì `t!("Còn {n} việc", n)`. Câu tiếng Việt cũng là khóa tra trong `core/src/en.tsv`, mỗi dòng là câu Việt, dấu tab, câu Anh. Chưa dịch thì hiện tiếng Việt.
- Trong `const` thì viết `vi!("…")`, nơi dùng gọi `t!(TÊN)`.
- Một từ hai nghĩa thì ghi thêm nơi dùng: `t!("Lịch" @ "habit")`, khóa trong bảng là `Lịch@habit`.
- Số nhiều tiếng Anh viết trong bảng: `{n:task|tasks}`.
- `node scripts/lang.mjs` kể câu thiếu, dòng sai và dòng thừa.
- Đừng nhận nút hay ô theo chữ đang hiện, vì chữ đổi theo ngôn ngữ.

## Chuyển động

Thứ gì mở ra có hiệu ứng thì đóng lại cũng có. Phần chạy nằm ở `app/assets/motion.js`, component chỉ khai phần mở.

- **Hộp nổi** (menu, bảng, tấm trượt, trang con, câu báo): viết hiệu ứng mở ngay trong `style`, ví dụ `animation: bz-rise .2s ease`, rồi dùng `<Show>` như thường. Lúc `<Show>` gỡ nó, `motion.js` để lại một bản sao chạy đường ra tương ứng.

  | Mở | Đóng | Dùng cho |
  |---|---|---|
  | `bz-fade` | `bz-fade-out` | nền che, chú thích, thứ đã có `transform` riêng |
  | `bz-rise` | `bz-sink` | menu, thẻ, hộp giữa màn |
  | `bz-drop` | `bz-lift` | thứ thả xuống từ mép trên |
  | `bz-up` | `bz-down` | tấm trượt từ đáy |
  | `bz-page`, `bz-slide` | `bz-page-out`, `bz-slide-out` | trang con, bảng bên phải |
  | `bz-nav` | `bz-nav-out` | danh sách bên trái của điện thoại |

  Hiệu ứng mở mới thì thêm đường ra vào `bz.css` và vào bảng `OUT` trong `motion.js`. Tên hiệu ứng phải nằm trong `style`; đặt qua `class` thì `motion.js` không thấy.
- **Đổi chỗ** (đổi màn, đổi thư mục, vào trang con, quay ra): bọc việc đổi trong `scene(Way::In, move || …)`. Việc đó chạy ở khung hình sau, nên thứ gì cần kết quả của nó thì đặt luôn vào trong. `scene` lồng nhau chỉ thành một cảnh. Hình dáng từng hướng nằm ở `data-way` trong `app.css`. Bấm trong lúc cảnh đang chạy thì `motion.js` dừng cảnh, giữ cú bấm rồi chuyển tới đúng thẻ khi trang mới đứng yên; cú chuyển lại có `isTrusted` là `false`.
- **Dòng trong danh sách** có `data-task` hoặc `data-note`: tự mở ra và khép lại khi thêm hay bớt tối đa ba dòng. Đang kéo thì không.
- Đừng dùng `AnimatedShow`: nó giữ khối thật sống thêm một lúc, nên bấm và phím tắt vẫn trúng thứ đã đóng.
- **Đang nghĩ**: chữ nào mang `data-think` thì có dải sáng xám trắng chảy qua (`bz.css`). Nó tự lo màu chữ, nên đừng đặt `color` hay `background` trong `style` của chính khối đó. Giảm chuyển động thì chữ đứng yên một màu.
- Bật giảm chuyển động thì cả ba đều tắt. Hiệu ứng gọi bằng `animate(...)` phải tự hỏi `calm_motion()`.
- Bản sao mang `class="bz-leave"` và sống dưới 0,2 giây. Bài thử nào đếm thẻ ngay sau khi đóng thì đợi nó mất, hoặc chạy với `reducedMotion: 'reduce'`.

## Dữ liệu

```rust
let app = App::here();
let title = app.memo(move |d, clock| d.tasks.get(&id).map(|t| t.title.clone()));
app.send(Action::Done { id, on: None });                      // không cần kết quả
let reply = app.act(action).await?;                            // cần kết quả
app.send_undoable(action, |_| "Đã xóa".into());               // báo kèm nút Hoàn tác
app.say("Chưa đọc được file này");
```

Ảnh và file của người dùng:

- Hiện bằng `Photo`, không dùng `Pic`. `Pic` chỉ vẽ hình có sẵn của app, nên ảnh thật sẽ thành cái cốc cà phê. Bản vẽ vẫn dùng `Pic` ở những chỗ đó.
- Nhận file bằng `keep_files` (mọi loại) hoặc `keep_photos` (chỉ ảnh) trong `parts/src/attach.rs`. Hai hàm này lo đổi loại ảnh, thu nhỏ và báo file nào bị bỏ. Lấy file từ hộp chọn thì dùng `browse`: nó nhận closure thường, vì `On` chết theo tấm trượt đã đóng.
- Trên Android, Tauri chỉ gửi được JSON, nên `bridge` tự đổi byte sang base64. Lệnh mới có gửi byte thì đọc bằng `raw()` ở `shell/src/commands.rs`.

Giao diện không tự sửa dữ liệu và không tự tính luật (XP, lịch lặp, việc hôm nay...): luật nằm trong `core`. Thiếu hàm thì thêm vào `core` kèm test.

## Thử và so với bản vẽ

```bash
bash .tools/show.sh kit                      # dựng trang trưng bày của crate
cd .tools/pw && node same.mjs kit Button     # so từng giá trị của từng prop với bản vẽ
```

`same.mjs` báo giống khi cây DOM trùng từng dòng và ảnh lệch dưới 0,1%. Mỗi crate có `examples/show.rs` nối tên component với prop. Tên màn trên bản vẽ cũng dùng được (`node same.mjs tasks Hom-nay M-Hom-nay`): công cụ lấy trạng thái của màn đó từ bản vẽ, bấm theo, và bỏ qua thanh trạng thái, bàn phím giả. Máy đang bận mà báo khác thì thử lại với `--steps '[["wait",1500]]'`, vì bản vẽ có thể chưa tải xong.

Clippy và test phần tính toán của các crate: `bash .tools/ui-check.sh kit parts tasks`.

Bản nháp đang mở thì `node wait-live.mjs <file vừa sửa...>` (trong `.tools/pw`) đợi nó dựng xong và in lỗi biên dịch, khỏi chạy thêm một lượt `cargo`.

Xem cả app trong trình duyệt, không cần vỏ Tauri: `node scripts/build.mjs ui --demo` ở thư mục gốc, rồi mở `ui/dist-demo` qua một máy chủ tĩnh. Dữ liệu nằm trong trình duyệt. `?sample` nạp dữ liệu của bản vẽ, `?phone` là bản điện thoại, `?tablet` là tablet (đổi bố cục theo cỡ cửa sổ), `?desk` là lớp trên desktop.

Các bài thử cả app, chạy trong `.tools/pw`:

| Lệnh | Thử gì |
|---|---|
| `node app-try.mjs` | Mở từng màn trên `ui/dist-demo`, xem có lỗi console không |
| `node tablet-try.mjs` | Tablet nằm ngang, cầm dọc, xoay ở từng màn: đúng bố cục, không tràn, không mất chữ đang gõ; bàn phím mở; kéo, chụm và nút Back bằng ngón tay |
| `node monkey.mjs 35 2` | Bấm, kéo, gõ ngẫu nhiên 35 giây mỗi màn; số sau là hạt giống, giữ nguyên thì lặp lại đúng chuỗi đó. Thêm `tablet` ở cuối thì thử bản tablet, có xoay máy và nút Back |
| `node nha-try.mjs [bài...]` | Nhà của thú trong Đảo nhỏ: bốn phòng, sáu trò, sổ, ra đảo, thu nhỏ, bản tối, tiếng Anh. Thêm `loai` để chụp 14 loài ở mọi dạng |
| `node use-try.mjs <exe>` | Ngày đầu dùng app, có đóng mở lại. Bỏ `<exe>` thì chạy trên `ui/dist-demo` |
| `node canvas-try.mjs` | Chuột thật trên bản nháp đang chạy: dời và phóng canvas ở Board, Habit; kéo món từ khay, vẽ hình, mũi tên bám, ô chữ |
| `node go-try.mjs` | Phím tắt mở app từ mọi màn: con trỏ phải vào đúng ô |
| `node pair-try.mjs <exe>` | Ghép hai app thật qua server chạy trên máy này |
| `node desk-try.mjs <exe>` | Lớp desktop, phím tắt, khay, nhắc giờ. Bài này dời chuột thật nên chỉ chạy khi không ai dùng máy, và chạy sau `use-try` |
| `node keys-try.mjs <exe>` | Thẻ nhắc trên app thật mà không đụng chuột phím: thẻ ở góc phải dưới, không gọi Zét ra, kéo được, phím ` chỉ bị giữ khi đang có thẻ. `<exe>` nên là bản chép, đừng chạy thẳng file của app nháp |

Bài nào mở exe cũng dùng dữ liệu riêng trong `.tools/tmp`, không đụng dữ liệu thật.

## Chỗ khác bản vẽ

Tài liệu thắng bản vẽ, nên vài màn cố ý khác: trong Profile, trang Project có thêm dòng "N việc đã xong, N kết quả" và nút "Xong project", Main có thêm ô Level và dòng nhắc việc cũ; màn tạo Habit trên bản vẽ chỉ chọn được một giờ, không giữ Cue sau khi thêm và không tự cuộn tới phần vừa mở, còn bảng chi tiết Habit có thêm phần luật ở `docs/development-note.md`. Khung màn trên bản vẽ có cỡ tối thiểu 1100×700; `app/assets/app.css` bỏ giới hạn đó để cửa sổ nhỏ không bị cắt. Nút "Chọn ngày cụ thể" trong `HabitSchedule` (25/12/2026) mới có trong code, chưa có trên bản vẽ.

## Cửa sổ hẹp

Màn Tasks tự thu gọn theo bề rộng còn lại của bảng việc, không theo cỡ cửa sổ. Mọi mốc nằm ở `tasks/src/screen/fit.rs`; cần mốc mới thì thêm vào đó, đừng viết số lẻ trong component. Phần chỉ cần CSS (dòng task xuống hàng) nằm ở các luật `@container` trong `app/assets/app.css`.

## Điện thoại và tablet

- Cùng một component. `Frame::here()` có hai cờ, đừng dùng lẫn:
  - `phone`: bố cục điện thoại. Dùng khi xếp chỗ và chọn cỡ.
  - `touch`: đang chạy trên Android, ở bố cục nào cũng vậy. Dùng cho thao tác ngón tay, nút Back, và những thứ chỉ PC làm được.
- Tablet nằm ngang có `touch` mà không có `phone`. Mốc đổi bố cục nằm ở `phone_layout` trong `kit/src/screen.rs`. Mốc tính theo chiều cao của màn hình chứ không phải của app, để bàn phím bật lên không làm đổi bố cục.
- Xoay máy là dựng lại màn. Thứ cần sống qua lần xoay thì để trong `State` của màn đó.
- Bố cục máy tính trên tablet: `back_escapes(root, ...)` cho nút Back làm thay phím Esc, còn CSS cho ngón tay nằm ở nhóm `[data-tablet]` trong `app.css`. Bản vẽ không có màn tablet, nên có hai chỗ khác bản desktop: ẩn gợi ý phím `Ctrl K`, và trong Project có nút dấu cộng để chép file vì không kéo file vào được.
- Thứ gì mở đè lên màn thì gọi `back_closes(...)` lúc dựng, để nút Back của Android đóng nó thay vì đưa app xuống nền. `Sheet` và `Page` tự lo.
- Mép máy: `var(--safe-top)` và `var(--safe-bottom)` do `AppActivity.kt` đo. `look.js` lấy mỗi khi trang nạp, và `AppActivity.kt` báo lại khi mép máy đổi.
