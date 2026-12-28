// node chuyen-dong.mjs: đường ra của hộp nổi, cảnh đổi màn, dòng việc, trên ui/dist-demo. GIAM=1 thì bật giảm chuyển động.
import { serve, open, ROOT } from '../pw/lib.mjs'; import { mkdirSync } from 'node:fs';
const site = await serve(`${ROOT}/ui/dist-demo`), b = await open(), calm = !!process.env.GIAM, OUT = `${ROOT}/.tools/tmp`; mkdirSync(OUT, { recursive: true }); let bad = 0;
const run = async (name, q, opt) => {
  const c = await b.newContext({ locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh', ...opt }), p = await c.newPage(), out = [], errs = []; p.setDefaultTimeout(5000); const w = (n) => p.waitForTimeout(n);
  const ok = (n, y, m = '') => { if (!y) bad++; out.push(`${y ? 'đạt ' : 'HỎNG'} | ${name}: ${n}${y ? '' : ` ${JSON.stringify(m)}`}`); };
  const step = async (n, f) => { try { await f(); } catch (e) { ok(n, false, String(e).slice(0, 300)); await p.screenshot({ path: `${OUT}/cd-${name}-loi-${out.length}.png` }).catch(() => {}); } };
  p.on('console', (m) => m.type() === 'error' && !m.location().url.startsWith('look:') && errs.push(m.text().slice(0, 300))); p.on('pageerror', (e) => errs.push(String(e).slice(0, 300)));
  await p.addInitScript(() => localStorage.setItem('blitz.invited', new Date().toLocaleDateString('sv-SE', { timeZone: 'Asia/Ho_Chi_Minh' }))); await p.goto(`http://127.0.0.1:${site.port}/?${q}`); await p.locator('nav[data-nav] a, nav[data-nav] button').nth(3).waitFor({ timeout: 30000 }); await w(1800);
  // Đếm bản sao trong từng khung hình, vì nó chỉ sống dưới 0,2 giây
  await p.evaluate(() => { window.__cd = { leave: 0, block: 0, way: 0 }; const f = () => { const t = document.querySelectorAll('.bz-leave'); __cd.leave += t.length; for (const e of t) { const r = e.getBoundingClientRect(); if (document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)?.closest('.bz-leave')) __cd.block++; } if (document.documentElement.dataset.way) __cd.way++; requestAnimationFrame(f); }; f(); });
  const take = () => p.evaluate(() => { const r = { ...__cd }; __cd.leave = __cd.block = __cd.way = 0; return r; });
  const rest = async (n) => { const r = await p.evaluate(() => ({ twin: document.querySelectorAll('.bz-leave').length, way: document.documentElement.dataset.way ?? null })); ok(`${n}: không sót bản sao hay data-way`, !r.twin && !r.way, r); };
  const nav = p.locator('nav[data-nav]').first().locator('a, button'), n = await nav.count(), spots = []; for (let i = 0; i < n; i++) { const r = await nav.nth(i).boundingBox(); spots.push([r.x + r.width / 2, r.y + r.height / 2]); }
  const body = () => p.evaluate(() => { const c = document.body.cloneNode(true); c.querySelectorAll('nav,script,style').forEach((e) => e.remove()); return c.textContent.replace(/\d+/g, '').slice(0, 160); });
  const hit = (i) => p.mouse.click(...spots[i]);
  await step('đổi màn', async () => {
    const see = []; for (let i = 0; i < n; i++) { await hit(i); await w(800); see.push(await body()); }
    ok(`đủ màn khác nhau (${n})`, new Set(see).size === n, see.map((s) => s.slice(0, 40))); const r = await take(); ok(calm ? 'giảm chuyển động: đổi màn không có cảnh' : 'đổi màn có cảnh chuyển', calm ? !r.way : r.way > 0, r);
    for (const gap of [15, 60, 130]) for (const last of [0, 2, 3]) { for (const i of [1, 3, 0, 2, last]) { await hit(i); await w(gap); } await w(1000); ok(`bấm nhanh cách ${gap}ms, dừng đúng màn ${last}`, (await body()) === see[last], [(await body()).slice(0, 60), see[last].slice(0, 60)]); }
    await rest('đổi màn'); await take(); });
  await step('bảng chi tiết', async () => {
    await hit(0); await w(800); const t = p.locator('[data-task]').first(); await t.click({ position: { x: 90, y: 12 } }); await w(700); await p.screenshot({ path: `${OUT}/cd-${name}-chi-tiet.png` }); const x = p.getByRole('button', { name: /^(Đóng|Quay lại)/ }).last(); ok('mở được bảng chi tiết', await x.isVisible()); await take(); await x.click(); await w(450); const r = await take();
    ok(calm ? 'giảm chuyển động: đóng ngay' : 'bảng chi tiết có đường ra', calm ? !r.leave : r.leave > 0, r); ok('bản sao không chặn chuột', !r.block, r); await rest('đóng chi tiết');
    await t.click({ position: { x: 90, y: 12 } }); await w(500); await x.click(); await p.waitForTimeout(30); const s = await t.boundingBox(); await p.mouse.click(s.x + 90, s.y + 12); await w(700); ok('đóng rồi mở lại ngay', await x.isVisible()); await x.click(); await w(500); });
  await step('chat Zét', async () => { for (let i = 0; i < 3; i++) { const noi = p.getByRole('button', { name: 'Zét', exact: true }).first(); if (!(await noi.isVisible().catch(() => false))) break; await noi.click(); await w(500); } /* Zét đang hỏi thì cất câu hỏi trước */ await take(); await p.getByLabel('Mở Zét').first().click({ force: true }); await w(700); await p.getByRole('button', { name: 'Đóng chat' }).first().click(); await w(450); const r = await take(); ok(calm ? 'giảm chuyển động: chat đóng ngay' : 'chat có đường ra', calm ? !r.leave : r.leave > 0, r); ok('chat: không chặn chuột', !r.block, r); ok('chat đã đóng', !(await p.getByRole('dialog', { name: 'Hỏi Zét' }).count())); await rest('đóng chat'); });
  await step('dòng việc', async () => {
    const ids = () => p.evaluate(() => [...document.querySelectorAll('[data-task]')].map((e) => e.dataset.task)); const add = p.getByLabel('Add task', { exact: true }).last(); const had = (await ids()).length;
    await add.click(); await w(400); await p.keyboard.type('Dòng thử chuyển động'); await p.keyboard.press('Enter'); await w(700); ok('thêm: có dòng mới', (await p.evaluate(() => document.body.innerText)).includes('Dòng thử chuyển động')); await p.keyboard.press('Escape'); await w(500);
    const all = await ids(); ok('không có dòng trùng', new Set(all).size === all.length, all); const row = p.locator('[data-task]', { hasText: 'Dòng thử chuyển động' }).first(); await row.locator('button').first().click(); await w(1500); await rest('tick xong'); const now = await ids(); ok('tick: không có dòng trùng', new Set(now).size === now.length, [had, now.length]); });
  await step('Cài đặt', async () => { if (n < 5) return; await hit(4); await w(800); await take(); for (const t of ['Nhắc giờ', 'Widget', 'Phím tắt', 'Thùng rác', 'Chung']) { const e = p.getByRole('button', { name: t, exact: true }).first(); if (await e.count()) await e.click(); await w(60); } await w(900); await rest('trang cài đặt'); });
  ok('console sạch', !errs.length, errs.slice(0, 4)); await c.close(); return out;
};
const all = await Promise.all([run('may-tinh', 'sample', { viewport: { width: 1360, height: 860 } }), run('dien-thoai', 'sample&phone', { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true }), run('ban-toi', 'sample', { viewport: { width: 1360, height: 860 }, colorScheme: 'dark' })]);
console.log(all.flat().join('\n')); console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); await b.close(); site.close(); process.exit(bad ? 1 : 0);
