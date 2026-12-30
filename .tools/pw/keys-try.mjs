// Thẻ nhắc và phím ` trên app thật, không dời chuột và không bấm phím: hỏi Windows xem phím ấy có đang bị giữ không.
//   node keys-try.mjs [exe]   Dùng dữ liệu riêng. Có hiện vài thẻ nhắc lên màn hình trong khoảng hai phút.
import { spawn } from 'child_process';
import readline from 'readline';
import { app } from './real.mjs';
import { ROOT } from './lib.mjs';
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;
const ok = (name, yes, more = '') => { if (!yes) bad++; console.log(yes ? 'ĐẠT ' : 'HỎNG', name, yes ? '' : more); };
const until = async (f, ms = 4000) => { for (const end = Date.now() + ms; Date.now() < end; await wait(150)) if (await f()) return true; return false; };
// Thử đăng ký phím rồi trả ngay: đăng ký được nghĩa là chưa ai giữ.
const PS = `Add-Type 'using System; using System.Runtime.InteropServices; public static class K { [DllImport("user32.dll")] public static extern bool RegisterHotKey(IntPtr h, int id, uint m, uint k); [DllImport("user32.dll")] public static extern bool UnregisterHotKey(IntPtr h, int id); public static bool Free() { if (!RegisterHotKey(IntPtr.Zero, 77, 0, 0xC0)) return false; UnregisterHotKey(IntPtr.Zero, 77); return true; } }'; while ($null -ne [Console]::In.ReadLine()) { [Console]::Out.WriteLine([K]::Free()) }`;
const ps = spawn('powershell', ['-NoProfile', '-Command', PS], { stdio: ['pipe', 'pipe', 'inherit'] });
const lines = readline.createInterface({ input: ps.stdout })[Symbol.asyncIterator]();
const free = async () => { ps.stdin.write('?\n'); return (await lines.next()).value === 'True'; };
const a = await app({ exe: process.argv[2], data: `${ROOT}/.tools/tmp/keys-data`, port: 9378 });
const errors = [];
try {
  const main = await a.page('main'), desk = await a.page('desk-0');
  for (const p of [main, desk]) p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 300)));
  const call = (p, cmd, args = {}) => p.evaluate(([c, x]) => window.__TAURI__.core.invoke(c, x).then((v) => ({ v }), (e) => ({ e })), [cmd, args]);
  await wait(1500);
  const has = (t) => desk.evaluate((t) => document.body.innerText.includes(t), t);
  const zet = () => desk.evaluate(() => !!document.querySelector('.zet'));
  /** Hẹn một việc nhắc sau chừng ấy phút. */
  const soon = async (title, minutes) => {
    const at = new Date(Date.now() + minutes * 60000), day = `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, '0')}-${String(at.getDate()).padStart(2, '0')}`;
    const r = await call(main, 'act', { action: { add: { title, plan: { start: day, end: day }, time: at.getHours() * 60 + at.getMinutes(), remind: { before: 0 } } } });
    ok(`hẹn "${title}"`, r.v, JSON.stringify(r)); return at.setSeconds(0, 0) - Date.now();
  };
  const done = async (title) => { const f = (await call(main, 'open')).v.stored.map((r) => r.fields).find((f) => f.title === title); if (!f) throw new Error(`không thấy "${title}" trong kho`); return f.done_at != null; };
  ok('mới dùng thì không có Zét trên desktop', !(await zet()));
  ok('chưa có thẻ thì phím ` để yên', await free());
  // Bài này có thể chạy ban đêm, mà app không nhắc trong giờ yên lặng.
  const loud = await call(main, 'act', { action: { save: [{ kind: 'prefs', body: { id: 'prefs', hush: null } }] } });
  if (!loud.v) throw new Error(`không tắt được giờ yên lặng: ${JSON.stringify(loud)}`);
  let left = await soon('Uống thuốc', 1);
  await soon('Gọi mẹ', 2);
  ok('tới giờ thì có thẻ', await until(() => has('Uống thuốc'), left + 25000));
  await wait(900);
  ok('có thẻ nhắc mà không gọi Zét ra', !(await zet()));
  ok('đang có thẻ thì app giữ phím `', await until(async () => !(await free()), 3000));
  await desk.screenshot({ path: `${ROOT}/.tools/tmp/keys-1.png` });
  // Chuột giả của trang, không dời chuột thật.
  const card = () => desk.locator('[role=alertdialog]').boundingBox();
  const size = await desk.evaluate(() => [window.innerWidth, window.innerHeight]);
  const was = await card();
  ok('thẻ nảy lên ở góc phải dưới', size[0] - was.x - was.width < 20 && size[1] - was.y - was.height < 20, JSON.stringify([was, size]));
  // Cầm vào tên việc, kéo lên và sang trái.
  await desk.mouse.move(was.x + 60, was.y + 20);
  await desk.mouse.down();
  await desk.mouse.move(was.x - 240, was.y - 180, { steps: 6 });
  await desk.mouse.up();
  await wait(600);
  const moved = await card();
  ok('kéo thẻ đi đâu thì thẻ đứng đó', Math.hypot(moved.x - (was.x - 300), moved.y - (was.y - 200)) < 6, JSON.stringify([was, moved]));
  ok('kéo xong thì thẻ vẫn còn, không mở nhầm app', await has('Uống thuốc'));
  await desk.getByRole('button', { name: /^Đóng, chưa đổi gì/ }).first().click();
  ok('bấm dấu x thì thẻ mất', await until(async () => !(await has('Uống thuốc')), 3000));
  ok('hết thẻ thì trả phím `', await until(free, 3000));
  ok('tắt thẻ không đánh dấu xong', !(await done('Uống thuốc')));
  ok('thẻ thứ hai tới đúng giờ', await until(() => has('Gọi mẹ'), 90000));
  await wait(900);
  const next = await card();
  ok('thẻ sau lại nảy lên ở góc phải dưới', size[0] - next.x - next.width < 20 && size[1] - next.y - next.height < 20, JSON.stringify([next, size]));
  await desk.getByRole('button', { name: 'Xong', exact: true }).click();
  ok('bấm Xong thì việc xong', await until(() => done('Gọi mẹ'), 4000));
  ok('trả lời xong thì thẻ biến mất, phím được trả', await until(async () => !(await has('Gọi mẹ')) && !(await zet()) && (await free()), 6000));
  ok('không có lỗi console', !errors.length, [...new Set(errors)].join('\n'));
} catch (e) { ok('chạy hết bài', false, String(e).slice(0, 500)); } finally { await a.close(); ps.stdin.end(); ps.kill(); }
console.log(a.said.join(''), bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
process.exit(bad ? 1 : 0);
