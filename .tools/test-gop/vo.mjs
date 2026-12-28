// Thử vỏ app thật: lệnh dữ liệu, cửa sổ, lớp trên desktop. Không cần giao diện.
import { app } from 'file:///D:/AITHUCCHIEN/BlitzBlitz/.tools/pw/real.mjs';
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;
const ok = (name, yes, more = '') => { if (!yes) bad++; console.log(yes ? 'ĐẠT ' : 'HỎNG', name, more); };
const call = (p, cmd, args = {}) => p.evaluate(([c, a]) => window.__TAURI__.core.invoke(c, a).then((v) => ({ v }), (e) => ({ e })), [cmd, args]);
let a = await app({ exe: 'D:/AITHUCCHIEN/BlitzBlitz/dist/moi/BlitzBlitz.exe', data: 'C:/Users/ADMIN/AppData/Local/Temp/claude/s/931003877803/scratchpad/du-lieu-vo', port: 9391 });
try {
  const main = await a.page('main');
  ok('cửa sổ chính mở', true, await main.url());
  console.log('cửa sổ chính', JSON.stringify(await main.evaluate(() => [innerWidth, innerHeight, devicePixelRatio, screenX, screenY])));
  const open = await call(main, 'open');
  ok('đọc dữ liệu', open.v, JSON.stringify(open.e ?? Object.keys(open.v)).slice(0, 300));
  await main.evaluate(() => { window.heard = []; return window.__TAURI__.event.listen('blitz', (e) => window.heard.push(e.payload), { target: 'main' }); });
  const add = await call(main, 'act', { action: { add: { title: 'Thử vỏ app' } } });
  ok('thêm task', add.v, JSON.stringify(add).slice(0, 300));
  await wait(400);
  ok('có báo thay đổi', (await main.evaluate(() => window.heard.length)) > 0, JSON.stringify(await main.evaluate(() => window.heard)).slice(0, 200));
  const roots = await call(main, 'roots');
  ok('liệt kê ổ đĩa', roots.v?.length, JSON.stringify(roots).slice(0, 200));
  for (const cmd of ['backup_now', 'backups', 'pairing', 'ai_state', 'voice_pack', 'due', 'desk']) {
    const r = await call(main, cmd);
    ok(cmd, !('e' in r), JSON.stringify(r).slice(0, 260));
  }
  await wait(3000);
  const names = [];
  for (const p of a.pages()) names.push(await a.label(p));
  console.log('cửa sổ:', names.join(', '));
  const desk = await a.page('desk-0', 4000).catch((e) => console.log(e.message));
  if (desk) {
    console.log('desk', JSON.stringify(await call(desk, 'desk')), JSON.stringify(await desk.evaluate(() => [innerWidth, innerHeight, devicePixelRatio])));
    const info = (await call(desk, 'desk')).v;
    ok('tỉ lệ khớp với trang', Math.abs(info.scale - (await desk.evaluate(() => devicePixelRatio))) < 0.01);
    const r = await call(desk, 'hit', { zones: [[20, 20, 200, 100]], hold: false });
    ok('đặt vùng nhận chuột', !('e' in r), JSON.stringify(r));
  }
} finally {
  await a.close();
}
// Mở lại: dữ liệu còn nguyên.
a = await app({ exe: 'D:/AITHUCCHIEN/BlitzBlitz/dist/moi/BlitzBlitz.exe', data: 'C:/Users/ADMIN/AppData/Local/Temp/claude/s/931003877803/scratchpad/du-lieu-vo', port: 9391, keep: true });
try {
  const main = await a.page('main');
  const open = await call(main, 'open');
  ok('mở lại còn dữ liệu', JSON.stringify(open.v ?? open.e).includes('Thử vỏ app'));
} finally { await a.close(); }
console.log(a.said.join(''), bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
