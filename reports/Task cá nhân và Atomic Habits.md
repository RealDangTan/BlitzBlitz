# Quản lý Task và Habit cho hiệu quả, rồi đưa vào app

*Viết ngày 24/12/2026, để cùng brainstorm. Chưa có gì ở đây là quyết định, và báo cáo này không sửa tài liệu nào của dự án. Nó nối tiếp báo cáo [Gamification và ghi nhớ thành quả](Gamification%20và%20ghi%20nhớ%20thành%20quả.md); mã như A5, B2 là chức năng trong báo cáo đó.*

**Cách đọc.** Câu có link là điều một nghiên cứu hoặc một trang cụ thể nói. Câu ghi **Suy luận** là ý của người viết, chưa ai thử. Từ viết hoa có nghĩa như trong GLOSSARY.

**Độ chắc.** *Mạnh*: nhiều thử nghiệm cùng hướng. *Vừa*: vài nghiên cứu tốt, thường ở lĩnh vực khác. *Yếu*: nghiên cứu nhỏ, hoặc chỉ hỏi cảm nhận. *Chưa ai thử*: chỉ là lời khuyên phổ biến.

## 1. Kết luận ngắn

1. **Không có phương pháp quản lý việc nào được chứng minh trọn gói.** GTD, Eisenhower, Ivy Lee, 1-3-5 đều chưa thấy ai thử nghiệm đàng hoàng. Nên lấy từng mảnh tốt, không dựng cả bộ.
2. **Danh sách việc hỏng ở khâu chọn và dọn, không phải ở khâu ghi.** Ghi thì phải thật nhanh. Còn "hôm nay làm gì" và "việc này còn sống không" mới là chỗ app cần giúp.
3. **Ba mảnh đáng làm nhất cho Task:** mỗi ngày chọn vài việc trong một phút; tách "ngày định làm" khỏi "hạn chót thật"; và hỏi một lần khi một việc đã nguội.
4. **Atomic Habits dùng được, nhưng phải sửa vài chỗ.** Phần tốt nhất là mốc gợi nhớ, làm cho dễ, thấy kết quả ngay và đếm số lần. Phần nên bỏ là hợp đồng phạt, trả tiền phạt và lời hứa "tốt hơn 37 lần".
5. **Luật 2 phút nên thành hai mức:** một mức tối thiểu cho ngày tệ, một mức đầy đủ cho ngày thường. Mức nào cũng tính.
6. **Task và Habit gặp nhau ở buổi nhìn lại tuần, dưới 10 phút.** Buổi đó cũng chữa luôn chuyện quên mình đã làm gì.
7. **Có năm chỗ app đang chốt mà nên xem lại** (mục 5). Lớn nhất là việc trễ nằm đầu Today.

## 2. Task: điều gì thật sự có ích

### Danh sách việc thường hỏng ra sao

Một nghiên cứu nhỏ đếm được mỗi người có khoảng 74 việc đang mở, nằm rải ở 11 chỗ, và chỉ 14% nằm trong một danh sách. Cũng nhóm tác giả đó theo dõi 287 việc và suy ra: việc gì sau khoảng hai tuần chưa làm thì có lẽ sẽ không bao giờ làm ([Bellotti 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)).

