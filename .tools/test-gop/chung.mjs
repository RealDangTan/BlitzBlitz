// Phần dùng chung của các bài thử trên app Windows thật.
import { app } from '../pw/real.mjs';
import { ROOT } from '../pw/lib.mjs';
export const wait = (ms) => new Promise((r) => setTimeout(r, ms));
export const until = async (f, ms = 8000) => { for (const e = Date.now() + ms; Date.now() < e; await wait(120)) { const r = await f().catch(() => null); if (r) return r; } return null; };
let bad = 0;
export const ok = (n, y, m = '') => { if (!y) bad++; console.log(y ? 'đạt ' : 'HỎNG', '|', n, '|', (typeof m === 'string' ? m : JSON.stringify(m) ?? '').slice(0, 500)); };
export const end = () => { console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0); };
export const part = async (n, f) => { console.log(`\n== ${n}`); try { await f(); } catch (e) { ok(n, false, String(e)); } };
export const call = (p, cmd, args = {}) => p.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a).catch((e) => { throw new Error(JSON.stringify(e)); }), [cmd, args]);
export const act = (p, action) => call(p, 'act', { action });
export const local = async (p) => (await call(p, 'open')).local;
export const turn = async (p, f) => { const l = await local(p); f(l); await call(p, 'set_local', { local: l }); await wait(700); };
export const text = (p) => p.evaluate(() => document.body.innerText);
export const stored = async (p, kind) => (await call(p, 'open')).stored.filter((s) => s.kind === kind);
export const tab = async (p, i) => { await p.locator('nav[aria-label="Màn chính"]').locator('a, button').nth(i).click(); await wait(800); };
export const day = (n = 0) => { const d = new Date(Date.now() + n * 864e5), t = (x) => String(x).padStart(2, '0'); return `${d.getFullYear()}-${t(d.getMonth() + 1)}-${t(d.getDate())}`; };
/** Mở app, qua màn chào nếu có. */
export async function start(o) {
  const a = await app(o), m = await a.page('main'); m.setDefaultTimeout(6000); a.errs = [];
  m.on('console', (x) => x.type() === 'error' && a.errs.push(x.text().slice(0, 300))); m.on('pageerror', (e) => a.errs.push(String(e).slice(0, 300)));
  await wait(1500); const nav = m.locator('nav[aria-label="Màn chính"]');
  if (!(await until(() => nav.isVisible(), 5000))) { await m.locator('input').first().fill('An'); await m.getByText('Tiếp', { exact: true }).click(); await wait(800); if (!(await m.getByText('Vào BlitzBlitz').count())) await m.getByText('Tiếp', { exact: true }).click(); await m.getByText('Vào BlitzBlitz').click(); await until(() => nav.isVisible(), 10000); }
  a.m = m; a.shot = (n, p = m) => p.screenshot({ path: `${ROOT}/.tools/tmp/${n}.png` }).catch(() => {});
  a.done = async (n) => { await a.close(); ok(`${n}: phần nền không báo lỗi`, !/panick/.test(a.said.join('')), a.said.join('').slice(0, 400)); ok(`${n}: console sạch`, !a.errs.length, a.errs.slice(0, 4)); await wait(700); };
  return a;
}
