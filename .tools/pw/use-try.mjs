// Dùng app như một người mới: chào, thêm task, tick, habit, board, cài đặt, đóng mở lại.
//   node use-try.mjs            trong trình duyệt (ui/dist-demo, dữ liệu trống)
//   node use-try.mjs <exe>      trên app thật, dữ liệu riêng
import { serve, open, ROOT } from './lib.mjs';
import { app } from './real.mjs';
const exe = process.argv[2];
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;
const ok = (name, yes, more = '') => { if (!yes) bad++; console.log(yes ? 'ĐẠT ' : 'HỎNG', name, yes ? '' : more); };
const errors = [];
const watch = (p) => { p.setDefaultTimeout(5000); p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 400))); p.on('pageerror', (e) => errors.push(String(e).slice(0, 300))); };
const shot = (p, n) => p.screenshot({ path: `${ROOT}/.tools/tmp/use-${exe ? 'exe' : 'web'}-${n}.png` });
const step = async (name, f) => { try { ok(name, (await f()) !== false); } catch (e) { ok(name, false, String(e).split('\n').slice(0, 4).join(' ')); } };
const has = (p, text) => p.evaluate((t) => document.body.innerText.includes(t) || [...document.querySelectorAll('input, textarea')].some((e) => e.value.includes(t)), text);
const until = async (f, ms = 4000) => { for (const end = Date.now() + ms; Date.now() < end; await wait(100)) if (await f()) return true; return false; };
const tab = async (p, i) => { await p.locator('nav[aria-label="Màn chính"]').locator('a, button').nth(i).click(); await wait(500); };

async function first(p) {
  await step('chào: đổi sang tiếng Việt', async () => { const nut = p.getByRole('button', { name: 'Tiếng Việt', exact: true }); await p.locator('input').first().waitFor(); if (await nut.count()) { await nut.click(); await p.getByRole('button', { name: 'English', exact: true }).waitFor({ timeout: 15000 }); await wait(800); } });
  await step('chào: gõ tên', async () => { await p.locator('input').first().fill('An'); await p.getByText('Tiếp', { exact: true }).click(); });
  await step('chào: chọn nhân vật và màu', async () => { await p.getByLabel('Cún', { exact: true }).click(); await p.getByLabel('Cam', { exact: true }).click(); await shot(p, '1-chao'); await p.getByText('Tiếp', { exact: true }).click(); await p.getByText('Vào BlitzBlitz').click(); });
  await step('vào thẳng Inbox có việc mẫu', () => until(() => has(p, 'Đóng tiền điện')));
  await step('Zét mời xóa hay giữ việc mẫu', async () => { await p.getByText('Xóa việc mẫu').click(); return until(async () => !(await has(p, 'Đóng tiền điện'))); });
  const add = p.getByLabel('Add task', { exact: true });
  await step('thêm task bằng Enter', async () => { await add.click(); await p.keyboard.type('Mua sữa cho mèo'); await p.keyboard.press('Enter'); return until(() => p.getByRole('listitem').filter({ hasText: 'Mua sữa cho mèo' }).first().isVisible()); });
  await step('thêm liền task thứ hai', async () => { await p.keyboard.type('Gửi báo cáo'); await p.keyboard.press('Enter'); return until(() => p.getByRole('listitem').filter({ hasText: 'Gửi báo cáo' }).first().isVisible()); });
  await shot(p, '2-tasks');
  await step('tick xong thì có báo và hoàn tác được', async () => {
    await p.getByRole('listitem').filter({ hasText: 'Gửi báo cáo' }).first().getByLabel('Đánh dấu xong').click();
    if (!(await until(() => has(p, 'Hoàn tác')))) return false;
    await shot(p, '3-tick');
    await p.getByText('Hoàn tác').first().click();
    return until(() => p.getByRole('listitem').filter({ hasText: 'Gửi báo cáo' }).first().getByLabel('Đánh dấu xong').isVisible());
  });
  await step('tick lại', async () => { await wait(500); await p.getByRole('listitem').filter({ hasText: 'Gửi báo cáo' }).first().getByLabel('Đánh dấu xong').click(); await wait(800); });
  await step('mở task và ghi chú', async () => {
    await p.getByRole('listitem').filter({ hasText: 'Mua sữa cho mèo' }).first().getByRole('button').nth(1).click();
    await wait(600); await shot(p, '4-mo-task');
    const ok = await p.getByLabel('Tên task').first().isVisible();
    await p.keyboard.press('Escape'); await wait(300);
    return ok;
  });
  for (const view of ['Kanban', 'Priority Matrix', 'Calendar', 'List']) {
    await step(`kiểu xem ${view}`, async () => { await p.getByLabel(view, { exact: true }).click(); await wait(500); await shot(p, `5-${view.split(' ')[0]}`); return has(p, 'Mua sữa cho mèo').then((x) => x || view === 'Calendar' || view === 'Priority Matrix'); });
  }
  await step('Board mở được', async () => { await tab(p, 2); await shot(p, '6-board'); });
  await step('Habit mở được', async () => { await tab(p, 1); await shot(p, '7-habit'); });
  await step('Cài đặt mở được', async () => { await tab(p, 4); await shot(p, '8-caidat'); return has(p, 'Mở cùng Windows'); });
  await step('Profile có tên', async () => { await tab(p, 3); await shot(p, '9-profile'); return has(p, 'An'); });
  await tab(p, 0);
}
const again = (p) => step('mở lại vẫn còn task, không chào nữa', async () => { const there = await until(() => has(p, 'Mua sữa cho mèo'), 8000); await shot(p, '10-mo-lai'); return there; });

if (exe) {
  let a = await app({ exe });
  try { const p = await a.page('main'); watch(p); await until(() => p.evaluate(() => document.querySelectorAll('input').length > 0), 15000); await first(p); await wait(1500); const d = await a.page('desk-0', 5000).catch(() => null); ok('có cửa sổ desktop', d); if (d) { watch(d); await shot(d, '11-desk'); } } finally { await a.close(); }
  console.log(a.said.join(''));
  a = await app({ exe, keep: true });
  try { const p = await a.page('main'); watch(p); await again(p); } finally { await a.close(); }
} else {
  const site = await serve(`${ROOT}/${process.env.SITE ?? "ui/dist-demo"}`); const b = await open();
  const p = await b.newPage({ viewport: { width: 1280, height: 690 } }); watch(p);
  await p.goto(`http://127.0.0.1:${site.port}/`); await p.waitForSelector('input');
  await first(p); await p.reload(); await wait(1500); await again(p);
  await b.close(); site.close();
}
ok('không có lỗi console', !errors.length, [...new Set(errors)].join('\n   '));
console.log(bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
