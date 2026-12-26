# Bàn giao cho session "Batch test và build tổng hợp"

File tạm. Session viết code ghi vào đây cách kiểm phần của mình; test xong phần nào thì xóa phần đó.

Hai đợt ngày 25/12/2026 đã test: v0.1.0 ([kết quả](../reports/test-gop-25-12-2026.md)) và v0.2.0 ([kết quả](../reports/test-gop-0.2.0.md)). v0.4.0 (26/12/2026) đã phát hành, gồm nhà của thú, chuyển động, nghe tự nhận tiếng và MYSELF.md không giới hạn độ dài; mọi bài trên GitHub đạt. Những mục còn lại ở đây là phần cần điện thoại thật, micro hoặc khóa thật, chưa thử được.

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

## Tấm nhắc ở đáy màn hình trên điện thoại (26/12/2026)

Đổi từ thẻ phủ kín màn hình của v0.2.0: tấm trượt lên từ đáy, cao khoảng một phần năm màn hình; rung và kêu nhẹ một lần bằng tiếng của bản máy tính. **Chưa biên dịch, chưa test.** Hành vi đã chốt: [context.md](context.md), phần nhắc giờ.

```text
Mới:  scripts/bells.mjs, res/raw/bell_{soft,wood,cheer}.wav
Sửa:  shell/src/widget/{card,mod,tests}.rs, shell/src/phone.rs
      Reminders.kt, RemindActivity.kt, AndroidManifest.xml, res/values/themes.xml
      ui/settings/src/screen/general.rs, ui/widgets/src/sound.rs (chú thích), core/src/en.tsv
```

**Kiểm bằng lệnh,** mỗi lúc một lệnh: `node scripts/lang.mjs`, `bash .tools/check.sh shell` (test trong `widget/card.rs`), `bash .tools/ui-check.sh settings`, lệnh `gallery` trong android.md (thẻ nhắc nằm cuối mỗi khung sáng, tối; xong thì xóa file), rồi `node scripts/build.mjs apk`.

**Thử trên điện thoại thật,** cài đè lên bản đang dùng. Sao lưu trước, vì bấm thẻ là ghi dữ liệu thật:

1. Task và habit, mỗi thứ ở ba cảnh: màn hình tắt và khóa; đang dùng app khác; app đã vuốt khỏi danh sách gần đây. Tấm nằm ở đáy, cao chừng một phần năm màn, phía trên vẫn thấy app đang dùng (đang khóa thì thấy hình nền), tấm trượt lên, máy rung và kêu nhẹ một lần.
2. Đổi "Tiếng nhắc" qua Chuông nhẹ, Gõ gỗ, Reo vui, Im lặng: lời nhắc kế kêu đúng tiếng, "Im lặng" chỉ rung. Cài đặt của Android chỉ còn một kênh "Nhắc giờ" (thêm kênh "không kêu" nếu đã có lời nhắc ban đêm).
3. Máy để rung: chỉ rung. Giờ im lặng ban đêm: hiện mà không kêu không rung.
4. Xong, Đã xem (ghi chú, đếm ngày), dấu x, Báo lại đủ bốn lựa chọn, bấm chữ (máy khóa thì mở khóa rồi vào đúng việc). Bấm ra ngoài tấm: đóng, thông báo vẫn còn.
5. Hai lời nhắc cùng giờ: có "+1", trả lời xong tấm đầu thì tới tấm sau.
6. Tên task dài, sáng, tối, tiếng Anh, xoay ngang máy, máy dùng thanh ba nút: chữ không cắt cụt vô lý, chỗ bấm khớp nút, thanh điều hướng không đè lên nút.
7. Chưa cấp quyền "Hiển thị trên ứng dụng khác": đang dùng máy thì chỉ có thông báo, không lỗi. Tắt "Hiện thông báo trên màn hình khóa": chỉ còn thông báo thường.
8. Khởi động lại máy, không mở app: vẫn nhắc, vẫn có tiếng.

