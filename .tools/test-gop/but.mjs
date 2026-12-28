// node but.mjs: chống lòng bàn tay khi vẽ bằng bút ở Board, trên ui/dist-demo. Bút và ngón tay giả qua CDP, chạm được
// cùng lúc. Ảnh ở .tools/tmp/but-*.png.
import { serve, open, ROOT } from '../pw/lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`), browser = await open();
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;
const run = async (name, size, query, steps, local = null) => {
  const ctx = await browser.newContext({ viewport: size, hasTouch: true, isMobile: true, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh' });
  const p = await ctx.newPage(), cdp = await ctx.newCDPSession(p), out = []; p.setDefaultTimeout(6000);
  const ok = (n, y, m = '') => { if (!y) bad++; out.push(`${y ? 'ĐẠT ' : 'HỎNG'} | ${name}: ${n}${y ? '' : ' ' + JSON.stringify(m)}`); };
  p.on('pageerror', (e) => ok('lỗi trang', false, String(e).slice(0, 300))); p.on('console', (m) => m.type() === 'error' && ok('lỗi console', false, m.text().slice(0, 300)));
  const shot = (s) => p.screenshot({ path: `${ROOT}/.tools/tmp/but-${name}-${s}.png` });
  const pen = (type, x, y, held = true) => cdp.send('Input.dispatchMouseEvent', { type, x, y, pointerType: 'pen', button: type === 'mouseMoved' && !held ? 'none' : 'left', buttons: type === 'mouseReleased' || !held ? 0 : 1, clickCount: type === 'mouseMoved' ? 0 : 1, force: 0.5 });
  const touch = (type, ...pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y], id) => ({ x, y, id })) });
  const t = {
    p, ok, shot, pen, touch,
    strokes: async () => { await wait(1700); return p.locator('div[data-item] svg[aria-hidden] path + path').evaluateAll((l) => l.map((e) => e.getTotalLength())); }, // nét vừa viết nghỉ 1,5 giây mới thành món trên board
    notes: () => p.locator('div[data-item]').count(),
    eye: () => p.evaluate(() => document.querySelector('[data-busy]').firstElementChild.style.cssText),
    only: () => p.getByRole('button', { name: 'Chỉ vẽ bằng bút' }).first(),
    lit: async () => (await t.only().getAttribute('aria-pressed')) === 'true',
    penLine: async (x0, y0, x1, y1, mid) => { await pen('mousePressed', x0, y0); for (let i = 1; i <= 10; i++) { await pen('mouseMoved', x0 + (x1 - x0) * i / 10, y0 + (y1 - y0) * i / 10); if (i === 5 && mid) await mid(); await wait(16); } await pen('mouseReleased', x1, y1); await wait(350); },
    fingerLine: async (x0, y0, x1, y1) => { await touch('touchStart', [x0, y0]); for (let i = 1; i <= 8; i++) { await touch('touchMove', [x0 + (x1 - x0) * i / 8, y0 + (y1 - y0) * i / 8]); await wait(16); } await touch('touchEnd'); await wait(350); },
    tool: async (n) => { await p.locator('[role="toolbar"][aria-label="Công cụ vẽ"] button', { hasText: n }).first().tap(); await wait(400); },
    board: async () => { await p.locator('nav[aria-label="Màn chính"]').locator('a, button').nth(2).tap(); await wait(900); await shot('vao'); const add = p.getByText('Board mới', { exact: true }).first(); if (!(await add.isVisible().catch(() => false))) { await p.touchscreen.tap(26, 27); await wait(600); } await add.tap(); await wait(1000); if (await p.locator('input[aria-label="Tên board"]').count()) { await p.keyboard.type('Thử bút'); await p.keyboard.press('Enter'); await wait(500); } await shot('trong'); },
  };
  try { await p.addInitScript((l) => { if (l) sessionStorage['blitz-local'] ??= JSON.stringify(l); }, local); await p.goto(`http://127.0.0.1:${site.port}/?${query}`); await p.waitForSelector('[data-screen]', { timeout: 20000, state: 'attached' }); await wait(1000); await t.board(); await steps(t); }
  catch (e) { ok('chạy hết các bước', false, String(e).split('\n').slice(0, 4).join(' ').slice(0, 400)); await shot('hong').catch(() => {}); }
  await ctx.close(); console.log(out.join('\n'));
};
const whole = (l, want) => l.length && Math.max(...l) >= want;
const flow = (W, H, x, y) => async (t) => {
  const { ok, shot, touch, pen, p } = t; const L = 120;
  await t.tool('Bút'); await shot('cam-but');
  const box = await t.only().boundingBox(); ok('nút Chỉ vẽ bằng bút nằm gọn trong màn', box && box.x >= 0 && box.x + box.width <= W, box); ok('chưa gặp bút thì chưa bật', !(await t.lit()));
  await t.fingerLine(x, y, x + L, y + 20); let n = (await t.strokes()).length; ok('chưa gặp bút: ngón tay vẽ được', n === 1, n);
  await t.penLine(x, y + 40, x + L, y + 60); await shot('gap-but'); n = (await t.strokes()).length; ok('nét đầu của bút được giữ', n === 2, n); ok('gặp bút thì tự bật', await t.lit()); ok('có câu báo', await p.getByText('Giờ chỉ bút mới vẽ').first().isVisible());
  await wait(500);
  let e = await t.eye(); await t.fingerLine(x, y + 80, x + L, y + 100); ok('đang bật: một ngón dời mặt vẽ', (await t.eye()) !== e, e); ok('đang bật: ngón tay không để lại nét', (await t.strokes()).length === 2);
  e = await t.eye(); await touch('touchStart', [x + 30, y + 60]); await touch('touchStart', [x + 30, y + 60], [x + 80, y + 60]); for (let i = 1; i <= 8; i++) { await touch('touchMove', [x + 30 - 3 * i, y + 60], [x + 80 + 3 * i, y + 60]); await wait(16); } await touch('touchEnd'); await wait(400);
  const z = (s) => +(s.match(/scale\(([\d.]+)/)?.[1] ?? s.match(/zoom:\s*([\d.]+)/)?.[1] ?? 0); ok('hai ngón phóng to', z(await t.eye()) > z(e), [e, await t.eye()]); ok('hai ngón không để lại nét', (await t.strokes()).length === 2);
  // Bút đang vẽ thì lòng bàn tay tì lên, dời đi, rồi nhấc: nét vẫn liền, mặt vẽ đứng yên.
  e = await t.eye(); await t.penLine(x, y, x + L, y, async () => { await touch('touchStart', [x + 60, y + 90]); await touch('touchMove', [x + 80, y + 110]); await wait(650); await touch('touchEnd'); });
  let s = await t.strokes(); ok('tay tì lúc bút vẽ: thêm đúng một nét', s.length === 3, s.length); ok('mặt vẽ đứng yên', (await t.eye()) === e, [e, await t.eye()]); ok('không mở menu', !(await p.locator('[role="menu"]').count()));
  ok('nét không đứt', whole(s.slice(-1), L * 100 / Math.max(z(e) * (z(e) < 10 ? 100 : 1), 1) * 0.8), [s, e]);
  // Bàn tay tì đúng vào khay công cụ.
  await wait(500); const note = await p.locator('[role="toolbar"][aria-label="Công cụ vẽ"] button', { hasText: 'Ghi chú' }).first().boundingBox();
  await t.penLine(x, y + 30, x + L, y + 30, async () => { await touch('touchStart', [note.x + note.width / 2, note.y + note.height / 2]); await wait(60); await touch('touchEnd'); });
  ok('tay tì lên khay không đổi công cụ', (await t.strokes()).length === 4); await wait(500); await t.penLine(x, y + 50, x + L, y + 50); ok('vẫn đang cầm Bút', (await t.strokes()).length === 5);
  // Tay chạm trước, bút tới sau.
  await wait(500); await touch('touchStart', [x + 100, y + 120]); await touch('touchMove', [x + 104, y + 124]); await wait(80); e = await t.eye(); await t.penLine(x, y + 70, x + L, y + 70, async () => touch('touchMove', [x + 40, y + 150])); ok('bút giành chỗ: mặt vẽ thôi dời', (await t.eye()) === e, [e, await t.eye()]); await touch('touchEnd'); await wait(200); ok('bút giành chỗ: có nét', (await t.strokes()).length === 6, (await t.strokes()).length);
  // Nét thẳng tuyệt đối và chấm nhỏ phải thấy được trên màn, không chỉ có trong trang: svg cao 0 thì trình duyệt không vẽ.
  const seen = async () => { await wait(1700); return p.locator('div[data-item] svg[aria-hidden]').evaluateAll((l) => l.filter((e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0; }).length); };
  ok('nét ngang thẳng vẫn hiện', (await seen()) === 6, await seen()); await wait(400);
  await t.penLine(x + 20, y - 20, x + 20, y + 10); ok('nét dọc thẳng vẫn hiện', (await seen()) === 7, await seen());
  await pen('mousePressed', x + 50, y - 20); await wait(40); await pen('mouseReleased', x + 50, y - 20); await wait(400); ok('chấm một cái bằng bút thì có dấu chấm', (await seen()) === 8, await seen());
  await shot('sau'); await wait(400); e = await t.eye(); await t.fingerLine(x, y + 80, x + 60, y + 100); ok('nhấc bút rồi thì ngón tay dùng được', (await t.eye()) !== e);
  await t.tool('Ghi chú'); n = await t.notes(); await p.touchscreen.tap(x + 60, y + 130); await wait(600); ok('chạm một cái vẫn đặt được Ghi chú', (await t.notes()) === n + 1, [n, await t.notes()]); await shot('ghi-chu');
};
const off = async (t) => { const { ok } = t; await t.tool('Bút'); ok('đã tắt thì vẫn tắt', !(await t.lit())); await t.penLine(90, 260, 210, 280); ok('bút không tự bật lại', !(await t.lit())); await wait(500); await t.fingerLine(90, 320, 210, 340); ok('đã tắt: cả bút lẫn ngón tay đều vẽ', (await t.strokes()).length === 2); await t.only().tap(); await wait(300); ok('bấm nút thì bật', await t.lit()); await t.only().tap(); await wait(300); ok('bấm nữa thì tắt', !(await t.lit()));
  // Chấm bằng ngón tay, zoom hai ngón, hai chấm liền trên ghi chú, tẩy một chấm.
  const { p, touch, pen, shot } = t, n = async () => (await t.strokes()).length; let c = await n();
  await touch('touchStart', [120, 200]); await wait(40); await touch('touchEnd'); await wait(500); ok('ngón tay chấm một cái thì có dấu chấm', (await n()) === c + 1, [c, await n()]); c = await n();
  await touch('touchStart', [150, 300]); await touch('touchStart', [150, 300], [220, 300]); for (let i = 1; i <= 6; i++) { await touch('touchMove', [150 - 3 * i, 300], [220 + 3 * i, 300]); await wait(16); } await touch('touchEnd'); await wait(500); ok('hai ngón phóng to không để lại chấm', (await n()) === c, [c, await n()]);
  await t.tool('Ghi chú'); await p.touchscreen.tap(190, 360); await wait(700); await p.evaluate(() => document.activeElement?.blur()); await p.keyboard.press('Escape'); await wait(700); await t.tool('Bút'); const g = await p.locator('div[data-item][data-hue]').last().boundingBox(); c = await n(); const gx = g.x + g.width / 2, gy = Math.min(g.y + g.height / 2, 400);
  for (const d of [0, 14]) { await pen('mousePressed', gx + d, gy); await wait(30); await pen('mouseReleased', gx + d, gy); await wait(90); } await wait(600); await shot('hai-cham');
  ok('hai chấm liền trên ghi chú: có đủ hai chấm', (await n()) === c + 2, [c, await n()]); ok('hai chấm liền trên ghi chú: không mở ô gõ', !(await p.evaluate(() => /TEXTAREA|INPUT/.test(document.activeElement?.tagName) || document.activeElement?.isContentEditable)));
};
await Promise.all([
  run('dt', { width: 390, height: 844 }, 'sample&phone', flow(390, 844, 90, 240)),
  run('360', { width: 360, height: 740 }, 'sample&phone', flow(360, 740, 80, 220)),
  run('tablet', { width: 1180, height: 820 }, 'sample&tablet', flow(1180, 820, 620, 300)),
  run('tat', { width: 390, height: 844 }, 'sample&phone&keep', off, { pen_only: false }),
]);
console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); await browser.close(); site.close(); process.exit(bad ? 1 : 0);
