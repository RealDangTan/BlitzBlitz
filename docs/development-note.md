# Development note: Task, Habit và tiến bộ

Viết ngày 24/12/2026 bởi thread Gamification. Người dùng đã đồng ý làm theo các hướng đề xuất trong hai báo cáo [Gamification và ghi nhớ thành quả](../reports/Gamification%20và%20ghi%20nhớ%20thành%20quả.md) và [Task cá nhân và Atomic Habits](../reports/Task%20cá%20nhân%20và%20Atomic%20Habits.md). Cùng ngày, họ đồng ý thêm hũ quà và cách nhắc Habit mới từ báo cáo [Vì sao nguội với app và quà thật](../reports/Vì%20sao%20nguội%20với%20app%20và%20quà%20thật.md). Lý do và bằng chứng nằm ở đó; file này chỉ ghi **phải làm gì**. Mã như T1, H2, A3 giống trong báo cáo.

**Cách đọc**

- Luật viết thẳng là hướng đã chốt.
- **Số in đậm** là mặc định do người viết note chọn để có chỗ bắt đầu, người dùng chưa duyệt từng số. Gom hết vào một chỗ trong `core` để đổi được.
- Món nào đã làm, món nào chưa: xem mục 2. Các mục khác không ghi tình trạng.
- Điều chưa quyết nằm ở mục 10. Đừng tự quyết thay.
- Từ viết hoa có nghĩa như trong [GLOSSARY.md](../GLOSSARY.md).

## 1. Nguyên tắc

1. **Lưu sự việc, tính con số sau.** Không lưu tổng, số lần hay điểm. XP, Level, số lần dời, Streak đều tính lại từ sự việc, vì hai Device cùng cộng vào một con số thì sẽ sai ([ADR 0002](adr/0002-sqlite-moi-may-gop-theo-tung-o.md)).
2. **Chỉ bắt buộc cái tên.** Mọi ô khác của Task và Habit đều bỏ trống được.
3. **Không có dấu vết của việc bỏ lỡ.** Không màu đỏ, không đếm số ngày trễ, không hiện số 0 sau khi đứt quãng.
4. **App hỏi ít.** Xem ngân sách câu hỏi ở mục 7.
5. **Tuần tệ thì app vẫn chạy như Inbox cộng Today.** Mọi lớp lên kế hoạch đều bỏ qua được mà không mất gì.

## 2. Tình trạng

`[x]` là đã có trong code, `[ ]` là chưa. Món làm dở thì phần còn thiếu đứng thành dòng riêng. Làm xong món nào thì đánh dấu ngay ở đây.

Lần soát gần nhất: 24/12/2026, bằng cách đọc code, không chạy lại app. Những gì đã chạy thử nằm trong [báo cáo nghiệm thu](../reports/nghiem-thu-24-12-2026.md).

**Task**

- [x] Dữ liệu ở mục 3, trừ những dòng ghi "chưa có"
- [x] T1 Pick, kể cả chọn trước cho ngày mai
- [x] T2 Planned date và Deadline
- [x] T3 Cold task
- [x] T4 Someday và Dropped
- [x] Today: năm nhóm, dòng thu gọn việc từ hôm trước, tổng Effort trong ngày
- [x] Effort mặc định và nút đổi Effort khi vừa xong
- [ ] T5 Zét gợi ý bước đầu
- [ ] T6 "Lần sau bắt đầu từ...": có ô nhập và chỗ hiện ở widget "Dừng ở đâu rồi?" trên PC; trong app thì chưa
- [ ] T7 Pomodoro mềm: đã đổi được độ dài, bỏ qua giờ nghỉ được, có đếm xuôi ở widget trên PC; hết giờ vẫn tự sang nghỉ

**Habit**

- [x] H1 Cue, với lựa chọn "sau khi làm gì" đứng trước lựa chọn giờ
- [x] H2 Tối thiểu và đầy đủ
- [x] H3 Không bao giờ trễ, ghi bù được
- [x] H4 Weekly goal, Streak và Rest day
- [x] H8 Daily goal: nhiều lần một ngày, nhiều giờ nhắc
- [x] Bong bóng theo 7, 30, 365 ngày qua
- [x] H6 Settled habit: hỏi, thôi nhắc, đưa về lại được
- [ ] H6: mục "Đã thành nếp" ở Profile. Hiện Settled habit vẫn nằm ở màn Habit
- [ ] **N1 Nhắc biết im** (nên làm trước). Đã chạy trong app, còn thiếu dòng "Đang thôi nhắc" và nút bật lại (mục 9)
- [ ] **N2 Hỏi lại giờ nhắc trong Weekly review** (nên làm trước). Đã có luật và chỗ lưu, còn thiếu câu hỏi trên màn hình (mục 9)
- [x] **N3 Làm đều thì nhắc thưa đi**
- [ ] H5 Swap habit
- [ ] H7 Việc chuẩn bị
- [ ] K2 Gợi ý Habit hay Repeating task

**XP và phần thưởng**

- [x] B1 XP theo thời gian, và Level chung ở Main
- [x] B3 Mừng quay lại
- [x] B4 Tắt XP cho từng Habit
- [ ] **G1 Gift jar (hũ quà)**, làm sau N1 tới N3. Đã viết code: luật, widget trên PC, Zét báo khi đầy, câu hỏi hôm sau, quà đã nhận ở Profile. Đã build 25/12/2026, chưa dùng thật

**Ghi nhớ thành quả**

