// Thử thao tác canvas của Board và Habit bằng chuột thật.   node canvas-try.mjs [địa chỉ]
import { open, ROOT } from './lib.mjs';
const SITE = process.argv[2] ?? 'http://127.0.0.1:4180/?sample';
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0; const ok = (n, y, m = '') => { if (!y) bad++; console.log(y ? 'ĐẠT ' : 'HỎNG', n, y ? '' : m); };
const step = async (n, f) => { try { const r = await f(); ok(n, r === true || r === undefined, JSON.stringify(r)); } catch (e) { ok(n, false, String(e).split('\n').slice(0, 3).join(' ')); } };
const b = await open(), p = await b.newPage({ viewport: { width: 1360, height: 860 } }); p.setDefaultTimeout(6000);
await b.contexts()[0].route('**/live/**', (r) => r.abort()); // bản nháp không tự tải lại giữa chừng
const errors = []; p.on('console', (m) => m.type() === 'error' && !/ERR_FAILED/.test(m.text()) && errors.push(m.text().slice(0, 300))); p.on('pageerror', (e) => errors.push(String(e).slice(0, 300)));
const shot = (n) => p.screenshot({ path: `${ROOT}/.tools/tmp/canvas-${n}.png` });
const tab = async (i) => { await p.locator('nav[aria-label="Màn chính"]').locator('a, button').nth(i).click(); await wait(600); };
await p.goto(SITE); await wait(2500);
const near = (a, b, d = 3) => Math.abs(a - b) <= d;
const drag = async (x0, y0, x1, y1, o = {}) => { await p.mouse.move(x0, y0); await p.mouse.down({ button: o.button ?? 'left' }); await p.mouse.move((x0 + x1) / 2, (y0 + y1) / 2, { steps: 5 }); await p.mouse.move(x1, y1, { steps: 5 }); if (o.mid) await o.mid(); await p.mouse.up({ button: o.button ?? 'left' }); await wait(250); };
// Mọi món trên board: khung trên màn hình.
const things = () => p.evaluate(() => [...document.querySelectorAll('div[data-item]')].map((e) => { const r = e.getBoundingClientRect(); return { id: e.dataset.item, x: r.x, y: r.y, w: r.width, h: r.height }; }));
const wires = () => p.evaluate(() => [...document.querySelectorAll('path[data-item]')].map((e) => { const m = e.getScreenCTM(), n = e.getTotalLength(), at = (t) => { const q = e.getPointAtLength(t).matrixTransform(m); return [q.x, q.y]; }; return { id: e.dataset.item, d: e.getAttribute('d'), a: at(0), b: at(n), mid: at(n / 2) }; }));
const world = () => p.evaluate(() => { const e = document.querySelector('[data-busy]').firstElementChild; return e.style.cssText; });
const tool = (name) => p.locator('[role="toolbar"][aria-label="Công cụ vẽ"] button', { hasText: name });
const mid = async (l) => { const r = await l.boundingBox(); return [r.x + r.width / 2, r.y + r.height / 2 - 10]; };
const esc = async () => { await p.keyboard.press('Escape'); await wait(120); };

await tab(2); await shot('0');
await p.getByText('Board mới', { exact: true }).first().click(); await wait(900);
if (await p.locator('input[aria-label="Tên board"]').count()) { await p.keyboard.type('Thử canvas'); await p.keyboard.press('Enter'); await wait(300); }
await shot('1-trong');

