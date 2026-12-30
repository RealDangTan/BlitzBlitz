# Bối cảnh BlitzBlitz

Cập nhật 24/12/2026. Từ viết hoa có nghĩa như trong [GLOSSARY.md](../GLOSSARY.md). Lý do của các quyết định kỹ thuật nằm trong [adr/](adr/). Luật chi tiết của Task, Habit, XP và Result nằm trong [development-note.md](development-note.md); đọc file đó trước khi làm các phần này. Thành tích và game nuôi thú nằm trong [game-nuoi-thu.md](game-nuoi-thu.md).

## Vì sao có app này

Từ nhỏ người dùng đã muốn một app theo dõi cuộc sống và biến nó thành level, kỹ năng, huy hiệu, như một mạng xã hội nhưng để tự tốt lên. Vì vậy phần lên level là lý do app tồn tại, không phải đồ trang trí. Quản lý Task vẫn là tính năng chính; Habit đứng bên cạnh.

Một nỗi đau cụ thể cần giải quyết: người mới đi làm có nhiều dự án nhưng quên ghi lại, tới lúc viết CV thì không nhớ.

**Slogan: "Lightweight self-tracker"**, tức là một hệ thống quản lý bản thân siêu nhẹ (người dùng chốt 26/12/2026). README trên GitHub viết toàn bộ bằng tiếng Anh, theo ý người dùng kể cùng ngày:

- Tasks và Habit gom những gì các app như TickTick hay Atoms làm tốt vào một chỗ.
- Board là cuốn sổ tay đi thực địa: ý vừa lóe lên thì ghi ngay, rồi biến thành Task tại chỗ để làm luôn, không chần chừ. Nó dành cho thời ai cũng có nhiều dự án cá nhân.
- Profile là nơi khoe và nhìn lại mình: đã làm được gì, CV ra sao, các Task ảnh hưởng thế nào tới sự nghiệp. Nó sinh ra vì mọi người làm nhiều nhưng lười ghi lại.
- Mọi thứ lưu trên máy. Muốn có đám mây thì người dùng tự dựng. Đây là điểm cần nhấn mạnh khi giới thiệu app.
- Phần ủng hộ tác giả nằm ở đầu README: ba nút ngay dưới ảnh bìa, và mục đầy đủ có mã QR ngay sau đoạn giới thiệu (người dùng yêu cầu 30/12/2026).

## Bốn màn

Rail bên trái luôn hiện, theo thứ tự Tasks, Habit, Board, Profile, và cài đặt ở dưới cùng; thanh tab trên điện thoại cũng theo thứ tự đó (người dùng đổi ngày 24/12/2026). Chỉ tab đang mở có màu nền, phủ kín ô và không bo góc; các ô khác không có nền, chỉ ngăn nhau bằng vạch. Tab Profile hiện Avatar của người dùng thay cho icon. Mở app là vào thẳng Inbox, trừ lần đầu tiên.

| Màn | Có gì |
|---|---|
| **Tasks** | All, Inbox, Today ghim trên cùng, rồi các Task folder; Archive nằm ở đáy dock, cùng chỗ cho Someday và Dropped (chưa vẽ). Kiểu xem: list, Kanban (mặc định, mỗi Section một cột), priority matrix, lịch theo ngày, tháng hoặc năm |
| **Habit** | Bong bóng to theo số ngày làm đủ trong 7, 30 hoặc 365 ngày qua, gom theo section. Không có dock |
| **Board** | Mặt vẽ với 8 món công cụ, xếp theo thư mục. Bấm một thư mục thì mọi board trong đó hiện thành lưới |
| **Profile** | Main, rồi các Project hiện thành lưới Pinterest |

## Hành vi đã chốt

