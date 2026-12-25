# Bàn giao cho session "Batch test và build tổng hợp"

File tạm. Session viết code ghi vào đây cách kiểm phần của mình; test xong phần nào thì xóa phần đó.

Hai đợt ngày 25/12/2026 đã test: v0.1.0 ([kết quả](../reports/test-gop-25-12-2026.md)) và v0.2.0 ([kết quả](../reports/test-gop-0.2.0.md)). Những mục còn lại ở đây là phần cần điện thoại thật, micro hoặc khóa thật, chưa thử được.

## Giữ cho máy không quá tải

Máy có 16 GB RAM. Lúc viết file này chỉ còn khoảng 1 GB trống, và mỗi lượt `rustc` ăn khoảng 1,5 GB.

- Xem RAM trống trước khi build. Dưới 3 GB thì nhờ người dùng đóng bớt ứng dụng, đừng tự tắt chương trình của họ.
- Mỗi lúc chỉ một lệnh `cargo`. Không giao cho nhiều agent build song song.
- Đặt `CARGO_BUILD_JOBS=2`. Mặc định của repo là 4.
- Đi theo thứ tự ở dưới. Crate trước còn lỗi thì các crate dùng nó cũng không build được, nên đợi sửa xong rồi mới đi tiếp.
- Không mở bản nháp `scripts/live.mjs` trong lúc chạy `cargo`: nó tự build mỗi khi có file đổi.
- Ổ D còn khoảng 25 GB. Hết mỗi chặng lớn thì chạy `node scripts/clean.mjs`.

Trước khi bắt đầu, kiểm tra không có session nào khác đang sửa code, nếu không sẽ build trúng bản đang viết dở. Lúc 12:51, "Folder kéo thả và Board cloud" vẫn đang chạy. Đợi họ xong thì gom vào cùng một đợt. "Game nuôi thú design" đã viết xong, xem mục "Đảo nhỏ" ở dưới.

Chạy `node scripts/lang.mjs` trước khi build. Câu mới chưa dịch thì gửi về session viết câu đó.

## Chặng 1: phần nền

Chạy từng dòng trong Git Bash:

```bash
export CARGO_BUILD_JOBS=2
bash .tools/check.sh core
bash .tools/check.sh store
bash .tools/check.sh files
bash .tools/check.sh sync
bash .tools/check.sh ai
bash .tools/check.sh shell
```

`check.sh` luôn trả mã 0 kể cả khi hỏng, vì có `tail` ở cuối. Phải đọc nội dung nó in ra.

## Chặng 2: giao diện

```bash
export CARGO_BUILD_JOBS=2
bash .tools/ui-check.sh kit
bash .tools/ui-check.sh parts
bash .tools/ui-check.sh tasks
bash .tools/ui-check.sh board
bash .tools/ui-check.sh habit
bash .tools/ui-check.sh profile
bash .tools/ui-check.sh settings
bash .tools/ui-check.sh widgets
bash .tools/ui-check.sh app
```

Lỗi dễ gặp nhất là kiểu dữ liệu quanh `t!`, ghi ở đây để đoán nguyên nhân cho nhanh:

- `t!("câu")` trả về `&str`, còn `t!("câu {n}", n)` trả về `String`. Hai nhánh `if` hay `match` dùng lẫn hai dạng thì thêm `.to_owned()` hoặc `.into()`.
- Mọi giá trị trong câu phải kể ra ở sau và phải in được bằng `Display`. `Signal` thì cần `.get()`.
- `const` không gọi được `t!`. Viết `vi!("…")` trong `const` và `t!(TÊN)` ở nơi dùng.

Mặc định trong test là tiếng Việt, nên câu chữ mong đợi phải y như cũ. Test hỏng vì chữ khác đi thì code sai, không phải test sai.

## Chặng 3: chạy thử cả app trong trình duyệt

```bash
node scripts/build.mjs ui --demo
cd .tools/pw
node app-try.mjs
node tablet-try.mjs
node monkey.mjs 35 2
node use-try.mjs
```

Lệnh đầu ghi vào `ui/dist-demo` và không đụng gì tới app thật. Mỗi bài thử in ra lỗi console và chỗ tràn màn.