- [x] A1 Việc đã xong
- [x] A2 Thẻ hỏi Result
- [x] A3 Khép Project
- [x] A4 Hỏi lại sau
- [x] A5 Gom việc nhỏ, nằm trong Weekly review
- [x] A6 Việc cũ trở lại, ở Main
- [ ] A6: hiện thêm trong Weekly review, vì Main ít khi được mở
- [x] K1 Weekly review
- [x] K3 Ngân sách câu hỏi
- [ ] A7 Dựng lại quá khứ, A8 Ngày review tự chọn, A9 Bản tóm tắt để gửi
- [ ] C1 Sổ dự đoán, C2 Đoán và thật, C4 Tôi tự thấy mình, C5 Điều app nhận thấy

**Thành tích và game nuôi thú**, làm sau hũ quà. Luật và nội dung nằm ở [game-nuoi-thu.md](game-nuoi-thu.md). Người dùng đã chốt cách chơi và nội dung bản 0.1; phần còn lại của các bảng chưa duyệt. Bản 0.1 làm sau thành tích.

- [x] Thành tích: viết code ngày 26/12/2026, chờ build và test
- [ ] Game nuôi thú, gồm năng lượng, xu và cửa hàng

## 3. Dữ liệu phải lưu

Dành cho thread Khung và backend. Thiếu những thứ này thì sau không dựng lại được. Tên ô và cách lưu do Backend chọn.

**Task**

| Cần nhớ | Ghi chú |
|---|---|
| Planned date | Một ngày hoặc một khoảng. Là ô "ngày" hiện có |
| Deadline | Một ngày, tùy chọn, tách khỏi Planned date |
| Effort do người chọn hay do mặc định | Gạt priority matrix sang cột khác, sửa tay, hoặc nói ra rồi bấm thêm là "người chọn". Không chọn mà task có giờ kết thúc thì Effort đọc ra từ độ dài, và được coi là đã biết |
| Từng lần dời | Mỗi lần là một sự việc: từ ngày nào sang ngày nào, lúc nào. Số lần dời là đếm ra |
| Từng lần Pick | Task nào, cho ngày nào |
| Lần cuối đụng tới | Sửa nội dung, tick Sub-task, chạy Pomodoro, Pick. Chỉ mở ra xem hoặc nhận đồng bộ thì không tính |
| Trạng thái | Đang mở, xong, Someday, Dropped. "Đã xóa" là chuyện khác (Thùng rác) |
| Lần cuối app hỏi về việc này | Để không hỏi lại sớm |
| Dòng "Lần sau bắt đầu từ..." | Tùy chọn, cho T6 |

**Completion**, thêm vào những gì ADR 0002 đã liệt kê:

- Task folder và Project khi đó, cả tên, để còn đọc được sau khi chúng bị xóa.
- Effort khi đó là người chọn hay mặc định.
- Với Habit: mỗi lần nhấn là một Completion riêng, kèm mức tối thiểu hay đầy đủ.
- Giờ đủ để biết nó thuộc ngày nào theo giờ bắt đầu ngày mới, kể cả khi người dùng đổi múi giờ.
- Ghi bù: thời điểm làm có thể khác thời điểm ghi, nên cần cả hai.

**Habit:** Cue, có thể gồm nhiều giờ; mức tối thiểu; mức đầy đủ; Weekly goal; Daily goal; từng Rest day; có tính XP không; ngày thành Settled; loại thường hay Swap (chưa có, cho H5); có hỏi Nhật ký không.

**Habit log:** Habit nào, ngày nào, sức hôm đó, đoạn chữ.

**Lời nhắc Habit** (cho N1 tới N3):

- Mỗi Habit mỗi ngày một bản ghi `Nudge`: thẻ đã hiện, lúc nào. Nhiều Device cùng hiện thì vẫn là một. Bản ghi này chỉ để đếm thẻ bị lờ và để mỗi ngày nhắc ở một giờ; nó không có nghĩa là người dùng đã thấy, nên Device khác vẫn hiện thẻ của cùng giờ đó cho tới khi có người trả lời.
- Trên Habit có `cue_at`, lúc gần nhất đổi Cue hoặc bấm bật lại, và `cue_asked`, lúc Weekly review hỏi câu N2.
- Tắt "Hiện thẻ nhắc ra ngoài desktop" (PC) hay "Hiện thông báo trên màn hình khóa" (điện thoại) thì không ghi, vì người dùng có thể chưa hề thấy lời nhắc.
- Điện thoại giao lời nhắc cho Android trước 14 ngày. Lần giao sau ghi lại những thẻ đã tới giờ, nếu app có quyền gửi thông báo. Các thẻ sắp tới được giao như thể đều bị lờ, nên không mở app thì điện thoại cũng tự im sau 3 thẻ.
- Không lưu người dùng bấm gì trên thẻ. Luật chỉ cần biết hết ngày Habit có được ghi hay không, và điều đó đã có trong Completion.

**Gift jar** (`Jar`, cho G1): tên món quà, giá tính bằng giờ, lúc đặt, lúc nhận, lúc bỏ. Không lưu "đã đầy bao nhiêu"; con số đó tính lại từ XP.

**Result:** gắn với Completion hoặc với Project; lần hỏi lại đã xảy ra chưa; ba dòng phía sau (đã làm gì, chỗ khó, làm cùng ai); có hiện trên Main không, hay người dùng chưa chọn.

## 4. Luật của Task

### T2. Planned date và Deadline

