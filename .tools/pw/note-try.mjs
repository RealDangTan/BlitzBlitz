// Ghi chú là Task không có ô tick, và bấm chỗ nào trên thẻ cũng mở, trên ui/dist-demo: máy tính, điện thoại, tablet.
// node note-try.mjs → ảnh ở .tools/shots/note-*.png, lỗi in ra.
import fs from 'fs';
import { serve, open, ROOT } from './lib.mjs';
fs.mkdirSync(`${ROOT}/.tools/shots`, { recursive: true });
const site = await serve(`${ROOT}/ui/dist-demo`);
const browser = await open();
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;

async function visit(name, query, options, steps, at = '2026-12-25T09:00:00+07:00') {
  const ctx = await browser.newContext({ viewport: { width: 1366, height: 900 }, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh', ...options });
  const p = await ctx.newPage();
  p.setDefaultTimeout(5000);
  // Hôm nay Zét đã mời chọn việc rồi, để lời mời không che ba ô ở góc.
  await p.addInitScript(([k, d]) => localStorage.setItem(k, d), ['blitz.invited', at.slice(0, 10)]);
  // Chỉ dời ngày giờ. Đồng hồ giả của Playwright đánh số hẹn giờ quá lớn nên app không hủy được, và cú chạm nào cũng thành giữ.
  await p.addInitScript((t) => { const Real = Date, off = t - Real.now(); window.Date = class extends Real { constructor(...a) { if (a.length) super(...a); else super(Real.now() + off); } static now() { return Real.now() + off; } }; }, +new Date(at));
  const errors = [];
  p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 600)));
  p.on('pageerror', (e) => errors.push(String(e).slice(0, 600)));
  await p.goto(`http://127.0.0.1:${site.port}/?${query}`);
  await p.waitForSelector('[data-screen]', { timeout: 15000 }).catch(() => errors.push('trang trống'));
  await wait(600);
  const must = (ok, what) => { if (!ok) errors.push(what); };
  const shot = (s) => p.screenshot({ path: `${ROOT}/.tools/shots/note-${name}-${s}.png` });
  try { await steps(p, { must, shot }); } catch (e) { errors.push(`bước hỏng: ${String(e).slice(0, 700)}`); await shot('hong'); }
  bad += errors.length;
  console.log(errors.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errors)].join('\n   '));
  await ctx.close();
}
const panel = (p) => p.locator('aside[aria-label="Chi tiết task"]');
const card = (p, text) => p.locator('[role=listitem]').filter({ hasText: text }).first();
const name = (p) => panel(p).locator('textarea').first().inputValue();
const look = async (p, v) => { await p.getByLabel(v, { exact: true }).click(); await wait(500); };
/** Bấm một chỗ tính theo phần của khung, vào chỗ trống chứ không vào chữ. */
const press = async (p, box, fx, fy) => { await p.mouse.click(box.x + box.width * fx, box.y + box.height * fy); await wait(450); };
const drag = async (p, from, to) => {
  await p.mouse.move(...from); await p.mouse.down(); await wait(60);
  for (let i = 1; i <= 8; i++) { await p.mouse.move(from[0] + (to[0] - from[0]) * i / 8, from[1] + (to[1] - from[1]) * i / 8); await wait(25); }
  await wait(120); await p.mouse.up(); await wait(500);
};
const mid = (b) => [b.x + b.width / 2, b.y + b.height / 2];
const HOME = 'Đồ mang về quê';
const TRIP = 'Chuẩn bị đi Đà Lạt';

