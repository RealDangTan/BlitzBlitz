# Server đồng bộ

Một Worker và hai loại Durable Object trên Cloudflare. Lý do chọn cách này nằm ở [ADR 0003](../docs/adr/0003-dong-bo-qua-durable-object-mien-phi.md).

| File | Việc |
|---|---|
| `src/index.ts` | Kiểm khóa rồi đưa máy vào đúng phòng |
| `src/room.ts` | Phòng: giá trị mới nhất của từng ô, danh sách máy, mục lục ảnh |
| `src/shelf.ts` | Kệ: nội dung ảnh và file, mỗi kệ tối đa 900 MB |
| `src/wire.ts` | Giao thức bản 1. Phía máy: `sync/src/wire.rs` |
| `src/limits.ts` | Mọi giới hạn |

Server không đọc được dữ liệu. Nó chỉ thấy băm của tên ô, dấu thời gian, id của các máy và bản mã.

## Chạy và kiểm thử trên máy này

Chạy trong `server/`, không cần tài khoản Cloudflare. Trên máy của chủ dự án, chạy `source ../.tools/env.sh` trước.

```bash
npm install
npm run dev     # server ở localhost:8787; muốn máy khác trong nhà nối được thì thêm HOST=0.0.0.0 phía trước
npm test        # kiểm kiểu dữ liệu và giao thức, khoảng 20 giây
npm run e2e     # ba máy viết bằng Rust, server thật; tự mở và tự tắt server
```

Thử trên Cloudflare thật thì đưa lên một bản riêng, chạy hai máy ảo qua nó, rồi xóa bản đó đi. Tên miền mới có thể phải đợi vài phút mới có chứng chỉ.

```bash
npx wrangler deploy --name blitzblitz-thu
BLITZ_SERVER=blitzblitz-thu.<tên>.workers.dev cargo test -p blitz-sync --test cloudflare -- --ignored --nocapture
npx wrangler delete --name blitzblitz-thu
```

## Đưa lên Cloudflare

Đã đưa lên ngày 24/12/2026. Repo này công khai nên địa chỉ thật chỉ ghi trong `.tools/dia-chi-server.md`, không ghi ở đây. Sửa code rồi thì chạy lại `npm run deploy`; dữ liệu vẫn còn.

Dùng gói **Workers Free**: không cần nhập thẻ, và hết mức trong ngày thì server báo lỗi chứ không tính tiền. Nếu Cloudflare mời nâng lên Workers Paid hoặc bật R2 thì bỏ qua.

**Người dùng app** không cần gõ lệnh. Trong app, vào Cài đặt, trang Máy và sao lưu, bấm Thêm máy: ở đó có từng bước và nút mở đúng trang. Nút "Mở trang dựng kho" là [trang một lần bấm của Cloudflare](https://deploy.workers.cloudflare.com/?url=https://github.com/RealDangTan/BlitzBlitz/tree/main/server). Nó chép thư mục này vào GitHub hoặc GitLab của họ rồi chạy `npm run deploy`, nên thư mục này phải tự đứng được: đừng để nó cần file ở ngoài. Bản chép đó không tự cập nhật theo repo này.

**Làm bằng dòng lệnh:**

1. Tạo tài khoản ở [dash.cloudflare.com](https://dash.cloudflare.com/sign-up) nếu chưa có.
2. Trong `server/`, chạy `npx wrangler login` rồi bấm cho phép trong trình duyệt.
3. Chạy `npm run deploy`. Lần đầu, Wrangler hỏi tên miền phụ `workers.dev`: chọn một tên tùy ý. Nếu AI chạy lệnh này thì Wrangler không hỏi mà tự lấy tên trong `package.json` làm tên miền công khai, nên phải hỏi chủ dự án tên trước.
4. Chép địa chỉ Wrangler in ra, dạng `https://blitzblitz.<tên>.workers.dev`, dán vào Cài đặt, trang Máy và sao lưu.

Muốn server chỉ phục vụ riêng mình: chạy `npx wrangler secret put ROOMS` rồi dán mã phòng của mình (`Config::room` trong `sync`; app chưa hiện mã này ở đâu). Chưa đặt. Không đặt thì người biết địa chỉ có thể mở phòng riêng của họ và dùng chung mức miễn phí, nhưng không vào được phòng của mình.

## Mức miễn phí

Đọc ngày 24/12/2026 ở [giới hạn](https://developers.cloudflare.com/durable-objects/platform/limits/) và [bảng giá](https://developers.cloudflare.com/durable-objects/platform/pricing/) của Durable Objects.

| Mức | Gói miễn phí | App dùng |
|---|---|---|
| Hàng ghi mỗi ngày | 100.000 | 2 cho mỗi ô được sửa |
| Yêu cầu mỗi ngày | 100.000 | 1 cho mỗi 20 gói tin, 1 cho mỗi khúc ảnh 512 KB |
| Thời gian chạy | 13.000 GB-giây mỗi ngày | Phòng ngủ khi không có gì mới |
| Chỗ chứa | 5 GB, mỗi object 1 GB | Ảnh tối đa 4,5 GB, mỗi file 8 MB |

Gỡ một máy là từ chối id của máy đó. Máy bị mất cắp vẫn giữ khóa bí mật bên trong, nên khi đó phải tạo khóa mới và ghép lại các máy còn lại.