## Chặng 4: nhìn từng màn

Mở `ui/dist-demo` và `ban-truoc` qua máy chủ tĩnh. Hàm `serve` và `open` trong `.tools/pw/lib.mjs` làm sẵn việc này. Dữ liệu và đồng hồ của `?sample` là cố định nên ảnh so được với nhau.

| Xem | Cách mở |
|---|---|
| Sáng, tiếng Việt | `?sample`, trình duyệt đặt `colorScheme: 'light'`. So với `ban-truoc` |
| Tối | `?sample`, trình duyệt đặt `colorScheme: 'dark'` |
| Tiếng Anh | `?sample&lang=en` |
| Điện thoại, tablet, lớp trên desktop | Thêm `&phone`, `&tablet`, `&desk` |

Bản sáng chỉ được khác `ban-truoc` ở hai chỗ: vài mã màu gần trùng đã gộp nên lệch rất nhẹ, và hai mục mới trong Cài đặt > Chung.

Xem kỹ:

- Chữ chìm vào nền ở bản tối, nhất là chữ mang màu nhãn. `--hink` chỉ đi với `--face`; trên nền nhạt hoặc giấy phải là `--tink`.
- Board: nét "Mực đen" phải hiện sáng khi nền tối. Ghi chú dán, ảnh và Zét giữ màu gốc.
- Mũi tên, khung chọn và khay kéo thả của Board, vì phần này mới viết xong ngay trước đợt đổi.
- Thẻ đếm ngày cả bốn kiểu, và widget nền trong suốt.
- Tiếng Anh dài hơn: nút, tab, ô lịch hẹp với "Mon", "Tue".
- Đổi Giao diện thì thấy ngay. Đổi Ngôn ngữ thì trang tải lại đúng một lần, không lặp.
- Câu tiếng Việt còn sót ở bản tiếng Anh. Tên task và ghi chú mẫu là tiếng Việt thì đúng, vì đó là dữ liệu.

Lỗi nhìn thấy được thì gửi kèm ảnh chụp, tên màn và cách mở lại đúng màn đó.

## Chặng 5: app thật, phải hỏi người dùng trước

`dist/BlitzBlitz.exe` là app người dùng đang dùng hằng ngày và thường đang mở. `node scripts/build.mjs exe` chép đè lên file này, nên sẽ hỏng nếu app còn mở.

1. Báo kết quả chặng 1 tới 4, rồi hỏi người dùng có muốn build bản chính thức không.
2. Nhờ người dùng thoát app ở khay. Không tự tắt.
3. Chép `dist/BlitzBlitz.exe` cũ sang tên khác để quay lại được, rồi mới build.
4. Chạy thử với dữ liệu riêng: đặt `BLITZ_DATA` là một thư mục trống. Bài thử: `node use-try.mjs <exe>` và `node keys-try.mjs <exe>`, trong đó `<exe>` là một bản chép. `desk-try.mjs` dời chuột thật nên chỉ chạy khi người dùng không ngồi máy.

Bản Android (`node scripts/build.mjs apk --skip-ui`) chỉ build khi người dùng bảo. Khi đó xem thêm màu chữ trên thanh trạng thái lúc đổi sáng tối.

## Đã biết, không phải lỗi

- Gõ nhanh chỉ hiểu ngày giờ viết bằng tiếng Việt.
- Đồ mẫu ở lần đầu mở app luôn là tiếng Việt.
- Bản vẽ widget mẫu (`Dw*`) còn mã màu cứng, code của chúng thì không.

## Widget trên điện thoại (Android)

Code của session "Widget hệ thống trên mobile" (`local_af19dbb5-cd68-45f2-8de5-855ecf728b44`), viết ngày 25/12/2026, **chưa biên dịch lần nào**. Mới kiểm: `rustfmt` đọc được cú pháp, mọi file XML hợp lệ, mọi biến màu có thật, `lang.mjs` không thiếu câu nào của phần này. Lỗi thì gom lại rồi gửi về session đó.

