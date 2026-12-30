# AI và nghe giọng nói qua API, khi người dùng tự chọn

Codex hay Claude Code có lúc không dùng được: chưa cài, hết lượt, bị đăng xuất. Người dùng muốn có đường thứ hai là gọi thẳng API của OpenRouter hoặc nơi khác. Họ cũng muốn nghe giọng nói bằng model trên mạng, vì gói nghe trên máy sai nhiều, với điều kiện thật rẻ vì dùng rất nhiều.

Luật miễn phí của dự án vẫn còn. Ngày 25/12/2026 người dùng chốt ngoại lệ: **API chỉ chạy khi họ tự chọn trong Cài đặt**. App không bao giờ tự chuyển sang API khi Codex hay Claude Code hỏng.

## Quyết định

- Một đường gọi chung cho mọi máy chủ có API kiểu OpenAI: OpenRouter, Groq, Ollama hay LM Studio trên máy. Đổi máy chủ là đổi địa chỉ, không thêm code.
- Trả lời: chọn sẵn `openrouter/free`, là model miễn phí. Model tính tiền hoặc không rõ giá thì hiện nhãn và giá ngay cạnh tên.
- Nghe: chọn sẵn `microsoft/mai-transcribe-2.5`, 0,10 đô la một giờ nói. Trước tối 26/12/2026 là `qwen/qwen3-asr-1.7b`; đổi vì người dùng cần nói lẫn Việt và Anh. Mặc định vẫn là nghe bằng gói trên máy. Máy đã chọn model khác thì giữ nguyên, vì đổi hộ là tiêu thêm tiền của người dùng.
- Không báo trước cho model trên mạng là người dùng nói tiếng nào, dù giao diện đang để tiếng gì. Người dùng nói tiếng Việt, tiếng Anh, và hay chen hai thứ trong một câu, nên model trên mạng không có ô chọn tiếng. Đừng thêm lại việc báo ngôn ngữ để chữa lỗi lẫn tiếng: lỗi đó nằm ở model, và báo ngôn ngữ thì câu tiếng kia bị viết sai. Cách chữa là chọn model nghe được câu lẫn hai tiếng. Gói trên máy thì khác: mỗi model chỉ hiểu một tiếng nên người dùng chọn tiếng cần tải, xem mục Gói nghe trên máy ở dưới.
- Nghe qua API thì chữ hiện dần trong lúc nói (người dùng yêu cầu 26/12/2026). OpenRouter chỉ nhận từng file, không nhận luồng tiếng, nên app gửi lại đoạn đang nói dở: ở mỗi chỗ nghỉ hơi, hoặc sau mỗi 2 giây nói liền. Đoạn dài quá 12 giây thì chốt chữ ở chỗ nghỉ hơi rồi sang đoạn mới. Các mốc nằm ở `ui/tasks/src/views/ear.rs`. Khung chat và gói trên máy vẫn chỉ nghe một lần, lúc nói xong.
- Ngày giờ, mức quan trọng, thư mục và tag được đọc ngay trên máy bằng luật (`ai/src/spoken.rs`), nên có liền trong lúc còn đang nói. Nói xong thì AI đọc lại ở phía sau, tách câu thành nhiều task nếu cần. AI trả lời được thì bản của nó thay hẳn bản đọc trên máy, không trộn hai bản: luật trên máy không hiểu câu tự sửa hay câu gài. Ô nào người dùng đã sửa thì giữ của họ. Lần đọc này không bao giờ bị hủy vì người dùng bấm chỗ khác; task đã được thêm trước khi AI đọc xong thì được điền tiếp, và hoàn tác được. Việc này dùng model nhẹ: `haiku` với Claude Code, mức nghĩ thấp với Codex.
- Chữ dán vào cuối ô tên của thanh Add task cũng đi qua các luật đó, nên phần nghe của app khác dùng được mà không cần nối. Không nhờ AI đọc lại, vì thứ được dán có thể riêng tư.
- Cài đặt hiện số tiền đã trả trong tháng, theo số máy chủ báo lại sau mỗi lần gọi.
- Điện thoại và tablet Android cũng dùng được (người dùng yêu cầu 26/12/2026). Ở đó Zét chỉ chạy qua API, vì không có Codex hay Claude Code: người dùng dán khóa vào máy đó là được. Nghe thì từ 30/12/2026 dùng được gói trên máy như ở PC, không cần khóa; nghe qua API vẫn là lựa chọn phải tự bật.

## Gói nghe trên máy: TinyASR (30/12/2026)

Người dùng yêu cầu bỏ Whisper, thay bằng [TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) của Telegram, và cho điện thoại nghe ngay trên máy.

| | Whisper small (cũ) | TinyASR |
|---|---|---|
| Tải về | 466 MB | 39 MB cho tiếng Anh, thêm 30 tới 40 MB cho mỗi tiếng nữa |
| Từ sai, tiếng Việt đọc sẵn | 22,47% (bảng đo của Handy) | 6,8% (FLEURS) và 6,2% (Common Voice), do Telegram tự đo |
| Cách chạy | Chương trình riêng, chỉ trên Windows | Thư viện Rust nằm trong app, cả Windows và Android |

