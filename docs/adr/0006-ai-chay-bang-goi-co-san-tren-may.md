# AI chạy bằng gói Claude và ChatGPT có sẵn trên máy

Người dùng muốn có AI trong app mà không tốn thêm tiền. Trên PC, app gọi chính `claude` và `codex` đã cài và đã đăng nhập bằng gói tháng của người dùng, thay vì gọi API bằng key. Điện thoại không có hai công cụ này, nên dùng OpenRouter bằng khóa của người dùng ([ADR 0007](0007-ai-va-nghe-qua-api.md)).

Từ 25/12/2026 có thêm đường gọi qua API, chỉ chạy khi người dùng tự chọn: [ADR 0007](0007-ai-va-nghe-qua-api.md). Gói có sẵn trên máy vẫn là mặc định.

## Các lựa chọn đã xét

- **API key của Anthropic hoặc OpenAI**: ổn định và được hỗ trợ rõ ràng hơn, nhưng tính tiền theo lượng dùng, trái luật miễn phí của dự án.
- **OpenRouter cho mọi máy**: có model miễn phí, nhưng chỉ 50 lượt mỗi ngày khi chưa nạp tiền (theo tài liệu đọc ngày 23/12/2026), trong khi gói có sẵn trên PC mạnh hơn.

## Hệ quả

- App chỉ khởi chạy công cụ gốc. Nó không đọc, chép hay gửi đi file đăng nhập của hai công cụ đó.
- **Chặn việc tính tiền nhầm.** Trước khi chạy, app bỏ các biến như `ANTHROPIC_API_KEY` và `OPENAI_API_KEY`, rồi kiểm tra kiểu đăng nhập: `claude auth status` phải trả về `claude.ai`, `codex login status` phải báo ChatGPT. Sai thì không chạy. Lưu ý: với `claude -p`, API key luôn được ưu tiên hơn gói tháng nếu nó tồn tại, còn cờ `--bare` thì bỏ qua gói tháng.
- Codex, Claude Code và API nằm sau cùng một giao diện chung trong backend (`Brain` ở `ai/src/tool.rs`), nên đổi bên này sang bên kia không phải sửa màn hình.
- AI chạy ở chế độ chỉ đọc và trả về dữ liệu theo mẫu; app mới là bên ghi vào SQLite, và là bên dùng công cụ của hệ thống ngoài ([ADR 0008](0008-mcp-hai-chieu.md)).
- Nội dung gửi cho AI sẽ tới Anthropic, OpenAI hoặc máy chủ API đang chọn, nên chỉ gửi phần người dùng đang hỏi.
- **Chỉ dùng cho cá nhân.** Anthropic không cho bên thứ ba dùng gói Claude thay cho người dùng của họ, và tài liệu không nói rõ về app tự làm tự dùng. Phải xem lại điều này trước khi đưa app cho người khác.

## Đã thử

Ngày 23/12/2026 trên máy của người dùng: `codex exec --json --ephemeral --ignore-user-config --sandbox read-only --output-schema <file>` trả về 3 task đúng mẫu sau 10 giây.

Ngày 24/12/2026, qua chính code của app (`ai/tests/real.rs`): Claude Code tách đúng một câu nói thành task nháp trong 8 giây, và đề nghị dời đúng task được nhắc tới trong 6 giây.