Cách chạy: mục "Widget ở màn hình chính" trong [android.md](android.md). Điều đã chọn: mục "Widget trên điện thoại" trong [context.md](context.md).

```text
Mới:  shell/src/widget/ (mod, faces, paint, board, bridge, tests)
      shell/gen/android/app/src/main/: java/app/blitzblitz/{Widgets,Painter,HabitPick}.kt,
      res/{font,layout,layout-night,xml,drawable,drawable-hdpi,values-en}
Sửa:  shell/src/{phone,lib,commands}.rs, shell/Cargo.toml, Cargo.lock (thêm jni, đã có sẵn bản 0.21)
      MainActivity.kt, AndroidManifest.xml, build.gradle.kts, strings.xml, themes.xml, page.xml
      core/src/en.tsv
```

**Kiểm bằng lệnh,** theo thứ tự:

1. `node scripts/lang.mjs`
2. `bash .tools/check.sh shell`: có test mới ở `widget/tests.rs` và `widget/paint.rs`. Bản PC chỉ dịch phần widget khi chạy test, nên qua bước này chưa chắc bản Android đã qua.
3. Lệnh `gallery` trong android.md rồi mở `.tools/tmp/widget.html`: 12 widget sáng và tối, so với `.tools/design/Wg*.dc.html`. Xong thì xóa file.
4. `node scripts/build.mjs apk`: chỗ duy nhất dịch `bridge.rs`, phần Android của `phone.rs` và Kotlin.

**Dễ lỗi biên dịch:** kiểu và vòng đời của `jni` 0.21 trong `bridge.rs`.

**Thử trên điện thoại.** Sao lưu hoặc dùng máy chưa ghép, vì bấm widget là ghi dữ liệu thật:

1. **Đặt widget.** Bảng chọn có đủ 12 cái, có tên, câu tả và ảnh. Đặt từng cái, kéo to nhỏ, xoay ngang máy: hình không méo, chữ không bị cắt, chỗ bấm đúng chỗ vẽ.
2. **App đang tắt hẳn** (vuốt khỏi danh sách gần đây). Tick ở Zét nhắc việc, Việc kế tiếp, Tuần này, Priority Matrix; cộng và trừ ở Một habit; bấm Bong bóng habit; lưu ở Đưa vào Profile. Mở app thấy đúng. Tick rồi bấm lại trong 6 giây là hoàn tác.
3. **App đang mở phía sau.** Làm lại vài cái ở mục 2: app thấy ngay. Đổi việc trong app rồi về màn hình chính: widget đổi theo.
4. **Bấm để mở app.** Thêm nhanh ra ô gõ có sẵn con trỏ. Bấm tên việc, board, chỗ trống đi đúng nơi. Thử cả lúc app đang tắt và đang mở. Sau đó mở lại từ danh sách gần đây thì không nhảy tới chỗ cũ.
5. **Một habit.** Đặt widget thì hỏi habit nào. Hai widget với hai habit khác nhau. Giữ tay vào widget để đổi habit. Bấm Back ở bảng chọn. Chưa có habit nào thì vẫn đặt được.
6. **Bấm sang món khác:** Bốc một việc, Khung ảnh, Đếm ngày. Khung ảnh với ảnh rất to.
7. **Giờ.** Việc kế tiếp đếm lùi đúng khi mở màn hình lên. Qua nửa đêm thì sang ngày mới. Đổi giờ và múi giờ của máy.
8. **Sáng, tối, tiếng Anh.** Theo máy, rồi ép Sáng và ép Tối trong Cài đặt. Đổi sang English thì chữ trong widget đổi theo; tên trong bảng chọn theo ngôn ngữ của máy.
9. **Chưa có dữ liệu.** App mới cài: mỗi widget có một câu, không trống trơn.
10. **Bấm liền nhiều cái thật nhanh,** và bấm đúng lúc app đang mở lên: không mất lần bấm nào, app không treo.
11. **Lời nhắc, hai lỗi cũ đã sửa trong code:**
    - Đặt giờ nhắc 5 phút nữa rồi tick xong việc đó: không được kêu. Trước đây vẫn kêu.
    - Đặt giờ nhắc, khởi động lại máy, không mở app: vẫn phải kêu, kể cả khi chưa đặt widget nào. Trước đây mất.
    - Mở app khi có lời nhắc sắp tới mà chưa cho quyền thông báo thì app hỏi quyền.