- Planned date là "định làm". Dời thoải mái, qua ngày thì không gọi là trễ.
- Deadline là "phải xong". Chỉ việc có Deadline đã qua mới là việc trễ.
- Thêm nhanh không hỏi Deadline. App và AI không tự đặt Deadline; AI chỉ điền khi câu nói có ý "hạn", "chậm nhất", "phải nộp", và bản nháp luôn được xem lại.
- Chọn Deadline mà chưa có Planned date thì hiện một ô tùy chọn: "Bắt đầu ngày nào?"
- Planned date muộn hơn Deadline: vẫn cho, kèm một dòng nhẹ "sau hạn 30/12".

**Thế nào là dời:** ngày cuối của Planned date bị đẩy muộn hơn. Đặt ngày lần đầu, kéo sớm lên, đổi giờ trong cùng ngày, và nhắc giờ chọn "1 giờ" hay "tối nay" đều không phải dời. Nhắc giờ chọn "mai" là dời. Hoàn tác thì xóa luôn lần dời đó.

### Today

Một Task nằm trong Today khi nó đang mở và có một trong các điều sau:

- Hôm nay nằm trong Planned date.
- Planned date đã qua (việc từ hôm trước).
- Có Pick cho hôm nay.
- Còn **1** ngày tới Deadline; với Effort nửa ngày hoặc cả ngày thì từ **3** ngày trước. Deadline đã qua thì vẫn ở lại.

Thứ tự từ trên xuống:

1. Pick, theo thứ tự người dùng xếp.
2. Việc có Deadline hôm nay hoặc đã qua.
3. Việc còn lại, theo Priority.
4. Một dòng thu gọn "4 việc từ hôm trước". Không có thì không hiện dòng này.
5. Habit chưa làm.

Việc thuộc nhiều nhóm thì nằm ở nhóm cao nhất. Bấm dòng thu gọn thì xử lý từng việc: **Hôm nay**, **Ngày khác**, **Để sau**, **Thôi**, hoặc **Xong rồi** (chọn được ngày đã xong). Có nút "Tất cả sang hôm nay". Thoát giữa chừng thì phần chưa xử lý giữ nguyên.

Widget "Hôm nay" và "Habit hôm nay" dùng đúng các luật này.

### T1. Pick

- Tối đa **3** Pick mỗi ngày trên một Device. Chọn việc thứ tư thì app hỏi đổi với việc nào. Nếu hai Device chọn lúc mất mạng thành hơn ba thì hiện hết, không báo lỗi.
- App vẫn mở vào Inbox. Lần đầu mở trong ngày, góc mascot có một dòng mời "Chọn việc hôm nay?"; bấm thì sang Today. Không cửa sổ bật lên. Lờ đi thì hôm đó không mời nữa.
- Chọn được bất cứ lúc nào, và chọn trước cho ngày mai được.
- Pick một Task chưa có ngày hoặc có ngày đã qua thì Planned date thành ngày được Pick. Đang nằm trong khoảng thì giữ nguyên khoảng.
- Hết ngày thì Pick hết hiệu lực, không để lại dấu. Hôm sau, Pick chưa xong đứng đầu danh sách gợi ý.

### Tổng Effort trong ngày

- Quy đổi: 15 phút = 0,25 giờ, 1 tiếng = 1, nửa ngày = 4, cả ngày = 8.
- Cộng mọi Task có hôm nay trong Planned date, tính cả việc đã xong hôm nay. Không cộng việc từ hôm trước, cho tới khi người dùng chuyển sang hôm nay.
- Task kéo dài nhiều ngày thì chia đều cho số ngày. Task và Sub-task cùng nằm trong ngày thì chỉ cộng Task.
- Hiện dạng "Khoảng 5 tiếng", làm tròn tới giờ. Có Task mà Effort là mặc định thì thêm dấu cộng: "Khoảng 5 tiếng +".
- Khi vượt **6** giờ và còn ít nhất hai việc chưa xong: "Khoảng 13 tiếng. Việc nào chờ được?" Chỉ là một dòng chữ, không chặn.

### T4. Someday và Dropped

| | Someday (Để sau) | Dropped (Thôi không làm) |
|---|---|---|
| Nghĩa | Có thể làm, nhưng không phải lúc này | Đã quyết định không làm |
| Hiện ở đâu | Một chỗ riêng, không nằm trong All, Today, Task folder, priority matrix hay lịch | Cạnh Archive nhưng tách khỏi việc đã xong |
| Planned date | Bị xóa | Giữ để đọc |
| Completion, XP | Không | Không |
| Lấy lại | Về chỗ cũ, chưa có ngày | Về chỗ cũ |
| Tự xóa | Không | Không. Khác Thùng rác, nơi xóa sau 30 ngày |

- Để sau một Task có Deadline: hỏi "Việc này có hạn 30/12. Bỏ hạn và để sau?"
- Drop một Task thì các Sub-task đang mở cũng Dropped. Sub-task đã xong giữ nguyên Completion.
- Xóa Task folder: Task Someday và Dropped của nó giữ trạng thái, và khi lấy lại thì về Inbox.
- Drop một lượt của Repeating task là bỏ lượt đó, lượt sau vẫn đến. Muốn dừng hẳn thì sửa kiểu lặp. Repeating task không bao giờ có hai lượt mở cùng lúc: lượt cũ chưa xong mà lượt mới tới thì vẫn là một Task, mang ngày của lượt mới. Lượt cũ có Deadline đã qua thì giữ Deadline đó cho tới khi xong hoặc Drop, để hóa đơn chưa đóng không tự biến mất.

### Effort mặc định

