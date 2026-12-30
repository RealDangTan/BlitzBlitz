# BlitzBlitz

App quản lý công việc cá nhân: xong việc thật thì lên level thật. File này chốt nghĩa của từng từ để màn hình, tài liệu và code gọi cùng một thứ bằng cùng một tên.

## Công việc

**Task**:
Một việc cần làm, gồm tiêu đề, mô tả và các **Sub-task** nếu có.
_Tránh_: todo, note, file markdown

**Sub-task**:
Một **Task** nằm trong một **Task** khác. Nó là task thật, nên tick và kéo thả được.
_Tránh_: checklist item, mini task

**Repeating task**:
Một **Task** phải làm định kỳ, như đóng tiền nhà. Xong một lượt thì lượt kế tiếp hiện đúng ngày.
_Tránh_: Habit

**Planned date**:
Ngày hoặc khoảng ngày người dùng định làm một **Task**. Qua ngày này thì việc chưa trễ, chỉ là còn từ hôm trước.
_Tránh_: due date, hạn, deadline

**Deadline**:
Ngày một **Task** thật sự phải xong, vì trễ thì có hậu quả. Chỉ **Task** quá **Deadline** mới gọi là việc trễ.
_Tránh_: **Planned date**, ngày đến hạn (nói trống không)

**Pick**:
Một **Task** được chọn làm trọng tâm của một ngày.
_Tránh_: focus, ưu tiên, **Priority**

**Cold task**:
Một **Task** đã bị dời nhiều lần hoặc lâu không ai đụng tới, nên cần hỏi xem còn muốn làm không.
_Tránh_: việc trễ, việc quá hạn

**All**:
Danh sách gom mọi **Task** đang cần làm từ **Inbox** và mọi **Task folder**, không gồm **Someday** và **Dropped**.
_Tránh_: tất cả, Today

**Inbox**:
Nơi chứa mọi **Task** chưa được xếp vào **Task folder** nào.
_Tránh_: hộp thư, mặc định

**Task folder**:
Một nhóm **Task** do người dùng đặt ra ở màn Tasks, có tên, icon và màu tự chọn. Nó chỉ có trong app, không phải thư mục trên ổ đĩa.
_Tránh_: list, project, thư mục (nói trống không)

**Section**:
Một phần có tên bên trong **Inbox** hoặc **Task folder**. Ở kiểu xem Kanban, mỗi **Section** là một cột.
_Tránh_: group, cột (đó là hình dáng, không phải tên)

**Sticky note**:
Một **Task** ở dạng tờ giấy ghi chú. Nó có đủ tiêu đề, mô tả, Sub-task, tag và ngày như mọi task, chỉ không tick xong được và ở mãi trên bảng cho tới khi bị xóa. Người dùng chọn được màu giấy, và đổi qua lại giữa task và sticky note.
_Tránh_: memo, note

**Countdown**:
Một **Task** ở dạng đếm ngày: còn bao lâu tới một ngày (Tết, sinh nhật), hoặc đã bao lâu từ một ngày (ngày yêu nhau). Không tick xong được.
_Tránh_: Deadline (đó là hạn của một việc), kỷ niệm, sự kiện

**Memo**:
Một ảnh, video hoặc file đưa vào màn Tasks. Nằm trong một **Section** hoặc ở ngoài mọi **Section**, không tick xong được.
_Tránh_: media, đính kèm (đó là file nằm trong mô tả của **Task**)

**Today**:
Danh sách gom việc định làm hôm nay, việc còn từ hôm trước và việc tới **Deadline** từ **Inbox** và mọi **Task folder**, cùng các **Habit** hôm nay chưa đủ **Daily goal**.
_Tránh_: lịch, agenda

**Archive**:
Nơi chứa mọi **Task** đã xong. Tick xong thì **Task** rời danh sách và vào đây.
_Tránh_: thùng rác (nơi chứa đồ đã xóa), lịch sử

**Someday**:
Nơi chứa **Task** để sau: vẫn có thể làm, nhưng không phải lúc này.
_Tránh_: backlog, **Archive**

**Dropped**:
Trạng thái của **Task** mà người dùng đã quyết định không làm nữa. Nó được giữ lại để xem, không phải đã xong và không phải đã xóa.
_Tránh_: hủy, thất bại, thùng rác