## AI qua API, nghe qua API, MCP, Zét vẽ lên Board

Code của session "AI qua API và MCP", viết ngày 25/12/2026, **chưa biên dịch lần nào**. Mới kiểm: `rustfmt` đọc được cú pháp, `lang.mjs` không thiếu câu nào. Lỗi thì gom lại rồi gửi về session đó, kèm nguyên văn thông báo.

Điều đã chọn và lý do: [ADR 0007](adr/0007-ai-va-nghe-qua-api.md), [ADR 0008](adr/0008-mcp-hai-chieu.md).

```text
Mới:  core/src/flow.rs, core/src/act/draw.rs
      ai/src/{net,api,mcp}.rs
      shell/src/vault.rs, shell/src/door/{mod,tools}.rs
      ui/settings/src/screen/{remote,links}.rs
Sửa:  core/src/{wire,act}.rs, core/src/en.tsv
      ai/src/{fetch,voice,chat,tool,draft}.rs, ai/tests/real.rs
      shell/src/{home,brain,brain_off,lib,commands}.rs, shell/Cargo.toml, Cargo.lock (thêm tiny_http)
      ui/kit/src/{app,bridge/api}.rs, ui/app/src/main.rs
      ui/board/src/screen/{mod,state,bench}.rs
      ui/tasks/src/{lib,state}.rs, ui/tasks/src/views/{chat,offer,voice}.rs
      ui/settings/src/{prelude,state,join}.rs, ui/settings/src/screen/{mod,brain,panels,desk,popups}.rs
```

**Kiểm bằng lệnh,** theo thứ tự, mỗi lúc một lệnh:

1. `node scripts/lang.mjs`
2. `bash .tools/check.sh core`, rồi `ai`, rồi `shell`. Test tự mở máy chủ giả trong máy, không gọi ra mạng và không tốn tiền. Test của `vault.rs` ghi rồi xóa một mục trong kho mật khẩu của Windows.
3. `bash .tools/ui-check.sh kit tasks board settings app`

**Dễ lỗi biên dịch:** `tiny_http` trong `shell/src/door/mod.rs`; Credential Manager trong `vault.rs`; `BoardScreen` nhận `corner` là con trỏ hàm; `PanelBody` và `Named` trong Cài đặt; bản Android dùng `brain_off.rs` nên thiếu lệnh nào thì chỉ lộ ra khi build apk.

**Chạy thử app** với `BLITZ_DATA` là một thư mục trống. Bản thử có cổng MCP riêng (47821) và khóa riêng trong kho mật khẩu, tên bắt đầu bằng "BlitzBlitz (thử)"; thử xong thì xóa các mục đó.

*Cài đặt, mục AI và giọng nói*

1. Có đủ ba nút ChatGPT, Claude, API. Bấm API khi chưa có khóa thì mở ô nhập khóa, không chuyển.
2. Ô khóa hiện dấu chấm. Địa chỉ `http://` của máy khác bị từ chối. Đang gõ dở mà bấm công tắc khác trong trang thì chữ còn nguyên.
3. Khóa sai: báo máy chủ không nhận, bảng vẫn mở. Mất mạng: báo đã cất nhưng chưa hỏi được.
4. Danh sách model: gõ để tìm, model miễn phí đứng trước, model tính tiền có nhãn đỏ và giá.
5. Đổi sang máy chủ khác rồi quay lại: khóa của mỗi nơi còn đúng, không gửi nhầm.
6. Mở file dữ liệu và bản sao lưu: không có khóa nào ở trong.
7. Cửa sổ hẹp: các bảng mở thành tấm trượt. Bản tối và tiếng Anh đọc được, không tràn chữ. Bản điện thoại giữ như cũ, không có API và MCP.

*Zét trên Board*