**Task**
- Thêm nhanh: gõ rồi Enter. Không chọn gì thì Effort là 15 phút, Priority là None, không có ngày. App nhớ Effort đó là mặc định chứ không phải người dùng chọn.
- Thanh Add task: dấu + ở đầu là đính kèm (ảnh, file, board, link); ba nút ở cuối là giọng nói, ngày, ma trận. Mỗi thứ đã chọn thành một chip có dấu x ở bên trong, phía phải. Nút ma trận mở một priority matrix nhỏ: chỉ có 2 trục và 1 hình tròn để gạt, lên cao là quan trọng hơn, sang phải là tốn effort hơn. Gạt một lần là chọn cả Priority lẫn Effort, nên không có nút Priority riêng.
- Ngày của Task là Planned date (định làm): một ngày hoặc một khoảng liền nhau, như 24 – 27/12. Deadline (hạn chót) là ô riêng, tùy chọn. Chỉ việc quá Deadline mới là việc trễ.
- Ngày và giờ của Task luôn chọn bằng picker, không bắt gõ (người dùng yêu cầu 24/12/2026). Bảng chọn ngày có lịch và vài ngày chọn nhanh, dưới đó là bốn dòng Giờ, Nhắc, Lặp lại, Hạn chót, mỗi dòng mở một trang riêng. Giờ và phút là hai bánh xe để cuộn, phút đi từng 1 (người dùng yêu cầu 25/12/2026). Bánh xe quay vòng: hết 23 lại tới 0, hết 59 lại tới 00; bấm đúp vào giờ hoặc phút thì gõ số được (người dùng yêu cầu 26/12/2026). Trang Giờ đọc từ trái sang: Bắt đầu, Kéo dài, Kết thúc; bánh xe Kết thúc chỉ hiện khi việc có giờ kết thúc. Đổi giờ bắt đầu thì giữ nguyên độ dài, và không qua nửa đêm. Mọi chỗ chọn giờ có nút Bây giờ và các nút cộng thêm phút, chỉ cộng, không có trừ (người dùng yêu cầu 26/12/2026).
- Ngoài xong và xóa, một Task còn có thể để sau (Someday) hoặc thôi không làm (Dropped). Cả hai đều lấy lại được.
- Chọn nơi để task: danh sách hiện đúng các Task folder như ở dock, mở ra là các Section bên trong.
- Mô tả viết bằng Markdown, ngay dưới tên task. Gõ tới đâu hiện định dạng tới đó, và dán ảnh thẳng vào được. Trong thanh Add task, ô này cao lên khi bấm vào, và có nút phóng to để viết gần kín màn.
- Task có ảnh trong mô tả thì ảnh đầu tiên thành ảnh bìa của thẻ.
- Ảnh và file đưa vào Tasks bằng nút chọn, bằng cách dán, hoặc kéo từ ngoài vào. Tasks và ghi chú nhận mọi loại file tới 8 MB; Board và ảnh của Habit chỉ nhận ảnh. Ảnh HEIC (iPhone) và TIFF chưa đọc được, app nói rõ file nào bị bỏ. Bảng "All" cũng hiện ảnh và ghi chú, ở cột của Task folder chứa chúng. Ảnh và file kéo xếp thứ tự được, xen giữa các task (người dùng yêu cầu 25/12/2026); khi nhóm theo thứ khác Section thì ảnh và file đứng ở cột riêng và chưa xếp được.
- Tag do người dùng tự đặt tên, icon và màu, thêm bằng nút "+ Add tag" trong bảng chi tiết. Một task mang được nhiều tag.
- Tick xong thì task rời danh sách ngay và vào Archive. Archive xếp theo ngày xong; bỏ tick ở đó thì task về chỗ cũ.
- Thêm bằng giọng nói: nói thẳng vào thanh Add task, không có thẻ riêng (người dùng yêu cầu 26/12/2026). App đọc ra ngày, giờ, hạn, Priority, Effort, Task folder, Section và tag, điền thành chip ngay trong thanh. Nói xong thì sửa tiếp hoặc bấm thêm, như một task gõ tay; app không tự thêm. Phần đọc này chạy trên máy nên không cần AI hay mạng; có AI thì nó đọc lại cho kỹ hơn ở phía sau. Một câu có nhiều việc thì AI tách thành nhiều task, hiện cả trong thanh và thêm cùng một lượt; không nhét việc này vào mô tả của việc kia. Trong lúc AI đọc, bấm chỗ khác, sang màn khác hay thêm luôn đều không làm mất câu nói: kết quả vẫn về đúng thanh hoặc đúng task đó. Chỉ nút Bỏ, hay Escape lúc còn đang nói, mới hủy (người dùng yêu cầu 26/12/2026). Nghe qua API thì chữ hiện dần trong lúc nói. Nghe bằng gói trên máy (mặc định) hoặc qua API, chuẩn hơn và rất rẻ, theo [ADR 0007](adr/0007-ai-va-nghe-qua-api.md). Trên Android chỉ có đường API. Nói tiếng Việt, tiếng Anh hay chen cả hai trong một câu đều được, không theo ngôn ngữ giao diện (người dùng yêu cầu 26/12/2026).
- Dán chữ vào cuối ô tên của thanh Add task thì app cũng đọc như một câu nói, để dùng được phần nghe của app khác như ChatGPT trên PC (người dùng chốt 26/12/2026). Chỉ đọc trên máy, không gửi cho AI. Ctrl+Z trả lại nguyên chữ đã dán. Gõ tay thì app không tự đọc, chữ nào ra chữ đó.
- Thanh trên có Group by và Filter. Group by chia nhóm theo Section, Priority, ngày, Effort hoặc tag, và chọn luôn cách sắp xếp bên trong. Kéo task sang nhóm khác là đổi thuộc tính đó. Dock của Tasks không có nút sắp xếp riêng.
- Phím “Tìm” (mặc định Ctrl K) là nhảy vào ô tìm, ở cả Tasks và Board. Đổi phím này hay phím “Thêm task” trong Cài đặt thì hai màn theo phím mới.
- Inbox, Today, All và từng Task folder nhớ cách sắp xếp riêng, và cách đó đồng bộ sang máy khác. Kéo một task, ghi chú, đếm ngày, ảnh hay file là nó nằm đúng chỗ vừa thả, ở kiểu xếp nào cũng vậy: lần kéo đầu giữ nguyên thứ tự đang thấy rồi chuyển nơi đó sang "Tự kéo", hoàn tác được trong một lần bấm.
- Thứ tự tự kéo của Today, và của All khi không chia theo Task folder, là thứ tự riêng, không làm xáo trộn bên trong Task folder.
- Mọi danh sách mặc định xếp theo Priority, không xếp theo XP. Today xếp: Pick (tối đa 3 việc trọng tâm), việc tới hoặc quá Deadline, việc còn lại theo Priority, một dòng thu gọn "4 việc từ hôm trước", rồi Habit chưa làm.
- Priority matrix là một bản đồ để ngắm và suy ngẫm: trục dọc là Priority, trục ngang là Effort, mỗi task là một chấm. Rê chuột vào chấm mới hiện chi tiết. Chấm đặt đâu cũng được và đứng yên đúng chỗ đó. Mỗi trục chia thành 4 mốc bằng nhau, chỉ dùng để ghi Priority và Effort của task theo chỗ chấm đứng. Trên trục chỉ ghi ý nghĩa của trục, không ghi mốc. Mỗi góc có một màu nền nhạt riêng; góc đang kéo chấm vào thì đậm lên. Các chấm che nhau gần hết thì gộp thành một vòng tròn có số, bấm vào thì tách ra.
- Trên lịch, rê vào cạnh task rồi kéo để đổi nhanh. Lịch tháng: cạnh trái là ngày bắt đầu, cạnh phải là ngày kết thúc. Lịch ngày: cạnh trên là giờ bắt đầu, cạnh dưới là giờ kết thúc, từng nấc 15 phút. Task chưa kéo thì chưa có giờ kết thúc, và cao theo Effort.
- Lịch và priority matrix đi cùng nhau (người dùng yêu cầu 27/12/2026). Task có giờ bắt đầu và kết thúc thì Effort tự theo độ dài, lấy mức gần nhất: tới 2 tiếng rưỡi là 1 tiếng, tới 6 tiếng là nửa ngày, dài hơn là cả ngày; dưới 40 phút là 15 phút. Chấm trên matrix tự sang đúng cột, dù giờ đến từ kéo cạnh, bảng chọn giờ, giọng nói hay AI. Bỏ giờ thì Effort giữ mức đã đọc được. Người dùng đã tự chọn Effort thì giờ không đổi nó nữa; dời chấm thẳng lên xuống chỉ đổi Priority, không tính là chọn Effort. Task có từ trước cũng được tính lại một lần, trừ việc đã xong. Mốc giờ và các luật phụ này tự chọn, chưa duyệt. Priority thì app chưa tự đoán.
- Lịch theo ngày hiện việc theo giờ. Lịch theo năm là bản đồ nhiệt, ngày càng nhiều việc màu càng đậm.
- Nút hình con mắt ở thanh trên ẩn thanh Add task và góc mascot, để nhìn trọn bảng.
- Bấm mascot thì mở khung chat nhỏ để nhờ AI. AI chỉ đề nghị thay đổi; người dùng bấm "Làm đi" thì mới đổi, và hoàn tác được. Riêng vẽ sơ đồ lên Board thì làm luôn, có Hoàn tác (người dùng chốt 25/12/2026).
- Khung chat có nút nói trên PC: bấm để nói, bấm nữa là xong, chữ vào ô gõ để đọc lại rồi mới gửi. Zét nhảy múa trong lúc nghĩ (người dùng yêu cầu 25/12/2026).
- Khung chat có Lịch sử: cất ở máy này, không đồng bộ, giữ 50 cuộc mới nhất. Mở lại thì nói tiếp được, đề nghị cũ chỉ để xem (người dùng yêu cầu có lịch sử 25/12/2026; số 50 và cách mở lại tự chọn, chưa duyệt).
- Khung chat có nút Tracing cho người lập trình: model, token, tiền, thời gian, lời nhắc đã gửi và câu trả lời của 30 lần gọi gần nhất, chỉ nằm trong bộ nhớ, không bao giờ có khóa (người dùng yêu cầu 25/12/2026).
- Deadline chỉ là ngày. Nói kèm giờ, hay "30 phút nữa", thì giờ đó thành giờ bắt đầu của ngày ấy và app nhắc lúc đó (tự chọn khi sửa lỗi Zét làm rơi giờ ngày 25/12/2026, chưa duyệt).
- AI chạy bằng ChatGPT hoặc Claude theo gói tháng. Khi hai bên đó không dùng được thì người dùng tự chuyển sang API trong Cài đặt; app không bao giờ tự chuyển, và model nào tính tiền thì ghi rõ (người dùng chốt 25/12/2026). Điện thoại và tablet chỉ chạy bằng API, với khóa dán riêng trên máy đó (26/12/2026).
- Nối với hệ thống khác qua MCP, cả hai chiều, theo [ADR 0008](adr/0008-mcp-hai-chieu.md): Claude Code, Codex hay app khác trên máy này điều khiển được BlitzBlitz (mặc định tắt), kể cả dựng cả một board và viết khối trong Profile, và Zét dùng được công cụ của hệ thống mà người dùng thêm vào. Chỉ có trên PC.
- Task mở trong bảng bên phải, tự lưu khi gõ. Bảng là một trang Markdown liền mạch: Sub-task, ảnh và file nằm ngay trong trang, không chia thành các mục như một form. Bảng việc còn hẹp dưới 480 px thì bảng này nằm đè lên thay vì ép bảng việc nhỏ thêm.
- Dock ở Tasks, Board và Profile: nhấn giữ một thư mục rồi kéo là đổi thứ tự. Thứ nằm trong thư mục (section, board, project, file) cũng kéo được; board kéo sang thư mục khác được (người dùng yêu cầu 25/12/2026). Dock của Board đang xem theo tên mà kéo thì chuyển sang "Tự kéo", giữ nguyên thứ tự đang thấy.
- Đổi tên, đổi icon, đổi màu, xóa Task folder: bấm ⋯ trên dòng của nó ở dock. Lúc tạo hoặc đổi tên cũng chọn được icon. Không có nút menu ☰.
- Thư mục của Board, project và thư mục con trong Profile cũng chọn được icon, màu và thứ tự như Task folder (người dùng yêu cầu 26/12/2026). Với thư mục thật trên máy thì icon, màu và thứ tự chỉ nằm trong app, bản gốc không bị đụng tới. Kéo được ở dock, ở danh sách và ở lưới.
- Bấm một đường link ở bất cứ đâu thì mở bằng trình duyệt của máy, không bao giờ thay trang của app (người dùng yêu cầu 26/12/2026).
- Đầu mỗi Section có, theo thứ tự: chấm để cầm kéo, tên, số task, nút + để thêm task vào đó, rồi ⋯. Giữ đầu Section rồi kéo là đổi thứ tự Section, ở Kanban và List.
- Task mới mặc định chưa vào Section nào, nằm ở nhóm "Chưa có section" của thư mục đang mở; muốn vào Section nào thì chọn ở chip nơi để, hoặc bấm + của Section đó. Nhóm "Chưa có section" cũng có nút + (người dùng yêu cầu 26/12/2026). Ghi chú và ảnh mới đi cùng chỗ với task. Kéo một task đã có sang thư mục khác thì vẫn như trước: nó vào Section đầu của thư mục đó.
- Kanban: Section dài hơn màn hình thì cuộn riêng trong Section đó, cả bảng chỉ cuộn ngang (người dùng yêu cầu 25/12/2026).
- Thêm Section bằng ô "Thêm section" ở cuối bảng. Ba món kéo thả ở góc mascot là Media, Task, Ghi chú.
- Danh sách luôn chừa chỗ cho góc mascot và thanh Add task, không để che mất task.
- Xóa Task folder thì task chưa xong về Inbox. Xóa gì cũng hoàn tác được, và đồ đã xóa nằm trong Thùng rác 30 ngày.
- Trên PC, thẻ nhắc luôn hiện ngoài desktop kèm tiếng, dù cửa sổ app có đang mở hay không. Công tắc "Hiện thẻ nhắc ra ngoài desktop" ở trang Nhắc giờ, mặc định bật, nhớ riêng ở từng máy. Tắt thì không có gì tự bật lên desktop: thẻ nhắc chỉ hiện trong app, câu báo hết Pomodoro, câu báo hũ quà đầy và Zét rủ nghỉ thì không hiện; tiếng vẫn kêu (người dùng yêu cầu 25/12/2026, để lúc họp hay chia sẻ màn hình không ai thấy).
- "Im lặng ban đêm" mặc định tắt, vì lỡ một việc do app im là lỗi rất nặng (người dùng chốt 26/12/2026). Tự bật thì giờ gợi ý là 23:00 đến 07:00. Nó chỉ tắt tiếng và rung: thẻ nhắc và thông báo vẫn hiện đúng giờ, không dời sang sáng và không bỏ giờ nào của Habit. Giờ người dùng tự chọn khi bấm Báo lại thì vẫn kêu (người dùng chốt 26/12/2026).
- Thẻ nhắc của Task nhỏ, chỉ có hai nút Xong và Báo lại (10 phút, 1 tiếng, tối nay, ngày mai), cùng dấu x để tắt mà không đổi gì ở task (người dùng yêu cầu 24/12/2026). Bấm vào chữ thì mở đúng task hay habit đó. Phím ` tắt thẻ ngay ở mọi app: phím này chỉ được giữ trong lúc thẻ đang hiện, và app không giành bàn phím của app đang gõ.
- Trên PC, thẻ nhắc là một pop-up nhỏ đứng một mình, không kèm Zét: nảy lên ở góc phải dưới, cầm kéo đi đâu cũng được, kể cả sang màn hình khác, để gạt tạm sang bên rồi quay lại làm. Lời nhắc sau lại nảy lên ở góc (người dùng yêu cầu 25/12/2026).
- Thẻ nhắc của Habit có bong bóng của màn Habit ở giữa, và phải **nhấn giữ** mới ghi: giữ tới đâu hào quang vàng dâng lên tới đó, đủ thì bung giấy màu. Trên điện thoại nó phủ cả màn hình, trên PC vẫn là pop-up nhỏ. Habit bật Nhật ký thì mừng xong kể lại luôn trong thẻ: năm mức sức và ô viết (người dùng yêu cầu 28/12/2026). Các chi tiết sau do code tự chọn, người dùng chưa duyệt: giữ khoảng một giây; quanh bong bóng có chuỗi, tuần này và mức ít nhất; điện thoại rung dồn dần lúc giữ; đang kể mà đóng thẻ bằng cách nào thì phần đã viết cũng được lưu, trừ nút "Bỏ qua"; nút Xong trên thông báo của điện thoại vẫn bấm một cái là xong.
- Trên điện thoại, tới giờ nhắc của task hay habit thì luôn có thông báo. Thẻ nhắc trượt lên từ đáy chỉ khi máy đang tắt màn hình, đang khóa hay đang ở màn hình chính; đang dùng app khác hay chơi game thì chỉ có thông báo trên thanh, không đè lên (người dùng chốt 26/12/2026). Thẻ không phủ mờ phía sau và chừa thêm một khoảng dưới hàng nút cho khỏi chen vào phím điều hướng (người dùng chốt cùng ngày). Thẻ của Task cao khoảng một phần tư tới một phần ba màn hình, cùng bộ nút với thẻ trên PC và trả lời được ngay ở đó (người dùng yêu cầu 25/12/2026, đổi từ thẻ kín màn hình sang tấm ở đáy ngày 26/12/2026; riêng Habit phủ cả màn hình từ 28/12/2026). Máy rung và kêu nhẹ một lần, đúng tiếng đã chọn ở "Tiếng nhắc" như trên PC, không reo liên tục (người dùng chốt 26/12/2026). Muốn thẻ tự hiện ở màn hình chính thì cần cấp hai quyền "Hiển thị trên ứng dụng khác" và "Truy cập dữ liệu sử dụng" (để app biết đang ở màn hình chính); thiếu thì chỉ có thông báo. Tắt "Hiện thông báo trên màn hình khóa" ở trang Nhắc giờ thì chỉ còn thông báo thường. Các chi tiết sau do code tự chọn, người dùng chưa duyệt: tiếng theo âm lượng thông báo, nên máy để im lặng thì không kêu; chọn "Im lặng" ở Tiếng nhắc thì chỉ rung; bấm ra ngoài tấm thì đóng, thông báo vẫn còn; tấm không có Zét, như thẻ trên PC; nhiều lời nhắc cùng lúc thì xếp hàng, hiện từng thẻ; bấm vào chữ lúc máy đang khóa thì mở khóa rồi mới vào app; vào app mà tấm hay ngăn kéo mở từ trước còn đó thì thẻ nhắc hiện lên trên nó, còn mở tấm sau khi đã vào app thì thẻ đợi tấm đóng (31/12/2026, đã viết code, chưa thử trên máy); Android hiện icon báo thức trên thanh trạng thái khi có lời nhắc đang chờ.
- Thông báo trên điện thoại phải có ích chứ không chỉ là câu vui (người dùng yêu cầu 26/12/2026). Code tự chọn, người dùng chưa duyệt: dòng gọn là giờ và danh sách của task, hay giờ, số lần hôm nay và chuỗi của habit; kéo ra thì thêm hạn, số Sub-task đã xong và cái kế tiếp, "Bắt đầu từ", ba dòng đầu mô tả, tuần này và mức ít nhất của habit; ba nút Xong (hay Đã xem), 10 phút, 1 tiếng, bấm là xong, không mở app. Nội dung tính đúng lúc nhắc, và việc đã xong thì gỡ thông báo.
- Sticky note và countdown là hai dạng của Task (người dùng yêu cầu 24/12/2026). Cả hai không có ô tick, không có Priority và Effort, không vào Today trừ khi được đặt ngày, và mở trong bảng bên phải như mọi task. Sticky note chọn được màu giấy. Task đổi được thành sticky note và ngược lại.
- Countdown nằm trong bảng chọn ngày: trên cùng có hai trang "Ngày" và "Đếm ngày". Đặt được còn bao lâu hay đã bao lâu, lặp lại mỗi năm theo lịch dương hoặc lịch âm, kiểu thẻ, màu, icon, cách đếm, và nhắc trước mấy ngày. Có 29 kiểu thẻ (người dùng xin thêm hai lần ngày 26/12/2026): 12 kiểu có sẵn, 13 kiểu là quà lên Level, 4 kiểu bán ở Shop. Kiểu đang dùng thì không bao giờ bị khóa lại.
- Bấm vào chỗ nào trên thẻ task cũng mở task. Thẻ có chuông khi task có nhắc giờ, và "+5" khi có 5 Sub-task có nhắc giờ.
- Rê chuột vào một Sub-task thì bên phải hiện hai icon: đặt giờ nhắc và xóa.

**Habit**
- Nhấn giữ bong bóng là ghi hôm nay đã làm: vòng viền đầy, màu nhạt đi, icon thành dấu tick. Habit có Daily goal nhiều lần thì mỗi lần ghi vòng đầy thêm một phần, đủ mới thành dấu tick. Bong bóng chỉ to lên khi xong một ngày; giữ thêm nữa thì chỉ đếm số lần. Bấm một cái thì mở chi tiết.
- Tạo habit theo luồng của app Atoms (người dùng chốt 25/12/2026): điền dần một câu "Mình sẽ [việc gì], [khi nào], để trở thành người [thế nào]", mỗi bước một câu hỏi, có gợi ý để bấm. Bước cuối đọc lại cả câu; mục tiêu, section, icon, bản nhẹ và nhật ký nằm gọn trong các hàng, bấm mới mở. Bấm vào chỗ nào trong câu thì sửa chỗ đó.
- Chọn giờ luôn bằng bánh xe, không bắt gõ (người dùng chốt 25/12/2026). Vẫn là bánh xe của Task: quay vòng, và bấm đúp thì gõ được.
- Habit nối nhau thành một **Stack**: trên canvas có đường nối cong với khóa nối ở giữa và số thứ tự trên từng bong bóng. Làm xong habit trước thì đường nối sáng lên và chạy về phía habit kế. Bấm chuột phải vào bong bóng, hoặc vào bảng chi tiết, để thêm một habit nối sau.
- Habit chỉ bắt buộc có tên. Tùy chọn: một Cue (kiểu giờ thì đặt được nhiều giờ), "Mình là người...", mức tối thiểu và mức đầy đủ (trên màn hình là "bản nhẹ cho ngày bận"), Weekly goal, Daily goal. Làm giờ nào cũng tính đủ. Habit không bao giờ trễ, và ghi bù được ngày cũ, mỗi lần bấm trên lịch là một lần.
- Mục tiêu là để giữ Streak (người dùng chốt 24/12/2026): Habit mỗi ngày thì đếm ngày làm đủ, Habit có Weekly goal thì hết tuần mới chốt và đếm tuần. Đứt thì không trừ gì.
- Icon của Habit, tag và Task folder chọn từ cùng một kho nhiều icon màu, chia nhóm và tìm được.
- Màn Habit là một mặt canvas **có giới hạn**, không vô tận (người dùng chốt ngày 24/12/2026), để đặt ảnh kỷ niệm làm động lực cạnh các bong bóng. Bong bóng, tên section, ghi chú và ảnh đều kéo đi được; kéo tên section thì cả nhóm đi theo. Chưa ai kéo gì thì app tự xếp; lần kéo đầu tiên ghi lại chỗ của mọi thứ.
- Đang viết một ghi chú trên canvas Habit thì sáu màu hiện ngay trên tờ giấy, bấm là đổi (người dùng yêu cầu 27/12/2026). Bấm chuột phải, hoặc giữ yên ngón tay, vào ghi chú thì mở menu: Sửa chữ, Đổi màu, Nhân đôi, Xóa. Ảnh cũng có menu, gồm Sửa chú thích và Xóa.
- Mở chi tiết Habit trên desktop thì canvas zoom nhẹ vào bong bóng đó, đóng thì về đúng chỗ cũ. Bong bóng không xếp lại để né bảng.
- Từng Habit bật được **Nhật ký**, mặc định tắt: làm xong thì app hỏi sức hôm nay và hôm nay làm thế nào, luôn bỏ qua được. Luật ở mục 5 của [development-note.md](development-note.md).

**Profile**
- Project, thư mục và file trong Profile chỉ ở máy này, không có cách nào đưa lên cloud (người dùng chốt 25/12/2026).
- Dock của Profile: dưới mỗi project chỉ có board gắn với project đó, Project con, thư mục con và file người dùng đã ghim (người dùng chốt 30/12/2026). App không tự chọn file để hiện nữa. Muốn xem hết file thì bấm vào tên project. Project chưa có gì bên trong thì không có mũi tên mở. Bấm một board là mở đúng board đó ở màn Board.
- Khối Nhóm thẻ tách thẻ theo dấu phẩy nằm ngoài ngoặc (30/12/2026), nên "Figma (prototype, brainstorm)" là một thẻ.
- Người dùng muốn (comment trên bản vẽ, 25/12/2026): Main giống một trang mạng xã hội, xếp bằng các khối, hiện mọi thứ trong `MYSELF.md`, file họ dùng để làm CV. Đã vẽ lại theo bảy góp ý, desktop lẫn điện thoại. **Người dùng duyệt bản vẽ ngày 25/12/2026**. Cùng ngày đã viết code cho Main (khối, sắp khối, ảnh bìa, sở thích nối Habit) và trang Kết quả nổi bật. Ngày 26/12/2026 viết nốt MYSELF.md (đưa vào và xuất ra), Thành tích và Shop, chờ build và test. Các màn: `Profile-main`, `Profile-khoi`, `Profile-bia`, `Profile-sua`, `Profile-myself`, `Profile-thanh-tich`, `Profile-ket-qua`.
  - File của mỗi người viết một kiểu nên app **không tự đọc file gốc**. Nút MYSELF.md mở một bảng: dán chữ, thả file vào hoặc chọn file `.md`, rồi bấm "Để Zét xếp" thì AI đang chọn trong Cài đặt xếp lại thành khối ngay tại đó (người dùng muốn, 26/12/2026). Chữ chỉ được gửi đi khi bấm nút đó. File dài bao nhiêu cũng được: app chia thành từng đoạn để Zét xếp lần lượt rồi gộp các mục trùng tên, nên file càng dài thì càng lâu và tốn càng nhiều lượt gọi AI. Riêng việc này app cũng không đặt hạn giờ cho AI, dù đi đường Codex, Claude Code hay API; chỉ nút "Dừng" mới ngắt. Chat và soạn task vẫn đợi tối đa 2 phút (người dùng muốn MYSELF.md là ngoại lệ không giới hạn, 26/12/2026). Muốn dùng AI khác thì có câu lệnh để chép; điện thoại chưa chạy được AI nên dùng cách này. App xem trước các khối rồi mới đưa vào, đưa vào rồi vẫn hoàn tác được. Khối trùng đề mục thì thay, đề mục khác giữ nguyên.
  - Khung Markdown dùng cho cả đưa vào lẫn xuất ra: `#` là tên, chữ ngay dưới là câu giới thiệu và liên kết. Mỗi `##` thành một khối, hình của khối theo cách viết: có `###` là mốc thời gian, "Tên: a, b" là thẻ, "Tên: chữ" là hai cột, gạch đầu dòng ngắn là ô. Đề mục lạ vẫn thành khối.
  - Nội dung khối nằm trong app và sửa được: bút chì ở đầu khối mở ô sửa, có "Thêm khối" và "Xóa khối". Xuất ra là một file `.md` mới, kèm các Result đã bật "Đưa vào CV". File gốc không bao giờ bị ghi.
  - Núm trên đầu khối chỉ hiện lúc sắp khối, mỗi núm là một cột. Lúc xem thì khối phẳng.
  - Ảnh bìa: tám mẫu có sẵn, ảnh trong Profile, hoặc ảnh từ máy (kéo để chỉnh chỗ). Bật tắt được Zét đứng trên ảnh.
  - Mỗi sở thích nối được với một Habit và hiện số ngày đã làm trong tháng. Sở thích chưa nối thì mời tạo Habit hoặc nối với cái có sẵn.
  - Khối Thành tích khoe những cái người dùng tự chọn: một cột một cái, hai cột tối đa năm, ba cột tối đa tám; "Xem tất cả" mở trang đủ Đã có, Chưa có, Bí mật. Danh sách lấy từ mục 5.9 của [game-nuoi-thu.md](game-nuoi-thu.md). Bốn thành tích bí mật cũng ghi ở đó.
  - Khối Kết quả nổi bật hiện tối đa ba Result được ghim. Còn chỗ thì app tự thêm cái mới nhất mà người dùng chưa chọn hiện hay ẩn. Bấm vào thì mở trang riêng: câu kết quả, đã làm gì, chỗ khó, làm cùng ai, từ project và task nào, công tắc "Hiện trên Main" và "Đưa vào CV". Ảnh của Result chọn được: đưa ảnh từ máy lên, lấy một ảnh trong project, hay bỏ ảnh (người dùng yêu cầu 26/12/2026).
  - App góp thêm bốn khối: Level, Thành tích, Kết quả nổi bật, Project. Tên và Avatar vẫn của app, đặt lúc mở app lần đầu.
  - Nút "Sắp khối": kéo để dời, đổi độ rộng một tới ba cột, cất xuống khay. Thứ tự, độ rộng và khối đang cất lưu trong app, không ghi vào file. Lưu một khối thì chỉ bỏ dòng trống hẳn; dòng mới ghi một nửa vẫn giữ và vẫn hiện.
  - Các khối, ảnh bìa và dòng liên hệ chỉ ở máy này, như phần còn lại của Profile, nên điện thoại có Main riêng của nó. Tên, câu giới thiệu, Avatar, sở thích và Result thì vẫn đồng bộ như trước.
