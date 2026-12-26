// node noi-pc.mjs <exe>: nói vào thanh Add task trên app thật. Micro là tiếng giả, máy chủ nghe và đọc là máy chủ giả ngay trên máy này.
import http from 'node:http';
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { ROOT } from '../pw/lib.mjs';
import { start, wait, until, ok, end, part, act, turn, text, stored, tab, day } from './chung.mjs';
const mai = day(1);
let nghe = '', cham = 0, hoi = [], tra = () => [], luotNghe = 0;
const sv = http.createServer((q, r) => { const b = []; q.on('data', (c) => b.push(c)); q.on('end', async () => {
  const say = (o) => { r.setHeader('content-type', 'application/json'); r.end(JSON.stringify(o)); };
  if (q.url.includes('/audio/')) { luotNghe++; return say({ text: nghe }); }
  if (q.url.includes('/chat/')) { const p = JSON.parse(Buffer.concat(b)).messages[0].content; hoi.push(p); const tasks = tra(p); await wait(cham); return say({ choices: [{ message: { content: JSON.stringify({ tasks }) } }] }); }
  say({ data: [{ id: 'gia/mot' }] }); }); }).listen(8899, '127.0.0.1');
const a = await start({ exe: process.argv[2], data: `${ROOT}/.tools/tmp/noi`, port: 9451 }), m = a.m;
await turn(m, (l) => { l.ai = 'api'; l.api = { base: 'http://127.0.0.1:8899/v1', model: { id: 'gia/mot', name: 'Giả', price: 'free' }, ear: { id: 'gia/nghe', name: 'Giả', price: 'free' }, hears: true }; });
await act(m, 'clear_samples').catch(() => {}); await m.reload(); await wait(2500);
// Tiếng giả: một nốt đều, to hẳn hơn tiếng ồn.
await m.evaluate(() => { navigator.mediaDevices.getUserMedia = async () => { const c = new AudioContext(), o = c.createOscillator(), g = c.createGain(), d = c.createMediaStreamDestination(); g.gain.value = 0; g.gain.setValueAtTime(0.3, c.currentTime + 0.3); o.connect(g).connect(d); o.start(); await c.resume(); window.__im = () => { g.gain.value = 0; }; return d.stream; }; });
const ten = m.locator('[data-bar] input').first();
const nut = (n) => m.getByRole('button', { name: n, exact: true }).first();
const viec = async () => (await stored(m, 'task')).map((t) => JSON.stringify(t));
const co = async (t) => (await viec()).filter((s) => s.includes(t));
const noi = async (cau) => { nghe = cau; await nut('Nói để thêm task').click(); await until(() => nut('Nói xong').isVisible()); };
const xong = async () => { await nut('Nói xong').click(); };
const them = async () => { await m.keyboard.press('Enter'); await wait(500); };
const mo = async () => { if (await nut('Bỏ').isVisible().catch(() => false)) { await nut('Bỏ').click(); await wait(400); } await tab(m, 0); if (!(await nut('Nói để thêm task').isVisible())) { await ten.click().catch(() => {}); await wait(400); } };
const hai = (x, y) => () => [{ title: x, start: mai, time: '08:00' }, { title: y, start: mai, time: '09:00' }];