Dữ liệu mới của 957 người dùng một app lập kế hoạch cho hình ảnh giống vậy: sau sáu tuần, 49,5% việc xong, 32% bị bỏ, 18,5% còn treo, và số bị bỏ gần như ngừng tăng từ ngày thứ 10 ([Halder 2026](https://arxiv.org/abs/2609.15904), chưa bình duyệt, ba tác giả làm cho chính app đó).

Bốn nguyên nhân lặp lại nhiều nhất: việc ghi quá mơ hồ, dự án đội lốt một việc, ngày đặt cho có, và không ai mở danh sách ra xem.

### Mảnh nào nên lấy

| Mảnh | Bằng chứng | Độ chắc | Nên làm trong app |
|---|---|---|---|
| **Ghi nhanh, không bắt điền gì** | Người ta ghi rất ngắn, và chỉ ghi khi dễ | Vừa | Giữ nguyên: gõ rồi Enter |
| **Ít việc mở cùng lúc** | Thẩm phán Ý xử nhiều vụ song song thì xong chậm hơn ([Coviello 2015](https://econpapers.repec.org/RePEc:bla:jeurec:v:13:y:2015:i:5:p:906-947)). Sáu thẩm phán chuyển sang làm dứt vụ cũ trước thì thời gian mỗi vụ giảm 12% ([Bray 2016](https://www.kellogg.northwestern.edu/faculty/bray/doc/judges/judge.pdf)) | Vừa cho "ít"; không ai biết con số đúng | Chọn vài việc trọng tâm, không khóa cứng |
| **Có sẵn bước đầu tiên** | Được người khác viết sẵn các bước: xong 47,1% việc. Chỉ được nhắc tự viết: 40,0%. Không có gì: 37,8% ([Kokkalis 2013](https://hci.stanford.edu/publications/2013/TaskGenies/TaskGenies-ToCHI2013.pdf)) | Vừa | Zét gợi ý sẵn một bước để bạn sửa, thay vì hiện ô trống "bước tiếp theo?" |
| **Để lại một dòng khi dừng giữa chừng** | Ghi nhanh "đang ở đâu, lần sau làm gì" giúp đầu óc rời việc cũ dễ hơn ([Leroy & Glomb 2018](https://ideas.repec.org/a/inm/ororsc/v29y2018i3p380-397.html)) | Vừa tới yếu | Ô "Lần sau bắt đầu từ..." khi dừng Pomodoro mà việc chưa xong |
| **Kế hoạch ngắn mỗi ngày** | Ngày nào có lên kế hoạch thì thấy hăng hái hơn, nhưng lợi ích mờ đi khi bị cắt ngang nhiều ([Parke 2018](https://lbsresearch.london.edu/id/eprint/894/1/Parke%20et%20al.%20(JAP).pdf)) | Vừa tới yếu | Chọn việc trong một phút, chừa chỗ trống |
| **Nhìn lại mỗi tuần** | 208 người, khoảng 8 phút mỗi thứ Hai: ít việc dở dang hơn, ít nghĩ ngợi hơn. Phần có tác dụng là nghĩ trước về trở ngại. Không có nhóm so sánh ([Uhlig 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10952538/)) | Vừa tới yếu | Một bước tuần dưới 10 phút, bỏ qua được |
| **Buông việc không còn cần** | Người biết buông mục tiêu không đạt được thì bớt căng thẳng, nhưng đây là mục tiêu cuộc đời, không phải việc vặt ([Riddell 2025](https://eprints.soton.ac.uk/506833/)) | Vừa, chỉ là tương quan | "Thôi không làm" là một cách kết thúc đàng hoàng |

### Mảnh nào nên bỏ hoặc làm khác

- **Hạn chót tự đặt để ép mình.** Bài nghiên cứu nổi tiếng nhất ủng hộ cách này (Ariely & Wertenbroch 2002) đã bị rút ngày 2/9/2026 vì dữ liệu có dấu hiệu bị sửa ([Retraction Watch](https://retractionwatch.com/2026/09/03/procrastination-study-duke-dan-ariely-psychological-science-data-colada-tampering-retraction/)). Làm lại với 124 người thì không thấy tác dụng ([Hyndman & Bisin](https://bpb-us-e1.wpmucdn.com/wp.nyu.edu/dist/c/16384/files/2025/09/Ariely_Replication-1.pdf)). Vì vậy app không nên tự gợi ý hạn chót.
- **Hạn chót thật nhưng còn xa.** Hạn càng dài, người ta càng thấy việc khó và càng trì hoãn ([Zhu 2019](https://academic.oup.com/jcr/advance-article/doi/10.1093/jcr/ucy030/4962206)). **Suy luận:** nên hỏi "bắt đầu ngày nào?" và cho việc hiện vào Today từ ngày đó.
- **Ma trận Eisenhower.** Chưa thấy ai thử, và lưới bốn ô là của Stephen Covey (1989), không phải của Eisenhower. Priority matrix của bạn khác: nó đặt độ quan trọng cạnh công sức. Cứ giữ như một bản đồ để ngắm.
- **Làm việc dễ trước.** Trong một trò chơi giao việc, người được bảo làm việc nhỏ trước kiếm 8,8 điểm, làm việc lớn trước được 15,2. Trò chơi được dựng để việc lớn có giá hơn, nên nó cho thấy cái bẫy, không phải luật chung ([Rusou 2020](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/71EC8D2356D1313AB5E7D788BBEBAA93/S1930297500007518a.pdf/the-psychology-of-task-management-the-smaller-tasks-trap.pdf)). Đừng xếp Today theo việc ngắn nhất.
- **Pomodoro 25/5 cứng.** Ba nghiên cứu trên sinh viên không thấy nó giúp xong nhiều việc hơn so với tự chọn lúc nghỉ ([Smits 2025](https://pmc.ncbi.nlm.nih.gov/articles/PMC12292963/), [Göksu 2026](https://www.mdpi.com/2076-328X/16/7/1158), [Biwer 2023](https://pubmed.ncbi.nlm.nih.gov/36859717/)). Giữ widget, nhưng cho đổi độ dài và cho làm tiếp khi chuông reo.
- **Xếp lịch từng giờ một cách tự động.** Reclaim, một app nổi tiếng về việc này, đã lùi lại: bản 2.0 không còn tạo lịch cho mọi việc mà chỉ gợi ý ([Reclaim](https://help.reclaim.ai/en/articles/16558552-reclaim-2-0-tasks-overview)).

## 3. Atomic Habits: từng quy luật, giữ gì và sửa gì

Sách gốc chưa được mở; phần này dựa trên trang của tác giả, tờ tóm tắt chính thức và các nghiên cứu độc lập.

| Quy luật | Sách khuyên | Bằng chứng nói gì | Trong app |
|---|---|---|---|
| **1. Rõ ràng** | Gắn vào giờ, nơi, hoặc sau một thói quen cũ | Mốc giờ và mốc "sau khi làm X" ngang nhau ([Keller 2021](https://pubmed.ncbi.nlm.nih.gov/33405284/)). Ba kế hoạch cho cùng một thói quen không có tác dụng, một kế hoạch thì có vẻ giúp ([Verhoeven](https://bps.org.uk/research-digest/less-more-when-it-comes-beating-bad-habits)) | **Giữ:** đúng một mốc cho mỗi Habit |
| | Làm đúng giờ, đúng chỗ | 2.508 nhân viên: thưởng cho tập lúc nào cũng được thì đi tập nhiều hơn thưởng cho khung giờ cố định, thêm 0,19 buổi mỗi tuần ([Beshears 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8734590)) | **Sửa:** mốc chỉ để gợi nhớ, làm giờ nào cũng tính đủ |
| **2. Hấp dẫn** | Ghép với thứ mình thích | Nghe sách hay chỉ ở phòng tập: tăng 51% lúc đầu, rồi phai và mất hẳn sau kỳ nghỉ ([Milkman 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC4381662)) | **Sửa:** một ô chữ tùy chọn, không làm gì hơn |
| | | Thấy vui khi làm thì theo được lâu; thấy "quan trọng" thì không giúp ([Woolley & Fishbach 2017](https://nationalaffairs.com/blog/detail/findings-a-daily-roundup/whatever-you-want)) | **Thêm:** lúc tạo Habit, hỏi "làm kiểu nào thì bạn thấy vui?" |
| **3. Dễ dàng** | Luật 2 phút | Chưa thấy thử nghiệm nào. Mục tiêu dễ có tác dụng chỉ khoảng một nửa mục tiêu khó, 0,25 so với 0,45 ([Epton 2017](https://dspace.stir.ac.uk/bitstream/1893/25978/1/goal%20meta%20(2017.09.25).pdf)) | **Sửa:** mức tối thiểu và mức đầy đủ |
| | Tăng dần, khó hơn khoảng 4% | Không có bằng chứng cho con số. Mục tiêu tính từ chính số bước gần đây của mỗi người thì giữ được lâu hơn mốc 10.000 bước cố định ([Adams 2017](https://pmc.ncbi.nlm.nih.gov/articles/PMC5372290)) | **Sửa:** gợi ý nâng mức dựa trên chính bạn, luôn hỏi trước |
| **4. Thỏa mãn** | Thưởng ngay | Thưởng nhỏ trả ngay hơn thưởng lớn trả sau (cùng nghiên cứu Adams) | **Giữ:** nhấn giữ, bong bóng to lên ngay |
| | Đánh dấu mỗi lần làm | Tự theo dõi là món có bằng chứng dày nhất, 138 nghiên cứu ([Harkin 2016](https://eprints.whiterose.ac.uk/id/eprint/87431/)) | **Giữ:** đếm số lần, không nối chuỗi |
| | Đừng lỡ hai lần | Quay lại sớm là đúng. Con số "hai" thì không có gì chứng minh | **Sửa:** mừng khi quay lại, không đếm số lần lỡ |
| | Hợp đồng, phạt tiền, người giám sát | Hợp đồng có người làm chứng: tác dụng gần bằng không, 0,11 (Epton). Đặt cọc tiền giúp người chịu tham gia, nhưng chỉ 13,7% chịu ([Halpern 2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4471993)) | **Bỏ:** trái luật "không phạt" |

### "Trở thành người như thế nào"

Đây là ý nổi tiếng nhất của sách: mỗi lần làm là một phiếu bầu cho con người bạn muốn trở thành. Thói quen và cảm giác "đây là mình" đúng là đi cùng nhau ([Verplanken & Sui 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6635880)), nhưng chưa rõ cái nào kéo cái nào. Thí nghiệm nổi tiếng về cách gọi tên ("người đi bầu" thay vì "đi bầu") không lặp lại được với 4.468 người ([Gerber 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC4932923)).

**Suy luận:** ý này hợp với Profile, miễn là đi sau bằng chứng. Ví dụ dưới con số "đọc sách 142 lần" có một dòng do chính bạn viết: "Mình là người đọc sách". App không tự khen, và không đụng tới dòng đó khi bạn lỡ.

### Bỏ thói quen xấu

Bong bóng to lên theo mỗi lần nhấn, nên nếu dùng nó cho thói quen xấu thì app sẽ thưởng cho việc hút thuốc. Kế hoạch kiểu "không làm X" còn dễ phản tác dụng so với kế hoạch "làm Y thay cho X" ([Adriaanse 2011](https://dare.uva.nl/id/d9aa7eef-508b-49a5-bfb9-630a4e8e8cb8)). Vì vậy nên có loại Habit **thay thế**: "Khi thèm thuốc thì uống nước", và bong bóng đếm số lần uống nước.

### Mấy thói quen một lúc

Các nghiên cứu mâu thuẫn nhau. Nên gợi ý bắt đầu với một tới ba, không khóa. App Atoms (app chính thức của sách) chỉ cho sáu thói quen dù đã trả tiền, và đó là điều người dùng phàn nàn ([đánh giá trên App Store](https://itunes.apple.com/us/rss/customerreviews/page=1/id=6474421906/sortby=mosthelpful/json)).

## 4. Chức năng đề nghị

Chi phí làm: **nhỏ**, **vừa**, **lớn** là ước lượng của người viết.

### Task

| | Tên tạm | Cách chạy | Độ chắc | Công của bạn | Chi phí |
|---|---|---|---|---|---|
| **T1** | **Chọn việc hôm nay** | Lần đầu mở app trong ngày, đánh dấu tối đa ba việc trọng tâm; chúng đứng đầu Today. App cộng Effort và nói nhẹ khi đã đầy ngày. Không chọn cũng không sao | Vừa tới yếu | 1 phút, bỏ qua được | Vừa |
| **T2** | **Định làm và hạn chót** | Ngày bình thường nghĩa là "định làm", dời thoải mái, không bao giờ bị gọi là trễ. Hạn chót là ô riêng, tùy chọn, chỉ cho việc có hậu quả thật | Vừa cho vấn đề, cách chữa là suy luận | Chỉ khi có hạn thật | Vừa |
| **T3** | **Việc đã nguội** | Dời ba lần, hoặc hai tuần không đụng tới, thì hỏi một lần: làm thử 15 phút, cắt nhỏ, để sau, hay thôi. Gộp luôn B6 | Yếu; mốc ba lần và hai tuần là suy luận | Một chạm | Vừa |
| **T4** | **Để sau và Thôi không làm** | Hai chỗ riêng. "Để sau" không hiện trong Today hay All. "Thôi" được lưu lại, lấy lại được, không có XP | Yếu | Một chạm | Nhỏ |
| **T5** | **Zét gợi ý bước đầu** | Với việc từ 1 tiếng trở lên hoặc đã nguội, Zét soạn sẵn một Sub-task nhỏ, bạn sửa rồi bấm "Làm đi". Không có AI thì ẩn đi | Vừa khi người viết; chưa rõ khi AI viết | Một chạm | Vừa |
| **T6** | **Lần sau bắt đầu từ...** | Dừng Pomodoro mà chưa xong thì có một ô để ghi một dòng. Mở lại Task thì thấy ngay | Vừa tới yếu | 10 giây | Nhỏ |
| **T7** | **Pomodoro mềm** | Đổi được độ dài, làm tiếp khi chuông reo, hoặc đếm xuôi. Dừng giữa chừng không mất gì | Vừa | Không | Nhỏ |

**Đầy ngày là bao nhiêu?** Hai nghiên cứu nhật ký thấy 27 tới 34% việc đã định trong ngày không làm xong ([Ahmetoglu](https://discovery.ucl.ac.uk/10217723/9/Ahmetoglu_10217723_Thesis_sig_removed.pdf)), nên chỉ nên xếp khoảng hai phần ba ngày. Với ngày 8 tiếng là 5 tới 6 tiếng, trùng với lời khuyên của app Sunsama ([hướng dẫn](https://www.sunsama.com/blog/the-official-daily-planning-guide)). Ví dụ: một việc cả ngày, một việc nửa ngày và ba việc 15 phút là gần 13 tiếng. App chỉ cần nói: "Khoảng 13 tiếng, việc nào chờ được?"

### Habit

| | Tên tạm | Cách chạy | Độ chắc | Công của bạn | Chi phí |
|---|---|---|---|---|---|
| **H1** | **Câu thói quen** | Tạo Habit bằng một câu: "Sau khi ___, mình sẽ ___". Chỉ bắt buộc tên việc. Mốc là một giờ, một nơi, hoặc một Habit khác. Thay cho B7 | Vừa, còn mâu thuẫn | Một lần | Nhỏ |
| **H2** | **Tối thiểu và đầy đủ** | Ví dụ "đọc 1 trang" và "đọc 20 phút". Mức nào cũng làm bong bóng to lên | Yếu tới vừa | Một lần, tùy chọn | Nhỏ |
| **H3** | **Không bao giờ trễ** | Habit chưa làm hôm nay thì sang ngày kế tiếp của nó, không chồng lên, không báo trễ | Yếu; app Marvin đang làm vậy ([Marvin](https://help.amazingmarvin.com/amazing-marvin/adding-habits-and-showing-them-as-tasks)) | Không | Nhỏ |
| **H4** | **Nhịp tuần** | Mục tiêu như "4 lần mỗi tuần", và nút "Hôm nay nghỉ". Chính là B2 và B5 | Vừa | Một lần | Nhỏ |
| **H5** | **Habit thay thế** | "Khi ___ thì mình sẽ ___ thay cho ___". Chỉ đếm lần làm việc thay thế | Vừa, mẫu nhỏ | Một lần | Nhỏ |
| **H6** | **Đã thành nếp** | Sau khoảng 60 ngày có làm, hỏi: "Bạn có làm việc này mà không cần nghĩ không?" Nếu có, Habit vào mục Đã thành nếp trong Profile, giữ nguyên bong bóng, thôi nhắc | Vừa cho câu hỏi; cách làm là suy luận | Một chạm | Vừa |
| **H7** | **Việc chuẩn bị** | Habit "uống nước" sinh ra một Task làm một lần: "mua bình nước để trên bàn" | Vừa | Một lần | Nhỏ |

H6 là chỗ app có thể khác biệt. Trong các app đã xem, chưa thấy app nào nói với người dùng rằng một thói quen đã vững và có thể cất đi. Mốc 60 ngày lấy từ mức giữa của các nghiên cứu (59 tới 66 ngày), nhưng từng người lệch từ 4 tới 335 ngày ([Singh 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11641623/)), nên app chỉ hỏi, không tự kết luận và không hứa con số.

### Chỗ Task và Habit gặp nhau

**K1. Nhìn lại tuần, dưới 10 phút.** Một Repeating task tự có, bỏ qua được. Năm bước:

1. App bày sẵn việc đã xong trong tuần. Bạn viết thêm một câu nếu muốn. (Gộp A5.)
2. Dọn việc đã nguội, từng việc một.
3. Chọn tối đa ba điều muốn xong tuần tới.
4. Với điều quan trọng nhất: "Cái gì có thể cản bạn, và khi đó bạn làm gì?" Đây là phần có tác dụng rõ nhất trong nghiên cứu của Uhlig.
5. Mỗi tháng một lần, nhìn qua Habit: giữ, làm nhỏ lại, đổi mốc, hay kết thúc.

**K2. Habit hay Repeating task?** Khi bạn tạo một việc lặp lại, app gợi ý chỗ hợp. **Suy luận**, dựa trên một nghiên cứu nhỏ về phòng tập ([Kaushal & Rhodes 2015](https://pubmed.ncbi.nlm.nih.gov/25851609/)):

- **Habit:** khoảng bốn lần mỗi tuần trở lên, cùng một hoàn cảnh, một động tác đơn giản, lỡ cũng không sao.
- **Repeating task:** hiếm hơn, mỗi lần mỗi khác, hoặc lỡ thì có hậu quả, như đóng tiền nhà.

**K3. Ngân sách câu hỏi.** T3, T5, H6 và câu hỏi Result đều là câu hỏi. Cộng lại thì app thành phiền. **Suy luận:** ngoài lúc tạo và ngoài buổi nhìn lại tuần, app chỉ được tự hỏi tối đa một câu mỗi ngày, ưu tiên Result.

### Một ngày sẽ trông thế nào

- **Sáng:** mở app, chọn ba việc trọng tâm. App báo "khoảng 5 tiếng, vừa đẹp".
- **Trong ngày:** ghi việc mới bằng một dòng, nó vào Inbox. Bật Pomodoro cho việc lớn. Bị gọi đi, ghi: "Lần sau bắt đầu từ phần kết luận".
- **Sau cà phê:** nhấn giữ bong bóng "đọc sách". Hôm nay mệt, chỉ đọc một trang, vẫn tính.
- **Xong việc lớn:** app hỏi một câu Result.
- **Hôm sau:** việc chưa làm không bôi đỏ, chỉ nằm sau dòng "2 việc từ hôm trước".
- **Tuần tệ:** không chọn, không nhìn lại. App vẫn chạy như Inbox cộng Today.

## 5. Năm chỗ app đang chốt mà nên xem lại

| Đang chốt | Vấn đề | Đề nghị |
|---|---|---|
| Việc trễ nằm **đầu** Today | Dồn vài ngày là mở app thấy ngay một đống việc cũ. Việc bị dời cũng thường xong chậm gấp đôi, 25,5 ngày so với 12,2 ([Wilcox](https://business.columbia.edu/sites/default/files-efs/pubfiles/5892/Procrastination%20and%20Being%20Busy%20-%20Final.pdf)). Chưa có nghiên cứu nào so các cách hiện việc trễ, nên đây là suy luận | Gộp thành một dòng "4 việc từ hôm trước", bấm vào thì xử lý từng việc. Chỉ hạn chót thật mới lên đầu |
| Task chỉ có **một loại ngày** | "Định làm" và "phải xong" lẫn vào nhau, nên dời kế hoạch cũng thành trễ | T2 |
| Không chọn gì thì Effort là **15 phút** | App không phân biệt được "15 phút thật" với "chưa ước lượng". Tổng trong ngày sẽ thấp giả, và việc lớn không được hỏi Result | Vẫn mặc định 15 phút, nhưng nhớ là bạn chưa chọn; tổng hiện "khoảng 5 tiếng +" |
| Một Task chỉ có thể **xong hoặc bị xóa** | Việc không còn cần thì hoặc treo mãi, hoặc phải xóa như rác | T4 |
| Nhấn giữ thêm thì bong bóng **to thêm** | Làm 10 lần trong một ngày trông giống 10 ngày. Lặp nhiều lần một lúc chắc không giúp thành nếp bằng lặp qua nhiều ngày | Giữ cách hiện, nhưng lưu giờ của từng lần. H6 và nhịp tuần chỉ tính số **ngày** |

Hai điểm nhỏ hơn:

- **Đầu tuần bong bóng có bị xẹp không?** Nếu tuần tính từ thứ Hai thì sáng thứ Hai mọi bong bóng đều nhỏ. Tính "7 ngày qua" thì không có cảm giác mất hết.
- **Effort đang ghi hai kiểu:** GLOSSARY có 4 mức, còn bảng XP tạm trong `docs/context.md` có 5 (thêm 30 phút). Khi bàn XP thì sửa bảng theo 4 mức.

## 6. Làm gì trước

**Đợt 1, cùng với màn Tasks:** T1, T2, T4. Đây là phần khó thêm về sau, vì nó đổi nghĩa của "ngày" và của "xong".

**Đợt 2, cùng với màn Habit:** H1, H2, H3, H4. Gần như chỉ là vài ô chữ và luật đếm.

**Đợt 3, khi đã dùng thật vài tuần:** T3, K1, H6. Ba món này cần dữ liệu thật mới có gì để hỏi.

**Để sau hoặc làm khi rảnh:** T5, T6, T7, H5, H7, K2.

### Cần chuyển cho thread Khung và backend

Lưu những thứ này ngay từ đầu thì rẻ, thêm sau thì không dựng lại được:

- **Task:** hạn chót tách khỏi ngày định làm; Effort do người chọn hay do mặc định; số lần đã dời; lần cuối đụng tới; trạng thái "để sau" và "thôi"; dòng "lần sau bắt đầu từ".
- **Completion:** giờ của từng lần nhấn; làm mức tối thiểu hay đầy đủ; Task folder và Project lúc đó.
- **Habit:** mốc; mức tối thiểu và đầy đủ; mục tiêu mỗi tuần; ngày nghỉ có chủ ý; ngày thành nếp.

## 7. Điều chưa ai biết, và những con số đừng tin

**Chưa ai biết.** Không tìm thấy thử nghiệm nào về: độ dài tốt nhất của danh sách hôm nay, chọn việc buổi sáng hay buổi tối, nhãn đỏ báo trễ có hại không, luật 2 phút, hay một app Habit cho người dùng một mình trong thời gian dài. Cách kiểm tra tốt nhất là chính bạn dùng khoảng 10 tuần rồi nhìn lại: món nào bị bỏ qua mãi thì gỡ đi.

**Những câu hay được nhắc nhưng đừng đưa vào app:**

| Câu | Sự thật |
|---|---|
| "41% việc trong danh sách không bao giờ xong" | Số của công ty iDoneThis năm 2014, không thấy công bố cách tính |
| "Mất 23 phút để tập trung lại" | Đó là thời gian trung bình trước khi người ta *quay lại* việc cũ, sau khi làm khoảng hai việc khác ([Gallup](https://news.gallup.com/businessjournal/23146/too-many-interruptions-work.aspx)) |
| "Tốt hơn 1% mỗi ngày, một năm tốt gấp 37 lần" | Chỉ là phép nhân, không có dữ liệu về con người |
| "Thói quen cần 21 ngày" hay "66 ngày" | 21 là sai. 66 là trung bình của một nghiên cứu nhỏ, từng người lệch rất xa |
| "43% việc mỗi ngày là thói quen" | Nhật ký của sinh viên, đếm việc lặp lại gần như mỗi ngày ở cùng một nơi ([Wood 2002](https://dornsife.usc.edu/wendy-wood/wp-content/uploads/sites/183/2023/10/Wood.Quinn_.Kashy_.2002_Habits_in_everyday_life.pdf)) |

**Giới hạn của báo cáo này.** Phần lớn nghiên cứu làm với nhân viên văn phòng, sinh viên hoặc người tập thể dục. Ý kiến người dùng app lấy từ App Store Mỹ và Hacker News; chưa đọc được Reddit và Google Play.

## 8. Câu hỏi để cùng trả lời

1. Việc trễ: gộp thành một dòng gọn, hay vẫn nằm đầu Today như đã chốt?
2. Có tách "định làm" và "hạn chót" không? Đổi lại là thêm một ô tùy chọn.
3. Bạn muốn chọn việc hôm nay vào buổi sáng, buổi tối hôm trước, hay lúc nào cũng được?
4. Có thói quen xấu nào bạn muốn bỏ không? Nếu không thì H5 để sau.
5. Buổi nhìn lại tuần nên vào ngày nào, và bạn có thật sự muốn nó không?

## 9. Độ tin của nguồn

**Đã tự kiểm tra lại số liệu khi viết:** việc rút bài năm 2002, Uhlig 2023, Beshears 2021, Adams 2017, Halder 2026, Kokkalis 2013, Bray 2016, mục tiêu khó của Epton 2017, và luật Habit không bao giờ trễ của Marvin.

**Mới đọc tóm tắt, thông cáo hoặc bài thuật lại:** Coviello 2015, Leroy & Glomb 2018, Zhu 2019, Riddell 2025, Biwer 2023, Keller 2021, Verhoeven, Woolley & Fishbach 2017, Adriaanse 2011, Halpern 2015, Kaushal & Rhodes 2015.

**Phần còn lại** do các lượt nghiên cứu mở và ghi chép. Chi tiết, cỡ mẫu và nguồn đầy đủ nằm trong [research_notes/Task cá nhân và Atomic Habits](../research_notes/Task%20cá%20nhân%20và%20Atomic%20Habits/), gồm bốn file: phương pháp Task, thực tế dùng danh sách, Atomic Habits, và cách các app đã làm.