**Dễ lỗi:** `RemindActivity.kt` viết lại gần hết (đo chỗ, chừa thanh điều hướng); nền trong suốt trên màn hình khóa mỗi hãng một khác; bản release rút gọn tài nguyên nên kiểm tiếng trên chính APK; lời nhắc đã đặt từ bản cũ mà kêu trước khi mở app bản mới.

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
- Khung chat không còn dùng `AnimatedShow`. Đường ra của nó giờ do `motion.js` lo, xem mục "Chuyển động: đường ra và cảnh chuyển" ở dưới.

## Shop, Thành tích, MYSELF.md (26/12/2026)

Code của session đã viết Main và Kết quả nổi bật, **chưa biên dịch lần nào**. Mới kiểm: `rustfmt` đọc được cú pháp, `lang.mjs` không thiếu câu nào. Lỗi thì gom lại rồi gửi về session đó, kèm nguyên văn thông báo. `rustfmt` 1.7 báo sai ở `+ use<>` trong `shop_stall.rs`, bỏ qua được.

Luật: mục 3.6, 3.10 và 5.9 của [game-nuoi-thu.md](game-nuoi-thu.md). Hành vi của Profile: [context.md](context.md).

```text
Mới:  core/src/{shop,wins,myself}.rs, core/src/act/winning.rs, core/src/act/tests/{myself,winning}.rs
      ai/src/myself.rs
      ui/parts/src/{shop_art,coin_tag}.rs (dời từ ui/widgets)
      ui/widgets/src/desk/more/{week,dice}.rs
      ui/profile/src/screen/{shop,wins,myself}.rs
      ui/profile/src/parts/{shop_*,sale_tag,win_*,wins_view,myself_panel}.rs
Sửa:  core/src/{act,blocks,data,focus,glance,habits,isle,lib,model,rules,wire}.rs, act/play.rs, en.tsv
      shell/src/{brain,brain_off,lib}.rs, shell/src/widget/faces.rs
      ui/settings/src/parts/widget_card.rs, ui/settings/src/screen/{desk,widgets}.rs
      ui/profile/src/{state,dom}.rs, ui/profile/Cargo.toml (web-sys: Clipboard, HtmlAnchorElement, Navigator, Url)
```

**Kiểm bằng lệnh,** mỗi lúc một lệnh: `node scripts/lang.mjs`; `bash .tools/check.sh core`, `ai`, `shell`; `bash .tools/ui-check.sh kit parts profile widgets settings tasks app`.

**Bấm thử:**

*Shop*

1. Chưa mở đảo: không thẻ nào báo thiếu xu, bục có nút "Mở đảo, có ngay 40 xu". Mở xong thì mua được "Việc đang làm" (40 xu).
2. Mua: màn mừng, xu trừ đúng, nút "Mở Cài đặt" tới đúng trang Widget. Trả lại: nhận đủ số xu đã trả, widget đang bật thì tắt.
3. Sạp: ba món cho đảo bớt 25%. "Giữ lại" rồi đổi ngày của máy thì món đó còn. Giá trong cửa hàng của đảo bằng giá ở Shop.
4. Trang con Widget có sáu kệ, đủ 30 món, cuộn mượt. Điện thoại: hai cột, tên không bị cắt mất nghĩa.

*Khóa widget, quan trọng nhất*

5. **Bản lưu cũ:** chép dữ liệu của bản 0.2.1 có vài widget đang bật (Âm nền, Lịch tháng) sang một `BLITZ_DATA` riêng rồi mở. Widget đang bật vẫn hiện, tắt đi bật lại được, Shop ghi "Đã có", không mất xu.
6. Cài đặt, Widget: chín cái cơ bản có công tắc. Cái chưa mua có nút "Xem trong Shop", bấm thì Shop đứng sẵn ở món đó. Mua xong quay lại thì có công tắc.
7. Phím "Thêm task" và "Nhắc to" vẫn chạy khi chưa mua gì.

*Thành tích*

8. Bản lưu cũ có nhiều việc đã xong: thành tích hiện đủ, ngày là ngày đạt. Tick một việc làm đạt thành tích mới: có câu báo. Hoàn tác thì mất cả hai. Bỏ tick sau đó thì thành tích vẫn còn.
9. Kệ trên Main: ghim, lấy xuống, đổi chỗ khi đã đủ ba cái. Trang "Xem tất cả" có Đã có, Chưa có, Bí mật.
10. Chào Zét 5 lần liền, đổi ảnh bìa 5 lần liền.

