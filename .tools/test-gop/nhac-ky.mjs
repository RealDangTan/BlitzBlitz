// node nhac-ky.mjs <exe>: thử lời nhắc thật bằng việc giả, dữ liệu riêng, CÀI ĐẶT MẶC ĐỊNH. Khoảng 3 phút rưỡi.
// Chạy cả ban ngày lẫn từ 0 tới 4 giờ sáng: lỗi lùi ngày chỉ lộ trong khoảng đó.
import { app } from '../pw/real.mjs';
import { ROOT } from '../pw/lib.mjs';
import { rm } from 'node:fs/promises';
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const two = (n) => String(n).padStart(2, '0');
const iso = (t) => `${t.getFullYear()}-${two(t.getMonth() + 1)}-${two(t.getDate())}`;
const day = (n = 0) => { const t = new Date(); t.setDate(t.getDate() + n); return { start: iso(t), end: iso(t) }; };
const ours = () => day(); // "Hôm nay" theo app: từ bản 0.3.0 ngày mới bắt đầu lúc 0:00
const T0 = new Date(Math.ceil((Date.now() + 25000) / 60000) * 60000);
const at = (n) => new Date(+T0 + n * 60000);
const min = (n) => at(n).getHours() * 60 + at(n).getMinutes();
let bad = 0;
const ok = (name, good, more = '') => { if (!good) bad++; console.log(good ? 'đạt ' : 'HỎNG', '|', name, more); };

async function one(port, work) {
  const data = `${ROOT}/.tools/tmp/nhac-${port}`;
  const a = await app({ exe: process.argv[2], data, port });
  try {
    const m = await a.page('main'), d = await a.page('desk-0');
    await d.evaluate(() => { window.keu = 0; const p = AudioScheduledSourceNode.prototype, s = p.start; p.start = function (...x) { window.keu++; return s.apply(this, x); }; for (const k of [OscillatorNode, AudioBufferSourceNode]) if (Object.hasOwn(k.prototype, 'start')) { const q = k.prototype.start; k.prototype.start = function (...x) { window.keu++; return q.apply(this, x); }; } const pl = HTMLMediaElement.prototype.play; HTMLMediaElement.prototype.play = function () { window.keu++; return pl.call(this); }; });
    const t = {
      m, d,
      act: async (x) => { const r = await m.evaluate((y) => window.__TAURI__.core.invoke('act', { action: y }).then((v) => ({ v }), (e) => ({ e: JSON.stringify(e) })), x); if (r.e) ok('gửi lệnh', false, r.e); return r.v; },
      card: () => d.locator('[role=alertdialog]').first().innerText({ timeout: 500 }).catch(() => ''),
      until: async (n, text, more = 12000) => { let s = ''; while (Date.now() < +at(n) + more) { s = await t.card(); if (s.includes(text)) return new Date(); await wait(300); } return null; },
      keu: () => d.evaluate(() => { const n = window.keu; window.keu = 0; return n; }),
      press: (name) => d.locator('[role=alertdialog]').getByRole('button', { name, exact: true }).click({ timeout: 3000 }),
    };
    await wait(1500);
    await work(t);
  } catch (e) { ok(`app ${port}`, false, String(e).slice(0, 300)); } finally { await a.close(); await wait(800); await rm(data, { recursive: true, force: true }).catch(() => {}); }
}
const hm = (t) => t && t.toTimeString().slice(0, 8);

console.log('hẹn từ', hm(T0), '| cài đặt mặc định');
await Promise.all([
  one(9381, async (t) => {
    await t.act({ add: { title: 'Chỉ chọn giờ', time: min(0) } });
    await t.act({ add: { title: 'Bấm Hôm nay', plan: ours(), time: min(0) } });
    const r = await t.act({ add: { title: 'Đổi sang Hôm nay', plan: day(3), time: min(1) } });
    await t.act({ edit: { ids: [r.reply?.made?.[0] ?? r.made[0]], edits: [{ plan: ours() }] } });
    await t.act({ add: { title: 'App ở khay', plan: day(new Date(+at(2)).getDate() === new Date().getDate() ? 0 : 1), time: min(2) } });
    let first = null; while (!first && Date.now() < +at(0) + 12000) { const s = await t.card(); first = ['Chỉ chọn giờ', 'Bấm Hôm nay'].find((x) => s.includes(x)); await wait(300); }
    ok('hẹn chỉ có giờ / bấm Hôm nay: có thẻ', first, `${first} ${hm(new Date())}`);
    await wait(1200); ok('có kêu', (await t.keu()) > 0);
    if (first) { await t.press('Xong'); const other = first === 'Chỉ chọn giờ' ? 'Bấm Hôm nay' : 'Chỉ chọn giờ'; ok('hai việc cùng giờ: bấm Xong thì tới việc kia', await t.until(0, other, 30000), other); await t.press('Báo lại').then(() => t.d.getByText(/^\d+ phút/).first().click({ timeout: 3000 })).catch(() => ok('bấm Báo lại', false)); await wait(1500); ok('Báo lại xong thì thẻ đóng', !(await t.card()).includes(other)); }
    const b = await t.until(1, 'Đổi sang Hôm nay'); ok('việc có giờ đổi sang Hôm nay: có thẻ', b, hm(b)); if (b) await t.press('Xong');
    await t.m.evaluate(() => window.__TAURI__.window.getCurrentWindow().close()).catch(() => {});
    await wait(1500); await t.keu();
    const c = await t.until(2, 'App ở khay'); ok('app nằm ở khay: có thẻ', c, hm(c)); await wait(1200); ok('app nằm ở khay: có kêu', (await t.keu()) > 0);
  }),
  one(9382, async (t) => {
    await t.act({ save: [{ kind: 'habit', body: { id: 'thu', created: Date.now() - 86400000, name: 'Uống nước', daily_goal: 1, cue: { time: [min(0)] } } }] });
    const a = await t.until(0, 'Uống nước'); ok('habit tới giờ: có thẻ', a, hm(a)); await wait(1200); ok('habit: có kêu', (await t.keu()) > 0);
    if (a) { const b = await t.d.getByRole('button', { name: /nhấn giữ để ghi/ }).first().boundingBox(); await t.d.mouse.move(b.x + b.width / 2, b.y + b.height / 2); await t.d.mouse.down(); await wait(1200); await t.d.mouse.up(); }
    const h = at(1).getHours();
    await t.act({ save: [{ kind: 'prefs', body: { id: 'prefs', hush: [h, (h + 2) % 24] } }] });
    await t.act({ add: { title: 'Trong giờ im lặng', time: min(1) } }); await t.keu();
    const b = await t.until(1, 'Trong giờ im lặng'); ok('bật im lặng: thẻ vẫn hiện đúng giờ', b, hm(b)); await wait(1200); ok('bật im lặng: không kêu', (await t.keu()) === 0);
  }),
]);
console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0);