Không chọn và cũng chưa có giờ kết thúc thì vẫn là 15 phút, nhưng app nhớ là chưa chọn. Khi tick một Task như vậy, thông báo xong việc có nút đổi Effort. Đổi thành nửa ngày trở lên thì được hỏi Result như bình thường.

### T3. Cold task

Một Task là nguội khi đang mở, không có Deadline, không phải Repeating task, và:

- đã dời **3** lần kể từ lần hỏi trước; hoặc
- **14** ngày không ai đụng tới, và không có Planned date hoặc Planned date đã qua.

Nguội vì dời thì hỏi ngay lúc dời lần thứ ba, nếu ngân sách câu hỏi còn. Nguội vì nằm lâu thì chỉ hỏi trong Weekly review. Câu trả lời:

- **Làm thử 15 phút:** tạo một Sub-task 15 phút, Planned date là hôm nay.
- **Cắt nhỏ:** mở bảng chi tiết ở chỗ thêm Sub-task.
- **Để sau** hoặc **Thôi**.
- Bỏ qua: giữ nguyên.

Trả lời kiểu nào, kể cả bỏ qua, thì ít nhất **30** ngày sau mới hỏi lại về Task đó.

## 5. Luật của Habit

### H1. Cue

- Tạo Habit bằng câu "Mình sẽ [việc gì], [khi nào], để trở thành người [thế nào]", đi từng bước như app Atoms. Chỉ phần việc là bắt buộc, hai phần sau bỏ qua được.
- Mỗi Habit có nhiều nhất **một** Cue: giờ trong ngày (một hoặc nhiều giờ), một hoàn cảnh viết bằng chữ, hoặc một Habit khác.
- Khi tạo, đưa lựa chọn "sau khi làm gì" lên trước lựa chọn giờ. Mốc gắn với một việc đã quen thì khó bị lờ hơn một thẻ bật lên.
- Chỉ Cue kiểu giờ mới tạo nhắc giờ. Cue là Habit khác: ghi xong Habit kia một lần thì bong bóng này sáng nhẹ lên. Habit kia bị xóa thì Cue thành chữ thường.
- Các Habit nối nhau bằng Cue thành một **Stack**. Số thứ tự tính từ Habit mở đầu; hai Habit cùng làm sau một Habit thì cùng số. Không cho nối thành vòng: danh sách "Sau habit khác" bỏ ra những Habit đang đứng sau nó. Habit đã cất hay đã xóa không nằm trong Stack.
- Làm lúc nào trong ngày cũng tính đủ, không cần đúng Cue.
- Có một dòng tùy chọn "Làm kiểu nào thì bạn thấy vui?" và một dòng "Mình là người..." do người dùng tự viết. Lúc tạo, "Mình là người..." có vài gợi ý để bấm; app không tự điền và không nhắc tới dòng này khi họ lỡ.

### H2. Tối thiểu và đầy đủ

Trên màn hình gọi là **"bản nhẹ cho ngày bận"**. Chữ "hai mức" người dùng đọc không hiểu (24/12/2026).

- Hai dòng chữ tùy chọn, ví dụ "đọc 1 trang" và "đọc 20 phút".
- Nhấn giữ là ghi ngay, tính là đầy đủ. Nếu Habit có mức tối thiểu thì hiện thêm một chip "Bản nhẹ" để đổi. Không bấm gì cũng đã ghi xong.
- Hai mức như nhau về bong bóng, XP, Weekly goal và Streak.

### Nhật ký

- Bật riêng cho từng Habit, mặc định tắt. Hợp với việc sáng tạo; uống nước thì không cần.
- Hỏi khi một ngày vừa đủ Daily goal (thường là ngay lần ghi đầu tiên), kể cả ghi bù ngày cũ, nếu ngày đó chưa kể. Các lần sau trong ngày không hỏi nữa. Ghi từ thẻ nhắc thì kể ngay trong thẻ đó.
- Hai ô, đều bỏ trống được: sức hôm nay (**5** mức) và một đoạn chữ Markdown. Trống cả hai thì không lưu gì.
- Mỗi Habit mỗi ngày một lời kể, sửa lại được trong chi tiết Habit. Tắt Nhật ký thì lời đã viết vẫn còn; xóa hẳn Habit thì mất theo.
- Không ảnh hưởng số lần, XP hay Weekly goal, và app không nhắc khi bỏ qua.

### H3. Không bao giờ trễ

Habit chưa làm hôm nay thì hết ngày là hết, không dồn sang mai. Quên ghi thì ghi bù được cho mọi ngày cũ, từ lịch trong chi tiết Habit. Mỗi lần bấm vào một ngày là ghi **một** lần, đủ Daily goal thì dừng; dưới lịch có nút − và + để sửa. Habit một lần mỗi ngày thì bấm lần nữa là bỏ.

### Bong bóng và số ngày

Người dùng chốt lại ngày 24/12/2026: đếm theo **ngày làm đủ**, không theo lần nhấn. Uống nước mỗi năm cả nghìn lần, đếm theo lần thì bong bóng đó nuốt hết màn.

