# Flashcard lấy từ trên mạng lúc chạy, repo không chứa từ nào

Người dùng yêu cầu ngày 28/12/2026: widget Flashcard có hai hướng, thẻ người dùng tự viết và thẻ lấy từ một nguồn có sẵn trên mạng, "không để repo bị rác bởi từ vựng". Trước đó người dùng đã bỏ cách tải cả bộ từ điển về, vì nhiều từ trong đó nghe kỳ.

## Cách chạy

- App hỏi ba nguồn công khai, không cần khóa, không cần tài khoản, không thể phát sinh tiền:

| Nguồn | Dùng để | Giấy phép |
|---|---|---|
| [CEFR-J Wordlist 1.5](https://github.com/openlanguageprofiles/olp-en-cefrj) (Yukio Tono, Tokyo University of Foreign Studies) | Học từ nào, trình độ nào, từ A1 tới B2 | Dùng miễn phí kể cả thương mại, phải ghi nguồn |
| [Wiktionary](https://en.wiktionary.org) qua [kaikki.org](https://kaikki.org) (Wiktextract, Tatu Ylonen) | Nghĩa tiếng Việt, cách đọc, từ tương ứng ở ngôn ngữ khác | CC BY-SA và GFDL |
| [Danh sách HSK 3.0](https://github.com/elkmovie/hsk30) | Chỉ nhận từ tiếng Trung thông dụng | MIT |

- **Lưu vào máy trước.** App cất sẵn từ cho 10 ngày, còn dưới 4 ngày thì lấy thêm (`STOCK_FULL`, `STOCK_LOW` trong `core/src/rules.rs`). Từ đã cất là bản ghi `Flashcard`, đồng bộ như mọi bản ghi khác. Chỉ lần đầu của mỗi ngôn ngữ và trình độ mới cần có mạng.
- Mỗi câu hỏi chỉ mang đúng một từ và tên chung `flashcard-widget/1.0`. Không gửi gì về người dùng hay về app.
- Id của thẻ tính ra từ ngôn ngữ và từ. Hai máy cùng lấy một từ thì ra cùng một thẻ, và lần lấy sau không ghi đè chỗ đã học.
- Nguồn được ghi trong Cài đặt, mục Widget, phần tùy chỉnh Flashcard.

## Để từ không bị kỳ

- Từ phải nằm trong danh sách theo trình độ, đúng loại từ của danh sách.
- Lấy nghĩa được dịch ra nhiều thứ tiếng nhất. Nghĩa đó không có tiếng Việt thì bỏ cả từ, không lấy nghĩa phụ.
- Bỏ các cách nói mang nhãn cổ, hiếm, văn chương, tiếng lóng. Nhiều nhất hai cách nói cho một nghĩa.

## Cái giá phải trả

- Từ càng khó càng hay thiếu nghĩa tiếng Việt nên bị bỏ qua. Thử khoảng 80 từ ngày 28/12/2026: A1 dùng được 29/30, A2 17/26, B1 10/26.
- Mọi ngôn ngữ đi chung một danh sách gốc tiếng Anh, nên trình độ của tiếng Nhật hay tiếng Hàn chỉ là gần đúng.
- Nghĩa theo ngôn ngữ của app lúc lấy. Đổi app sang tiếng Anh thì thẻ đã cất vẫn giữ nghĩa tiếng Việt.
- kaikki.org ngừng chạy hay đổi định dạng thì app hết từ mới. Thẻ đã cất và thẻ tự viết vẫn dùng được. Cả phần đọc nguồn nằm gọn trong `ai/src/deck.rs`.
- Trên điện thoại, app chỉ lấy thêm lúc đang mở. Đã ghép với PC thì từ PC lấy cũng sang điện thoại.

## Các lựa chọn đã xét

- **Kèm bộ từ điển trong app** (krdict, CVDICT): người dùng bỏ.
- **Bộ từ riêng đặt trên GitHub của dự án**: người dùng bỏ, vì vẫn là từ vựng nằm trong repo.
- **API của Wiktionary**: từ chối (403) app không khai địa chỉ liên hệ.
- **MyMemory**: dịch từ đơn sai nhiều, như "schedule" ra "schedule".
- **dictionaryapi.dev, Datamuse**: chỉ có nghĩa tiếng Anh.
