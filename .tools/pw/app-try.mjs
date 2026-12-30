// Đi qua cả app trong trình duyệt (ui/dist-demo). node app-try.mjs → ảnh ở .tools/tmp/app-*.png, lỗi in ra.
import { serve, open, ROOT } from './lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`);
const browser = await open();
const url = (q) => `http://127.0.0.1:${site.port}/?${q}`;
let bad = 0;
async function visit(name, query, size, touch, steps) {
  const ctx = await browser.newContext({ viewport: size, deviceScaleFactor: 1.5, hasTouch: touch, isMobile: touch, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh' });
  const p = await ctx.newPage();
  p.setDefaultTimeout(6000);
  const errors = [];
  p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 600)));
  p.on('pageerror', (e) => errors.push(String(e).slice(0, 600)));
  await p.goto(url(query));
  await p.waitForFunction(() => document.body.children.length > 0, null, { timeout: 15000 }).catch(() => errors.push('trang trống'));
  await p.waitForTimeout(700);
  try { await steps(p, (s) => p.screenshot({ path: `${ROOT}/.tools/tmp/app-${name}-${s}.png` })); } catch (e) { errors.push(`bước hỏng: ${String(e).slice(0, 400)}`); }
  const wide = await p.evaluate(() => [document.documentElement.scrollWidth - innerWidth, document.documentElement.scrollHeight - innerHeight]);
  if (wide[0] > 0 || wide[1] > 0) errors.push(`tràn trang ${wide}`);
  bad += errors.length;
  console.log(errors.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errors)].join('\n   '));
  await ctx.close();
}
const TABS = ['tasks', 'board', 'habit', 'profile', 'settings'];
const WORD = { profile: /profile/i, tasks: /tasks/i, board: /board/i, habit: /habit/i };
const go = async (p, id) => {
  const items = p.locator('nav[aria-label="Màn chính"]').locator('a, button');
  const all = await items.evaluateAll((els) => els.map((e) => `${e.getAttribute('aria-label') ?? ''} ${e.textContent}`));
  const i = WORD[id] ? all.findIndex((t) => WORD[id].test(t)) : all.length - 1;
  if (i < 0) throw new Error(`không thấy mục ${id} trong ${JSON.stringify(all)}`);
  await items.nth(i).click();
  await p.waitForTimeout(700);
};
const tour = async (p, shot) => { for (const id of TABS) { await go(p, id); await shot(id); } };
await Promise.all([
  visit('may', 'sample', { width: 1280, height: 690 }, false, tour),
  visit('dt', 'sample&phone', { width: 390, height: 844 }, true, tour),
  visit('dau', '', { width: 1280, height: 690 }, false, async (p, shot) => { await shot('1'); }),
  visit('desk', 'sample&desk', { width: 1280, height: 720 }, false, async (p, shot) => { await shot('1'); }),
]);
await browser.close();
site.close();
console.log(bad ? `${bad} lỗi` : 'sạch');