- Bong bóng to theo số ngày làm đủ Daily goal trong **7, 30 hoặc 365 ngày qua**, không theo tuần hay tháng dương lịch. Nhờ vậy sáng thứ Hai không bị xẹp hết.
- Ngày mới làm một phần thì vòng quanh bong bóng đầy một phần, bong bóng chưa to lên.
- Nhiều ngày hơn thì không bao giờ nhỏ hơn. Mọi bong bóng chung một cỡ nhỏ nhất; chữ dài thì rút gọn chữ, không nở bong bóng.
- Làm đủ mọi ngày của khoảng đang xem mới to hết cỡ. Mười hai chấm của "Cả năm" to thêm đều theo từng ngày.
- Chi tiết Habit luôn hiện tổng số ngày từ trước tới nay.
- Weekly goal, Streak và Settled cũng tính ngày làm đủ. Riêng XP thì ngày có làm là được.
- Mỗi Completion nhớ Daily goal và Weekly goal lúc ghi, nên đổi mục tiêu không làm ngày cũ đang đủ thành chưa đủ. Hôm nay thì theo mục tiêu đang đặt.

### H4. Weekly goal, Streak và Rest day

Người dùng chốt lại ngày 24/12/2026: mục tiêu là để **giữ Streak**.

- Weekly goal là số ngày muốn làm trong một **tuần lịch**, tùy chọn. Hiện "Tuần này 2 trên 4 ngày". Tuần bắt đầu thứ Hai hay Chủ nhật theo Cài đặt.
- Không đặt Weekly goal: Streak đếm **ngày**, mỗi ngày làm đủ thì thêm 1. Hôm nay chưa làm thì Streak vẫn còn, vì ngày chưa hết.
- Có Weekly goal: Streak đếm **tuần**. Tuần đang chạy chưa tính; hết tuần mà đủ thì thêm 1.
- Rest day không nối thêm và không làm đứt Streak. Nghỉ cả tuần thì bỏ qua tuần đó.
- "Hôm nay nghỉ" tạo một Rest day: không tính là làm, không tính là lỡ. Mục tiêu khi đó là số nhỏ hơn giữa Weekly goal và 7 trừ số Rest day.
- Habit hiện trong Today khi: hôm nay chưa đủ Daily goal, không phải Rest day, chưa Settled, và tuần này chưa đủ Weekly goal. Không đặt Weekly goal thì hiện mỗi ngày.
- Đứt Streak thì không trừ gì, không báo, không hiện số 0: dòng Streak chỉ biến mất. Không có "lỡ 2 ngày".

### H8. Daily goal và nhiều giờ nhắc

Cho những việc lặp nhiều lần trong ngày như uống nước, giãn cơ. Người dùng chốt ngày 24/12/2026.

- Daily goal là số lần muốn làm trong một ngày, mặc định 1, nhiều nhất **48**. Đi cùng Weekly goal được: "3 lần mỗi ngày, 5 ngày một tuần". Trong form, dòng "lần mỗi ngày" chỉ hiện khi bật "Nhiều lần một ngày" hoặc đặt nhiều giờ.
- Cue kiểu giờ đặt được nhiều giờ, chọn bằng bánh xe, bấm đúp thì gõ được. "Điền cách đều" điền sẵn cả loạt, như cứ 1 tiếng từ 8:00 đến 22:00, rồi bỏ từng giờ được. Daily goal tự theo số giờ, cho tới khi người dùng tự sửa.
- Mỗi lần ghi là một Completion. Vòng quanh bong bóng đầy thêm một phần; Today và widget hiện "2/5"; đủ rồi mới thành dấu tick và rời Today.
- Ngày làm chưa đủ vẫn có XP, nhưng chưa tính vào bong bóng, Weekly goal và Streak. Không gọi đó là lỡ.
- Tới một giờ nhắc mà đã làm đủ số lần tính tới giờ đó thì không nhắc. Số lần đó là Daily goal chia đều cho các giờ: 5 lần với 5 giờ thì tới giờ thứ ba là 3 lần.
- Lỡ một giờ thì thôi, không dồn. Máy tắt qua nhiều giờ thì mở lên chỉ nhắc giờ gần nhất.
- Giờ rơi vào lúc im lặng ban đêm: vẫn nhắc đúng giờ, chỉ không kêu (người dùng chốt ngày 26/12/2026).
- Ghi bù trên lịch: bấm một cái là một lần, như ghi hôm nay (H3).
- Việc theo chu kỳ dài hơn một ngày, như hai tuần một lần, là Repeating task, không phải Habit.

### N1 tới N3. Nhắc biết im

Lời nhắc cùng giờ mỗi ngày thì vài tuần là bị lờ. Ba luật này chỉ áp dụng cho Habit có Cue kiểu giờ. Chúng viết cho Habit có **một** giờ nhắc; Habit nhiều giờ thì bị lờ tính thế nào chưa bàn (mục 10).

**N1. Thôi bật khi bị lờ.** Thẻ nhắc của một Habit bị lờ **3** lần liền thì thôi hiện.

- Bị lờ nghĩa là thẻ đã hiện mà hết ngày Habit vẫn không được ghi. Làm rồi ghi mà không bấm vào thẻ thì không phải là lờ.
- Nhiều Device cùng hiện thẻ trong một ngày thì tính là một lần. Rest day thì thẻ không hiện, nên không tính.
- Bong bóng vẫn nằm trong Today như thường. Chi tiết Habit có dòng "Đang thôi nhắc" và nút bật lại.
- Đổi Cue hoặc bấm bật lại thì đếm lại từ đầu.

**N2. Hỏi lại một lần.** Weekly review kế tiếp hỏi: "Lời nhắc này có vẻ sai lúc. Đổi sang lúc nào?" Bốn lựa chọn: đổi Cue, làm nhỏ lại, tạm nghỉ, thôi. Bỏ qua thì Habit cứ im, không hỏi lại. Lời văn nói lời nhắc sai, không nói người dùng lơ là.

