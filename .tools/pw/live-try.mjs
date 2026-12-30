// Thử chế độ bản nháp khi nó đang chạy với BLITZ_PORT=9391: app thật, CSS đổi ngay, code đổi thì tải lại, bảng animation.
import { chromium } from 'playwright-core'; import fs from 'fs'; import { ROOT } from './lib.mjs';
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0; const ok = (n, y, m = '') => { if (!y) bad++; console.log(y ? 'ĐẠT ' : 'HỎNG', n, m); };
const b = await chromium.connectOverCDP('http://127.0.0.1:9391');
const all = b.contexts().flatMap((c) => c.pages());
let p; for (const q of all) if ((await q.evaluate(() => window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label).catch(() => '')) === 'main') p = q;
if (await p.locator('#box').isVisible()) await p.locator('#tag').click(); await p.keyboard.press('Escape');
await p.reload(); await wait(2500);
p.setDefaultTimeout(6000);
const errors = []; p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 200)));
ok('app thật đọc giao diện từ máy chủ nháp', p.url().startsWith('http://127.0.0.1:4180'), p.url());
if (await p.getByText('Vào BlitzBlitz').count() || await p.getByText('Tiếp', { exact: true }).count()) { await p.locator('body > :not(#live) input').first().fill('Thử'); await p.getByText('Tiếp', { exact: true }).click(); await p.getByText('Tiếp', { exact: true }).click(); await p.getByText('Vào BlitzBlitz').click(); await wait(900); }
const nav = p.locator('nav[aria-label="Màn chính"]').locator('a, button');
ok('vào được app', await nav.count() === 5);
const css = `${ROOT}/ui/app/assets/app.css`, old = fs.readFileSync(css);
await p.evaluate(() => { window.still = 1; });
let t = Date.now();
try { fs.appendFileSync(css, '\nhtml{--live-try:7}\n'); await p.waitForFunction(() => getComputedStyle(document.documentElement).getPropertyValue('--live-try') === '7', null, { timeout: 8000 }); ok('CSS đổi ngay, không tải lại', await p.evaluate(() => window.still === 1), `${Date.now() - t} ms`); } catch (e) { ok('CSS đổi ngay', false, String(e).slice(0, 200)); } finally { fs.writeFileSync(css, old); }
await nav.nth(0).click(); await wait(500);
{ const r = await p.locator('#tag').boundingBox(), w = await p.evaluate(() => innerWidth); await p.mouse.move(r.x + 20, r.y + 10); await p.mouse.down(); await p.mouse.move(w - 240, 90, { steps: 4 }); await p.mouse.up(); const n = await p.locator('#tag').boundingBox(); ok('kéo bảng đi chỗ khác', Math.abs(n.x - r.x) > 100 && !(await p.locator('#box').isVisible())); }
await p.locator('#tag').click();
await p.locator('input[aria-label="Add task"]').fill('Thử animation'); await p.keyboard.press('Enter'); await wait(500);
await nav.nth(2).click(); await wait(400); await nav.nth(0).click(); await wait(400); await p.locator('button[aria-label="Filter"]').first().click(); await wait(400);
const item = p.locator('#list button', { hasText: 'bz-' }).first();
ok('bảng thấy chuyển động vừa chạy', await item.count() === 1, (await p.locator('#list button').allInnerTexts()).slice(0, 4).join(' / '));
const name = (await item.innerText()).split(',')[0]; await item.click();
await p.locator('#ms').evaluate((e) => { e.value = 900; e.dispatchEvent(new Event('input', { bubbles: true })); e.dispatchEvent(new Event('change', { bubbles: true })); });
await p.locator('[data-cover][aria-label="Đóng bảng"]').click({ position: { x: 120, y: 660 } }); await wait(200); await p.locator('button[aria-label="Filter"]').first().click(); await wait(60);
ok('chỉnh độ dài có tác dụng thật', (await p.evaluate(() => document.getAnimations().map((a) => a.effect.getTiming().duration))).includes(900), name);
await p.getByText('Lưu cho Claude').click(); await wait(300);
ok('lưu ra file', JSON.stringify(JSON.parse(fs.readFileSync(`${ROOT}/.tools/live/animation.json`))).includes('"ms":900'));
await p.screenshot({ path: `${ROOT}/.tools/tmp/live.png` });
await p.getByText('Bỏ mọi chỉnh sửa').click(); fs.rmSync(`${ROOT}/.tools/live/animation.json`);
// Sửa một chữ trong code rồi trả lại, đo từ lúc lưu tới lúc app có bản mới. Đứng ở Habit để xem có quay về đúng màn không.
await p.locator('[data-cover][aria-label="Đóng bảng"]').click({ position: { x: 120, y: 660 } }); await wait(300);
await nav.nth(1).click(); await wait(300);
const rs = `${ROOT}/ui/tasks/src/screen/talk.rs`, code = fs.readFileSync(rs);
for (const [what, text] of [['sửa code', Buffer.concat([code, Buffer.from('\n// live-try\n')])], ['trả code', code]]) {
  await p.evaluate(() => { window.still = 1; }); t = Date.now(); fs.writeFileSync(rs, text);
  try { await p.waitForFunction(() => !window.still && document.querySelector('nav[aria-label="Màn chính"]'), null, { timeout: 100000 }); await wait(800); ok(`${what}: app tự tải lại`, true, `${((Date.now() - t - 800) / 1000).toFixed(1)} giây`); } catch (e) { fs.writeFileSync(rs, code); ok(what, false, String(e).slice(0, 200)); break; }
}
ok('vẫn đứng ở màn Habit', await p.getByRole('group', { name: 'Khoảng thời gian' }).isVisible());
ok('không lỗi console', !errors.length, [...new Set(errors)].join(' | '));
console.log(bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt'); process.exit(0);
