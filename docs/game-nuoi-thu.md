# Game nuôi thú: luật và nội dung

Viết ngày 24/12/2026 bởi thread Gamification. **Người dùng đã chốt cách chơi (mục 1). Nội dung bản 0.1 đã duyệt, phần còn lại trong các bảng là nháp. Chưa có dòng code nào.**

File này là nơi duy nhất quyết định trong game có gì. Muốn thêm, sửa hay bỏ nội dung thì sửa ở đây trước, code theo sau.

**Cách đọc**

- Mục 1 tới 4 là cách chơi. Mục 5 là nội dung của Gói 1. Mục 7 là cách thêm nội dung mới.
- **Số in đậm** là mặc định để có chỗ bắt đầu, chưa ai duyệt từng số.
- Mỗi bảng nội dung có dòng *Tình trạng*: `nháp`, `đã duyệt` hoặc `trong app`. Món nào khác cả bảng thì ghi riêng ở món đó.
- Từ viết hoa có nghĩa như trong [GLOSSARY.md](../GLOSSARY.md).

## 1. Điều đã chốt với người dùng

- Làm nuôi thú, không làm RPG.
- Vòng chính là ghép đôi có gen ẩn (mục 3.4 và 3.5).
- Thú là các loài tưởng tượng mới. Zét trông đảo và mang năng lượng tới, không phải một con thú.
- Có xu và cửa hàng. Xu chỉ tiêu trong game, quà thật là việc của Gift jar.
- Làm Widget trên desktop trước, điện thoại sau. Cả đảo, cửa hàng và sổ nằm trong Widget đó, ở Widget bar hoặc ghim ra desktop. Không thêm tab vào rail.
- Thành tích chưa đạt vẫn hiện ở Main cùng điều kiện, không có phần trăm. Món nó mở ra thì để kín tới lúc đạt.
- Zét nhảy mặc định mở được lúc nào cũng được, không chỉ trong giờ nghỉ Pomodoro.
- Bản 0.1 có thám hiểm, và nội dung của bản đó đã duyệt (mục 9).
- Các con số kinh tế do thread Gamification tự cân, miễn là hợp lý (mục 3.11).
- Bản đầu nhỏ, dùng thật hai tuần rồi mới thêm. Mỗi bản chỉ thêm một lớp (mục 9).
- Việc thật và Habit là năng lượng duy nhất nuôi game. Chơi game không cho lại XP, thành tích hay phần nào của Gift jar.
- Không có thưởng hay phạt cho việc chơi. Game là chỗ giải trí ngắn lúc chờ.
- Không nối với Claude Code hay Codex để báo "AI xong rồi".
- Nội dung được thêm liên tục, phần lớn nhờ AI soạn, người dùng duyệt.

Chuyện còn lại nằm ở mục 11.

## 2. Vòng chơi

### Ý chính

Bạn làm việc thật. Zét, vốn là một tia chớp, mang năng lượng từ việc đó ra một hòn đảo nhỏ. Năng lượng dùng để ấp trứng, nuôi thú lớn và cho thú đi thám hiểm. Chuyến đi đem về xu, đồ lạ và trứng mới. Xu dùng để xây đảo. Thú lớn thì ghép đôi, ra con mang dáng vẻ của cả cha lẫn mẹ.

**Vòng giữ người chơi lâu nhất là ghép đôi.** Các vòng còn lại nuôi nó và cho bạn thứ để làm trong lúc chờ.

| Vòng | Bạn làm gì | Mong chờ gì |
|---|---|---|
| Vài phút | Đón đội về, xem túi, cho ăn, cử đội mới | Trong túi có gì? |
| Một ngày | Đặt trứng, xem trứng nở | Con ra giống ai? |
| Vài tuần | Mở vùng mới, dựng một góc trên đảo | Vùng đó có con gì? Ai sẽ ghé? |
| Vài tháng | Đưa một nét hiếm từ loài này sang loài khác | Ra đúng con mình muốn |
| Một năm trở lên | Lấp cuốn sổ, giữ một dòng họ | Cuốn sổ của riêng mình |

### Lấy gì từ Gameplay Atlas