Hai cột đo trên hai bộ câu khác nhau, nên chỉ cho biết khoảng cách lớn hay nhỏ. Câu pha hai tiếng mới chỉ thử vài câu bằng giọng máy đọc, xem mục dưới.

- **Người dùng chọn tiếng.** Mỗi lượt nghe, một model chỉ hiểu một tiếng, nên Cài đặt có dòng "Tiếng bạn nói" với 73 tiếng, và app chỉ tải model của những tiếng đã chọn. Chọn sẵn tiếng Anh, tiếng Việt thì tự thêm, vì app hướng tới cả người ngoài Việt Nam (chủ dự án chốt 30/12/2026). Danh sách tiếng, cỡ và băm của từng file nằm ở `core/src/tongue.rs`. Bỏ chọn một tiếng thì model của nó bị xóa ở lần mở app sau. Gói nào cũng kèm bộ đoán tiếng (`tinylid`) và bộ tách tiếng người (Silero VAD).
- **Câu pha hai tiếng** (chủ dự án yêu cầu 30/12/2026). Từ hai tiếng trở lên, app đoán tiếng chính của câu và nghe bằng model đó. Rồi model của tiếng thứ hai nghe lại cả câu, và những từ nó nghe rõ được đặt vào chỗ model đầu không chắc hoặc bỏ trống, theo mốc giờ. Model đầu không ra chữ nào thì lấy cả câu của model thứ hai. Hàm `blend` trong `ai/src/voice.rs` làm việc này. Mức chắc của từng từ là thứ duy nhất app sửa thêm vào `vendor/tinyasr`.
  - Bản 1.5.1 chỉ chạy model thứ hai khi có từ không chắc, và chỉ thay từ chứ không điền chỗ trống. Thử bằng giọng máy đọc thì hỏng: gặp từ lạ, model hay bỏ luôn chứ không viết sai, nên "landing page" mất khỏi câu và có câu ra rỗng. Từ 1.5.2 model thứ hai luôn chạy.
  - Mất: chọn từ hai tiếng trở lên thì câu nào cũng nghe hai lần. Telegram đo một lần nghe nhanh gấp 39 lần thời gian nói trên Galaxy Z Fold7. Từ mượn mà model tiếng chính tự tin viết sai thì vẫn sai, như "meeting" thành "mỹ trình".
  - Hai mức `UNSURE` 50% và `SURE` 75% là đoán, **chưa đo với giọng thật**. Bài thử `voice_pack_hears_real_speech` in ra mức chắc của từng từ để chỉnh.
  - Đã xét: gợi ý trước danh sách từ tiếng Anh hay dùng (thư viện nhận tối đa 32 cụm, quá ít), và đoán tiếng cho từng khúc ngắn (từ mượn chỉ dài nửa giây, quá ngắn để đoán).
- Thư viện chạy trong tiến trình của app, khác với Whisper trước đây. Android không cho chạy chương trình tải về, và chính app Telegram cũng chạy nó như vậy. Model chỉ được nạp lúc nghe, xong thì bỏ khỏi bộ nhớ. Giọng nói không được ghi ra file.
- Code nằm ở `vendor/tinyasr`, lấy từ GitHub, vì bản trên crates.io còn mang giấy phép GPL. Xem `vendor/README.md`.
- Gói Whisper cũ tự bị xóa khỏi máy khi mở bản app mới. Người dùng phải bấm tải gói mới, app không tự tải.

## Vì sao chọn model nghe đó

