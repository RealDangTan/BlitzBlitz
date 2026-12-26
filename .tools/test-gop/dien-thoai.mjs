// node dien-thoai.mjs: thử lời nhắc trên máy Android ảo đang mở, app đã cài (bản debug x86_64). Việc giả hẹn sau khoảng 1 phút.
// Chạy trên GitHub, xem .github/workflows/thu-dien-thoai.yml. Múi giờ của lệnh này và của máy ảo phải như nhau.
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
const APP = 'app.blitzblitz', ANH = '.tools/tmp/dien-thoai';
mkdirSync(ANH, { recursive: true });
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const adb = (...a) => { try { return execFileSync('adb', a, { encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'pipe'] }); } catch (e) { return `${e.stdout ?? ''}${e.stderr ?? ''}`; } };
const sh = (c) => adb('shell', c);
let bad = 0;
const ok = (name, good, more = '') => { if (!good) bad++; console.log(good ? 'đạt ' : 'HỎNG', '|', name, '|', more); };
const shot = (name) => { try { writeFileSync(`${ANH}/${name}.png`, execFileSync('adb', ['exec-out', 'screencap', '-p'], { maxBuffer: 1 << 28 })); } catch {} };
const front = () => (sh('dumpsys activity activities').match(/topResumedActivity=.*? (\S+\/\S+)/) ?? [])[1] ?? '';
const sheet = () => front().includes('RemindActivity');
/** Thông báo của app mang tên này: cả đoạn Android kể về nó. */
const note = (title) => sh('dumpsys notification --noredact').split(/(?=NotificationRecord\()/).find((s) => s.includes(`pkg=${APP}`) && s.includes(title));
const nodes = () => { sh('uiautomator dump /sdcard/man.xml'); return [...sh('cat /sdcard/man.xml').matchAll(/<node [^>]*>/g)].map(([s]) => { const g = (k) => (s.match(new RegExp(` ${k}="([^"]*)"`)) ?? [])[1] ?? ''; const b = g('bounds').match(/\d+/g)?.map(Number) ?? [0, 0, 0, 0]; return { say: g('text') || g('content-desc'), b }; }); };
const press = async (say) => { for (let i = 0; i < 4; i++) { const n = nodes().find((x) => x.say === say); if (n) { sh(`input tap ${(n.b[0] + n.b[2]) >> 1} ${(n.b[1] + n.b[3]) >> 1}`); return true; } await wait(800); } return false; };

let ws, seq = 0; const wait4 = new Map();
async function join() {
  ws?.close(); ws = null;
  sh(`am start -n ${APP}/.MainActivity`);
  for (let i = 0; i < 60; i++) {
    await wait(1000);
    const pid = sh(`pidof ${APP}`).trim(); if (!pid) continue;
    adb('forward', 'tcp:9333', `localabstract:webview_devtools_remote_${pid}`);
    const page = await fetch('http://127.0.0.1:9333/json').then((r) => r.json()).then((l) => l.find((p) => p.type === 'page')).catch(() => null);
    if (!page) continue;
    ws = new WebSocket(page.webSocketDebuggerUrl);
    await new Promise((y, n) => { ws.onopen = y; ws.onerror = n; });
    ws.onmessage = (m) => { const d = JSON.parse(m.data); wait4.get(d.id)?.(d); wait4.delete(d.id); };
    if (await run('!!window.__TAURI__?.core').catch(() => false)) return;
  }
  throw new Error('không nối được vào app');
}
const run = (js) => new Promise((y, n) => { const id = ++seq; wait4.set(id, (d) => d.result?.exceptionDetails ? n(new Error(JSON.stringify(d.result.exceptionDetails).slice(0, 400))) : y(d.result?.result?.value)); ws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression: js, awaitPromise: true, returnByValue: true } })); setTimeout(() => n(new Error('app không trả lời')), 20000); });
const call = (cmd, args) => run(`window.__TAURI__.core.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args ?? {})}).catch(e => { throw new Error(JSON.stringify(e)) })`);
const stored = async (title) => (await call('open')).stored.map((s) => JSON.stringify(s)).filter((s) => s.includes(title));
const two = (n) => String(n).padStart(2, '0');
/** Hẹn việc ở phút tròn kế tiếp còn cách ít nhất 25 giây. */
async function add(title, more = {}) {
  const t = new Date(Math.ceil((Date.now() + 25000) / 60000) * 60000), d = `${t.getFullYear()}-${two(t.getMonth() + 1)}-${two(t.getDate())}`;
  await call('act', { action: { add: { title, plan: { start: d, end: d }, time: t.getHours() * 60 + t.getMinutes(), ...more } } });
  await wait(3500);
  return +t;
}
/** Đợi thông báo hiện, trả về trễ mấy giây so với giờ hẹn. */
async function came(at, title) { while (Date.now() < at - 1500) await wait(500); while (Date.now() < at + 25000) { if (note(title)) return ((Date.now() - at) / 1000).toFixed(1); await wait(700); } return null; }
const home = () => sh('input keyevent KEYCODE_HOME');
const buttons = (title) => { const s = note(title) ?? ''; return ['Xong', '10 phút', '1 tiếng'].filter((b) => s.includes(`"${b}"`)); };
const part = async (name, f) => { console.log(`\n== ${name}`); try { await f(); } catch (e) { ok(name, false, String(e).slice(0, 400)); shot(`loi-${bad}`); } };

