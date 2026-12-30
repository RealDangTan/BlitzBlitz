// node ba-may.mjs [exe cũ] <exe>: ba app thật ghép với nhau. Trả lời lời nhắc ở máy nào thì thẻ ở hai máy kia cũng phải tự cất,
// dù trả lời bằng nút nào. Có exe cũ thì máy B chạy bản đó, như lúc người dùng mới cập nhật một máy. Khoảng 5 phút.
import { app } from '../pw/real.mjs';
import { ROOT } from '../pw/lib.mjs';
import { start } from '../../server/test/dev.mjs';
import { rm } from 'node:fs/promises';
const exe = process.argv.at(-1), cu = process.argv.length > 3 ? process.argv[2] : exe;
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;
const ok = (name, good, more = '') => { if (!good) bad++; console.log(good ? 'đạt ' : 'HỎNG', '|', name, '|', more); };
const until = async (f, ms = 15000) => { for (const end = Date.now() + ms; Date.now() < end; await wait(200)) { const r = await f(); if (r) return r; } return null; };
const NAMES = ['A', 'B', 'C'], dir = (n) => `${ROOT}/.tools/tmp/ba-${n}`;
const server = await start();
const apps = await Promise.all(NAMES.map((n, i) => app({ exe: n === 'B' ? cu : exe, data: dir(n), port: 9440 + i })));
try {
  const m = await Promise.all(apps.map(async (a) => ({ main: await a.page('main'), desk: await a.page('desk-0') })));
  const call = async (p, cmd, args = {}) => { const r = await p.evaluate(([c, x]) => window.__TAURI__.core.invoke(c, x).then((v) => ({ v: v ?? null }), (e) => ({ e: JSON.stringify(e) })), [cmd, args]); if (r.e) ok(cmd, false, r.e.slice(0, 300)); return r.v; };
  const card = (d) => d.locator('[role=alertdialog]').first().innerText({ timeout: 400 }).catch(() => '');
  const press = (d, name) => d.locator('[role=alertdialog]').first().getByRole('button', name === 'Đóng' ? { name: /^Đóng, chưa đổi gì/ } : { name, exact: true }).first().click({ timeout: 4000 });
  await wait(1500);
  for (const { main } of m) { await main.locator('input').first().fill('An'); await main.getByText('Tiếp', { exact: true }).click(); await wait(800); if (!(await main.getByText('Vào BlitzBlitz').count())) await main.getByText('Tiếp', { exact: true }).click(); await main.getByText('Vào BlitzBlitz').click(); await wait(500); }
  // Việc mẫu hẹn 20:00: chạy đúng lúc đó thì thẻ của nó đứng trước thẻ đang thử.
  for (const { main } of m) await call(main, 'act', { action: 'clear_samples' });
  await call(m[0].main, 'pair_first', { server: `http://127.0.0.1:${server.port}` });
  for (const i of [1, 2]) await call(m[i].main, 'pair_join', { code: (await call(m[0].main, 'pair_code')).text });
  ok('đã ghép ba máy', await until(async () => (await call(m[0].main, 'pairing'))?.devices?.length === 3));
  const min = (t) => t.getHours() * 60 + t.getMinutes();
  /** Hẹn ở máy `from`, đợi thẻ hiện ở cả ba, trả lời ở máy `who`, rồi xem hai máy kia. */
  const round = async (title, make, from, who, how) => {
    const at = new Date(Math.ceil((Date.now() + 25000) / 60000) * 60000);
    await call(m[from].main, 'act', { action: make(title, min(at)) });
    const all = await until(async () => (await Promise.all(m.map((x) => card(x.desk)))).every((t) => t.includes(title)), +at - Date.now() + 15000);
    ok(`${title}: thẻ hiện ở cả ba máy`, all, (await Promise.all(m.map((x) => card(x.desk)))).map((t) => t.includes(title)).join(', '));
    if (!all) {
      // Máy nào thiếu thẻ: nó chưa nhận được dữ liệu, hay nhận rồi mà không báo?
      for (const [i, x] of m.entries()) { const o = await call(x.main, 'open'), l = (o?.stored ?? []).filter((r) => JSON.stringify(r).includes(title)); console.log(`máy ${NAMES[i]}, ${new Date().toTimeString().slice(0, 8)}: ${l.length} bản ghi | ${JSON.stringify(l).slice(0, 700)}`); console.log(`máy ${NAMES[i]} ghép:`, JSON.stringify(await call(x.main, 'pairing')).replace(/[\w-]+\.workers\.dev/g, '…').slice(0, 300)); }
      const tre = await until(async () => (await Promise.all(m.map((x) => card(x.desk)))).every((t) => t.includes(title)), 60000); console.log('đợi thêm một phút:', tre ? 'đã hiện đủ, chỉ là chậm' : 'vẫn thiếu'); if (!tre) { for (const x of m) if ((await card(x.desk)).includes(title)) { await press(x.desk, 'Đóng'); break; } await wait(3000); return; }
    }
    if (title.startsWith('Đóng')) console.log('các nút:', await m[who].desk.locator('[role=alertdialog] button').evaluateAll((l) => l.map((b) => b.getAttribute('aria-label') || b.innerText)));
    await how(m[who].desk); const t0 = Date.now();
    for (const i of [0, 1, 2]) { const y = await until(async () => !(await card(m[i].desk)).includes(title), 8000); ok(`${title}: thẻ ở máy ${NAMES[i]} đã cất`, y, y ? `sau ${Date.now() - t0} ms` : await card(m[i].desk)); }
    await wait(1500); ok(`${title}: không hiện lại`, !(await Promise.all(m.map((x) => card(x.desk)))).join('').includes(title));
  };
  const task = (title, time) => ({ add: { title, time } });
  const habit = (goal) => (name, time) => ({ save: [{ kind: 'habit', body: { id: name.replace(/\W/g, ''), created: Date.now() - 86400000, name, daily_goal: goal, cue: { time: goal > 1 ? [time, (time + 180) % 1440] : [time] } } }] });
  await round('Xong ở A', task, 0, 0, (d) => press(d, 'Xong'));
  await round('Xong ở B', task, 0, 1, (d) => press(d, 'Xong'));
  await round('Đóng ở C', task, 1, 2, (d) => press(d, 'Đóng'));
  await round('Uống nước', habit(1), 0, 2, async (d) => { const b = await d.getByRole('button', { name: /nhấn giữ để ghi/ }).first().boundingBox(); await d.mouse.move(b.x + b.width / 2, b.y + b.height / 2); await d.mouse.down(); await new Promise((r) => setTimeout(r, 1200)); await d.mouse.up(); });
  await round('Đi bộ hai lần', habit(2), 2, 0, (d) => press(d, 'Đóng'));
  await round('Báo lại ở B', task, 0, 1, async (d) => { await press(d, 'Báo lại'); await wait(600); await d.getByText(/^\d+ phút/).first().click(); });
  // Máy mở muộn: chưa ai trả lời thì nhắc bù; đã trả lời ở máy khác thì thôi.
  for (const [title, answered] of [['Habit mở muộn', false], ['Habit đã đóng', true]]) {
    const at = new Date(Math.ceil((Date.now() + 25000) / 60000) * 60000); await call(m[0].main, 'act', { action: habit(1)(title, min(at)) }); await wait(4000); await apps[2].close();
    const hai = await until(async () => (await Promise.all([0, 1].map((i) => card(m[i].desk)))).every((t) => t.includes(title)), +at - Date.now() + 15000); ok(`${title}: hai máy đang mở đều hiện`, hai);
    if (answered) { await press(m[0].desk, 'Đóng'); await wait(3000); }
    apps[2] = await app({ exe, data: dir('C'), port: 9442, keep: true }); m[2] = { main: await apps[2].page('main'), desk: await apps[2].page('desk-0') };
    const hien = !!(await until(async () => (await card(m[2].desk)).includes(title), 15000)); ok(`${title}: máy C mở muộn ${answered ? 'không nhắc nữa' : 'vẫn nhắc'}`, hien !== answered); if (!answered) { await press(m[0].desk, 'Đóng'); ok(`${title}: đóng ở A thì C cũng cất`, await until(async () => !(await card(m[2].desk)).includes(title), 8000)); await wait(2000); }
  }
} catch (e) { ok('chạy hết bài', false, String(e).slice(0, 500)); for (const [i, a] of apps.entries()) for (const p of a.pages()) await p.screenshot({ path: `${ROOT}/.tools/tmp/ba-loi-${NAMES[i]}-${await a.label(p)}.png` }).catch(() => {}); }
await Promise.all(apps.map((a) => a.close())); await server.stop().catch(() => {}); await wait(800);
for (const n of NAMES) await rm(dir(n), { recursive: true, force: true }).catch(() => {});
console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0);