await part('nói một câu hai việc, đợi Zét tách', async () => {
  await mo(); await a.shot('noi-0'); cham = 3500; tra = hai('Pha cà phê', 'Họp Sao Mai'); await noi('Mai 8 giờ pha cà phê 9 giờ họp Sao Mai'); ok('đang nghe thì chữ hiện dần', await until(async () => /pha cà phê/i.test(await ten.inputValue()), 7000), await ten.inputValue()); await a.shot('noi-1-dang-nghe');
  await xong(); ok('xong thì có câu "Zét đang đọc lại"', await until(async () => /Zét đang đọc lại/.test(await text(m)), 4000)); await a.shot('noi-2-dang-doc');
  ok('tách ra task thứ hai', await until(async () => /Và 1 task nữa/.test(await text(m)), 9000), (await text(m)).slice(-400)); await a.shot('noi-3-tach'); ok('chưa tự thêm', (await co('Họp Sao Mai')).length === 0);
  await ten.focus(); await them(); ok('Enter thêm cả hai', await until(async () => (await co('Pha cà phê')).length === 1 && (await co('Họp Sao Mai')).length === 1), await viec());
  ok('đúng giờ từng việc', /480/.test((await co('Pha cà phê'))[0]) && /540/.test((await co('Họp Sao Mai'))[0]) && (await co('Họp Sao Mai'))[0].includes(mai), [await co('Pha cà phê'), await co('Họp Sao Mai')]);
});
await part('đang nói mà sang màn khác', async () => {
  await mo(); cham = 1500; tra = hai('Tưới cây ban công', 'Gọi thợ điện'); await noi('Mai 8 giờ tưới cây ban công 9 giờ gọi thợ điện'); await until(async () => /tưới cây/i.test(await ten.inputValue()), 7000); await tab(m, 2);
  ok('báo câu đang đợi, có nút Xem', await until(() => nut('Xem').isVisible(), 9000), (await text(m)).slice(-300)); await a.shot('noi-4-man-khac'); await wait(2500); await nut('Xem').click(); ok('bấm Xem thì thông báo tắt', await until(async () => !(await nut('Xem').isVisible()), 600)); await wait(900); await a.shot('noi-5-xem');
  ok('câu còn nguyên trong thanh', /tưới cây/i.test(await ten.inputValue()), await ten.inputValue()); ok('có task thứ hai', /Và 1 task nữa/.test(await text(m))); await ten.focus(); await them(); ok('thêm được cả hai', await until(async () => (await co('Tưới cây ban công')).length === 1 && (await co('Gọi thợ điện')).length === 1), await viec());
});
await part('thêm ngay khi Zét chưa đọc xong', async () => {
  await mo(); cham = 5000; tra = hai('Rửa xe máy', 'Đón em Bống'); await noi('Mai 8 giờ rửa xe máy 9 giờ đón em Bống'); await until(async () => /rửa xe/i.test(await ten.inputValue()), 7000); await xong(); await until(async () => /Zét đang đọc lại/.test(await text(m)), 4000); await ten.focus(); await them();
  const truoc = (await viec()).length; ok('task vào bảng ngay', (await viec()).some((s) => /rửa xe/i.test(s)), await viec()); await wait(6500); await a.shot('noi-6-them-som');
  ok('Zét điền tiếp vào đúng task đó', (await viec()).filter((s) => /rửa xe/i.test(s)).length === 1 && (await co('Rửa xe máy')).length === 1, (await viec()).slice(-3)); ok('task thứ hai được thêm một lần', (await co('Đón em Bống')).length >= 1 && (await viec()).length === truoc + 1, [truoc, (await viec()).length]);
});
await part('nói tiếp câu nữa để sửa câu trước', async () => {
  await mo(); cham = 1500; tra = (p) => [{ title: 'Họp Sao Băng', start: mai, time: p.includes('à không 9 giờ rưỡi') ? '09:30' : '08:00' }];
  await noi('Mai 8 giờ họp Sao Băng'); await until(async () => /Sao Băng/i.test(await ten.inputValue()), 7000); await xong(); await wait(3500); await noi('à không 9 giờ rưỡi'); await wait(3000); await xong(); await wait(700); await ten.focus(); await them(); await wait(4000);
  const c = (await viec()).filter((s) => /sao băng/i.test(s)); ok('chỉ một task, không trùng', c.length === 1, c); ok('giờ là giờ nói sau', /570/.test(c[0] ?? ''), c); await a.shot('noi-7-sua');
});
await part('Bỏ và Escape', async () => {
  await mo(); const n = (await viec()).length; await noi('câu này bỏ đi'); await wait(2500); await nut('Bỏ').click(); await wait(500); ok('Bỏ thì ô trống lại', (await ten.inputValue().catch(() => '')) === '', await ten.inputValue().catch(() => '')); await mo(); await noi('câu này cũng bỏ'); await wait(2500); await m.keyboard.press('Escape'); await wait(700); ok('Escape cũng bỏ', !/bỏ/.test(await ten.inputValue().catch(() => '')) && (await viec()).length === n);
});
await part('không nghe ra câu nào, bấm Nói lại', async () => {
  await mo(); await noi(''); await wait(1500); await xong(); ok('báo chưa nghe rõ', await until(() => nut('Nói lại').isVisible(), 6000)); await nut('Nói lại').click();
  ok('thông báo tắt', await until(async () => !(await nut('Nói lại').isVisible()), 800)); ok('micro mở lại', await until(() => nut('Nói xong').isVisible(), 4000)); await nut('Bỏ').click(); await wait(500);
});
await part('dán chữ vào ô tên', async () => {
  await mo(); await ten.click(); const cau = 'Mai 3 giờ chiều gọi cho chị Hạnh', f = `${ROOT}/.tools/tmp/dan.txt`; writeFileSync(f, cau); execFileSync('powershell', ['-NoProfile', '-Command', `Set-Clipboard -Value (Get-Content -Raw -Encoding UTF8 '${f}')`]);
  const n = hoi.length; await m.keyboard.press('Control+V'); ok('đọc ra tên, bỏ phần giờ', await until(async () => /^gọi cho chị Hạnh$/i.test((await ten.inputValue()).trim()), 4000), await ten.inputValue()); await a.shot('noi-8-dan'); ok('có chip 15:00', /15:00/.test(await text(m))); await wait(1500); ok('không gửi chữ dán cho AI', hoi.length === n);
  await m.keyboard.press('Control+Z'); await wait(500); ok('Ctrl+Z trả nguyên chữ', (await ten.inputValue()).trim() === cau, await ten.inputValue()); await m.keyboard.press('Escape');
});
await part('dải sáng ở nền tối', async () => {
  await m.emulateMedia({ colorScheme: 'dark' }); await mo(); cham = 3000; tra = hai('Xem phim', 'Đọc sách'); await noi('Mai 8 giờ xem phim 9 giờ đọc sách'); await wait(3000); await a.shot('noi-9-toi-nghe'); await xong(); await wait(700); await a.shot('noi-10-toi-doc'); await wait(4000);
});
console.log('số lần gửi tiếng:', luotNghe, '| số lần hỏi AI:', hoi.length); await a.done('nói'); sv.close(); end();