**Priority**:
Độ quan trọng của một **Task**: None, Low, Medium hoặc High. Không liên quan tới **Effort**.
_Tránh_: độ khó, XP

**Effort**:
Công sức một **Task** cần, theo 4 mức: 15 phút, 1 tiếng, nửa ngày hoặc cả ngày. Người dùng chọn, hoặc app đọc ra từ độ dài trên lịch.
_Tránh_: priority, độ quan trọng

**Tag**:
Một nhãn người dùng tự đặt tên, icon và màu để gắn vào **Task**, như "Khách hàng". Không tính vào tiến bộ.
_Tránh_: Skill, category, label

**Habit**:
Một thói quen người dùng muốn rèn, như đọc sách. Nó sống ở màn Habit và tách khỏi **Task**.
_Tránh_: Repeating task

**Cue**:
Mốc gợi nhớ để làm một **Habit**: một hoặc nhiều giờ trong ngày, một hoàn cảnh, hoặc ngay sau một **Habit** khác.
_Tránh_: nhắc giờ (chỉ là một cách báo), trigger

**Stack**:
Các **Habit** nối nhau bằng **Cue** "sau một Habit khác", làm lần lượt cái này xong tới cái kia. Trên màn hình viết "Làm nối nhau".
_Tránh_: chuỗi (đã dùng cho **Streak**), nhóm habit (dễ lẫn với section)

**Weekly goal**:
Số ngày người dùng muốn làm một **Habit** trong một tuần lịch. Đủ thì tuần đó được tính vào **Streak**. Chọn được những thứ cụ thể: khi đó số ngày bằng số thứ đã chọn, **Habit** chỉ hiện trong Today và nhắc vào các thứ đó, còn làm bù ngày khác vẫn tính.
_Tránh_: chỉ tiêu

**Daily goal**:
Số lần người dùng muốn làm một **Habit** trong một ngày, như uống nước 5 lần. Không đặt thì là 1. Làm đủ mới tính là xong ngày đó.
_Tránh_: tần suất, số lần nhắc

**Streak**:
Số ngày liền làm đủ một **Habit**, hoặc số tuần liền đủ **Weekly goal** nếu có đặt. Trên màn hình gọi là "chuỗi".
_Tránh_: Streak của cả app, chuỗi XP

**Rest day**:
Một ngày người dùng chủ ý nghỉ một **Habit**. Không tính là làm, cũng không tính là lỡ, và không làm đứt **Streak**.
_Tránh_: ngày lỡ, skip

**Swap habit**:
Một **Habit** làm thay cho thói quen xấu. Chỉ đếm lần làm việc thay thế.
_Tránh_: thói quen xấu, bad habit

**Settled habit**:
Một **Habit** đã thành nếp, làm mà không cần nghĩ, nên không cần nhắc nữa.
_Tránh_: hoàn thành, Archive

**Habit log**:
Lời người dùng kể lại sau khi làm một **Habit** trong một ngày: sức hôm đó và làm thế nào. Mỗi ngày một lời kể, chỉ hỏi với Habit đã bật. Trên màn hình gọi là "Nhật ký".
_Tránh_: Result (đó là của việc lớn và **Project**), Completion, ghi chú

**Weekly review**:
Một **Repeating task** có sẵn để mỗi tuần nhìn lại việc đã xong và chọn việc cho tuần tới.
_Tránh_: báo cáo, tổng kết

**Completion**:
Một lần làm xong một **Task**, **Sub-task** hoặc **Habit**. Nó tự nhớ đó là việc gì, lúc nào, **Effort**, **Task folder** và **Project** khi đó, nên vẫn còn nguyên khi việc bị xóa, và chỉ mất khi người dùng bỏ tick.
_Tránh_: lịch sử, log

## Tiến bộ

**XP**:
Điểm tính ra từ các **Completion**. XP đo công sức, không đo độ quan trọng.
_Tránh_: điểm thưởng, **Coin**, **Energy**

**Level**:
Bậc tính ra từ tổng **XP**.
_Tránh_: rank, hạng