[Trang này](https://gameplayatlas.loopyhop.com/) mô tả 280 cơ chế nhưng không nói cái nào chơi được lâu. Phần chọn dưới đây là suy luận, dựa thêm vào các nguồn ở mục sau.

| Cơ chế | Dùng làm gì |
|---|---|
| [Chọn cha mẹ để lấy nét cho con](https://gameplayatlas.loopyhop.com/mechanic/ecology-parent-trait-selection/) | Vòng chính |
| [Cử đội đi, đợi, nhận về](https://gameplayatlas.loopyhop.com/mechanic/incremental-limited-team-dispatch/) | Thám hiểm. Hợp với việc liếc widget rồi quay lại làm |
| [Đủ điều kiện mới sinh được](https://gameplayatlas.loopyhop.com/mechanic/ecology-breeding-conditions/) | Ghép đặc biệt ra loài mới |
| [Phòng đủ đồ mới thành phòng](https://gameplayatlas.loopyhop.com/mechanic/building-room-requirements/) | Góc trên đảo và khách ghé |
| [Thân thì mới được nghe chuyện](https://gameplayatlas.loopyhop.com/mechanic/relationships-bond-scenes/) | Chuyện nhỏ của từng loài |
| [Tiến lên nhờ hiểu ra](https://gameplayatlas.loopyhop.com/mechanic/progression-knowledge-gates/) | Lời gợi trong sổ, không cho sẵn công thức |
| [Giữ món lại để mua sau](https://gameplayatlas.loopyhop.com/mechanic/allocation-shop-reservation/) | Sạp mỗi ngày |
| [Mỗi món sau đắt hơn](https://gameplayatlas.loopyhop.com/mechanic/incremental-escalating-copy-price/) | Mua thêm đất |

**Đã bỏ, và vì sao**

- [Đói, khát, mệt](https://gameplayatlas.loopyhop.com/mechanic/survival-competing-needs/) và [chăm vật nuôi mỗi ngày](https://gameplayatlas.loopyhop.com/mechanic/farming-livestock-care/): trái luật "không phạt", và biến game thành thêm một việc phải làm.
- [Xóa đi chơi lại để nhanh hơn](https://gameplayatlas.loopyhop.com/mechanic/progression-prestige-reset/): nhiều game chơi lâu dùng cách này, nhưng không ai muốn xóa con thú mình đã nuôi.
- [Đơn hàng có hạn](https://gameplayatlas.loopyhop.com/mechanic/commerce-timed-contracts/): thêm deadline vào một app vốn để quản lý deadline.

### Vì sao tin là chơi được lâu

- **Nhiều mục tiêu chồng lên nhau, mở dần.** Kongregate kể [hai game giữ người chơi nhiều tháng tới nhiều năm](https://www.gamedeveloper.com/business/exploring-motivation-why-people-play-games-for-years): một game có loạt mục tiêu từng cái thì vừa sức, gộp lại mất nhiều năm; game kia có hàng trăm cúp mà mỗi cúp bắt chơi theo một kiểu khác.
- **Sưu tầm không thôi thì cạn nhanh.** Neko Atsume rất được yêu thích, nhưng có [bài viết](https://dailycollegian.com/2016/01/neko-atsume-app-offers-fun-feline-diversion/) nói gom đủ mèo có thể chỉ mất hai tuần, sau đó hết thứ để làm.
- **Ghép đôi thì khó cạn.** [Flight Rising](https://www1.flightrising.com/wiki/wiki/article/site-overview) lấy ghép rồng làm trung tâm, mở từ 2013, và ngày 24/12/2026 vẫn có hơn 4.000 người đang chơi cùng lúc. Nhưng game đó có cộng đồng và mua bán giữa người chơi, còn đảo này chỉ có một mình bạn. Đây là chỗ chưa ai chứng minh được, phải chơi thử mới biết.
- **Hình ít mà dáng nhiều.** 29 hình vẽ ở Gói 1 ghép ra 28.800 dáng thú. Thêm một hoa văn là thêm 3.600 dáng.

**Mặt trái cần canh.** Một [nghiên cứu 2026](https://research.chalmers.se/en/publication/552903) theo dõi chín tháng một app chăm sóc bản thân có thú ảo. Lúc đầu app giúp ích thật, về sau người dùng mở app vì phần thưởng và thấy mình nghiện. Nghiên cứu chỉ có một người và mình mới đọc phần tóm tắt, nhưng đúng loại app này. Vì vậy có mục 3.9.

## 3. Luật chơi

### 3.1. Năng lượng

- Cứ **10 XP** được **1** năng lượng. Việc 15 phút là 1, việc 1 tiếng là 4, nửa ngày là 16, cả ngày là 32, một ngày có làm Habit là 1. Habit đã tắt XP thì không cho năng lượng.
- Tính từ lúc mở đảo lần đầu. Quà mở đầu là **20**.
- Để dành bao lâu cũng được, không giới hạn, không hết hạn.
- Không mua được năng lượng bằng xu.
- Bỏ tick thì năng lượng giảm như XP. Nếu đã lỡ dùng rồi thì hiện 0, không lấy lại thứ gì trên đảo, và việc xong sau đó bù phần thiếu trước.
- Cùng một việc vẫn cho đủ XP, làm đầy Gift jar và cho năng lượng. Ba thứ không trừ nhau.

### 3.2. Thám hiểm

Chọn một vùng, chọn một tới ba thú lớn, chọn độ dài. Khả năng gặp đồ lạ trong bảng là của Đồng Lá Non; vùng xa thì khó gặp hơn, theo cột "Đồ lạ" ở mục 5.1.

| Chuyến | Thời gian | Năng lượng | Xu | Gặp đồ lạ | Gặp trứng |
|---|---|---|---|---|---|
| Dạo | **30 phút** | **2** | **5** | **10%** | **2%** |
| Đi chơi | **3 giờ** | **5** | **15** | **30%** | **8%** |
| Đi xa | **8 giờ** | **8** | **26** | **50%** | **15%** |

- Chuyến dài lời hơn. Cố ý vậy, để cách chơi khôn nhất là ít mở game.
- Mỗi con có sở trường trùng với vùng đó thì thêm **10%** xu. Cộng hết các phần thêm rồi mới làm tròn lên một lần.
- Chuyến nào cũng có xu. Không con nào bị thương, lạc hay về tay không.
- **Đồ lạ** gặp được luôn là món chưa có. Vùng đã đủ món thì mỗi lần gặp đổi thành **8** xu.
- **Trứng** ưu tiên loài bạn chưa gặp.
- **Xui thì được bù, tính theo năng lượng đã bỏ ra, không theo số chuyến.** Tiêu đủ mức ở mục 5.1 trong một vùng mà chưa gặp đồ lạ thì chuyến sau chắc chắn có. Tiêu đủ **80** năng lượng, ở vùng nào cũng được, mà chưa có trứng thì cũng vậy.
- Đội về rồi thì đứng đợi ở cổng, bao lâu cũng được.
- Bắt đầu có **1** đội. Mở Rừng Đèn Lồng thì có đội thứ hai, để đi hai vùng cùng lúc.

### 3.3. Ấp và lớn

- Đặt một trứng vào ổ tốn **8** năng lượng, **12** giờ sau nở. Riêng quả đầu tiên nở ngay.
- Con non ăn **8** lần, mỗi lần 1 năng lượng, thì thành thú lớn. Cho ăn lúc nào cũng được. Không cho ăn thì nó cứ là con non, vẫn vui.
- Thú lớn mới đi thám hiểm và ghép đôi được. Không con nào già đi hay chết.
- Bắt đầu có **1** ổ. Ghép đôi lần đầu thì có ổ thứ hai.
- Trên đảo hiện tối đa **12** con do bạn chọn. Số còn lại ở Rừng Sau Nhà, chứa bao nhiêu cũng được, gọi ra lúc nào cũng được.

### 3.4. Gen

Mỗi con có bốn ô: **màu, hoa văn, chỏm đầu, đuôi**. Mỗi ô chứa hai gen: một gen hiện ra ngoài, một gen ẩn.

- Con nhận một gen từ cha và một gen từ mẹ, bốc ngẫu nhiên, riêng từng ô.
- Trong hai gen, gen **đứng trước** trong bảng ở mục 5.3 thì hiện ra. Gen đứng sau thì ẩn. Vì vậy nét hiếm cần đủ một đôi mới hiện.
- Trước khi ấp, game nói sẵn khả năng bằng lời: "Hoa văn Sao: 1 trên 4". Không bắt người chơi tự tính.
- Trứng tìm được ở một vùng: mỗi gen có **60%** là gen riêng của vùng đó, còn lại là gen của Đồng Lá Non.

Ví dụ: hai con đều trông Trơn nhưng đều ẩn gen Sao. Ghép với nhau thì một trên bốn con ra hoa văn Sao.

### 3.5. Ghép đôi

- Hai thú lớn bất kỳ đều ghép được, khác loài cũng được. Con mang loài của cha hoặc mẹ, mỗi bên một nửa. Nhờ vậy một nét hiếm đi được từ loài này sang loài khác.
- Cha mẹ không mất gì, ghép lại lúc nào cũng được.
- **Ghép đặc biệt:** vài cặp ra loài hoàn toàn mới nếu đủ điều kiện (mục 5.4). Đủ điều kiện thì **1 trên 3** ra loài mới; trượt bốn lần thì lần thứ năm chắc chắn ra. Sổ chỉ cho lời gợi, không cho công thức.
- **Nét lạ:** **2%** trứng ghép có thêm một nét lạ. Cha hoặc mẹ có nét lạ thì **1 trên 4** con được truyền.

### 3.6. Xu và cửa hàng

- **Có xu từ:** thám hiểm, và Hộp Level. Lên một Level thì được **50 + 10 × Level** xu: Level 2 được 70, Level 10 được 150. Cứ **5** Level thì được chọn thêm **1 trong 3** món trang trí chưa có. Chỉ tính những Level lên sau khi mở đảo. Quà mở đầu là **40** xu.
- **Tiêu xu vào:** đồ trang trí, đất, đường tới vùng mới, nhuộm đồ, đêm hội.
- **Cửa hàng** bán mọi món đã mở khóa, giá không đổi, mua bao nhiêu cái cũng được. Trả lại thì nhận đúng số xu đã trả.
- **Sạp mỗi ngày** có **3** món giảm **25%**, đổi lúc 4 giờ sáng. Sạp chỉ bán món bạn chưa từng mua. Bấm "Giữ lại" thì một món ở nguyên đó cho tới khi bạn mua. Lỡ món nào cũng gặp lại sau.
- **Nhuộm đồ:** đổi màu một món, **20** xu một lần. Về màu gốc thì miễn phí.
- **Đêm hội:** **100** xu cho một tối cả đảo quây quanh bếp lửa. Sổ giữ lại tấm ảnh với những con có mặt. Mở lúc nào cũng được, bao nhiêu lần cũng được.

### 3.7. Đảo, góc và khách

- Đảo có **2** ô đất lúc đầu. Tám ô sau có giá **200, 300, 450, 700, 1.000, 1.400, 1.900, 2.500** xu. Đồ đặt đâu cũng được, dời thoải mái.
- **Góc:** ba món hợp nhau trên cùng một ô đất thì thành một góc có tên. Sáng hôm sau có khách ghé, để lại một bưu thiếp.
- Khách không ở lại và không nuôi được. Lâu lâu họ quay lại chơi nếu góc vẫn còn.

### 3.8. Thân, tính và sổ

- **Thân:** mỗi chuyến đi về, con đó thân với bạn thêm một chút. Một loài có con đi đủ **3, 10, 25** chuyến thì mở chuyện nhỏ thứ nhất, thứ hai, thứ ba của loài.
- **Tính:** mỗi con có một tính bốc ngẫu nhiên, không di truyền (mục 5.5). Tính đổi cách nó đi đứng và cho một lợi nhỏ.
- **Vuốt ve** lúc nào cũng được, không tốn gì, không cho gì. Chỉ để vui.
- **Cuốn sổ** ghi mọi thứ đã gặp, chia thành trang. Trang chưa gặp gì thì chưa hiện, nên người chơi không bị ngợp. Đầy một trang thì được một con dấu và một nền sổ mới, không có xu.

### 3.9. Không phạt, và không kéo khỏi việc

- Thú không đói, không buồn, không giận, không bỏ đi. Nghỉ ba tháng rồi mở lại thì mọi thứ y nguyên, Zét chỉ nói "Chào bạn".
- Game không gửi thông báo, không có chấm đỏ, mặc định không có tiếng.
- Không có quà điểm danh, không có nhiệm vụ mỗi ngày, không có gì hết hạn.
- **Mỗi lần chơi tự hết sau một tới ba phút:** cử hết đội, ấp hết ổ, dùng hết năng lượng thì chỉ còn ngắm và sắp đồ. Zét nói "Đảo ổn rồi." và không nói gì về việc phải làm.
- Trò chơi nhỏ như Zét nhảy để chơi cho vui, không cho xu hay năng lượng.
- Trong app ngoài game, không chỗ nào hiện xu hay năng lượng. Thông báo xong việc vẫn chỉ nói XP.

### 3.10. Thành tích

- Thành tích chỉ tính từ việc thật, đếm lại từ Completion và những gì đã ghi, kể cả việc xong trước khi có game. Dữ liệu mẫu không tính.
- Mỗi thành tích mở một món **không mua được bằng xu**.
- Không có thành tích nào cần làm "liên tục", làm khuya, hay làm nhiều giờ trong một ngày.
- Có vài thành tích cho cách làm khác nhau, không chỉ cho làm nhiều.
- Bỏ tick khiến không còn đủ điều kiện thì thành tích đã nhận vẫn giữ.
- Mở đảo lần đầu mà đã đạt nhiều thành tích thì quà nằm đợi ở bến, người chơi mở từng món khi muốn.

### 3.11. Nền kinh tế

**Hai thứ tiền, hai việc khác nhau**

| | Năng lượng | Xu |
|---|---|---|
| Từ đâu | Việc thật và Habit | Thám hiểm, khoảng ba phần tư; Hộp Level, khoảng một phần tư |
| Dùng cho | Những gì sống: ấp, ăn, đi | Hòn đảo: đồ, đất, đường tới vùng mới |
| Đổi qua lại | Thành xu, qua thám hiểm | Không đổi ngược thành năng lượng |

Mọi đồng xu đều truy ngược về việc thật. Ngồi chơi lâu hơn không ra thêm xu nào.

**Luật giữ cho kinh tế không hỏng**

1. **Không có món mua phí tiền.** Bản nháp đầu bán thêm đội và ổ ấp với giá 3.350 xu. Mô phỏng cho thấy có hay không thì số chuyến và số trứng gần như bằng nhau, vì cái thiếu là năng lượng. Nên đội 2 và ổ 2 được cho sẵn, các món còn lại bỏ.
2. **Chơi ít lần mà lời hơn chơi nhiều lần.** Tính trên mỗi năng lượng, chuyến dài luôn bằng hoặc hơn chuyến ngắn, ở mọi vùng và mọi cách ghép đội. Thêm lợi nhỏ nào mới cũng phải là phần trăm, không cộng số cố định, vì cộng cố định làm chuyến ngắn lời nhất.
3. **Tiêu xu kiểu nào cũng không kẹt.** Rừng Đèn Lồng mở miễn phí. Hai vùng sau cần xu, nhưng người chỉ mua đồ rẻ trước vẫn mở được, chỉ là muộn hơn.
4. **Lúc nào cũng có thứ để tiêu.** Mua hết rồi thì vẫn còn nhuộm đồ và đêm hội.
5. **Giá đi theo lúc gặp món.** Món ở vùng sau đắt hơn, vì lúc đó đã có nhiều xu hơn.

**Một ngày ở nhịp vừa** được trung bình khoảng 17 năng lượng, tính cả cuối tuần. Chia đều thì đủ một chuyến Đi xa và nửa con thú. Xu được khoảng 50.

| Tiêu xu ở Gói 1 | Tổng |
|---|---|
| 36 món trong cửa hàng | 8.390 |
| 8 ô đất | 8.450 |
| Đường tới hai vùng sau | 1.800 |
| **Cộng** | **18.640** |
| Nhuộm đồ, đêm hội | Không có điểm dừng |

## 4. Mở dần cho người chơi

Luật thì nhiều, nhưng mỗi lúc chỉ gặp một thứ mới.

| Khi nào | Mở ra |
|---|---|
| Phút đầu | Hai trứng: Rùa Rêu và Thỏ Lá. Chọn một quả, nó nở ngay |
| Con đầu tiên nở | Cho ăn, vuốt ve. Năng lượng mở đầu đủ nuôi nó lớn luôn |
| Con đầu tiên lớn | Thám hiểm Đồng Lá Non |
| Gửi chuyến đầu tiên | Cửa hàng, với tám món rẻ nhất. Xu mở đầu đủ mua Bụi cỏ mềm |
| Có hai thú lớn | Ghép đôi, ổ thứ hai. Lúc này chỉ hiện nét bên ngoài |
| Trứng ghép đầu tiên nở | Xem được gen ẩn, và khả năng trước khi ấp |
| Mua ô đất đầu tiên | Các món còn lại trong cửa hàng, góc và khách ghé |
| Mở Rừng Đèn Lồng | Đội thứ hai, lời gợi về ghép đặc biệt, Sạp mỗi ngày |

Nhờ vậy lần mở đầu tiên đi trọn một vòng trong vài phút: nở, ăn, lớn, đi, mua.

## 5. Nội dung Gói 1: Đảo Nhỏ

Cột **Mã** dùng cho code. Mã đã vào app thì không đổi và không dùng lại cho món khác.

### 5.1. Vùng

*Tình trạng: nháp*

Tìm đủ đồ lạ ở vùng trước thì thấy đường sang vùng sau, và Zét nói còn thiếu bao nhiêu xu. "Bù sau" là số năng lượng tiêu trong vùng mà chưa gặp đồ lạ thì chuyến sau chắc chắn có.

| Mã | Vùng | Thấy đường khi | Giá | Đồ lạ | Bù sau | Điều riêng của vùng |
|---|---|---|---|---|---|---|
| `dong-la-non` | Đồng Lá Non | Có sẵn | 0 | Như bảng ở 3.2 | **32** | Không có gì lạ. Chỗ để học chơi |
| `rung-den-long` | Rừng Đèn Lồng | Đủ **4** đồ lạ ở Đồng Lá Non | 0 | Nhân **0,8** | **40** | Đội xuất phát sau 18 giờ thì gặp loài ban đêm |
| `bai-thuy-trieu` | Bãi Thủy Triều | Đủ 6 đồ lạ ở Rừng Đèn Lồng | **600** xu | Nhân **0,65** | **48** | Ngày chẵn nước lên, ngày lẻ nước xuống. Mỗi lúc một bộ đồ lạ |
| `dinh-may-ngu` | Đỉnh Mây Ngủ | Đủ 6 đồ lạ ở Bãi Thủy Triều | **1.200** xu | Nhân **0,5** | **64** | Chỉ nhận chuyến Đi xa |

### 5.2. Loài

*Tình trạng: nháp. Rùa Rêu và Thỏ Lá: đã duyệt*

| Mã | Loài | Trông thế nào | Tìm ở đâu | Sở trường |
|---|---|---|---|---|
| `rua-reu` | Rùa Rêu | Mai phủ rêu, đi chậm, hay ngủ gật | Có sẵn, Đồng Lá Non | Đồng Lá Non |
| `tho-la` | Thỏ Lá | Tai như hai chiếc lá, nghe gì cũng vểnh lên | Có sẵn, Đồng Lá Non | Đồng Lá Non |
| `cu-den` | Cú Đèn | Tròn vo, bụng sáng như đèn ngủ | Rừng Đèn Lồng | Rừng Đèn Lồng |
| `cao-tro` | Cáo Tro | Chân lấm tro, thích giấu đồ | Rừng Đèn Lồng | Rừng Đèn Lồng |
| `tac-ke-hoa` | Tắc Kè Hoa | Nghĩ là mình đang tàng hình | Rừng Đèn Lồng, ban đêm | Rừng Đèn Lồng |
| `rai-ca-song` | Rái Cá Sóng | Luôn ôm một viên sỏi yêu thích | Bãi Thủy Triều | Bãi Thủy Triều |
| `meo-may` | Mèo Mây | Mềm tới mức hơi bay lên khi vui | Đỉnh Mây Ngủ | Đỉnh Mây Ngủ |
| `de-suong` | Dê Sương | Râu đọng sương, đứng chỗ nào cũng vững | Đỉnh Mây Ngủ | Đỉnh Mây Ngủ |
| `rua-den` | Rùa Đèn | Mai là một chiếc đèn lồng | Ghép đặc biệt | Rừng Đèn Lồng |
| `cao-bien` | Cáo Biển | Đuôi ướt không bao giờ khô | Ghép đặc biệt | Bãi Thủy Triều |
| `tho-trang` | Thỏ Trăng | Đổi dáng nhẹ theo trăng ngoài đời | Ghép đặc biệt | Đỉnh Mây Ngủ |
| `sao-la-suong` | Sao La Sương | Hai sừng dài, rất nhát, đi không tiếng động | Ghép đặc biệt | Mọi vùng |

### 5.3. Gen

*Tình trạng: nháp*

Đứng trên thì hiện, đứng dưới thì ẩn. Trống nghĩa là vùng đó không có thêm gen loại này.

| Vùng | Màu | Hoa văn | Chỏm đầu | Đuôi |
|---|---|---|---|---|
| Đồng Lá Non | Nâu đất `nau-dat`, Kem `kem`, Xám tro `xam-tro` | Trơn `tron`, Đốm `dom` | Không `khong`, Mầm cây `mam-cay` | Tròn `duoi-tron` |
| Rừng Đèn Lồng | Cam lá `cam-la`, Vàng đèn `vang-den` | Vằn `van`, Mảng `mang` | Sừng non `sung-non` | Dài `duoi-dai`, Xù `duoi-xu` |
| Bãi Thủy Triều | Xanh rong `xanh-rong`, Xanh sóng `xanh-song` | Viền lưng `vien-lung`, Đi tất `di-tat` | Vây `vay` | Quạt `duoi-quat` |
| Đỉnh Mây Ngủ | Hồng bình minh `hong-binh-minh`, Tím khói `tim-khoi`, Trắng tuyết `trang-tuyet` | Sao `sao`, Mây cuộn `may-cuon` | Chỏm lông `chom-long`, Lông vũ `long-vu` | Cuộn `duoi-cuon` |

**Nét lạ** không theo luật trên, mỗi con có nhiều nhất một nét:

| Mã | Nét lạ | Trông thế nào |
|---|---|---|
| `ma-hong` | Má hồng | Hai má ửng lên khi được vuốt |
| `mat-hai-mau` | Mắt hai màu | Mỗi mắt một màu |
| `sang-dem` | Sáng đêm | Sáng nhẹ sau 18 giờ |
| `lap-lanh` | Lấp lánh | Thỉnh thoảng lóe một đốm sáng |
| `bong-bay-mau` | Bóng bảy màu | Cái bóng dưới chân có bảy màu |
| `dau-chan-hoa` | Dấu chân hoa | Đi tới đâu hoa mọc tới đó, rồi tan |

### 5.4. Ghép đặc biệt

*Tình trạng: nháp*

| Ra loài | Cha mẹ | Điều kiện | Lời gợi trong sổ |
|---|---|---|---|
| Rùa Đèn | Rùa Rêu và Cú Đèn | Trên đảo có Đèn đá | "Một cái mai, một ngọn đèn. Còn thiếu ánh sáng bằng đá." |
| Cáo Biển | Cáo Tro và Rái Cá Sóng | Trên đảo có Ao nhỏ hoặc Hồ nước mặn | "Nó lấm tro, nhưng cứ nhìn mãi xuống nước." |
| Thỏ Trăng | Thỏ Lá và Mèo Mây | Đặt trứng từ 18 giờ tới 4 giờ sáng | "Có những quả trứng chỉ nghe lời ban đêm." |
| Sao La Sương | Dê Sương và Thỏ Lá | Trên đảo có Bụi tre và Suối đá | "Nó chỉ tới nơi có tre và tiếng suối." |

### 5.5. Tính

*Tình trạng: nháp*

| Mã | Tính | Hay làm gì | Lợi nhỏ |
|---|---|---|---|
| `to-mo` | Tò mò | Ngửi mọi món đồ mới | Khả năng gặp đồ lạ nhân **1,2** |
| `ham-an` | Ham ăn | Ngồi cạnh bát | Lớn sau **7** lần ăn thay vì 8 |
| `nhanh-chan` | Nhanh chân | Chạy vòng quanh đảo | Chuyến đi ngắn hơn **10%** |
| `nghich` | Nghịch | Đẩy đồ xuống nước | Thêm **10%** xu mỗi chuyến |
| `mo-mang` | Mơ màng | Nhìn trời | Thân nhanh hơn: ba chuyến tính thành bốn |
| `nhat` | Nhát | Nấp sau cây | Khách quen quay lại thường hơn |

Lợi cùng loại trong một đội chỉ tính một lần.

### 5.6. Đồ lạ

*Tình trạng: nháp. Sáu món của Đồng Lá Non: đã duyệt*

Mỗi món nằm trong sổ, kèm một câu.

| Vùng | Mã | Món | Câu trong sổ |
|---|---|---|---|
| Đồng Lá Non | `co-bon-la` | Cỏ bốn lá | Thỏ Lá bảo nó từng thấy cỏ năm lá. Không ai tin. |
| | `soi-hinh-tim` | Sỏi hình tim | Nhìn nghiêng thì giống củ khoai. |
| | `long-vu-lac` | Lông vũ lạc | Chủ của nó chắc đang bay hơi lệch. |
| | `qua-soi-rong` | Quả sồi rỗng | Bên trong có một chiếc giường rất nhỏ. |
| | `cuc-ao-xanh` | Cúc áo xanh | Áo của ai mà to thế này? |
| | `chong-chong-gay` | Chong chóng gãy | Vẫn quay, chỉ là quay theo ý nó. |
| Rừng Đèn Lồng | `dom-dom-ngu` | Đom đóm ngủ | Nó tắt đèn rồi, nói khẽ thôi. |
| | `la-phat-sang` | Lá phát sáng | Đọc sách được, nếu sách rất ngắn. |
| | `chia-khoa-ri` | Chìa khóa rỉ | Chưa tìm ra ổ khóa. |
| | `mat-na-giay` | Mặt nạ giấy | Cáo Tro nhận là của nó. Chắc nó nói dối. |
| | `chuong-dong` | Chuông đồng nhỏ | Kêu một tiếng, cả rừng im. |
| | `nua-ban-do` | Nửa tấm bản đồ | Đường đi dừng đúng chỗ rách. |
| Bãi Thủy Triều, nước lên | `chai-co-thu` | Chai có thư | "Ai nhặt được thì cho tôi hỏi bây giờ là mấy giờ." |
| | `ngoc-trai-lech` | Ngọc trai lệch | Không tròn, nên không ai giống nó. |
| | `ve-tau-cu` | Vé tàu cũ | Một chiều. Ga cuối bị nhòe. |
| Bãi Thủy Triều, nước xuống | `oc-hat` | Ốc hát | Chỉ biết một bài. |
| | `san-ho-trang` | San hô trắng | Nhẹ như bánh quy. |
| | `la-ban-sai` | La bàn chỉ sai | Luôn chỉ về phía đồ ăn. |
| Đỉnh Mây Ngủ | `may-kho` | Mẩu mây khô | Thả vào nước thì nở ra. |
| | `manh-sao-roi` | Mảnh sao rơi | Vẫn còn ấm. |
| | `gang-tay-len` | Găng tay len | Có bốn ngón. Hay là tất? |
| | `nua-ban-do-kia` | Nửa bản đồ còn lại | Ghép lại thì thấy một cái hang. |
| | `chuong-bang` | Chuông băng | Kêu rất nhỏ, và chỉ kêu một mùa. |
| | `kinh-mo-suong` | Kính mờ sương | Đeo vào thì cái gì cũng đẹp hơn một chút. |

Hai nửa bản đồ là cửa vào Gói 2.

### 5.7. Cửa hàng

*Tình trạng: nháp. Tám món rẻ nhất, từ 40 tới 110 xu, trong nhóm Cây, Nước và đá, Chỗ nghỉ, Đồ chơi: đã duyệt*

| Nhóm | Mã | Món | Xu | Bán từ khi |
|---|---|---|---|---|
| Cây | `bui-co` | Bụi cỏ mềm | 40 | Đầu |
| | `khom-hoa` | Khóm hoa dại | 60 | Đầu |
| | `cay-tao` | Cây táo lùn | 90 | Đầu |
| | `bui-tre` | Bụi tre | 160 | Đầu |
| | `cay-lieu` | Cây liễu rủ | 220 | Đầu |
| | `nam-den` | Nấm đèn | 140 | Rừng Đèn Lồng |
| | `goc-cay-rong` | Gốc cây rỗng | 180 | Rừng Đèn Lồng |
| | `cay-dua` | Cây dừa nghiêng | 260 | Bãi Thủy Triều |
| | `thong-tuyet` | Cây thông phủ tuyết | 320 | Đỉnh Mây Ngủ |
| Nước và đá | `da-phang` | Đá phẳng | 50 | Đầu |
| | `cau-go` | Cầu gỗ | 180 | Đầu |
| | `ao-nho` | Ao nhỏ | 200 | Đầu |
| | `suoi-da` | Suối đá | 300 | Rừng Đèn Lồng |
| | `vo-oc` | Vỏ ốc lớn | 240 | Bãi Thủy Triều |
| | `ho-nuoc-man` | Hồ nước mặn | 380 | Bãi Thủy Triều |
| | `tang-bang` | Tảng băng | 340 | Đỉnh Mây Ngủ |
| Chỗ nghỉ | `dem-rom` | Đệm rơm | 70 | Đầu |
| | `ghe-go` | Ghế gỗ | 80 | Đầu |
| | `tham-da-ngoai` | Thảm dã ngoại | 110 | Đầu |
| | `vong` | Cái võng | 150 | Đầu |
| | `chong-tre` | Chõng tre | 170 | Đầu |
| | `dem-may` | Đệm mây | 360 | Đỉnh Mây Ngủ |
| Đèn | `den-long-giay` | Đèn lồng giấy | 120 | Đầu |
| | `day-den` | Dây đèn | 190 | Đầu |
| | `den-da` | Đèn đá | 210 | Rừng Đèn Lồng |
| | `hai-dang` | Hải đăng nhỏ | 480 | Bãi Thủy Triều |
| | `den-sao` | Đèn sao | 420 | Đỉnh Mây Ngủ |
| Đồ chơi | `thuyen-giay` | Thuyền giấy | 100 | Đầu |
| | `dieu-giay` | Diều giấy | 130 | Đầu |
| | `chuong-gio` | Chuông gió | 160 | Đầu |
| | `bap-benh` | Bập bênh | 200 | Đầu |
| | `xich-du` | Xích đu | 230 | Đầu |
| | `kinh-ngam-sao` | Kính ngắm sao | 520 | Đỉnh Mây Ngủ |
| Nhà | `leu-vai` | Lều vải | 280 | Đầu |
| | `nha-tren-cay` | Nhà trên cây | 600 | Rừng Đèn Lồng |
| | `choi-bien` | Chòi ngắm biển | 650 | Bãi Thủy Triều |

### 5.8. Góc và khách

*Tình trạng: nháp*

| Mã | Góc | Ba món | Khách ghé | Lời gợi trong sổ |
|---|---|---|---|---|
| `goc-da-ngoai` | Góc dã ngoại | Thảm dã ngoại, Cây táo lùn, Khóm hoa dại | Nhím Bán Táo | "Có người ngửi thấy mùi táo từ xa." |
| `goc-ngu-trua` | Góc ngủ trưa | Cái võng, Bụi tre, Chuông gió | Gấu Ngái Ngủ | "Gió, tre, và một chỗ để đung đưa." |
| `goc-ao` | Góc ao | Ao nhỏ, Đá phẳng, Cầu gỗ | Cụ Cóc | "Cụ chỉ ngồi ở nơi soi được bóng mình." |
| `goc-dem-hoi` | Góc đêm hội | Đèn lồng giấy, Dây đèn, Chõng tre | Đoàn Đom Đóm | "Họ tới khi có đủ đèn và một chỗ ngồi chung." |
| `goc-choi` | Góc chơi | Xích đu, Bập bênh, Diều giấy | Ba Anh Em Sóc | "Ba đứa, nên cần ba thứ để khỏi giành." |
| `goc-rung-sau` | Góc rừng sâu | Nấm đèn, Gốc cây rỗng, Đèn đá | Nhện Thợ May | "Cô ấy may đồ trong gốc cây, dưới hai ngọn đèn." |
| `goc-bien` | Góc biển | Cây dừa nghiêng, Vỏ ốc lớn, Hải đăng nhỏ | Thuyền Trưởng Cua | "Tàu chỉ cập bến khi thấy đèn." |
| `goc-ngam-sao` | Góc ngắm sao | Cây thông phủ tuyết, Đèn sao, Kính ngắm sao | Ngỗng Đưa Thư | "Bay đêm thì phải có người chỉ đường." |

### 5.9. Thành tích

*Tình trạng: nháp*

**Đồ đeo** là món nhỏ đeo lên cổ con nào cũng được. **Trứng nét lạ** là trứng một loài bạn đã có, chắc chắn mang nét đó.

| Mã | Thành tích | Cần gì | Mở ra |
|---|---|---|---|
| `viec-dau` | Việc đầu tiên | Xong 1 Task | Đồ đeo: Khăn đỏ |
| `habit-dau` | Ngày đầu tiên | Ghi 1 Habit | Đồ đeo: Vòng lá |
| `du-ba-pick` | Đúng ba việc | Xong cả 3 Pick của một ngày | Trang trí: Bảng ba vạch |
| `gio-10` | Mười giờ | Tổng 400 XP | Đồ đeo: Nơ vàng |
| `gio-50` | Năm mươi giờ | Tổng 2.000 XP | Trứng nét lạ: Má hồng |
| `gio-200` | Hai trăm giờ | Tổng 8.000 XP | Trang trí: Cối xay gió |
| `gio-500` | Năm trăm giờ | Tổng 20.000 XP | Trứng nét lạ: Lấp lánh |
| `gio-1000` | Một nghìn giờ | Tổng 40.000 XP | Trang trí: Tượng Zét |
| `ca-ngay` | Trọn một ngày | Xong 1 việc cả ngày | Trang trí: Bếp lửa |
| `viec-lon-10` | Mười việc lớn | Xong 10 việc từ nửa ngày trở lên | Trứng nét lạ: Mắt hai màu |
| `viec-lon-50` | Năm mươi việc lớn | Xong 50 việc từ nửa ngày trở lên | Trang trí: Cổng đá |
| `du-loai` | Đủ cỡ | Trong 7 ngày, xong đủ bốn mức Effort | Đồ đeo: Khăn bốn màu |
| `habit-10` | Mười ngày | Một Habit có 10 ngày làm | Trang trí: Chậu cây con |
| `habit-30` | Ba mươi ngày | Một Habit có 30 ngày làm | Trang trí: Cây đã lớn |
| `habit-100` | Một trăm ngày | Một Habit có 100 ngày làm | Trứng nét lạ: Dấu chân hoa |
| `habit-365` | Một năm | Một Habit có 365 ngày làm | Trang trí: Cây cổ thụ |
| `thanh-nep` | Không cần nghĩ | Có Settled habit đầu tiên | Đồ đeo: Mũ rơm |
| `project-1` | Khép lại | Khép 1 Project | Trang trí: Kệ kỷ vật |
| `project-5` | Người làm xong | Khép 5 Project | Trứng nét lạ: Bóng bảy màu |
| `don-10` | Nhẹ tay | Quyết xong 10 Cold task, chọn cách nào cũng tính | Trang trí: Chổi tre |
| `nhin-lai-4` | Nhìn lại | Xong 4 Weekly review | Trang trí: Gương nước |
| `tro-lai` | Mừng bạn về | Xong một việc sau ít nhất 3 ngày trọn nghỉ | Trang trí: Đèn đợi ở bến |
| `hu-dau` | Hứa là làm | Nhận món đầu tiên từ Gift jar | Đồ đeo: Hộp quà nhỏ |
| `level-10` | Level 10 | Tới Level 10 | Trứng nét lạ: Sáng đêm |

### 5.10. Chuyện nhỏ

*Tình trạng: nháp, mới có ý chính. Viết đủ sau khi ý được duyệt, mỗi chuyện 3 tới 5 câu.*

| Loài | Chuyện 1 | Chuyện 2 | Chuyện 3 |
|---|---|---|---|
| Rùa Rêu | Rêu trên mai có một bông hoa, nó không biết | Nó đi cả ngày để tới gốc cây bên kia đảo | Ở gốc cây có con rùa khác cũng đang đi về phía nó |
| Thỏ Lá | Mùa thu, một bên tai đổi màu | Nó giấu tai vì sợ rụng | Tai không rụng, chỉ đổi màu rồi xanh lại |
| Cú Đèn | Nó sợ bóng tối | Nó bật bụng sáng để ngủ, cả đảo ngủ theo | Một đêm bụng tắt, mọi con thắp đèn cho nó |
| Cáo Tro | Đồ trong đảo biến mất từng món | Tìm thấy kho giấu của nó, xếp rất gọn | Mỗi món có ghi tên người nó định tặng |
| Tắc Kè Hoa | Nó đứng giữa sân, tin là không ai thấy | Mọi con giả vờ không thấy | Nó biết từ đầu, và thích trò này |
| Rái Cá Sóng | Nó đánh rơi viên sỏi yêu thích | Cả đảo mang sỏi tới, không viên nào đúng | Nó giữ hết, và giờ có rất nhiều viên yêu thích |
| Mèo Mây | Nó vui quá nên bay lên, không xuống được | Phải kể chuyện buồn để nó hạ xuống | Không ai nỡ kể, nên họ buộc một sợi dây |
| Dê Sương | Nó đứng trên mọi thứ cao nhất | Nó không chịu nói vì sao | Nó đang canh cho cả đảo ngủ |
| Rùa Đèn | Ánh đèn trên mai có hình các con vật | Hình đó là những ai từng ngồi cạnh nó | Có một hình là bạn |
| Cáo Biển | Nó viết thư bỏ vào chai | Không ai trả lời | Chai trôi một vòng rồi quay về, nó tự trả lời mình |
| Thỏ Trăng | Đêm trăng tròn nó không ngủ | Nó đang đếm xem trăng có thiếu miếng nào không | Nó giữ miếng thiếu, và trả lại mỗi tháng |
| Sao La Sương | Chỉ thấy dấu chân, không thấy nó | Nó để lại lá tre trước cửa từng nhà | Một sáng nó ngồi đó, chờ bạn dậy |

## 6. Gói 1 chơi được bao lâu

Số này từ một mô phỏng: 30 lượt chơi ảo dài 3 năm cho mỗi nhịp làm việc, mỗi ngày mở đảo bốn lần. Số trong bảng là giá trị đứng giữa. Người chơi ảo chia đều năng lượng cho thám hiểm và nuôi thú, thấy đường mới thì để dành xu, còn lại mua món rẻ nhất trước. Hãy đọc nó như ước lượng về nhịp, không phải lời hứa về độ vui.

| Mốc, tính bằng ngày | Nhịp nhẹ, 10 năng lượng một ngày thường | Nhịp vừa, 22 | Nhịp nặng, 34 |
|---|---|---|---|
| Mở Rừng Đèn Lồng | 11 | 6 | 4 |
| Mở Bãi Thủy Triều | 73 | 32 | 22 |
| Mở Đỉnh Mây Ngủ | 150 | 68 | 45 |
| Đủ 24 đồ lạ | 190 | 93 | 59 |
| Gặp đủ 12 loài | 240 | 114 | 72 |
| Thấy đủ 8 hoa văn | 314 | 150 | 95 |
| Thấy đủ 10 màu | 801 | 303 | 228 |
| Mua hết mọi thứ | 647 | 303 | 191 |
| Lấp nửa trang "loài nhân hoa văn", 48 trên 96 ô | 460 | 207 | 131 |
| Xu có được sau một năm | 8.800 | 19.100 | 30.300 |

- Nhịp vừa ứng với khoảng 5,5 giờ Task mỗi ngày, cùng con số đang dùng trong development note.
- **Vùng, loài và đồ lạ cạn sau khoảng bốn tháng ở nhịp vừa.** Vì vậy cần một gói mới cỡ mỗi **ba** tháng. Nếu lâu không có gói mới thì phần ghép gen vẫn còn chỗ chơi.
- Trang "loài nhân hoa văn" có 96 ô. Ở nhịp vừa, người chơi ảo lấp được khoảng 68 ô sau một năm, và ở cả ba nhịp, quá nửa số lượt không lấp hết trong ba năm. Nếu chơi thật mà thấy bế tắc thì làm sớm Phấn gen (mục 8).
- Người chơi ảo chỉ mua đồ rẻ, không để dành cho đường, thì ở nhịp vừa mở Bãi Thủy Triều sau 81 ngày và Đỉnh Mây Ngủ sau 168 ngày. Chậm hơn, nhưng không kẹt.
- Nhịp nặng dư khoảng 14.500 xu sau một năm. Khi đó chỉ còn nhuộm đồ, đêm hội và gói mới để tiêu.
- Mô phỏng chưa tính nét lạ, tính, trứng ban đêm, thủy triều, khách, nhuộm đồ, đêm hội và quà từ thành tích.

## 7. Cách thêm nội dung

1. Chép một dòng có sẵn trong bảng, đổi mã và nội dung. Để tình trạng là `nháp`.
2. Người dùng đọc và đổi thành `đã duyệt`. AI soạn được nhiều, nhưng món nào cũng qua mắt người dùng trước khi vào app.
3. Vào app rồi thì đổi thành `trong app`.

**Luật để không làm hỏng đảo đang có**

- Mã không đổi, không dùng lại.
- Món người chơi đã có thì không lấy lại, không đổi thành món khác. Ngừng bán thì vẫn giữ trong tay họ.
- Gen mới chèn vào đâu trong thứ tự cũng được, miễn các gen cũ giữ nguyên thứ tự với nhau. Đổi thứ tự cũ là đổi dáng của thú đang sống.
- Giá chỉ được giảm, trừ món chưa ai mua.
- Loài mới dùng chung khung thân, để mọi hoa văn, chỏm và đuôi đều gắn vừa. Nhờ vậy một hình mới nhân lên khắp nơi.

**Một gói vừa đủ gồm:** 1 vùng có một điều riêng, 3 loài (2 tìm được, 1 ghép đặc biệt), 2 màu, 1 hoa văn, 1 chỏm hoặc đuôi, 6 đồ lạ, 8 món cửa hàng, 2 góc, 3 thành tích, 9 chuyện nhỏ. Tổng giá món mới, kể cả đường, nên bằng khoảng ba tháng xu ở nhịp vừa, tức cỡ **4.500**.

**Trước khi thêm món mới, soát bốn câu**

1. Món này có làm chuyến ngắn lời hơn chuyến dài không? Có thì sửa.
2. Bỏ món này đi thì người chơi có mất gì không? Nếu không mất gì mà lại tốn nhiều xu thì đó là món mua phí tiền.
3. Có cách mua rồi trả lại để lời không?
4. Có ai phải mở app đúng một ngày nào đó mới có được không? Có thì sửa.

**Mỗi gói thêm nhiều nhất một luật mới.** Game phức tạp lên theo thời gian, nhưng mỗi lúc chỉ có một thứ phải học.

## 8. Kho ý tưởng cho các gói sau

Chưa thiết kế, chỉ ghi lại để không quên.

| Gói | Vùng | Luật mới |
|---|---|---|
| 2 | Hang Tiếng Vọng, mở bằng hai nửa bản đồ | **Xưởng:** thám hiểm có thêm nguyên liệu để tự làm đồ. Có Phấn gen: chọn trước một gen sẽ truyền |
| 3 | Phố Trên Lưng Rùa | **Dân phố:** khách quen dọn tới ở, nhờ những việc nhỏ không có hạn |
| 4 | Vườn Gia Phả | **Dòng họ:** cây gia phả, đặt tên cho dòng, con đời thứ mười có dấu riêng |
| 5 | Biển Dưới Đáy Mây | **Thuyền:** đảo đi được, ghé các đảo nhỏ khác nhau |

- **Mùa:** Tết, hè, Trung thu, Giáng sinh. Đồ theo mùa ra nhiều hơn trong mùa, hết mùa vẫn gặp ở Sạp, và năm sau lại tới. Không có món nào "chỉ hôm nay".
- **Máy ảnh:** chụp đảo, dán vào sổ.
- **Trò chơi nhỏ trên đảo:** bắt lá rơi, xếp trứng, câu trăng. Chơi cho vui, không cho gì.
- **Thú trên điện thoại:** một con đứng ở màn hình chính.

## 9. Thứ tự dựng

Người dùng đã chốt thứ tự: ba luật nhắc Habit, Gift jar, thành tích, rồi tới game. Thành tích có trước game thì món mở được nằm đợi trên đảo.

| Bản | Có gì | Để biết điều gì |
|---|---|---|
| 0.1 | Năng lượng, hai loài đầu, ấp, cho ăn, vuốt; thám hiểm Đồng Lá Non với một đội và sáu đồ lạ, chưa có trứng; tám món cửa hàng; hai ô đất đầu | Có muốn liếc nhìn nó không? Nhịp cử đi, đón về có hợp ngày làm việc không? |
| 0.2 | Rừng Đèn Lồng, trứng tìm được, đội 2, Hộp Level cho chọn món | Có cái mới thì có háo hức hơn không? |
| 0.3 | Gen và ghép đôi, sổ | Vòng chính có cuốn không? |
| 0.4 | Góc và khách, các ô đất còn lại, Sạp mỗi ngày, nhuộm đồ, đêm hội, món mở từ thành tích | Xu có chỗ tiêu đáng không? |
| 0.5 | Hai vùng sau, ghép đặc biệt, chuyện nhỏ | Hết Gói 1 |

Bản 0.1 dùng hai tuần ở nhịp vừa thì được khoảng 1.100 tới 1.300 xu, đủ mua cả tám món (600) và hai ô đất đầu (500). Nhịp nhẹ được khoảng 420 tới 570. Phần dư để dành cho bản 0.2.

Mỗi bản dùng thật ít nhất **hai** tuần rồi mới làm bản sau. Nếu 0.3 không cuốn thì dừng lại sửa vòng chính, đừng thêm nội dung để che.

**Hỏi lại sau 4 và 10 tuần:** "Đảo có làm bạn xao nhãng không?" Máy tự đếm số lần mở và số phút trên đảo để người dùng xem cùng câu hỏi đó; số này chỉ nằm trên máy của họ.

## 10. Cho người viết code

**Dữ liệu phải lưu.** Theo [ADR 0002](adr/0002-sqlite-moi-may-gop-theo-tung-o.md): lưu sự việc, không lưu số dư. Năng lượng và xu đều tính lại được.

- Lúc mở đảo lần đầu.
- Trứng: từ đâu, cha mẹ nào, gen, tính, nét lạ, lúc đặt vào ổ. Gen là sự việc cố định của con đó, lưu lại chứ không bốc lại.
- Từng lần cho ăn.
- Từng chuyến: đội, vùng, độ dài, lúc đi, lúc nhận.
- Từng lần mua, trả lại, nhuộm, mở vùng, mở đêm hội; đồ đang đặt ở đâu; món đang giữ ở Sạp.
- Lựa chọn trong Hộp Level; thành tích đã nhận.
- Tên người chơi đặt cho thú.

**Hai Device cùng chơi lúc mất mạng**

- Kết quả chuyến đi và quả trứng tính từ mã của chính nó, nên máy nào tính cũng ra như nhau.
- Hai máy tiêu cùng một phần năng lượng hoặc xu thì giữ cả hai việc, số dư hiện 0, phần thiếu được bù bằng lần có thêm kế tiếp.

**Nội dung là dữ liệu, tách khỏi luật.** Thêm một loài hay một món đồ không được phải sửa luật. Cách đưa các bảng ở mục 5 vào code do Backend chọn. Con số ở mục 3 gom một chỗ trong `core`, như `rules.rs`.

**Ví dụ để viết test**

| Tình huống | Kết quả |
|---|---|
| Từ lúc mở đảo có 220 XP, chưa dùng gì | 42 năng lượng, gồm 20 quà mở đầu |
| Còn 3 năng lượng, bỏ tick một việc 1 tiếng | Hiện 0; xong tiếp một việc 1 tiếng thì hiện 3 |
| Cha Trơn ẩn Sao, mẹ Trơn ẩn Sao | Sao: 1 trên 4 |
| Cha Trơn ẩn Sao, mẹ hiện Sao | Sao: 1 trên 2 |
| Cha Trơn không ẩn gì, mẹ hiện Sao | Con nào cũng Trơn, đều ẩn Sao |
| Rùa Rêu ghép Thỏ Lá | Nửa ra Rùa Rêu, nửa ra Thỏ Lá |
| Rùa Rêu ghép Cú Đèn, không có Đèn đá | Chỉ ra Rùa Rêu hoặc Cú Đèn |
| Bốn chuyến Đi xa ở Đồng Lá Non (32 năng lượng) không gặp đồ lạ | Chuyến sau chắc chắn có |
| Bốn chuyến Dạo ở Đồng Lá Non (8 năng lượng) không gặp đồ lạ | Chuyến sau vẫn theo khả năng thường |
| Gặp đồ lạ ở vùng đã đủ sáu món | Thêm 8 xu |
| Đi xa, ba con đúng sở trường, một con Nghịch | 26 × 1,4 = 36,4, được 37 xu |
| Quả trứng đầu tiên | Nở ngay; quả thứ hai sau 12 giờ |
| Có 4 đồ lạ ở Đồng Lá Non | Rừng Đèn Lồng và đội thứ hai mở luôn, không tốn xu |
| Mua ở Sạp giá 75 xu rồi trả lại | Nhận 75 xu, và món đó không lên Sạp nữa |
| Đội về lúc 10 giờ, ba tháng sau mới mở | Túi còn nguyên |
| Một Habit có 100 ngày làm, rải trong hai năm | Có thành tích Một trăm ngày |
| Lên Level 10 | Hộp có 150 xu |

## 11. Còn để ngỏ

Không còn câu nào chặn bản 0.1. Các câu dưới đây hỏi sau:

1. **Trước bản 0.2:** duyệt Rừng Đèn Lồng, ba loài và sáu đồ lạ của vùng đó.
2. **Trước khi làm thành tích:** duyệt 24 thành tích ở mục 5.9, nhất là các điều kiện.
3. **Trước bản 0.5:** duyệt ý của 36 chuyện nhỏ, rồi mới viết đủ.
4. **Hình vẽ:** thú vẽ cùng kiểu với Zét. Thread Frontend trình vài phác thảo của Rùa Rêu và Thỏ Lá trước khi dựng.
