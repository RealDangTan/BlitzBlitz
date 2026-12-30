# Game nuôi thú: luật và nội dung

Viết ngày 24/12/2026 bởi thread Gamification, **viết lại ngày 26/12/2026** vì người dùng chơi bản 0.1 thấy chán và muốn kiểu Tamagotchi, ít nhất cũng phải như Pou.

- **Đã chốt với người dùng:** cách chơi ở mục 1, trong đó có hướng mới là chăm một con thú trong nhà của nó.
- **Đã duyệt:** luật ở mục 2 và hình của nhà thú (26/12/2026).
- **Đã có code:** bản 0.1, thành tích (mục 5.9), Sạp mỗi ngày và widget trong Shop (mục 3.6), và từ 26/12/2026 là cả mục 2 cùng nội dung ở 5.11 tới 5.18. Phần mới chờ build và test.
- **Còn là nháp:** các con số ở mục 2 (chạy thử bằng máy rồi, chưa ai chơi thật), và phần của các bản sau.

File này là nơi duy nhất quyết định trong game có gì. Muốn thêm, sửa hay bỏ nội dung thì sửa ở đây trước, code theo sau.

**Cách đọc**

- Mục 2 là vòng chính: chăm thú. Mục 3 là các luật còn lại: năng lượng, thám hiểm, gen, xu, đảo. Mục 5 là nội dung của Gói 1. Mục 7 là cách thêm nội dung mới. Mục 9 là làm gì trước.
- **Số in đậm** là mặc định để có chỗ bắt đầu, chưa ai duyệt từng số.
- Mỗi bảng nội dung có dòng *Tình trạng*: `nháp`, `đã duyệt` hoặc `trong app`. Món nào khác cả bảng thì ghi riêng ở món đó.
- Từ viết hoa có nghĩa như trong [GLOSSARY.md](../GLOSSARY.md).

## 1. Điều đã chốt với người dùng

**Chốt ngày 26/12/2026**

- Vòng chính là **chăm thú** kiểu Tamagotchi và Pou: vào nhà của thú, tự tay cho ăn, tắm, chơi, ru ngủ, vuốt ve.
- Thú biết đói, bẩn, buồn ngủ, nhưng **không bao giờ ốm, chết hay bỏ đi**. Câu "thú không đói, không buồn" của bản trước đã bỏ.
- Cách bạn chăm quyết định nó lớn thành dạng nào. Dạng nào cũng dễ thương, không có dạng xấu.
- Món thường luôn miễn phí, để ngày không làm việc nó vẫn no. Món ngon mới tốn năng lượng.
- Thứ tự làm: nhà của thú, rồi lớn theo cách chăm cùng trò chơi ngắn, rồi quần áo và nhại giọng. Rừng Đèn Lồng và ghép đôi lùi lại sau ba bản đó.

**Chốt từ trước, vẫn giữ**

- Làm nuôi thú, không làm RPG.
- Ghép đôi có gen ẩn (mục 3.4 và 3.5) là vòng dài, để chơi nhiều tháng. Trước ngày 26/12/2026 nó là vòng chính.
- Thú là các loài tưởng tượng mới. Zét trông đảo và mang năng lượng tới, không phải một con thú.
- Có xu và cửa hàng. Xu mua đồ cho đảo, widget và đồ làm đẹp của app, ở Shop trong Profile (người dùng duyệt ngày 25/12/2026). Xu không đổi ra quà thật, đó là việc của Gift jar.
- Làm Widget trên desktop trước, điện thoại sau. Từ 26/12/2026 điện thoại cũng chơi được: xem mục "Widget trên điện thoại" trong [context.md](context.md). Cả nhà, đảo, cửa hàng và sổ nằm trong Widget đó, ở Widget bar hoặc ghim ra desktop. Không thêm tab vào rail. Shop trong Profile bán cùng những món đó, cùng giá, cùng một ví.
- Thành tích chưa đạt vẫn hiện ở Main cùng điều kiện, không có phần trăm. Món nó mở ra thì để kín tới lúc đạt.
- Zét nhảy mặc định mở được lúc nào cũng được, không chỉ trong giờ nghỉ Pomodoro.
- Bản 0.1 có thám hiểm, và nội dung của bản đó đã duyệt (mục 9).
- Các con số kinh tế do thread Gamification tự cân, miễn là hợp lý (mục 3.11).
- Mỗi bản chỉ thêm một lớp, dùng thật hai tuần rồi mới thêm (mục 9).
- Việc thật và Habit là năng lượng duy nhất nuôi game. Chơi game không cho lại XP, thành tích hay phần nào của Gift jar.
- Không có thưởng hay phạt cho việc chơi. Game là chỗ giải trí ngắn lúc chờ.
- Không nối với Claude Code hay Codex để báo "AI xong rồi".
- Nội dung được thêm liên tục, phần lớn nhờ AI soạn, người dùng duyệt.

Chuyện còn lại nằm ở mục 11.

## 2. Chăm thú, vòng chính

### 2.1. Ý chính

Bạn làm việc thật. Việc thật ra năng lượng, năng lượng thành món ngon, thú ăn món ngon thì lớn. Mỗi ngày bạn ghé nhà nó vài lần, mỗi lần chừng một phút: cho ăn, chơi một chút, lau cho sạch, tối thì tắt đèn. Vài ngày sau nó lớn thành một dạng riêng, tùy bạn đã chăm nó thế nào. Lớn rồi thì nó ở lại với bạn, hoặc ra đảo đi thám hiểm và ghép đôi, nhường nhà cho con mới.

| Vòng | Bạn làm gì | Mong chờ gì |
|---|---|---|
| Một phút | Cho ăn, chơi, vuốt | Lần này nó làm trò gì? |
| Một ngày | Món nó thèm hôm nay, tắt đèn buổi tối | Mai nó có lớn thêm không? |
| Bốn ngày | Nuôi một con từ bé tới lớn | Nó ra dạng nào? |
| Vài tuần | Dạy trò, gom khoảnh khắc hiếm, mở vùng mới | Nó còn biết làm gì nữa? |
| Vài tháng | Ghép đôi, đưa nét hiếm từ loài này sang loài khác | Ra đúng con mình muốn |
| Một năm trở lên | Lấp cuốn sổ, giữ một dòng họ | Cuốn sổ của riêng mình |

**Không chết thì chăm để làm gì?** Một người chơi Pou hỏi đúng câu này, vì [Pou không chết](../reports/Cơ%20chế%20Pou.md). Game này trả lời bằng ba thứ: con thú lớn lên khác đi vì bạn (2.11), nó luôn còn trò bạn chưa thấy (2.9), và nó học được trò mới từ bạn (2.12).

### 2.2. Nhà của thú

- **Mỗi lúc một con ở nhà.** Chỉ con ở nhà mới có thanh no, thanh vui và cần chăm. Các con ngoài đảo tự chơi với nhau, không cần gì. Nhờ vậy có 1 hay 50 con thì mỗi ngày vẫn chừng đó việc.
- **Mời con khác vào** lúc nào cũng được. Con vừa ra đảo được giữ nguyên các thanh, lần sau vào thì tiếp từ đó.
- **Widget mở ra là thấy nhà.** Con thú to, chiếm khoảng hai phần ba chiều cao. Nút "Ra đảo" đưa ra hòn đảo; bấm một con trên đảo rồi "Mời vào nhà" thì quay lại.
- **Bốn phòng:** Bếp, Phòng chơi, Phòng tắm, Phòng ngủ. Mỗi lúc chỉ hiện một phòng, nên vừa cả khi widget hẹp 312px. Đổi phòng bằng hàng nút ở dưới (Bếp, Chơi, Tắm, Ngủ, Ra đảo) hoặc phím trái phải. Con thú tự đi theo sang.
- **Nút phòng cũng là thanh:** vòng 4 nấc quanh biểu tượng của phòng nào là thanh của phòng đó. Bếp là No, Chơi là Vui, Tắm là Sạch, Ngủ là Khỏe. Nhìn vòng nào vơi là biết bấm vào đâu, không cần thêm một hàng thanh riêng. Thanh còn 2 nấc trở xuống thì biểu tượng lắc nhẹ.
- **Ngoài đảo có căn nhà nhỏ,** con đang ở nhà đứng trong cửa. Bấm vào nhà là quay lại với nó.
- **Thu nhỏ** thì còn một thẻ con có mặt nó. Nhìn dáng là biết nó đang thèm gì, không có số và không có chấm đỏ.
- **Đi vắng:** con ở nhà vẫn đi thám hiểm được. Khi đó nhà trống, trên cửa có tờ giấy ghi lúc nào nó về. Mời con khác vào ở cũng được.

### 2.3. Bốn thanh

Mỗi thanh có **4 nấc**, vẽ thành vòng quanh nút phòng (2.2), liếc qua là hiểu. Bên trong là số từ 0 tới 100, mỗi nấc 25.

| Thanh | Vơi đi vì | Đầy lại nhờ |
|---|---|---|
| **No** | **7** mỗi giờ thức, **2** mỗi giờ ngủ | Món no **+25**, món ngon **+25**, đồ vặt **+5** |
| **Vui** | **4** mỗi giờ thức | Một lượt chơi **+30**, vuốt lâu **+15**, món ngon **+15**, đồ vặt **+10** |
| **Khỏe** | **3** mỗi giờ thức, **6** mỗi lượt chơi | Ngủ đêm **+12** mỗi giờ, ngủ trưa **+40** |
| **Sạch** | Chỉ vì có chuyện: ăn **4** mỗi miếng, chơi **12** mỗi lượt, thám hiểm về **40** | Tắm thì đầy lại |

- **Thanh không bao giờ xuống dưới một nấc.** Ở nấc cuối nó thèm lắm rồi, nhưng không yếu đi và không mất gì.
- **Còn 3 hay 4 nấc:** ổn. **Còn 2 nấc:** bắt đầu thèm. **Còn 1 nấc:** thèm lắm.
- **Sạch không tụt theo giờ.** Nó lấm vì vừa ăn, vừa chơi, vừa đi xa về, không phải vì bạn bỏ quên.
- **Các thanh không bao giờ tụt vì bạn chưa làm việc,** và không khóa thứ gì. Thú mệt vẫn chơi được, chỉ vừa chơi vừa ngáp.
- **Các thanh đứng yên khi:** đang trong lượt làm của Pomodoro, thú đi thám hiểm, thú ra đảo, hoặc bạn vắng quá một ngày (2.14).

Vì thanh nào cũng đầy lại nhờ một việc và vơi đi vì việc khác, bốn phòng tự nối nhau: chơi thì lấm và mệt, lấm thì tắm, mệt thì ngủ, dậy thì đói.

### 2.4. Bếp: cho ăn

**Động tác:** cầm món trên quầy kéo tới miệng, hoặc bấm vào món cho nó tự bay tới. Mặt quầy có ba ngăn: Món no, Đồ vặt, Món ngon. Đồ ăn tới gần thì nó há miệng và rướn theo. Thả ra thì nó nhai, vụn rơi, má phồng. Mỗi miếng khoảng một giây rưỡi.

| Loại | Giá | Để làm gì |
|---|---|---|
| **Món no** | Miễn phí, không bao giờ hết | Cho no |
| **Đồ vặt** | Miễn phí, không bao giờ hết | Cho vui, và làm nó tròn ra (2.11) |
| **Món ngon** | **1** năng lượng | Cho lớn. Một con ăn nhiều nhất **2** món ngon mỗi ngày |

- **No rồi thì thôi:** thanh No trên **90** thì nó ngậm miệng, quay mặt đi, xoa bụng. Đồ vặt thì lúc nào cũng nhận. Ăn nhiều không bị bệnh.
- **Ưa và chê:** mỗi con ưa một món và chê một món, bốc ngẫu nhiên lúc nở. Gặp món ưa thì nó nhảy cẫng. Gặp món chê thì nó nhè ra với cái mặt nhăn, món quay lại đĩa và không mất năng lượng. Đã biết rồi thì ghi vào trang của nó.
- **Ngán:** cho ăn một món **3** lần liền thì nó đẩy ra, nhìn sang món khác.
- **Món thèm hôm nay:** mỗi ngày nó thèm một món, hiện trong bong bóng nhỏ. Cho đúng món thì nó làm điệu riêng. Không cho thì thôi, mai nó thèm món khác, không ai nhắc lại.

### 2.5. Phòng chơi

- **Ném bóng:** cầm bóng quăng đi, mắt nó dán theo, nó chạy ra đội đầu hoặc tha về. Ném qua lại ba lần là một lượt chơi.
- **Trò chơi ngắn:** mỗi ván từ 10 tới 40 giây, chính con thú là nhân vật. Trò cần chút khéo tay bằng chuột, không chỉ may rủi. Danh sách ở mục 5.17.
- **Không trò nào có thua.** Hụt thì nó làm trò buồn cười rồi chạy tiếp. Có ghi kỷ lục, kèm tên con đã lập.
- **Trò chơi không cho xu, không cho năng lượng.** Chơi tới khi thanh Vui đầy thì chơi tiếp vẫn được, chỉ là không thêm gì.
- Zét nhảy cũng mở được từ đây. Nó vẫn nằm riêng trong Widget bar như cũ.

### 2.6. Phòng tắm

- **Tắm có ba bước:** cầm xà phòng chà tới khi nổi bọt khắp người, kéo vòi sen xả hết bọt, rồi nó tự rùng mình cho khô. Nước phải rơi trúng bọt thì bọt mới trôi. Cả lần tắm khoảng mười giây.
- **Vết lấm nhìn là biết từ đâu:** vụn bánh quanh miệng, bùn sau khi chơi, lá khô sau thám hiểm.
- **Ị:** cứ no bụng vài lần thì nó ngọ nguậy, rồi để lại một đống nhỏ ở góc phòng. Nhiều nhất **3** đống. Quét một đống thì đống đó thành phân bón, một bụi cây trên đảo nở hoa tới hôm sau. Để dồn thì chỉ là gom được nhiều hơn một lần, thú không sao.

