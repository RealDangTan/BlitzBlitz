// node moi-1-1.mjs: khung chat có nút micro và Tracing trên điện thoại, góc Zét trên Board của tablet, trên ui/dist-demo. Ảnh ở .tools/tmp/m11-*.png.
import { serve, open, ROOT } from '../pw/lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`), browser = await open(), wait = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0;
/** Nút nào tràn ra ngoài màn, hay hai nút đè lên nhau. */
const clash = (p, root) => p.evaluate((root) => { const b = [...document.querySelectorAll(`${root} button, ${root} textarea`)].map((e) => [e.getAttribute('aria-label') || e.innerText.slice(0, 20), e.getBoundingClientRect(), e]).filter(([, r]) => r.width && r.height); const out = [];
  b.forEach(([n, r, e], i) => { if (r.left < -1 || r.right > innerWidth + 1) out.push(`${n} tràn`); for (const [m, q, f] of b.slice(i + 1)) if (!e.contains(f) && !f.contains(e) && Math.min(r.right, q.right) - Math.max(r.left, q.left) > 3 && Math.min(r.bottom, q.bottom) - Math.max(r.top, q.top) > 3) out.push(`${n} đè ${m}`); }); return out; }, root);
const visit = async (name, query, viewport, steps, dark) => {
  const c = await browser.newContext({ viewport, hasTouch: true, isMobile: true, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh', colorScheme: dark ? 'dark' : 'light' }), p = await c.newPage(), errs = []; p.setDefaultTimeout(5000);
  p.on('console', (m) => m.type() === 'error' && errs.push(m.text().slice(0, 300))); p.on('pageerror', (e) => errs.push(String(e).slice(0, 300)));
  const must = (y, w) => { if (!y) errs.push(w); }, shot = (s) => p.screenshot({ path: `${ROOT}/.tools/tmp/m11-${name}-${s}.png` });
  try { await p.goto(`http://127.0.0.1:${site.port}/?${query}`); await p.waitForSelector('[data-screen]', { timeout: 20000, state: 'attached' }); await wait(900); await steps(p, must, shot); } catch (e) { errs.push(String(e).slice(0, 400)); await shot('hong').catch(() => {}); }
  bad += errs.length; console.log(errs.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errs)].join('\n   ')); await c.close();
};
const chat = async (p, must, shot) => {
  await p.getByLabel('Mở Zét').first().click(); await wait(900); const d = p.getByRole('dialog', { name: 'Hỏi Zét' }).first(); must(await d.isVisible(), 'mở được khung chat'); await shot('chat');
  const names = await d.locator('button').evaluateAll((l) => l.map((e) => e.getAttribute('aria-label') || e.innerText)); must(names.some((n) => /Nói|micro/i.test(n)), `có nút micro: ${names}`); must(names.some((n) => /Tracing/.test(n)), `có nút Tracing: ${names}`);
  await d.locator('textarea, input').first().fill('Một câu khá dài để xem ô gõ còn đủ chỗ cho chữ bên cạnh nút micro và nút gửi hay không'); await wait(400); const o = await clash(p, '[role="dialog"]'); must(!o.length, `${o}`); await shot('go');
};
const board = async (p, must, shot) => {
  const i = await p.locator('nav[aria-label="Màn chính"]').locator('a, button').evaluateAll((l) => l.findIndex((e) => /board/i.test((e.getAttribute('aria-label') ?? '') + e.textContent)));
  await p.locator('nav[aria-label="Màn chính"]').locator('a, button').nth(i).tap(); await wait(1500); await shot('board'); const z = p.getByLabel('Mở Zét').first(); must(await z.isVisible(), 'có Zét ở góc Board');
  const on = await z.evaluate((e) => { const r = e.getBoundingClientRect(); return [...document.querySelectorAll('button')].filter((b) => b !== e && !b.contains(e) && !e.contains(b)).filter((b) => { const q = b.getBoundingClientRect(); return q.width && getComputedStyle(b).visibility !== 'hidden' && Math.min(r.right, q.right) - Math.max(r.left, q.left) > 4 && Math.min(r.bottom, q.bottom) - Math.max(r.top, q.top) > 4; }).map((b) => b.getAttribute('aria-label') || b.innerText); }); must(!on.length, `Zét đè lên ${on}`);
  await z.tap(); await wait(900); await shot('board-chat');
};
await Promise.all([visit('360', 'sample&phone', { width: 360, height: 780 }, chat), visit('360-toi', 'sample&phone', { width: 360, height: 640 }, chat, true), visit('tablet', 'sample&tablet', { width: 1280, height: 800 }, board), visit('tablet-nho', 'sample&tablet', { width: 1024, height: 640 }, board)]);
console.log(bad ? `${bad} hỏng` : 'mọi thứ đạt'); await browser.close(); site.close();
