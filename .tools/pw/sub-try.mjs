// Giờ nhắc và nút xóa ở cuối dòng Sub-task, trên ui/dist-demo: máy tính, điện thoại, bảng bên của Board.
// node sub-try.mjs → ảnh ở .tools/shots/sub-*.png, lỗi in ra.
import fs from 'fs';
import { serve, open, ROOT } from './lib.mjs';
fs.mkdirSync(`${ROOT}/.tools/shots`, { recursive: true });
const site = await serve(`${ROOT}/ui/dist-demo`);
const browser = await open();
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;

// `at` là giờ của máy lúc thử, để "giờ đã qua thì là ngày mai" luôn ra cùng một kết quả.
async function visit(name, query, options, steps, at = '2026-12-25T09:00:00+07:00') {
  const ctx = await browser.newContext({ viewport: { width: 1366, height: 900 }, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh', ...options });
  const p = await ctx.newPage();
  p.setDefaultTimeout(5000);
  // Chỉ dời giờ của trang. Đồng hồ giả của Playwright có số hiệu hẹn giờ quá lớn, app không hủy được hẹn giờ nào.
  await p.addInitScript((gap) => { const Real = Date; globalThis.Date = class extends Real { constructor(...a) { a.length ? super(...a) : super(Real.now() + gap); } static now() { return Real.now() + gap; } }; }, new Date(at) - Date.now());
  const errors = [];
  p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 600)));
  p.on('pageerror', (e) => errors.push(String(e).slice(0, 600)));
  await p.goto(`http://127.0.0.1:${site.port}/?${query}`);
  await p.waitForSelector('[data-screen]', { timeout: 15000 }).catch(() => errors.push('trang trống'));
  await wait(600);
  const must = (ok, what) => { if (!ok) errors.push(what); };
  const shot = (s) => p.screenshot({ path: `${ROOT}/.tools/shots/sub-${name}-${s}.png` });
  try { await steps(p, { must, shot }); } catch (e) { errors.push(`bước hỏng: ${String(e).slice(0, 700)}`); await shot('hong'); }
  bad += errors.length;
  console.log(errors.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errors)].join('\n   '));
  await ctx.close();
}
const lines = (p) => p.locator('aside[aria-label="Chi tiết task"] [data-line]');
const line = (p, text) => lines(p).filter({ hasText: text }).first();
const words = (p) => lines(p).evaluateAll((all) => all.map((l) => l.innerText.replace(/\s+/g, ' ').trim()));
const picker = (p) => p.getByRole('group', { name: 'Ngày và giờ nhắc' });
/** Mở trang Giờ của bảng chọn, rồi xoay hai bánh xe từng nấc tới giờ cần. */
async function setTime(p, hour, minute) {
  await picker(p).locator('[data-set=time]').click();
  await wait(200);
  for (const [part, to] of [['giờ', hour], ['phút', minute]]) {
    const wheel = p.getByRole('spinbutton', { name: `Giờ bắt đầu, ${part}` });
    await wheel.focus();
    const n = to - Number(await wheel.getAttribute('aria-valuenow'));
    for (let i = 0; i < Math.abs(n); i++) await p.keyboard.press(n > 0 ? 'ArrowDown' : 'ArrowUp');
    await wait(350);
  }
  await p.getByRole('button', { name: 'Về bảng ngày' }).click();
  await wait(250);
}
/** Thêm một việc, mở nó, rồi gõ ba dòng tick. */
async function make(p) {
  await p.getByLabel('Add task', { exact: true }).click();
  await p.keyboard.type('Đi Đà Lạt');
  await p.keyboard.press('Enter');
  await wait(400);
  await p.keyboard.press('Escape');
  await p.getByRole('listitem').filter({ hasText: 'Đi Đà Lạt' }).first().getByRole('button').nth(1).click();
  await wait(500);
  await p.getByRole('button', { name: 'Ô tick' }).last().click();
  await p.keyboard.type('Đặt vé xe');
  await p.keyboard.press('Enter');
  await p.keyboard.type('Đặt phòng gần hồ, có chỗ để xe và cho mang mèo theo');
  await p.keyboard.press('Enter');
  await p.keyboard.type('Gọi mẹ');
}

