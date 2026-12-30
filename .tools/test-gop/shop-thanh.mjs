// node shop-thanh.mjs <exe 0.2.1> <exe mới>: Shop, khóa widget với bản lưu cũ, 25 widget trong thanh, MYSELF.md, bánh xe giờ. Dữ liệu riêng.
import { app } from '../pw/real.mjs';
import { ROOT } from '../pw/lib.mjs';
import { rm, mkdir, readdir, readFile } from 'node:fs/promises';
import { homedir } from 'node:os';
const [cu, moi] = process.argv.slice(2);
const OUT = `${ROOT}/.tools/tmp/anh-030`; await mkdir(OUT, { recursive: true });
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
const dir = (n) => `${ROOT}/.tools/tmp/dot-${n}`;
const OLD = ['sound', 'month', 'three'];

await Promise.all([
  (async () => {
    const data = dir('cu');
    await run('bản cũ', 9401, cu, data, false, async (m) => {
      await turn(m, (l) => { for (const k of OLD) { const w = l.widgets.find((x) => x.kind === k); w.on = true; w.desk = true; } });
      for (let i = 0; i < 12; i++) { const r = await act(m, { add: { title: `Việc cũ ${i}` } }); const id = r?.reply?.made?.[0] ?? r?.made?.[0]; if (id && i < 10) await act(m, { done: { id, on: null } }); }
      await wait(1500);
    });
    await run('bản lưu cũ mở bằng bản mới', 9402, moi, data, true, async (m, d) => {
      await tab(m, 3); await wait(800); ok('thành tích của việc xong từ trước', await until(async () => /Việc đầu tiên/.test(await text(m))), (await text(m)).slice(0, 500)); await m.screenshot({ path: `${OUT}/cu-thanh-tich.png` });
      const l = await local(m); ok('widget đang bật vẫn bật', OLD.every((k) => l.widgets.find((w) => w.kind === k)?.on), l.widgets.filter((w) => w.on)); ok('được giữ, khỏi mua', l.given.includes('sound'), l.given);
      await d.screenshot({ path: `${OUT}/cu-desk.png` }); ok('hiện trên desktop', await until(async () => /Âm nền|Mưa/.test(await text(d))), (await text(d)).slice(0, 300));
      await tab(m, 3); await m.getByText('Shop', { exact: true }).first().click(); await wait(900); await m.screenshot({ path: `${OUT}/cu-shop.png` }); ok('Shop ghi Đã có', /Đã có/.test(await text(m)));
      await turn(m, (x) => { x.widgets.find((w) => w.kind === 'sound').on = false; }); await turn(m, (x) => { x.widgets.find((w) => w.kind === 'sound').on = true; });
      ok('tắt đi bật lại được', (await local(m)).widgets.find((w) => w.kind === 'sound').on); ok('hiện lại trên desktop', await until(async () => /Âm nền|Mưa/.test(await text(d))));
    });
    await rm(data, { recursive: true, force: true }).catch(() => {});
  })(),
  (async () => {
    const data = dir('moi');
    await run('dữ liệu mới', 9403, moi, data, false, async (m, d) => {
      const l = await local(m); ok('chưa có widget nào được cho sẵn', l.given.length === 0, l.given);
      await tab(m, 3); await m.getByText('Shop', { exact: true }).first().click(); await wait(900); const t = await text(m); await m.screenshot({ path: `${OUT}/shop-1.png` });
      ok('chưa mở đảo: có sẵn 40 xu và nút Mở đảo', /\n40\n/.test(t) && /Mở đảo/.test(t), t.slice(0, 500)); ok('Shop có 10 widget và đồ làm đẹp', (await m.locator('section[aria-label="Shop"] button').count()) >= 10); ok('widget giúp làm việc không còn bán', !/Việc đang làm/.test(t));
      await act(m, { isle: { start: { sp: 'rua-reu' } } }); await wait(700);
      await m.getByText('Zét rủ nghỉ', { exact: true }).first().click(); await wait(900); await m.screenshot({ path: `${OUT}/shop-2.png` });
      const buy = m.locator('section[aria-label="Tiệm của Zét"]').getByRole('button', { name: /Mua/ }).first(); ok('có nút mua', await buy.isVisible().catch(() => false), await m.locator('section[aria-label="Tiệm của Zét"]').innerText());
      await buy.click(); await wait(1200); await m.screenshot({ path: `${OUT}/shop-3.png` }); ok('màn mừng', /Bật trong Cài đặt là widget hiện/.test(await text(m)));
      await m.getByRole('dialog').getByRole('button', { name: 'Bật trong Cài đặt' }).click(); await wait(1000); await m.screenshot({ path: `${OUT}/caidat-widget.png` }); const c = await text(m); ok('Cài đặt có nút Xem trong Shop', /Xem trong Shop/.test(c), c.slice(0, 400));
      await btn(m, 'Xem trong Shop', false).click(); await wait(900); ok('nút đó mở Shop', await m.locator('section[aria-label="Shop"]').isVisible());
      await turn(m, (x) => { x.widgets.find((w) => w.kind === 'break').on = true; x.widgets.find((w) => w.kind === 'break').desk = true; });
      await m.getByText('Zét rủ nghỉ', { exact: true }).first().click(); await wait(900); const back = m.locator('section[aria-label="Tiệm của Zét"]').getByRole('button', { name: /Trả/ }).first(); await back.click(); await wait(1200); await m.screenshot({ path: `${OUT}/shop-4.png` });
      ok('trả lại: nhận đủ 40 xu', /nhận lại 40 xu/.test(await text(m)), (await text(m)).slice(-400)); ok('trả lại: widget tắt', !(await local(m)).widgets.find((w) => w.kind === 'break').on);
      // MYSELF.md, không gọi AI
      await tab(m, 3); await m.getByText('Main', { exact: true }).first().click(); await wait(800); await m.screenshot({ path: `${OUT}/ho-so.png` });
      const go = m.getByRole('button', { name: /MYSELF/ }).first(); if (!(await go.isVisible().catch(() => false))) await btn(m, 'Sắp khối').click().catch(() => {}); await wait(500); await m.getByText(/MYSELF\.md/).first().click(); await wait(900);
      await m.locator('textarea[aria-label="Chữ viết về bạn"]').fill('# An\nThích làm đồ gỗ\n## Kinh nghiệm\n### Thợ mộc, Xưởng Tre\n2024 tới nay\n- Đóng bàn ghế\n## Kỹ năng\nBào gỗ, Đục mộng'); await wait(900); await m.screenshot({ path: `${OUT}/myself-1.png` });
      const see = await text(m); ok('xem trước chia ra khối', /Sẽ thành \d+ khối/.test(see), see.slice(-500)); await m.getByRole('button', { name: /Đưa \d+ khối vào trang/ }).first().click(); await wait(1200);
      const after = await text(m); ok('khối đã vào trang', /Xưởng Tre/.test(after) && /Bào gỗ/.test(after), after.slice(0, 600)); await m.screenshot({ path: `${OUT}/myself-2.png` });
      await btn(m, 'Hoàn tác').first().click(); ok('một lần Hoàn tác là về như cũ', await until(async () => !/Xưởng Tre|Bào gỗ|Thích làm đồ gỗ/.test(await text(m)), 5000), (await text(m)).slice(0, 500)); await m.screenshot({ path: `${OUT}/myself-hoan-tac.png` });
      await m.getByRole('button', { name: /MYSELF|Đưa file vào/ }).first().click(); await wait(700); await m.locator('textarea[aria-label="Chữ viết về bạn"]').fill('# An\nThích làm đồ gỗ\n## Kinh nghiệm\n### Thợ mộc, Xưởng Tre\n2024 tới nay\n- Đóng bàn ghế\n## Kỹ năng\nBào gỗ, Đục mộng'); await wait(900); await m.getByRole('button', { name: /Đưa \d+ khối vào trang/ }).first().click(); await wait(1200); ok('đưa vào lại được', /Xưởng Tre/.test(await text(m)));
      await m.getByRole('button', { name: /MYSELF/ }).first().click(); await wait(600); await m.getByText('Xuất ra', { exact: true }).first().click(); await wait(600); await m.screenshot({ path: `${OUT}/myself-xuat.png` }); { const c = await m.context().browser().newBrowserCDPSession(); await c.send('Browser.setDownloadBehavior', { behavior: 'default' }).catch((e) => console.log('tải về:', String(e).slice(0, 200))); } await btn(m, 'Lưu thành file .md').click(); await wait(500); console.log('lời báo lưu:', JSON.stringify((await text(m)).match(/Đang lưu[^\n]*|Chưa lưu[^\n]*/)?.[0] ?? null));
      const saved = await until(async () => { for (const f of await readdir(`${homedir()}/Downloads`)) if (/^MYSELF-blitzblitz.*\.md$/.test(f)) return await readFile(`${homedir()}/Downloads/${f}`, 'utf8'); }, 8000); ok('lưu ra file .md', saved && /Xưởng Tre/.test(saved), saved); await m.screenshot({ path: `${OUT}/myself-luu.png` });
    });
    await rm(data, { recursive: true, force: true }).catch(() => {});
  })(),
]);
await run('thanh widget và bánh xe', 9404, moi, dir('thanh'), false, async (m, d) => {
  await turn(m, (l) => { l.given = l.widgets.map((w) => w.kind); l.bar.keep = true; for (const w of l.widgets) if (!['year', 'weeks', 'line', 'loud', 'quick', 'break', 'strip', 'zet', 'game'].includes(w.kind)) { w.on = true; w.bar = true; w.desk = false; } });
  for (let i = 0; i < 4; i++) await act(m, { add: { title: `Viết báo cáo dài cho buổi họp với cả nhóm thiết kế số ${i}` } });
  await d.reload().catch(() => {}); await wait(2500);
  const over = await d.evaluate(() => { const h = document.querySelector('[data-bar-host]'); if (!h) return null; const b = h.getBoundingClientRect(); const out = []; for (const e of h.querySelectorAll('*')) { const r = e.getBoundingClientRect(); if (r.width && r.right > b.right + 1 && !e.closest('svg') && getComputedStyle(e).position !== 'absolute') out.push((e.closest('[data-widget]')?.dataset.widget ?? '?') + ':' + e.tagName); } return { n: h.querySelectorAll('[data-widget]').length, open: getComputedStyle(h).visibility, out: [...new Set(out)], names: [...h.querySelectorAll('[data-widget]')].map((x) => x.dataset.widget) }; });
  ok('thanh có đủ widget', over?.n >= 24, over); // Sáu cái chưa có gì để hiện thì tự ẩn ok('không widget nào tràn ngang', over && !over.out.length, over?.out); console.log('     ', JSON.stringify(over)?.slice(0, 700)); await d.screenshot({ path: `${OUT}/thanh.png` });
  for (const [i, y] of [900, 2000, 3200, 4600, 6200].entries()) { await d.evaluate((y) => { const s = [...document.querySelectorAll('[data-bar-host] *')].find((e) => e.scrollHeight > e.clientHeight + 200 && /auto|scroll/.test(getComputedStyle(e).overflowY)); if (s) s.scrollTop = y; }, y); await wait(300); await d.screenshot({ path: `${OUT}/thanh-${i + 1}.png`, clip: { x: 0, y: 0, width: 360, height: 1000 } }).catch(() => {}); }
  // bánh xe giờ
  await tab(m, 0); await wait(400); const r = await act(m, { add: { title: 'Thử bánh xe', time: 23 * 60 + 59 } }); await wait(700); await m.getByText('Thử bánh xe').first().click(); await wait(900); await m.screenshot({ path: `${OUT}/banh-xe-0.png` });
  await m.getByRole('button', { name: /23:59/ }).last().click().catch(() => {}); await wait(700); const giờ = m.getByText('Giờ', { exact: true }).first(); if (!(await m.locator('[data-wheel]').first().isVisible().catch(() => false))) await giờ.click().catch(() => {}); await wait(700); await m.screenshot({ path: `${OUT}/banh-xe-1.png` });
  const mid = (i) => m.locator('[data-wheel]').nth(i).locator('[data-mid]').innerText(); const w0 = m.locator('[data-wheel]').first(); ok('bánh xe hiện 23 và 59', (await mid(0)) === '23' && (await mid(1)) === '59', [await mid(0), await mid(1)]);
  await w0.hover(); await m.mouse.wheel(0, 120); await wait(900); ok('lăn quá 23 về 0', (await mid(0)) === '0', await mid(0)); await m.mouse.wheel(0, -120); await wait(900); ok('lăn ngược 0 về 23', (await mid(0)) === '23', await mid(0));
  await m.locator('[data-wheel]').nth(1).hover(); await m.mouse.wheel(0, 120); await wait(900); ok('phút quá 59 về 00', (await mid(1)) === '00', await mid(1));
  await w0.locator('[data-mid]').dblclick(); await wait(400); await m.keyboard.type('99'); await m.keyboard.press('Enter'); await wait(900); ok('bấm đúp gõ 99 thành 23', (await mid(0)) === '23', await mid(0)); await m.screenshot({ path: `${OUT}/banh-xe-2.png` });
  await m.keyboard.press('Escape'); await wait(400); ok('có nhóm Chưa có section', /Chưa có section/.test(await text(m)), (await text(m)).slice(0, 300));
});
await rm(dir('thanh'), { recursive: true, force: true }).catch(() => {});
console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0);