*MYSELF.md*

11. Dán chữ, thả file `.md` vào ô, chọn file. File không phải chữ thì báo. Thả file lúc nào cũng không làm cửa sổ mở file đó. File gốc không đổi.
12. "Để Zét xếp" với AI thật (tốn một lượt của gói, hỏi người dùng trước), "Dừng" giữa chừng, "Lấy lại chữ cũ", mất mạng. "Dùng AI khác": chép câu lệnh.
13. "Đưa N khối vào trang": khối trùng đề mục thì thay, khối khác giữ nguyên, một lần Hoàn tác là về như cũ.
14. Xuất ra: "Chép", và "Lưu thành file .md". Nút lưu dùng `<a download>`, **chưa chắc WebView2 cho phép**, thử trên app thật.

*Chung:* bản tối, tiếng Anh, tablet, điện thoại (không có AI, câu lệnh mở sẵn). Hai widget mới Tuần này và Bốc một việc: ghim, thu nhỏ, nép mép.

## Widget thêm trong thanh (26/12/2026)

25 widget ở `ui/widgets/src/desk/more/` giờ nằm được trong thanh. Chưa build, chưa chạy test. Sửa: `core/src/wire.rs`, `ui/settings/src/screen/widgets.rs`, `ui/widgets/src/desk/{bar,hold,news,pins,pomo,state}.rs`, và 25 file trong `more/`.

**Kiểm bằng lệnh,** mỗi lúc một lệnh: `node scripts/lang.mjs`; `bash .tools/check.sh core`; `bash .tools/ui-check.sh widgets settings`.

**Bấm thử:**

1. Cài đặt, Widget: 25 cái có hai nút "Thanh widget" và "Desktop". Năm của tôi và Đời theo tuần chỉ có "Desktop". Vạch thời gian, Nhắc to, Thêm nhanh, Zét rủ nghỉ, Đảo nhỏ ở mép dưới không có nút chỗ nào. Bật lần đầu thì hiện ngoài desktop.
2. Bật "Thanh widget" cho cả 25 rồi mở thanh: không cái nào tràn ngang hay bị cắt chữ, cả bản tối và tiếng Anh. Nhìn kỹ Việc đang làm, Vạch của ngày, Đếm ngày, Nút nhạc, Chồng việc.
3. Trong thanh: bấm ghim thì hiện thêm ở desktop và nút ghim sáng lên; bấm lại thì bỏ ghim. Kéo từ thanh ra desktop, kéo từ desktop thả lại vào thanh. Kéo Năm của tôi vào thanh thì nó về chỗ cũ.
4. Nút x ngoài desktop: cái có trong thanh thì chỉ bỏ ghim, cái chỉ ở desktop thì tắt hẳn. Hoàn tác cả hai.
5. Âm nền: bật tiếng trong thanh, đóng thanh thì vẫn kêu. Ghim thêm ra desktop thì hai bản sáng cùng ô và chỉ có một tiếng. Tắt widget, hết lượt Pomodoro, và tắt app mở lại thì im. Có hai màn hình thì thử ở cả hai.
6. Kệ thả file: thả file vào bản trong thanh, rồi vào bản ngoài desktop, mỗi lần chỉ thêm một file.
7. Việc đang làm trong thanh: "Đổi sang việc khác" mở bảng ngay bên dưới, thanh tự cuộn cho thấy hết. Tick xong ở một bản thì bản kia cũng đổi.
8. Ô gõ của Chồng việc, Nhật ký, Lịch tháng, Hũ quà nằm cuối thanh: bấm vào thì thanh cuộn tới, đang gõ thì thanh không tự đóng.

## Ngày mới lúc 0:00, bánh xe giờ, "Chưa có section" (26/12/2026)

Chưa build, chưa chạy test. Sửa: `core/src/{time,model,habits,list}.rs`, `core/src/en.tsv`, `ui/parts/src/{time_wheel,section_card}.rs`, `ui/settings/src/screen/general.rs`, `ui/tasks/src/{state.rs,parts/section_column.rs}`, `ui/tasks/src/screen/{ops,dropped,bits,talk,bar,menus,board}.rs`. Test mới nằm trong `time.rs` và `time_wheel.rs`.

