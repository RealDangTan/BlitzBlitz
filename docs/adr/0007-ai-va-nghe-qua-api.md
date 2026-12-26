# AI và nghe giọng nói qua API, khi người dùng tự chọn

Codex hay Claude Code có lúc không dùng được: chưa cài, hết lượt, bị đăng xuất. Người dùng muốn có đường thứ hai là gọi thẳng API của OpenRouter hoặc nơi khác. Họ cũng muốn nghe giọng nói bằng model trên mạng, vì gói nghe trên máy sai nhiều, với điều kiện thật rẻ vì dùng rất nhiều.

Luật miễn phí của dự án vẫn còn. Ngày 25/12/2026 người dùng chốt ngoại lệ: **API chỉ chạy khi họ tự chọn trong Cài đặt**. App không bao giờ tự chuyển sang API khi Codex hay Claude Code hỏng.

## Quyết định

- Một đường gọi chung cho mọi máy chủ có API kiểu OpenAI: OpenRouter, Groq, Ollama hay LM Studio trên máy. Đổi máy chủ là đổi địa chỉ, không thêm code.
- Trả lời: chọn sẵn `openrouter/free`, là model miễn phí. Model tính tiền hoặc không rõ giá thì hiện nhãn và giá ngay cạnh tên.
- Nghe: chọn sẵn `qwen/qwen3-asr-1.7b`, khoảng 0,027 đô la một giờ nói. Mặc định vẫn là nghe bằng gói trên máy.
- Không báo trước cho model là người dùng nói tiếng nào, cả qua API lẫn gói trên máy. Trước 26/12/2026 app lấy theo ngôn ngữ giao diện, nên để giao diện tiếng Anh mà nói tiếng Việt thì chữ ra tiếng Anh. Người dùng hay nói lẫn Việt và Anh trong một câu, nên cũng không có ô chọn tiếng.
- Cài đặt hiện số tiền đã trả trong tháng, theo số máy chủ báo lại sau mỗi lần gọi.
- Điện thoại và tablet Android cũng dùng được (người dùng yêu cầu 26/12/2026). Ở đó API là đường duy nhất: không có Codex, Claude Code hay gói nghe. Người dùng dán khóa vào máy đó thì Zét chạy; nghe thì vẫn phải tự bật, vì model nghe tính tiền, và giá hiện ngay dưới công tắc.

## Vì sao chọn model nghe đó

Tỉ lệ từ sai với tiếng Việt trên bộ FLEURS, theo [bảng đo của Handy](https://models.handy.computer/languages/vi), và giá trên OpenRouter, đọc ngày 25/12/2026:

| Model | Từ sai | Giá một giờ nói |
|---|---|---|
| Qwen3 ASR 1.7B, **đang chọn** | 6,15% | 0,027 đô la |
| Whisper large v3 | 8,74% | 0,027 đô la |
| Whisper large v3 turbo, rẻ nhất | 9,48% | 0,012 đô la |
| Whisper small, gói trên máy đang dùng | 22,47% | miễn phí |

`microsoft/mai-transcribe-2.5` (0,10 đô la) cũng có trong danh sách chọn. Số đo của nó là do Microsoft tự công bố và là trung bình của 64 thứ tiếng, không riêng tiếng Việt.

Chưa đo bằng giọng của chính người dùng. Nếu thấy sai nhiều thì đo lại trên giọng thật rồi mới đổi.

## Các lựa chọn đã xét

- **Tự chuyển sang API khi Codex hỏng**: tiện hơn, nhưng có thể mất tiền mà người dùng không biết.
- **Moonshine base bản tiếng Việt, chạy trên máy**: 9,96% từ sai, chỉ 0,07 GB, miễn phí và không cần mạng. Phải thay cả bộ máy nghe nên để lại. Đây là hướng nên thử trước nếu muốn bỏ hẳn tiền nghe.
- **Groq**: Whisper turbo có 100 lượt miễn phí một ngày. Không chọn sẵn vì kém Qwen3 với tiếng Việt, nhưng dán địa chỉ của Groq vào là dùng được.

## Hệ quả

- Khóa nằm trong kho mật khẩu của Windows (Credential Manager), cất theo máy chủ. Trên Android, khóa được mã hóa bằng một chìa nằm trong Android Keystore (`Vault.kt`), và bản mã nằm trong vùng riêng của app. Mỗi máy phải dán khóa một lần. Nó không nằm trong dữ liệu của app, nên không vào bản sao lưu, không đồng bộ. Đổi sang máy chủ khác thì khóa cũ không đi theo.
- Chỉ gửi khóa tới địa chỉ `https://`. `http://` chỉ được dùng cho máy chủ ngay trên máy này. Không đi theo chuyển hướng.
- Giọng nói rời khỏi máy khi nghe qua API, và Cài đặt nói rõ điều đó. Đoạn ghi âm im lặng thì không gửi, nên không mất tiền.
- Mất mạng thì app dùng gói nghe trên máy, nếu đã tải. Android không có gói này, nên mất mạng là không nói được.
- MCP vẫn chỉ có trên PC.
- Trên Android, phần AI gọi mạng bằng `rustls` như phần đồng bộ, vì TLS của máy không gọi được từ Rust.
- Các luật của [ADR 0006](0006-ai-chay-bang-goi-co-san-tren-may.md) về Codex và Claude Code giữ nguyên, kể cả việc bỏ biến môi trường chứa khóa trước khi chạy hai công cụ đó.