await visit('desk', 'sample', {}, async (p, { must, shot }) => {
  await make(p);
  // Dòng cuối vừa gõ, chưa lưu: bấm đặt giờ là lưu trước rồi bảng chọn mới mở.
  await line(p, 'Gọi mẹ').getByRole('button', { name: 'Đặt giờ nhắc' }).click();
  await picker(p).waitFor();
  await wait(300);
  await shot('1-dong-moi');
  await setTime(p, 15, 0);
  await shot('2-chon-gio');
  await p.keyboard.press('Escape');
  await wait(300);
  must(!(await picker(p).isVisible()), 'Esc phải đóng bảng chọn');
  must((await words(p))[2] === 'Gọi mẹ 15:00', `thẻ giờ hôm nay: ${await words(p)}`);

  // Giờ đã qua thì là ngày mai.
  const first = line(p, 'Đặt vé xe');
  const left = async (what) => first.locator(what).first().evaluate((e) => getComputedStyle(e.closest('.sub-tool')).opacity);
  await p.mouse.move(5, 5);
  await wait(300);
  must((await left('[aria-label="Xóa"]')) === '0', 'chưa rê chuột thì nút phải ẩn');
  const before = await first.locator('[data-at]').first().boundingBox();
  await first.hover();
  await wait(300);
  await shot('3-re-chuot');
  must((await left('[aria-label="Xóa"]')) === '1', 'rê chuột thì nút phải hiện');
  const after = await first.locator('[data-at]').first().boundingBox();
  must(before.x === after.x && before.width === after.width && before.y === after.y, 'chữ không được xê dịch');
  await first.getByRole('button', { name: 'Đặt giờ nhắc' }).click();
  await setTime(p, 8, 30);
  await shot('4-gio-da-qua');
  must((await words(p))[0] === 'Đặt vé xe Ngày mai, 8:30', `giờ đã qua: ${await words(p)}`);
  // Xoay ngược về giờ chưa qua thì lại là hôm nay, vì chưa ai chọn ngày.
  await setTime(p, 9, 30);
  must((await words(p))[0] === 'Đặt vé xe 9:30', `xoay từ 8:30 tới 9:30: ${await words(p)}`);
  // Đã tự chọn ngày thì giờ nào cũng giữ ngày ấy.
  await picker(p).getByRole('button', { name: 'Ngày mai', exact: true }).click();
  await setTime(p, 8, 30);
  await setTime(p, 10, 0);
  must((await words(p))[0] === 'Đặt vé xe Ngày mai, 10:00', `ngày đã chọn: ${await words(p)}`);
  await picker(p).locator('[data-set=remind]').click();
  await p.getByRole('radio', { name: '10 phút trước' }).click();
  await wait(200);
  await p.keyboard.press('Escape');
  await wait(300);

  // Bàn phím: tới dòng nào thì nút của dòng ấy hiện.
  await p.mouse.move(5, 5);
  await line(p, 'Đặt phòng').getByRole('button', { name: 'Đánh dấu xong' }).focus();
  await p.keyboard.press('Tab');
  await wait(300);
  must((await p.evaluate(() => document.activeElement.getAttribute('aria-label'))) === 'Đặt giờ nhắc', 'Tab phải tới nút đặt giờ');
  await shot('5-ban-phim');

  // Xóa rồi hoàn tác: về đúng chỗ, còn nguyên giờ.
  const full = await words(p);
  await first.hover();
  await first.getByRole('button', { name: 'Xóa', exact: true }).click();
  await wait(500);
  must((await words(p)).length === 2, `xóa một dòng: ${await words(p)}`);
  must(await p.getByText('Đã xóa “Đặt vé xe”').isVisible(), 'thiếu câu báo đã xóa');
  await shot('6-da-xoa');
  await p.getByRole('button', { name: 'Hoàn tác' }).click();
  await wait(500);
  must(JSON.stringify(await words(p)) === JSON.stringify(full), `hoàn tác: ${await words(p)}`);

  // Xong thì không còn giờ nhắc; bỏ tick thì giờ về lại.
  await line(p, 'Gọi mẹ').getByRole('button', { name: 'Đánh dấu xong' }).click();
  await wait(400);
  must((await words(p))[2] === 'Gọi mẹ', `đã xong mà còn giờ: ${await words(p)}`);
  await shot('7-da-xong');
  await line(p, 'Gọi mẹ').getByRole('button').first().click();
  await wait(400);
  must((await words(p))[2] === 'Gọi mẹ 15:00', `bỏ tick: ${await words(p)}`);

  // Bỏ nhắc ngay trong bảng chọn.
  await line(p, 'Gọi mẹ').getByRole('button', { name: 'Đổi giờ nhắc, 15:00' }).click();
  await p.getByRole('button', { name: 'Bỏ nhắc' }).click();
  await wait(400);
  must((await words(p))[2] === 'Gọi mẹ' && !(await picker(p).isVisible()), `bỏ nhắc: ${await words(p)}`);

  // Sub-task lặp: tick thì lượt sau có dòng riêng, bỏ tick thì dòng ấy đi.
  await line(p, 'Gọi mẹ').hover();
  await line(p, 'Gọi mẹ').getByRole('button', { name: 'Đặt giờ nhắc' }).click();
  await setTime(p, 20, 0);
  await picker(p).locator('[data-set=repeat]').click();
  await p.getByRole('button', { name: 'Mỗi ngày', exact: true }).click();
  await p.keyboard.press('Escape');
  await wait(200);
  await p.keyboard.press('Escape');
  await wait(300);
  await line(p, 'Gọi mẹ').getByRole('button', { name: 'Đánh dấu xong' }).click();
  await wait(900);
  must((await words(p)).slice(2).join() === 'Gọi mẹ,Gọi mẹ Ngày mai, 20:00', `lặp: ${await words(p)}`);
  await line(p, 'Gọi mẹ').getByRole('button').first().click();
  await wait(900);
  must((await words(p)).slice(2).join() === 'Gọi mẹ 20:00', `bỏ tick việc lặp: ${await words(p)}`);
  await shot('8-cuoi');
});