**Kiểm bằng lệnh,** mỗi lúc một lệnh: `node scripts/lang.mjs`; `bash .tools/check.sh core`; `bash .tools/ui-check.sh parts`, rồi `tasks`, `habit`, `settings`.

**Bấm thử:**

1. Ngày mới, dùng `BLITZ_DATA` riêng: Cài đặt, Chung ghi 0 giờ. Mở app lúc 23:59 rồi đợi qua 0:00, không tắt app: Hôm nay, lịch, Habit, thanh widget và widget desktop đều sang ngày mới. Mở app lúc 1 giờ sáng cũng ra ngày mới.
2. Đổi giờ bắt đầu ngày sang 4 giờ rồi mở lúc 1 giờ sáng: vẫn là hôm trước. Đổi lại 0 giờ thì sang ngày mới ngay.
3. Buổi tối đặt việc hôm nay lúc 0:10: việc sang ngày mai và có nhắc. Ban ngày đặt lúc 3:00: giữ nguyên hôm nay.
4. Bánh xe: lăn chuột, kéo chuột, phím mũi tên, và vuốt trên điện thoại đều đi qua 23, 0 và 59, 00 theo cả hai chiều, không khựng, không nhảy hình. Lăn nhanh vài chục nấc và vuốt mạnh. Giữ ngón tay đứng yên giữa lúc vuốt rồi vuốt tiếp.
5. Lăn liền tay từ 22 qua 23 tới 1 khi việc có giờ kết thúc: độ dài giữ nguyên. Bánh xe Kết thúc: có 24, giờ không chọn được thì mờ, chọn trúng thì về giờ sớm nhất được phép.
6. Bấm đúp vào giờ, rồi vào phút: hiện ô gõ, số cũ được bôi sẵn. Enter hoặc bấm ra ngoài là lưu, Esc là bỏ và bảng không đóng. Gõ 99 thì thành 23 hoặc 59, để trống thì giữ số cũ. Chạm hai lần trên điện thoại cũng vậy, bàn phím số hiện lên.
7. Lăn rồi bấm ra ngoài đóng bảng ngay: giờ vừa lăn vẫn được lưu. Bấm một lần vào hàng trên, hàng dưới vẫn chọn đúng số đó, thử cả khi giao diện phóng to.
8. Thử cả bốn nơi có bánh xe: thanh Add task, bảng chi tiết, Đếm ngày, giờ nhắc của Habit.
9. Task mới từ thanh Add, giọng nói và chat Zét: chip ghi "Inbox", việc nằm ở "Chưa có section". Thư mục khác cũng vậy. Chọn Section trong chip thì vào đúng Section đó. Ghi chú và ảnh mới cũng vào "Chưa có section".
10. Nút + ở đầu "Chưa có section", cả Kanban và List, máy tính và điện thoại: mở ô gõ ngay trong nhóm, Enter thì việc nằm ở đó. Nhóm này không có nút ⋯. Các nhóm khác không phải Section (Hôm nay, Priority, tag) không có nút +.
11. Kéo ô "Task mới" thả vào chỗ trống của bảng, và thả vào một thư mục trong All: việc vào "Chưa có section" của thư mục đó.

## Nghe giọng nói: tự nhận tiếng (26/12/2026)

Chưa build, chưa chạy test. Trước đây app báo cho model tiếng của giao diện, nên giao diện English mà nói tiếng Việt thì chữ ra tiếng Anh. Giờ không báo tiếng nào nữa. Sửa: `ai/src/api.rs` (bỏ `language`), `ai/src/voice.rs` (`-l auto`).

**Kiểm bằng lệnh:** `bash .tools/check.sh ai`. Hai test đã đổi: `a_recording_is_sent_as_a_file`, `speech_becomes_clean_text`.

**Thử với micro thật,** để giao diện **English**, rồi làm lại với Tiếng Việt. Kết quả hai lần phải như nhau. Nói ba câu:

1. "Mai ba giờ chiều gọi cho Linh": ra tiếng Việt có dấu, không bị dịch.
2. "Call Linh tomorrow at three": ra tiếng Anh.
3. "Mai nhớ review cái pull request rồi deploy lên staging nhé": tiếng nào giữ tiếng đó.