**Level gift**:
Món mở ra khi tới một **Level**: hộp **Coin**, một **Widget**, một **Wear**, một quả trứng, một kiểu thẻ đếm ngày, một ảnh bìa hoặc một **Wallpaper**. Tới Level nào thì có mọi món tới Level đó, không phải bấm nhận. Trên màn hình gọi là "Quà lên Level".
_Tránh_: **Gift jar**, **Achievement**, phần thưởng

**Gift jar**:
Một món quà thật người dùng tự hứa cho mình, giá tính bằng giờ công sức. **XP** có thêm thì hũ đầy thêm, và nhận quà không làm mất **XP**. Trên màn hình gọi là "Hũ quà".
_Tránh_: **Coin**, ví, phần thưởng (nói trống không)

**Achievement**:
Một dấu mốc từ việc thật, như xong Task đầu tiên hay có 100 ngày làm một **Habit**. Mỗi cái mở một món trong game nuôi thú mà **Coin** không mua được, trừ bốn cái bí mật chỉ để vui. Trên màn hình gọi là "Thành tích".
_Tránh_: huy hiệu, nhiệm vụ, **Level**

**Skill**:
Đã bỏ ngày 24/12/2026, không dùng trên màn hình nào. Tên này chỉ còn trong `core` để đọc dữ liệu cũ.
_Tránh_: **Tag** (nhãn tự do, không phải năng lực), category

## Game nuôi thú

**Pet**:
Một con thú thuộc loài tưởng tượng, sống trong game nuôi thú. Trên màn hình gọi là "Thú". Quả trứng cũng là một **Pet** chưa nở.
_Tránh_: mascot, **Avatar**, Zét

**House**:
Nhà của một **Pet**, gồm bếp, phòng chơi, phòng tắm và phòng ngủ. Mỗi lúc chỉ một **Pet** ở nhà, và chỉ con đó cần chăm. Trên màn hình gọi là "Nhà".
_Tránh_: **Isle**, room, chuồng

**Gauge**:
Một trong bốn thanh của **Pet** đang ở nhà: No, Vui, Khỏe, Sạch, mỗi thanh 4 nấc và không bao giờ xuống dưới một nấc. Trên màn hình gọi bằng tên từng thanh.
_Tránh_: thanh máu, HP, **Energy** (đó là của người dùng, không phải của **Pet**)

**Care**:
Một việc người dùng làm với **Pet** ở nhà: cho ăn, chơi, tắm, tắt đèn, vuốt lâu. Trên màn hình gọi là "chăm".
_Tránh_: nhiệm vụ, **Task**, **Completion**

**Treat**:
Món ăn trả bằng một **Energy**, thứ duy nhất làm **Pet** lớn. Trong code của bản 0.1 là `Meal`. Trên màn hình gọi là "Món ngon".
_Tránh_: thức ăn (nói trống không), món no và đồ vặt (hai loại miễn phí)

**Form**:
Dáng của một **Pet** khi lớn, tùy cách người dùng đã chăm: Gốc, Ú, Lanh hoặc Êm. Không di truyền, không có dạng xấu. Trên màn hình gọi là "Dạng".
_Tránh_: loài, gen, cấp, tiến hóa

**Bond**:
Số ngày người dùng đã chăm một **Pet**, không cần liên tục và không bao giờ giảm. Trên màn hình gọi là "ngày bên nhau".
_Tránh_: **Streak**, điểm thân, **Level**

**Moment**:
Một cảnh hiếm thỉnh thoảng gặp lúc chăm **Pet**, gặp rồi thì dán vào sổ và xem lại được. Trên màn hình gọi là "Khoảnh khắc".
_Tránh_: thành tích, sự kiện

**Whim**:
Một trò **Pet** tự bày ra khi không thiếu gì, để bạn bấm vào hoặc lờ đi. Trên màn hình gọi là "Trò nũng".
_Tránh_: nhắc nhở, nhiệm vụ, đòi hỏi

**Trick**:
Một trò **Pet** học được khi đủ **Bond**, bấm vào thì nó diễn. Trên màn hình gọi là "Trò nó biết".
_Tránh_: **Whim**, trò chơi, kỹ năng