**N3. Làm đều thì nhắc thưa đi.** Đủ **14** ngày có làm thì thẻ chỉ hiện khi đã qua giờ thường làm mà hôm đó chưa ghi. Giờ thường làm là giờ đứng giữa của **14** ngày có làm gần nhất, tính theo lần nhấn đầu tiên mỗi ngày và bỏ qua những lần ghi bù. Giờ này sớm hơn Cue thì vẫn nhắc theo Cue.

- Đổi Cue thì đếm lại 14 ngày từ đầu, để giờ mới có tác dụng ngay.
- Hôm nay không tính vào giờ thường làm, để giờ nhắc không đổi giữa ngày.
- Giờ thường làm rơi vào giờ không nhắc thì nhắc theo Cue, chứ không để mất lời nhắc.

### H6. Settled habit

- Đủ **60** ngày làm đủ (không cần liền nhau) thì hỏi: "Bạn có làm việc này mà không cần nghĩ không?"
- Có: Habit chuyển vào mục "Đã thành nếp" ở Profile, giữ bong bóng và tổng số, thôi hiện trong Today, thôi nhắc. Vẫn ghi được, và đưa về lại được.
- Chưa: hỏi lại sau **30** ngày làm đủ nữa.
- App không hứa "bao nhiêu ngày thì thành thói quen".

### H5. Swap habit

"Khi ___, thay vì ___, mình sẽ ___." Chỉ ghi lần làm việc thay thế. Không bao giờ có nút ghi lần tái phạm, vì bong bóng to lên sẽ thành thưởng cho nó.

## 6. XP và Level

Thay toàn bộ số tạm cũ.

**B1. XP theo thời gian, 40 XP mỗi giờ**

| Effort | XP |
|---|---|
| 15 phút | **10** |
| 1 tiếng | **40** |
| Nửa ngày | **160** |
| Cả ngày | **320** |

- Sub-task không có XP riêng. Priority không ảnh hưởng tới XP.
- Mỗi Habit được **10** XP cho ngày đầu tiên nhấn trong ngày; nhấn thêm không cộng. Tắt được cho từng Habit (B4), tắt rồi thì vẫn đếm ngày.
- Mỗi lượt Repeating task được XP theo Effort.
- Không có XP cho: thêm Task, viết Result, Pick, làm Weekly review, Drop.
- **Không có phần cộng Streak.**

**B3. Mừng quay lại:** Completion đầu tiên sau ít nhất **3** ngày trọn không có Completion nào được cộng **20** XP, nhiều nhất một lần trong **7** ngày. Lời chào không nói đã nghỉ bao lâu.

**Level n cần tổng cộng 100 × n × (n − 1) XP.** Level 2 cần 200, Level 5 cần 2.000, Level 10 cần 9.000. Với khoảng 5,5 giờ Task mỗi ngày thì Level 10 mất chừng 41 ngày làm việc.

- XP dư chuyển sang Level sau.
- Chỉnh số trước khi XP hiện ra cho người dùng. Sau đó, chỉ được đổi công thức theo hướng không làm Level của họ tụt.
- XP chỉ giảm khi người dùng tự bỏ tick.

**Hiện XP ở đâu:** không hiện trên thẻ Task, trong danh sách hay lúc chọn Effort. Chỉ hiện khi vừa xong, kèm lý do ("+40 XP, vì 1 tiếng"), và ở Main.

**Skill:** không còn Level riêng, vì người dùng đã bỏ Skill (24/12/2026).

**G1. Gift jar (hũ quà).** Người dùng đặt một món quà thật cho mình, giá tính bằng giờ công sức. Xong việc thì hũ đầy thêm, đầy thì app nhắc đi nhận.

- Mỗi lúc chỉ có một hũ. Đặt hũ là tự nguyện: không có hũ thì app im lặng, không mời đặt.
- **40 XP là 1 giờ**, bằng đúng B1. Hiện dạng "Tai nghe mới: 38 trên 60 giờ". Mọi XP có được từ lúc đặt hũ đều tính, nên Habit đã tắt XP thì không làm đầy hũ.
- Món đầu tiên: gợi ý giá **10 tới 15** giờ để đầy trong vài ngày. Lúc đặt có một dòng: "Chọn thứ không đi ngược điều bạn đang tập."
- Đổi tên hay giá giữa chừng thì phần đã tích giữ nguyên. Bỏ hũ thì không mất gì ngoài cái hũ.
- Đầy thì Zét báo một lần. Từ hôm sau, app hỏi "Bạn đã nhận chưa?", tính vào ngân sách câu hỏi ở mục 7.
- Nhận quà **không trừ XP hay Level**. Phần dư chuyển sang hũ sau. Khoảng thời gian không có hũ nào thì không tính cho hũ sau.
- Bỏ tick làm hũ vơi đi như XP. Quà đã nhận thì vẫn là đã nhận, và hũ sau không bao giờ xuống dưới 0.
- Quà đã nhận nằm ở Profile, kèm những việc đã đổi lấy nó.
- App không đụng tới tiền thật: không ví, không link mua hàng. Không chặn việc khai Effort quá lên.

Bản đầu chỉ cần: một hũ, một thanh tiến độ ở Main, một lần nhắc nhận. Sau **10** tuần dùng thật mà người dùng không tự đặt hũ thứ hai thì hỏi họ có muốn gỡ không.

## 7. Ghi nhớ thành quả và ngân sách câu hỏi