Thử ở cả thanh Add task và ô chat Zét, với gói nghe trên máy. Nghe qua API thì cần khóa thật và tốn chút tiền, hỏi người dùng trước; thử Qwen3-ASR, Whisper turbo và MAI-Transcribe 2.5, ghi lại chữ từng model ra và thời gian đợi.

**Đã biết:** gói trên máy là Whisper small, chỉ đoán một tiếng cho mỗi đoạn, nên câu 3 có thể vẫn sai. Đó là giới hạn của model. Câu 1 hoặc 2 ra sai tiếng thì báo lại kèm tên model.

## MYSELF.md: bỏ giới hạn độ dài (26/12/2026)

Chưa build, chưa chạy test. Sửa: `ai/src/myself.rs` (chia đoạn 40.000 chữ, không hạn giờ), `ai/src/{tool,api}.rs` (`Brain::ask_within`; `ask` vẫn đợi 120 giây), `core/src/myself.rs` (`join`), `ui/profile/src/screen/myself.rs` (bỏ trần 1 MB), `core/src/en.tsv`.

**Kiểm bằng lệnh,** mỗi lúc một lệnh: `node scripts/lang.mjs`; `bash .tools/check.sh core`, `ai`; `bash .tools/ui-check.sh profile`.

**Bấm thử** (dùng AI thật, mỗi đoạn một lượt, hỏi người dùng trước):

1. File khoảng 100.000 chữ: "Để Zét xếp" chạy hết, không báo "dài quá", mục trùng tên gộp làm một, đầu và cuối file đều còn.
2. "Dừng" giữa chừng và mất mạng ở đoạn sau: chữ cũ còn nguyên.
3. Chọn và thả file hơn 1 MB: chữ vào ô, app không treo.
4. Một lượt xếp lâu hơn 2 phút không bị ngắt, trên từng đường đang dùng (Codex, Claude Code, API); "Dừng" vẫn ngắt ngay. Chat và soạn task vẫn dừng sau 2 phút.

## Chuyển động: đường ra và cảnh chuyển (26/12/2026)

Chưa build, chưa chạy test, chưa mở app lần nào. Người dùng góp ý: mở thì có hiệu ứng, còn đóng và đổi màn thì mất cái rụp. Cách làm nằm ở mục Chuyển động của [ui/README.md](../ui/README.md).

```text
Mới:  ui/app/assets/motion.js, ui/kit/src/motion.rs
Sửa:  ui/app/assets/{index.html,app.css,bz.css}, ui/app/src/main.rs
      ui/kit/src/{lib,prelude}.rs, ui/kit/src/parts/{dock,sheet}.rs
      ui/parts/src/photo_viewer.rs
      ui/tasks/src/screen/{ops,top}.rs, views/{calendar,chat}.rs, parts/{priority_map,year_heat,zet_chat}.rs
      ui/board/src/screen/{bars,bench,boards,dock,history}.rs
      ui/profile/src/screen/{ops,wins,project,add,arrange,file}.rs
      ui/settings/src/state.rs, screen/{desk,mod,phone}.rs
      ui/habit/src/parts/section_pill.rs
      scripts/live-panel.js
```

**Kiểm bằng lệnh,** mỗi lúc một lệnh, theo thứ tự: `node --check ui/app/assets/motion.js`; `bash .tools/ui-check.sh kit`, `parts`, `tasks`, `board`, `habit`, `profile`, `settings`, `app`; rồi các bài `use-try`, `go-try`, `canvas-try`, `chat-try`, `tablet-try`.

Đổi chỗ giờ chạy ở khung hình sau chứ không chạy ngay, nên bài thử nào đọc màn ngay sau cú bấm thì phải đợi. Vừa đóng xong, trang còn bản sao `.bz-leave` dưới 0,2 giây, nên bộ tìm theo chữ có thể thấy hai thẻ. Muốn tách lỗi chức năng khỏi hiệu ứng thì chạy thêm một lượt với `reducedMotion: 'reduce'`.

**Bấm thử** trên bản nháp (bảng chỉnh có nút chạy chậm), cả máy tính và điện thoại:

