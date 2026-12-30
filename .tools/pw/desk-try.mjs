// Thử những gì chỉ Windows mới có: chuột đi xuyên lớp desktop, góc nóng, phím tắt, đóng xuống khay, nhắc giờ.
//   node desk-try.mjs <exe>   Có dời chuột và bấm phím thật, nên chỉ chạy khi không ai dùng máy. Chạy sau use-try.mjs.
import { spawn } from 'child_process';
import readline from 'readline';
import { app } from './real.mjs';
import { ROOT } from './lib.mjs';
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;
const ok = (name, yes, more = '') => { if (!yes) bad++; console.log(yes ? 'ĐẠT ' : 'HỎNG', name, yes ? '' : more); };
const ps = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', `${ROOT}/.tools/pw/win.ps1`], { stdio: ['pipe', 'pipe', 'inherit'] });
const lines = readline.createInterface({ input: ps.stdout })[Symbol.asyncIterator]();
const win = async (cmd) => { ps.stdin.write(cmd + '\n'); return (await lines.next()).value; };
const until = async (f, ms = 4000) => { for (const end = Date.now() + ms; Date.now() < end; await wait(100)) if (await f()) return true; return false; };
const home = await win('pos');
if (Number(await win('idle')) < 120000 && !process.argv.includes('--ngay')) { console.log('Có người đang dùng máy, không chạy.'); process.exit(3); }
// Một app khác đang có con trỏ gõ, để biết phím ` có lọt vào đó không.
const PAD = `Add-Type 'using System; using System.Runtime.InteropServices; public static class D { [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v); }'; [void][D]::SetProcessDpiAwarenessContext([IntPtr](-4)); Add-Type -AssemblyName System.Windows.Forms; $f = New-Object Windows.Forms.Form -Property @{Text='BlitzBlitz thu go';Width=420;Height=160;StartPosition='Manual';Left=500;Top=300;TopMost=$true}; $t = New-Object Windows.Forms.TextBox -Property @{Dock='Fill';Multiline=$true}; $t.Add_TextChanged({[Console]::Out.WriteLine('chu:' + $t.Text)}); $f.Controls.Add($t); $f.Add_Shown({$p=$t.PointToScreen((New-Object Drawing.Point 60,40)); [Console]::Out.WriteLine('cho:' + $p.X + ' ' + $p.Y)}); [void]$f.ShowDialog()`;
const pad = spawn('powershell', ['-NoProfile', '-Command', PAD], { stdio: ['ignore', 'pipe', 'inherit'] });
let typed = '', spot = null;
readline.createInterface({ input: pad.stdout }).on('line', (l) => { if (l.startsWith('chu:')) typed = l.slice(4); if (l.startsWith('cho:')) spot = l.slice(4); });
const a = await app({ exe: process.argv[2], keep: true });
const pid = String(a.child.pid);
const errors = [];
try {
  const main = await a.page('main');
  const desk = await a.page('desk-0');
  for (const p of [main, desk]) p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 300)));
  const call = (p, cmd, args = {}) => p.evaluate(([c, x]) => window.__TAURI__.core.invoke(c, x).then((v) => ({ v }), (e) => ({ e })), [cmd, args]);
  await wait(1500);
  const shown = () => main.evaluate(() => document.visibilityState);
  // Bài này hay chạy ban đêm, mà app không nhắc trong giờ yên lặng.
  await call(main, 'act', { action: { save: [{ kind: 'prefs', body: { id: 'prefs', hush: null } }] } });
  // nhắc giờ: hẹn phút kế tiếp
  const now = new Date(Date.now() + 60000);
  const day = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`;
  const add = await call(main, 'act', { action: { add: { title: 'Uống thuốc', plan: { start: day, end: day }, time: now.getHours() * 60 + now.getMinutes(), remind: { before: 0 } } } });
  ok('hẹn một việc có giờ nhắc', add.v, JSON.stringify(add));
  // đóng xuống khay
  await call(main, 'win', { what: 'close' });
  await wait(800);
  ok('đóng cửa sổ thì app vẫn chạy', a.gone() === null);
  const info = (await call(desk, 'desk')).v;
  const real = (x, y) => [Math.round(info.at[0] + x * info.scale), Math.round(info.at[1] + y * info.scale)];
  const at = async (x, y) => { const [X, Y] = real(x, y); await win(`move ${X} ${Y}`); await wait(350); return (await win(`under ${X} ${Y}`)).split(' ')[0]; };
  const [w, h] = [info.size[0] / info.scale, info.size[1] / info.scale];
  ok('chỗ trống: chuột đi xuyên xuống app bên dưới', (await at(w / 2, h / 2)) !== pid);
  const find = () => desk.evaluate(() => { const b = document.querySelector('.zet')?.getBoundingClientRect(); return b && [b.x + b.width / 2, b.y + b.height / 2]; });
  const { local } = (await call(main, 'open')).v;
  local.widgets.find((w) => w.kind === 'zet').on = false;
  await call(main, 'set_local', { local });
  ok('đang tắt thì không có Zét trên desktop', await until(async () => !(await find())));
  local.widgets.find((w) => w.kind === 'zet').on = true;
  // Phím riêng của bài thử, vì app đang dùng hằng ngày có thể đang giữ các phím mặc định.
  Object.assign(local.keys, { bar: 'Ctrl Alt U', add: 'Ctrl Alt Y' });
  await call(main, 'set_local', { local });
  await wait(1200);
  const zet = await find();
  ok('bật lên thì Zét đứng trên desktop', zet);
  if (zet) ok('trên Zét: chuột thuộc về app', (await at(...zet)) === pid);
  ok('rời Zét: lại đi xuyên', (await at(w / 2, h / 2)) !== pid);
  const bar = () => desk.evaluate(() => { const e = document.querySelector('[aria-label="Thanh widget"]'); const r = e?.getBoundingClientRect(); return !!r && r.right > 40 && r.width > 40; });
  // góc nóng trên trái
  await win(`move ${real(1, 1).join(' ')}`);
  ok('đưa chuột vào góc thì thanh mở', await until(bar, 4000));
  await wait(500);
  await desk.screenshot({ path: `${ROOT}/.tools/tmp/desk-bar.png` });
  ok('trên thanh: chuột thuộc về app', (await at(120, 200)) === pid);
  await at(w / 2, h / 2);
  ok('rời ra thì thanh đóng', await until(async () => !(await bar()), 5000));
  // phím tắt
  await win('key 85');
  ok('phím tắt mở thanh', await until(bar, 4000));
  await win('key 85');
  ok('bấm lần nữa thì đóng', await until(async () => !(await bar()), 5000));
  await win('key 89');
  const typing = () => main.evaluate(() => document.hasFocus() && ['INPUT', 'TEXTAREA'].includes(document.activeElement?.tagName)).catch(() => false);
  ok('phím tắt thêm việc mở app, con trỏ sẵn ở ô thêm task', await until(typing, 6000), JSON.stringify(await main.evaluate(() => [document.hasFocus(), document.activeElement?.outerHTML.slice(0, 120)])));
  await main.screenshot({ path: `${ROOT}/.tools/tmp/desk-add.png` });
  await call(main, 'win', { what: 'close' });
  // nhắc giờ
  const left = now.setSeconds(0, 0) - Date.now();
  ok('tới giờ thì có thẻ nhắc trên desktop', await until(() => desk.evaluate(() => document.body.innerText.includes('Uống thuốc')), left + 25000));
  await wait(600);
  await desk.screenshot({ path: `${ROOT}/.tools/tmp/desk-remind.png` });
  // phím ` khi đang gõ ở app khác
  const card = () => desk.evaluate(() => document.body.innerText.includes('Uống thuốc'));
  // Chỉ bấm và gõ khi chắc chắn đó là ô thử, để không có chữ nào rơi vào app của người dùng.
  const mine = async () => (await win('front')) === String(pad.pid);
  const tap = async (k) => { if (!(await mine())) throw new Error('ô gõ thử không được chọn, dừng lại'); await win(`tap ${k}`); };
  const write = async () => { await win(`move ${spot}`); await wait(200); if ((await win(`under ${spot}`)).split(' ')[0] !== String(pad.pid)) throw new Error('dưới chuột không phải ô gõ thử, dừng lại'); await win('mouse down'); await win('mouse up'); await wait(300); };
  ok('có chỗ gõ thử', await until(() => spot, 8000));
  await write();
  await tap(65); await wait(300);
  ok('đang hiện thẻ vẫn gõ được ở app khác', typed.toLowerCase() === 'a' && await card(), `chữ "${typed}"`);
  const front = await win('front');
  await tap(192);
  ok('phím ` tắt thẻ ngay', await until(async () => !(await card()), 3000));
  ok('dấu ` không lọt vào app đang gõ, app đó vẫn giữ con trỏ', typed.toLowerCase() === 'a' && (await win('front')) === front, `chữ "${typed}"`);
  await wait(1500);
  await tap(192); await tap(32); await wait(500);
  ok('hết thẻ thì phím ` gõ ra chữ như thường', typed.length > 1, `chữ "${typed}"`);
  const after = JSON.stringify((await call(main, 'open')).v);
  ok('tắt thẻ không đánh dấu xong', /"title":"Uống thuốc"/.test(after) && !/"title":"Uống thuốc"[^{}]*"done_at":\d/.test(after));
  // kéo Zét bằng chuột thật, tới giữa màn hình
  const from = await find();
  if (from) {
    await win(`move ${real(...from).join(' ')}`); await wait(400); await win('mouse down'); await wait(120);
    for (let i = 1; i <= 12; i++) { await win(`move ${real(from[0] + (w / 2 - from[0]) * i / 12, from[1] + (h / 3 - from[1]) * i / 12).join(' ')}`); await wait(40); }
    await win('mouse up'); await wait(900);
    const to = await find();
    ok('kéo Zét tới đâu thì Zét đứng đó', to && Math.hypot(to[0] - w / 2, to[1] - h / 3) < 60, JSON.stringify([from, to, w, h]));
    await desk.screenshot({ path: `${ROOT}/.tools/tmp/desk-zet.png` });
  } else ok('còn Zét để kéo', false);
  ok('không có lỗi console', !errors.length, [...new Set(errors)].join('\n'));
} catch (e) { ok('chạy hết bài', false, String(e).slice(0, 500)); } finally {
  await win('mouse up');
  await win(`move ${home}`);
  pad.kill();
  await a.close();
  ps.stdin.end(); ps.kill();
}
console.log(a.said.join(''), bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
process.exit(0);