**Wear**:
Một món **Pet** đeo được: mở bằng cách chăm, là **Level gift**, hoặc mua một lần ở **Shop**. Mỗi món chỉ có một đường. Trên màn hình gọi là "Đồ đeo".
_Tránh_: **Decor**, skin, vật phẩm

**Isle**:
Hòn đảo nơi các **Pet** ở, và cũng là tên **Widget** chứa cả trò chơi; trên điện thoại nó mở ngay trong app. Trên màn hình gọi là "Đảo nhỏ".
_Tránh_: map, garden, farm

**Trip**:
Một chuyến thám hiểm: một tới ba **Pet** rời đảo, rồi về với **Coin** và có khi một **Curio**. Trên màn hình gọi là "Thám hiểm".
_Tránh_: quest, nhiệm vụ, Session

**Curio**:
Một món nhỏ gặp được trong **Trip**, để sưu tầm chứ không bán. Trên màn hình gọi là "Đồ lạ".
_Tránh_: item, loot, rác

**Decor**:
Một món trang trí mua bằng **Coin**, đặt lên **Isle** hoặc cất đi, trả lại lúc nào cũng được đủ **Coin**. Trên màn hình gọi là "Đồ".
_Tránh_: item, vật phẩm

**Plot**:
Một ô đất trên **Isle** để đặt **Decor**, mua thêm bằng **Coin**. Trên màn hình gọi là "Ô đất".
_Tránh_: slot, tile

**Energy**:
Thứ nuôi game, chỉ có được từ việc thật và **Habit**. Trên màn hình gọi là "Năng lượng".
_Tránh_: **XP**, **Effort**, thể lực

**Coin**:
Tiền của app, có được khi làm việc, lên **Level** và đi thám hiểm. Tiêu ở **Shop** và trong game nuôi thú, không đổi ra quà thật, không bán bằng tiền thật. Trên màn hình gọi là "Xu".
_Tránh_: **XP**, **Gift jar**, điểm

## Tài liệu và ý tưởng

**Linked folder**:
Một thư mục có thật trên PC mà app đọc tại chỗ, như Obsidian mở một vault.
_Tránh_: Task folder, thư mục (nói trống không), import

**Project**:
Một **Linked folder** trong Profile, kể về một dự án của người dùng. **Task folder** và **Board** gắn được vào nó.
_Tránh_: Task folder, repo

**Result**:
Điều người dùng ghi lại khi xong một việc lớn hoặc khép một **Project**: nó đã đem lại gì, lưu ở Profile để sau này viết CV.
_Tránh_: ghi chú, log

**Board**:
Một mặt vẽ tự do để nghĩ ý tưởng. Một ghi chú trên board có thể trở thành **Task**, và tick ở đâu thì nơi kia cũng xong.
_Tránh_: canvas, Kanban, file board

**Stamp**:
Một hình dán nhỏ có sẵn của app, đóng lên **Board** để khen, đánh dấu hay thả cảm xúc. Trên màn hình gọi là "Sticker".
_Tránh_: icon, emoji, con dấu

**Shape library**:
Các hình có sẵn của app để đặt lên **Board**, chia nhóm: cơ bản, sơ đồ luồng, kỹ thuật, công việc. Trên màn hình gọi là "Thư viện hình".
_Tránh_: Preset (là cả một mẫu board), bộ icon

**Preset**:
Một mẫu có sẵn của app để đặt lên **Board**, như persona hay customer journey: đủ khung, ghi chú và nội dung ví dụ. Đặt xong thì mọi thứ là món bình thường của Board. Trên màn hình gọi là "mẫu".
_Tránh_: starter, template, đồ mẫu (là dữ liệu có sẵn ở lần đầu mở app)

**Main**:
Trang đầu của Profile, kể về người dùng bằng các **Block**.
_Tránh_: dashboard, home

**Block**:
Một khối trên **Main**: một phần người dùng kể về mình như Kinh nghiệm, viết trong app hoặc đưa vào từ `MYSELF.md`, hoặc phần app tự góp như **Level** và **Project**. Trên màn hình gọi là "khối".
_Tránh_: card, widget, section