### 2.7. Phòng ngủ

- **Thú ngủ theo giờ thật:** từ **23 giờ** tới **7 giờ**. Từ 21 giờ nó bắt đầu ngáp và dụi mắt.
- **Tắt đèn:** kéo sợi dây đèn. Từ 21 giờ thì nó ngủ luôn. Bạn không tắt thì tới 23 giờ nó tự tắt.
- **Tắt đèn lúc nó đang tỉnh** thì trong bóng tối còn hai con mắt mở to, nó cằn nhằn rồi tự với tay bật lại.
- **Ngủ trưa:** thanh Khỏe còn từ 2 nấc trở xuống thì tắt đèn ban ngày là nó ngủ **30** phút.
- **Bạn mở lúc nó đang ngủ** thì thấy nó ngủ. Vuốt nhẹ thì nó cựa mình cười. Bật đèn thì nó dậy chơi với bạn, mắt nhắm mắt mở, và không bị tính gì.

### 2.8. Chạm vào nó

Phòng nào cũng làm được, không tốn gì.

| Bạn làm | Nó làm |
|---|---|
| Đưa chuột qua | Mắt và đầu nhìn theo con trỏ |
| Vuốt chậm | Lim dim, nghiêng đầu vào tay, kêu rù rù nếu đang bật tiếng. Vuốt khoảng ba giây thì tính là một lần vuốt lâu, nhiều nhất một lần mỗi giờ |
| Gãi đúng chỗ | Mỗi con có một chỗ thích riêng: cằm, lưng, bụng hoặc tai. Đúng chỗ thì chân nó đạp liên hồi |
| Bấm một cái | Giật mình, nhún, nhìn bạn |
| Chọc liên tục | Phồng má, quay lưng lại. Vài giây sau hé mắt nhìn xem bạn còn đó không |
| Nhấc lên | Bốn chân bơi trong không khí. Thả ra thì rơi bịch, rũ người |
| Để yên lâu | Tự tìm việc: đuổi bụi, ngắm cửa sổ, ngồi thở |

### 2.9. Nó có ý riêng

Tamagotchi đời đầu trông như có tính nết nhờ một mẹo: cứ sau vài lần tụt thanh, máy lại xét xem nó có nên gọi vô cớ không ([nguồn](../reports/Cơ%20chế%20Tamagotchi.md), mục 5). Người chơi không biết luật nên phải đoán ý nó. Game này lấy mẹo đó, bỏ phần bị mắng.

- **Làm nũng:** cứ **5** tới **8** việc chăm, đếm chứ không theo đồng hồ, nó giở một trò không vì thiếu gì (mục 5.14). Bấm vào thì nó làm nốt trò. Lờ đi thì nó tự thôi.
- **Khoảnh khắc hiếm:** mỗi việc chăm có khả năng **1 trên 12** ra một cảnh chưa thấy bao giờ (mục 5.15). **20** việc liền không gặp thì việc sau chắc chắn có. Thấy rồi thì dán vào sổ. Bản nháp đầu là 1 trên 20 với 16 cảnh; giờ có 44 cảnh nên cho gặp thường hơn.
- **Tính nết hiện ra bằng dáng:** con Ham ăn liếm mép khi bạn mở bếp, con Nhát nấp sau rèm lúc bạn mới vào. Bảng ở mục 5.5.

### 2.10. Nét mặt

- **Thèm, không van nài.** Pou nổi tiếng vì vẻ mặt đói, tới mức nhiều người tưởng nó trầm cảm. Widget này nằm trên màn hình cả ngày, nên thú thèm ăn thì liếm mép và nhìn về bếp, không rưng rưng nhìn bạn.
- **Báo bằng dáng trước, bong bóng sau.** Bong bóng chỉ có hình món nó thèm, không có chữ, chỉ hiện trong widget và chỉ khi còn 2 nấc trở xuống.
- **Mỗi lúc chỉ một ý.** Thèm nhiều thứ thì nó chọn thứ còn ít nhất.
- Mặt ghép từ mắt và miệng dùng chung cho mọi loài. Danh sách ở mục 5.13.

### 2.11. Lớn lên theo cách chăm

| Tuổi | Kéo dài | Lên tuổi sau khi |
|---|---|---|
| **Trứng** | **12** giờ trong ổ, quả đầu tiên nở ngay | Tới giờ. Chạm vào thì nghe tiếng gõ bên trong |
| **Bé** | Ngắn nhất là trong ngày đầu | Ăn đủ **2** món ngon |
| **Nhỡ** | Ít nhất ba ngày | Ăn thêm **6** món ngon, đủ 8 |
| **Lớn** | Mãi mãi, không già | |

- **Ngày đầu đã thấy nó lớn một lần,** ngày thứ tư thì trưởng thành, nếu ngày nào cũng có 2 năng lượng. Ngày không có năng lượng thì nó đứng tuổi, vẫn vui, đợi bao lâu cũng được.
- **Ba số đếm lúc còn nhỡ.** Mỗi số tăng nhiều nhất **3** mỗi ngày:

| Bạn hay làm | Nó nghiêng về |
|---|---|
| Cho ăn đồ vặt | **Ú** |
| Chơi: ném bóng, trò ngắn | **Lanh** |
| Vuốt lâu, tắt đèn cho ngủ | **Êm** |

- **Lúc ăn món ngon thứ 8,** số nào hơn số đứng nhì từ **3** trở lên thì ra dạng đó. Không số nào hơn hẳn, tức là chăm đều, thì ra dạng **Gốc**, là hình thú đang có trong app.
- **Đoán được trước.** Trong lúc nhỡ, dáng nó nghiêng dần: má tròn hơn, buộc băng trán, hay mắt lim dim. Muốn lái sang dạng khác thì đổi cách chăm.
- **Dạng nào cũng như nhau về lợi ích.** Dạng chỉ đổi dáng, cách đi, cách ngủ. Dạng không di truyền, nên mỗi con đều phải nuôi mới biết. Mô tả ở mục 5.12.
- **Con non ngoài đảo** vẫn cho ăn món ngon được, cũng tối đa 2 món mỗi ngày, và lớn lên thành dạng Gốc. Cách này để nuôi nhiều con cho việc ghép đôi mà không phải chăm từng con.

### 2.12. Thân và các trò nó học được

- **Thân** đếm bằng **số ngày bên nhau:** ngày nào bạn làm ít nhất một việc chăm với con đó, hoặc đón nó đi thám hiểm về, thì thêm 1. Không cần liên tục, nghỉ bao lâu cũng không mất.
- Tới mốc thì nó học một trò mới (mục 5.16). Muốn xem lại thì bấm vào trò đó trong trang của nó.
- Một loài có con đủ **3, 10, 25** ngày thì mở chuyện nhỏ thứ nhất, thứ hai, thứ ba của loài (mục 5.10).

### 2.13. Việc thật và con thú

- **Chạy lượt làm Pomodoro** thì nó đeo kính, ngồi vào bàn nhỏ làm cùng bạn. Các thanh đứng yên, không bong bóng, không làm nũng. Hết lượt thì nó vươn vai.
- **Xong một Task hay ghi một Habit** lúc widget đang hiện thì nó nhảy mừng một cái. Không có con số nào hiện ra.
- **Đủ thêm một năng lượng** thì đĩa món ngon trong bếp đầy thêm một phần.
- Nó không bao giờ nhắc việc, không hỏi sao chưa làm, và không khác đi khi bạn trễ hạn.

### 2.14. Khi bạn vắng

- **Quá 24 giờ** không làm việc chăm nào thì **Zét trông hộ:** thanh nào chưa đủ 3 nấc thì lên đủ 3 nấc, rồi cả bốn đứng yên tới lúc bạn quay lại. Không tốn gì, không phải gửi trước, không phải đón đúng giờ.
- **Lúc bạn về** thì nó chạy ra mừng, và có một cảnh nhỏ kể nó với Zét vừa làm gì. Không ai nói bạn đã đi bao lâu.
- Nghỉ ba tháng thì mọi thứ y nguyên. Có người chơi Pou than là đi học về thì nó đã khổ, có người xin cho các thanh đừng tụt khi không mở game. Đây là chỗ phải làm khác.

### 2.15. Một ngày mẫu

Con số từ chạy thử bằng máy theo đúng luật ở trên, 21 ngày cho mỗi kiểu ghé. Nó cho biết nhịp, chưa cho biết vui hay không.

| Bạn ghé | Việc mỗi lần | Phần giờ thức mà thanh No ở nấc cuối |
|---|---|---|
| 8 giờ, 13 giờ, 20 giờ | 3 tới 4 | 0% |
| Như trên, có 4 giờ Pomodoro | 3 | 0% |
| 9 giờ và 20 giờ | khoảng 5 | 2% |
| Chỉ 20 giờ | 3 | 46% |

- Ba thanh còn lại hầu như không xuống tới nấc cuối ở kiểu nào.
- Từ lúc no căng tới lúc bắt đầu thèm là khoảng 7 giờ thức. Bản nháp đầu cho tụt nhanh gần gấp rưỡi, chạy thử thấy ghé ba lần mà nửa ngày nó vẫn buồn, nên đã giảm.
- Một ngày kiểu ba lần ghé: sáng ăn hai miếng và chơi một lượt; trưa ăn một miếng và chơi một lượt; tối ăn hai miếng, chơi, tắm, tắt đèn.

### 2.16. Học gì từ Tamagotchi và Pou

Chi tiết và nguồn nằm trong hai báo cáo: [Cơ chế Tamagotchi](../reports/Cơ%20chế%20Tamagotchi.md) và [Cơ chế Pou](../reports/Cơ%20chế%20Pou.md). Nhiều con số trong đó do người chơi mổ máy hoặc do wiki kể lại, không phải nhà làm game công bố.

| Họ làm | Mình lấy |
|---|---|
| Pou: mỗi việc chăm là một động tác tay khác nhau | Kéo, chà, xả, quăng, kéo dây đèn, vuốt. Không có nút "Cho ăn" |
| Pou: cho ăn cũng là cách lên level | Món ngon là thứ duy nhất làm nó lớn, và chỉ có từ việc thật |
| Pou: phòng xếp vòng, mỗi phòng một việc | Bốn phòng |
| Pou: ăn mãi một món thì chán, đang tỉnh mà tắt đèn thì cằn nhằn | Ngán, ưa và chê, hai con mắt trong bóng tối |
| Pou: có món mở bằng cách thử cho đủ kiểu | Năm món ở mục 5.18 |
| Tamagotchi: bữa chính và quà vặt là hai việc khác nhau | Món no, đồ vặt, món ngon |
| Tamagotchi: giờ đầu đòi đủ mọi thứ một lượt, như bài tập thử | Con mới nở lần lượt cho gặp từng việc (mục 4) |
| Tamagotchi: gọi mà không cần gì | Làm nũng |
| Tamagotchi: cách chăm quyết định lớn thành con nào | Ú, Lanh, Êm, Gốc |
| Tamagotchi đời 2025: con lớn được thả ra đồng, phân thành nhiên liệu | Con lớn ra đảo, phân thành hoa |

| Họ làm | Mình bỏ, vì |
|---|---|
| Tamagotchi: gọi thì phải tới trong 15 phút, trễ thì bị đếm lỗi | Năm 1997 nhiều trường cấm vì học sinh mất tập trung. Ở đây nó sẽ kéo bạn khỏi giờ làm |
| Tamagotchi: chăm kém thì ra con đói nhanh hơn, già thì đòi nhiều hơn | Phạt chồng phạt |
| Tamagotchi: ốm, chết, bỏ đi, cưới xong thì mất con cũ | Trái luật "không phạt" |
| Pou: bẩn dồn lại, bệnh, mệt thì khóa trò chơi | Phạt vì vắng mặt |
| Pou: xu từ trò chơi nhỏ và quảng cáo | Mọi đồng xu phải truy về việc thật |
| Pou: món đẹp đòi level rất cao, có thuốc tăng tốc | Mốc phải gần và đều, không gì mua được tốc độ |
| Cả hai: vòng chăm lặp lại y hệt sau vài tuần | Khoảnh khắc hiếm, làm nũng, trò mới, dạng mới |

### 2.17. Vì sao tin là chơi được lâu