- Người dùng muốn (comment, 25/12/2026): trang Skill cũ thành **Shop**, nơi mua widget và đồ trong game nuôi thú, trông như một quầy hàng. Mục Shop nằm dưới Main trong dock. Đã vẽ ở `Profile-shop` và `Profile-shop-mua`. **Người dùng duyệt bản vẽ ngày 25/12/2026**, viết code ngày 26/12/2026, chờ build và test.
  - Trả bằng Xu, không bán gì bằng tiền thật. Tám món cho đảo lấy tên và giá từ [game-nuoi-thu.md](game-nuoi-thu.md). Widget giúp làm việc thì ai cũng có sẵn, chỉ widget cho vui mới bán (người dùng chốt 30/12/2026; từ 26/12/2026 tới bản 1.5.0 thì 30 widget phải mua): 31 cái có sẵn, 10 cái trong Shop, danh sách và giá tạm ở mục 3.6 của file đó. Ai đã mua một widget nay thành có sẵn thì xu tự về ví. Shop có sân khấu cho món đang xem, Sạp hôm nay theo mục 3.6 của file đó, và màn mừng khi mua xong.
  - Luật của Shop (Sạp, giữ lại, trả lại, widget mua một lần, widget đang bật từ trước thì khỏi mua) nằm ở mục 3.6 của [game-nuoi-thu.md](game-nuoi-thu.md). Ai làm việc cũng có Xu, không cần mở đảo (đổi ngày 26/12/2026): 40 xu lúc đầu, 1 xu cho mỗi 10 XP, 5 xu cho mỗi ngày có làm, và hộp xu ở mọi Level. Chỉ món cho đảo mới cần mở đảo, Shop có sẵn nút mở. Cuối trang Shop có mục "Xu đến từ đâu?". Trên điện thoại thì mua và trả lại được, bật widget thì phải ở máy tính.
- Lên Level có quà (người dùng yêu cầu 26/12/2026, có trong bản 1.2.0): ngoài hộp xu, Level nào từ 2 tới 70 cũng mở thêm một món (lúc đầu tới 30, người dùng xin nâng lên cùng ngày), gồm hình nền, ảnh bìa, kiểu thẻ đếm ngày, đồ đeo, trứng, icon app, và từ Level 10 là năm widget khỏi phải mua. Không cất gì, tính lại từ XP. Bảng quà ở `core/src/rewards.rs`; lý do và con số cân bằng ở mục 3.12 của [game-nuoi-thu.md](game-nuoi-thu.md). Danh sách quà do Claude tự chọn, người dùng chưa duyệt.
  - Shop bán thêm 33 món làm đẹp cùng loại với quà lên Level (người dùng yêu cầu 26/12/2026): bảy hình nền, năm ảnh bìa, bốn kiểu thẻ, tám đồ đeo, hai quả trứng, bảy icon app. Món ở Shop thì không Level nào tặng, và ngược lại. Mỗi món mua một lần; trả lại thì app cất nó khỏi mọi chỗ đang dùng, riêng trứng đã vào ổ thì không trả được. Tên, giá và cách chia do Claude tự chọn, chưa duyệt.
  - Khối Level trên Main có "Xem tất cả", mở trang Quà lên Level (`ui/profile/src/screen/levels.rs`).