1. **Đóng hộp nổi.** Menu, bảng chọn ngày, chat Zét, bảng Lịch sử và Tracing trong chat, bảng chi tiết task, bảng ảnh của Board, hộp thoại Profile, câu báo, tấm trượt, danh sách bên trái của điện thoại: đều đi ra chứ không mất ngay. Không chớp, không nhảy chỗ, chỗ đang cuộn không về đầu.
2. **Đóng rồi mở lại ngay, và đóng rồi bấm ngay thứ nằm dưới.** Không kẹt, bản sao không chặn cú bấm, con trỏ vào đúng ô.
3. **Kéo tấm trượt.** Kéo quá 70px rồi thả: đi tiếp xuống từ ngón tay. Kéo ít hơn: trôi về chỗ cũ.
4. **Đổi màn.** Rail trên máy tính trôi lên xuống, TabBar trôi trái phải, thanh đứng yên. Bấm nhanh ba bốn tab liền: dừng đúng màn bấm cuối.
5. **Đổi chỗ trong màn.** Tasks: thư mục, kiểu xem, lịch trước, sau, Hôm nay, bấm một ngày, bấm một tháng. Profile: vào Project, mở Kết quả, mở Thành tích, nút quay lại (chỗ cuộn cũ còn đúng). Board: vào thư mục, mở board, thu danh sách bằng nút. Cài đặt: từng trang, và nút về trên điện thoại.
6. **Việc làm liền sau khi đổi chỗ.** Board mới: con trỏ nằm ở ô tên. Xóa board đang mở. Hoàn tác một bước ở board khác. "Thêm kết quả" từ Main: ô gõ mở sẵn, không bị xóa. "Xong project" từ menu của project khác. Bấm thẻ nhắc hay widget mở đúng việc đang ở thư mục khác. Mở file từ danh sách bên trái.
7. **Dòng việc.** Tick xong, thêm, xóa, Hoàn tác, gập nhóm: dòng khép lại và mở ra êm. Kéo thả việc và Section: không khựng, rơi đúng chỗ.
8. **Xem ảnh trong mô tả.** Đóng bằng nút, Esc, bấm ra ngoài, nút Back: mờ dần, không chớp. Con trỏ về chỗ cũ. Bấm Esc một lần chỉ đóng ảnh, không đóng luôn bảng bên dưới.
9. **Giảm chuyển động.** Bật trong Cài đặt, rồi bật trong Windows: mọi thứ đóng và đổi ngay, vẫn dùng được hết.
10. **Lớp desktop.** Widget, menu của widget và thẻ nhắc: đóng êm, và chỗ vừa đóng cho chuột đi xuyên qua ngay.
11. Bản tối, và một máy yếu hoặc điện thoại thật: đổi màn có giật không.

**Dễ lỗi:**

- Kiểu của tham số trong mấy hàm vừa tách ra (`home`, `span` ở `calendar.rs`, `turn` ở `settings/src/screen/desk.rs`): chưa qua trình biên dịch.
- Màn có hai thẻ cùng `data-dock` hoặc cùng `nav[data-nav]` thì trình duyệt bỏ hiệu ứng của lần đổi đó. Việc đổi vẫn chạy.
- WebView cũ trên Android không có View Transitions (cần Chromium 111): đổi màn sẽ không có hiệu ứng, nhưng vẫn đổi.
- Cửa sổ bị che kín: đổi chỗ có thể trễ tối đa 0,3 giây.
- Mở hay đóng bảng ảnh của Board thì danh sách bên trái vẫn ẩn hiện ngay, chưa có hiệu ứng.
- Bấm trong lúc cảnh đang chạy: lần thử đầu mất cú bấm, đã sửa trong `motion.js` nhưng chưa thử lại. Thử bấm nhanh Rail và TabBar cách 15, 60, 130 ms; bấm một nút bật tắt để chắc nó chỉ chạy một lần; bấm vào ô chữ rồi gõ; nhấn giữ và kéo một việc; cuộn bằng ngón tay.

`same.mjs` chưa chạy cho `PriorityMap`, `YearHeat`, `SectionPill`, `PhotoViewer`, `Dock` và các màn Profile, Board.

