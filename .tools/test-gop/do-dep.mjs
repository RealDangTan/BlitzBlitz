// node do-dep.mjs <exe bản trước> <exe mới>: xu của người dùng cũ, Shop đồ làm đẹp, hình nền, icon app, quà tới Level 70, thẻ Habit.
import { execFileSync } from 'node:child_process';
import { existsSync, writeFileSync } from 'node:fs';
import { ROOT } from '../pw/lib.mjs';
import { start, wait, until, ok, end, part, act, local, turn, text, stored, tab, day } from './chung.mjs';
const [cu, moi] = process.argv.slice(2), data = `${ROOT}/.tools/tmp/do-dep`;
let a = await start({ exe: cu, data, port: 9461 });
await part('bản cũ: làm việc nhiều ngày, chưa mở đảo', async () => {
  for (let i = 1; i <= 24; i++) { await act(a.m, { add: { title: `Việc cũ ${i}`, effort: 'half', plan: { start: day(-i), end: day(-i) } } }); }
  const t = (await stored(a.m, 'task')).filter((s) => JSON.stringify(s).includes('Việc cũ')); ok('có 24 việc', t.length === 24, `${t.length}`); for (const [i, x] of t.entries()) await act(a.m, { done: { id: x.id, on: day(-i - 1) } }); await wait(1200);
}); await a.done('bản cũ');
a = await start({ exe: moi, data, keep: true, port: 9462 }); const m = a.m, btn = (n) => m.getByRole('button', { name: n }).first();
const cua = async () => { await tab(m, 3); await m.getByText('Shop', { exact: true }).first().click(); await wait(900); };
const xu = async () => Number(((await m.locator('[role="status"][aria-label^="Bạn có"]').first().getAttribute('aria-label')) ?? '').replace(/\D/g, ''));
const pref = async () => JSON.stringify(await stored(m, 'prefs'));
const mon = async (item) => (await stored(m, 'decor')).find((s) => JSON.stringify(s).includes(`"${item}"`));
await part('Shop: người dùng cũ có xu ngay, khỏi mở đảo', async () => {
  await cua(); const n = await xu(); ok('có xu từ việc cũ', n > 400, `${n} xu`); await a.shot('dep-shop'); ok('có mục Xu đến từ đâu?', /Xu đến từ đâu\?/.test(await text(m)));
  await m.locator('section[aria-label="Xu đến từ đâu?"]').scrollIntoViewIfNeeded(); await wait(400); await a.shot('dep-xu-tu-dau');
});
await part('mua hình nền, treo lên, trả lại', async () => {
  await cua(); await m.getByText('Làm đẹp', { exact: true }).first().click(); await wait(600); await a.shot('dep-lam-dep'); const n = await xu(); await m.getByText('Cúc trắng', { exact: true }).first().click(); await wait(900); await m.locator('section[aria-label="Tiệm của Zét"]').getByRole('button', { name: /Mua/ }).first().click(); await wait(1500); await a.shot('dep-mua-xong');
  ok('màn mừng', /Treo lên là cả màn Tasks đổi cảnh/.test(await text(m))); await m.getByRole('dialog').getByRole('button', { name: 'Treo lên màn Tasks' }).click(); await wait(1200); ok('đã chọn hình nền', (await pref()).includes('hoa-cuc'), await pref()); await tab(m, 0); await a.shot('dep-nen-cuc'); ok('Tasks có hình nền', await m.locator('[data-wall]').first().isVisible());
  await cua(); ok('trừ đúng 120 xu', (await xu()) === n - 120, `${n} → ${await xu()}`); await m.getByText('Của bạn', { exact: true }).first().click(); await wait(500); await m.getByText('Cúc trắng', { exact: true }).first().click(); await wait(700); await btn(/Trả lại/).click(); await wait(1200);
  ok('nhận lại đủ xu', (await xu()) === n, `${await xu()}`); await tab(m, 0); ok('hình nền biến khỏi Tasks', (await m.locator('[data-wall]').count()) === 0);
});
await part('mua, dùng, trả từng loại còn lại', async () => {
  for (const [item, dat] of [['cover-ca-phe', null], ['look-airmail', null], ['wear-non-la', null], ['egg-ech-mua', null], ['icon-keo', 'keo']]) {
    try { await act(m, { isle: { buy: { item } } }); } catch (e) { ok(`mua ${item}`, false, String(e).slice(0, 200)); continue; }
    ok(`mua ${item}`, await mon(item)); if (dat) { await turn(m, (l) => { l.icon = dat; }); ok('icon Tiệm kẹo có file', await until(async () => existsSync(`${data}/icons/${dat}.ico`))); }
    await cua(); await m.getByText('Của bạn', { exact: true }).first().click(); await wait(400); await a.shot(`dep-cua-ban-${item}`); await act(m, { isle: { give_back: { decor: (await mon(item)).id } } }).then(() => ok(`trả ${item}`, true), (e) => ok(`trả ${item}`, false, String(e).slice(0, 200)));
  }
});
const ps = (s) => execFileSync('powershell', ['-NoProfile', '-Command', s], { encoding: 'utf8' }).trim();
const cuaSo = () => ps(`Add-Type 'using System;using System.Text;using System.Runtime.InteropServices;public class W{delegate bool F(IntPtr h,IntPtr l);[StructLayout(LayoutKind.Sequential)]struct R{public int a,b,c,d;}[DllImport("user32.dll")]static extern bool EnumWindows(F f,IntPtr l);[DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);[DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr h);[DllImport("user32.dll")]static extern bool GetWindowRect(IntPtr h,out R r);[DllImport("user32.dll")]static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,IntPtr l);public static string Big(uint id){IntPtr best=IntPtr.Zero;int max=0;EnumWindows((h,l)=>{uint p;R r;GetWindowThreadProcessId(h,out p);if(p==id&&IsWindowVisible(h)&&GetWindowRect(h,out r)){int s=(r.c-r.a)*(r.d-r.b);if(s>max){max=s;best=h;}}return true;},IntPtr.Zero);return best+" "+SendMessage(best,0x7f,(IntPtr)1,IntPtr.Zero);}}'; [W]::Big(${a.child.pid})`); // cửa sổ to nhất, kẻo trúng widget ghim ngoài desktop
await part('icon app trên Windows', async () => {
  await tab(m, 4); await wait(600); await a.shot('dep-cai-dat'); const truoc = cuaSo(); await turn(m, (l) => { l.icon = 'dem'; }); await wait(800); const sau = cuaSo(); ok('icon cửa sổ đổi', truoc !== sau && !/ 0$/.test(sau), `${truoc} → ${sau}`); ok('có file icon', existsSync(`${data}/icons/dem.ico`));
  ok('Cài đặt có Icon app và Hình nền', /Icon app/.test(await text(m)) && /Hình nền/.test(await text(m))); const chon = m.getByRole('button', { name: 'Chọn', exact: true }); await chon.nth(1).click(); await wait(800); await a.shot('dep-bang-icon'); ok('bảng có 20 icon', (await m.locator('[role="radiogroup"][aria-label="Icon app"] [role="radio"]').count()) === 20);
  await chon.nth(0).click(); await wait(800); await a.shot('dep-bang-nen'); const o = m.locator('[role="radiogroup"][aria-label="Hình nền"] [role="radio"]'); ok('bảng có nền trơn và 25 tấm', (await o.count()) === 26, `${await o.count()}`);
  await o.filter({ hasText: 'Dải ngân hà' }).click(); await wait(500); ok('tấm còn khóa thì nói Level', /Level 70/.test(await text(m))); ok('tấm còn khóa không được chọn', !(await pref()).includes('dai-ngan-ha')); await o.filter({ hasText: 'Đồi nắng' }).click(); await wait(500); ok('tấm có sẵn chọn được', (await pref()).includes('doi-nang'), await pref());
});
await part('hình nền ở mọi kiểu xem, sáng và tối', async () => {
  for (let i = 0; i < 14; i++) await act(m, { add: { title: `Chuẩn bị tài liệu cho buổi gặp khách số ${i}`, plan: { start: day(i % 6), end: day(i % 6) }, priority: ['none', 'low', 'medium', 'high'][i % 4] } }); await tab(m, 0);
  for (const mau of ['light', 'dark']) { await m.emulateMedia({ colorScheme: mau }); await wait(400); for (const k of ['List', 'Kanban', 'Priority Matrix', 'Calendar']) { const n = m.getByRole('button', { name: new RegExp(`^${k}`) }).or(m.getByRole('tab', { name: new RegExp(`^${k}`) })).or(m.getByRole('radio', { name: new RegExp(`^${k}`) })).first(); if (await n.isVisible().catch(() => false)) { await n.click(); await wait(900); } else console.log('   không thấy nút', k); await a.shot(`dep-xem-${mau}-${k.replace(/ /g, '')}`); } } await m.emulateMedia({ colorScheme: 'light' });
});
await part('trang Quà lên Level', async () => { await tab(m, 3); await m.getByRole('button', { name: 'Main', exact: true }).first().click(); await wait(600); await m.locator('section', { hasText: /Level/ }).getByRole('button', { name: 'Xem tất cả' }).first().click(); await wait(1000); await a.shot('dep-qua'); const t = await text(m); ok('có quà tới Level 70', /Dải ngân hà/.test(t), t.slice(0, 300)); });
await part('thẻ Habit hôm nay không đè chữ', async () => {
  const ten = ['Uống nước', 'Tập giãn cơ buổi sáng thật kỹ', 'Đọc sách trước khi ngủ', 'Nghiêng', 'Học tiếng Anh ba mươi phút mỗi ngày', 'Thiền', 'Viết nhật ký cảm ơn'], d = await a.page('desk-0');
  for (const n of [4, 7]) { await act(m, { save: ten.slice(0, n).map((name, i) => ({ kind: 'habit', body: { id: `h${i}`, created: Date.now() - 864e5, name, order: i, daily_goal: i === 0 ? 7 : 1 } })) }); if (n === 4) { for (let i = 0; i < 4; i++) await act(m, { press: { habit: 'h0', amount: 'full', on: null } }).catch((e) => ok('ghi habit', false, String(e).slice(0, 200))); await act(m, { press: { habit: 'h1', amount: 'full', on: null } }).catch(() => {}); await turn(m, (l) => { const w = l.widgets.find((x) => x.kind === 'habit'); w.on = true; w.desk = true; }); }
    await wait(1800); await a.shot(`dep-habit-${n}`, d);
    const loi = await d.evaluate((ten) => { const la = [...document.querySelectorAll('*')].filter((e) => !e.children.length && ten.some((t) => e.textContent.trim() === t)).map((e) => [e.textContent.trim(), e.getBoundingClientRect()]).filter(([, r]) => r.width); const out = []; la.forEach(([n, r], i) => la.slice(i + 1).forEach(([k, q]) => { if (Math.min(r.right, q.right) - Math.max(r.left, q.left) > 1 && Math.min(r.bottom, q.bottom) - Math.max(r.top, q.top) > 1) out.push(`${n} đè ${k}`); })); return { so: la.length, out }; }, ten);
    ok(`${n} habit: đủ tên, không đè nhau`, loi.so >= n && !loi.out.length, loi); }
});
await a.done('bản mới'); a = await start({ exe: moi, data, keep: true, port: 9463 });
await part('mở lại', async () => { ok('nhớ icon', (await local(a.m)).icon === 'dem'); await wait(500); ok('nhớ hình nền', await a.m.locator('[data-wall]').first().isVisible()); ok('cửa sổ vẫn mang icon đã chọn', !/ 0$/.test(cuaSo()), cuaSo()); });
await a.done('mở lại'); end();