8. Zét đứng ở góc phải của màn Board, không che khay công cụ khi cửa sổ hẹp. Gõ trong khung chat thì phím tắt của Board (N, Delete, Ctrl Z) không chạy.
9. "Vẽ user flow đăng nhập, sai mật khẩu thì quay lại": vẽ ngay vào chỗ trống, màn hình chạy tới đó, chữ không tràn ô, mũi tên không xuyên qua ô. Hoàn tác một lần là mất hết hình vừa vẽ. Kéo một ô thì mũi tên theo.
10. Chưa mở board nào mà nhờ vẽ: có board mới. Nhờ thêm hay dời task: vẫn phải đợi bấm "Làm đi".

*MCP*

11. Bật "Cho hệ thống khác dùng app này", chép lệnh cho Claude Code, dán vào cửa sổ dòng lệnh, rồi nhờ Claude Code xem task, thêm một task và vẽ một sơ đồ. App hiện ngay, có câu báo và Hoàn tác. Làm lại với Codex.
12. Không có mã, hoặc sai mã: bị từ chối. Tắt công tắc: không nối được nữa. Đổi mã: mã cũ hết dùng. Xong thì gỡ mục `blitzblitz` khỏi Claude Code và Codex.
13. Thêm một hệ thống cho Zét, cả loại địa chỉ web và loại lệnh. Zét tự dùng công cụ chỉ đọc; công cụ có thay đổi thì đợi "Làm đi". Tắt hệ thống đó thì Zét không dùng nữa. Đóng app xong không còn chương trình nào chạy sót.

**Chỉ làm khi người dùng đồng ý và tự dán khóa** (có thể tốn vài trăm đồng):

14. Khóa OpenRouter thật, model miễn phí: chat với Zét và vẽ một sơ đồ.
15. Bật nghe qua API, nói cùng một câu bằng gói trên máy và bằng Qwen3-ASR, so chữ và so thời gian đợi. Xem số tiền trong Cài đặt có khớp trang của OpenRouter không. Bấm nói rồi im lặng: không tốn tiền. Rút mạng: chuyển sang gói trên máy.
16. `cargo test -p blitz-ai --test real -- --ignored --nocapture`: sáu test gọi Codex và Claude Code thật, tốn lượt của gói tháng.

## Thẻ nhắc phủ màn hình trên điện thoại

Có trong v0.2.0. Test bằng lệnh và ảnh mẫu đã qua, **chưa thử trên điện thoại thật**. Hành vi đã chốt: [context.md](context.md), phần nhắc giờ.

```text
Mới:  shell/src/widget/card.rs, Reminders.kt, RemindActivity.kt, res/drawable/ic_bell.xml
Sửa:  shell/src/{phone,lib,commands,home}.rs, shell/src/widget/{mod,bridge,tests}.rs, shell/Cargo.toml (bỏ time)
      Widgets.kt, AndroidManifest.xml, build.gradle.kts
      ui/settings/src/screen/general.rs, ui/kit/src/bridge/{api,web}.rs, core/src/en.tsv
```

**Kiểm bằng lệnh,** mỗi lúc một lệnh: `node scripts/lang.mjs`, `bash .tools/check.sh shell` (test mới trong `widget/card.rs`), `bash .tools/ui-check.sh kit settings app`, lệnh `gallery` trong android.md (thẻ nhắc nằm cuối mỗi khung sáng, tối; xong thì xóa file), rồi `node scripts/build.mjs apk`.

**Thử trên điện thoại thật.** Sao lưu hoặc dùng máy chưa ghép, vì bấm thẻ là ghi dữ liệu thật:

