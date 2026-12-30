// node khop-nhac.mjs <exe>: hai app thật ghép với nhau qua server chạy ngay trên máy này. Trả lời lời nhắc ở máy A thì thẻ
// ở máy B phải tự cất, và không gì bị tính hai lần. Hai cặp máy chạy song song, khoảng 2 phút.
import { app } from '../pw/real.mjs';
import { ROOT } from '../pw/lib.mjs';
import { start } from '../../server/test/dev.mjs';
import { rm } from 'node:fs/promises';
import { connect, createServer } from 'node:net';
const exe = process.argv[2];
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;
const ok = (name, good, more = '') => { if (!good) bad++; console.log(good ? 'đạt ' : 'HỎNG', '|', name, '|', more); };
const until = async (f, ms = 15000) => { for (const end = Date.now() + ms; Date.now() < end; await wait(200)) { const r = await f(); if (r) return r; } return null; };
const dir = (n) => `${ROOT}/.tools/tmp/khop-${n}`;
const real = await start();
/** Đoạn dây riêng của một cặp máy tới server: `stop` là cắt mạng của cặp đó thôi. */
const cable = () => new Promise((done) => { const live = new Set(); const s = createServer((c) => { const far = connect(real.port, '127.0.0.1'); for (const x of [c, far]) { live.add(x); x.on('error', () => {}); } c.pipe(far); far.pipe(c); c.on('close', () => far.destroy()); far.on('close', () => c.destroy()); });
  s.listen(0, '127.0.0.1', () => done({ port: s.address().port, stop: async () => { s.close(); for (const x of live) x.destroy(); } })); });
async function pair(from, work) {
const server = await cable();
const [a, b] = await Promise.all([from, from + 1].map((n) => app({ exe, data: dir(n), port: 9420 + n })));
try {
  const [pa, pb, da, db] = [await a.page('main'), await b.page('main'), await a.page('desk-0'), await b.page('desk-0')];
  const call = async (p, cmd, args = {}) => { const r = await p.evaluate(([c, x]) => window.__TAURI__.core.invoke(c, x).then((v) => ({ v: v ?? null }), (e) => ({ e: JSON.stringify(e) })), [cmd, args]); if (r.e) ok(cmd, false, r.e.slice(0, 300)); return r.v; };
  const act = (p, action) => call(p, 'act', { action });
  const all = async (p) => (await call(p, 'open')).stored;
  const card = (d) => d.locator('[role=alertdialog]').first().innerText({ timeout: 400 }).catch(() => '');
  const press = (d, name) => d.locator('[role=alertdialog]').first().getByRole('button', { name, exact: true }).click({ timeout: 4000 });
  await wait(1500);
  await pa.locator('input').first().fill('An'); await pa.getByText('Tiếp', { exact: true }).click(); await wait(800); if (!(await pa.getByText('Vào BlitzBlitz').count())) await pa.getByText('Tiếp', { exact: true }).click(); await pa.getByText('Vào BlitzBlitz').click(); await wait(800);
  await call(pa, 'pair_first', { server: `http://127.0.0.1:${server.port}` });
  await call(pb, 'pair_join', { code: (await call(pa, 'pair_code')).text });
  ok('đã ghép hai máy', await until(async () => (await call(pa, 'pairing'))?.devices?.length === 2));
  const next = () => new Date(Math.ceil((Date.now() + 25000) / 60000) * 60000);
  const min = (t) => t.getHours() * 60 + t.getMinutes();
  const count = async (p, title) => (await all(p)).filter((x) => x.kind === 'completion' && x.fields.title === title).length;
  const both = async (title, at) => ok(`${title}: thẻ hiện ở cả hai máy`, await until(async () => (await card(da)).includes(title) && (await card(db)).includes(title), +at - Date.now() + 15000));
  const gone = async (d, title, where) => { const t0 = Date.now(), y = await until(async () => !(await card(d)).includes(title), 8000); ok(`${title}: thẻ ở ${where} tự cất`, y, y ? `sau ${Date.now() - t0} ms` : await card(d)); };
  await work({ server, pa, pb, da, db, call, act, all, card, press, next, min, count, both, gone });
} catch (e) { ok('chạy hết bài', false, String(e).slice(0, 500)); for (const [n, x] of [['a', a], ['b', b]]) for (const p of x.pages()) await p.screenshot({ path: `${ROOT}/.tools/tmp/khop-loi-${from}${n}-${await x.label(p)}.png` }).catch(() => {}); }
await Promise.all([a.close(), b.close()]); await server.stop().catch(() => {}); await wait(800);
ok('phần nền không báo lỗi', !/panick/.test(a.said.join('') + b.said.join('')), (a.said.join('') + b.said.join('')).slice(0, 600));
for (const n of [from, from + 1]) await rm(dir(n), { recursive: true, force: true }).catch(() => {});
}
await Promise.all([
 pair(1, async ({ pa, pb, da, db, act, all, press, next, min, count, both, gone }) => {
  let at = next(); await act(pa, { add: { title: 'Xong ở A', time: min(at) } }); await both('Xong ở A', at);
  await press(da, 'Xong'); await gone(db, 'Xong ở A', 'máy B'); await wait(1500);
  ok('Xong ở A: chỉ tính một lần, ở cả hai máy', (await count(pa, 'Xong ở A')) === 1 && (await count(pb, 'Xong ở A')) === 1, `${await count(pa, 'Xong ở A')}, ${await count(pb, 'Xong ở A')}`);
  at = next(); await act(pa, { save: [{ kind: 'habit', body: { id: 'nuoc', created: Date.now() - 86400000, name: 'Uống nước', daily_goal: 1, cue: { time: [min(at)] } } }] }); await both('Uống nước', at);
  { const b = await db.getByRole('button', { name: /nhấn giữ để ghi/ }).first().boundingBox(); await db.mouse.move(b.x + b.width / 2, b.y + b.height / 2); await db.mouse.down(); await wait(1200); await db.mouse.up(); } await gone(da, 'Uống nước', 'máy A'); await wait(1500);
  const n = (await all(pa)).filter((x) => x.kind === 'completion' && x.fields.of === 'nuoc').length; ok('Uống nước: chỉ tính một lần', n === 1, n);
 }),
 pair(3, async ({ server, pa, pb, da, db, act, card, press, next, min, both, gone }) => {
  let at = next(); await act(pb, { add: { title: 'Báo lại ở B', time: min(at) } }); await both('Báo lại ở B', at);
  await press(db, 'Báo lại'); await wait(600); await db.getByText(/^\d+ phút/).first().click(); await gone(da, 'Báo lại ở B', 'máy A');
  // Mất server: vẫn phải nhắc đúng giờ.
  await server.stop(); at = next(); await act(pa, { add: { title: 'Lúc mất mạng', time: min(at) } });
  const seen = await until(async () => (await card(da)).includes('Lúc mất mạng') && new Date(), +at - Date.now() + 20000); ok('mất mạng vẫn nhắc', seen, seen && `trễ ${((seen - at) / 1000).toFixed(1)}s`);
 }),
]);
await real.stop().catch(() => {});
console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0);
