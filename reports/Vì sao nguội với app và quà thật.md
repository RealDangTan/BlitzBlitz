# Vì sao dùng lâu thì nguội, và có nên tự thưởng bằng quà thật

*Viết ngày 24/12/2026, để cùng brainstorm. Chưa có gì ở đây là quyết định, và báo cáo này không sửa tài liệu nào của dự án. Nó nối tiếp [Gamification và ghi nhớ thành quả](Gamification%20và%20ghi%20nhớ%20thành%20quả.md) và [Task cá nhân và Atomic Habits](Task%20cá%20nhân%20và%20Atomic%20Habits.md).*

**Cách đọc.** Câu có link là điều một nghiên cứu hoặc một trang cụ thể nói. Câu ghi **Suy luận** là ý của người viết, chưa ai thử. Từ viết hoa có nghĩa như trong GLOSSARY.

## 1. Kết luận ngắn

1. **Nguội dần là chuyện thường.** Lời nhắc và trò chơi đều mất tác dụng sau vài tuần. Thứ duy nhất tăng giá trị theo thời gian là kho việc đã làm của chính bạn, nên app phải dựa vào nó.
2. **Lời nhắc Habit là chỗ hở lớn nhất của BlitzBlitz lúc này.** Code đang nhắc y hệt TickTick: cùng giờ, cùng thẻ, mỗi ngày, bị lờ bao nhiêu lần cũng không biết.
3. **Ý đổi công sức lấy quà thật là hợp lý, và app giúp được đúng chỗ người ta hay hỏng.** Tự thưởng bình thường có tác dụng rất nhỏ, một lý do có thể là đa số quên tự trao quà.
4. **Nên làm "hũ quà" thay cho đồng tiền rời.** Một món quà mỗi lúc, giá tính bằng giờ công sức, đầy thì app nhắc bạn đi nhận.
5. **Không nên phạt**, kể cả nhẹ.
6. **Quà không thay được phần lõi.** Đặt mục tiêu, thấy phản hồi và tự theo dõi đều mạnh gấp hơn hai lần tự thưởng.

## 2. Vì sao bạn nguội với TickTick

Phần này suy từ ba điều bạn kể, chưa xem dữ liệu TickTick của bạn.

### Task để lâu thì không ngó tới

Danh sách cứ dài ra mà không có gì dọn nó. Việc nào khoảng hai tuần chưa làm thì có lẽ sẽ không bao giờ làm (Bellotti 2004, trong báo cáo Task). Khi phần lớn danh sách là việc đã chết, mở ra chỉ thấy nặng, nên ta thôi mở.

**Trong app:** đã có luật và code cho chỗ này, gồm Pick, dòng thu gọn "việc từ hôm trước", Cold task, Someday và Dropped. Phần cần làm là dùng thật vài tuần xem có đủ không.

### Pop-up Habit hiện lên thì lờ luôn

Đây là quen nhờn, không phải lười:

- Trong một thử nghiệm 6 tuần, ngày đầu một lời nhắc vận động làm số bước trong 30 phút sau đó tăng 66%. Tác dụng giảm khoảng 2% mỗi ngày, và **tới ngày 28 thì không còn thấy nữa** ([Klasnja 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6401341), 37 người được phân tích).
- Nhắc còn làm ta ỷ lại. Học sinh được nhắc học vào 69% số ngày có nhắc, nhưng chỉ 60% số ngày không nhắc. Nhóm chưa từng được nhắc học 71% số ngày ([Nobbe 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11192903/), 85 em 10 tới 12 tuổi).
- Một nghiên cứu 4 tuần thấy nhắc giúp làm nhiều lần hơn nhưng cản việc thành nếp. Gắn vào một việc có sẵn thì dễ thành nếp hơn ([Stawarz 2015](https://discovery.ucl.ac.uk/id/eprint/1468224/), mới đọc tóm tắt).
- Người dùng app Lift dựa vào nhắc và streak, nên bỏ app là bỏ luôn thói quen ([Renfree 2016](https://research-information.bris.ac.uk/en/publications/dont-kick-the-habit-the-role-of-dependency-in-habit-formation-app/), mới đọc tóm tắt).

**Trong app:** chưa giải quyết. Habit có Cue là giờ thì nhắc mỗi ngày, mãi mãi, cho tới khi Settled ([remind.rs](../core/src/remind.rs)). Bấm x thì thẻ chỉ biến mất, không lưu lại gì ([commands.rs](../shell/src/commands.rs)), nên app không thể biết là bạn đang lờ nó.

### Pomodoro tốt nhưng rồi không cần nữa

Đây có thể là kết thúc tốt. Trong 193 người từng dùng công cụ theo dõi, 11,8% (vận động) và 14,3% (chi tiêu) dừng vì đã học đủ; có người gọi nó là bánh xe tập, tới lúc thì tháo ra ([Epstein 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5428074)). Ba nghiên cứu trên sinh viên cũng không thấy Pomodoro hơn cách tự chọn lúc nghỉ.

**Trong app:** không cần kéo người dùng quay lại Pomodoro. Để nó là một widget, không nhắc, không đếm.

### Lý do nằm dưới cả ba

Lý do dừng nhiều nhất trong nghiên cứu trên là **công ghi chép**: 45,6% ở vận động, 57,1% ở chi tiêu. **Suy luận:** bạn nuôi app mỗi ngày, mà sau một năm app trả lại đúng bằng ngày đầu. Khi công bỏ ra không đổi còn cái nhận về không tăng, nguội là hợp lý.

| Thứ trong app | Theo thời gian | Nên dùng để |
|---|---|---|
| Nhắc giờ | Giảm nhanh, khoảng 4 tuần | Khởi động, rồi rút dần |
| XP, Level, mascot | Giảm sau khoảng 4 tuần, hồi lại một phần từ tuần 6 tới 10 ([Rodrigues 2022](https://link.springer.com/article/10.1186/s41239-021-00314-6), mới đọc tóm tắt) | Làm vui, không làm trụ |
| Quà thật | Chưa ai đo lâu dài | Tạo mốc vài ngày tới vài tuần |
| Việc đã xong, Result, bằng chứng Skill, CV | **Tăng**, càng lâu càng dày | Lý do để ở lại năm thứ hai |

## 3. Ba việc nên thêm cho lời nhắc

Các số là đề xuất của người viết.

**N1. Nhắc biết im.** Một lời nhắc Habit bị lờ **3** lần liền thì thôi bật thẻ. Bong bóng vẫn nằm trong Today như thường. "Bị lờ" nghĩa là thẻ đã hiện mà hôm đó Habit không được ghi. Tự làm mà không bấm vào thẻ thì không tính là lờ.

**N2. Hỏi lại một lần, ở Weekly review.** "Lời nhắc này có vẻ sai lúc. Đổi sang lúc nào?" Bốn lựa chọn: đổi Cue, làm nhỏ lại, tạm nghỉ, thôi. Lỗi là ở lời nhắc, không phải ở bạn.

**N3. Làm đều thì nhắc thưa đi.** Làm được **14** ngày thì chỉ nhắc khi đã quá giờ thường làm mà chưa ghi. Tác giả nghiên cứu Nobbe cũng khuyên lời nhắc nên mờ dần, nhưng chưa ai thử cách rút cụ thể.

Khi tạo Habit, nên gợi ý "sau khi pha cà phê" trước, giờ cố định sau.

Cần Backend lưu thêm: mỗi lần thẻ nhắc hiện, và người dùng đã làm gì với nó. Thiếu dữ liệu này thì cả ba đều không chạy được, nên lưu sớm.

## 4. Đổi công sức lấy quà thật: có hợp lý không

### Bằng chứng

**Tự thưởng nói chung: yếu.** Gộp 7 nghiên cứu với 1.161 người, tự hứa thưởng cho mình có tác dụng d = 0,17, tức là rất nhỏ ([Brown 2018](https://researchonline.ljmu.ac.uk/id/eprint/9146/)). Nghiên cứu ít, cũ, và phần lớn về sức khỏe.

**Nhưng nhìn kỹ thì thấy chỗ hỏng.** Ở ba nghiên cứu có đếm, chỉ **11%, 39% và 51%** số người thật sự tự trao quà cho mình. Con số 51% là ở nhóm được nhắc hằng tháng qua thư (cùng bài Brown). Các tác giả nghi rằng quà yếu một phần vì không được trao. **Suy luận:** đây đúng là việc một app làm tốt: nhớ hộ, đếm hộ, và nói "đủ rồi, đi nhận đi". Chưa ai chứng minh làm vậy thì tác dụng tăng.

**Thưởng sớm hơn thưởng to.** Thưởng ngay thay vì trễ làm số người tiếp tục đọc sau khi hết thưởng tăng 35%; thưởng to thay vì nhỏ chỉ tăng 19% ([Woolley & Fishbach 2018, theo Cornell](https://news.cornell.edu/node/300311)).

**Hết thưởng thì phai.** Thưởng tiền cho thói quen sức khỏe còn tác dụng khoảng ba tháng sau khi dừng, rồi mất ([Mantzari 2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4728181), 34 nghiên cứu, 10.585 người).

**Quà hợp với việc chán, dễ hại việc vốn đã thích** (Deci 1999, trong báo cáo Gamification).

**Atomic Habits nói gì.** Tác giả coi quà ngoài là thứ giúp khởi động, khuyên chọn quà không ngược với con người bạn muốn thành: đang tập tiết kiệm thì đừng thưởng bằng áo mới, vừa tập xong thì đừng thưởng bằng kem ([James Clear](https://jamesclear.com/?p=40565)).

### Đồng tiền rời có hai cái bẫy

1. **Tiền thành mục đích.** Khi có điểm đứng giữa, nhiều sinh viên chọn việc dài hơn để lấy món kem họ ít thích hơn, chỉ vì nó nhiều điểm hơn ([Hsee 2003](https://ideas.repec.org/a/oup/jconrs/v30y2003i1p1-14.html), theo bản tóm tắt).
2. **Tiền chất đống.** Người dùng Habitica than có hơn 1.000 vàng mà không có gì để mua (trong ghi chú nghiên cứu cũ).

Có thêm một bẫy riêng của app này nếu **chỉ phát tiền lúc lên Level**. Với 5,5 giờ việc mỗi ngày, Level 2 tới sau 1 ngày, từ Level 10 lên 11 mất 9 ngày, từ 20 lên 21 mất 18 ngày. "Kỳ lương" thưa dần đúng lúc sự mới mẻ hết.

### Ba cách làm

| | Cách chạy | Được | Mất |
|---|---|---|---|
| **A. Hũ quà** (đề nghị) | Bạn đặt một món quà và giá bằng giờ công sức. Mỗi việc xong làm hũ đầy thêm. Đầy thì app nhắc đi nhận | Không có tiền để cày hay chất đống. Luôn thấy còn bao xa | Mỗi lúc chỉ một món |
| **B. Xu và cửa hàng** (ý gốc của bạn) | Lên Level được xu, dùng xu mua quà trong danh sách tự đặt | Vui, giống game, được chọn | Thêm một con số bên cạnh XP và Level; hai cái bẫy ở trên |
| **C. Không làm** | Chỉ XP và Level | Đơn giản nhất | Bỏ một mốc gần, có thật |

### Hũ quà chạy thế nào

- **Giá tính bằng giờ công sức**, 40 XP là 1 giờ. "Tai nghe mới: 38 trên 60 giờ". Không cần học đơn vị mới. 60 giờ là khoảng 11 ngày làm việc.
- **Món đầu tiên phải gần:** gợi ý 10 tới 15 giờ, tức 2 tới 3 ngày.
- **Nhận quà không trừ XP hay Level.** Phần dư chuyển sang hũ sau. Đổi món giữa chừng thì phần đã tích giữ nguyên.
- **Hũ đầy thì Zét báo một lần, hôm sau hỏi "Bạn đã nhận chưa?"**. Nhận rồi thì món quà vào Profile kèm các việc đã đổi lấy nó. Vậy quà cũng thành một phần của kho việc đã làm.
- **Lúc đặt quà có một dòng gợi ý:** "Chọn thứ không đi ngược điều bạn đang tập."
- **Habit đã tắt XP thì không làm đầy hũ**, để việc vốn thích không thành việc làm thuê.
- **App không đụng tới tiền thật.** Không liên kết ví, không trang mua hàng. Bạn tự mua.
- **Không có hũ thì app im lặng.** Không mời đặt quà mới.
- **Chỗ hở:** Effort do bạn tự khai, nên khai quá lên thì hũ đầy nhanh hơn. Không chặn, vì người thiệt duy nhất là bạn.

## 5. Còn phạt thì sao

Không nên, vì ba lý do:

- **Có tác dụng thì cũng không bền.** Trong 13 tuần, nhóm bị trừ tiền khi không đi đủ bước đạt mục tiêu 45% số ngày, nhóm thường 30%. Hết chương trình thì hết khác biệt ([Patel 2016](https://pubmed.ncbi.nlm.nih.gov/26881417/), mới đọc tóm tắt).
- **Người ta né nó.** Chỉ 13,7% chịu đặt cọc tiền của mình, so với 90% chịu nhận thưởng (Halpern 2015, trong báo cáo Task).
- **Phạt trúng lúc tệ nhất.** Người dùng Habitica bị trừ đúng những ngày làm nhiều nhất, vì không kịp tick (trong báo cáo Gamification). Bạn đã lờ được pop-up thì cũng sẽ lờ được app hay phạt.

Nó còn trái luật cứng "không phạt" của dự án. Hũ quà đã có sẵn một hậu quả nhẹ: không làm thì hũ đứng yên.

## 6. Có cách nào hay hơn không

Con số d càng to thì tác dụng càng lớn; 0,2 là nhỏ, 0,5 là vừa. Năm dòng đầu lấy từ cùng một bảng so sánh trong bài Brown. Chúng đến từ những nhóm nghiên cứu khác nhau, nên chỉ xem thứ hạng, đừng xem từng số lẻ.

| Cách | Tác dụng | Trong app |
|---|---|---|
| Đặt mục tiêu cụ thể | 0,42 | Có: Pick, Weekly goal |
| Thấy phản hồi về việc mình làm | 0,41 | Có: bong bóng to lên, XP kèm lý do |
| Tự theo dõi | 0,40 | Có: Completion, tổng số lần |
| Được người khác thưởng | 0,34 | Không hợp, app dùng một mình |
| Tự hứa thưởng | 0,17 | Chưa có: hũ quà |
| Nghĩ trước trở ngại, rồi định "nếu gặp thì làm gì" | khoảng 0,28 ([Cross & Sheffield 2019](https://pubmed.ncbi.nlm.nih.gov/30879403/), mới đọc tóm tắt) | Có: bước 4 của Weekly review |
| Làm cho chính việc đó vui hơn | Giúp theo lâu, chủ yếu là tương quan (Woolley & Fishbach 2017) | Có một dòng lúc tạo Habit |
| Mừng khi quay lại sau lần lỡ | Tốt nhất trong hơn 50 chương trình tập gym, tăng 27% (Milkman 2021) | Có: B3 |

**Vậy app đã có gần hết những cách mạnh hơn.** Hũ quà là lớp thêm vào, không phải trụ. Hai chỗ đáng bỏ công hơn cả là chữa lời nhắc (mục 3) và làm cho kho việc đã làm hiện ra thường xuyên hơn.

## 7. Nên làm gì trước

1. **Lưu lại số phận của mỗi thẻ nhắc.** Thiếu là mất dữ liệu.
2. **N1, N2, N3.** Chữa đúng chỗ bạn đã lờ TickTick.
3. **Hũ quà**, bản nhỏ nhất: một món, một thanh tiến độ ở Main, một lần nhắc nhận.
4. **Cho việc cũ trở lại (A6) hiện ở nơi bạn hay mở hơn**, như Weekly review. Code đã có, nhưng chỉ nằm ở Main, ba ngày hiện một ngày.

Nếu bạn chốt, cần sửa: [development-note.md](../docs/development-note.md) mục 3, 5, 6, 7 và dòng "tiền ảo" ở mục 11; [GLOSSARY.md](../GLOSSARY.md) thêm tên cho hũ quà. Backend lo phần dữ liệu, Frontend trình flow trước khi vẽ.

**Cách biết hũ quà có đáng giữ không:** sau 10 tuần, xem bạn đã nhận mấy món và có tự đặt hũ mới không. Nếu hũ thứ hai không bao giờ được đặt thì gỡ.

## 8. Điều chưa biết và độ tin của nguồn

**Không tìm thấy** nghiên cứu nào về: app để người dùng tự đặt quà thật rồi tích điểm đổi lấy; lời nhắc tự giảm khi bị lờ; hay vì sao người ta bỏ TickTick sau một năm. App LifeUp trên Android đã có xu và cửa hàng quà tự đặt, nên ý này không hoàn toàn mới. Không thấy đánh giá nào nói rõ nó còn vui sau nhiều tháng không.

**Đã đọc phần kết quả trong bài gốc:** Klasnja 2019, Nobbe 2024, Epstein 2016, Brown 2018. Mantzari 2015 mới đọc tóm tắt và phần đầu.

**Mới đọc tóm tắt, thông cáo hoặc bài thuật lại:** Stawarz 2015, Renfree 2016, Rodrigues 2022, Hsee 2003, Woolley & Fishbach 2018, Patel 2016, Cross & Sheffield 2019.

Nguồn không có link ở đây nằm trong hai báo cáo trước hoặc trong [research_notes](../research_notes/).