**Shop**:
Quầy hàng trong Profile, nơi dùng Xu (**Coin**) mua widget, đồ làm đẹp cho app và đồ cho game nuôi thú. Không bán gì bằng tiền thật.
_Tránh_: store, chợ

**Avatar**:
Hình đại diện của người dùng: một nhân vật có sẵn hoặc ảnh của họ. Hiện cạnh tên trong Profile và ở tab Profile.
_Tránh_: mascot (đó là nhân vật của app), icon, logo

**Wallpaper**:
Tranh nằm sau màn Tasks, chọn trong Cài đặt. Có mấy tấm sẵn, còn lại là **Level gift** hoặc mua ở **Shop**. Trên màn hình gọi là "Hình nền".
_Tránh_: ảnh bìa (cái đó ở đầu **Main**), theme, background

**App icon**:
Hình của chính app ở cửa sổ, thanh tác vụ, khay, lối tắt và màn hình điện thoại, chọn trong Cài đặt cho riêng từng **Device**. Có ba icon sẵn, còn lại là **Level gift** hoặc mua ở **Shop**. Trên màn hình gọi là "Icon app".
_Tránh_: logo, **Avatar**, icon (nói trống không, dễ lẫn với hình nhỏ trên nút)

## Ngoài cửa sổ app

**Flashcard**:
Một thẻ hai mặt để học thuộc: mặt trước là từ hay câu hỏi, mặt sau là nghĩa hay câu trả lời. Người dùng tự viết, hoặc app lấy từ trên mạng. Cũng là tên **Widget** hiện các thẻ của hôm nay.
_Tránh_: card (dễ lẫn với thẻ trên màn hình), từ vựng, deck

**Code account**:
Một tài khoản ở trang web hay app khác, có bật xác thực hai lớp, mà app tạo mã đăng nhập giúp. Trên màn hình gọi là "tài khoản", và **Widget** hiện chúng gọi là "Mã xác thực".
_Tránh_: login, 2FA, token

**Setup key**:
Chuỗi bí mật trang web đưa lúc bật xác thực hai lớp, thường nằm trong mã QR. Ai có nó thì tạo được mã của **Code account** đó mãi mãi. Trên màn hình gọi là "khóa".
_Tránh_: mật khẩu, mã (mã là dãy số đổi mỗi 30 giây), secret

**Widget**:
Một mảnh nhỏ của app dùng được khi không mở cửa sổ chính, như Pomodoro. Trên desktop nó nằm trong **Widget bar**, ghim ra ngoài, hoặc cả hai. Trên điện thoại nó nằm ở màn hình chính.
_Tránh_: plugin, tiện ích, gadget

**Widget bar**:
Thanh trượt ra từ mép màn hình khi đưa chuột vào góc, chứa các **Widget**.
_Tránh_: sidebar, dock, rail

**Fold**:
Thu một **Widget** đang ghim thành một thẻ con chỉ nói điều cần biết nhất. Bấm thẻ con thì mở ra lại. Trên màn hình gọi là "Thu nhỏ".
_Tránh_: minimize, nép (đó là cất vào mép màn hình)

**Count-up**:
Một lượt làm việc không đặt trước độ dài: đồng hồ chạy tới khi người dùng muốn nghỉ, làm càng lâu thì nghỉ càng dài. Trên màn hình gọi là "Đếm xuôi". Trong code là `PomoKind::Flow`.
_Tránh_: **Countdown**, stopwatch, Session

**Pile**:
Việc đang làm cùng những việc bị thứ khác chen vào nên phải chờ, cái mới ngắt nằm trên cùng. Trên màn hình gọi là "Chồng việc". Mỗi tầng trong code là một `Halt`.
_Tránh_: **Stack** (đó là các **Habit** nối nhau), Someday, hàng đợi

**Idea**:
Một ý chợt nghĩ ra lúc đang làm việc khác. Nó đậu trong app tới hết lượt làm, rồi người dùng cho nó thành **Task** hoặc bỏ. Trên màn hình gọi là "ý".
_Tránh_: **Sticky note**, Inbox, note

**Work log**:
Những dòng người dùng tự viết trong ngày về việc vừa làm được, gắn được với **Project**. Trên màn hình gọi là "Nhật ký công việc".
_Tránh_: **Habit log**, **Completion** (cái đó app tự ghi), **Result**

