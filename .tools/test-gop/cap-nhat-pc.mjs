// node cap-nhat-pc.mjs <bộ cài cũ> <bộ cài mới> <bản cũ> <bản mới>: cài bản cũ thật, rồi để app tự lên bản mới. CHỈ chạy trên máy của GitHub, vì nó cài app.
import { app } from '../pw/real.mjs';
import { ROOT } from '../pw/lib.mjs';
import { serve, CUA } from './tin.mjs';
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, readdirSync, mkdirSync } from 'node:fs';
if (!process.env.GITHUB_ACTIONS) { console.error('Bài này cài đè app, chỉ chạy trên GitHub.'); process.exit(1); }
const [cu, moi, tu, len] = process.argv.slice(2);
const wait = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0;
const ok = (n, g, m = '') => { if (!g) bad++; console.log(g ? 'đạt ' : 'HỎNG', '|', n, '|', m); };
const until = async (f, ms) => { for (const e = Date.now() + ms; Date.now() < e; await wait(300)) { const r = await f(); if (r) return r; } return null; };
const ps = (c) => { try { return execFileSync('powershell', ['-NoProfile', '-Command', c], { encoding: 'utf8' }).trim(); } catch (e) { return String(e.stdout ?? e); } };
const dir = `${process.env.LOCALAPPDATA}\\BlitzBlitz`, exe = `${dir}\\BlitzBlitz.exe`, data = `${ROOT}/.tools/tmp/cap-nhat`; mkdirSync(`${ROOT}/.tools/tmp`, { recursive: true });
const ban = () => ps(`(Get-Item '${exe}').VersionInfo.ProductVersion`), chay = () => ps(`(Get-Process BlitzBlitz -ErrorAction SilentlyContinue).Id -join ','`);
const lnk = () => ps(`Get-ChildItem "$env:APPDATA\\Microsoft\\Windows\\Start Menu\\Programs","$env:USERPROFILE\\Desktop" -Recurse -Filter *Blitz*.lnk | % { $_.FullName }`);
console.log('cài bản cũ:', spawnSync(cu, ['/S'], { timeout: 120000 }).status); await until(() => existsSync(exe), 30000); ok('bản cũ đã cài', ban().startsWith(tu), ban()); const loi = lnk(); console.log('lối tắt:', loi);
const state = { version: len, files: { windows: moi }, lech: true }; const web = await serve(state); process.env.BLITZ_UPDATE = `http://127.0.0.1:${CUA}`;
let a = await app({ exe, data, port: 9460 }), p = await a.page('main'); const errs = [];
const call = (c, x = {}) => p.evaluate(([c, x]) => window.__TAURI__.core.invoke(c, x).then((v) => ({ v }), (e) => ({ e: JSON.stringify(e) })), [c, x]);
const shot = (n) => p.screenshot({ path: `${ROOT}/.tools/tmp/cap-nhat-${n}.png` }).catch(() => {});
const the = () => p.locator('section[aria-label="Có bản mới"]'), chu = () => the().innerText({ timeout: 400 }).catch(() => '');
try {
  await wait(1500); await p.locator('input').first().fill('An'); await p.getByText('Tiếp', { exact: true }).click(); await wait(800); if (!(await p.getByText('Vào BlitzBlitz').count())) await p.getByText('Tiếp', { exact: true }).click(); await p.getByText('Vào BlitzBlitz').click(); await wait(1500);
  let r = await call('update_check'); ok('tin sai chữ ký: từ chối, không hiện thẻ', !!r.e && !(await chu()), r.e);
  state.lech = false; state.hong = true; r = await call('update_check'); ok('file hỏng: bỏ, có câu báo', /hỏng/.test(r.e ?? ''), r.e); ok('chưa tải được thì không ghi là đã sẵn sàng', !/sẵn sàng cài/.test(await chu()), (await chu()).replace(/\n/g, ' / '));
  state.version = tu; r = await call('update_check'); ok('bản bằng bản đang dùng: không mời', r.v === false && (await until(async () => !(await chu()), 3000)), JSON.stringify(r) + (await chu()));
  state.version = len; state.hong = false; r = await call('update_check'); ok('có bản mới, tải xong', r.v === true && (await until(async () => /sẵn sàng cài/.test(await chu()), 3000)), (await chu()).replace(/\n/g, ' / ') + JSON.stringify(r)); await shot('the');
  await the().getByRole('button', { name: 'Để sau' }).click(); await wait(500); ok('Để sau: thẻ mất', !(await chu())); await a.close(); await wait(1000);
  a = await app({ exe, data, port: 9460, keep: true }); p = await a.page('main'); ok('mở lại: tự hỏi, thẻ hiện lại', await until(async () => /sẵn sàng cài/.test(await chu()), 30000), web.asked.length + ' lượt hỏi');
  await call('act', { action: { add: { title: 'Việc trước khi cập nhật' } } });
  // Một lời nhắc rơi đúng lúc đang cài: app mở lại phải nhắc bù.
  const t = new Date(Math.ceil((Date.now() + 5000) / 60000) * 60000); await call('act', { action: { add: { title: 'Nhắc lúc đang cài', time: t.getHours() * 60 + t.getMinutes() } } });
  while (Date.now() < +t - 3000) await wait(200);
  const pid = a.child.pid; await the().getByRole('button', { name: 'Cập nhật' }).click({ timeout: 5000 }); const t0 = Date.now();
  ok('app cũ tắt', await until(() => a.gone() !== null, 60000), `${((Date.now() - t0) / 1000).toFixed(1)}s`);
  const lai = await until(() => { const i = chay(); return i && !i.split(',').includes(String(pid)) && ban().startsWith(len) && i; }, 120000);
  ok('tự mở lại bằng bản mới', !!lai, `${((Date.now() - t0) / 1000).toFixed(1)}s | ${ban()} | pid ${chay()}`); await wait(4000); ok('mở lại rồi vẫn sống', !!chay());
  ok('lối tắt còn nguyên', lnk() === loi, lnk()); ok('Windows ghi đúng số bản', ps(`Get-ItemProperty HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\* | ? DisplayName -eq BlitzBlitz | % DisplayVersion`).startsWith(len));
  ok('đã sao lưu trước khi cài', existsSync(`${data}/backups`) && readdirSync(`${data}/backups`).length > 0, existsSync(`${data}/backups`) && readdirSync(`${data}/backups`).join(' '));
  // Bản mở lại có cùng biến môi trường thì nối thẳng vào nó; không thì đóng rồi mở lại với đúng dữ liệu đó.
  const cung = await fetch('http://127.0.0.1:9460/json').then((r) => r.ok, () => false); console.log('bản mở lại dùng đúng dữ liệu thử:', cung);
  ps('Stop-Process -Name BlitzBlitz -Force'); await wait(1500); a = await app({ exe, data, port: 9461, keep: true }); p = await a.page('main');
  const l = (await call('open')).v?.stored ?? []; ok('dữ liệu còn đủ', l.some((s) => JSON.stringify(s).includes('Việc trước khi cập nhật')) && l.some((s) => JSON.stringify(s).includes('Nhắc lúc đang cài')));
  const d = await a.page('desk-0'); const nhac = async () => (await d.locator('[role=alertdialog]').first().innerText({ timeout: 400 }).catch(() => '')).includes('Nhắc lúc đang cài'); ok('lời nhắc rơi vào lúc cài vẫn hiện', await until(nhac, 15000)); await p.screenshot({ path: `${ROOT}/.tools/tmp/cap-nhat-sau.png` }).catch(() => {});
  r = await call('update_check'); console.log('bản mới hỏi trang giả (khóa thật, nên phải từ chối):', JSON.stringify(r)); ok('bản thật không tin khóa thử', !!r.e, r.e); console.log('máy chủ:', web.asked.join(' '));
} catch (e) { ok('chạy hết bài', false, String(e).slice(0, 600)); await shot('loi'); console.log(a.said.join('').slice(-800)); }
await a.close().catch(() => {}); web.stop(); console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0);