- App không có Skill nữa: người dùng bỏ nút "Add skill" rồi bỏ luôn trang Skill trong Profile (24/12/2026). `core` vẫn giữ bản ghi và ô Skill cũ để đọc được dữ liệu và đồng bộ với bản app cũ, nhưng không màn nào hiện hay sửa.
- Xong một việc lớn thì app hỏi Result bằng một câu, luôn bỏ qua được. Việc lớn là Effort từ nửa ngày trở lên.
- Khép một Project thì app hỏi bốn dòng: đã làm gì, kết quả, chỗ khó, làm cùng ai. Nhờ vậy dự án toàn việc nhỏ cũng được ghi lại.
- Bản đầu chỉ đánh dấu mục nào "Đưa vào CV", chưa xuất file CV.

**Board**
- Ghi chú thành Task: vào Task folder của Project mà board gắn với, chưa gắn thì vào Inbox. Chọn nhiều ghi chú thì thành nhiều task một lượt.
- Mỗi board và mỗi thư mục board ở một trong hai trạng thái: **chỉ ở máy này** (mặc định) hoặc **trên cloud**. Người dùng bấm "Đưa lên cloud" trong menu ⋯ thì nó mới rời máy, và các Device khác thấy nó đổi theo ngay (người dùng chốt 25/12/2026). Thứ đang ở trên cloud có hình đám mây cạnh nút ⋯.
  - Đưa thư mục lên thì mọi board trong đó lên theo, và board tạo hay chuyển vào đó cũng lên. Tắt riêng một board thì thư mục thôi tự đưa board mới lên, còn các board khác giữ nguyên.
  - Chọn "Chỉ để ở máy này" thì máy khác giữ bản đã nhận và thôi nhận thay đổi mới. Thứ người dùng xóa thì máy khác vẫn xóa theo.
  - Ảnh lấy từ Profile đặt lên board chỉ là một đường dẫn trên máy này, nên máy khác chưa thấy được ảnh đó.
- Task đặt lên board thì mở ra sửa ngay trên mặt vẽ, tại chỗ của thẻ, đủ mọi thuộc tính như ở Tasks. Không mở bảng bên phải (người dùng yêu cầu 25/12/2026). Bấm ra ngoài hoặc Esc thì thẻ gọn lại. Điện thoại vẫn mở thành một trang riêng vì màn hình nhỏ.
- Kéo món Task từ khay ra thì một ô gõ hiện tại chỗ thả: gõ tên rồi Enter là tạo task mới, hoặc chọn task có sẵn.
- Thẻ gọn trên board hiện nơi để, ô tick, tên (tối đa hai dòng), Priority, ngày giờ và chuông nhắc. Có hạn chót, Sub-task hoặc tag thì thẻ cao thêm một dòng cho chúng. Nội dung này do lúc làm tự chọn.
- Ảnh lấy từ Profile hoặc từ máy, và giữ đúng tỉ lệ của ảnh gốc. Ở màn Habit cũng vậy.
- Cắt ảnh trên Board (người dùng yêu cầu 27/12/2026): giữ Ctrl rồi kéo cạnh hay góc của ảnh, hoặc bấm đúp để vào chế độ cắt. Trong chế độ cắt, phần bị bỏ hiện mờ, và kéo bên trong khung thì ảnh chạy bên dưới. Board chỉ nhớ phần được giữ lại, không đụng tới file ảnh, nên lúc nào cũng nới ra hay lấy lại cả ảnh được. Ảnh ở màn Habit chưa cắt được.
- Món nào trên Board có màu thì ngoài các màu có sẵn còn chọn được một màu bất kỳ (người dùng yêu cầu 27/12/2026). Bản nền tối tự đổi độ sáng để chữ vẫn đọc được. Máy đang chạy bản cũ thấy màu có sẵn gần nhất.
- Mọi thao tác trên board đều hoàn tác được. Board tự lưu, không có nút lưu.
- Xóa thư mục board thì các board trong đó chuyển sang thư mục còn lại; luôn còn ít nhất một thư mục.
- Zét đứng ở góc phải của màn Board trên PC. Nhờ vẽ user flow hay quy trình thì Zét vẽ luôn vào chỗ trống của board đang mở, chưa mở board nào thì tạo board mới, rồi đưa màn hình tới đó. Các ô và mũi tên là món thật, kéo và sửa được (người dùng yêu cầu 25/12/2026).
- Zét trả lời theo màn nơi câu được gửi, dù lúc trả lời xong người dùng đã sang màn khác (người dùng yêu cầu 27/12/2026). Gửi từ Board thì nhờ xây lộ trình, lên kế hoạch hay kể các bước cũng là nhờ vẽ, và AI chỉ nhận những gì cần để vẽ; việc và lịch chỉ được gửi khi câu hỏi cần tới. Đã rời Board thì Zét vẫn vẽ vào board cũ, rồi báo kèm nút Xem chứ không tự chuyển màn.
- Zét cũng điền mẫu và viết lại chữ của những món đang có trên board, ghi ngay và hoàn tác bằng một nút như khi vẽ. Người dùng gửi link thì app đọc trang đó rồi đưa chữ cho Zét. Thiếu chi tiết thì Zét tự chọn điều hợp lý rồi nói mình đã chọn gì, chứ không từ chối cả việc (người dùng yêu cầu 27/12/2026).
- Xuất board ra file (người dùng yêu cầu 30/12/2026): PNG, PDF hoặc SVG, lưu vào thư mục Tải về. Trên Android chỉ có PNG (người dùng chốt), lưu vào album BlitzBlitz trong thư viện ảnh, cần Android 10 trở lên. Xuất được cả board, một khung, hay những món đang chọn; mở từ nút trên thanh trên, menu ⋯ của board, hoặc menu chuột phải. Nền là nền board hoặc trong suốt, riêng PDF luôn có nền.
  - PNG gấp đôi cỡ thật, board lớn quá thì tự thu nhỏ và báo lại. PDF của cả board thì mỗi khung một trang, những món ngoài khung chung một trang cuối; mỗi trang là một tấm ảnh nên chữ trong đó không chọn được. SVG giữ chữ là chữ, mở ra sửa tiếp được trong Figma hay Illustrator.
  - File được chép từ chính những gì đang vẽ trên màn hình, theo bản sáng hay tối đang dùng. Chưa có trên Android, vì ở đó app chưa lưu được file do trang tạo ra.
- Để sau: để Zét dời, xóa hay nối lại các món đang có.
- Tick ở board hay ở Tasks thì hai nơi cùng xong. Xóa ghi chú trên board thì task vẫn còn.

