// Đếm ngày trong bảng ngày, trên thẻ, lịch, bảng chi tiết, tablet và điện thoại. node count-try.mjs [cảnh...] → ảnh ở .tools/shots.
import { serve, open, ROOT } from './lib.mjs';
import fs from 'fs';
fs.mkdirSync(`${ROOT}/.tools/shots`, { recursive: true });
const site = await serve(`${ROOT}/ui/dist-demo`);
const browser = await open();
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const only = process.argv.slice(2);
export const tab = async (p, i) => { await p.locator('nav[aria-label="Màn chính"]').locator('a, button').nth(i).click(); await wait(500); };
const D = { width: 1280, height: 720 }, W = { width: 1500, height: 860 }, P = { width: 390, height: 844 }, T = { width: 1180, height: 820 };
const { scenes } = await import('./count-scenes.mjs');
for (const [name, query, size, steps] of scenes({ D, W, P, T, wait, tab })) {
  if (only.length && !only.some((o) => name.startsWith(o))) continue;
  const touch = /phone|tablet/.test(query);
  const ctx = await browser.newContext({ viewport: size, hasTouch: touch, isMobile: touch, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh' });
  const p = await ctx.newPage(); p.setDefaultTimeout(5000);
  const bad = [];
  p.on('console', (m) => m.type() === 'error' && bad.push(m.text().slice(0, 400)));
  p.on('pageerror', (e) => bad.push(String(e).slice(0, 400)));
  await p.goto(`http://127.0.0.1:${site.port}/?${query}`);
  await p.waitForFunction(() => document.body.children.length > 0, null, { timeout: 20000 });
  await wait(800);
  const shot = (s, clip) => p.screenshot({ path: `${ROOT}/.tools/shots/${name}-${s}.png`, clip });
  try { await steps(p, shot, (ok, say) => { console.log(ok ? '  ĐẠT ' : '  HỎNG', say); }); } catch (e) { bad.push(`bước hỏng: ${String(e).slice(0, 500)}`); await shot('hong'); }
  console.log(bad.length ? 'LỖI' : 'xong', name, [...new Set(bad)].join('\n   '));
  await ctx.close();
}
await browser.close(); site.close();
