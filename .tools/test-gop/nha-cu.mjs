// node nha-cu.mjs <exe 0.3.0> <exe mới>: đảo và thú của bản cũ mở bằng bản có nhà. Dữ liệu riêng.
import { app } from '../pw/real.mjs';
import { ROOT } from '../pw/lib.mjs';
import { rm, mkdir, readdir, readFile } from 'node:fs/promises';
import { homedir } from 'node:os';
const [cu, moi] = process.argv.slice(2);
const OUT = `${ROOT}/.tools/tmp/anh-nha`; await mkdir(OUT, { recursive: true });
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;
const ok = (n, y, m = '') => { if (!y) bad++; console.log(y ? 'đạt ' : 'HỎNG', '|', n, y ? '' : JSON.stringify(m)?.slice(0, 500)); };
const until = async (f, ms = 8000) => { for (const e = Date.now() + ms; Date.now() < e; await wait(150)) { const r = await f().catch(() => null); if (r) return r; } return null; };
const call = (p, cmd, args = {}) => p.evaluate(([c, x]) => window.__TAURI__.core.invoke(c, x).then((v) => ({ v }), (e) => ({ e: JSON.stringify(e) })), [cmd, args]);
const local = async (p) => (await call(p, 'open')).v.local;
const turn = async (p, f) => { const l = await local(p); f(l); const r = await call(p, 'set_local', { local: l }); if (r.e) ok('lưu cài đặt', false, r.e); await wait(600); };
const act = async (p, action) => { const r = await call(p, 'act', { action }); if (r.e) ok('gửi lệnh ' + JSON.stringify(action).slice(0, 60), false, r.e); return r.v; };
const text = (p) => p.evaluate(() => document.body.innerText);
const tab = async (p, i) => { await p.locator('nav[aria-label="Màn chính"]').locator('a, button').nth(i).click(); await wait(700); };
const btn = (p, name, exact = true) => p.getByRole('button', { name, exact }).first();
const enter = async (p) => { p.setDefaultTimeout(6000); if (await until(() => p.locator('nav[aria-label="Màn chính"]').isVisible(), 6000)) return; await p.locator('input').first().fill('An'); await p.getByText('Tiếp', { exact: true }).click(); await wait(800); if (!(await p.getByText('Vào BlitzBlitz').count())) await p.getByText('Tiếp', { exact: true }).click(); await p.getByText('Vào BlitzBlitz').click(); await until(() => p.locator('nav[aria-label="Màn chính"]').isVisible(), 10000); };
const run = async (name, port, exe, data, keep, work) => {
  const errs = []; let a;
  try {
    a = await app({ exe, data, port, keep }); const m = await a.page('main'), d = await a.page('desk-0');
    for (const p of [m, d]) { p.on('console', (x) => x.type() === 'error' && errs.push(x.text().slice(0, 300))); p.on('pageerror', (e) => errs.push(String(e).slice(0, 300))); }
    await wait(1200); await enter(m); await work(m, d);
  } catch (e) { ok(name, false, String(e).slice(0, 500)); if (a) for (const p of a.pages()) await p.screenshot({ path: `${OUT}/loi-${port}-${await a.label(p)}.png` }).catch(() => {}); }
  if (a) { await a.close(); ok(`${name}: phần nền không báo lỗi`, !/panick/.test(a.said.join('')), a.said.join('').slice(0, 400)); }
  ok(`${name}: console sạch`, !errs.length, errs.slice(0, 4)); await wait(600);
};
const dir = (n) => `${ROOT}/.tools/tmp/nha-${n}`;
// Mọi con thú trong dữ liệu, ở chỗ nào cũng tìm ra
const pets = async (p) => (await call(p, 'open')).v.stored.filter((x) => x.kind === 'pet').map((x) => ({ ...x.fields, id: x.id })).sort((a, b) => (a.id < b.id ? -1 : 1));
const slim = (l) => l.map((x) => [x.id, x.sp, x.name ?? '', x.hatches ?? null, x.cost ?? 0]);
const data = dir('dao'); let was = [];
const show = (l) => { const w = l.widgets.find((x) => x.kind === 'isle'); w.on = true; w.desk = true; w.at = [60, 40]; for (const x of l.widgets) if (x.kind !== 'isle' && x.desk) x.on = false; };
await run('đảo bản 0.3.0', 9411, cu, data, false, async (m, d) => {
  for (let i = 0; i < 12; i++) { const r = await act(m, { add: { title: `Việc nuôi thú ${i}` } }); const id = r?.reply?.made?.[0] ?? r?.made?.[0]; if (id) await act(m, { done: { id, on: null } }); }
  await act(m, { isle: { start: { sp: 'rua-reu' } } }); await turn(m, show); await wait(1200); was = await pets(m); ok('có thú trong bản cũ', was.length >= 2, was);
  await act(m, { save: [{ kind: 'pet', body: { ...was.find((x) => x.sp === 'rua-reu'), name: 'Mít' } }] }); const baby = was.find((x) => x.sp === 'rua-reu'), egg = was.find((x) => x.sp !== 'rua-reu'); await act(m, { isle: { feed: { pet: baby.id } } }); await act(m, { isle: { buy: { item: 'bui-co' } } }); if (egg) await act(m, { isle: { nest: { pet: egg.id } } });
  await wait(1200); was = await pets(m); await d.screenshot({ path: `${OUT}/cu.png` });
});
await run('đảo cũ mở bằng bản mới', 9412, moi, data, true, async (m, d) => {
  await wait(1500); const now = await pets(m); ok('thú và trứng còn nguyên', JSON.stringify(slim(now)) === JSON.stringify(slim(was)), { was: slim(was), now: slim(now) }); await d.screenshot({ path: `${OUT}/moi-1.png` });
  const house = d.locator('[role=group][aria-label^="Nhà của"]').first(); ok('mở ra là vào nhà', await until(() => house.isVisible()), (await text(d)).slice(0, 400)); const box = await house.boundingBox(); ok('nhà không tràn màn hình', box && box.y + box.height <= (await d.evaluate(() => innerHeight)), box);
  const nav = d.locator('nav[aria-label="Các phòng"]').first().locator('button'); const n = await nav.count(); ok('đủ nút phòng', n === 5, n);
  for (const i of [1, 2, 3, 0]) { await nav.nth(i).click(); await wait(900); await d.screenshot({ path: `${OUT}/moi-phong-${i}.png` }); }
  const baby = was.find((x) => x.sp === 'rua-reu'); await act(m, { isle: { feed: { pet: baby.id, food: 'com-nam' } } }); await act(m, { isle: { care: { act: 'wash', item: '', n: 100 } } }); await wait(1500); await d.screenshot({ path: `${OUT}/moi-cham.png` });
  await d.getByRole('button', { name: 'Cuốn sổ', exact: true }).first().click(); await wait(800); await d.screenshot({ path: `${OUT}/moi-so.png` }); await d.keyboard.press('Escape'); await wait(500); if (await nav.count()) { await nav.nth(4).click(); await wait(1200); await d.screenshot({ path: `${OUT}/moi-dao.png` }); }
});
await run('đảo: tắt mở lại', 9413, moi, data, true, async (m, d) => { ok('thú vẫn còn', JSON.stringify(slim(await pets(m))) === JSON.stringify(slim(was))); ok('nhà vẫn mở', await until(() => d.locator('[role=group][aria-label^="Nhà của"]').first().isVisible())); });
await run('lỡ mở lại bằng 0.3.0', 9414, cu, data, true, async (m) => { ok('bản cũ vẫn thấy thú', JSON.stringify(slim(await pets(m))) === JSON.stringify(slim(was))); });
await rm(data, { recursive: true, force: true }).catch(() => {});
console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0);