console.log('máy:', sh('getprop ro.build.version.release').trim(), '| giờ máy ảo', sh('date').trim(), '| giờ ở đây', new Date().toString().slice(0, 33));
sh(`pm grant ${APP} android.permission.POST_NOTIFICATIONS`);
for (const op of ['SYSTEM_ALERT_WINDOW', 'GET_USAGE_STATS', 'USE_FULL_SCREEN_INTENT']) sh(`appops set ${APP} ${op} allow`);
await join(); await wait(3000); shot('0-app');

await part('ở màn hình chính: có tấm nhắc, bấm Xong trên tấm', async () => {
  const at = await add('Viec man hinh chinh'); home();
  const late = await came(at, 'Viec man hinh chinh'); ok('có thông báo', late !== null, `trễ ${late}s`);
  await wait(3000); ok('tấm nhắc tự hiện', sheet(), front()); shot('1-man-hinh-chinh');
  ok('ba nút trên thông báo', buttons('Viec man hinh chinh').length === 3, buttons('Viec man hinh chinh').join(', '));
  ok('bấm Xong trên tấm', await press('Xong')); await wait(2500);
  ok('tấm đóng, thông báo mất', !sheet() && !note('Viec man hinh chinh'), front());
});

await part('đang ở app khác: chỉ thông báo, bấm Xong khi app đã tắt', async () => {
  await join(); console.log('việc vừa xong:', (await stored('Viec man hinh chinh')).join('\n').slice(0, 600));
  const at = await add('Viec o app khac'); home(); await wait(1500); sh('am start -a android.settings.SETTINGS'); await wait(2500);
  sh(`am kill ${APP}`); ok('app đã tắt hẳn', !sh(`pidof ${APP}`).trim());
  const late = await came(at, 'Viec o app khac'); ok('có thông báo', late !== null, `trễ ${late}s`);
  await wait(3000); ok('không đè lên app khác', !sheet(), front()); shot('2-app-khac');
  sh('cmd statusbar expand-notifications'); await wait(1500); shot('2-keo-xuong');
  ok('bấm Xong trên thông báo', await press('Xong')); await wait(3000);
  ok('thông báo mất', !note('Viec o app khac')); sh('cmd statusbar collapse');
  await join(); console.log('sau khi bấm:', (await stored('Viec o app khac')).join('\n').slice(0, 600));
});

await part('nút 10 phút trên thông báo', async () => {
  const at = await add('Viec bao lai'); home(); await wait(1500); sh('am start -a android.settings.SETTINGS'); await wait(1500);
  ok('có thông báo', (await came(at, 'Viec bao lai')) !== null); await wait(3000);
  sh('cmd statusbar expand-notifications'); await wait(1500);
  ok('bấm 10 phút', await press('10 phút')); await wait(4000); ok('thông báo mất', !note('Viec bao lai')); sh('cmd statusbar collapse');
  const alarms = sh('dumpsys alarm').split('\n').filter((l) => l.includes(APP) && /RTC_WAKEUP/.test(l)); ok('đã hẹn lại', alarms.length > 0, alarms[0]?.trim().slice(0, 160));
  await join(); console.log((await stored('Viec bao lai')).join('\n').slice(0, 600));
});

await part('máy tắt màn hình và khóa: có tấm nhắc', async () => {
  const at = await add('Viec luc khoa may'); home(); await wait(1000); sh('input keyevent KEYCODE_SLEEP');
  const late = await came(at, 'Viec luc khoa may'); ok('có thông báo', late !== null, `trễ ${late}s`);
  await wait(4000); ok('tấm nhắc hiện, màn hình sáng', sheet() && /mWakefulness=Awake/.test(sh('dumpsys power')), front()); shot('3-khoa-may');
  await press('Xong'); await wait(1500); sh('input keyevent KEYCODE_WAKEUP'); sh('wm dismiss-keyguard'); await wait(1500);
});

await part('chưa cho "Truy cập dữ liệu sử dụng": vẫn có thông báo', async () => {
  sh(`appops set ${APP} GET_USAGE_STATS ignore`); await join(); await wait(1500); shot('4-hoi-quyen');
  const at = await add('Viec thieu quyen'); shot('4-hoi-quyen-sau'); home();
  const late = await came(at, 'Viec thieu quyen'); ok('có thông báo', late !== null, `trễ ${late}s`);
  await wait(3000); ok('không có tấm nhắc', !sheet(), front());
});

await part('việc xong trước giờ thì không nhắc', async () => {
  await join(); const at = await add('Viec xong som');
  const id = (await call('open')).stored.find((s) => s.kind === 'task' && JSON.stringify(s.fields).includes('Viec xong som')).id;
  await call('act', { action: { done: { id, on: null } } });
  await wait(3000); home(); while (Date.now() < at + 6000) await wait(500);
  ok('không nhắc', !note('Viec xong som'));
});

console.log('\nlog của app:\n' + adb('logcat', '-d', '-s', 'BlitzRemind:*', 'BlitzWidget:*', 'AndroidRuntime:E').split('\n').slice(-60).join('\n'));
console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0);