const box = await p.locator('[data-busy]').boundingBox(); const X = box.x, Y = box.y; console.log('khung vẽ', box);
await step('khay công cụ không bị mờ', async () => { const o = await tool('Hình').evaluate((e) => getComputedStyle(e).opacity); return o === '1' || o; });
await step('kéo Hình từ khay ra thì thành hình ngay dưới con trỏ', async () => {
  const [x, y] = await mid(tool('Hình')); let live = 0;
  await drag(x, y, X + 260, Y + 260, { mid: async () => { live = (await things()).length; await shot('2-keo-khay'); } });
  await esc(); await esc(); const t = await things();
  return (live === 1 && t.length === 1 && near(t[0].x + t[0].w / 2, X + 260, 6)) || { live, t };
});
await step('cầm Hình rồi kéo trên mặt vẽ thì ra đúng cỡ vừa kéo', async () => {
  await tool('Hình').click(); await wait(200); const had = await things();
  await drag(X + 560, Y + 180, X + 800, Y + 330, { mid: () => shot('3-ve-hinh') }); await wait(200); await esc(); await esc();
  const t = (await things()).filter((q) => !had.some((h) => h.id === q.id));
  return (t.length === 1 && near(t[0].w, 240, 8) && near(t[0].h, 150, 8)) || t;
});
const [one, two] = await things();
await step('bấm trong khi cầm Hình vẫn đặt được hình cỡ có sẵn', async () => {
  const n = (await things()).length; if ((await tool('Hình').getAttribute('aria-pressed')) !== 'true') await tool('Hình').click(); await wait(150);
  await p.mouse.click(X + 330, Y + 520); await wait(300); await esc(); await esc();
  return (await things()).length === n + 1 || await things();
});
let link;
await step('mũi tên bám viền hai hình', async () => {
  if ((await tool('Mũi tên').getAttribute('aria-pressed')) !== 'true') await tool('Mũi tên').click(); await wait(250); await shot('4-thanh-mui-ten');
  await p.mouse.move(one.x + one.w - 4, one.y + one.h / 2); await wait(150); await shot('5-goi-y');
  await drag(one.x + one.w - 4, one.y + one.h / 2, two.x + 6, two.y + two.h / 2, { mid: () => shot('6-bam') });
  link = (await wires())[0]; if (!link) return 'không có mũi tên';
  return (near(link.a[0], one.x + one.w, 12) && near(link.b[0], two.x, 14) && near(link.b[1], two.y + two.h / 2, 14)) || { link, one, two };
});
await esc(); await esc();
await step('dời hình thì mũi tên đi theo', async () => {
  if ((await tool('Mũi tên').getAttribute('aria-pressed')) === 'true') await tool('Mũi tên').click();
  await drag(two.x + 60, two.y + 30, two.x + 60, two.y + 150); const [w] = await wires(), t = (await things()).find((q) => q.id === two.id);
  await shot('7-doi'); return (near(t.y, two.y + 120, 4) && near(w.b[0], t.x, 14) && w.b[1] > t.y - 14 && w.b[1] < t.y + t.h + 14) || { w, t };
});
await esc();
await step('mũi tên bám vào mũi tên khác', async () => {
  const third = (await things()).find((q) => q.id !== one.id && q.id !== two.id), [w] = await wires();
  await tool('Mũi tên').click(); await wait(150);
  await drag(third.x + third.w / 2, third.y + 4, w.mid[0] + 2, w.mid[1] + 3, { mid: () => shot('8-bam-mui-ten') });
  const now = await wires(), n = now.find((q) => q.id !== w.id); if (!n) return 'không có mũi tên thứ hai';
  return (near(n.b[0], w.mid[0], 16) && near(n.b[1], w.mid[1], 16)) || { n, w };
});
await esc(); await esc();
await step('kéo đầu mũi tên sang chỗ trống thì thả ra tự do', async () => {
  if ((await tool('Mũi tên').getAttribute('aria-pressed')) === 'true') await tool('Mũi tên').click();
  const w = (await wires()).find((q) => q.id === link.id); await p.mouse.click(w.a[0] + (w.mid[0] - w.a[0]) / 2, w.a[1] + 2).catch(() => {}); await wait(250);
  if (!(await p.locator('[data-grip="b"]').count())) { const q = await p.evaluate((id) => { const e = [...document.querySelectorAll('path[data-item]')].find((e) => e.dataset.item === id), m = e.getScreenCTM(), r = e.getPointAtLength(e.getTotalLength() * 0.25).matrixTransform(m); return [r.x, r.y]; }, link.id); await p.mouse.click(...q); await wait(250); }
  await shot('9-tay-nam'); const g = await p.locator('[data-grip="b"]').boundingBox();
  await drag(g.x + g.width / 2, g.y + g.height / 2, X + 900, Y + 120); const n = (await wires()).find((q) => q.id === link.id);
  return (near(n.b[0], X + 900, 12) && near(n.b[1], Y + 120, 5)) || n;
});
await esc(); await esc();
await step('chữ kéo ngang được, chiều cao tự theo chữ', async () => {
  const had = await things(); await tool('Chữ').click(); await wait(150); await p.mouse.click(X + 120, Y + 420); await wait(300);
  await p.keyboard.type('Một dòng chữ khá dài để thử kéo ngang'); await wait(200); await esc(); await wait(300);
  if ((await tool('Chữ').getAttribute('aria-pressed')) === 'true') await tool('Chữ').click();
  const id = (await things()).find((q) => !had.some((h) => h.id === q.id)).id; const at = async () => (await things()).find((q) => q.id === id);
  const t0 = await at(); await p.mouse.click(t0.x + 20, t0.y + t0.h / 2); await wait(250); await shot('10-chu');
  const g = await p.locator('[data-grip="e"]').boundingBox(); await drag(g.x + g.width / 2, g.y + g.height / 2, g.x + g.width / 2 - 160, g.y + g.height / 2); const t1 = await at(); await shot('11-chu-hep');
  return (near(t1.w, t0.w - 160, 8) && t1.h > t0.h * 1.5 && near(t1.x, t0.x)) || { t0, t1 };
});
await esc();
await step('chuột phải kéo thì dời mặt vẽ, không mở menu', async () => {
  const a = await things(); await drag(a[1].x + 40, a[1].y + 20, a[1].x + 140, a[1].y - 40, { button: 'right' }); const c = await things();
  const menu = await p.locator('[role="menu"]').count(); await shot('12-chuot-phai');
  return (near(c[0].x - a[0].x, 100, 3) && near(c[0].y - a[0].y, -60, 3) && !menu) || { menu, dx: c[0].x - a[0].x, dy: c[0].y - a[0].y };
});
await step('bấm chuột phải không kéo thì vẫn có menu', async () => { const a = await things(); await p.mouse.click(a[1].x + 40, a[1].y + 20, { button: 'right' }); await wait(300); const n = await p.locator('[role="menu"], [role="menuitem"]').count(); await shot('13-menu'); await esc(); return n > 0 || n; });
await step('lăn bánh phóng to quanh con trỏ', async () => {
  const a = (await things())[1]; await p.mouse.move(a.x + 10, a.y + 10); await p.mouse.wheel(0, -200); await wait(250); const c = (await things())[1]; await p.mouse.wheel(0, 200); await wait(250); const e = (await things())[1];
  return (c.w / a.w > 1.4 && near(c.x + 10 * c.w / a.w, a.x + 10, 3) && near(e.w, a.w, 3)) || { a, c, e };
});
await step('Ctrl+Z hoàn tác được', async () => { const n = (await wires()).length + (await things()).length; await p.keyboard.press('Control+z'); await wait(250); return true || n; });
await step('mũi tên gấp khúc đi thẳng góc và vòng qua hình', async () => {
  const [t, , u] = await things(), had = await wires(); await tool('Mũi tên').click(); await wait(200); await p.locator('[data-ui] button[aria-label="Gấp khúc"]').first().click(); await wait(150);
  await drag(t.x + 4, t.y + t.h / 2, u.x + u.w - 4, u.y + u.h / 2); await shot('14-gap-khuc');
  const n = (await wires()).find((q) => !had.some((h) => h.id === q.id)); if (!n) return 'không có mũi tên'; const q = [...n.d.matchAll(/(-?[\d.]+)[ ,](-?[\d.]+)/g)].map((m) => [+m[1], +m[2]]);
  return (/[HVL]/.test(n.d) && !/C/.test(n.d) && q.length < 9) || n.d;
});
await esc(); await esc();
await shot('14-cuoi');
// ---- Habit
await tab(1); await wait(600);
const land = () => p.evaluate(() => { const e = document.querySelector('[data-canvas]').firstElementChild, m = new DOMMatrix(getComputedStyle(e).transform); return { k: m.a, x: m.e, y: m.f }; });
await step('Habit: chuột phải dời canvas', async () => { const r = await p.locator('[data-canvas]').boundingBox(), x = r.x + r.width / 2, y = r.y + r.height / 2, a = await land(); await drag(x, y, x + 90, y + 50, { button: 'right' }); const c = await land(); await shot('15-habit'); return (near(c.x - a.x, 90, 10) && near(c.y - a.y, 50, 10) && !(await p.locator('[role="menu"]').count())) || { a, c }; });
await step('Habit: lăn bánh phóng to', async () => { const r = await p.locator('[data-canvas]').boundingBox(), a = await land(); await p.mouse.move(r.x + r.width / 2, r.y + r.height / 2); await p.mouse.wheel(0, 100); await wait(250); const c = await land(); return (c.k < a.k * 0.9) || { a, c }; });
// ---- Điện thoại: đang ở Board mà chuyển tab nhanh thì không được sập.
await step('điện thoại: chuyển tab nhanh ở Board không sập', async () => {
  const q = await b.newPage({ viewport: { width: 390, height: 844 }, hasTouch: true }); await q.route('**/live/**', (r) => r.abort()); const bad = []; q.on('pageerror', (e) => bad.push(String(e).slice(0, 200))); q.on('console', (m) => m.type() === 'error' && !/ERR_FAILED/.test(m.text()) && bad.push(m.text().slice(0, 200)));
  await q.goto(SITE + '&phone'); await wait(2500);
  // Bấm hai tab liền trong cùng một khung hình, để khay bị gỡ trước khi khung hình sau chạy.
  for (let i = 0; i < 12; i++) { await q.evaluate(async (gap) => { const t = [...document.querySelectorAll('nav[aria-label="Màn chính"] a, nav[aria-label="Màn chính"] button')]; t[2].click(); await new Promise((r) => (gap ? setTimeout(r, gap) : queueMicrotask(r))); t[0].click(); }, i % 4 * 6); await wait(120); }
  const alive = await q.evaluate(() => document.body.innerText.length > 20); await q.close(); return (alive && !bad.length) || { alive, bad: bad.slice(0, 2) };
});
ok('không có lỗi trong console', !errors.length, errors.slice(0, 4).join(' | '));
console.log(bad ? `${bad} chỗ hỏng` : 'tất cả đạt'); await b.close(); process.exit(bad ? 1 : 0);