**Sticker, hình và kiểu trên Board** (người dùng yêu cầu 27/12/2026, theo FigJam)
- **Sticker** là hình dán nhỏ đóng lên board. Cầm món Sticker thì hiện vòng tám cái hay dùng, dấu cộng ở giữa mở đủ 30 cái. Sticker đi theo con trỏ, bấm đâu dán đó và nảy lên một cái, giữ lâu thì to dần, dán liên tiếp được.
- **Thư viện hình** có 95 hình, chia bốn nhóm: Cơ bản, Sơ đồ luồng, Kỹ thuật, Công việc. Mở bằng nút ở cuối hàng hình trên khay; bấm hoặc kéo hình ra board. Hình ở hai nhóm sau là icon có chữ bên dưới.
- Hình chưa có chữ thì để trống, không hiện chữ gợi ý, kể cả lúc đang gõ (người dùng yêu cầu 28/12/2026): hình còn dùng để vẽ phác giao diện, chữ gợi ý làm rối bản vẽ. Ghi chú, Chữ và khung vẫn có chữ gợi ý.
- Hình có hai dáng, chọn ở đầu bảng Kiểu (người dùng yêu cầu 28/12/2026): **Nổi khối** là kiểu của app, có đáy dày và góc bo, và vẫn là mặc định; **Hình trơn** thì phẳng, góc nhọn, để vẽ phác giao diện. Hình trơn vẫn có viền đều, muốn bỏ thì chọn thêm "Không viền". Cung vốn là dáng của hình (tròn, viên thuốc, trái tim) thì vẫn cong. Lựa chọn của công cụ Hình được nhớ tới khi tắt app, như các kiểu khác. Hình là icon không có mục này.
- Nút **Kiểu** đổi kiểu của món đang chọn, hoặc của những món mà công cụ đang cầm sắp đặt. Hình: dáng, nền, viền, phông, cỡ chữ. Mũi tên: đường đi, nét liền, đứt, chấm, độ dày, và hình ở hai đầu, chọn riêng từng đầu.
- Hình, chữ và ghi chú canh chữ được sang trái, giữa hay phải trong bảng Kiểu (người dùng yêu cầu 30/12/2026). Chưa chọn thì hình canh giữa, chữ và ghi chú canh trái.
- Chữ không bao giờ tràn ra ngoài hình (người dùng yêu cầu 30/12/2026). Đang gõ mà chữ dài hơn hình thì hình tự cao lên, mép trên đứng yên, và không tự thu nhỏ lại. Người dùng tự kéo hình nhỏ hơn chữ thì chữ dừng ở dòng cuối còn lọt, kèm dấu "…". Trong hình, Enter là xuống dòng, như ở ghi chú.
- Chọn màu tự do bằng bảng màu của app thay cho bảng của trình duyệt (người dùng yêu cầu 30/12/2026): ô độ rực và độ sáng, thanh sắc màu, ô mã màu, và nút hút màu trên màn hình khi máy có.
- Bốn phông, đều đủ dấu tiếng Việt và nằm sẵn trong app: Nunito, Patrick Hand, Inter, Shantell Sans.
- Kéo núm tròn cạnh món đang chọn để xoay. Gần thẳng hay gần chéo 45 độ thì tự dừng đúng ở đó; giữ Shift thì xoay từng nấc 15 độ.
- Kéo hoặc đổi cỡ một món thì nó hút vào chỗ thẳng hàng với món khác, có đường kẻ chỉ chỗ. Giữ Ctrl thì thôi hút.
- Phím tắt trên Board theo Figma khi Figma có (người dùng yêu cầu 28/12/2026): Ctrl ] và Ctrl [ đưa món lên hay xuống một lớp, ] và [ đưa tới tận cùng, giữ Alt kéo một món là kéo ra bản sao của nó, Ctrl G gom vào khung, Shift 1 xem toàn bộ. Đủ danh sách ở trang Phím tắt trong Cài đặt.
- Lên hay xuống một lớp là bước qua món gần nhất đang chồng lên, nên bấm một lần là thấy đổi. Không chồng lên món nào thì đứng yên.
- Giữ Alt thì nút nào có phím tắt cũng hiện phím của nó, và một tấm nhỏ ở góc phải mặt vẽ nhắc các phím không có nút; nhả ra thì mất. Bấm luôn phím trong lúc giữ Alt cũng được. Menu chuột phải ghi phím ở cuối dòng. Dùng ngón tay thì không có các gợi ý này (người dùng yêu cầu 28/12/2026).
- Do lúc làm tự chọn, người dùng chưa duyệt: hai phông Inter và Shantell Sans, danh sách 95 hình và 30 sticker, phím tắt E, giữ lâu cho sticker to dần.
- Chưa có: logo của AWS, Azure, Cisco như thư viện của FigJam.

**Canvas của Board và Habit** (người dùng chốt ngày 24/12/2026)
- Khay công cụ không có món "Chọn". Không cầm công cụ nào thì bấm và kéo như thường; bấm lại công cụ đang cầm là thả nó ra.
- Zoom tới mức nào, kéo tới đâu cũng không lộ viền hay phần ngoài canvas: nền chấm phủ kín khung nhìn. Màn Habit vẫn có giới hạn, chỉ là tới giới hạn thì dừng lại chứ không vẽ mép.
- Nút bàn tay để kéo mặt canvas mà không đụng gì trên đó, nút "Xem toàn bộ nội dung", và cụm thu phóng đứng cạnh nhau, ở cả Board và Habit. Trên desktop chúng nằm trên thanh trên; trên điện thoại thì nổi ngay trên khay công cụ (người dùng yêu cầu 25/12/2026).
- "Xem toàn bộ nội dung" đưa khung nhìn về cho thấy trọn mọi món, nên kéo đi xa mấy cũng không lạc. Sau đó đổi cỡ cửa sổ vẫn thấy trọn, tới khi người dùng tự dời hoặc zoom.
- Tên board chỉ nằm ở thanh trên, không in lên mặt vẽ. Bấm vào tên thì đổi tên, chọn thư mục và gắn Project ngay bên dưới; bấm lần nữa thì đóng (người dùng yêu cầu 27/12/2026).
- Dán ảnh (Ctrl+V) lúc không gõ ở đâu thì ảnh lên canvas, ở cả Board và Habit. Ở Habit ảnh nằm chỗ trống gần giữa phần đang thấy.
- Canvas của Habit không có nhịp trượt hay nảy khi đổi chỗ: thả ở đâu là đứng ngay ở đó. Thanh trên của Habit phẳng như màn Tasks, canvas bắt đầu ngay dưới nó (người dùng yêu cầu 25/12/2026).
- Chuột phải kéo là dời canvas, kể cả khi bắt đầu trên một món; bấm chuột phải mà không kéo thì vẫn mở menu. Bánh lăn phóng to, thu nhỏ quanh con trỏ; giữ Shift thì dời ngang.
- Món trên khay của Board kéo thẳng ra mặt vẽ được, và hiện đúng món thật dưới con trỏ. Cầm Ghi chú, Hình hoặc Chữ rồi kéo trên mặt vẽ thì món to đúng bằng khung vừa kéo; bấm một cái thì lấy cỡ có sẵn.
- Ô chữ rộng theo chữ. Kéo cạnh trái hoặc phải để đổi bề ngang, chữ tự xuống dòng; kéo góc thì cỡ chữ đổi theo.
- Mũi tên bám vào viền hình, ghi chú, ảnh, và vào mũi tên khác. Bám vào giữa món thì mũi tên tự chọn phía; bám vào một điểm trên viền thì giữ đúng điểm đó. Dời món thì mũi tên đi theo. Kéo chấm ở hai đầu để nối sang chỗ khác. Xóa một hình thì mũi tên nối vào nó đi theo; xóa một mũi tên thì mũi tên bám vào nó chỉ buông ra và đứng yên.
- Do lúc làm tự chọn, người dùng chưa duyệt: giữ Shift để dời ngang, kéo góc ô chữ thì đổi cỡ chữ, thu nhỏ được tới 20% ở Board, và chuyện gì xảy ra với mũi tên khi xóa thứ nó bám vào.
- Ghi chú kéo đổi cỡ được. Kéo nhỏ hơn chữ thì chữ bị cắt bớt, không tràn ra ngoài.
- Chữ trên mọi ghi chú dán, ở mọi màn và cả widget, hiện dạng Markdown.
- Trên điện thoại chỉ mặt canvas zoom được bằng hai ngón, giao diện app thì không. Khay công cụ chật thì cuộn ngang.
- Bút S Pen trên canvas của Board (người dùng yêu cầu 26/12/2026): nút "Chỉ vẽ bằng bút" đứng cạnh nút bàn tay, chỉ có trên điện thoại và tablet. Bật thì chỉ bút mới vẽ; đang cầm công cụ nào thì một ngón tay kéo cũng là dời canvas, hai ngón là zoom, còn chạm một cái vẫn đặt được ghi chú, hình, chữ. Lần đầu bút chạm canvas thì app tự bật và báo một câu; người dùng đã tự chọn thì giữ nguyên. Mỗi máy nhớ riêng.
- Cầm Bút mà chạm một cái thì để lại một dấu chấm, để viết tay không mất chấm chữ i hay dấu nặng. Vì vậy lúc cầm Bút, bấm hai lần không mở ghi chú hay Task ra sửa.
- Dù bật hay tắt nút đó, lúc bút đang chạm, đang lơ lửng sát màn hình, hoặc vừa rời đi chưa tới 0,3 giây thì mọi cú chạm khác là lòng bàn tay: không vẽ, không dời, không bấm trúng nút. Tay đặt xuống trước rồi bút mới chạm thì bút giành lấy.
- Lưu không bao giờ được chen vào lúc đang vẽ (người dùng yêu cầu 27/12/2026). Mỗi nét vẫn được ghi ngay khi nhấc bút và là một bước hoàn tác riêng, nhưng màn hình chỉ tính lại một lần cho cả lượt viết: khi bút nghỉ 1,5 giây, hoặc khi người dùng bấm sang việc khác. Chữ "Đã lưu" cũng chỉ hiện lúc đó. Trên Android, đổi trong Board không làm app đặt lại lời nhắc ngay.

**Mẫu board (Preset)** (người dùng yêu cầu 25/12/2026, tham khảo thư viện mẫu của Miro)
- Có 31 mẫu, chia sáu nhóm: Hiểu người dùng, Nảy ý gỡ rối, Chiến lược, Lập kế hoạch, Họp và nhìn lại, Thiết kế. Người dùng muốn mẫu thật chi tiết chứ không sơ sài, và sau này còn thêm nhiều nữa.
- Mỗi mẫu có sẵn nội dung ví dụ, phần lớn kể về một app tưởng tượng tên Bếp Trưa, để nhìn là hiểu từng ô viết gì. Mọi thứ trong mẫu là món bình thường của Board: sửa, dời, xóa, hoặc biến ghi chú thành Task được.
- Board trống mời ba hoặc bốn mẫu hay dùng và nút "Xem cả 31 mẫu". Đang cầm công cụ thì các thẻ mẫu và nút đó không nhận bấm, để vẽ hay dán được ngay trên chúng. Board đang có đồ thì mở thư viện bằng nút "Thêm mẫu" ở thanh trên, hoặc trong menu chuột phải.
- Đặt mẫu là một bước, hoàn tác một lần là gỡ hết. Board trống thì mẫu nằm ở góc trên trái, còn không thì nằm bên phải những thứ đang có, không đè lên gì.
- Mẫu nằm sẵn trong app, không cần mạng, và theo ngôn ngữ đang dùng lúc đặt. Đặt xong rồi đổi ngôn ngữ thì chữ trên board giữ nguyên.
- Do lúc làm tự chọn, người dùng chưa duyệt: danh sách 31 mẫu, chín mẫu "Hay dùng", nội dung ví dụ, và bỏ hẳn ba kiểu bắt đầu cũ (Ghi chú, Mood board sơ sài, Luồng).
- Chưa có: tự lưu board của mình thành mẫu.

**Chung**
- Ngày mới bắt đầu lúc 0:00, đúng như trên lịch (người dùng chốt 26/12/2026; trước đó là 4 giờ sáng). Ai hay thức khuya thì đổi trong Cài đặt, từ 0 tới 6 giờ, để việc làm lúc đó vẫn tính cho hôm trước.
- Giờ nhắc thì theo đồng hồ thật. Từ 18 giờ mà đặt cho một việc "hôm nay" một giờ trước 4 giờ sáng thì hiểu là đêm nay, và việc được ghi vào ngày lịch kế tiếp để còn nhắc. Khi giờ bắt đầu ngày được đặt muộn hơn 0:00 thì trong khoảng từ nửa đêm tới giờ đó, giờ nào đã qua trên lịch cũng được ghi như vậy; đặt giờ trước hay chọn ngày trước đều ra như vậy. Chọn một ngày khác "hôm nay" thì giữ đúng ngày đó. Việc đã lưu không tự đổi (sửa lỗi ngày 26/12/2026).
- Ngoài Weekly review, app tự hỏi tối đa một câu mỗi ngày.
- PC tự sao lưu dữ liệu mỗi ngày.

**Cài đặt** (đã vẽ, người dùng chưa duyệt từng trang)
- Mở bằng bánh răng ở cuối rail. Bảy trang: Chung, Nhắc giờ, Widget, Phím tắt, AI và giọng nói, Máy và sao lưu, Thùng rác.
- Đóng cửa sổ thì app vẫn chạy ngầm, trừ khi người dùng tắt. Tắt rồi thì không có nhắc giờ và widget.
- Phím tắt đổi được, trùng phím thì app báo đang dùng cho việc gì. Phím của Board thì cố định, trang này chỉ liệt kê.
- Trang Widget (người dùng chốt 30/12/2026, vì widget là điểm bán hàng riêng của app và sẽ còn thêm): trên cùng là góc màn hình và cài đặt thanh widget, rồi ô tìm (không cần gõ dấu), khu **Có sẵn** với chip lọc Tất cả, Đang bật và từng nhóm, cuối cùng là khu **Trong Shop** có giá và số xu đang có. Thẻ đang bật lên màu xanh cả thẻ. Thêm một widget thì chỉ thêm dữ liệu trong `core/src/wire.rs` và `core/src/shop.rs`, trang này tự xếp.
- Trang Máy và sao lưu, nút Thêm máy (người dùng yêu cầu 30/12/2026): máy đầu tiên có hướng dẫn bốn bước để dựng nơi các máy khớp nhau, mỗi trang web cần mở có một nút, không phải gõ lệnh. Trên màn hình gọi nơi đó là "kho", không gọi là server. Điện thoại quét mã QR bằng camera ngay trong app, không mở app camera của máy, vì máy ít RAM sẽ tắt luôn BlitzBlitz.
- Trang Chung có mục Giao diện: Sáng, Tối, Theo máy (mặc định). Đổi là thấy ngay. Ghi chú dán, ảnh và Zét giữ màu gốc. Nét "Mực đen" trên Board hiện sáng khi nền tối, dữ liệu đã lưu không đổi (người dùng chốt 25/12/2026).
- Trang Chung có mục **Hình nền** (người dùng yêu cầu 26/12/2026, có trong bản 1.2.0): 25 tấm nằm sau các cột của màn Tasks, ba tấm có sẵn, còn lại là quà lên Level hoặc bán ở Shop. Lựa chọn đi theo sang máy khác. Tấm nào cũng có bản ngày và bản đêm theo giao diện Sáng, Tối. Danh sách, ma trận và lịch phủ thêm một lớp mờ vì chữ nằm thẳng trên nền. Chưa đưa ảnh của mình lên làm hình nền được.
- Trang Chung có mục **Icon app** (người dùng yêu cầu 26/12/2026, có trong bản 1.2.0): 20 icon, ba cái có sẵn, mười là quà lên Level, bảy bán ở Shop. Chọn riêng cho từng máy. Trên Windows đổi ngay ở cửa sổ, thanh tác vụ, khay và lối tắt; icon của chính file .exe thì không đổi được. Trên Android icon đổi khi người dùng rời app.
- Trang Chung có mục Ngôn ngữ: Tiếng Việt, English. Người mới thì mặc định là tiếng Anh (người dùng chốt 30/12/2026), đổi được ngay ở bước đầu của màn chào. Người đã dùng app từ trước 1.5.2 giữ nguyên ngôn ngữ đang dùng, và máy nối thêm thì theo máy kia, không đổi ngôn ngữ của máy kia, dù nối ở màn chào hay nối sau. Đổi thì màn hình tự tải lại một lần. Ngày giờ, lời nhắc, menu khay, widget và Zét đổi theo; những gì người dùng tự gõ thì không dịch (người dùng chốt 25/12/2026).
- Trang Chung có mục **Bản cập nhật** (người dùng yêu cầu và chốt hướng 27/12/2026): số bản đang dùng, nút Kiểm tra, công tắc "Tự tải bản mới" (mặc định bật, riêng từng máy). App tự hỏi GitHub lúc mở và mỗi 6 giờ, tải sẵn, rồi hiện một thẻ ở góc trên màn hình với những gì mới. App chỉ cài khi người dùng bấm "Cập nhật", và sao lưu trước khi cài. "Để sau" ẩn thẻ tới lần chạy app sau. Cách làm và chữ ký ở [ADR 0009](adr/0009-tu-cap-nhat-qua-github.md).
- Cuối trang Chung có mục **Ủng hộ tác giả** (người dùng yêu cầu 30/12/2026): link nhận ủng hộ và mã QR của chủ dự án. Không ủng hộ thì vẫn dùng đủ mọi thứ. Có GitHub Sponsors, Buy Me a Coffee và chuyển khoản Techcombank bằng VietQR, kèm nút tải ảnh QR và chép số tài khoản. Chuyển khoản chỉ dùng được ở Việt Nam, nên chỉ hiện khi app để tiếng Việt; để tiếng Anh thì chỉ có hai link (người dùng chốt 30/12/2026). Link và mã viết ở đầu `ui/settings/src/screen/support.rs`, README cũng có.
- Chưa làm: gõ nhanh chỉ hiểu ngày giờ viết bằng tiếng Việt.
- Các giá trị mặc định trên bản vẽ (giờ của "tối nay" và "mai", giờ không nhắc, phím tắt) là đề xuất, chưa ai chốt.

**Lần đầu mở app** (người dùng yêu cầu 24/12/2026, đã vẽ, chưa duyệt chi tiết)
- Người dùng muốn: hỏi tên và Avatar; Avatar đứng cạnh tên trong Profile và thay icon ở tab Profile; xong thì có sẵn vài task và habit mẫu.
- Các chi tiết sau do bản vẽ tự chọn:
  - Hỏi tên, chọn Avatar, rồi nói dữ liệu nằm ở đâu. Phải có tên mới đi tiếp. Không có tài khoản, không cần mạng.
  - Bước thứ ba (người dùng yêu cầu 30/12/2026, vì phần dựng nơi lưu dữ liệu quá kỹ thuật với người mới): dữ liệu lưu ngay trên máy, rồi chọn "Chỉ dùng máy này" (chọn sẵn, vào app luôn) hay "Dùng trên nhiều máy" (vào app là mở hướng dẫn nối máy). Máy vừa nối với máy khác thì bỏ qua bước này. Điện thoại chọn "Dùng trên nhiều máy" thì không tạo đồ mẫu, vì thường là sắp nhận dữ liệu từ PC.
  - Avatar là một trong 8 nhân vật với 6 màu nền, hoặc ảnh của người dùng. Bấm Avatar cạnh tên trong Profile để đổi, mọi nơi đổi theo.
  - Đồ mẫu viết bằng ngôn ngữ chọn ở màn chào: 6 task trong Inbox (3 việc làm quen, 3 việc thường ngày), 3 habit chưa có lượt nào, 1 board có 2 ghi chú. Profile để trống và chỉ chỗ bắt đầu.
  - Mascot hỏi một lần ở Inbox: giữ lại hay xóa hết việc mẫu. Xóa rồi vẫn hoàn tác được. Nút này chỉ xóa task mẫu.
- Backend sẽ cần: tên; Avatar (nhân vật và màu, hoặc bản sao của ảnh, không đụng ảnh gốc); dấu đã qua lần đầu; bộ dữ liệu mẫu. Đồ mẫu chỉ tạo trên Device đầu tiên, để nối máy thứ hai không bị thêm lần nữa.

## Khung code

Code có từ đêm 24/12/2026. Kiểu dữ liệu, lệnh và sự kiện là chuẩn trong `core`; bảng này chỉ nói thứ gì nằm ở đâu.

| Phần | Việc | Thread |
|---|---|---|
| `core` | Kiểu dữ liệu và mọi luật. Không đọc ghi gì, nên giao diện cũng dùng được. Con số chỉnh được gom ở `rules.rs`, lệnh ở `act.rs`, kiểu trao đổi với `ui` ở `wire.rs` | Khung; luật tính điểm do Gamification quyết |
| `store` | SQLite, nhật ký thay đổi, kho ảnh, sao lưu | Backend |
| `files` | Đọc Linked folder, làm ảnh thu nhỏ, theo dõi thay đổi | Backend |
| `sync` | Mã hóa, gộp thay đổi, nối tới server | Backend |
| `server` | Worker và Durable Object, viết bằng TypeScript ([ADR 0003](adr/0003-dong-bo-qua-durable-object-mien-phi.md)) | Backend |
| `ai` | Gọi `claude` và `codex` trên PC ([ADR 0006](adr/0006-ai-chay-bang-goi-co-san-tren-may.md)), gọi API và nghe giọng nói trên mọi máy ([ADR 0007](adr/0007-ai-va-nghe-qua-api.md)). Phần tìm và tải bản mới của app cũng ở đây, vì dùng chung cách tải file lớn ([ADR 0009](adr/0009-tu-cap-nhat-qua-github.md)) | Backend |
| `shell` | Vỏ Tauri: cửa sổ, khay, lớp trong suốt trên desktop, phím tắt, nhắc giờ. `gen/android` là dự án Android ([android.md](android.md)) | Backend |
| `ui` | Giao diện Leptos, mỗi màn một crate ([ui/README.md](../ui/README.md)) | Frontend |
| `scripts` | Lệnh dựng app và ký bản phát hành | Khung |

**Ranh giới giữa hai bên:** `ui` chỉ nói chuyện với phần còn lại qua lệnh Tauri để đọc và sửa, và qua sự kiện Tauri để biết dữ liệu vừa đổi, kể cả khi thay đổi đến từ máy khác. SQLite, file và mạng nằm hết phía sau ranh giới này. Mở bằng trình duyệt thường thì `ui/kit/src/bridge/web.rs` đóng vai phần nền, với cùng một `core`.

**Đã chốt khi viết code:**

- Kiểu lặp: mỗi N ngày, tuần (chọn thứ), tháng, năm, tính theo lịch. Chưa có kiểu lặp tính từ ngày làm xong. Lượt bị lỡ không dồn: việc mang ngày của lượt mới nhất.
- Hai máy cùng sửa một ô thì sửa sau thắng; một máy xóa trong khi máy kia sửa thì việc vẫn ở Thùng rác ([ADR 0002](adr/0002-sqlite-moi-may-gop-theo-tung-o.md)).
- Giá trị cũ giữ 60 ngày.

## Thứ tự làm

1. Tasks
2. Habit và Main
3. Đồng bộ và Android
4. Profile
5. Board

**Tình trạng ngày 24/12/2026:** người dùng đổi ý, cho làm cả năm bước một lượt. Code của cả năm bước đã có, bản Windows đã chạy thử trên app thật. Những gì chưa thử hoặc chưa có nằm trong [báo cáo nghiệm thu](../reports/nghiem-thu-24-12-2026.md).

Phần Task, Habit và tiến bộ còn món nào chưa làm thì xem mục 2 của [development-note.md](development-note.md).

Desktop trước vì dễ kiểm thử. Còn một chỗ rủi ro cần thử sớm: một lời nhắc trên điện thoại Android thật.

## Thiết kế

- **[Bản vẽ](https://claude.ai/artifact/7DowZsNeVWgGy7CPkyXdwQ)**: 55 màn desktop, 57 màn mobile, component và 9 luồng thao tác (tab "Hệ thống", bước đánh số 1.1, 2.4...).
- **[Design system](https://claude.ai/artifact/UQYZKfT6x8LvivFMyzoW5P)**: màu, chữ, khoảng cách, giọng viết. `project/tokens.json` là nguồn của mọi giá trị.
- **Icon**: chỉ dùng [Lucide](https://lucide.dev) (giấy phép ISC), không tự vẽ. Tô hai màu, nét mặc định dày 2, gọi theo tên trên lucide.dev. Trong Leptos dùng crate `lucide-leptos`. Chuyển động khi rê chuột viết bằng CSS.

Cả hai chỉ chủ dự án mở được. Đọc bằng `list_files` rồi `read_file` của server claude-artifacts; `read_artifact` không đọc được loại này.

Người dùng đã chốt hình thức 4 màn, và mọi điểm từ A đến H cùng K trong tab "Hệ thống". Chỗ nào bản vẽ khác file này thì theo file này. Hiện chỉ có giao diện sáng. Màn nào đã vẽ thì xem trên bản vẽ.

Cách vẽ người dùng muốn: mỗi trạng thái quan trọng là một màn riêng trên [tab Desktop](https://claude.ai/artifact/7DowZsNeVWgGy7CPkyXdwQ#page-desktop), xếp theo từng phần của app. Chỉ thêm màn khi giao diện đổi nhiều; thay đổi nhỏ thì bấm ngay trong màn đó. Không vẽ mũi tên nối màn. Bấm Play trên một màn để đi tiếp bằng các nút. Người dùng mới chốt hình thức bốn màn chính, chưa duyệt các màn còn lại.

Mọi màn dùng chung component: tám màn lớn là `TasksScreen`, `BoardScreen`, `HabitScreen`, `ProfileScreen`, `SettingsScreen`, `WidgetScreen` (desktop ngoài app), `OnboardScreen` (lần đầu mở app), `PhoneHome` (màn hình chính và màn hình khóa của điện thoại), còn mỗi màn trên canvas chỉ ghi phần khác biệt. Sửa một component là mọi màn đổi theo, cả desktop lẫn mobile: bản mobile là nhánh `phone` trong cùng component. Kéo thả, giọng nói, AI và nhắc giờ chỉ là mô phỏng.

**Mobile: đã vẽ đủ 57 màn (24/12/2026), người dùng chưa duyệt.** Nằm ở [tab Mobile](https://claude.ai/artifact/7DowZsNeVWgGy7CPkyXdwQ#page-mobile), khung 412 x 892, cùng dữ liệu mẫu và tên màn với desktop, thêm `M-` ở đầu tên file. Các điểm khác desktop do bản vẽ tự chọn:

- Rail thành thanh tab ở đáy; Dock thành ngăn kéo mở bằng nút ba gạch; bảng nhỏ thành tấm trượt từ dưới lên; chi tiết task và habit thành trang riêng.
- Tasks mở ra ở kiểu List. Chuột phải và kéo thả thành nhấn giữ.

**Tablet: bố cục theo chiều cầm máy (người dùng chốt ngày 24/12/2026).** Nằm ngang thì theo bố cục desktop, cầm dọc thì theo bố cục mobile. Mốc đổi do lúc làm tự chọn: bố cục desktop cần bề ngang từ 960 và màn hình cao từ 560, nên điện thoại xoay ngang hay tablet chia đôi màn hình vẫn là bố cục mobile. Không vẽ màn riêng cho tablet.
- Board mở ra vừa bề ngang màn hình nên chữ nhỏ; bấm vào chữ để viết thì tự phóng to.
- Habit: cùng mặt canvas với desktop, chưa ai kéo gì thì các section xếp dọc; mở ra ở cỡ đọc được tên từ section đầu, muốn thấy hết thì bấm "Xem toàn bộ nội dung"; một ngón kéo mặt canvas, hai ngón zoom; bấm bong bóng để mở chi tiết, nhấn giữ để ghi một lần, giữ rồi kéo để dời.
- Profile: đường dẫn trên PC không hiện. Thêm file là chép bản sao vào app, file gốc giữ nguyên.
- Cài đặt không có trang Phím tắt, mục mở cùng Windows và thanh widget ở góc.

## Đang để ngỏ

**Gamification: đã chốt hướng (24/12/2026), phần lớn đã có trong code.** Người dùng đồng ý với các hướng trong ba báo cáo ở `reports/`. Luật và danh sách đã làm hay chưa nằm trong [development-note.md](development-note.md). Tóm tắt:

- XP tính theo thời gian, nên chia nhỏ việc không lời hơn. XP chỉ giảm khi người dùng tự bỏ tick, và chỉ hiện khi vừa xong việc hoặc ở Main.
- Không có Streak chung cho cả app. Từng Habit có Streak, Weekly goal và tổng số ngày; Streak không cộng XP.
- Lời nhắc Habit bị lờ thì tự im: đã chạy trong app. Còn thiếu nút bật lại ở chi tiết Habit và câu hỏi trong Weekly review (development-note.md, mục 9).
- Gift jar (hũ quà) để đổi công sức lấy quà thật: đã viết code đủ các phần và build ngày 25/12/2026. Trên điện thoại chưa có chỗ đặt hũ, nhưng vẫn hỏi và vẫn xem được quà đã nhận.
- Các con số cụ thể là mặc định do thread Gamification chọn, người dùng chưa duyệt từng số.
- Thành tích và game nuôi thú: đã chốt cách chơi và nội dung bản 0.1, phần sau còn là nháp, ở [game-nuoi-thu.md](game-nuoi-thu.md). **Bản 0.1 của game đã viết code, build và qua test (25/12/2026).** Người dùng bảo viết code cho game ngay, nên nó có trước thành tích. Người dùng muốn một hệ thống nhiều lớp, thêm nội dung dần theo thời gian, và tự kiểm soát nội dung qua file đó.
  - **Đổi hướng ngày 26/12/2026:** người dùng thấy bản 0.1 chán, muốn kiểu Tamagotchi hay Pou, và đã chốt vòng chính là chăm một con thú trong nhà của nó. Thú biết đói, bẩn, buồn ngủ nhưng không ốm, không chết. Luật mới ở mục 2 của file đó. Người dùng đã duyệt luật và hình (26/12/2026), và bảo viết code luôn với thật nhiều nội dung. Đã vẽ 14 khung, G20 tới G33, trong khung tên "Đảo nhỏ, bản 0.2: nhà của thú"; các khung kéo thả được thật. **Đã viết code (26/12/2026), gộp luôn bản 0.3, chờ build và test.** Nội dung thêm lúc viết code nhiều hơn bản vẽ, nên bản vẽ không còn đủ: khi lệch thì theo code. Nghiên cứu nằm ở [Cơ chế Tamagotchi](../reports/Cơ%20chế%20Tamagotchi.md) và [Cơ chế Pou](../reports/Cơ%20chế%20Pou.md).
  - **Đã vẽ 19 khung, đánh số G1 tới G19 (25/12/2026).** Nằm cuối tab Desktop của bản vẽ, trong bốn khung tên bắt đầu bằng "Đảo nhỏ". G6 tới G14 là bản 0.1. G15 tới G19 là các bản sau, chỉ là nháp, đừng code theo.
  - Người dùng đã chọn kiểu vẽ thú A, nhìn thẳng (25/12/2026). `Pet` là kiểu đó; `PetFrame` và `PetSketch` chỉ còn để tham khảo.
  - Code nằm ở: luật `core/src/isle.rs` và `core/src/act/play.rs`, con số `core/src/rules.rs`, loài và món đồ `core/src/isle/pack.rs`, việc chăm và bốn thanh `core/src/isle/care.rs`, nội dung trong nhà (món ăn, khoảnh khắc, đồ đeo, chuyện) `core/src/isle/life.rs`, màn hình `ui/widgets/src/desk/isle.rs` và thư mục `isle/` cạnh nó, hình vẽ `ui/widgets/src/parts/`.
  - Widget Đảo nhỏ mặc định tắt, bật trong Cài đặt, mục Widget. Trên điện thoại và tablet thì chơi ngay trong app, mở từ widget Nuôi thú hoặc từ nút "Mở đảo" luôn có ở đầu trang Shop.
  - Trong túi có gì được chốt lúc đội đi, không phải lúc mở, để hai máy mở ra như nhau.
  - Chưa làm trong 0.1: đếm số lần mở và số phút trên đảo (game-nuoi-thu.md, mục 9).
  - Bản vẽ và code tự chọn, chưa ai duyệt: widget tên "Đảo nhỏ", rộng 312 trong thanh và 560 khi ghim; mở đảo thì Zét đứng ở bến trên đảo; quả trứng không chọn lúc đầu ở lại đợi ấp; mua thêm đất trong lúc sắp đồ; chữ trên bưu thiếp ở G18.
- Chưa bàn: phần "khả năng suy nghĩ" trong Profile. Câu hỏi còn lại ở mục 10 của development note.
- Frontend trình flow cho phần này trước khi vẽ.

Backend không phải đợi phần này: nó lưu Completion, còn mọi luật tính điểm nằm ở một chỗ trong `core` để đổi sau.

**Giọng nói: đã chọn kỹ thuật, chưa thử với giọng thật.** Từ 30/12/2026, đổi giọng nói thành chữ bằng TinyASR của Telegram, chạy ngay trong app trên cả PC lẫn Android ([ADR 0007](adr/0007-ai-va-nghe-qua-api.md)). Người dùng chọn tiếng mình nói trong Cài đặt rồi tải một lần: chọn sẵn tiếng Anh (39 MB), mỗi tiếng thêm 30 tới 40 MB, có 73 tiếng. Câu pha hai tiếng thì hai model cùng nghe rồi ghép lại, chưa đo với giọng thật. Người dùng yêu cầu thay cho Whisper 466 MB. Sau đó app tự đọc ngày, giờ, mức quan trọng, thư mục và tag theo luật, rồi Codex hoặc Claude Code đọc lại cho kỹ hơn và tách thành nhiều task nếu cần. Bộ câu gài để nghiệm thu nằm ở `ai/tests/real.rs` (chạy AI thật, chưa chạy lần nào). Trên điện thoại thì phần nghe chạy ngay trên máy, còn nhờ AI đọc lại và tách việc vẫn cần khóa API (chưa thử trên máy thật).

**Widget ngoài desktop: người dùng đã chốt sáu widget đầu và cách mở (23/12/2026).**

- Người dùng muốn: đưa chuột lên góc trên bên trái của bất kỳ màn hình nào thì một thanh trượt ra từ trái, cao hết màn hình. Có thêm loại widget ghim thẳng lên desktop và kéo đi khắp nơi. Bật tắt trong Cài đặt, mục Widget, và thêm dần theo thời gian như plugin.
- Sửa theo góp ý ngày 24/12/2026: Zét mặc định tắt; bật lên thì kéo được tới mọi chỗ trên màn hình, chuột phải có menu (cỡ, đi dạo, tắt), bấm vào thì mở Inbox để thêm, tick và sửa việc ngay tại chỗ. Có nhắc giờ thì Zét nhảy lên cầm thẻ nhắc, trả lời xong thì nhảy xuống; đang tắt cũng vậy, và sau đó không còn gì ở lại (từ 25/12/2026 thẻ nhắc trên PC thôi đi cùng Zét, xem mục thẻ nhắc ở trên). Widget kéo sát mép màn hình thì nép vào thành một nấc nhỏ, rê chuột vào thì trượt ra. Pomodoro chọn được task và số phút, hết giờ có chuông.
- Sáu widget đầu: Ghi chú dán, Hôm nay, Pomodoro, Habit hôm nay nằm được cả trong thanh lẫn trên desktop; Zét chỉ đứng ngoài desktop; trò Zét nhảy chỉ có trong thanh. Ban đầu nó chỉ mở được trong giờ nghỉ Pomodoro; ngày 24/12/2026 người dùng đổi: mặc định mở lúc nào cũng được, ai muốn khóa thì bật "Chỉ mở trong giờ nghỉ" (code chưa đổi: `rest_only` trong `core/src/wire.rs`).
- Ghi chú dán trên desktop đổi cỡ được: rê chuột vào thì có núm ở góc dưới phải để kéo (người dùng yêu cầu 25/12/2026). Kéo rồi thì tờ giấy giữ đúng cỡ đó, chữ thừa bị cắt bớt như ở Board; chưa kéo thì tự cao theo chữ. Cỡ nhớ riêng ở từng máy. Đang nép vào mép thì phải kéo ra mới đổi cỡ được.
- Mọi thứ nằm ngoài desktop kéo qua lại được giữa các màn hình (người dùng báo lỗi kẹt ở một màn 30/12/2026; đã viết code, chưa thử trên hai màn thật): widget, thẻ con, ghi chú dán, cái tai ở mép, Zét và thẻ nhắc. Con chuột sang màn nào thì thứ đang kéo hiện ngay ở màn đó, và thả ra đúng chỗ đang thấy. Mép giáp màn khác thì đi qua, mép ngoài cùng thì vẫn nép.
- Mở thanh: giữ chuột ở góc khoảng 0,3 giây; đổi được góc; không mở khi có app toàn màn hình; có phím tắt thay thế. "Plugin" nghĩa là module có sẵn trong app, chưa cho cài từ bên ngoài.
- Đã vẽ bốn màn: widget ghim, thanh đang mở, đang chạy Pomodoro, giờ nghỉ có trò chơi. Các chi tiết sau do bản vẽ tự chọn, người dùng chưa duyệt: rời chuột khỏi thanh thì thanh tự đóng, có nút khóa để giữ mở; ghim bằng nút ghim hoặc kéo widget ra desktop; mỗi ghi chú chỉ ở một nơi, trong thanh hoặc trên desktop; Pomodoro ghim ra desktop thì thu thành đồng hồ nhỏ; chạm khối trong Zét nhảy không thua, không trừ gì.
- Các widget trong thanh xếp lại chỗ được (người dùng yêu cầu 27/12/2026). Nắm đầu widget rồi kéo lên xuống: nó thu thành một thẻ con chạy theo chuột, vạch xanh báo chỗ sắp đứng, kéo sát mép trên hay mép dưới thì thanh tự cuộn. Kéo ra khỏi thanh vẫn là ghim ra desktop; kéo widget đang ghim vào thanh thì nó đứng đúng chỗ thả. Bấm chuột phải vào widget cũng dời được. Trò Zét nhảy và khay ghi chú cũng xếp được, nhưng không kéo ra ngoài. Mỗi máy nhớ một thứ tự (`Bar::order` trong `core/src/wire.rs`); widget tắt đi rồi bật lại thì về chỗ cũ.
- Backend sẽ cần: dữ liệu của lượt Pomodoro, cửa sổ thanh và cửa sổ ghim trong `shell`, vị trí từng widget ghim, phím tắt dùng được ở mọi app.

**Widget desktop thêm: 30 mẫu, người dùng bảo code hết (25/12/2026). Đã build và thử trên bản demo, chưa ai dùng thật.**

- Lấy từ [báo cáo widget desktop](../reports/Widget%20desktop%20giúp%20tập%20trung.md), giữ nguyên mã D1 tới D30. Nằm ở tab Desktop của bản vẽ, dưới khung "Widget ngoài desktop", trong bảy khung tên bắt đầu bằng "Widget desktop để chọn". Khung đầu là ba cảnh ghép thử cả màn hình, sáu khung sau xếp theo nhóm.
- Code ở `ui/widgets/src/desk/more/`, mỗi mẫu một file. Luật của chúng ở `core/src/{focus,glance,recap,jar}.rs`. Chỉ có trên PC; điện thoại không hiện chúng trong Cài đặt.
- Sáu điều chung cho cả 30 (thu nhỏ được, tắt được, vạch thay cho số nhảy, đang gõ thì đợi, không có gì để nói thì ẩn, đọc được trên nền sáng và tối) ghi ở đầu `more/mod.rs`.
- Mặc định chỉ bật Thêm nhanh và Nhắc to, vì hai cái đó tự hiện khi được gọi. 28 cái còn lại bật trong Cài đặt, mục Widget.
- Hầu hết nằm được cả trong thanh lẫn ngoài desktop (người dùng yêu cầu 26/12/2026; đã viết code, chưa build). Bật lần đầu thì vẫn hiện ngoài desktop. Muốn đưa vào thanh thì kéo thả vào thanh đang mở, hoặc bấm "Thanh widget" ở Cài đặt, mục Widget.
- Các điều sau do lúc code tự chọn, người dùng chưa duyệt:
  - Bảy cái chỉ ở ngoài thanh. Năm cái tự chọn chỗ hiện: Vạch thời gian, Nhắc to, Thêm nhanh, Zét rủ nghỉ, Đảo nhỏ ở mép dưới. Hai cái có mấy trăm ô, thu vào thanh thì không đọc được: Năm của tôi, Đời theo tuần.
  - Nút x của widget ngoài desktop: cái đang có mặt trong thanh thì chỉ bỏ ghim, cái chỉ ở desktop thì tắt hẳn và nhớ chỗ đứng cho lần bật sau. Cả hai có Hoàn tác. Trong thanh thì chỗ đó là nút ghim, và không có nút thu nhỏ.
  - Trong thanh, Khung ảnh luôn hiện một tấm. Âm nền vẫn kêu khi thanh đóng lại, và tắt app mở lại thì im.
  - Phím thêm nhanh giờ mở ô nhỏ ngay trên app đang dùng. Tắt widget Thêm nhanh, hay đang có app phủ kín màn hình chính, thì phím mở cửa sổ chính như trước.
  - Đếm xuôi: cứ 5 phút làm thì được nghỉ 1 phút, ít nhất 3 và nhiều nhất 30 phút; tự dừng sau 12 tiếng.
  - "Nhắc to" là công tắc riêng của từng Task. Tắt widget Nhắc to thì các Task đó nhắc bằng thẻ thường. Đang gõ thì nó đợi, lâu nhất 6 giây.
  - Việc đang làm: bấm Xong thì nó khen và mời việc tiếp theo, 20 giây sau tự nhường chỗ. "Đổi sang việc khác" chuyển cả lượt đang chạy sang việc mới.
  - Chồng việc: ngắt thì đồng hồ dừng, chỉ khi quay về tới việc đầu tiên đồng hồ mới chạy tiếp. Bấm chạy lại đồng hồ cũng tính là đã quay về.
  - Thêm nhanh và "Chợt nghĩ ra gì à?" luôn thêm vào Inbox.
  - Zét rủ nghỉ: ngồi liền 50 phút thì rủ, chờ lúc ngừng tay 5 giây mới hỏi. Rời máy 4 phút tính là đã nghỉ. "Lát nữa" là 20 phút, không trả lời trong 2 phút cũng vậy.
  - Kệ thả file chép file vào kho của app, file gốc không bị đụng tới. Kéo file từ kệ sang app khác thì app đó nhận một bản chép, file vẫn nằm trên kệ. Âm nền bật được nhiều tiếng một lúc, tự tắt khi hết lượt, chưa có nút chỉnh to nhỏ.
  - Hũ quà: bỏ dở một hũ thì mất phần đã để dành, có Hoàn tác. Bỏ tick một việc thì hũ vơi đi đúng phần đó, không bao giờ xuống dưới 0. Vừa đầy thì Zét trên desktop báo một lần. Từ hôm sau, Zét ở màn Tasks hỏi "Bạn đã nhận quà chưa?"; bấm "Để sau" thì hôm khác hỏi lại. Quà đã nhận và những việc đã đổi lấy nó nằm ở Profile, tab Main.
  - Khép ngày hiện từ 18 giờ. Năm của tôi tính theo năm dương lịch.

**Flashcard: người dùng yêu cầu 28/12/2026. Có từ bản 1.5.0, cho Windows và Android. Chưa có trên bản vẽ.**

- Người dùng muốn: mỗi ngày vài từ mới, số từ và ngôn ngữ tự chọn. Thẻ có hai hướng: người dùng tự viết, và lấy từ một nguồn có sẵn trên mạng. Repo không chứa từ vựng. Nguồn và cách chọn từ ở [ADR 0010](adr/0010-flashcard-lay-tu-tren-mang.md).
- Luật ở `core/src/deck.rs` và `core/src/act/dealing.rs`, con số ở `core/src/rules.rs`. Lấy từ ở `ai/src/deck.rs`, cất sẵn ở `shell/src/words.rs`. Widget ở `ui/widgets/src/desk/more/flash.rs` và `shell/src/widget/faces.rs`.
- Các điều sau do code tự chọn, người dùng chưa duyệt:
  - Có tiếng Anh, Trung, Nhật, Hàn, Pháp, Đức, Tây Ban Nha, và "Thẻ của tôi" là chỉ học thẻ tự viết. Bốn trình độ A1 tới B2. Mặc định 5 từ một ngày, chọn được từ 1 tới 30, chung cho mọi máy.
  - "Nhớ" thì gặp lại sau 1, 3, 7, 14, 30 rồi 60 ngày, sau đó coi như thuộc. "Chưa nhớ" thì gặp lại cuối lượt, và bắt đầu lại từ đầu dãy đó.
  - Bỏ vài ngày thì từ mới không dồn. Mỗi ngày ôn nhiều nhất gấp 6 lần số từ mới.
  - Thẻ tự viết vào ngay lượt hôm nay, học ngôn ngữ nào cũng gặp. Chỉ viết và xóa được ở widget trên PC.
  - Trên Android không có hoạt ảnh lật. Lần đầu bấm widget thì app mở thẳng bảng chọn ngôn ngữ.
  - Miễn phí trong Shop. Chưa cho XP: việc đó để thread Gamification quyết. Chưa có nút nghe phát âm.

**Mã xác thực: người dùng yêu cầu 28/12/2026. Có từ bản 1.5.0, chỉ cho Windows. Chưa có trên bản vẽ.**

- Người dùng muốn một widget như Google Authenticator. Người dùng chốt: thêm được bằng cách dán ảnh mã QR, và không làm bản Android vì điện thoại đã có nhiều app như vậy.
- Mỗi tài khoản một dòng, mã che sẵn. Bấm vào dòng thì mã hiện ra và được chép luôn, hết hạn thì tự che lại. Mất mạng vẫn chạy.
- Thêm bằng ảnh mã QR (dán hoặc chọn file), khóa, link `otpauth://`, hoặc mã QR "Chuyển tài khoản" của Google Authenticator.
- Người dùng báo dán ảnh mã QR không nhận (30/12/2026). Khi form đang mở thì Ctrl+V ở chỗ nào trong cửa sổ widget cũng vào form, và mở lại thanh là dán được ngay. Bấm vào ô dán không còn mở hộp chọn file, việc đó có nút riêng.
- Khóa cất ở đâu, vì sao không đồng bộ, và khi nào thì hỏi Windows Hello: [ADR 0011](adr/0011-khoa-xac-thuc-nam-trong-kho-cua-windows.md).
- Tính mã và đọc khóa ở `core/src/otp.rs`, đọc mã QR ở `files/src/image.rs`, cất khóa và chép mã ở `shell/src/codes.rs`. Widget ở `ui/widgets/src/desk/more/codes.rs`.
- Các điều sau do code tự chọn, người dùng chưa duyệt:
  - Miễn phí trong Shop, nằm ở nhóm "Bắt ý nghĩ và tài liệu".
  - Tài khoản xếp theo bảng chữ cái, chưa đổi tên được. Mỗi lúc chỉ hiện một mã.
  - Mã QR để chép sang điện thoại tự ẩn sau 60 giây.
  - Chưa tính được loại mã đếm lượt (HOTP). App nói rõ khi gặp loại này.

**Widget trên điện thoại: người dùng bảo đưa lên điện thoại (25/12/2026). Đã viết code và build cả 12 mẫu cho Android, chưa thử trên điện thoại thật; mẫu thứ mười ba mới viết code.**

- Nằm ở tab Mobile của bản vẽ, khung "Widget để chọn", giữ nguyên mã W1 tới W12: Zét nhắc việc, Thêm nhanh, Việc kế tiếp, Bốc một việc, Tuần này, Priority Matrix, Một habit, Bong bóng habit, Đưa vào Profile, Board gần đây, Khung ảnh, Đếm ngày.
- Màn hình chính Android chỉ cho widget nhận bấm và cuộn dọc, nên không có nhấn giữ, kéo thả hay gõ chữ: habit ghi bằng một lần bấm, cần gõ thì mở app. Widget chỉ đổi hình, không chạy hoạt ảnh.
- Code ở `shell/src/widget/` (tính hình và chỗ bấm) và ba file `Widgets.kt`, `Painter.kt`, `HabitPick.kt` trong `shell/gen/android`. Cách chạy ở [android.md](android.md).
- Bấm widget khi app đã tắt vẫn ghi thật vào dữ liệu. Các máy khác thấy ngay, vì điện thoại vẫn giữ kết nối khi app đã đóng (26/12/2026, xem [ADR 0003](adr/0003-dong-bo-qua-durable-object-mien-phi.md)).
- Widget thứ mười ba là **Nuôi thú** (người dùng yêu cầu 26/12/2026). Cho ăn, vuốt, quét dọn, tắt đèn, ngủ trưa ngay trên widget, theo đúng luật của Đảo nhỏ; hình con thú là chính hình trên desktop. Bấm vào thẻ hay nút hình ngôi nhà thì Đảo nhỏ mở ngay trong app: một tấm trượt từ đáy lên, chơi được đủ mọi thứ như trên máy tính. Shop trên điện thoại cũng mở được đảo. Trước đó điện thoại chưa có chỗ nào để chơi.
- Các chi tiết sau do code tự chọn, người dùng chưa duyệt:
  - Nuôi thú: nút to là việc đang cần nhất, nút nhỏ là việc kế tiếp. Được chăm xong thì nó vui 6 giây. Gặp khoảnh khắc hiếm thì widget kể ngay câu đó. Con chưa có tên, hay chưa mở đảo, thì bấm là vào app.
  - Tick xong thì việc còn đứng đó 6 giây, bấm lại là hoàn tác.
  - Thêm nhanh có nút micro như bản vẽ: bấm là app mở ra và nghe luôn.
  - Việc kế tiếp: còn trên 2 giờ thì chỉ nói "còn hơn", tới giờ rồi thì việc còn đứng thêm 1 tiếng.
  - Bốc một việc chọn trong các việc 15 phút, hết thì tới việc 1 tiếng.
  - Tuần này sang hôm sau thì về lại hôm nay.
  - Một habit: chọn habit lúc đặt widget, giữ tay vào widget để đổi. Chưa chọn thì lấy habit đầu tiên.
  - Đưa vào Profile: việc lớn xong trong 7 ngày qua mà chưa lưu. "Lớn" theo cùng mức với câu hỏi trong Cài đặt.
  - Board gần đây: mũi tên vẽ thẳng, không uốn như trên board.
- Cả 14 widget miễn phí. Shop chỉ khóa widget trên desktop; widget màn hình chính do Android đặt, app không chặn được lúc đặt.

**Chưa ai hỏi người dùng:**

- Dock của Profile trong bản vẽ có mục "Behance" và "Figma". Tạm hiểu là Linked folder bình thường, không phải kết nối tới hai dịch vụ đó.
- Tên "Zét" của mascot là tên tạm.

## Dịch vụ bên ngoài

Tình trạng ngày 24/12/2026. Kiểm tra lại bằng lệnh, đừng tin bảng này.

| Dịch vụ | Dùng để | Tình trạng | Kiểm tra |
|---|---|---|---|
| Cloudflare | Đồng bộ | Đã đăng nhập, server chạy ở địa chỉ ghi trong `.tools/dia-chi-server.md`, đã chạy thử | mở địa chỉ đó |
| Codex (gói ChatGPT) | AI trên PC | Đã đăng nhập, đã chạy thử | `codex login status` |
| Claude Code (gói Claude) | AI trên PC | Đã đăng nhập, đã chạy thử | `claude auth status` |
| OpenRouter, hoặc nơi khác có API kiểu OpenAI | AI và nghe giọng nói, khi người dùng tự chọn | Code xong 25/12/2026, bản Android xong 26/12/2026, chưa chạy với khóa thật. Người dùng tự dán khóa trong Cài đặt, mỗi máy một lần | Cài đặt, mục AI và giọng nói |
| kaikki.org (Wiktionary), và hai danh sách từ trên GitHub | Từ mới cho Flashcard | Code xong 28/12/2026, chưa chạy trong app | mở `https://kaikki.org/dictionary/English/meaning/b/bo/borrow.jsonl` |
| GitHub Releases | Nơi app tìm và tải bản mới | Code xong 27/12/2026, chưa có Release nào kèm `ban-moi.json` | `gh release view` có `ban-moi.json` |

Cloudflare không cần API key: Wrangler đăng nhập qua trình duyệt. Không đăng ký R2 và không nâng lên Workers Paid.

## Máy của người dùng

Kiểm tra ngày 23/12/2026:

- Rust đang là 1.77.2, và plugin thông báo của Tauri cần từ 1.94. Toolchain mặc định là `gnu`, trong khi Tauri trên Windows cần `msvc`.
- Đã có C++ Build Tools 2019 và Windows SDK 10.0.19041. Chưa có Android Studio.
- Ổ C còn khoảng 8 GB, ổ D còn 42 GB. Đặt toolchain, thư mục build và Android SDK ở ổ D.
- Các máy sẽ dùng app: một PC Windows, một điện thoại Android, một tablet Android.