1. Lần đầu có lời nhắc: hỏi quyền thông báo, rồi hộp xin "Hiển thị trên ứng dụng khác" (một lần). Nút "Cấp quyền" ở Cài đặt, Nhắc giờ mở đúng trang.
2. Task và habit, mỗi thứ thử ở ba cảnh: màn hình tắt và khóa; đang dùng app khác; app đã vuốt khỏi danh sách gần đây. Thẻ phủ màn hình, có tiếng và rung, đúng giờ cả khi máy nằm yên lâu.
3. Xong, Đã xem (ghi chú, đếm ngày), dấu x, Báo lại đủ bốn lựa chọn, bấm chữ (máy đang khóa thì mở khóa rồi vào đúng việc). Mở app thấy kết quả đúng.
4. Habit bấm Báo lại, vuốt tắt app, mở lại: vẫn kêu đúng giờ đã lùi.
5. Hai lời nhắc cùng giờ: có "+1", trả lời xong thẻ đầu thì tới thẻ sau.
6. Khởi động lại máy, không mở app: vẫn kêu. Cài đè lên APK cũ, mở app: không nhắc đôi.
7. Tắt "Hiện thông báo trên màn hình khóa": chỉ còn thông báo thường. Chưa cấp quyền phủ: có thông báo, không lỗi.
8. Sáng, tối, tiếng Anh, xoay ngang máy: chữ không cắt, chỗ bấm khớp nút.

**Dễ lỗi:** tên hàm Android trong `Reminders.kt`, `RemindActivity.kt`; lời gọi thẳng vào `TauriNotificationManager` (gỡ giờ bản cũ); bản release có rút gọn code nên thử `RingPlugin` trên chính APK; Xiaomi và vài hãng phải bật thêm quyền cửa sổ bật lên.

## Khung chat Zét: nói, lịch sử, Tracing, sửa rơi giờ (25/12/2026)

Có trong v0.2.0. Test bằng lệnh đã qua; mở, đóng, gửi câu, Lịch sử và Tracing đã bấm trên bản demo. **Chưa thử với micro và AI thật.**

**Kiểm bằng lệnh,** mỗi lúc một lệnh: `bash .tools/check.sh core`, `ai`, `shell`, rồi `bash .tools/ui-check.sh tasks`, `settings`, `app`. `shell/src/brain_off.rs` chỉ được biên dịch khi build APK.

**Bấm thử trong app thật:**

1. **Nói.** Bấm micro, nói, bấm nút vuông: chữ vào ô gõ, chưa tự gửi. Đang đổi tiếng thành chữ mà bấm nữa thì thôi. Đóng khung hay mở bảng Lịch sử lúc đang nghe: micro tắt. Chưa có gói nghe: có câu nhắc và nút Mở Cài đặt.
2. **Lịch sử.** Nói vài câu, tắt app mở lại: cuộc còn đó. Mở lại, nói tiếp. Đề nghị chưa làm ghi "Chưa làm", không còn nút. "Cuộc trò chuyện mới". Xóa rồi Hoàn tác.
3. **Tracing.** Sau một câu có model, token vào ra, tiền, thời gian, lời nhắc và câu trả lời. Thử đủ Codex, Claude, API, và một lần hỏng (tắt mạng). Không chỗ nào hiện khóa.
4. **Chuyển động.** Zét nhảy trong lúc chờ. Đóng khung chat thì lặn xuống rồi mới mất: máy tính ở Tasks và Board, điện thoại là tấm trượt. Đóng rồi mở ngay không bị kẹt. Bật giảm chuyển động thì không chạy.
5. **Giờ hạn.** Nhờ Zét "thêm việc test 30 phút nữa" và "thêm việc nộp bài hạn 21:05 hôm nay": bản nháp và việc đều có giờ, tới giờ thì nhắc.
6. **Điện thoại:** không có nút nói và nút Tracing, có Lịch sử. Xem thêm bản tối và tiếng Anh.

**Dễ lỗi:**

- Tên các ô token và giá của Codex, Claude Code trong `used()` (`ai/src/tool.rs`) viết theo hiểu biết, chưa so với bản đang cài. Ô nào trống thì so lại với dòng JSON công cụ in ra.
- `AnimatedShow` bọc thêm một `div` quanh khung chat: coi góc Board và tấm trượt có lệch không.

## Trước khi kết thúc

1. Chạy `node scripts/clean.mjs`, và xóa file tạm tự tạo trong `.tools/tmp`, `.tools/pw`.
2. Báo người dùng bằng tiếng Việt, từ ngữ đơn giản: chặng nào qua, lỗi nào đã sửa xong, còn lỗi gì, màn nào chưa xem.
3. Khi cả đợt đã xong thì xóa file này.