**A1. Việc đã xong.** Một danh sách tự gom Completion theo tuần và theo Project, không hỏi gì. Dropped không nằm ở đây.

**A2. Thẻ hỏi Result.** Khi xong một Task từ nửa ngày trở lên, đợi **60** giây không tick thêm gì rồi mới hiện. Có tối đa **5** gợi ý từ Sub-task, ảnh và file, và ba câu để chọn một:

- "Nó thay đổi được gì?"
- "Khó nhất là chỗ nào?"
- "Có con số nào không?"

Luôn bỏ qua được. Xong nhiều việc lớn liền nhau thì chỉ hỏi về việc có Effort lớn nhất.

**A3. Khép Project.** Người dùng bấm "Xong Project" thì hiện bốn dòng: đã làm gì, kết quả, chỗ khó, làm cùng ai. App điền sẵn dòng đầu và ngày tháng từ Completion. Lưu dở được. Đây là lưới hứng cho dự án toàn việc nhỏ.

**A4. Hỏi lại sau.** **21** ngày sau, hỏi một lần duy nhất "Có kết quả gì thêm không?", chỉ cho Result đã đánh dấu "Đưa vào CV" và cho Project đã khép.

**A6. Việc cũ trở lại.** Main thỉnh thoảng hiện một việc lớn hoặc Result cũ, và bước 1 của Weekly review luôn có một cái. Không đẩy thông báo.

**C3. Skill có bằng chứng.** Đã bỏ ngày 24/12/2026 cùng trang Skill.

**K1. Weekly review.** Một Repeating task có sẵn, mặc định **thứ Hai**, đổi ngày hoặc tắt được, dưới 10 phút. Bỏ một tuần thì lượt đó biến mất, không dồn.

1. Xem việc đã xong trong tuần. Việc nhỏ được gom thành một hai dòng nháp để giữ, sửa hoặc bỏ.
2. Xử lý Cold task, từng việc một, tối đa **10**. Habit đang thôi nhắc thì hỏi câu N2 ở đây.
3. Chọn tối đa ba điều muốn xong tuần tới.
4. Với điều quan trọng nhất: "Cái gì có thể cản bạn, và khi đó bạn làm gì?"
5. Lần đầu mỗi tháng: nhìn qua Habit (giữ, làm nhỏ lại, đổi Cue, kết thúc) và **5** việc Someday cũ nhất.

Bước nào cũng bỏ qua được.

**K3. Ngân sách câu hỏi.** Ngoài Weekly review và ngoài lúc người dùng đang tạo gì đó, app tự hỏi tối đa **một** câu mỗi ngày. Thứ tự ưu tiên: Result, hỏi lại sau, nhận quà, Cold task, Settled habit. Câu không được hỏi thì chờ dịp khác, không dồn. Bỏ qua cùng một loại câu hỏi **3** lần liền thì loại đó nghỉ **14** ngày. Lời mời Pick và nút đổi Effort không tính là câu hỏi, vì không che màn và không chờ trả lời. Nhật ký của Habit cũng không tính, vì người dùng tự bật cho từng Habit.

## 8. Ví dụ để viết test

Giả sử hôm nay là 25/12/2026, thứ Sáu.

| Tình huống | Kết quả |
|---|---|
| Planned date 24 – 27/12 | Trong Today |
| Planned date 24/12, chưa xong | Trong dòng "từ hôm trước", không gọi là trễ |
| Không có Planned date, Deadline 27/12, Effort 1 tiếng | Chưa vào Today; vào từ 26/12 |
| Không có Planned date, Deadline 28/12, Effort nửa ngày | Đã vào Today |
| Deadline 24/12, Planned date 23/12 | Nhóm 2 của Today, không nằm trong dòng thu gọn |
| Lúc 2 giờ sáng ngày 26/12 | Vẫn tính là ngày 25/12 |
| Hôm nay có một việc cả ngày, một việc nửa ngày, ba việc 15 phút | "Khoảng 13 tiếng. Việc nào chờ được?" |
| Hôm nay chỉ có một việc cả ngày | "Khoảng 8 tiếng", không hỏi gì |
| Việc cả ngày, Planned date 24 – 27/12 | Tính 2 giờ cho hôm nay |
| Dời 24 → 25, 25 → 26, 26 → 28 | Ba lần dời, được hỏi |
| Dời 26 → 24, rồi nhắc giờ chọn "1 giờ" | Không có lần dời nào |
| Một Task cả ngày, hoặc 32 Task 15 phút | Đều 320 XP |
| 199 / 200 / 8.999 / 9.000 XP | Level 1 / 2 / 9 / 10 |
| Weekly goal 5, tuần này có 3 Rest day | Mục tiêu còn 4 |
| Weekly goal 3, đã làm thứ Hai, Tư, Sáu | Thứ Bảy và Chủ nhật không hiện trong Today; thứ Hai tuần sau hiện lại |
| Tập gym Weekly goal 4: ba tuần trước đều đủ 4, tuần này mới 2 | "Chuỗi 3 tuần", "Tuần này 2 trên 4 ngày" |
| Habit mỗi ngày, làm đủ 5 ngày tới hôm qua, hôm nay chưa làm | "Chuỗi 5 ngày" |
| Nhấn một Habit 10 lần trong một ngày, Daily goal 1 | 1 ngày cho bong bóng, Weekly goal và Streak; 10 XP |
| Daily goal 5, hôm nay mới nhấn 3 lần | 10 XP, chưa tính ngày nào cho bong bóng, Weekly goal và Streak, vẫn nằm trong Today với "3/5" |
| Lịch của Habit có Daily goal 8, bấm ngày 20 ba cái | Ngày 20 ghi 3 trên 8 lần, chưa tính là ngày làm đủ |
| Nhắc 14:00, 15:00, 17:00, 20:00, 22:00; lúc 14:30 đã nhấn 2 lần | 15:00 không nhắc, 17:00 nhắc |
| Nhắc 6:00, 14:00, 15:00, và đã bật im lặng từ 23:00 tới 7:00 | 6:00 vẫn hiện đúng giờ, chỉ không kêu |
| Thẻ nhắc hiện thứ Ba, Tư, Năm, cả ba ngày Habit không được ghi | Thứ Sáu không hiện thẻ; Habit vẫn nằm trong Today |
| Như trên, nhưng tối thứ Tư người dùng tự ghi, không bấm thẻ | Thứ Sáu vẫn hiện thẻ |
| Thẻ hiện trên cả PC và điện thoại trong cùng một ngày | Nhiều nhất một lần bị lờ |
| PC hiện thẻ lúc 8:00, chưa ai trả lời; 9:00 mới mở laptop | Laptop vẫn hiện thẻ 8:00. Đã đóng hay đã ghi trên PC thì không |
| Cue 7:00, đã có 14 ngày làm, giờ thường làm 7:40 | Thẻ hiện lúc 7:40, và chỉ khi chưa ghi |
| Hũ giá 10 giờ, từ lúc đặt có 440 XP | Đầy; nhận xong thì hũ sau bắt đầu ở 1 giờ, XP không đổi |
| Hũ đã nhận, rồi bỏ tick một việc cả ngày | Quà vẫn là đã nhận, hũ sau ở 0 |

