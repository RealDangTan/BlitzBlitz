// node nhac-1-phut.mjs <exe>: hẹn việc giả sau 1 phút trên app thật, dữ liệu riêng, mỗi trường hợp một app.
// Trường hợp "app tự chọn ngày" chỉ lộ lỗi khi chạy từ 0 tới 4 giờ sáng.
import { app } from '../pw/real.mjs';
import { ROOT } from '../pw/lib.mjs';
import { rm } from 'node:fs/promises';
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const two = (n) => String(n).padStart(2, '0');
const CASES = [
  { name: 'cài đặt mặc định, ngày lịch', port: 9371, hushOff: false, date: true },
  { name: 'tắt im lặng, ngày lịch', port: 9372, hushOff: true, date: true },
  { name: 'tắt im lặng, app tự chọn ngày', port: 9373, hushOff: true, date: false },
];
await Promise.all(CASES.map(async (c) => {
  const data = `${ROOT}/.tools/tmp/nhac-${c.port}`;
  const a = await app({ exe: process.argv[2], data, port: c.port });
  try {
    const m = await a.page('main'), d = await a.page('desk-0');
    const act = (x) => m.evaluate((y) => window.__TAURI__.core.invoke('act', { action: y }).then(() => 'ok', (e) => 'LỖI ' + JSON.stringify(e)), x);
    await wait(1500);
    if (c.hushOff) console.log(c.name, '| tắt im lặng:', await act({ save: [{ kind: 'prefs', body: { id: 'prefs', hush: null } }] }));
    const t = new Date(Date.now() + 65000);
    const day = `${t.getFullYear()}-${two(t.getMonth() + 1)}-${two(t.getDate())}`;
    const draft = { title: 'Thử nhắc', time: t.getHours() * 60 + t.getMinutes() };
    if (c.date) draft.plan = { start: day, end: day };
    console.log(c.name, '| hẹn', `${two(t.getHours())}:${two(t.getMinutes())}`, await act({ add: draft }));
    const end = t.setSeconds(0, 0) + 12000;
    let seen = false;
    while (Date.now() < end && !(seen = await d.evaluate(() => document.body.innerText.includes('Thử nhắc')))) await wait(400);
    console.log(c.name, '|', new Date().toTimeString().slice(0, 8), seen ? 'CÓ THẺ' : 'KHÔNG CÓ THẺ');
  } catch (e) { console.log(c.name, '| HỎNG', String(e).slice(0, 200)); } finally { await a.close(); await rm(data, { recursive: true, force: true }).catch(() => {}); }
}));