## Đảo nhỏ: nhà của thú, bản 0.2 và 0.3 gộp lại (26/12/2026)

Widget Đảo nhỏ giờ mở ra là vào nhà của một con thú: bốn phòng, tự tay cho ăn, tắm, chơi, tắt đèn, vuốt. Kèm năm trò ngắn, cuốn sổ, trang con thú, tủ đồ đeo, sáu loài mới. Luật ở mục 2 của [game-nuoi-thu.md](game-nuoi-thu.md).

**Đã kiểm lúc viết code:** clippy và test của `core`, `store`, `sync`, `ai`, `shell`, `widgets`, `settings`, clippy của `app`; dịch đủ; thao tác và hình trên bản demo, cỡ ghim và cỡ trong thanh, bản tối, tiếng Anh. **Chưa chạy trong app thật, chưa thử với dữ liệu thật.**

**Kiểm bằng máy:** `node scripts/build.mjs ui --demo`, rồi `node .tools/pw/nha-try.mjs` (khoảng 40 giây). Thêm chữ `loai` thì chụp tám loài ở mọi dạng. Ảnh ra `.tools/tmp/nha-*.png`, xem xong thì xóa.

**Thử trong app thật**, với `BLITZ_DATA` là bản chép của dữ liệu thật:

1. **Dữ liệu bản 0.1 còn nguyên.** Thú, xu, năng lượng, đồ trên đảo, chuyến đang đi không đổi. Con đã lớn vẫn lớn, dạng Gốc. Con nở gần nhất đang ở trong nhà.
2. **Bếp.** Kéo món vào miệng, bấm món, dùng phím. Món ngon trừ đúng 1 năng lượng, một con mỗi ngày nhiều nhất 2. Món nó chê thì không mất năng lượng.
3. **Phòng chơi.** Quăng bóng: có lúc dừng, và vòng Vui đầy lên. Chơi thử cả năm trò, kỷ lục hiện trong sổ.
4. **Tắm.** Chà ra bọt, xả sạch bọt thì vòng Sạch đầy.
5. **Ngủ.** Sau 21 giờ tắt đèn là nó ngủ. Ban ngày còn tỉnh thì nó tự bật lại.
6. **Chạm.** Vuốt lâu, gãi, chọc bốn cái liền, nhấc lên. Kéo cả widget bằng thanh tiêu đề vẫn được, và kéo đồ ăn không làm widget chạy theo.
7. **Ra đảo.** Căn nhà nhỏ, thú đi lại, "Mời vào nhà", thám hiểm, mở túi.
8. **Pomodoro.** Đang trong lượt làm thì nó đeo kính ngồi làm cùng, các vòng đứng yên. Tick xong một Task thì nó nhảy mừng.
9. **Thu nhỏ, ghim, nép mép.** Thẻ thu nhỏ có mặt nó thò lên trên, không bị cắt.
10. **Tiếng.** Tắt "Có tiếng" của widget này trong Cài đặt thì im hẳn.
11. **Độ nhẹ.** Để widget mở 10 phút không đụng tới, xem CPU và GPU trong Task Manager. Đo trên bản demo, luồng chính bận 0,2% ở trong nhà, 4,8% ngoài đảo, 0,1% khi thu nhỏ (`node .tools/pw/nha-try.mjs nhe`); phần GPU chưa đo.
12. **Hai máy.** Chăm trên máy này, máy kia đồng bộ xong thì bốn vòng và cuốn sổ giống nhau. Điện thoại chưa có widget này; bản Android cũ gặp loại bản ghi mới (`care`) phải bỏ qua, không lỗi.

**Dễ lỗi:** con trỏ và kéo thả trên lớp desktop của Windows khi màn hình phóng 125% hoặc 150%; widget cao hơn trước (525 khi ghim) nên có thể tràn ở màn hình thấp.

## Trước khi kết thúc

1. Chạy `node scripts/clean.mjs`, và xóa file tạm tự tạo trong `.tools/tmp`, `.tools/pw`.
2. Báo người dùng bằng tiếng Việt, từ ngữ đơn giản: chặng nào qua, lỗi nào đã sửa xong, còn lỗi gì, màn nào chưa xem.
3. Khi cả đợt đã xong thì xóa file này.