Phần này viết trước khi có nhà của thú, dựa vào [Gameplay Atlas](https://gameplayatlas.loopyhop.com/) (trang mô tả 280 cơ chế nhưng không nói cái nào chơi được lâu) và vài bài khác. Nó vẫn đúng cho các vòng dài.

- **Nhiều mục tiêu chồng lên nhau, mở dần.** Kongregate kể [hai game giữ người chơi nhiều tháng tới nhiều năm](https://www.gamedeveloper.com/business/exploring-motivation-why-people-play-games-for-years): một game có loạt mục tiêu từng cái thì vừa sức, gộp lại mất nhiều năm; game kia có hàng trăm cúp mà mỗi cúp bắt chơi theo một kiểu khác.
- **Sưu tầm không thôi thì cạn nhanh.** Neko Atsume rất được yêu thích, nhưng có [bài viết](https://dailycollegian.com/2016/01/neko-atsume-app-offers-fun-feline-diversion/) nói gom đủ mèo có thể chỉ mất hai tuần, sau đó hết thứ để làm.
- **Ghép đôi thì khó cạn.** [Flight Rising](https://www1.flightrising.com/wiki/wiki/article/site-overview) lấy ghép rồng làm trung tâm, mở từ 2013, và ngày 24/12/2026 vẫn có hơn 4.000 người đang chơi cùng lúc. Nhưng game đó có cộng đồng và mua bán giữa người chơi, còn đảo này chỉ có một mình bạn. Đây là chỗ chưa ai chứng minh được, phải chơi thử mới biết.
- **Hình ít mà dáng nhiều.** 29 hình vẽ ở Gói 1 ghép ra 28.800 dáng thú. Thêm một hoa văn là thêm 3.600 dáng. Bốn dạng trưởng thành nhân số đó lên lần nữa.

| Cơ chế của Atlas | Dùng làm gì |
|---|---|
| [Chọn cha mẹ để lấy nét cho con](https://gameplayatlas.loopyhop.com/mechanic/ecology-parent-trait-selection/) | Ghép đôi |
| [Cử đội đi, đợi, nhận về](https://gameplayatlas.loopyhop.com/mechanic/incremental-limited-team-dispatch/) | Thám hiểm. Hợp với việc liếc widget rồi quay lại làm |
| [Đủ điều kiện mới sinh được](https://gameplayatlas.loopyhop.com/mechanic/ecology-breeding-conditions/) | Ghép đặc biệt ra loài mới |
| [Phòng đủ đồ mới thành phòng](https://gameplayatlas.loopyhop.com/mechanic/building-room-requirements/) | Góc trên đảo và khách ghé |
| [Thân thì mới được nghe chuyện](https://gameplayatlas.loopyhop.com/mechanic/relationships-bond-scenes/) | Chuyện nhỏ của từng loài, trò học được |
| [Tiến lên nhờ hiểu ra](https://gameplayatlas.loopyhop.com/mechanic/progression-knowledge-gates/) | Lời gợi trong sổ, không cho sẵn công thức |
| [Giữ món lại để mua sau](https://gameplayatlas.loopyhop.com/mechanic/allocation-shop-reservation/) | Sạp mỗi ngày |
| [Mỗi món sau đắt hơn](https://gameplayatlas.loopyhop.com/mechanic/incremental-escalating-copy-price/) | Mua thêm đất |

**Vẫn bỏ:** [xóa đi chơi lại để nhanh hơn](https://gameplayatlas.loopyhop.com/mechanic/progression-prestige-reset/), vì không ai muốn xóa con thú mình đã nuôi; và [đơn hàng có hạn](https://gameplayatlas.loopyhop.com/mechanic/commerce-timed-contracts/), vì nó thêm deadline vào một app vốn để quản lý deadline.

**Mặt trái cần canh.** Một [nghiên cứu 2026](https://research.chalmers.se/en/publication/552903) theo dõi chín tháng một app chăm sóc bản thân có thú ảo. Lúc đầu app giúp ích thật, về sau người dùng mở app vì phần thưởng và thấy mình nghiện. Nghiên cứu chỉ có một người và mình mới đọc phần tóm tắt, nhưng đúng loại app này. Chăm thú làm người ta ghé nhiều hơn bản 0.1, nên mục 3.9 càng phải giữ.

## 3. Luật chơi

### 3.1. Năng lượng

- Cứ **10 XP** được **1** năng lượng. Việc 15 phút là 1, việc 1 tiếng là 4, nửa ngày là 16, cả ngày là 32, một ngày có làm Habit là 1. Habit đã tắt XP thì không cho năng lượng.
- Tính từ lúc mở đảo lần đầu. Quà mở đầu là **20**.
- Để dành bao lâu cũng được, không giới hạn, không hết hạn.
- Không mua được năng lượng bằng xu.
- Bỏ tick thì năng lượng giảm như XP. Nếu đã lỡ dùng rồi thì hiện 0, không lấy lại thứ gì trên đảo, và việc xong sau đó bù phần thiếu trước.
- Cùng một việc vẫn cho đủ XP, làm đầy Gift jar và cho năng lượng. Ba thứ không trừ nhau.

### 3.2. Thám hiểm

Chọn một vùng, chọn một tới ba thú, chọn độ dài. Thú nhỡ chỉ đi được chuyến Dạo, thú lớn đi được mọi chuyến. Khả năng gặp đồ lạ trong bảng là của Đồng Lá Non; vùng xa thì khó gặp hơn, theo cột "Đồ lạ" ở mục 5.1.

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
- Đội về rồi thì đứng đợi ở cổng, bao lâu cũng được. Đi về thì lấm, con nào đang ở nhà thì cần tắm.
- Đội được chọn sẵn ưu tiên các con ngoài đảo, để con ở nhà vẫn ở nhà.
- Bắt đầu có **1** đội. Mở Rừng Đèn Lồng thì có đội thứ hai, để đi hai vùng cùng lúc.

### 3.3. Ấp, và chỗ ở

- Đặt một trứng vào ổ tốn **8** năng lượng, **12** giờ sau nở. Riêng quả đầu tiên nở ngay.
- Con mới nở vào nhà nếu nhà đang trống hoặc bạn mời. Không thì nó ở ngoài đảo, vẫn vui. Cách lớn lên ở mục 2.11.
- **Nhỡ** thì đi được chuyến Dạo. **Lớn** thì đi mọi chuyến và ghép đôi được. Không con nào già đi hay chết.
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

- **Có xu từ năm nguồn**, và không cần mở đảo (đổi ngày 26/12/2026, lý do ở mục 3.11):

  | Nguồn | Xu |
  |---|---|
  | Quà mở đầu | **40**, ai cũng có ngay từ đầu |
  | Làm việc | Cứ **10** XP thì được **1** xu, cộng dồn, không mất phần lẻ |
  | Mỗi ngày có làm | Việc hay habit đầu tiên của ngày được thêm **5** xu. Không tính chuỗi, nghỉ một ngày cũng không mất gì |
  | Lên Level | **50 + 10 × Level** xu: Level 2 được 70, Level 10 được 150. Level nào cũng tính, kể cả Level đã lên từ trước. Level 2 tới 70 còn mở thêm quà (mục 3.12) |
  | Thám hiểm | Theo chuyến, như mục 3.2. Đây là nguồn duy nhất cần có đảo |

- **Không lưu số dư.** Xu tính lại từ việc đã xong, nên người dùng cũ mở bản mới là thấy đủ xu của những việc cũ, và bỏ tick một việc thì xu của nó cũng rút lại. Luật nằm ở `core/src/coins.rs`.
- **Tiêu xu vào:** đồ trang trí, đất, đường tới vùng mới, đồ mặc và đồ phòng (mục 5.18), widget, nhuộm đồ, đêm hội.
- **Cửa hàng** bán mọi món đã mở khóa, giá không đổi, mua bao nhiêu cái cũng được. Trả lại thì nhận đúng số xu đã trả.
- **Đồ làm đẹp trong Shop:** 33 món, tổng **9.780** xu (người dùng yêu cầu 26/12/2026, tên và giá do Claude tự chọn). Mỗi loại có món rẻ mua được trong vài ngày và món đắt để dành vài tuần:

  | Loại | Số món | Giá |
  |---|---|---|
  | Đồ đeo | 8 | 90, 90, 100, 120, 140, 180, 220, 260 |
  | Kiểu thẻ đếm ngày | 4 | 100, 140, 200, 280 |
  | Ảnh bìa | 5 | 120, 180, 240, 320, 450 |
  | Hình nền | 7 | 120, 160, 220, 300, 360, 450, 600 |
  | Icon app | 7 | Tiệm kẹo 150, Mèo mướp 220, Phù thủy 280, Trà sữa 360, Tám bit 480, Mùng Một 650, Tô phở 900 |
  | Trứng | 2 | Ếch Mưa 500, Nhím Dâu 800 |

  Mỗi món mua một lần. Trả lại thì nhận đủ xu và app cất món đó khỏi mọi chỗ đang dùng; trứng đã vào ổ thì không trả được. Món nào bán ở đây thì không Level nào tặng, để quà lên Level vẫn là thứ chỉ có nhờ làm việc. Bảng nằm ở `DRESS` trong `core/src/shop.rs`.
- **Sạp mỗi ngày** có **3** món giảm **25%**, đổi khi sang ngày mới. Sạp chỉ bán món bạn chưa từng mua. Bấm "Giữ lại" thì một món ở nguyên đó cho tới khi bạn mua. Lỡ món nào cũng gặp lại sau. Mua một món ở Sạp thì chỗ đó để trống tới hôm sau. Giá ở Sạp áp dụng cả trong cửa hàng của đảo.
- **Widget trong Shop:** chỉ 10 widget cho vui là phải mua, 31 cái còn lại ai cũng có sẵn (người dùng chốt 30/12/2026). Từ 26/12/2026 tới bản 1.5.0 thì 30 widget phải mua; nay 20 cái giúp làm việc đã mở miễn phí, vì khóa chúng lại là khóa đúng thứ làm app khác biệt. Giá là số tạm, tổng **1.670** xu, khoảng ba tuần ở nhịp vừa. Món rẻ nhất là Zét rủ nghỉ, đúng **40** xu, bằng quà mở đầu, nên vừa cài app là mua được ngay một widget. Sạp bày đồ cho đảo và đồ làm đẹp, không bày widget. Mỗi widget mua một lần. Trả lại thì nhận đủ số xu đã trả và widget đó tắt đi. Widget nào đang bật từ trước khi có Shop thì vẫn là của người dùng, khỏi mua. Widget trên điện thoại không bán. Năm widget sẽ được tặng khi đủ Level (mục 3.12); Shop ghi "Tặng ở Level N" lên thẻ để người dùng tự chọn mua luôn hay đợi.

  | Giá | Widget |
  |---|---|
  | 40 | Zét rủ nghỉ |
  | 100 | Hũ quà |
  | 150 | Khung ảnh |
  | 160 | Âm nền, Nút nhạc |
  | 180 | Năm của tôi |
  | 200 | Bốc một việc, Zét ngồi làm cùng |
  | 240 | Đời theo tuần, Đảo nhỏ ở mép dưới |

  Ai đã mua một widget nay thành có sẵn thì số xu đã trả tự về ví, và widget vẫn dùng được. App không sửa bản ghi nào: ví luôn tính lại từ các lần mua, và lần mua widget có sẵn thì không tính là đã tiêu. Vì vậy máy nào cũng ra cùng một số, và xu không về hai lần. Hai danh sách nằm ở `FREE` và `WIDGETS` trong `core/src/shop.rs`.
- **Nhuộm đồ:** đổi màu một món, **20** xu một lần. Về màu gốc thì miễn phí.
- **Đêm hội:** **100** xu cho một tối cả đảo quây quanh bếp lửa. Sổ giữ lại tấm ảnh với những con có mặt. Mở lúc nào cũng được, bao nhiêu lần cũng được.

### 3.7. Đảo, góc và khách

- Đảo có **2** ô đất lúc đầu. Tám ô sau có giá **200, 300, 450, 700, 1.000, 1.400, 1.900, 2.500** xu. Đồ đặt đâu cũng được, dời thoải mái.
- **Góc:** ba món hợp nhau trên cùng một ô đất thì thành một góc có tên. Sáng hôm sau có khách ghé, để lại một bưu thiếp.
- Khách không ở lại và không nuôi được. Lâu lâu họ quay lại chơi nếu góc vẫn còn.

### 3.8. Tính và sổ

- **Tính:** mỗi con có một tính bốc ngẫu nhiên, không di truyền (mục 5.5). Tính đổi cách nó đi đứng, cư xử trong nhà, và cho một lợi nhỏ.
- **Thân** và các trò học được nằm ở mục 2.12. Vuốt ve nằm ở mục 2.8.
- **Trang của từng con:** tên, loài, dạng, tính, món ưa, món chê, chỗ thích được gãi, số ngày bên nhau, trò đã biết. Điều chưa khám phá thì để trống.
- **Cuốn sổ** ghi mọi thứ đã gặp, chia thành trang: loài và dạng, khoảnh khắc, đồ lạ, chuyện nhỏ, hoa văn. Trang chưa gặp gì thì chưa hiện, nên người chơi không bị ngợp. Đầy một trang thì được một con dấu và một nền sổ mới, không có xu.

### 3.9. Không phạt, và không kéo khỏi việc

- **Thú biết thèm, không biết khổ.** Nó không ốm, không chết, không giận thật, không bỏ đi. Thanh thấp nhất cũng còn một nấc, và không nấc nào làm mất hay làm chậm thứ gì.
- **Không có lời trách.** Không câu nào nói bạn đi lâu, quên cho ăn, hay chưa làm việc. Nghỉ ba tháng rồi mở lại thì mọi thứ y nguyên, Zét chỉ nói "Chào bạn".
- Game không gửi thông báo, không có chấm đỏ, mặc định không có tiếng. Thú thèm gì thì chỉ hiện trong widget.
- Không có quà điểm danh, không có nhiệm vụ mỗi ngày, không có gì hết hạn. Món thèm hôm nay không phải nhiệm vụ: cho đúng thì nó vui kiểu khác, không có thưởng.
- **Mỗi lần chơi tự hết sau một tới ba phút:** thanh đầy, cử hết đội, ấp hết ổ thì chỉ còn ngắm. Zét nói "Đảo ổn rồi." và không nói gì về việc phải làm.
- **Trong lượt làm Pomodoro** thú ngồi làm cùng, không gọi.
- Trò chơi nhỏ, kể cả Zét nhảy, để chơi cho vui, không cho xu hay năng lượng.
- Ngoài game, Shop và trang Quà lên Level, không chỗ nào hiện số dư xu hay năng lượng. Thông báo xong việc nói XP và số xu vừa được; lúc lên Level thì kể thêm quà vừa nhận.

### 3.10. Thành tích

- Thành tích, trừ bốn cái bí mật, chỉ tính từ việc thật, đếm lại từ Completion và những gì đã ghi, kể cả việc xong trước khi có game. Dữ liệu mẫu không tính.
- Mỗi thành tích mở một món **không mua được bằng xu**.
- Không có thành tích nào cần làm "liên tục", làm khuya, hay làm nhiều giờ trong một ngày.
- Có vài thành tích cho cách làm khác nhau, không chỉ cho làm nhiều.
- Bỏ tick khiến không còn đủ điều kiện thì thành tích đã nhận vẫn giữ. Bấm Hoàn tác ngay lúc đó thì thành tích vừa hiện cũng mất, vì cả hai là một lần làm.
- Ngày ghi trên thành tích là ngày đủ điều kiện, kể cả khi đếm lại việc cũ.
- Kệ trên Main khoe được mấy cái là theo độ rộng của khối: một cột một cái, hai cột tối đa năm, ba cột tối đa tám (`WINS_BY_WIDTH`); điện thoại tối đa năm. Chưa chọn thì app lấy những cái mới nhất; lấy một cái xuống thì chỗ đó để trống.
- Mở đảo lần đầu mà đã đạt nhiều thành tích thì quà nằm đợi ở bến, người chơi mở từng món khi muốn.

### 3.11. Nền kinh tế

**Hai thứ tiền, hai việc khác nhau**

| | Năng lượng | Xu |
|---|---|---|
| Từ đâu | Việc thật và Habit | Làm việc, mỗi ngày có làm, hộp Level, thám hiểm |
| Dùng cho | Những gì sống: ấp, món ngon, đi | Hòn đảo và vẻ ngoài: đồ, đất, đường tới vùng mới, quần áo, đồ phòng, widget |
| Đổi qua lại | Thành xu, qua thám hiểm | Không đổi ngược thành năng lượng |

Mọi đồng xu đều truy ngược về việc thật. Ngồi chơi lâu hơn không ra thêm xu nào.

**Vì sao xu không còn đợi mở đảo.** Trước ngày 26/12/2026, xu chỉ bắt đầu tính khi người dùng mở Đảo nhỏ. Ai không chơi nuôi thú thì lên bao nhiêu Level cũng có 0 xu, mà trang quà và Shop thì vẫn bày ra. Người dùng gặp đúng chuyện đó từ Level 1 tới 7. App là để cho người ngoài dùng, nên bây giờ ai làm việc cũng có xu, còn đảo là cách có thêm.

Ở nhịp vừa, khoảng 170 XP một ngày, xu sau một năm chia như sau. Phần thám hiểm lấy từ mô phỏng ở mục 6:

| Nguồn | Không mở đảo | Có mở đảo |
|---|---|---|
| Làm việc | 6.200 | 6.200 |
| Mỗi ngày có làm | 1.600 | 1.600 |
| Hộp Level, tới Level 25 | 4.400 | 4.400 |
| Thám hiểm | 0 | 13.300 |
| **Cộng, kể cả 40 xu đầu** | **12.200** | **25.500** |

Shop trong Profile có 53 món mua một lần (10 widget, 33 món làm đẹp, 8 món cho đảo, 2 ô đất đầu), tổng 12.550 xu. Mô phỏng một người luôn mua món rẻ nhất trước, chạy khi Shop còn 30 widget và 73 món, tổng 14.480 xu, chưa chạy lại sau khi mở 20 widget (30/12/2026):

| Nhịp | Có đảo | Món thứ 5 | Món thứ 10 | Món thứ 20 | Mua hết |
|---|---|---|---|---|---|
| Nhẹ: 90 XP, 4 ngày một tuần | Không | ngày 13 | ngày 35 | ngày 102 | khoảng 3 năm rưỡi |
| Nhẹ | Có | ngày 7 | ngày 18 | ngày 48 | khoảng 1 năm rưỡi |
| Vừa: 200 XP, 6 ngày một tuần | Không | ngày 4 | ngày 12 | ngày 33 | khoảng 14 tháng |
| Vừa | Có | ngày 3 | ngày 6 | ngày 14 | khoảng 5 tháng |
| Nhiều: 400 XP, mỗi ngày | Không | ngày 2 | ngày 5 | ngày 15 | khoảng 6 tháng rưỡi |
| Nhiều | Có | ngày 1 | ngày 3 | ngày 6 | hơn 2 tháng |

Người chơi trong mô phỏng này dồn hết xu cho Shop. Ai mua cả đồ, đất và đường ở đảo thì lâu hơn. **Mặt còn yếu:** người làm nhiều và chơi đảo thì cạn Shop trong vài tháng, và lúc đó phải có món mới. Nguồn và cách nghĩ ở [báo cáo kinh tế](../reports/Kinh%20tế%20trong%20app.md).

**Luật giữ cho kinh tế không hỏng**

1. **Không có món mua phí tiền.** Bản nháp đầu bán thêm đội và ổ ấp với giá 3.350 xu. Mô phỏng cho thấy có hay không thì số chuyến và số trứng gần như bằng nhau, vì cái thiếu là năng lượng. Nên đội 2 và ổ 2 được cho sẵn, các món còn lại bỏ.
2. **Chơi ít lần mà lời hơn chơi nhiều lần.** Tính trên mỗi năng lượng, chuyến dài luôn bằng hoặc hơn chuyến ngắn, ở mọi vùng và mọi cách ghép đội. Thêm lợi nhỏ nào mới cũng phải là phần trăm, không cộng số cố định, vì cộng cố định làm chuyến ngắn lời nhất.
3. **Tiêu xu kiểu nào cũng không kẹt.** Rừng Đèn Lồng mở miễn phí. Hai vùng sau cần xu, nhưng người chỉ mua đồ rẻ trước vẫn mở được, chỉ là muộn hơn.
4. **Lúc nào cũng có thứ để tiêu.** Mua hết rồi thì vẫn còn nhuộm đồ và đêm hội.
5. **Giá đi theo lúc gặp món.** Món ở vùng sau đắt hơn, vì lúc đó đã có nhiều xu hơn.
6. **Chăm thú không ra xu, và không đòi xu.** Pou cho 5 xu mỗi lần dọn, 10 xu mỗi lần tắm. Làm vậy ở đây thì ngồi chăm lâu sẽ lời hơn làm việc.
7. **Không gì mua được tốc độ lớn.** Mỗi con 2 món ngon một ngày, nhiều năng lượng hay nhiều xu cũng vậy.

**Một ngày ở nhịp vừa** được trung bình khoảng 17 năng lượng, tính cả cuối tuần. Hai món ngon hết 2, còn lại đủ một chuyến Đi xa và gần đủ ấp một quả trứng. Xu được khoảng 70, chưa kể hộp Level.

| Tiêu xu ở Gói 1 | Tổng |
|---|---|
| 36 món trong cửa hàng | 8.390 |
| 8 ô đất | 8.450 |
| Đường tới hai vùng sau | 1.800 |
| 10 widget trong Shop | 1.670 |
| 33 món làm đẹp trong Shop | 9.780 |
| 18 món đồ mặc và đồ phòng (mục 5.18) | 2.330 |
| **Cộng** | **32.420** |
| Nhuộm đồ, đêm hội | Không có điểm dừng |

### 3.12. Quà lên Level

*Tình trạng: trong app (26/12/2026). Người dùng muốn lên Level có thưởng và trông thật giàu quà, nhưng không lạm phát. Bảng nằm ở `core/src/rewards.rs`, trang xem quà mở từ "Xem tất cả" của khối Level trên Main.*

Hộp xu ở mục 3.6 thì Level nào cũng có. Bảng này là phần thêm vào:

| Level | Quà | Level | Quà |
|---|---|---|---|
| 2 | Ảnh bìa Cầu vồng | 16 | Thẻ đếm ngày Trời đêm |
| 3 | Thẻ đếm ngày Viên kẹo | 17 | Tai nghe mèo |
| 4 | Mũ ếch | 18 | Ảnh bìa Đáy biển |
| **5** | **Trứng Cú Đèn** | 19 | Hình nền Rừng thông |
| 6 | Kính trái tim | **20** | **Widget Zét ngồi làm cùng (200 xu)**, Áo choàng |
| 7 | Thẻ đếm ngày Sóng biển | 21 | Mũ cao bồi |
| 8 | Ảnh bìa Rừng nấm | 22 | Thẻ đếm ngày Đèn neon |
| 9 | Cà vạt | 23 | Hình nền Phố lên đèn |
| **10** | **Widget Hũ quà (100 xu)**, Mũ phù thủy | 24 | Ảnh bìa Ngân hà |
| 11 | Thẻ đếm ngày Bảng phấn | **25** | **Trứng Dê Sương, widget Năm của tôi (180 xu)** |
| 12 | Ảnh bìa Xứ kẹo | 26 | Kính ngôi sao |
| 13 | Kính ô vuông | 27 | Sừng kỳ lân |
| 14 | Hình nền Giấy ca rô | 28 | Ảnh bìa Đảo bay |
| **15** | **Trứng Mèo Mây, widget Khung ảnh (150 xu)** | 29 | Hình nền Biển sớm |
| | | **30** | **Thẻ đếm ngày Mạ vàng, widget Đời theo tuần (240 xu)** |

Level 31 tới 70, thêm ngày 26/12/2026 vì người dùng muốn nâng giới hạn lên khoảng 50 tới 70:

| Level | Quà | Level | Quà |
|---|---|---|---|
| 31 | Vòng hạt gỗ | 51 | Thẻ đếm ngày Cực quang |
| 32 | Thẻ đếm ngày Tuyết rơi | 52 | Ảnh bìa Chuyến tàu đêm |
| 33 | Ảnh bìa Mùa thu | 53 | Hình nền Trạm vũ trụ |
| 34 | Mũ len | 54 | Kính mắt mèo |
| **35** | **Trứng Gấu Mật** | **55** | **Trứng Hươu Sao** |
| 36 | Thẻ đếm ngày Vân gỗ | 56 | Thẻ đếm ngày Kính màu |
| 37 | Hình nền Lá nhiệt đới | 57 | Ảnh bìa Vườn tre |
| 38 | Ảnh bìa Sa mạc | 58 | Hình nền Mưa bên cửa sổ |
| 39 | Kính 3D | 59 | Khăn choàng sao |
| **40** | **Hình nền Đồng hoa** | **60** | **Hình nền Đèn trời** |
| 41 | Thẻ đếm ngày Hoa rơi | 61 | Ảnh bìa Lâu đài |
| 42 | Ảnh bìa Núi tuyết | 62 | Hình nền Gạch bông |
| 43 | Hình nền Máy bay giấy | 63 | Ảnh bìa Phố trên mây |
| 44 | Vòng đèn nháy | 64 | Sừng rồng |
| **45** | **Trứng Cụt Tuyết** | **65** | **Trứng Rồng Than** |
| 46 | Thẻ đếm ngày Bảng mạch | 66 | Hình nền Rừng đom đóm |
| 47 | Ảnh bìa Khinh khí cầu | 67 | Ảnh bìa Công viên trò chơi |
| 48 | Hình nền Dưới làn nước | 68 | Thẻ đếm ngày Ánh cầu vồng |
| 49 | Mũ cướp biển | 69 | Vòng nguyệt quế |
| **50** | **Hình nền Núi hoàng hôn** | **70** | **Hình nền Dải ngân hà** |

Từ Level 71 thì mỗi Level có hộp xu.

**Icon app** (người dùng yêu cầu 26/12/2026) là phần thêm, đi kèm món đã có của Level đó, chia đều để lâu lâu app lại có mặt mới:

| Level | Icon | Level | Icon |
|---|---|---|---|
| 3 | Xanh điện | 31 | Ngày tuyết |
| 7 | Ếch con | 38 | Phi hành gia |
| 12 | Con sóng | 46 | Biển neon |
| 18 | Nét mực | 56 | Mạ vàng |
| 24 | Dải cầu vồng | 70 | Kim cương |

Ba icon ai cũng có: icon gốc, Đêm, Giấy trắng. Bảy icon bán ở Shop (mục 3.6). Lựa chọn icon là của riêng từng máy, không đồng bộ.

- **Tới Level nào thì có mọi quà tới Level đó**, kể cả người đã ở Level cao từ trước. Không phải bấm nhận, không có hạn. Xu của các Level đó cũng vậy.
- **Không cất gì cả.** Có quà hay chưa thì tính lại từ XP, nên hai máy luôn thấy như nhau. Trứng chỉ thành bản ghi lúc vào ổ, với id tính ra từ số Level.
- **Mua sớm không thiệt.** Đã mua một widget rồi mới tới Level tặng nó thì số xu đã trả tự về ví.
- **Bỏ tick làm Level tụt** thì món chưa dùng khóa lại, lên lại là có. Hình nền, ảnh bìa, thẻ đếm ngày và đồ đang dùng thì vẫn ở nguyên đó.
- **Mã đã phát hành thì không đổi.** Một món đã có chỗ thì chỉ được dời lên Level thấp hơn, để không ai mất thứ đang dùng.

**Cân bằng.** Widget tặng chỉ có từ Level 10 và cách nhau ít nhất năm Level. Hình nền, ảnh bìa, thẻ đếm ngày, đồ đeo, trứng và icon do Level tặng thì không có giá xu, nên không đụng tới kinh tế. Số ngày dưới đây là ở nhịp vừa, khoảng 170 XP một ngày.

| Tới Level | Khoảng | Hộp xu | Widget được tặng | Cộng | So với 32.420 xu của Gói 1 |
|---|---|---|---|---|---|
| 10 | 2 tháng | 990 | 100 | 1.090 | 3% |
| 20 | 7 tháng | 3.040 | 450 | 3.490 | 11% |
| 30 | 1 năm rưỡi | 6.090 | 870 | 6.960 | 21% |
| 50 | 4 năm | 15.190 | 870 | 16.060 | 50% |
| 70 | gần 8 năm | 28.290 | 870 | 29.160 | 90% |

**Chưa chốt:** đường XP giữ nguyên, nên Level 31 tới 70 là quà cho nhiều năm. Muốn tới sớm hơn thì phải làm đường XP thoải ra từ Level 30.

Hộp xu đã có từ trước, nên phần thật sự thêm vào là 870 xu widget trong một năm rưỡi, bằng 8% giá của mọi widget và đồ làm đẹp trong Shop (11.450 xu). Test `the_ladder_stays_a_modest_share_of_what_there_is_to_buy` giữ đúng các số này.

## 4. Mở dần cho người chơi

Luật thì nhiều, nhưng mỗi lúc chỉ gặp một thứ mới. Ngày đầu làm theo Tamagotchi: con mới nở lần lượt đòi từng việc, nên chơi là hiểu, không cần màn hướng dẫn.

**Mười phút đầu**

| Bước | Chuyện xảy ra | Bạn học được |
|---|---|---|
| 1 | Hai trứng: Rùa Rêu và Thỏ Lá. Chọn một quả, nó nở ngay trong nhà | Đặt tên |
| 2 | Nó nhìn theo chuột, đợi bạn chạm | Vuốt |
| 3 | Nó nhìn về đĩa, há miệng | Kéo đồ ăn |
| 4 | Vụn bánh dính đầy mặt | Tắm |
| 5 | Quả bóng lăn ra | Ném bóng |
| 6 | Trên đĩa có món ngon sáng lên. Nó ăn hai món, rồi **lớn thành con nhỡ** | Việc thật làm nó lớn |
| 7 | Nó ngáp | Tắt đèn, hoặc để nó chơi tiếp |

**Sau đó**

| Khi nào | Mở ra |
|---|---|
| Con đầu tiên nhỡ | Ra đảo, chuyến Dạo ở Đồng Lá Non, cho quả trứng thứ hai vào ổ |
| Gửi chuyến đầu tiên | Cửa hàng, với tám món rẻ nhất. Xu mở đầu đủ mua Bụi cỏ mềm |
| Con đầu tiên lớn, khoảng ngày thứ tư | Mọi cỡ chuyến ở Đồng Lá Non, trang dạng trong sổ |
| Có hai thú lớn | Ghép đôi, ổ thứ hai. Lúc này chỉ hiện nét bên ngoài |
| Trứng ghép đầu tiên nở | Xem được gen ẩn, và khả năng trước khi ấp |
| Mua ô đất đầu tiên | Các món còn lại trong cửa hàng, góc và khách ghé |
| Mở Rừng Đèn Lồng | Đội thứ hai, lời gợi về ghép đặc biệt, Sạp mỗi ngày |

Quà mở đầu **20** năng lượng đủ cho 8 món ngon của con đầu và để ấp quả thứ hai, còn dư 4.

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

*Tình trạng: tám loài đầu và sáu loài làm quà trong app, bốn loài ghép đặc biệt còn nháp. Rùa Rêu và Thỏ Lá: đã duyệt*

**Trứng lạc:** các vùng sau chưa mở, nên trứng của sáu loài từ Cú Đèn tới Dê Sương thỉnh thoảng lạc tới Đồng Lá Non. Khả năng nhặt được: Dạo **2%**, Đi chơi **8%**, Đi xa **15%**. Tiêu **80** năng lượng mà chưa gặp thì chuyến sau chắc chắn có. Loài chưa có thì ra trước. Đảo đã có 14 con, tính cả trứng, thì không gặp thêm. Sáu loài chỉ có ở quà lên Level hoặc Shop thì không bao giờ là trứng lạc (`Species::wild`). Khi mở vùng thật thì xem lại số này.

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
| `gau-mat` | Gấu Mật | Má dính mật, hỏi thì bảo má tự ngọt | Quà Level 35 | Đồng Lá Non |
| `cut-tuyet` | Cụt Tuyết | Mặc lễ phục cả ngày, trên đầu vẫn còn tuyết | Quà Level 45 | Đỉnh Mây Ngủ |
| `huou-sao` | Hươu Sao | Mỗi đốm trên lưng là một ngôi sao, nó bảo thế | Quà Level 55 | Rừng Đèn Lồng |
| `rong-than` | Rồng Than | Định phun lửa, chỉ ra một cụm khói tròn | Quà Level 65 | Rừng Đèn Lồng |
| `ech-mua` | Ếch Mưa | Trời chưa mưa mà nó đã ngồi đợi sẵn | Shop, 500 xu | Bãi Thủy Triều |
| `nhim-dau` | Nhím Dâu | Trông như quả dâu, ngày nào cũng có con ngửi nhầm | Shop, 800 xu | Đồng Lá Non |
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

*Tình trạng: tên, lời kể và việc nó tự làm đã trong app. Cột Lợi nhỏ còn nháp, chưa có code. Tính bốc từ mã của con thú*

| Mã | Tính | Ngoài đảo | Trong nhà | Lợi nhỏ |
|---|---|---|---|---|
| `to-mo` | Tò mò | Ngửi mọi món đồ mới | Dí mũi vào con trỏ chuột, bới đồ trong bếp | Khả năng gặp đồ lạ nhân **1,2** |
| `ham-an` | Ham ăn | Ngồi cạnh bát | Liếm mép lúc bạn mở bếp, ăn nhanh gấp đôi | Lớn sau **7** món ngon thay vì 8 |
| `nhanh-chan` | Nhanh chân | Chạy vòng quanh đảo | Tới phòng trước bạn, tha bóng về rất vội | Chuyến đi ngắn hơn **10%** |
| `nghich` | Nghịch | Đẩy đồ xuống nước | Giấu xà phòng, tắt vòi sen lúc đang xả | Thêm **10%** xu mỗi chuyến |
| `mo-mang` | Mơ màng | Nhìn trời | Ngẩn ra giữa chừng khi đang nhai | Thân nhanh hơn: ba ngày tính thành bốn |
| `nhat` | Nhát | Nấp sau cây | Nấp sau rèm lúc bạn mới vào, thò ra dần | Khách quen quay lại thường hơn |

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

*Tình trạng: trong app. Người dùng bảo viết code ngày 26/12/2026 mà chưa duyệt từng điều kiện. Món mở ra thì chưa có trên đảo, app ghi là "Khi đảo có món này, nó tự về với bạn".*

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
| `nhin-lai-4` | Nhìn lại | Xong 4 Weekly review. Chưa đạt được, vì app chưa có Weekly review | Trang trí: Gương nước |
| `tro-lai` | Mừng bạn về | Xong một việc sau ít nhất 3 ngày trọn nghỉ | Trang trí: Đèn đợi ở bến |
| `hu-dau` | Hứa là làm | Nhận món đầu tiên từ Gift jar | Đồ đeo: Hộp quà nhỏ |
| `level-10` | Level 10 | Tới Level 10 | Trứng nét lạ: Sáng đêm |

**Bốn bí mật.** Chưa đạt thì chỉ hiện lời gợi. Đây là chuyện vui nên không cần việc thật, và không mở món nào.

| Mã | Thành tích | Cần gì | Lời gợi |
|---|---|---|---|
| `chao-zet` | Bạn thân của Zét | Chào Zét 5 lần liền | Zét thích được chào. |
| `egg-bia` | Mỗi ngày một bìa | Đổi ảnh bìa 5 lần liền | Ảnh bìa đổi được nhiều lần lắm. |
| `egg-board` | Nét vẽ giấu | Vẽ 100 nét trên một board | Board cũng biết giữ bí mật. |
| `egg-tet` | Đúng ngày đó | Mở app đúng mùng 1 Tết | Có một ngày trong năm app hơi khác. |

### 5.10. Chuyện nhỏ

*Tình trạng: 14 loài trong app đã viết đủ 42 chuyện, chưa ai đọc duyệt. Lời đầy đủ nằm ở `STORIES` trong `core/src/isle/life.rs`. Bốn loài ghép đặc biệt mới có ý chính.*

Chuyện mở khi số ngày bên nhau với một con của loài đó đủ **3**, **10**, rồi **25**. Đọc trong sổ, trang Chuyện.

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
| Gấu Mật | Sáng nào đảo cũng có dấu chân dính mật, nó bảo không biết gì | Trước cửa mỗi nhà có một hũ mật bé, hũ nào cũng vơi một chút | Hũ to của nó cạn, và cả đảo mang hũ bé tới |
| Cụt Tuyết | Giữa hè, nhúm tuyết trên đầu vẫn không tan | Tuyết của mẹ, nên con nào cũng tiện đường che nắng cho nó | Đêm có tuyết thật, nó cúi chào bạn lần đầu tiên |
| Hươu Sao | Nó đếm đốm trên lưng, thấy thiếu một | Nó lên đồi gọi ngôi sao xuống | Đốm nấp sau tai, nhưng ngôi sao đã quen nghe chuyện |
| Rồng Than | Nó tập phun lửa, chỉ ra khói | Nó nấc, và cả đảo đòi xem lại con cá bằng khói | Đêm lạnh, nó thở nhẹ ra một đốm lửa |
| Ếch Mưa | Ngày nào nó cũng bảo sẽ mưa | Nó lật ngược cái ô để ngồi vào trong | Trời hạn, cả đảo trèo lên mái tưới mưa cho nó |
| Nhím Dâu | Nó bị hái nhầm ba lần | Nó cắm dâu lên gai mang đi tặng, không ai thấy quả nào | Cả đảo mặc áo bông thật dày tới ôm nó |
| Rùa Đèn | Ánh đèn trên mai có hình các con vật | Hình đó là những ai từng ngồi cạnh nó | Có một hình là bạn |
| Cáo Biển | Nó viết thư bỏ vào chai | Không ai trả lời | Chai trôi một vòng rồi quay về, nó tự trả lời mình |
| Thỏ Trăng | Đêm trăng tròn nó không ngủ | Nó đang đếm xem trăng có thiếu miếng nào không | Nó giữ miếng thiếu, và trả lại mỗi tháng |
| Sao La Sương | Chỉ thấy dấu chân, không thấy nó | Nó để lại lá tre trước cửa từng nhà | Một sáng nó ngồi đó, chờ bạn dậy |

### 5.11. Món ăn

*Tình trạng: trong app. Người dùng bảo viết code và thêm thật nhiều nội dung (26/12/2026), chưa đọc duyệt từng món*

| Loại | Mã | Món | Ăn vào thì |
| --- | --- | --- | --- |
| Món no | `com-nam` | Cơm nắm | Dính một hạt trên mũi, nó để dành. |
|  | `khoai-nuong` | Khoai nướng | Vừa thổi vừa ăn, vừa kêu nóng. |
|  | `la-non` | Lá non | Nhai rau ráu, nghe như đi trên lá khô. |
|  | `banh-mi` | Bánh mì | Cắn một miếng, vụn bay khắp bếp. |
|  | `pho` | Phở | Hút một sợi dài mãi không hết. |
|  | `xoi-gac` | Xôi gấc | Miệng đỏ như vừa tô son. |
|  | `ngo-luoc` | Ngô luộc | Gặm thẳng hàng như máy đánh chữ. |
|  | `trung-op` | Trứng ốp | Ăn hết lòng trắng, ngắm lòng đỏ một lúc. |
|  | `banh-chung` | Bánh chưng | Bóc lá xong thì trên người toàn nếp. |
|  | `goi-cuon` | Gỏi cuốn | Cầm như ống nhòm, nhìn bạn rồi mới ăn. |
| Đồ vặt | `hat-rang` | Hạt rang | Tung lên rồi đớp. Trượt một hạt, coi như không có. |
|  | `qua-mong` | Quả mọng | Miệng tím tới tận mang tai. |
|  | `keo-mam` | Kẹo mầm | Kéo sợi dài, rồi vướng luôn vào sợi kẹo. |
|  | `bong-ngo` | Bắp rang | Một hạt nổ muộn, nó nhảy dựng lên. |
|  | `banh-quy` | Bánh quy | Vặn đôi ra, liếm phần kem trước. |
|  | `chuoi` | Chuối | Bóc vỏ rất khéo, rồi suýt trượt vì cái vỏ. |
|  | `dau-tay` | Dâu tây | Nhổ cái cuống ra như nhổ neo. |
|  | `tao-do` | Táo đỏ | Cắn một miếng, soi mình vào phần còn bóng. |
|  | `keo-bong` | Kẹo bông | Tan trước khi nó kịp nhai, nên nó nhai không khí. |
|  | `banh-gao` | Bánh gạo | Rộp một tiếng, nó tưởng ai gõ cửa. |
| Món ngon | `banh-mat` | Bánh mật | Nhắm tịt mắt, không cho ai nói gì. |
|  | `nam-nuong` | Nấm nướng | Rưng rưng vì ngon. |
|  | `dua-mat` | Dưa mát | Phun hạt, đếm xem được mấy hạt. |
|  | `che-dau` | Chè đậu | Húp sạch rồi úp bát lên đầu. |
|  | `sup-bi` | Súp bí | Quanh miệng có bộ râu màu cam. |
|  | `kem-tuyet` | Kem tuyết | Buốt đầu, nhăn mặt, rồi ăn tiếp. |
|  | `banh-flan` | Bánh flan | Chọc nhẹ cho nó rung, cười, rồi mới ăn. |
|  | `banh-trung-thu` | Bánh trung thu | Tìm lòng đỏ như tìm kho báu. |
|  | `tra-sua` | Trà sữa | Hút trúng ba viên một lúc, hai má phồng lên. |
|  | `banh-kem` | Bánh kem | Thổi nến trước, dù không có cây nến nào. |

- **Mỗi ngày quầy bày ba món cho mỗi ngăn,** bốc theo ngày và theo con đang ở nhà. Món nó đang thèm hôm nay luôn có mặt.
- Món ưa và món chê bốc trong 30 món này, không trùng nhau. Món thèm hôm nay không bao giờ là món nó chê.
- Thêm món mới thì khẩu vị của các con đang sống phải giữ nguyên: số `TASTED` trong `life.rs` không đổi theo.

### 5.12. Dạng trưởng thành

*Tình trạng: trong app. Người dùng bảo viết code và thêm thật nhiều nội dung (26/12/2026), chưa đọc duyệt từng món*

| Mã | Dạng | Dáng, chung cho mọi loài | Cách sống |
|---|---|---|---|
| (trống) | Gốc | Như hình bản 0.1 | Mỗi thứ một chút, và rất hài lòng với điều đó |
| `u` | Ú | Thân bè ra, má phính | Đi lạch bạch, ngồi đâu lún đó |
| `lanh` | Lanh | Thân thon, cao hơn, băng trán, tóc dựng | Chạy thay vì đi, ngủ mà chân vẫn đạp |
| `em` | Êm | Lông xù mềm quanh mặt, má hồng | Hay dựa vào thứ gì đó, ngáp lây sang bạn |

Mỗi dạng chỉ vẽ một lần trên khung thân chung, rồi mọi loài, màu và hoa văn đều dùng được. Mỗi loài thêm một câu riêng:

| Loài | Ú | Lanh | Êm |
| --- | --- | --- | --- |
| Rùa Rêu | Mai phồng như cái bánh bao. | Con rùa đầu tiên chạy thắng chính cái bóng của nó. | Rêu trên mai nở hoa kín. |
| Thỏ Lá | Hai má lúc nào cũng còn để dành. | Buộc hai tai ra sau cho khỏi vướng. | Tai rũ xuống như hai tấm chăn. |
| Cú Đèn | Tròn tới mức lăn nhanh hơn bay. | Bay vòng quanh phòng, quên mất là mình đang ở trong nhà. | Bụng sáng dịu, đọc sách cạnh nó được. |
| Cáo Tro | Giấu đồ ăn vào bụng, chỗ không ai tìm. | Vừa thấy đó đã ở bên kia, và cái thìa cũng vậy. | Lấy đuôi làm gối, cho bạn mượn một nửa. |
| Tắc Kè Hoa | Tàng hình được, trừ cái bụng. | Đổi chỗ nhanh hơn đổi màu. | Nằm đâu thì thành màu của chỗ đó, kể cả tay bạn. |
| Rái Cá Sóng | Nổi rất tốt, không cần bơi. | Trượt từ cửa bếp tới phòng tắm trong một hơi. | Nằm ngửa, đặt viên sỏi lên bụng, kể chuyện cho nó nghe. |
| Mèo Mây | Một đám mây đã ăn no. | Mây trước cơn gió. | Chạm vào thì như không chạm vào gì, nhưng ấm. |
| Dê Sương | Đứng trên cái ghế, cái ghế xin nghỉ. | Nhảy lên nóc tủ để lấy đà nhảy xuống. | Râu dài thêm, sương trên râu rơi chậm lại. |
| Gấu Mật | Bụng tròn như hũ mật, lắc nhẹ nghe óc ách. | Chạy trước đàn ong đúng một bước. | Ôm ai cũng dính, nên ôm hơi lâu. |
| Cụt Tuyết | Trượt bằng bụng, hãm cũng bằng bụng. | Lạch bạch nhanh tới mức trông như đang bay. | Lông dày thêm một lớp, cho bạn áp tay vào. |
| Hươu Sao | Không béo lên, chỉ là các đốm xa nhau ra. | Vụt qua một cái, như sao băng có bốn chân. | Đứng yên thì chim tưởng sừng là cành cây. |
| Rồng Than | Bụng ấm như cái lò, lúc nào cũng có con tới dựa nhờ. | Hai cánh bé đập rất hăng, chân thì vẫn chạm đất. | Than hồng âm ỉ, nướng một củ khoai thì vừa. |
| Ếch Mưa | Nhảy vào vũng nước là hết vũng nước. | Nhảy giữa hai giọt mưa mà không ướt. | Kêu nho nhỏ, nghe như mưa ngoài hiên. |
| Nhím Dâu | Quả dâu to nhất vườn, và biết đi. | Cuộn tròn lại rồi lăn, khỏi cần chạy. | Gai mềm ra rồi, giờ thì ôm được. |

Bốn loài ghép đặc biệt viết câu riêng khi loài đó vào app.

### 5.13. Nét mặt và dáng

*Tình trạng: nháp*

| Mã | Khi nào | Mặt và dáng |
|---|---|---|
| `thuong` | Đang ổn | Cười nhẹ, thở, nhìn quanh |
| `vui` | Vừa được chơi, đúng món ưa | Mắt cong, nhún |
| `them-an` | No còn 2 nấc trở xuống | Liếm mép, nhìn về phía bếp |
| `them-choi` | Vui còn 2 nấc trở xuống | Đá sỏi, lăn quả bóng tưởng tượng |
| `buon-ngu` | Khỏe còn 2 nấc trở xuống, hoặc sau 21 giờ | Mắt díp, ngáp, gật rồi giật mình |
| `lam` | Sạch còn 2 nấc trở xuống | Vết lấm trên người, gãi, tự ngửi rồi nhăn mũi |
| `ha-mieng` | Đồ ăn tới gần | Há miệng, rướn theo |
| `nhai` | Đang ăn | Má phồng |
| `no-cang` | No trên 90 | Ngậm miệng, xoa bụng |
| `che` | Gặp món chê | Lè lưỡi, nhăn mặt |
| `lim-dim` | Được vuốt | Mắt khép, nghiêng đầu |
| `doi` | Bị chọc nhiều | Phồng má, quay lưng, hé mắt nhìn lại |
| `ngac-nhien` | Bị bấm, bị nhấc | Mắt tròn, lông dựng |
| `ngu` | Đang ngủ | Cuộn tròn, thở chậm |
| `lam-viec` | Lượt làm Pomodoro | Đeo kính, ngồi bàn nhỏ |
| `mung` | Bạn xong một việc, hoặc vừa quay lại | Nhảy lên, chạy tới |

Lúc vẽ thêm sáu nét: `ngap` (ngáp), `suong` (gãi đúng chỗ), `quay-lung` (ngán, dỗi), `bi-nhac` (bị nhấc lên), `giu-nuoc` (tắm xong), và hai mắt trong bóng tối lúc tắt đèn mà nó còn tỉnh. Bảy đôi mắt và mười hai cái miệng, cộng miệng riêng của từng loài, ghép ra cả bảng. Xem ở khung G21.

### 5.14. Làm nũng

*Tình trạng: trong app. Người dùng bảo viết code và thêm thật nhiều nội dung (26/12/2026), chưa đọc duyệt từng món*

| Mã | Nó giở trò gì | Bấm vào thì |
| --- | --- | --- |
| `khoe-soi` | Nó khoe một viên sỏi rất bình thường. | Nó cất đi như của quý. |
| `tron` | Nó nấp, nhưng thò cái đuôi ra. | Nó ùa ra, tưởng bạn không thấy. |
| `ngam-ban` | Nó nhìn bạn không chớp mắt. Hình như là thi. | Nó chớp trước, thua, đòi chơi lại. |
| `nhai-day` | Nó đang nhai cái dây đèn. | Nó làm như chưa có gì xảy ra. |
| `duoi-bui` | Nó đuổi theo một hạt bụi. | Bắt được rồi! Mở tay ra thì không có gì. |
| `doi-xo` | Nó đội cái xô lên đầu rồi không ra được. | Bạn nhấc xô ra. Nó cảm ơn bằng cách đội lại. |
| `xep-hang` | Nó xếp đồ ăn thành hàng rồi đếm. | Đếm thiếu một. Nó nhìn bạn. |
| `soi-guong` | Nó làm mặt xấu với cái gương. | Trong gương có thêm bạn. Nó giật mình. |
| `lam-tuong` | Nó đứng yên giả làm tượng. | Tượng phì cười. |
| `ban-thu` | Nó dúi cho bạn một mẩu giấy vẽ nguệch ngoạc. | Trong tranh có hai người. Người to hơn là bạn. |
| `tap-ta` | Nó nâng một quả tạ làm bằng hai quả táo. | Nâng xong thì nó ăn luôn quả tạ. |
| `lam-nha` | Nó chui vào cái hộp giấy và tuyên bố đây là nhà mới. | Hộp bục đáy. Nó dọn về nhà cũ. |
| `hoc-bay` | Nó vỗ hai chân, hình như đang học bay. | Bay được đúng một gang tay. Kỷ lục mới. |
| `lam-bao-ve` | Nó canh cửa bếp, không cho ai vào. | Nó xem giấy tờ của bạn rồi cho qua. |
| `trong-cay` | Nó trồng một hạt bắp rang và ngồi đợi. | Nó dặn bạn đừng nói to, cây đang ngủ. |
| `nghe-oc` | Nó áp vỏ ốc vào tai, nghe rất chăm chú. | Nó nói lại với bạn: biển hỏi thăm bạn. |
| `dan-nhac` | Nó gõ thìa vào mọi thứ để tìm nốt hay nhất. | Nốt hay nhất là cái bụng của nó. |
| `gio-bat` | Nó giơ cái bát không lên. Nó không đói, chỉ thử thôi. | Nó úp bát xuống, coi như chưa hỏi. |
| `cuoi-mot-minh` | Nó đang cười một mình. | Nó kể lại chuyện đó. Bạn không hiểu, nhưng nó cười thêm lần nữa. |
| `ghen-chuot` | Nó lườm con trỏ chuột. | Nó quyết định làm bạn với con chuột. |

Bấm vào thì Vui thêm **5**, và trò đó hiện trong sổ. Lờ đi thì nó tự thôi.

**28 việc nó tự làm lúc bạn để yên** nằm trong `IDLES` ở `life.rs`: 10 việc con nào cũng làm, và ba việc riêng cho mỗi tính ở mục 5.5. Những việc này không ghi vào sổ.

### 5.15. Khoảnh khắc hiếm

*Tình trạng: trong app. Người dùng bảo viết code và thêm thật nhiều nội dung (26/12/2026), chưa đọc duyệt từng món*

| Nhóm | Mã | Tên | Cảnh |
| --- | --- | --- | --- |
| Ăn | `hat-hoi` | Hắt hơi | Nó hắt hơi. Miếng ăn bay lên, rồi rơi trúng miệng. |
|  | `chia-ban` | Phần của bạn | Nó bẻ đôi miếng bánh, đẩy một nửa về phía bạn. |
|  | `ngu-guc` | Ngủ gục | Đang nhai thì nó ngủ luôn, mặt úp vào bát. |
|  | `bong-bong` | Bong bóng | Nó ợ ra một cái bong bóng, rồi ngồi nhìn theo mãi. |
|  | `doi-bat` | Cái mũ mới | Nó úp bát lên đầu và tin đó là mũ. |
|  | `kien-khieng` | Của để dành | Nó giấu một miếng sau lưng. Quay lại thì kiến đã khiêng đi. |
|  | `nhai-nhip` | Nhai có nhịp | Nó nhai đúng nhịp một bài hát mà chỉ nó nghe thấy. |
|  | `hat-tieu` | Hạt tiêu | Nó cắn trúng một hạt tiêu. Cả mặt nóng bừng. |
|  | `chim-xin` | Khách không mời | Một con chim đậu xuống, xin đúng một hạt rồi bay. |
|  | `liem-guong` | Soi vào thìa | Nó thấy mặt mình trong cái thìa, lộn ngược. Nó cúi đầu chào. |
| Chơi | `bong-dinh` | Bóng ở đâu? | Quả bóng kẹt trên đầu, mà nó đi tìm khắp nơi. |
|  | `nga-dep` | Cố ý đấy | Nó vấp, lộn một vòng, rồi đứng dậy như đã tập từ trước. |
|  | `tha-nham` | Gần giống bóng | Nó tha về một chiếc giày, đặt xuống rất tự hào. |
|  | `hai-bong` | Bóng đẻ bóng | Bóng nảy lên một quả, rơi xuống hai quả. Chính nó cũng không hiểu. |
|  | `buom-dau` | Đừng thở | Một con bướm đậu lên mũi. Nó nín thở tới khi bướm bay. |
|  | `thi-bong` | Về nhì | Nó chạy thi với cái bóng của mình, và về nhì. |
|  | `an-mung` | Ăn mừng | Chưa ghi bàn nào mà nó đã chạy một vòng ăn mừng. |
|  | `chong-mat` | Chóng mặt | Nó đuổi theo cái đuôi năm vòng, rồi cả căn phòng quay tiếp. |
|  | `tu-choi` | Trốn tìm một mình | Nó tự trốn, tự đi tìm, rồi mừng rỡ khi tìm ra mình. |
| Tắm | `rau-bot` | Cụ già | Bọt dính thành bộ râu. Nó vuốt râu, gật gù. |
|  | `vit-la` | Vịt lạ | Một con vịt lạ bơi ngang bồn tắm, không nói gì. |
|  | `toc-dung` | Kiểu tóc mới | Bọt dựng đứng trên đầu. Nó đòi để nguyên vậy đi ngủ. |
|  | `hat-tam` | Ca sĩ phòng tắm | Nó hát một bài, chỉ có một chữ, từ đầu tới cuối. |
|  | `cau-vong` | Cầu vồng nhỏ | Nước bắn lên thành một cái cầu vồng vừa đúng cỡ của nó. |
|  | `khan-choang` | Đức vua | Nó quấn khăn tắm quanh vai và đi lại rất chậm. |
|  | `ban-lai` | Bắn trả | Nó phồng má, rồi phun nước về phía bạn. Trúng cái đèn. |
|  | `thuyen-xa-phong` | Ra khơi | Nó thả miếng xà phòng xuống nước và vẫy tay chào con tàu. |
| Ngủ | `noi-mo` | Nói mơ | Nó nói mơ tên một món ăn, rồi nhai trong lúc ngủ. |
|  | `mong-du` | Đi dạo | Nó mộng du một vòng quanh phòng, rồi về đúng chỗ cũ. |
|  | `bong-mui` | Bong bóng mũi | Một cái bong bóng phồng lên ở mũi, xẹp xuống, rồi lại phồng lên. |
|  | `chay-mo` | Chạy trong mơ | Bốn chân nó đạp đạp. Chắc trong mơ nó đang thắng. |
|  | `sao-roi` | Sao rơi | Có sao rơi ngoài cửa sổ. Nó ước một điều, và nhìn sang bếp. |
|  | `om-goi` | Ôm gối | Nó ôm cái gối chặt tới mức cái gối thành hình số tám. |
|  | `hat-ru` | Hát ru ngược | Nó hát ru bạn. Hát được nửa câu thì nó ngủ trước. |
|  | `dem-cuu` | Đếm cừu | Nó đếm cừu tới ba. Con thứ tư quay lại nhìn nó. |
| Vuốt | `ngu-tren-tay` | Ngủ trên tay | Đang được vuốt thì nó ngủ luôn. |
|  | `vuot-lai` | Tới lượt bạn | Nó giơ chân lên, vuốt lại con trỏ chuột. |
|  | `tang-la` | Một chiếc lá | Nó đi lấy một chiếc lá, đặt xuống trước mặt bạn. |
|  | `nam-ngua` | Cái bụng | Nó lăn ngửa ra, chìa bụng, và đợi. |
|  | `rung-nha` | Rù rù | Nó rù rù to tới mức cái cốc trên bàn cũng rung. |
|  | `giu-tay` | Khoan đã | Bạn định thôi thì nó níu lại. Thêm một chút nữa thôi. |
|  | `hoa-no` | Nở hoa | Một bông hoa bé xíu mọc lên trên đầu nó, rồi ngượng nên cụp lại. |
|  | `nhin-lau` | Nhìn nhau | Nó nhìn bạn rất lâu. Không có gì cả, nó chỉ thích nhìn vậy thôi. |
|  | `giat-tinh-dien` | Tích điện | Vuốt nhiều quá, lông nó dựng lên. Chạm mũi thì nghe tách một cái. |

Thấy rồi thì dán vào sổ, bấm vào là xem lại. Chưa thấy thì trong sổ là một bóng mờ, kèm gợi ý gặp được lúc làm việc gì.

### 5.16. Trò học được

*Tình trạng: trong app. Người dùng bảo viết code và thêm thật nhiều nội dung (26/12/2026), chưa đọc duyệt từng món*

| Số ngày bên nhau | Mã | Trò | Nó làm gì |
| --- | --- | --- | --- |
| 1 | `nho-ten` | Nhớ tên | Gọi tên thì nó quay lại nhìn bạn. |
| 3 | `dap-tay` | Đập tay | Nó giơ chân lên, đợi con trỏ của bạn. |
| 5 | `chao` | Vẫy chào | Chào cả hai tay, vì chào một tay thì ngã. |
| 7 | `lan-tron` | Lăn tròn | Lăn một vòng, đứng dậy đúng chỗ cũ. |
| 10 | `giu-thang-bang` | Giữ thăng bằng | Đặt gì lên đầu nó cũng giữ được, trong ba giây. |
| 14 | `gia-vo-ngu` | Giả vờ ngủ | Ngáy rất to, và hé một mắt xem bạn có tin không. |
| 20 | `ao-thuat` | Ảo thuật | Nó làm một viên kẹo biến mất. Kẹo vào bụng nó. |
| 30 | `mua` | Điệu nhảy riêng | Nó tự nghĩ ra điệu này, và không ai được sửa. |
| 45 | `bat-chuoc` | Bắt chước bạn | Nó đeo kính, nhìn màn hình, thở dài. Giống lắm. |
| 60 | `mang-bong` | Mang bóng tới | Nó đặt quả bóng trước mặt bạn rồi lùi lại hai bước. |
| 80 | `phao-hoa` | Pháo giấy | Nó để dành giấy vụn cả tháng cho đúng lúc này. |
| 100 | `ve-ban` | Vẽ chân dung bạn | Bạn có hai mắt, một nụ cười, và rất nhiều tay. |

Bấm vào tên trò trong trang của nó thì nó diễn. Hai ý cũ chưa làm: nhảy theo nhạc đang mở, và rê chuột thành vòng tròn để nó lăn.

### 5.17. Trò chơi ngắn

*Tình trạng: trong app. Người dùng bảo viết code và thêm thật nhiều nội dung (26/12/2026), chưa đọc duyệt từng món*

| Mã | Trò | Dài | Chơi thế nào | Hụt thì |
|---|---|---|---|---|
| `nem-bong` | Ném bóng | Tới khi bóng dừng | Quăng bóng bằng chuột, nó chạy theo đội đầu, nhiều nhất 14 lần. Bấm vào bóng đang bay thì nó hăng lên, đội thêm được | Bóng lăn trên sàn, quăng lại |
| `hung-qua` | Hứng quả | **40** giây | Đưa chuột sang trái phải, nó chạy theo hứng quả rơi | Quả rơi xuống cỏ, chơi tiếp. Trúng chiếc giày thì nó choáng một chút |
| `nhay-may` | Nhảy mây | **40** giây | Nó tự nhún, chuột lái trái phải để lên cao. Mây cầu vồng thì bật cao hơn | Zét bay ra đỡ, hết ván |
| `doan-ben` | Đoán bên | **5** lượt | Nó sắp nhảy sang trái hay phải? Nó liếc vài cái để đánh lừa, cái liếc cuối cùng là thật | Nó cười |
| `trao-vo` | Tráo vỏ ốc | **5** lượt | Nó trốn dưới một vỏ ốc, theo dõi xem vỏ nào. Lượt sau tráo nhanh hơn | Nó thò đầu ra ở chỗ khác |
| `nho-tieng` | Nhớ tiếng | Tới khi sai | Nó hát vài nốt, bấm lại đúng thứ tự. Mỗi lần đúng thì thêm một nốt. Có cả ánh sáng nên không cần bật tiếng | Nó hát lại từ đầu |

- Cả sáu trò có trong app cùng lúc với nhà của thú. Trò nào cũng ghi kỷ lục, xem trong sổ.
- Trò nào cũng chơi được bằng phím.
- Con thú vào trò với đúng dạng, màu và đồ đang mặc.

### 5.18. Đồ mặc và đồ phòng

*Tình trạng: trong app. Người dùng bảo viết code và thêm thật nhiều nội dung (26/12/2026), chưa đọc duyệt từng món*

**Ba đường có đồ đeo.** 18 cái mở bằng cách chăm, 19 cái là quà lên Level (mục 3.12), 8 cái bán ở Shop (mục 3.6), mỗi cái chỉ có một đường. Trước ngày 26/12/2026 thì không bán cái nào; người dùng xin thêm đồ đeo vào Shop. Không cái nào cần làm liên tục, cái nào cũng ghi rõ còn thiếu bao nhiêu. Mở một lần thì con nào đeo cũng được, mỗi con một mũ, một kính, một món ở cổ.

| Chỗ | Mã | Món | Mở khi |
| --- | --- | --- | --- |
| Mũ | `mu-dau-bep` | Mũ đầu bếp | Cho nếm 12 món khác nhau |
|  | `mu-la` | Mũ lá | Mở 3 túi thám hiểm |
|  | `bang-do` | Băng đô | Chơi mỗi trò một ván |
|  | `mu-ngu` | Mũ ngủ | Tự tay tắt đèn 7 tối |
|  | `vong-hoa` | Vòng hoa | Quét 8 đống phân, hoa mọc lên từ đó |
|  | `mu-phi-hanh` | Mũ phi hành | Nhảy qua 25 đám mây trong một ván |
|  | `mu-sinh-nhat` | Mũ sinh nhật | Nuôi con đầu tiên tới lớn |
|  | `vuong-mien` | Vương miện | Ở bên một con đủ 25 ngày |
|  | `quang-sao` | Vòng sao | Dán 30 khoảnh khắc vào sổ |
| Kính | `kinh-boi` | Kính bơi | Tắm 10 lần |
|  | `kinh-ram` | Kính râm | Hứng 30 quả trong một ván |
|  | `kinh-mot-mat` | Kính một mắt | Đoán đúng cả 5 lần |
|  | `kinh-tron` | Kính tròn | Dán 8 khoảnh khắc vào sổ |
| Cổ | `khan-do` | Khăn đỏ | Ở bên nhau ngày đầu tiên |
|  | `no-cham-bi` | Nơ chấm bi | Vuốt lâu 10 lần |
|  | `chuong-co` | Chuông cổ | Hưởng ứng 6 lần nó làm nũng |
|  | `khan-len` | Khăn len | Ở bên một con đủ 10 ngày |
|  | `huy-chuong` | Huy chương | Nuôi lớn 4 con |
| Mũ | `mu-ech` | Mũ ếch | Level 4 |
|  | `mu-phu-thuy` | Mũ phù thủy | Level 10 |
|  | `tai-nghe` | Tai nghe mèo | Level 17 |
|  | `sung-ky-lan` | Sừng kỳ lân | Level 27 |
|  | `mu-cao-boi` | Mũ cao bồi | Level 21 |
|  | `mu-len` | Mũ len | Level 34 |
|  | `mu-cuop-bien` | Mũ cướp biển | Level 49 |
|  | `sung-rong` | Sừng rồng | Level 64 |
|  | `nguyet-que` | Vòng nguyệt quế | Level 69 |
|  | `non-la` | Nón lá | Shop, 90 xu |
|  | `mu-nam` | Mũ nấm | Shop, 120 xu |
|  | `tai-tho` | Băng đô tai thỏ | Shop, 220 xu |
| Kính | `kinh-tim` | Kính trái tim | Level 6 |
|  | `kinh-pixel` | Kính ô vuông | Level 13 |
|  | `kinh-sao` | Kính ngôi sao | Level 26 |
|  | `kinh-3d` | Kính 3D | Level 39 |
|  | `kinh-mat-meo` | Kính mắt mèo | Level 54 |
|  | `kinh-hoa` | Kính bông hoa | Shop, 100 xu |
|  | `kinh-cau-vong` | Kính cầu vồng | Shop, 180 xu |
| Cổ | `ca-vat` | Cà vạt | Level 9 |
|  | `ao-choang` | Áo choàng | Level 20 |
|  | `vong-hat` | Vòng hạt gỗ | Level 31 |
|  | `vong-den` | Vòng đèn nháy | Level 44 |
|  | `khan-sao` | Khăn choàng sao | Level 59 |
|  | `khan-ran` | Khăn rằn | Shop, 90 xu |
|  | `vong-co-hoa` | Vòng cổ hoa | Shop, 140 xu |
|  | `phao-boi` | Phao bơi | Shop, 260 xu |

**Đồ phòng, bán bằng xu.** *Tình trạng: nháp, chưa có code.*

| Chỗ | Mã | Món | Xu |
|---|---|---|---|
| Lưng | `balo-la` | Ba lô lá | 160 |
| | `ao-mua` | Áo mưa | 180 |
| | `canh-giay` | Cánh giấy | 260 |
| Tường | `tuong-soc` | Tường sọc | 100 |
| | `tuong-may` | Tường mây | 120 |
| | `tuong-dem-sao` | Tường đêm sao | 240 |
| Sàn | `san-go` | Sàn gỗ sáng | 120 |
| | `tham-tron` | Thảm tròn | 90 |
| Đèn | `den-hinh-nam` | Đèn hình nấm | 110 |
| Bóng | `bong-len` | Bóng len | 50 |
| | `bong-bay` | Bóng bay | 80 |
| Xà phòng | `xa-phong-bay-mau` | Xà phòng bảy màu | 60 |

**Hai món trong phòng tự có khi đủ điều kiện:** vịt bồn tắm sau 10 lần tắm, và khung ảnh trên tường sau 12 khoảnh khắc trong sổ (bấm vào là mở sổ).

## 6. Gói 1 chơi được bao lâu

Số này từ một mô phỏng viết lại ngày 26/12/2026 theo luật lớn mới: 60 lượt chơi ảo dài 3 năm cho mỗi nhịp làm việc, mỗi ngày mở đảo bốn lần. Số trong bảng là giá trị đứng giữa. Người chơi ảo chia đều năng lượng cho thám hiểm và nuôi thú, thấy đường mới thì để dành xu, còn lại mua món rẻ nhất trước. Hãy đọc nó như ước lượng về nhịp, không phải lời hứa về độ vui.

| Mốc, số ngày sau khi mở đảo | Nhịp nhẹ, 10 năng lượng một ngày thường | Nhịp vừa, 22 | Nhịp nặng, 34 |
|---|---|---|---|
| Con đầu tiên lớn | 3 | 3 | 3 |
| Mở Rừng Đèn Lồng | 15 | 5 | 5 |
| Mở Bãi Thủy Triều | 72 | 31 | 22 |
| Mở Đỉnh Mây Ngủ | 170 | 77 | 50 |
| Đủ 24 đồ lạ | 226 | 101 | 66 |
| Gặp đủ 12 loài | 278 | 129 | 88 |
| Thấy đủ 8 hoa văn | 361 | 163 | 93 |
| Thấy đủ 10 màu | 676 | 254 | 162 |
| Mua hết 36 món và 8 ô đất | 841 | 381 | 247 |
| Lấp nửa trang "loài nhân hoa văn", 48 trên 96 ô | 530 | 236 | 156 |
| Xu từ thám hiểm và hộp Level sau một năm | 8.100 | 17.700 | 27.400 |

- **Luật lớn mới gần như không làm chậm game.** Chạy cùng người chơi ảo đó với luật cũ (cho ăn liền 8 lần là lớn) thì các mốc mở vùng, đồ lạ và xu lệch vài ngày trở lại. Riêng cách "chỉ con ở nhà mới lớn được" thì gặp đủ loài chậm gần gấp đôi ở nhịp vừa, nên con non ngoài đảo vẫn ăn món ngon được.
- Nhịp vừa ứng với khoảng 5,5 giờ Task mỗi ngày, cùng con số đang dùng trong development note.
- **Vùng, loài và đồ lạ cạn sau khoảng bốn tháng ở nhịp vừa.** Vì vậy cần một gói mới cỡ mỗi **ba** tháng. Nếu lâu không có gói mới thì phần ghép gen vẫn còn chỗ chơi.
- **Vòng chăm cạn nhanh hơn vùng mới:** ghé ba lần một ngày là khoảng 10 việc chăm, nên cứ một hai ngày gặp một cảnh, 44 cảnh hết sau khoảng hai tới ba tháng (ước tính, chưa chạy thử). 12 trò học được hết sau 100 ngày với mỗi con. Đây vẫn là chỗ nên thêm nội dung trước tiên, vì mỗi cảnh nhỏ và rẻ hơn một vùng mới.
- Trang "loài nhân hoa văn" có 96 ô. Ở nhịp vừa, người chơi ảo lấp được khoảng 64 ô sau một năm. Nếu chơi thật mà thấy bế tắc thì làm sớm Phấn gen (mục 8).
- Mô phỏng chưa tính widget trong Shop, đồ mặc, món ngon cho thú đã lớn, nét lạ, tính, thủy triều, khách, nhuộm đồ, đêm hội và quà từ thành tích.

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

- **Thú bước ra desktop:** con ở nhà đi dọc mép dưới màn hình như Zét, thả vào cửa sổ nào thì ngồi lên đó.
- **Bạn tới chơi:** một con ngoài đảo gõ cửa, hai con chơi với nhau, mỗi cặp tính nết ra một cảnh khác.
- **Nấu ăn:** ghép hai món thường ra một món lạ.
- **Mùa:** Tết, hè, Trung thu, Giáng sinh. Đồ theo mùa ra nhiều hơn trong mùa, hết mùa vẫn gặp ở Sạp, và năm sau lại tới. Không có món nào "chỉ hôm nay".
- **Máy ảnh:** chụp nhà hay đảo, dán vào sổ.
- **Thú trên điện thoại:** đã làm ngày 26/12/2026, là widget Nuôi thú ở màn hình chính.

## 9. Thứ tự dựng

Người dùng đã chốt thứ tự: ba luật nhắc Habit, Gift jar, thành tích, rồi tới game. Ngày 26/12/2026 người dùng chốt làm nhà của thú trước Rừng Đèn Lồng.

| Bản | Có gì | Để biết điều gì |
|---|---|---|
| 0.1, đã có | Năng lượng, hai loài đầu, ấp, cho ăn bằng nút; thám hiểm Đồng Lá Non với một đội và sáu đồ lạ, chưa có trứng; tám món cửa hàng; hai ô đất đầu | **Đã có câu trả lời:** người dùng thấy chán. Thú đứng yên, không có gì để làm với nó |
| **0.2, nhà của thú**, đã có code | Bốn phòng, bốn thanh, kéo thả đồ ăn, tắm, tắt đèn, ném bóng, vuốt, mắt nhìn theo chuột, nét mặt, Zét trông hộ, ngồi làm cùng lúc Pomodoro. Thú ngoài đảo biết đi lại | Có tự nhiên muốn ghé nó không? Ghé xong có quay lại việc được không? |
| **0.3, lớn theo cách chăm**, viết code cùng lúc với 0.2 | Tuổi nhỡ, nhiều nhất 2 món ngon mỗi ngày, bốn dạng, năm trò chơi ngắn, làm nũng, khoảnh khắc hiếm, thân và trò học được, cuốn sổ. Kèm theo từ các bản sau: trứng lạc của sáu loài, 24 chuyện nhỏ, 18 đồ đeo | Có tò mò nó lớn thành gì không? Sau hai tuần còn thấy cảnh mới không? |
| **0.4, tủ đồ** | Đồ phòng và đồ trên lưng bán bằng xu, đồ đeo từ thành tích, nhại giọng | Xu có chỗ tiêu đáng không? |
| 0.5 | Rừng Đèn Lồng, đội 2 | Có con mới thì có háo hức nuôi lại từ đầu không? |
| 0.6 | Gen và ghép đôi, sổ đầy đủ | Vòng dài có cuốn không? |
| 0.7 | Góc và khách, các ô đất còn lại, nhuộm đồ, đêm hội, món trang trí mở từ thành tích | Hòn đảo có thành chỗ của mình không? |
| 0.8 | Hai vùng sau, ghép đặc biệt, chuyện nhỏ | Hết Gói 1 |

- **Nhại giọng ở bản 0.4:** nhấn giữ để nói tối đa **5** giây, nó nhại lại bằng giọng the thé. Tiếng thu chỉ nằm trong bộ nhớ, phát xong là xóa, không lưu và không gửi đi đâu.
- **Mỗi bản dùng thật ít nhất hai tuần** rồi mới làm bản sau. Riêng 0.2 và 0.3 gộp làm một, vì người dùng muốn thật nhiều nội dung ngay (26/12/2026). Nếu chơi thật mà không thấy muốn ghé thì dừng lại sửa cảm giác chạm, đừng thêm nội dung để che.
- Bản 0.1 dùng hai tuần ở nhịp vừa thì được khoảng 1.100 tới 1.300 xu, nhịp nhẹ khoảng 420 tới 570. Phần dư để dành cho các bản sau và cho widget trong Shop.
- Sạp mỗi ngày đã có từ 26/12/2026 cùng với Shop, sớm hơn dự tính.

**Hỏi lại sau 4 và 10 tuần:** "Con thú có làm bạn xao nhãng không?" Máy tự đếm số lần mở và số phút trong nhà và trên đảo để người dùng xem cùng câu hỏi đó; số này chỉ nằm trên máy của họ.

## 10. Cho người viết code

**Dữ liệu phải lưu.** Theo [ADR 0002](adr/0002-sqlite-moi-may-gop-theo-tung-o.md): lưu sự việc, không lưu số dư. Năng lượng và xu đều tính lại được.

- Lúc mở đảo lần đầu.
- Trứng: từ đâu, cha mẹ nào, gen, tính, nét lạ, lúc đặt vào ổ. Gen là sự việc cố định của con đó, lưu lại chứ không bốc lại.
- Từng món ngon đã ăn: con nào, món nào, lúc nào.
- Con nào đang ở nhà, và từng lúc đổi.
- Từng việc chăm: con nào, việc gì, lúc nào. Vuốt thì ghi nhiều nhất một lần mỗi giờ. Bốn thanh, ba số đếm và số ngày bên nhau đều tính lại từ đây.
- Dạng của con đã lớn, ghi lại ngay lúc nó lớn. Sau này đổi luật thì con cũ vẫn giữ dạng của nó.
- Khoảnh khắc đã thấy, món đã thử, đồ đang mặc, đồ đang bày trong phòng.
- Từng chuyến: đội, vùng, độ dài, lúc đi, lúc nhận.
- Từng lần mua, trả lại, nhuộm, mở vùng, mở đêm hội; đồ đang đặt ở đâu; món đang giữ ở Sạp.
- Thành tích đã nhận. Quà lên Level thì không ghi, tính lại từ XP (mục 3.12).
- Tên người chơi đặt cho thú.

**Riêng phần chăm thú**

- Ước chừng 10 tới 15 việc chăm mỗi ngày, vài nghìn dòng mỗi năm. Backend chọn cách gọn hơn nếu cần, như gộp việc của những ngày đã qua thành một dòng cho mỗi con mỗi ngày. Các con đã lớn không cần việc chăm cũ để tính gì ngoài số ngày bên nhau.
- Kỷ lục trò chơi ngắn tính từ điểm của từng lần chơi đã ghi, nên hai máy cùng một kỷ lục.
- Dữ liệu từ bản 0.1: mỗi lần cho ăn cũ là một món ngon. Con đã ăn đủ 8 lần vẫn là con lớn, dạng Gốc. Lần đầu mở bản mới thì con nở gần nhất đã có tên vào nhà, và người chơi đổi được. Con chưa có tên đứng ngoài đảo, trên đầu có tấm biển "Đặt tên".
- Việc nào làm bằng kéo thả thì cũng phải làm được bằng bấm hoặc bàn phím: bấm vào món thì nó tự tới ăn.
- Widget nằm trên màn hình cả ngày, nên phải nhẹ: chuột ra khỏi widget thì mắt thôi nhìn theo, widget bị che hay thu nhỏ thì hoạt ảnh dừng.
- Món ưa, món chê, chỗ thích gãi, món thèm hôm nay, lúc nào làm nũng, khoảnh khắc nào ra đều bốc từ mã của con thú và số thứ tự việc, để hai máy ra như nhau.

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
| Thanh No đầy lúc 8 giờ, không làm gì tới 13 giờ | Còn 65, là 3 nấc |
| Như trên, trong đó có 2 giờ chạy lượt làm Pomodoro | Còn 79, là 4 nấc |
| Thanh No đầy lúc 8 giờ, không ai chăm tới 22 giờ | Còn 25, là 1 nấc, và đứng ở đó |
| Không ai chăm suốt 25 giờ | Zét trông hộ: mọi thanh có ít nhất 3 nấc |
| Không ai chăm suốt ba tháng | Y như dòng trên |
| Thanh No đang 92, đưa món no | Nó quay mặt đi, không ghi gì |
| Đưa món nó chê, là món ngon | Nó nhè ra, không mất năng lượng, không tính là đã ăn |
| Con bé ăn 2 món ngon trong một ngày, đưa món thứ ba | Không nhận nữa tới 4 giờ sáng hôm sau |
| Lúc ăn món ngon thứ 8: vặt 1, chơi 8, vuốt và tắt đèn 5 | Dạng Lanh |
| Lúc ăn món ngon thứ 8: vặt 6, chơi 8, vuốt và tắt đèn 7 | Dạng Gốc |
| Con non ngoài đảo ăn đủ 8 món ngon | Dạng Gốc |
| Chăm nó 3 ngày rời nhau trong một năm | Số ngày bên nhau là 3, biết đập tay |
| Có 4 đồ lạ ở Đồng Lá Non | Rừng Đèn Lồng và đội thứ hai mở luôn, không tốn xu |
| Mua ở Sạp giá 75 xu rồi trả lại | Nhận 75 xu, và món đó không lên Sạp nữa |
| Đội về lúc 10 giờ, ba tháng sau mới mở | Túi còn nguyên |
| Một Habit có 100 ngày làm, rải trong hai năm | Có thành tích Một trăm ngày |
| Lên Level 10 | Hộp có 150 xu, có luôn widget Hũ quà và Mũ phù thủy |
| Mua widget Hũ quà 100 xu từ Level 6, rồi lên Level 10 | 100 xu tự về ví, widget vẫn dùng được |
| Tới Level 5 trên hai máy khi mất mạng, cả hai cùng đặt trứng Cú Đèn vào ổ | Vẫn là một quả trứng |
| Đang ở Level 12, chưa từng mở đảo | Đã có mọi quà và hộp xu tới Level 12, mua được đồ ở Shop |
| Máy mới, chưa làm gì | 40 xu |
| Xong một việc 40 XP, là việc đầu tiên trong ngày | Thêm 9 xu: 4 vì XP, 5 vì ngày có làm |
| Trả lại icon mua ở Shop trong lúc đang dùng | Nhận đủ xu, app về icon gốc |

## 11. Còn để ngỏ

1. **Nghe lại sau khi chơi thật:** chỉ một con ở nhà mỗi lúc; thanh Sạch chỉ vơi vì ăn, chơi và đi xa; có phân để dọn. Ba chỗ này mình tự quyết, đã nói với người dùng và chưa bị phản đối.
2. **Đọc duyệt nội dung đã vào app:** 30 món ăn, 44 khoảnh khắc, 20 trò nũng, 12 trò học, 45 đồ đeo, 42 chuyện, 12 loài mới, dạng Gốc, 25 hình nền, 14 ảnh bìa mới, 11 kiểu thẻ mới. Sửa lời ở `core/src/isle/life.rs` và `pack.rs`; mã thì giữ nguyên.
3. **Trước bản 0.5:** duyệt Rừng Đèn Lồng, ba loài và sáu đồ lạ của vùng đó.
4. **Lúc nào cũng được:** xem lại 24 thành tích và bốn bí mật ở mục 5.9. Đã có code, đổi điều kiện hay tên thì sửa ở `core/src/wins.rs`.
5. **Trước bản 0.8:** viết 12 chuyện của bốn loài ghép đặc biệt.
6. **Hình vẽ:** 14 loài trong app đều có đủ bốn dạng, ba tuổi, mọi nét mặt và đồ đeo ở cỡ lớn. Hình của bốn loài ghép đặc biệt chưa vẽ.
7. **Chưa đo được:** cảm giác kéo thả bằng chuột có vui không. Cách rẻ nhất để biết trước là chơi thử [bản web của Pou](https://www.coolmathgames.com/0-pou), bản đó cũng dùng chuột.
