// node chuyen-dong-bam.mjs: bấm, gõ, kéo, cuộn, chuột phải ngay lúc cảnh đổi màn đang chạy, trên ui/dist-demo.
import { serve, open, ROOT } from '../pw/lib.mjs'; import { mkdirSync } from 'node:fs';
const site = await serve(`${ROOT}/ui/dist-demo`), b = await open(), OUT = `${ROOT}/.tools/tmp`; mkdirSync(OUT, { recursive: true }); let bad = 0;
const run = async (name, q, opt, work) => {
  const { fresh, ...look } = opt, c = await b.newContext({ locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh', ...look }), p = await c.newPage(), out = [], errs = []; p.setDefaultTimeout(5000); const w = (n) => p.waitForTimeout(n);
  const ok = (n, y, m = '') => { if (!y) bad++; out.push(`${y ? 'đạt ' : 'HỎNG'} | ${name}: ${n}${y ? '' : ` ${JSON.stringify(m)}`}`); };
  p.on('console', (m) => m.type() === 'error' && !m.location().url.startsWith('look:') && errs.push(m.text().slice(0, 300))); p.on('pageerror', (e) => errs.push(String(e).slice(0, 300)));
  if (!opt.fresh) await p.addInitScript(() => localStorage.setItem('blitz.invited', new Date().toLocaleDateString('sv-SE', { timeZone: 'Asia/Ho_Chi_Minh' }))); await p.goto(`http://127.0.0.1:${site.port}/?${q}`); await w(1800);
  const mid = async (l) => { const r = await l.boundingBox(); if (!r) throw new Error('không thấy ' + l); return [r.x + r.width / 2, r.y + r.height / 2]; };
  const nav = p.locator('nav[data-nav]').first().locator('a, button'), spots = []; await nav.nth(4).waitFor(); for (let i = 0; i < await nav.count(); i++) spots.push(await mid(nav.nth(i)));
  try { await work({ p, w, ok, mid, spots, hit: (at) => p.mouse.click(...at), c }); } catch (e) { ok('chạy hết', false, String(e).slice(0, 300)); await p.screenshot({ path: `${OUT}/bam-${name}-loi.png` }).catch(() => {}); }
  ok('console sạch', !errs.length, errs.slice(0, 4)); await c.close(); return out;
};
const PC = { viewport: { width: 1360, height: 860 } }, DT = { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true };
const all = await Promise.all([
  run('nut-bat-tat', 'sample', PC, async ({ p, w, ok, mid, spots, hit }) => {
    const sw = p.getByRole('switch').first(); await hit(spots[4]); await w(900); const at = await mid(sw), is = () => sw.getAttribute('aria-checked');
    for (const gap of [10, 40, 120]) { const was = await is(); await hit(spots[0]); await w(900); await hit(spots[4]); await w(gap); await hit(at); await w(1100); ok(`bấm sau ${gap}ms: đổi đúng một lần`, (await is()) !== was, was); } }),
  run('o-chu', 'sample', PC, async ({ p, w, ok, mid, spots, hit }) => {
    const box = p.getByLabel('Add task', { exact: true }).last(), at = await mid(box); for (const gap of [10, 60]) { await hit(spots[1]); await w(900); await hit(spots[0]); await w(gap); await hit(at); await w(350); await p.keyboard.type(`gõ ${gap}`); await w(300); const got = await p.evaluate(() => document.activeElement?.value ?? null); ok(`gõ vào ô sau ${gap}ms`, got?.endsWith(`gõ ${gap}`), got); await p.keyboard.press('Control+A'); await p.keyboard.press('Delete'); await p.keyboard.press('Escape'); await w(300); } }),
  run('keo', 'sample', PC, async ({ p, w, ok, mid, hit }) => {
    const go = async (t) => mid(p.getByText(t, { exact: true }).first()); const today = await go('Hôm nay'), inbox = await go('Inbox'); const row = p.locator('[data-task]', { hasText: 'Hỏi giá in sticker' }).first(), from = await mid(row), to = await mid(p.locator('[data-task]', { hasText: 'Họp quán đầu tiên' }).first());
    await hit(today); await w(900); await hit(inbox); await w(40); await p.mouse.move(...from); await p.mouse.down(); await w(450); await p.mouse.move(from[0] + 30, from[1] - 10, { steps: 4 }); await p.mouse.move(...to, { steps: 12 }); await w(200); await p.screenshot({ path: `${OUT}/bam-keo.png` }); await p.mouse.up(); await w(1200); const now = await mid(row); await p.screenshot({ path: `${OUT}/bam-keo-xong.png` });
    ok('kéo ngay sau khi đổi thư mục: rơi sang cột mới', Math.abs(now[0] - to[0]) < 60, { from, to, now }); const other = p.locator('[data-task]', { hasText: 'Gửi ảnh cho Linh' }).first(), o = await mid(other); await p.mouse.move(700, 400, { steps: 5 }); await w(200); ok('không kẹt trạng thái đang kéo', Math.abs((await mid(row))[0] - now[0]) < 3 && Math.abs((await mid(other))[0] - o[0]) < 3); }),
  run('chuot-phai', 'sample', PC, async ({ p, w, ok, mid, hit }) => {
    const go = async (t) => mid(p.getByText(t, { exact: true }).first()); const today = await go('Hôm nay'), inbox = await go('Inbox'), at = await mid(p.locator('[data-task]', { hasText: 'Hỏi giá in sticker' }).first()); const menu = () => p.locator('[role=menu]').count();
    await p.mouse.click(...at, { button: 'right' }); await w(500); const calm = await menu(); await p.keyboard.press('Escape'); await w(500); await hit(today); await w(900); await hit(inbox); await w(40); await p.mouse.click(...at, { button: 'right' }); await w(700); const got = await menu(); ok('chuột phải lúc đổi thư mục giống lúc đứng yên', got === calm, { calm, got }); await p.screenshot({ path: `${OUT}/bam-chuot-phai.png` }); }),
  run('dien-thoai', 'sample&phone', DT, async ({ p, w, ok, spots, c }) => {
    const tap = (at) => p.touchscreen.tap(...at), body = () => p.evaluate(() => { const c = document.body.cloneNode(true); c.querySelectorAll('nav,script,style').forEach((e) => e.remove()); return c.textContent.replace(/\d+/g, '').slice(0, 120); }), see = []; for (const s of spots.slice(0, 4)) { await tap(s); await w(900); see.push(await body()); }
    for (const gap of [15, 60, 130]) for (const last of [0, 2]) { for (const i of [1, 3, 0, 2, last]) { await tap(spots[i]); await w(gap); } await w(1300); ok(`chạm nhanh cách ${gap}ms, dừng đúng màn ${last}`, (await body()) === see[last], (await body()).slice(0, 60)); }
    const cdp = await c.newCDPSession(p), touch = (type, y) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: y ? [{ x: 195, y }] : [] }), top = () => p.evaluate(() => Math.max(...[...document.querySelectorAll('*')].map((e) => e.scrollTop)));
    await tap(spots[1]); await w(900); await tap(spots[0]); await w(30); const was = await top(); await touch('touchStart', 600); for (let y = 580; y >= 260; y -= 20) { await touch('touchMove', y); await w(12); } await touch('touchEnd'); await w(700); ok('vuốt cuộn ngay sau khi đổi màn', (await top()) > was + 100, [was, await top()]); }),
  // Lời mời chọn việc hôm nay: không đóng khung chat đang mở, chat đóng rồi thì mới mời, mỗi ngày một lần.
  run('moi-luc-chat', 'sample', { ...PC, fresh: true }, async ({ p, w, ok }) => {
    const chat = p.getByRole('dialog', { name: 'Hỏi Zét' }), ask = p.getByText('Chọn việc hôm nay?'), day = () => p.evaluate(() => localStorage.getItem('blitz.invited'));
    await p.getByLabel('Mở Zét').first().click(); await w(400); ok('mở chat trước khi có lời mời', (await chat.count()) > 0 && !(await ask.count())); await w(6000); ok('chat không tự đóng', (await chat.count()) > 0); ok('chưa tính là đã mời', !(await day()), await day());
    await chat.getByRole('button', { name: 'Đóng chat' }).first().click(); // Zét có thể hỏi câu khác trước: khi đó lời mời đợi câu đó xong, nên trả lời "Để sau" rồi đợi tiếp.
    const no = p.getByRole('button', { name: /^(Để sau|Bỏ qua|Thôi|Không)$/ }); let other = '';
    for (const end = Date.now() + 135000; Date.now() < end && !(await ask.count()); await w(500)) if (await no.count()) { if (await ask.count()) break; other = await p.evaluate(() => document.querySelector('.bz-bubble, [data-bubble]')?.innerText ?? document.body.innerText.slice(-260)); await p.screenshot({ path: `${OUT}/bam-cau-khac.png` }); await no.first().click(); }
    console.log('câu hỏi khác chen trước:', JSON.stringify(other)); await p.screenshot({ path: `${OUT}/bam-moi.png` }); ok('đóng chat rồi thì có lời mời', (await ask.count()) > 0); ok('lúc đó mới ghi ngày', !!(await day())); }),
  run('moi-binh-thuong', 'sample', { ...PC, fresh: true }, async ({ p, w, ok }) => {
    const ask = p.getByText('Chọn việc hôm nay?'); await ask.first().waitFor({ timeout: 20000 }).catch(() => {}); ok('mở app để yên thì mời', (await ask.count()) > 0); await p.reload(); await w(7000); ok('mở lại trong ngày thì không mời nữa', !(await ask.count())); }),
]);
console.log(all.flat().join('\n')); console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); await b.close(); site.close(); process.exit(bad ? 1 : 0);