// Cũng những nút ấy ở bảng bên của Board.
await visit('board', 'sample', {}, async (p, { must, shot }) => {
  await p.getByRole('link', { name: 'Board' }).or(p.locator('button').filter({ hasText: 'BOARD' })).first().click();
  await wait(1200);
  await p.getByText('Vẽ 3 phương án màn chọn góc ngồi').first().dblclick();
  await wait(600);
  const old = (await words(p)).length;
  await p.getByRole('button', { name: 'Ô tick' }).last().click();
  await p.keyboard.type('Hỏi quán về ổ cắm');
  const own = line(p, 'Hỏi quán về ổ cắm');
  await own.getByRole('button', { name: 'Đặt giờ nhắc' }).click();
  await picker(p).waitFor();
  await setTime(p, 15, 0);
  await shot('1-chon-gio');
  await p.keyboard.press('Escape');
  await wait(300);
  must((await words(p)).at(-1) === 'Hỏi quán về ổ cắm 15:00', `thẻ giờ: ${await words(p)}`);
  await own.hover();
  await own.getByRole('button', { name: 'Xóa', exact: true }).click();
  await wait(500);
  must((await words(p)).length === old, `xóa: ${await words(p)}`);
  await shot('2-da-xoa');
  await p.getByRole('button', { name: 'Hoàn tác' }).last().click();
  await wait(500);
  must((await words(p)).at(-1) === 'Hỏi quán về ổ cắm 15:00', `hoàn tác: ${await words(p)}`);
});

const PHONE = { viewport: { width: 412, height: 892 }, deviceScaleFactor: 1, hasTouch: true, isMobile: true };
await visit('phone', 'sample&phone', PHONE, async (p, { must, shot }) => {
  await make(p);
  await wait(300);
  await shot('1-dang-sua');
  const own = line(p, 'Gọi mẹ');
  const box = await own.getByRole('button', { name: 'Đặt giờ nhắc' }).boundingBox();
  must(box.width >= 44 && box.height >= 44, `nút nhỏ hơn 44px: ${JSON.stringify(box)}`);
  must((await p.getByRole('button', { name: 'Xóa', exact: true }).count()) === 1, 'chỉ dòng đang sửa có nút');
  await own.getByRole('button', { name: 'Đặt giờ nhắc' }).tap();
  await picker(p).waitFor();
  await wait(400);
  await shot('2-sheet');
  await setTime(p, 20, 0);
  await p.getByRole('button', { name: 'Đóng', exact: true }).last().tap();
  await wait(400);
  must((await words(p))[2] === 'Gọi mẹ 20:00', `thẻ giờ: ${await words(p)}`);
  await shot('3-the-gio');
  await line(p, 'Đặt vé xe').locator('[data-at]').first().tap();
  await wait(300);
  await line(p, 'Đặt vé xe').getByRole('button', { name: 'Xóa', exact: true }).tap();
  await wait(500);
  must((await words(p)).length === 2, `xóa: ${await words(p)}`);
  await shot('4-da-xoa');
  await p.getByRole('button', { name: 'Hoàn tác' }).tap();
  await wait(500);
  must((await words(p))[0] === 'Đặt vé xe', `hoàn tác: ${await words(p)}`);
});

console.log(bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
await browser.close();
site.close();
process.exit(bad ? 1 : 0);