await visit('desk', 'sample', {}, async (p, { must, shot }) => {
  // Bấm chỗ nào trên thẻ cũng mở, một lần.
  await look(p, 'Kanban');
  const trip = card(p, TRIP);
  await trip.scrollIntoViewIfNeeded();
  must(await trip.getByLabel('Có nhắc giờ, và 5 Sub-task có nhắc giờ').isVisible(), 'thiếu chuông và +5');
  for (const [fx, fy] of [[0.97, 0.5], [0.5, 0.95], [0.5, 0.04]]) {
    await press(p, await trip.boundingBox(), fx, fy);
    must((await panel(p).count()) === 1 && (await name(p)) === TRIP, `bấm ở ${fx}, ${fy} phải mở việc`);
    await p.keyboard.press('Escape'); await wait(350);
    must((await panel(p).count()) === 0, 'Esc phải đóng bảng');
  }
  await trip.getByLabel('Đánh dấu xong').click(); await wait(500);
  must((await panel(p).count()) === 0, 'bấm ô tick không được mở việc');
  await p.getByRole('button', { name: 'Hoàn tác' }).click(); await wait(500);

  // Ghi chú không có ô tick; mở ra thì không có gì của việc phải làm.
  const home = card(p, HOME);
  await home.scrollIntoViewIfNeeded();
  must((await home.getByLabel('Đánh dấu xong').count()) === 0, 'ghi chú không được có ô tick');
  await shot('1-kanban');
  await press(p, await home.boundingBox(), 0.9, 0.6);
  must((await name(p)) === HOME, 'bấm giữa tờ giấy phải mở ghi chú');
  for (const word of ['Để sau', 'Thôi']) must((await panel(p).getByText(word, { exact: true }).count()) === 0, `bảng của ghi chú còn nút ${word}`);
  await panel(p).getByRole('group', { name: 'Màu' }).getByRole('button', { name: 'Xanh trời' }).click(); await wait(300);
  must((await home.getAttribute('data-hue')) === 'sky', `đổi màu giấy: ${await home.getAttribute('data-hue')}`);
  await shot('2-bang');

  // Đổi thành task rồi hoàn tác.
  await panel(p).getByRole('button', { name: 'Đổi thành task' }).click(); await wait(500);
  must((await card(p, HOME).getByLabel('Đánh dấu xong').count()) === 1, 'thành task thì phải có ô tick');
  await p.getByRole('button', { name: 'Hoàn tác' }).click(); await wait(500);
  must((await card(p, HOME).getByLabel('Đánh dấu xong').count()) === 0, 'hoàn tác thì lại là ghi chú');
  must((await home.getAttribute('data-hue')) === 'sky', 'đổi qua lại thì màu giấy còn nguyên');
  await p.keyboard.press('Escape'); await wait(300);

  // Bấm chuột phải.
  await card(p, 'Dọn tủ sách').click({ button: 'right' }); await wait(200);
  await shot('3-menu-task');
  await p.getByRole('menuitem', { name: 'Đổi thành ghi chú' }).click(); await wait(500);
  must((await card(p, 'Dọn tủ sách').getByLabel('Đánh dấu xong').count()) === 0, 'menu phải đổi task thành ghi chú');
  await card(p, 'Dọn tủ sách').click({ button: 'right' }); await wait(200);
  await shot('4-menu-ghi-chu');
  must((await p.getByRole('menuitem', { name: 'Để sau' }).count()) === 0, 'menu của ghi chú còn Để sau');
  await p.keyboard.press('Escape'); await wait(200);

  // Bấm ô "Ghi chú" ở góc Zét: ghi chú mới mở ra, gõ là thay tên tạm.
  await look(p, 'List');
  await shot('5-list');
  await p.getByRole('button', { name: 'Kéo Ghi chú vào bảng' }).click(); await wait(700);
  await p.keyboard.type('Mật khẩu wifi nhà bà'); await wait(500);
  must((await name(p)) === 'Mật khẩu wifi nhà bà', `tên ghi chú mới: ${await name(p)}`);
  await p.keyboard.press('Escape'); await wait(500);
  must((await card(p, 'Mật khẩu wifi').getByLabel('Đánh dấu xong').count()) === 0, 'ghi chú mới không có ô tick');

  // Kéo ô "Ghi chú" vào một cột.
  await look(p, 'Kanban');
  const tile = async () => mid(await p.getByRole('button', { name: 'Kéo Ghi chú vào bảng' }).boundingBox());
  const col = await p.locator('[data-drop="section:s1"]').first().boundingBox();
  await drag(p, await tile(), [col.x + 130, col.y + 200]);
  await p.keyboard.type('Thả vào cột'); await p.keyboard.press('Escape'); await wait(500);
  must((await p.locator('[data-drop="section:s1"]').filter({ hasText: 'Thả vào cột' }).count()) === 1, 'thả vào cột nào thì nằm trong cột đó');
  // Kéo một ghi chú sang cột khác thì không mở nó ra.
  const from = await card(p, 'Thả vào cột').boundingBox();
  const to = await p.locator('[data-drop="section:s2"]').first().boundingBox();
  await drag(p, mid(from), [to.x + 130, to.y + 160]);
  must((await panel(p).count()) === 0, 'kéo xong không được mở ghi chú');
  must((await p.locator('[data-drop="section:s2"]').filter({ hasText: 'Thả vào cột' }).count()) === 1, 'kéo sang cột khác');
  await shot('6-keo-xong');
});

const PHONE = { viewport: { width: 412, height: 892 }, deviceScaleFactor: 1, hasTouch: true, isMobile: true };
await visit('phone', 'sample&phone', PHONE, async (p, { must, shot }) => {
  const home = card(p, HOME);
  await home.scrollIntoViewIfNeeded(); await wait(300);
  await shot('1-danh-sach');
  const box = await home.boundingBox();
  await p.touchscreen.tap(box.x + box.width * 0.85, box.y + box.height * 0.6); await wait(700);
  must((await name(p)) === HOME, 'chạm tờ giấy phải mở ghi chú');
  must(await p.getByRole('button', { name: 'Đổi thành task' }).isVisible(), 'thiếu nút đổi thành task');
  await shot('2-trang');
});

console.log(bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
await browser.close();
site.close();
process.exit(bad ? 1 : 0);