## 9. Việc cho Frontend

Các màn của phần đã đánh dấu ở mục 2 đã có trong app. Phần dưới đây chưa có. Theo cách người dùng muốn: trình flow trước, được duyệt rồi mới vẽ.

- **Habit:** dòng "Đang thôi nhắc" trong chi tiết khi `nudge::is_resting`, và nút bật lại gửi `Action::NudgeAgain`; câu hỏi N2 trong Weekly review khi `nudge::wants_new_time`, hỏi xong hay bỏ qua đều gửi `Action::NudgeAsked`. Chưa có hai phần này thì muốn bật lại lời nhắc phải đổi giờ của nó.
- **Hũ quà:** đặt, sửa, bỏ; thanh tiến độ ở Main; lúc đầy và lúc nhận; chỗ cho quà đã nhận ở Profile.
- **Profile:** mục "Đã thành nếp".
- **Weekly review:** một việc cũ ở bước 1.

Chữ trên màn hình dùng tiếng Việt: Để sau, Thôi, Định làm, Hạn chót, Hôm nay nghỉ, Đã thành nếp, Nhìn lại tuần, Hũ quà.

## 10. Còn để ngỏ, cần hỏi người dùng

1. **Dự án không có thư mục** (tổ chức sự kiện, học một khóa) nằm ở đâu? Hiện Project phải là một Linked folder. Đề nghị: cho Project tồn tại mà không cần thư mục.
2. **"Khả năng suy nghĩ" trong Profile** nghĩa là gì: đoán đúng không (C1, C2), giỏi mảng nào (C3), hay hợp cách làm nào (C5)? Điều đã rõ là không có điểm IQ hay "sức suy luận".
3. Có thói quen xấu nào muốn bỏ không? Có thì làm H5 sớm.
4. Có ai để gửi bản tóm tắt không? Có thì làm A9 sớm.
5. **Thành tích và game nuôi thú.** Người dùng đã chốt ngày 24/12/2026: nuôi thú chứ không RPG, vòng chính là chăm một con thú kiểu Tamagotchi và Pou (đổi ngày 26/12/2026, trước đó là ghép đôi có gen ẩn, nay là vòng dài), có xu và cửa hàng (xu mua được cả widget của app, chốt ngày 25/12/2026), việc thật và Habit là năng lượng nuôi game, chơi game không cho lại gì ngoài game, không báo khi AI chạy xong. Thứ tự làm: N1 tới N3, Gift jar, thành tích, rồi tới game. Thành tích chưa đạt hiện ở Main cùng điều kiện, món nó mở ra thì để kín. Không còn câu nào chặn bản đầu; phần còn lại ở mục 11 của [game-nuoi-thu.md](game-nuoi-thu.md).
6. **Habit nhiều giờ nhắc mà bị lờ** (N1) thì đếm theo ngày hay theo từng giờ? Đề nghị: theo ngày, tức cả ngày không ghi lần nào mới là một lần bị lờ.

## 11. Không làm

- Streak chung cho cả app (Streak chỉ có ở từng Habit), trừ XP, thanh máu, bảng xếp hạng, mascot buồn hay đói. Mascot ở đây là Zét. Con thú trong game nuôi thú thì biết thèm ăn, buồn ngủ, nhưng không bao giờ vì người dùng chưa làm việc ([game-nuoi-thu.md](game-nuoi-thu.md), mục 3.9).
- Tỉ lệ phần trăm việc hoàn thành, nhãn đỏ báo trễ, bộ đếm số lần lỡ.
- App tự gợi ý Deadline, tự xếp việc vào giờ, giới hạn cứng số Habit.
- Hợp đồng hay tiền phạt cho Habit; hứa "21 ngày", "66 ngày" hay "tốt hơn 37 lần".
- Màn ma trận Eisenhower riêng. Priority matrix giữ nguyên.