**Loud reminder**:
Lời nhắc phủ cả màn hình, chỉ dành cho **Task** mà người dùng bật "Nhắc to". Chỉ có trên PC; trên điện thoại thẻ nhắc của **Task** là tấm nhỏ ở đáy màn hình. Thẻ nhắc của **Habit** trên điện thoại cũng phủ cả màn hình, nhưng không gọi là "Nhắc to".
_Tránh_: báo thức, alarm, popup

## Nhiều máy

**Device**:
Một máy của người dùng đã được nối vào dữ liệu chung: PC, điện thoại hoặc tablet.
_Tránh_: tài khoản, client

**PC-only**:
Trạng thái của mọi thứ trong **Linked folder** và của **Project**: chỉ nằm trên PC, máy khác không thấy.
_Tránh_: private, offline

**Local**:
Trạng thái mặc định của **Board** và thư mục board: chỉ nằm trên **Device** này. Trên màn hình gọi là "chỉ ở máy này".
_Tránh_: private, offline

**On cloud**:
Trạng thái của **Board** hoặc thư mục board mà người dùng đã đưa lên để mọi **Device** thấy và cùng sửa. Trên màn hình là hình đám mây. Trong code là ô `cloud`.
_Tránh_: Synced, backup, upload, share

## AI và hệ thống khác

**Zét**:
Mascot của app, cũng là tên của AI mà người dùng trò chuyện. Tên tạm.
_Tránh_: bot, trợ lý, agent (trên màn hình)

**Cuộc trò chuyện**:
Một lần nói chuyện với **Zét**, cất trên máy này để mở lại. Danh sách các cuộc trên màn hình gọi là "Lịch sử". Trong code là `ChatSaved`.
_Tránh_: phiên, session (trên màn hình)

**Tracing**:
Bảng trong khung chat cho người lập trình xem từng lần gọi AI. Trong code, một lần gọi là `Trace`, cả bảng là `Tracing`.
_Tránh_: log, nhật ký

**API**:
Cách gọi AI hoặc nghe giọng nói bằng khóa của người dùng, qua OpenRouter hay một máy chủ khác. Khác với ChatGPT và Claude, là gói tháng chạy qua công cụ có sẵn trên máy. Trong code là `ApiSet`.
_Tránh_: provider, nhà cung cấp

**Gói nghe**:
Bộ nghe giọng nói chạy ngay trên máy, cả PC lẫn Android. Người dùng chọn những tiếng mình nói rồi tải một lần. Trong code là `VoicePack`, mỗi tiếng là `Tongue`.
_Tránh_: TTS (là đọc chữ thành tiếng, chiều ngược lại), model nghe (là tên model khi nghe qua API)

**Link** (chỉ trong code):
Một hệ thống ngoài mà **Zét** dùng được qua MCP. Trên màn hình gọi là "hệ thống khác" kèm tên người dùng đặt.
_Tránh_: plugin, connector, đường link

**Door** (chỉ trong code):
Cửa MCP của app, để hệ thống khác trên cùng máy gọi vào. Trên màn hình gọi là "Cho hệ thống khác dùng app này".
_Tránh_: server (đã dùng cho nơi đồng bộ)

**Flow** (chỉ trong code):
Sơ đồ các bước mà **Zét** hay hệ thống ngoài vẽ lên **Board**. Vẽ xong thì nó là các ô và mũi tên bình thường. Trên màn hình gọi là "sơ đồ".
_Tránh_: workflow, diagram

## Tên tiếng Anh trên màn hình

Bản tiếng Anh của app gọi các thứ trên như sau. Tên nào không có ở đây thì giữ nguyên tên chuẩn.

| Tiếng Việt | English |
|---|---|
| Để sau | Someday |
| Thôi | Dropped |
| Trọng tâm | Focus |
| Đếm ngày | Countdown |
| Đếm xuôi | Count up |
| Chồng việc | On hold |
| Nhắc to | Loud reminder |
| Nhật ký công việc | Work log |
| Báo lại | Snooze |
| Nhìn lại tuần | Weekly review |
| Kết quả nổi bật | Highlights |
| Thành nếp | Second nature |
