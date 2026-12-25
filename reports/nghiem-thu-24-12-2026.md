# Nghiệm thu BlitzBlitz, 24/12/2026

Cả bốn màn Tasks, Board, Habit, Profile, phần Cài đặt, màn chào, widget trên desktop, đồng bộ và AI đều đã có code. Bản Windows đã chạy thử trên app thật. Bản Android đã tạo được file cài, nhưng **chưa thử trên điện thoại thật**.

## Mở app

| File | Dùng để |
|---|---|
| [dist/BlitzBlitz.exe](../dist/BlitzBlitz.exe) | Chạy thẳng, 23,5 MB |
| [dist/BlitzBlitz-cai-dat.exe](../dist/BlitzBlitz-cai-dat.exe) | Bộ cài cho Windows, 8,1 MB |
| [dist/BlitzBlitz.apk](../dist/BlitzBlitz.apk) | Cài trên Android 64-bit, 17,7 MB |

App chưa ký bằng chứng chỉ trả tiền, nên Windows có thể hiện "Windows protected your PC". Bấm **More info** rồi **Run anyway**.

## Đã thử

| Bài thử | Chạy trên | Kết quả |
|---|---|---|
| Ngày đầu dùng app: chào, thêm, tick, hoàn tác, đổi kiểu xem, đóng rồi mở lại | Exe cuối | 21/21 |
| Ghép hai máy, việc chạy qua lại, mất mạng vẫn thêm được | Exe cuối, hai app thật, server chạy trên PC này | 8/8 |
| Zét và widget trên desktop, góc màn hình, khay, thẻ nhắc giờ, phím tắt | Exe cuối | 14/14 |
| `Ctrl Alt N` từ cả năm màn | Trình duyệt ẩn | 8/8 |
| Bấm, kéo, gõ ngẫu nhiên, cả bản máy tính và điện thoại | Trình duyệt ẩn | 2.488 thao tác, 0 lỗi |
| Test tự động | Code | Phần nền 233, giao diện 172, server 11: đều đạt |

## So với bản vẽ

So từng thẻ và từng điểm ảnh của 108 màn (máy tính và điện thoại):

- **82 màn** nhìn giống hệt.
- **26 màn** có chỗ khác nhìn thấy được:

| Màn | Khác gì | Vì sao |
|---|---|---|
| Trang Project trong Profile (2) | Lệch 30–32%, vì cả lưới file bị đẩy xuống một dòng | Tài liệu đòi thêm dòng "N việc đã xong, N kết quả" và nút "Xong project" |
| Main của Profile (2) | Lệch 15–18%, vì phần dưới bị đẩy xuống | Tài liệu đòi thêm ô Level và dòng nhắc lại việc cũ |
| Skill (2) | Lệch 3–16% | Tài liệu đòi thêm "N việc đã xong, gần nhất..." và "Việc lớn nhất" ở đầu mỗi cột |
| Habit (8) | Tạo và chi tiết Habit lệch 4–12%, các màn khác dưới 1% | Tài liệu đòi thêm Cue, hai mức, Weekly goal; "Tháng 12" thành "30 ngày qua" |
| Hôm nay (2), Kết quả (2) | Lệch 1–5% | Tài liệu đòi thêm "Chọn trọng tâm", tổng thời gian, câu hỏi gợi ý |
| Lịch năm (2), lịch ngày (2) | Màu ô, vạch giờ hiện tại | Dữ liệu mẫu khác nhau, không phải bố cục |
| Màn chào và trang Máy trên điện thoại (2) | Lệch 2–4% | Thêm nút "Nối với PC" và nút ⋯ để gỡ hay đổi tên máy |
| Tasks lúc trống và thêm việc trên điện thoại (2) | Dưới 0,4% | Vài chữ và nét nhỏ |

Cần bạn nhìn kỹ nhất là **trang Project và Main trong Profile**, hai chỗ khác bản vẽ nhiều nhất. Bỏ các món thêm ở bảng trên thì cả hai khớp lại với bản vẽ.

## Chưa thử được

- Mọi thứ trên điện thoại Android thật. Hai chỗ dễ sai nhất: nhắc giờ khi app đã tắt, và bàn phím che ô đang gõ.
- Thêm việc bằng giọng nói với micro và giọng thật.
- Chat với AI trong app thật. Codex và Claude đều đã đăng nhập, và code gọi chúng đã chạy thử riêng.
- Lấy lại bản sao lưu trong app thật. Phần code đã có test riêng.
- Đồng bộ qua Cloudflare bằng app và điện thoại thật. Server đã lên Cloudflare chiều 24/12, và hai máy ảo đã đồng bộ được qua đó.

## Chưa có

- Đồng bộ nội dung file trong Linked folder sang máy khác.
- Nút "Đưa vào CV" cho file.
- Lặp lại tính theo ngày làm xong. Hiện chỉ lặp theo lịch.
- AI trên Board và xuất Board thành ảnh.
- Widget màn hình chính Android, vì bạn chưa chọn mẫu W1 tới W12.
- Đổi khóa khi gỡ một máy. Nếu mất máy, phải tạo khóa mới rồi ghép lại các máy còn lại.

## Việc chỉ bạn làm được

1. **Bật đồng bộ:** server đã chạy. Mở Cài đặt, trang Máy và sao lưu, dán địa chỉ server (ghi trong `.tools/dia-chi-server.md`), rồi quét mã QR bằng điện thoại.
2. ~~Dùng Claude trong app~~: đã đăng nhập.
3. **Cài APK** lên điện thoại và thử hai chỗ dễ sai ở trên.
4. **Chép `.tools/android-home/debug.keystore` ra chỗ an toàn.** Mất file này thì bản APK mới không cài đè lên bản cũ được.