Hai cột đầu là phép đo riêng trên 397 câu tiếng Việt có chen từ tiếng Anh, lấy từ bộ [vi-asr-tech-test](https://huggingface.co/datasets/g-group-ai-lab/vi-asr-tech-test) và bản chép của từng model trong [vi-asr-bench](https://github.com/nhathoang0110/vi-asr-bench). Đã bỏ các câu có chữ số, vì mỗi model viết số một kiểu. Cột thứ ba là số của vi-asr-bench trên câu lệnh ngắn (Speech-MASSIVE). Giá và số đo đọc ngày 26/12/2026.

| Model | Đúng từ tiếng Anh | Từ sai cả câu | Từ sai ở câu lệnh | Giá một giờ nói |
|---|---|---|---|---|
| MAI-Transcribe 2 (**đang chọn** bản 2.5) | 73,6% | 22,1% | 6,41% | 0,10 đô la |
| Cohere Transcribe 2 | 70,5% | 21,1% | 6,42% | 0,09 đô la |
| Qwen3 ASR 1.7B | 67,5% | 26,9% | 8,21% | 0,027 đô la |
| Cohere Transcribe 2 Nano | 62,3% | 26,5% | 10,79% | 0,03 đô la |
| Whisper large v3 turbo | 53,9% | 118,2% | 41,85% | 0,012 đô la |

- MAI đứng trước Cohere dù gần ngang nhau: trong phép đo, chỉ MAI không được báo trước là tiếng Việt, đúng cách app gọi. Bốn model kia đều được báo. MAI cũng trả lời nhanh hơn (0,43 so với 0,69 giây trên OpenRouter).
- Whisper turbo bị bỏ khỏi danh sách gợi ý: gặp đoạn ngắn nó hay bịa ra câu như "hãy subscribe cho kênh". Ai muốn vẫn dán tên vào được.
- Số đo là của bản 2. Bản 2.5 cùng giá và mới hơn, nhưng chưa thấy ai đo riêng tiếng Việt.
- Whisper small, gói trên máy tới bản 1.5.0, sai 22,47% trên câu đọc sẵn theo [bảng đo của Handy](https://models.handy.computer/languages/vi).
- Canto-2 của Wispr Flow chỉ chạy trong app của họ, không gọi từ ngoài được.

Chưa đo bằng giọng của chính người dùng. Nếu thấy sai nhiều thì đo lại trên giọng thật rồi mới đổi.

Giá trong bảng tính theo số giây gửi đi. Chép dần gửi lại phần đang nói dở, nên một câu tốn khoảng 2 tới 5 lần độ dài của nó, câu càng dài càng nhiều lần. Con số này tính từ các mốc ở trên, chưa đo trên máy chủ.

## Các lựa chọn đã xét

- **Phần nghe có sẵn của Claude Code và Codex trên PC** (người dùng hỏi 26/12/2026, đọc tài liệu và mã nguồn cùng ngày, chưa chạy thử): chưa nối được.
  - Claude Code 2.1.347: `/voice` chỉ chạy trong cửa sổ của nó, không có lệnh hay cửa nào nhận tiếng từ app khác. [Danh sách tiếng nghe được](https://code.claude.com/docs/en/voice-dictation) không có tiếng Việt; chọn tiếng Việt thì nó nghe theo tiếng Anh. Gọi thẳng máy chủ nghe bằng đăng nhập của gói thì [điều khoản](https://code.claude.com/docs/en/legal-and-compliance) không cho.
  - Codex 0.177.4: `codex app-server` có `thread/realtime/*`, ghi là thử nghiệm. Chế độ chỉ chép chữ đòi API key. Đăng nhập bằng gói ChatGPT thì chỉ mở được cuộc nói chuyện hai chiều, trừ vào hạn mức 0,05 đô la một phút, tức 3 đô la một giờ.
  - Có công cụ không chính thức lấy đăng nhập của Codex để gọi máy chủ nghe của app ChatGPT. Không dùng, vì [ADR 0006](0006-ai-chay-bang-goi-co-san-tren-may.md) không cho app đọc file đăng nhập.
  - Thay vào đó, người dùng nói qua chế độ chép giọng nói vào mọi ứng dụng của app ChatGPT rồi app đọc chữ được dán vào. Chưa thử; nếu ChatGPT gõ từng chữ thay vì dán thì app chưa nhận ra.
  - Xem lại khi Claude Code nghe được tiếng Việt và có lệnh nhận file tiếng, hoặc khi Codex cho chép chữ bằng gói ChatGPT.
- **Tự chuyển sang API khi Codex hỏng**: tiện hơn, nhưng có thể mất tiền mà người dùng không biết.
- **Moonshine base bản tiếng Việt, chạy trên máy**: 9,96% từ sai, chỉ 0,07 GB, miễn phí và không cần mạng. Phải thay cả bộ máy nghe nên để lại. Đây là hướng nên thử trước nếu muốn bỏ hẳn tiền nghe.
- **Groq**: Whisper turbo có 100 lượt miễn phí một ngày. Không chọn sẵn vì Whisper turbo sai quá nhiều ở câu ngắn, nhưng dán địa chỉ của Groq vào là dùng được.

## Hệ quả

- Khóa nằm trong kho mật khẩu của Windows (Credential Manager), cất theo máy chủ. Trên Android, khóa được mã hóa bằng một chìa nằm trong Android Keystore (`Vault.kt`), và bản mã nằm trong vùng riêng của app. Mỗi máy phải dán khóa một lần. Nó không nằm trong dữ liệu của app, nên không vào bản sao lưu, không đồng bộ. Đổi sang máy chủ khác thì khóa cũ không đi theo.
- Chỉ gửi khóa tới địa chỉ `https://`. `http://` chỉ được dùng cho máy chủ ngay trên máy này. Không đi theo chuyển hướng.
- Giọng nói rời khỏi máy khi nghe qua API, và Cài đặt nói rõ điều đó. Đoạn ghi âm im lặng thì không gửi, nên không mất tiền.
- Mất mạng thì app dùng gói nghe trên máy, nếu đã tải. Từ 30/12/2026 Android cũng có gói này.
- MCP vẫn chỉ có trên PC.
- Trên Android, phần AI gọi mạng bằng `rustls` như phần đồng bộ, vì TLS của máy không gọi được từ Rust.
- Các luật của [ADR 0006](0006-ai-chay-bang-goi-co-san-tren-may.md) về Codex và Claude Code giữ nguyên, kể cả việc bỏ biến môi trường chứa khóa trước khi chạy hai công cụ đó.
