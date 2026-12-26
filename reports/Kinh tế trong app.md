# Kinh tế trong app: xu đến từ đâu, tiêu vào đâu

*Viết ngày 26/12/2026, sau khi người dùng hỏi vì sao từ Level 1 tới 7 không thấy xu. Luật đã chốt nằm ở mục 3.6 và 3.11 của [game-nuoi-thu.md](../docs/game-nuoi-thu.md); file này giữ nguồn và lý do.*

**Cách đọc.** Câu có link là điều trang đó nói. Câu ghi **Suy luận** là ý của người viết. Số ngày là kết quả mô phỏng, chưa có người dùng thật nào kiểm chứng.

## 1. Kết luận ngắn

1. **Lỗi có thật.** Xu chỉ bắt đầu tính khi mở Đảo nhỏ. Không mở đảo thì 0 xu mãi mãi, dù Level nào cũng vẽ một hộp xu.
2. **Bây giờ ai làm việc cũng có xu:** 40 xu lúc đầu, 1 xu cho mỗi 10 XP, 5 xu cho mỗi ngày có làm, và hộp xu ở mọi Level. Đảo là cách có thêm.
3. **Nhiều xu hơn thì phải có nhiều thứ để mua hơn.** Đồ làm đẹp trong Shop tăng từ 26 món, 4.430 xu lên 33 món, 9.780 xu, có món rẻ và món để dành.
4. **Không thêm:** quà điểm danh, chuỗi ngày, đồ hết hạn, hộp may rủi, bán xu bằng tiền thật.
5. **Còn yếu:** người làm nhiều và chơi cả đảo mua hết Shop sau hơn 2 tháng. Lúc đó cần món mới.

## 2. Những gì tìm được

- **Vòi, chỗ tiêu, chỗ đổi.** Kinh tế trong game gồm nơi tiền chảy ra, nơi tiền bị lấy đi và nơi đổi thứ này lấy thứ kia ([Unity](https://unity.com/resources/game-economy-design-guide)). Vòi mạnh hơn chỗ tiêu thì tiền mất giá.
- **Tiêu nên đi sát kiếm.** Khi người chơi dư tiền, Google khuyên xem lại lượng đồ để mua và xem người chơi có tìm thấy chúng không ([Android Developers](https://android-developers.googleblog.com/2015/10/virtual-currency-sources-and-sinks.html)).
- **Lúc mới vào cần có tiền ngay.** Roblox khuyên đặt mốc đầu thấp và cho sẵn một ít tiền ([Roblox](https://create.roblox.com/docs/production/game-design/onboarding)). Unity cũng khuyên thử kỹ số tiền ban đầu ([Unity, phần 3](https://unity.com/how-to/design-balanced-in-game-economy-guide-part-3)).
- **App thói quen cho tiền theo việc xong.** Finch cho xu mỗi khi xong một mục tiêu và không bán xu ([Engadget](https://www.engadget.com/apps/this-self-care-virtual-pet-is-helping-me-get-my-act-together-160027169.html)). Habitica cho vàng theo độ khó của việc ([Habitica Wiki](https://habitica.fandom.com/wiki/GP); chỉ đọc được đoạn trích trên trang tìm kiếm).
- **Mặt trái.** Một người dùng Finch kể rằng cửa hàng và nhiệm vụ kéo họ mở app nhiều hơn là chính các thói quen ([Slate](https://slate.com/technology/2026/09/finch-app-self-care-wellness-review.html)).

## 3. Áp vào BlitzBlitz

| Câu hỏi | Trước | Bây giờ |
|---|---|---|
| Người mới có xu không? | Chỉ khi mở đảo | 40 xu ngay, đủ mua món rẻ nhất |
| Xong một việc có xu không? | Không, phải qua thám hiểm | Có, và thông báo nói luôn được mấy xu |
| Lên Level có xu không? | Chỉ Level lên sau khi mở đảo | Level nào cũng có, tính cả Level cũ |
| Người dùng có biết xu từ đâu? | Không chỗ nào nói | Mục "Xu đến từ đâu?" cuối trang Shop |

**Vì sao 1 xu cho 10 XP.** Suy luận: việc 1 tiếng được 4 xu, nên một ngày bình thường được khoảng 20 xu. Đủ thấy túi đầy lên, mà món 300 xu vẫn phải để dành.

**Vì sao 5 xu mỗi ngày mà không theo chuỗi.** Luật cứng của app là không phạt. Thưởng theo chuỗi thì ngày đứt chuỗi thành ngày mất tiền. Phần này cũng giúp người làm ít: với họ, 5 xu đáng kể hơn nhiều so với người làm nhiều.

**Vì sao không nhân xu theo Level.** Hộp Level đã to dần (Level 2 có 70 xu, Level 25 có 300). Nhân thêm nữa thì người ở Level cao cạn Shop còn nhanh hơn.

## 4. Mô phỏng

Người chơi ảo luôn mua món rẻ nhất trước. Tổng 73 món, 14.480 xu. "Luật cũ" là khi chưa có xu từ việc.

| Nhịp làm việc | Đảo | Luật cũ: mua hết | Luật mới: 30 ngày đầu | Luật mới: mua hết |
|---|---|---|---|---|
| Nhẹ: 90 XP, 4 ngày một tuần | Không | không bao giờ | 9 món | 1.252 ngày |
| Nhẹ | Có | 739 ngày | 14 món | 524 ngày |
| Vừa: 200 XP, 6 ngày một tuần | Không | không bao giờ | 18 món | 438 ngày |
| Vừa | Có | 207 ngày | 33 món | 159 ngày |
| Nhiều: 400 XP, mỗi ngày | Không | không bao giờ | 30 món | 201 ngày |
| Nhiều | Có | 86 ngày | 54 món | 68 ngày |

Mô phỏng chưa tính đồ, đất và đường mua ngay trên đảo, nên người chơi đảo thật sẽ lâu hết hơn. Nó cũng chưa tính số xu được trả lại khi Level tặng một widget đã mua.

## 5. Nên xem lại khi có người dùng thật

- Người mới có mua món đầu tiên trong ngày đầu không?
- Sau một tháng, họ còn dư bao nhiêu xu? Dư nhiều mà không tiêu thì Shop thiếu món đáng mua, hoặc họ không tìm thấy Shop.
- Có ai chẻ nhỏ việc để lấy xu không? XP tính theo Effort, nên về lý thuyết thì không lời.
