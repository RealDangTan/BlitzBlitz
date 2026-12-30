// node dien-thoai.mjs: thử lời nhắc trên máy Android ảo đang mở, app đã cài (bản debug x86_64). Việc giả hẹn sau khoảng 1 phút.
// Chạy trên GitHub, xem .github/workflows/thu-dien-thoai.yml. Múi giờ của lệnh này và của máy ảo phải như nhau.
import { execFileSync } from 'node:child_process';
import { readFileSync, mkdirSync, writeFileSync } from 'node:fs';
const APP = 'app.blitzblitz', ANH = '.tools/tmp/dien-thoai';
mkdirSync(ANH, { recursive: true });
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const adb = (...a) => { try { return execFileSync('adb', a, { encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'pipe'] }); } catch (e) { return `${e.stdout ?? ''}${e.stderr ?? ''}`; } };
const sh = (c) => adb('shell', c);
let bad = 0;
const ok = (name, good, more = '') => { if (!good) bad++; console.log(good ? 'đạt ' : 'HỎNG', '|', name, '|', more); };
const shot = (name) => { try { writeFileSync(`${ANH}/${name}.png`, execFileSync('adb', ['exec-out', 'screencap', '-p'], { maxBuffer: 1 << 28 })); } catch {} };
// Widget và thông báo mở thẳng AppActivity. Trước bản 1.2.0 nó tên là MainActivity; từ 1.2.0 tên đó chỉ là cửa của icon gốc, đổi icon thì bị tắt.
const MAN = /\.icon\./.test(sh(`dumpsys package ${APP}`)) ? '.AppActivity' : '.MainActivity';
const front = () => (sh('dumpsys activity activities').match(/topResumedActivity=.*? (\S+\/\S+)/) ?? [])[1] ?? '';
const sheet = () => front().includes('RemindActivity');
/** Thông báo của app mang tên này: cả đoạn Android kể về nó. */
const note = (title) => sh('dumpsys notification --noredact').split(/(?=NotificationRecord\()/).find((s) => s.includes(`pkg=${APP}`) && s.includes(title));
const nodes = () => { sh('uiautomator dump /sdcard/man.xml'); return [...sh('cat /sdcard/man.xml').matchAll(/<node [^>]*>/g)].map(([s]) => { const g = (k) => (s.match(new RegExp(` ${k}="([^"]*)"`)) ?? [])[1] ?? ''; const b = g('bounds').match(/\d+/g)?.map(Number) ?? [0, 0, 0, 0]; return { say: g('text') || g('content-desc'), b }; }); };
const press = async (say) => { for (let i = 0; i < 4; i++) { const n = nodes().find((x) => x.say === say); if (n) { sh(`input tap ${(n.b[0] + n.b[2]) >> 1} ${(n.b[1] + n.b[3]) >> 1}`); return true; } await wait(800); } return false; };

/** Kể lại những gì Android làm với app gần đây. */
const ky = (n = 90) => console.log(adb('logcat', '-b', 'all', '-d').split('\n').filter((l) => /blitz|RustStd/i.test(l) && /am_|wm_|ActivityManager|ActivityTaskManager|Zygote|AndroidRuntime|RustStd|libc|Keep|WindowManager/.test(l)).slice(-n).map((l) => 'KY ' + l.slice(0, 260)).join('\n') + '\n' + sh(`dumpsys activity exit-info ${APP}`).split('\n').filter((l) => /timestamp|reason|description/.test(l)).slice(0, 12).map((l) => 'KY exit-info ' + l.trim().slice(0, 240)).join('\n'));
let ws, seq = 0; const wait4 = new Map();
const pages = () => fetch('http://127.0.0.1:9333/json').then((r) => r.json()).then((l) => l.filter((p) => p.type === 'page')).catch(() => []);
/** Nối vào trang của app. `mo` là false thì chỉ nối, không tự mở app, để không che mất lần app đã văng. */
async function join(mo = true) {
  ws?.close(); ws = null;
  const mot = mo ? sh(`am start -W -n ${APP}/${MAN}`).trim().replace(/\s+/g, ' ') : '';
  for (let i = 0; i < 60; i++) {
    await wait(1000);
    const pid = sh(`pidof ${APP}`).trim(); if (!pid) continue;
    adb('forward', 'tcp:9333', `localabstract:webview_devtools_remote_${pid}`);
    // Màn vừa bị hủy có thể còn trang cũ một lúc: lấy trang đang hiện.
    for (const page of await pages()) {
      ws?.close(); ws = new WebSocket(page.webSocketDebuggerUrl);
      if (!(await new Promise((y) => { ws.onopen = () => y(true); ws.onerror = () => y(false); }))) continue;
      ws.onmessage = (m) => { const d = JSON.parse(m.data); wait4.get(d.id)?.(d); wait4.delete(d.id); };
      if (await run(`!!window.__TAURI__?.core && (${i > 20} || document.visibilityState === 'visible')`).catch(() => false)) return;
    }
  }
  console.log(`KY am start: ${mot} | trước mặt ${front()} | trang ${(await pages()).map((p) => p.url + ' ' + p.description).join(' ; ')}`); ky(); throw new Error('không nối được vào app');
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
/** Số lần Android tắt app chỉ vì tiến trình của dịch vụ Google chết: trang web trong app mượn phông chữ của nó. Máy ảo mới mở hay bị một lần. */
const google = () => (sh(`dumpsys activity exit-info ${APP}`).match(/depends on provider com\.google\.android\.gms/g) ?? []).length;
/** PHAN là mẫu tên những phần cần chạy, bỏ trống thì chạy hết. */
const part = async (name, f) => { if (process.env.PHAN && !new RegExp(process.env.PHAN).test(name)) return; for (let lan = 1; ; lan++) {
    console.log(`\n== ${name}${lan > 1 ? ', chạy lại' : ''}`); const cu = bad, g = google();
    try { await f(); } catch (e) { ok(name, false, String(e).slice(0, 400)); shot(`loi-${bad}`); }
    if (bad === cu || google() === g || lan === 3) return;
    console.log(`MÁY ẢO: dịch vụ Google tự tắt và Android tắt app theo giữa phần này, nên ${bad - cu} chỗ hỏng ở trên không tính. Chạy lại cả phần.`); bad = cu;
  }
};

console.log('máy:', sh('getprop ro.build.version.release').trim(), '| giờ máy ảo', sh('date').trim(), '| giờ ở đây', new Date().toString().slice(0, 33));
sh('settings put global hide_error_dialogs 1'); // máy ảo chậm, hộp "isn't responding" của app khác che mất màn
sh(`pm grant ${APP} android.permission.POST_NOTIFICATIONS`);
for (const op of ['SYSTEM_ALERT_WINDOW', 'GET_USAGE_STATS', 'USE_FULL_SCREEN_INTENT']) sh(`appops set ${APP} ${op} allow`);
await join(); await wait(3000); shot('0-app');

/** Bấm nút đầu tiên đang thấy có đúng chữ này. */
const tapAt = async (js) => { const at = await run(`(() => { const e = ${js}; if (!e) return null; const r = e.getBoundingClientRect(); return [(r.x + r.width / 2) * devicePixelRatio, (r.y + r.height / 2) * devicePixelRatio]; })()`); if (at) sh(`input tap ${at[0] | 0} ${at[1] | 0}`); return !!at; };
/** Chạm thật: Android bỏ qua lịch sử của những trang mở ra mà không có cú chạm nào, nên bấm bằng lệnh thì nút Back sai. */
const click = (re) => tapAt(`[...document.querySelectorAll('button, a')].find((e) => { const r = e.getBoundingClientRect(); return r.width && r.x >= 0 && r.y >= 0 && ${re}.test((e.getAttribute('aria-label') || e.innerText || '').trim()); })`);
const tabAt = (i) => tapAt(`document.querySelectorAll('nav[aria-label="Màn chính"] a, nav[aria-label="Màn chính"] button')[${i}]`);
const until = async (js, ms = 8000) => { for (const e = Date.now() + ms; Date.now() < e; await wait(300)) if (await run(js).catch(() => false)) return true; return false; };
/** Nút ba gạch ở góc trái trên, mở ngăn kéo. */
const drawer = () => tapAt(`[...document.querySelectorAll('button')].find((e) => { const r = e.getBoundingClientRect(); return r.width && r.x >= 0 && r.x < 30 && r.y < 110; })`);
/** Qua màn chào của lần mở đầu. */
/** Hộp "isn't responding" của app khác (máy ảo chậm) che cả màn: bấm Wait cho nó đi. Hộp của chính app thì để nguyên, vì đó là lỗi thật. */
const gat = async () => { for (let i = 0; i < 4 && /Application Not Responding/.test(sh('dumpsys window windows')); i++) { const n = nodes(), minh = n.some((x) => /BlitzBlitz.*(isn't responding|không phản hồi)/i.test(x.say)); if (minh) { ok('app không bị treo', false, 'Android báo BlitzBlitz không phản hồi'); return; } const w = n.find((x) => /^Wait$/.test(x.say)); if (!w) return; console.log('MÁY ẢO: gạt hộp', n.map((x) => x.say).find((x) => /responding/.test(x))); sh(`input tap ${(w.b[0] + w.b[2]) >> 1} ${(w.b[1] + w.b[3]) >> 1}`); await wait(1500); } };
const greet = async () => {
  await gat();
  for (let i = 0; i < 6 && (await run(`/Mình là Zét|Bạn tên là gì/.test(document.body.innerText) || !document.querySelector('nav[aria-label="Màn chính"]')`)); i++) {
    if (await run(`!document.querySelector('nav') && [...document.querySelectorAll('button')].some((e) => e.innerText.trim() === 'Tiếng Việt')`)) { const tren = () => run(`getComputedStyle(document.documentElement).getPropertyValue('--safe-top').trim()`), truoc = await tren(); await click('/^Tiếng Việt$/'); await wait(4000); const sau = await tren(); ok('đổi tiếng xong màn hình không chui dưới thanh trạng thái', !!truoc && sau === truoc, `${truoc} → ${sau || 'mất'}`); } // từ 1.5.2 máy sạch mở bằng tiếng Anh
    await run(`(() => { const i = [...document.querySelectorAll('input:not([type=file])')].find((e) => e.getClientRects().length); if (i) { i.focus(); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, 'An'); i.dispatchEvent(new Event('input', { bubbles: true })); } })()`);
    await wait(300); await gat(); await click('/^(Tiếp|Bỏ qua|Để sau|Bắt đầu|Vào|Xong)/'); await wait(900);
  }
};
// Máy sạch mở bằng tiếng Anh, mà các phần dưới tìm nút theo chữ tiếng Việt.
await greet();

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
  await wait(3000); ok('không có tấm nhắc', !sheet(), front()); sh(`appops set ${APP} GET_USAGE_STATS allow`); // các phần sau cần quyền này
});

await part('việc xong trước giờ thì không nhắc', async () => {
  await join(); const at = await add('Viec xong som');
  const id = (await call('open')).stored.find((s) => s.kind === 'task' && JSON.stringify(s.fields).includes('Viec xong som')).id;
  await call('act', { action: { done: { id, on: null } } });
  await wait(3000); home(); while (Date.now() < at + 6000) await wait(500);
  ok('không nhắc', !note('Viec xong som'));
});

// Máy thứ hai là sync/examples/may-ban.rs, qua server chạy ở máy ngoài. Điện thoại phải khớp cả khi app đã đóng.
if (process.env.MAY_BAN) await part('ghép với máy khác, app đã đóng', async () => {
  const { start } = await import('../../server/test/dev.mjs'); const { spawn } = await import('node:child_process');
  const server = await start(); adb('reverse', `tcp:${server.port}`, `tcp:${server.port}`);
  const pc = spawn(process.env.MAY_BAN, [`127.0.0.1:${server.port}`], { stdio: ['pipe', 'pipe', 'inherit'] });
  const lines = []; let rest = ''; pc.stdout.on('data', (d) => { rest += d; const l = rest.split('\n'); rest = l.pop(); lines.push(...l); });
  const said = async () => { for (let i = 0; i < 100 && !lines.length; i++) await wait(100); return lines.shift() ?? ''; };
  const tell = (...w) => pc.stdin.write(w.join('\t') + '\n');
  const show = async (title) => { tell('show', title); return JSON.parse(await said()); };
  const later = () => new Date(Math.ceil((Date.now() + 25000) / 60000) * 60000);
  const give = (title, t) => tell('add', title, `${t.getFullYear()}-${two(t.getMonth() + 1)}-${two(t.getDate())}`, t.getHours() * 60 + t.getMinutes());
  const until = async (f, ms = 12000) => { const t0 = Date.now(); while (Date.now() - t0 < ms) { if (await f()) return ((Date.now() - t0) / 1000).toFixed(1); await wait(500); } return null; };
  try {
    await join(); await call('pair_join', { code: await said() }); await wait(4000);
    home(); await wait(1500); sh('am start -a android.settings.SETTINGS'); await wait(2000);
    const giu = await until(() => /Keep/.test(sh(`dumpsys activity services ${APP}`)), 15000); ok('dịch vụ giữ kết nối đang chạy', giu !== null, `sau ${giu}s, ${sh(`dumpsys activity services ${APP}`).replace(/\s+/g, ' ').slice(0, 300)}`); shot('5-ghep');
    let at = later(); give('Viec tu PC', at); const late = await came(+at, 'Viec tu PC'); ok('việc thêm ở PC lúc app không mở: vẫn nhắc', late !== null, `trễ ${late}s`);
    tell('heard', 'Viec tu PC'); let t = await until(() => !note('Viec tu PC')); ok('trả lời ở PC: thông báo trên điện thoại tự mất', t !== null, `sau ${t}s`);
    at = later(); give('Xong tren dien thoai', at); ok('có thông báo', (await came(+at, 'Xong tren dien thoai')) !== null); await wait(2500);
    sh('cmd statusbar expand-notifications'); await wait(1500); shot('5-thong-bao'); ok('bấm Xong', await press('Xong')); sh('cmd statusbar collapse');
    t = await until(async () => (await show('Xong tren dien thoai'))?.done_at); ok('PC thấy việc đã xong', t !== null, `sau ${t}s`);
    // Vuốt bỏ app khỏi danh sách gần đây: tiến trình chết, dịch vụ phải tự dựng lại.
    const id = (sh('dumpsys activity recents').match(new RegExp(`Task\\{\\S+ #(\\d+)[^\\n]*${APP}`)) ?? [])[1]; sh(`am stack remove ${id}`); await wait(12000);
    ok('vuốt bỏ app rồi vẫn giữ kết nối', /Keep/.test(sh(`dumpsys activity services ${APP}`)), `task ${id}`);
    at = later(); give('Sau khi vuot bo', at); const l2 = await came(+at, 'Sau khi vuot bo'); ok('vuốt bỏ app: việc mới từ PC vẫn nhắc', l2 !== null, `trễ ${l2}s`);
    tell('heard', 'Sau khi vuot bo'); t = await until(() => !note('Sau khi vuot bo')); ok('vuốt bỏ app: trả lời ở PC vẫn gỡ thông báo', t !== null, `sau ${t}s`);
    // Mất mạng thì vẫn nhắc: app hỏi server tối đa 4 giây rồi thôi.
    await join(); await server.stop(); const a2 = await add('Viec mat mang'); home(); const l3 = await came(a2, 'Viec mat mang'); ok('mất mạng vẫn nhắc', l3 !== null && +l3 < 8, `trễ ${l3}s`); await wait(4000); await press('Xong'); await wait(2000);
  } finally { pc.kill(); await server.stop().catch(() => {}); }
});

// Tấm nhắc đang nằm trước mắt cũng phải tự đóng khi máy khác trả lời, dù thông báo của nó còn hay đã mất.
/** Một phần có điện thoại ghép với một máy khác. `f` nhận các tay cầm của máy đó. */
const ghep = async (name, f) => { if (process.env.MAY_BAN) await part(name, async () => {
  const { start } = await import('../../server/test/dev.mjs'); const { spawn } = await import('node:child_process');
  const server = await start(); adb('reverse', `tcp:${server.port}`, `tcp:${server.port}`);
  const pc = spawn(process.env.MAY_BAN, [`127.0.0.1:${server.port}`], { stdio: ['pipe', 'pipe', 'inherit'] });
  const lines = []; let rest = ''; pc.stdout.on('data', (d) => { rest += d; const l = rest.split('\n'); rest = l.pop(); lines.push(...l); });
  const said = async () => { for (let i = 0; i < 100 && !lines.length; i++) await wait(100); return lines.shift() ?? ''; };
  const tell = (...w) => pc.stdin.write(w.join('\t') + '\n');
  const later = () => new Date(Math.ceil((Date.now() + 25000) / 60000) * 60000);
  const give = (title, t) => tell('add', title, `${t.getFullYear()}-${two(t.getMonth() + 1)}-${two(t.getDate())}`, t.getHours() * 60 + t.getMinutes());
  const till = async (f, ms = 12000) => { const t0 = Date.now(); while (Date.now() - t0 < ms) { if (await f()) return ((Date.now() - t0) / 1000).toFixed(1); await wait(400); } return null; };
  const seen = async (title) => { let l; for (let i = 0; i < 5; i++) { l = nodes().map((n) => n.say); if (l.some((s) => s.includes(title))) return true; await wait(600); } return false; };
  const gone = async (name, title, how = 'heard') => { tell(how, title); const t = await till(() => !sheet()); ok(`${name}: trả lời ở PC thì tấm tự đóng`, t !== null, t ? `sau ${t}s` : front()); if (t === null) shot(`15-${title.replace(/ /g, '-')}`); const n = await till(() => !note(title)); ok(`${name}: thông báo cũng mất`, n !== null); };
  try {
    await join(); await greet(); await call('act', { action: 'clear_samples' }).catch((e) => console.log('LOG: chưa xóa được việc mẫu', String(e).slice(0, 200))); /* việc mẫu có giờ 20:00, chạy đúng lúc đó thì chen vào */ for (const x of (await call('open')).stored.filter((x) => x.kind === 'task')) await call('act', { action: { done: { id: (x.body ?? x).id, on: null } } }).catch(() => {}); /* chạy lại thì còn việc chưa trả lời của lần trước */ await call('pair_join', { code: await said() }); await wait(4000); await f({ tell, later, give, till, seen, gone });
  } finally { pc.kill(); await server.stop().catch(() => {}); }
}); };

await ghep('tấm nhắc tự đóng khi máy khác trả lời', async ({ tell, later, give, till, seen, gone }) => {
    let at = later(); give('Tam tu hien', at); await wait(2000); home(); ok('có thông báo', (await came(+at, 'Tam tu hien')) !== null); await till(sheet); ok('tấm tự hiện', sheet(), front()); await gone('tấm tự hiện', 'Tam tu hien');
    // Bấm vào thông báo thì Android gỡ thông báo đó, và tấm nhắc mở ra. Đang ở app khác thì tấm không tự hiện.
    // Chỉ bấm chữ nằm trong khay của Android. Tấm nhắc cũng có tên việc, và bấm tên ở đó là mở app.
    const khay = (title) => { sh('uiautomator dump /sdcard/man.xml'); const n = [...sh('cat /sdcard/man.xml').matchAll(/<node [^>]*>/g)].map(([x]) => x).find((x) => x.includes(title)); if (!n) return null; const b = n.match(/bounds="([^"]*)"/)[1].match(/\d+/g).map(Number); return { goi: (n.match(/package="([^"]*)"/) ?? [])[1], b }; };
    const mo = async (title) => {
      const truoc = front(); sh('cmd statusbar expand-notifications'); await wait(1500); let n = khay(title); for (let i = 0; i < 4 && n?.goi !== 'com.android.systemui'; i++) { sh('cmd statusbar expand-notifications'); await wait(1200); n = khay(title); }
      shot(`15-khay-${title.replace(/ /g, '-')}`); console.log(`${title}: trước khi bấm là ${truoc}, bấm vào ${JSON.stringify(n)}`); ok(`${title}: đang ở app khác thì tấm không tự hiện`, !truoc.includes('RemindActivity'), truoc);
      if (n?.goi === 'com.android.systemui') sh(`input tap ${(n.b[0] + n.b[2]) >> 1} ${(n.b[1] + n.b[3]) >> 1}`); await till(sheet); await wait(800); ok(`${title}: bấm thông báo thì tấm mở`, sheet(), front());
    };
    const noi = async () => { home(); await wait(1200); sh('am start -a android.settings.SETTINGS'); await wait(800); };
    for (const [how, title] of [['heard', 'Mo roi Dong'], ['done', 'Mo roi Xong'], ['later', 'Mo roi Bao lai']]) {
      at = later(); give(title, at); await noi(); ok(`${title}: có thông báo`, (await came(+at, title)) !== null); await wait(6000); await mo(title); await gone(title, title, how); if (sheet()) await press('Đóng'); home();
    }
    // Mở tấm từ thông báo của một trong hai việc: việc kia không được mất theo.
    at = later(); give('Cap mot', at); await wait(300); give('Cap hai', at); await noi(); ok('cặp: có hai thông báo', (await came(+at, 'Cap mot')) !== null && (await came(+at, 'Cap hai')) !== null); await wait(6000);
    // Android gộp hai lời nhắc thành một nhóm, bấm vào nhóm là mở app. Cả hai phải còn: ở tấm, ở khay, hoặc trên thẻ của Zét trong app.
    const nhom = khay; sh('cmd statusbar expand-notifications'); await wait(1500); const n2 = nhom('Cap mot'); if (n2?.goi === 'com.android.systemui') sh(`input tap ${(n2.b[0] + n2.b[2]) >> 1} ${(n2.b[1] + n2.b[3]) >> 1}`); await wait(5000); shot('15-sau-khi-bam-nhom');
    // Đọc thẳng trang trong app: thẻ là khối nhỏ nhất có cả nút Báo lại lẫn câu đến giờ.
    await join(false); const the = () => run(`(() => { const b = [...document.querySelectorAll('button')].find((b) => /^Báo lại/.test(b.innerText.trim()) && b.getClientRects().length && getComputedStyle(b).visibility === 'visible'); let e = b; while (e && !/đến giờ rồi/.test(e.innerText)) e = e.parentElement; return e ? e.innerText.replace(/\\s+/g, ' ') : ''; })()`);
    const t1 = await the(); ok('cặp: bấm vào nhóm, còn đủ hai lời nhắc', (/Cap (mot|hai)/.test(t1) && /\+1/.test(t1)) || (!!note('Cap mot') && !!note('Cap hai')), `${front()} | ${t1}`);
    tell('heard', 'Cap mot'); const t2 = await till(async () => { const x = await the(); return /Cap hai/.test(x) && !/Cap mot/.test(x); }); ok('cặp: trả lời một việc ở PC, thẻ chuyển sang việc kia', t2 !== null, `${t2}s | ${await the()}`);
    tell('heard', 'Cap hai'); const t3 = await till(async () => !(await the())); ok('cặp: trả lời nốt ở PC, thẻ tự đóng', t2 !== null && t3 !== null, `${t3}s`); if (t2 === null || t3 === null) shot('15-the-trong-app'); home();
    // Hai thẻ xếp hàng, bấm Xong ngay trên điện thoại: chỉ thẻ đầu xong.
    at = later(); give('Hang mot', at); await wait(300); give('Hang hai', at); home(); await came(+at, 'Hang mot'); await came(+at, 'Hang hai'); await till(sheet); await wait(2000); const dau = (await seen('Hang mot')) ? 'Hang mot' : 'Hang hai', sau = dau === 'Hang mot' ? 'Hang hai' : 'Hang mot';
    await press('Xong'); await wait(3500); ok('hàng: thẻ sau hiện ra', sheet() && (await seen(sau)), front()); shot('15-hang'); await join(false).catch(() => join()); const xong = async (t) => /"done_at"/.test((await stored(t)).join('')); ok('hàng: chỉ việc đầu xong', (await xong(dau)) && !(await xong(sau)), `${dau} ${await xong(dau)}, ${sau} ${await xong(sau)}`); tell('heard', sau); await till(() => !note(sau) && !sheet()); home();
    // PC hiện thẻ trước và báo cho máy khác biết: điện thoại vẫn phải nhắc, vì chưa ai trả lời.
    for (const som of [1500, 300]) { const ten = `Habit ${som}`; at = later(); tell('habit', ten, at.getHours() * 60 + at.getMinutes()); await wait(2500); home(); while (Date.now() < +at - som) await wait(20); tell('nudge', ten, +at); const late = await came(+at, ten); ok(`${ten}: PC báo trước ${som} ms, điện thoại vẫn nhắc`, late !== null, `trễ ${late}s`); await wait(2500); tell('hheard', ten); ok(`${ten}: đóng ở PC thì điện thoại cũng cất`, (await till(() => !note(ten) && !sheet())) !== null, front()); await wait(1500); }
    // Ngủ sâu: chuông của Android có thể trễ, và tin từ PC tới đúng lúc đó không được làm mất nó.
    at = later(); tell('habit', 'Habit ngu sau', at.getHours() * 60 + at.getMinutes()); await wait(300); give('Task ngu sau', at); await wait(2500); home(); sh('dumpsys battery unplug'); sh('input keyevent KEYCODE_SLEEP'); await wait(1000); console.log('ngủ sâu:', sh('dumpsys deviceidle force-idle').trim()); while (Date.now() < +at - 300) await wait(20); tell('nudge', 'Habit ngu sau', +at);
    for (const ten of ['Habit ngu sau', 'Task ngu sau']) { const late = await came(+at, ten); ok(`${ten}: vẫn nhắc khi máy ngủ sâu`, late !== null, `trễ ${late}s`); }
    sh('dumpsys deviceidle unforce'); sh('dumpsys battery reset'); sh('input keyevent KEYCODE_WAKEUP'); sh('wm dismiss-keyguard'); await wait(1500); tell('heard', 'Task ngu sau'); tell('hheard', 'Habit ngu sau'); await till(() => !note('Habit ngu sau') && !sheet()); await wait(1000); home();
    // Dời giờ: chuông cũ phải mất, chỉ kêu ở giờ mới.
    at = later(); give('Viec doi gio', at); await wait(2500); tell('later', 'Viec doi gio'); await wait(+at - Date.now() + 9000); ok('dời giờ: giờ cũ không kêu', !note('Viec doi gio') && !sheet(), front());
    // Mở tấm rồi để yên, trong lúc máy khác đổi việc khác: tấm phải ở lại.
    at = later(); give('De yen', at); await noi(); await came(+at, 'De yen'); await wait(6000); await mo('De yen'); for (let i = 0; i < 3; i++) { give(`Viec khac ${i}`, new Date(Date.now() + 5 * 3600000)); await wait(20000); } ok('để yên một phút: tấm còn nguyên', sheet() && (await seen('De yen')), front()); await gone('De yen', 'De yen'); home();
    at = later(); give('Tam luc khoa', at); await wait(1500); sh('input keyevent KEYCODE_SLEEP'); ok('có thông báo', (await came(+at, 'Tam luc khoa')) !== null); await till(sheet); ok('tấm hiện trên màn khóa', sheet(), front()); await gone('màn khóa', 'Tam luc khoa'); sh('input keyevent KEYCODE_WAKEUP'); sh('wm dismiss-keyguard'); await wait(1500);
    // Hai việc cùng giờ: trả lời một thì tấm còn lại ở lại, trả lời nốt thì đóng.
    at = later(); give('Tam mot', at); await wait(300); give('Tam hai', at); home(); ok('có hai thông báo', (await came(+at, 'Tam mot')) !== null && (await came(+at, 'Tam hai')) !== null); await till(sheet); await wait(1500);
    tell('heard', 'Tam mot'); await till(() => !note('Tam mot')); await wait(1000); ok('hai việc: tấm chuyển sang việc còn lại', sheet() && (await seen('Tam hai') || !!note('Tam hai')), front()); shot('15-hai-viec'); await gone('hai việc', 'Tam hai');
    // Android tắt tiến trình giữa chừng. Không mở lại app: dịch vụ tự dựng lại, và máy khác trả lời thì ở đây vẫn phải cất. Lần hai có mở app.
    for (const mo_app of [false, true]) { const ten = mo_app ? 'Sau tat mo lai' : 'Sau tat de yen', cu = sh(`pidof ${APP}`).trim(); home(); await wait(1000); sh(`am crash ${APP}`); await wait(6000); if (mo_app) await join(); await wait(9000);
      console.log(`${ten}: tiến trình ${cu} → ${sh(`pidof ${APP}`).trim()}, dịch vụ ${/ServiceRecord.*Keep/.test(sh(`dumpsys activity services ${APP}`))}`); at = later(); give(ten, at); await wait(2500); home(); ok(`${ten}: có thông báo`, (await came(+at, ten)) !== null); await till(sheet); await wait(1500); await gone(ten, ten); home(); }
});
await ghep('hai lời nhắc gửi sát nhau', async ({ tell, later, give, till }) => {
  // PC thêm một habit và một task cùng giờ, liền nhau. Thiếu một trong hai là lỡ việc.
  const lien = async (ten, { gap = 0, ngu = false, sot = false }) => {
    if (sot) { const t = later(); give(`${ten} sot`, t); home(); await came(+t, `${ten} sot`); await till(sheet); await wait(1500); }
    const at = later(); tell('habit', `${ten} habit`, at.getHours() * 60 + at.getMinutes()); if (gap) await wait(gap); give(`${ten} task`, at); await wait(2500); if (!sot) home();
    const hen = sh('dumpsys alarm').split('\n').filter((l) => l.includes('app.blitzblitz.RING')).map((l) => l.trim().slice(0, 140)); 
    if (ngu) { sh('dumpsys battery unplug'); sh('input keyevent KEYCODE_SLEEP'); await wait(1000); sh('dumpsys deviceidle force-idle'); }
    const h = await came(+at, `${ten} habit`), t = await came(+at, `${ten} task`); ok(`${ten}: cả habit lẫn task đều nhắc`, h !== null && t !== null, `habit trễ ${h}s, task trễ ${t}s, tấm đang mở ${sheet()}`); if (h === null || t === null) { console.log('chuông đã đặt:', JSON.stringify(hen)); shot(`16-${ten}`); }
    if (ngu) { sh('dumpsys deviceidle unforce'); sh('dumpsys battery reset'); sh('input keyevent KEYCODE_WAKEUP'); sh('wm dismiss-keyguard'); await wait(1000); }
    tell('heard', `${ten} task`); tell('hheard', `${ten} habit`); if (sot) tell('heard', `${ten} sot`); await till(() => !sheet() && !note(ten)); home(); await wait(1000);
  };
  for (const lan of [1, 2]) { await lien(`A${lan}`, {}); await lien(`B${lan}`, { ngu: true }); await lien(`C${lan}`, { ngu: true, gap: 300 }); await lien(`D${lan}`, { ngu: true, sot: true }); }
});

/** Ngăn kéo còn mở: thấy nút Board mới nằm trong màn. */
const ngan = `[...document.querySelectorAll('button')].some((e) => { const r = e.getBoundingClientRect(); return r.width && r.x >= 0 && /^Board mới$/.test(e.innerText.trim()); })`;
/** Chờ `y`; quá lâu thì chạm lại một lần và ghi ra, để biết cú chạm đầu có bị nuốt không. */
const den = async (y, lai, ten) => { for (let i = 0; i < 2; i++) { for (const e = Date.now() + 6000; Date.now() < e; await wait(300)) if (await y().catch(() => false)) { if (i) console.log(`LOG: "${ten}" phải chạm hai lần`); return true; } if (!i) await lai(); } return false; };
await part('Đảo nhỏ mở trong app', async () => {
  await join(); await wait(1500); await greet(); shot('6-qua-chao');
  await call('act', { action: { isle: { start: { sp: 'rua-reu' } } } }); await wait(1500);
  await tabAt(3); await wait(1500); shot('6-profile');
  if (!(await click('/^Shop$/'))) { await drawer(); await wait(900); await click('/^Shop$/'); } await wait(1500); shot('6-shop');
  ok('Shop có nút Mở đảo', await click('/^Mở đảo$/')); await wait(2500); shot('6-dao');
  const isle = `[...document.querySelectorAll('[role="dialog"], [aria-label="Đảo nhỏ"]')].some((e) => e.getClientRects().length)`;
  ok('đảo mở ra trong app', await den(() => run(isle), () => click('/^Mở đảo$/'), 'Mở đảo')); sh('input keyevent KEYCODE_BACK'); await wait(1500);
  ok('nút Back của máy đóng đảo, app còn mở', !(await run(isle)) && /\.(App|Main)Activity|\.icon\./.test(front()), front());
});
await part('Board: bút vẽ, ngón tay dời mặt vẽ', async () => {
  await join(); await wait(1500); await greet();
  await tabAt(2); await wait(1500); if (!(await click('/^Board mới$/'))) { await drawer(); await wait(900); await click('/^Board mới$/'); } await den(async () => !(await run(ngan)), () => click('/^Board mới$/'), 'Board mới'); await wait(1800);
  await run(`document.activeElement?.blur()`); await wait(900); if (await run(`!!document.querySelector('[role="dialog"]')`)) { sh('input keyevent KEYCODE_BACK'); await wait(1200); } await click('/^Xong$/'); await wait(1500); shot('7-truoc');
  ok('cầm được Bút', await tapAt(`[...document.querySelectorAll('[role="toolbar"][aria-label="Công cụ vẽ"] button')].find((e) => /Bút/.test(e.innerText))`)); await wait(900); shot('7-board');
  const strokes = () => run(`document.querySelectorAll('div[data-item] svg[aria-hidden] path + path').length`), eye = () => run(`document.querySelector('[data-busy]').firstElementChild.style.cssText`);
  const only = () => run(`document.querySelector('button[aria-label="Chỉ vẽ bằng bút"]')?.getAttribute('aria-pressed') === 'true'`);
  const [w, h] = sh('wm size').match(/(\d+)x(\d+)/).slice(1).map(Number), x = w * 0.25 | 0, X = w * 0.75 | 0, y = h * 0.2 | 0; // trên lời chào, vì các thẻ mẫu của board trống nhận cú chạm
  const n = await strokes(); sh(`input stylus swipe ${x} ${y} ${X} ${y + 60} 500`); await wait(3200); shot('7-but');
  ok('bút vẽ được', (await strokes()) === n + 1, `${n} → ${await strokes()}`); ok('gặp bút thì tự bật Chỉ vẽ bằng bút', await only());
  const e = await eye(); sh(`input touchscreen swipe ${x} ${y + 200} ${X} ${y + 260} 500`); await wait(3200); shot('7-ngon');
  ok('ngón tay không vẽ mà dời mặt vẽ', (await strokes()) === n + 1 && (await eye()) !== e, `${await strokes()} nét`);
});

await part('Xuất board ra ảnh', async () => {
  await join(); await wait(1500); await greet();
  const anh = () => [...sh('content query --uri content://media/external/images/media --projection _display_name:relative_path:_size:is_pending').matchAll(/_display_name=(.*?), relative_path=(.*?), _size=(\d+), is_pending=(\d)/g)].filter((m) => /Pictures\/BlitzBlitz/.test(m[2])).map((m) => ({ ten: m[1], to: +m[3], cho: +m[4] }));
  const lay = (ten, luu) => { execFileSync('adb', ['pull', `/sdcard/Pictures/BlitzBlitz/${ten}`, `${ANH}/${luu}.png`], { stdio: 'ignore' }); const b = readFileSync(`${ANH}/${luu}.png`); return { png: b.toString('latin1', 1, 4) === 'PNG', w: b.readUInt32BE(16), h: b.readUInt32BE(20) }; };
  const chu = (re) => run(`${re}.test(document.body.innerText)`), bang = `document.querySelector('section[role="dialog"][aria-label="Xuất ra ảnh"]')`;
  const nut = (re) => tapAt(`[...${bang}.querySelectorAll('button')].find((e) => ${re}.test(e.innerText.trim()))`);
  const moBang = async () => { await run(`document.querySelector('nav[aria-label="Màn chính"]') && 1`); const mucBoard = `[...document.querySelectorAll('button')].filter((e) => { const r = e.getBoundingClientRect(); return r.width && r.x >= 0 && /^Tùy chọn Board mới/.test(e.getAttribute('aria-label') ?? ''); }).at(-1)`; if (!(await run(`!!(${mucBoard})`))) { await drawer(); await wait(1200); } await tapAt(mucBoard); await wait(900); if (!(await click('/^Xuất ra file$/'))) shot('20-khong-menu'); await wait(1800); return run(`!!${bang}`); };
  const luu = async () => { const n = anh().length; await nut('/^Xuất$/'); for (const e = Date.now() + 40000; Date.now() < e; await wait(700)) { const a = anh().filter((x) => !x.cho); if (a.length > n) return a.at(-1); } return null; };
  await tabAt(2); await wait(1500); if (!(await click('/^Board mới$/'))) { await drawer(); await wait(900); await click('/^Board mới$/'); } await den(async () => !(await run(ngan)), () => click('/^Board mới$/'), 'Board mới'); await wait(1800);
  await run(`document.activeElement?.blur()`); await wait(900); if (await run(`!!document.querySelector('[role="dialog"]')`)) { sh('input keyevent KEYCODE_BACK'); await wait(1200); }
  // Ngăn bên đang trượt thì cú bấm có lúc không ăn, và ô đổi tên còn mở thì chưa có danh sách mẫu.
  const coMau = `[...document.querySelectorAll('button')].some((e) => /^Xem cả \\d+ mẫu$/.test(e.innerText.trim()) && e.getClientRects().length)`, soBoard = async () => (await call('open')).stored.filter((s) => s.kind === 'board').length;
  for (let i = 0; i < 4 && (await soBoard()) < 2; i++) { if (!(await run(ngan))) { await drawer(); await wait(1500); } await click('/^Board mới$/'); await wait(2000); }
  for (let i = 0; i < 4 && !(await until(coMau, 2500)); i++) { if (await run(ngan)) sh('input keyevent KEYCODE_BACK'); else { await run(`document.activeElement?.blur()`); await tapAt(`document.elementFromPoint(innerWidth / 2, innerHeight * .62)`); } await wait(1500); }
  await click('/^Xem cả \\d+ mẫu$/'); await wait(1500); shot('20-mau'); await tapAt(`[...document.querySelectorAll('[role="dialog"] button')].filter((e) => { const r = e.getBoundingClientRect(); return r.width > 90 && r.height > 60 && r.y > 120 && r.y < innerHeight - 80; })[0]`); await wait(2500); shot('20-board');
  const mon = async () => (await call('open')).stored.filter((s) => s.kind === 'board_item'); const goc = await mon(); ok('đặt được một mẫu lên board', goc.length > 3, goc.length);
  ok('bảng xuất mở từ menu của board', await moBang()); shot('20-bang'); ok('điện thoại chỉ có PNG', !(await run(`/PDF|SVG|Loại file/.test(${bang}.innerText)`)));
  const a = await luu(); ok('ảnh vào thư viện, album BlitzBlitz', !!a, JSON.stringify(anh())); await wait(800); ok('app báo đã lưu', await chu('/thư viện ảnh/')); shot('20-da-luu'); if (!a) return;
  const ca = lay(a.ten, '20-anh-ca'); ok('file là PNG thật', ca.png && ca.w > 300, JSON.stringify(ca)); await wait(4000);
  await moBang(); await nut('/^Trong suốt$/'); await wait(400); const b = await luu(); ok('xuất lần hai ra ảnh khác, không đè', !!b && b.ten !== a.ten && anh().length === 2, JSON.stringify(anh())); if (b) lay(b.ten, '20-anh-trong-suot'); await wait(4000);
  await moBang(); if (await tapAt(`[...${bang}.querySelectorAll('[role="group"][aria-label="Xuất phần nào"] button')].at(1)`)) { await wait(400); const c = await luu(); const k = c && lay(c.ten, '20-anh-khung'); ok('xuất một khung', !!k && k.w <= ca.w, JSON.stringify(k)); } else console.log('LOG: mẫu này không có khung'); await wait(4000);
  await moBang(); await nut('/^Xuất$/'); await wait(120); sh('input keyevent KEYCODE_BACK'); await wait(9000); ok('đóng bảng giữa chừng: app không văng', !!sh(`pidof ${APP}`).trim() && (await run('1')) === 1);
  // Nhân mẫu ra thật rộng: ảnh phải tự nhỏ lại, app không bị Android tắt.
  const pid = sh(`pidof ${APP}`).trim(), save = []; for (let i = 1; i < 40; i++) for (const s of goc) { const g = s.body ?? s, id = `to${i}${g.id}`.slice(0, 40), m = JSON.parse(JSON.stringify(g)); if (m.from || m.to || typeof m.x !== 'number') continue; save.push({ kind: 'board_item', body: { ...m, id, frame: null, x: m.x + (i % 8) * 1800, y: m.y + (i >> 3) * 1800 } }); }
  await call('act', { action: { save } }).catch((e) => ok('nhân board lên', false, String(e).slice(0, 300))); await wait(4000); console.log('LOG: board có', (await mon()).length, 'món'); ok('mở bảng ở board lớn', await moBang()); const d = await luu(); const to = d && lay(d.ten, '20-anh-to'); ok('board lớn: ảnh dưới 25 triệu điểm ảnh', !!to && to.png && to.w * to.h <= 25.1e6, JSON.stringify(to)); shot('20-to'); ok('app vẫn là tiến trình cũ', sh(`pidof ${APP}`).trim() === pid, `${pid} → ${sh(`pidof ${APP}`).trim()}`);
});

/** Bấm icon đúng một lần rồi chỉ nhìn: mấy giây sau thì app đứng trên cùng và ở yên đó. */
await part('Sticker, tên Board và ghi chú Habit trên điện thoại', async () => {
  await join(); await wait(1500); await greet(); for (let i = 0; i < 4 && (await run(`/đến giờ rồi/.test(document.body.innerText)`)); i++) { await click('/^Xong$/'); await wait(1500); } await wait(9000); // lời nhắc của phần trước và câu báo của nó che mất khay
  // Chỗ của một phần tử trên màn thật.
  const cho = async (js) => { const r = await run(`(() => { const e = ${js}; if (!e) return null; const b = e.getBoundingClientRect(); return [(b.x + b.width / 2) * devicePixelRatio, (b.y + b.height / 2) * devicePixelRatio, b.width, b.x, b.y]; })()`); return r && r.map((v) => Math.round(v)); };
  const giu = (r, ms) => sh(`input touchscreen swipe ${r[0]} ${r[1]} ${r[0]} ${r[1]} ${ms}`);
  await tabAt(2); await wait(1500); if (!(await click('/^Board mới$/'))) { await drawer(); await wait(900); await click('/^Board mới$/'); } await den(async () => !(await run(ngan)), () => click('/^Board mới$/'), 'Board mới'); await wait(1800); shot('16-board');
  const o = `document.querySelector('input[aria-label="Tên board"]')`; if (!(await run(`!!${o}`))) await tapAt(`[...document.querySelectorAll('button[aria-expanded]')].find((e) => e.getClientRects().length && e.getBoundingClientRect().y < 80)`); await wait(1200); shot('16-ten');
  ok('ô đổi tên mở', await run(`!!${o}`)); for (let i = 0; i < 2 && (await run(`!!${o}`)); i++) { sh('input keyevent KEYCODE_BACK'); await wait(1300); } ok('Back đóng ô đổi tên, app còn mở', !(await run(`!!${o}`)) && front().includes(APP), front());
  if (await run(`document.querySelector('button[aria-label="Chỉ vẽ bằng bút"]')?.getAttribute('aria-pressed') === 'true'`)) { await tapAt(`document.querySelector('button[aria-label="Chỉ vẽ bằng bút"]')`); await wait(700); } // bài vẽ bằng bút trước đó đã bật
  await run(`[...document.querySelectorAll('[role="toolbar"] button')].find((e) => /Sticker/.test(e.innerText))?.scrollIntoView({ inline: 'center' })`); await wait(500);
  ok('cầm được Sticker', await tapAt(`[...document.querySelectorAll('[role="toolbar"] button')].find((e) => /Sticker/.test(e.innerText))`)); await wait(1000); shot('16-vong');
  await tapAt(`document.querySelectorAll('button[data-stamp][aria-pressed]')[1]`); await wait(800);
  const so = () => run(`document.querySelectorAll('div[data-item] [role="img"]').length`), [w, h] = sh('wm size').match(/(\d+)x(\d+)/).slice(1).map(Number), n = await so();
  sh(`input tap ${w * 0.3 | 0} ${h * 0.2 | 0}`); await wait(900); sh(`input tap ${w * 0.6 | 0} ${h * 0.2 | 0}`); await wait(900); ok('chạm hai lần dán hai sticker', (await so()) === n + 2, `${n} → ${await so()}`);
  sh(`input touchscreen swipe ${w * 0.4 | 0} ${h * 0.5 | 0} ${w * 0.4 | 0} ${h * 0.5 | 0} 1800`); await wait(1000); shot('16-dan'); const rong = await run(`[...document.querySelectorAll('div[data-item]:has([role="img"])')].map((e) => Math.round(e.getBoundingClientRect().width))`); ok('giữ lâu thì sticker to', rong.at(-1) > rong[0] * 2, `${rong}`);
  await call('act', { action: { save: [{ kind: 'habit_pin', body: { id: 'ghim-thu', created: Date.now(), text: 'Ghi chu thu', hue: 'yellow', x: 0, y: 0, w: 178, h: 110 } }] } }); await tabAt(1); await wait(1800); shot('16-habit');
  const to = `document.querySelector('[data-thing="ghim-thu"]')`, menu = `[...document.querySelectorAll('[role="menu"], [role="dialog"]')].some((e) => /Nhân đôi/.test(e.innerText))`; const r = await cho(to); ok('thấy ghi chú trên màn Habit', !!r, `${r}`); if (!r) return;
  giu(r, 900); await wait(900); shot('16-giu'); ok('giữ yên thì menu mở và ở lại', await run(menu)); sh('input keyevent KEYCODE_BACK'); await wait(900); ok('Back đóng menu, app còn mở', !(await run(menu)) && front().includes(APP), front());
  // Sửa chữ rồi Back: kết thúc gõ, giữ chữ, không thoát app. Lần đầu Back có thể chỉ hạ bàn phím.
  const go = `!!document.querySelector('[data-thing="ghim-thu"] :is(textarea, input, [contenteditable="true"], [contenteditable=""], [contenteditable="plaintext-only"])')`;
  giu(r, 900); await wait(900); await click('/^Sửa chữ$/'); await wait(1200); ok('menu Sửa chữ mở ô gõ', await run(go)); sh('input text xyz'); await wait(700); shot('16-sua');
  for (let i = 0; i < 2 && (await run(go)); i++) { sh('input keyevent KEYCODE_BACK'); await wait(1300); }
  ok('Back kết thúc gõ, giữ chữ, app còn mở', !(await run(go)) && (await run(`/xyz/.test(${to}?.innerText ?? '')`)) && front().includes(APP), `${await run(`${to}?.innerText`)} | ${front()}`); shot('16-sua-xong');
  const a = await cho(to); sh(`input touchscreen draganddrop ${a[0]} ${a[1]} ${a[0] + 120} ${a[1] + 160} 900`); await wait(1200); const c = await cho(to); shot('16-keo'); console.log('kéo ghi chú:', `${a} → ${c}, menu ${await run(menu)}`);
  if (await run(menu)) { sh('input keyevent KEYCODE_BACK'); await wait(800); }
});
const till2 = async (f, ms = 9000) => { for (const e = Date.now() + ms; Date.now() < e; await wait(400)) if (await f().catch(() => false)) return true; return false; };
const swipe = async () => { const task = (sh('dumpsys activity activities').match(/topResumedActivity=.*? t(\d+)/) ?? [])[1]; home(); await wait(1200); sh(`am stack remove ${task}`); return task; };
await part('Thẻ Habit phủ màn hình', async () => {
  await join(); await wait(1500); await greet(); const kho = async (id) => (await call('open')).stored.filter((s) => s.kind === 'completion' && JSON.stringify(s).includes(`"${id}"`));
  const hen = async (id, name, more = {}) => { const t = new Date(Math.ceil((Date.now() + 25000) / 60000) * 60000); await call('act', { action: { save: [{ kind: 'habit', body: { id, created: Date.now() - 864e5, name, daily_goal: 1, cue: { time: [t.getHours() * 60 + t.getMinutes()] }, ...more } }] } }); await wait(3000); return +t; };
  const bong = () => nodes().find((x) => /nhấn giữ/.test(x.say)), giu = (n, ms) => { const x = (n.b[0] + n.b[2]) >> 1, y = (n.b[1] + n.b[3]) >> 1; sh(`input touchscreen swipe ${x} ${y} ${x} ${y} ${ms}`); };
  let at = await hen('dt-mot', 'Uong nuoc'); home(); ok('habit: có thông báo', (await came(at, 'Uong nuoc')) !== null); await wait(3000); shot('18-the'); ok('habit: tấm tự hiện', sheet(), front());
  let n = bong(); ok('thấy bong bóng để nhấn giữ', !!n, nodes().map((x) => x.say).filter(Boolean).join(' | ').slice(0, 300)); if (!n) return;
  giu(n, 200); await wait(1500); ok('nhả sớm: chưa ghi, tấm còn đó', sheet() && !(await join(false).then(() => kho('dt-mot'), () => [])).length, front());
  n = bong() ?? n; giu(n, 1500); await wait(400); shot('18-xong'); await wait(5000); ok('giữ đủ: tấm tự đóng, thông báo mất', !sheet() && !note('Uong nuoc'), front()); await join(); ok('giữ đủ: ghi đúng một lần', (await kho('dt-mot')).length === 1, JSON.stringify(await kho('dt-mot')).slice(0, 300));
  at = await hen('dt-hai', 'Doc sach', { journal: true }); await swipe(); ok('app đã vuốt bỏ: habit vẫn nhắc', (await came(at, 'Doc sach')) !== null); await wait(3000); ok('app đã vuốt bỏ: tấm tự hiện', sheet(), front()); n = bong(); if (n) giu(n, 1500); await wait(5000); shot('18-nhat-ky'); ok('ghi xong thì mời viết nhật ký', sheet(), front());
  const o = nodes().find((x) => x.lop === 'android.widget.EditText') ?? { b: sh('uiautomator dump /sdcard/o.xml; cat /sdcard/o.xml').match(/class="android.widget.EditText"[^>]*bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/)?.slice(1).map(Number) };
  if (o.b) { sh(`input tap ${(o.b[0] + o.b[2]) >> 1} ${(o.b[1] + o.b[3]) >> 1}`); await wait(1500); sh('input text muoi_trang'); const go = await till2(async () => nodes().some((x) => /muoi_trang/.test(x.say)) || /muoi_trang/.test(sh('uiautomator dump /sdcard/o.xml; cat /sdcard/o.xml'))); console.log('LOG: đã gõ đủ chữ', !!go); await wait(1200); shot('18-dang-viet'); } ok('có ô viết nhật ký', !!o.b); for (let i = 0; i < 3 && sheet(); i++) { sh('input keyevent KEYCODE_BACK'); await wait(1500); } ok('Back đóng tấm', !sheet(), front());
  await join(); ok('đóng bằng Back vẫn giữ chữ đã viết', !!(await till2(async () => /muoi_trang/.test(JSON.stringify((await call('open')).stored)))), (JSON.stringify((await call('open')).stored).match(/muoi_\w*/) ?? ['không có chữ nào'])[0]);
  // Habit và Task cùng giờ: trả lời một thì cái kia hiện ra.
  at = await hen('dt-ba', 'Tap the duc'); await call('act', { action: { add: { title: 'Task cung luc', time: new Date(at).getHours() * 60 + new Date(at).getMinutes() } } }); home(); ok('cùng giờ: cả hai đều nhắc', (await came(at, 'Tap the duc')) !== null && (await came(at, 'Task cung luc')) !== null); await wait(3500); shot('18-cung-gio');
  const tra = async () => { const b = bong(); if (b) giu(b, 1500); else await press('Xong'); await wait(5500); return b ? 'Task cung luc' : 'Tap the duc'; }; const kia = await tra(); shot('18-cung-gio-2'); ok('cùng giờ: thẻ kia hiện ra', sheet() && (kia === 'Tap the duc' ? !!bong() : nodes().some((x) => x.say.includes(kia))), `${kia} | ${front()}`); await tra(); ok('cùng giờ: hết thì đóng', !sheet(), front()); home();
});

await part('Effort theo giờ trên lịch', async () => {
  await join(); const d = new Date(), ngay = `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
  for (const [title, until, e] of [['Gio ngan', 555, '15m'], ['Gio vua', 600, '1h'], ['Gio dai', 720, 'half'], ['Gio ca ngay', 1020, 'day']]) { await call('act', { action: { add: { title, plan: { start: ngay, end: ngay }, time: 540, until } } }); await wait(400); const s = (await stored(title)).join(''); ok(`${title}: Effort ${e}`, e === '15m' ? !/"effort":"(1h|half|day)"/.test(s) : s.includes(`"effort":"${e}"`), s.slice(0, 200)); }
});
await part('Thoát bằng Back rồi mở lại', async () => {
  await join(); await wait(2000);
  for (const gap of [0, 0, 3, 3, 12, 12]) {
    adb('logcat', '-c'); const cu = sh(`pidof ${APP}`).trim();
    for (let i = 0; i < 8 && front().includes(APP); i++) { sh('input keyevent KEYCODE_BACK'); await wait(250); }
    await wait(gap * 1000); const con = sh(`pidof ${APP}`).trim(); sh(`monkey -p ${APP} -c android.intent.category.LAUNCHER 1`);
    const seen = []; for (let i = 0; i < 16; i++) { seen.push(/\.(App|Main)Activity|\.icon\./.test(front()) ? 'A' : '-'); await wait(500); }
    const good = seen.slice(-6).every((x) => x === 'A') && cu === con && sh(`pidof ${APP}`).trim() === cu;
    ok(`nghỉ ${gap}s rồi bấm icon một lần: app mở và ở yên`, good, `${seen.join('')} | tiến trình ${cu} → ${con || 'đã tắt'} → ${sh(`pidof ${APP}`).trim() || 'không có'}`);
    if (!good) { console.log(adb('logcat', '-d').split('\n').filter((l) => /blitzblitz|AndroidRuntime|RustStd|Fatal signal/i.test(l) && /ActivityManager|ActivityTaskManager|AndroidRuntime|WindowManager|libc|RustStd|Process/.test(l)).slice(-25).map((l) => 'LOG ' + l.slice(0, 230)).join('\n')); sh(`am start -n ${APP}/${MAN}`); await wait(6000); }
  }
});

/** Mở app như khi bấm widget hay thông báo: không qua icon, nên Android không tự đưa app xuống nền khi Back. */
const goto = async (go) => { sh(`am start -n ${APP}/${MAN} --es ${APP}.GO '${JSON.stringify(go)}'`); await wait(2500); };
const icon = async () => { sh(`monkey -p ${APP} -c android.intent.category.LAUNCHER 1`); await wait(3500); };
const backs = async () => { let n = 0; for (; n < 8 && front().includes(APP); n++) { sh('input keyevent KEYCODE_BACK'); await wait(500); } return n; };
const pid = () => sh(`pidof ${APP}`).trim();
const says = (re, ms = 8000) => until(`${re}.test(document.body.innerText)`, ms);
const field = (label, v) => run(`(() => { const i = document.querySelector('input[aria-label="${label}"]'); if (!i) return false; i.focus(); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, ${JSON.stringify(v)}); i.dispatchEvent(new Event('input', { bubbles: true })); return true; })()`);
/** Bấm nút của hộp hỏi quyền. */
const allow = async (re) => { for (let i = 0; i < 6; i++) { const n = nodes().find((x) => re.test(x.say)); if (n) { sh(`input tap ${(n.b[0] + n.b[2]) >> 1} ${(n.b[1] + n.b[3]) >> 1}`); return n.say; } await wait(900); } return ''; };
const sheets = `[...document.querySelectorAll('[role="dialog"]')].filter((e) => e.getClientRects().length).length`;

/** Vuốt bỏ app khỏi danh sách gần đây. */
const opened = () => /\.(App|Main)Activity|\.icon\./.test(front());
/** App đang đứng trên cùng, có nội dung và bấm được, không phải màn trắng. */
const alive = async () => { if (!opened()) return 'không đứng trên cùng: ' + front(); try { await join(false); } catch (e) { return String(e); } if (!(await until(`document.querySelectorAll('nav[aria-label="Màn chính"] a, nav[aria-label="Màn chính"] button').length > 3`, 10000))) return 'không thấy thanh màn chính'; await tabAt(1); const a = await until(`/Habit/i.test(document.querySelector('nav[aria-label="Màn chính"] [aria-current]')?.getAttribute('aria-label') ?? '')`, 5000); await tabAt(0); return a ? '' : 'bấm Habit không ăn'; };
const ram = () => +(sh(`dumpsys meminfo ${APP}`).match(/TOTAL(?: PSS)?:?\s+(\d+)/) ?? [])[1] / 1024 | 0;
/** Giây CPU app đã dùng từ lúc chạy. */
const cpu = () => { const t = sh(`cat /proc/${pid()}/stat`).split(') ')[1]?.split(' '); return t ? (+t[11] + +t[12]) / 100 : NaN; };

await part('Back sau khi mở từ widget, và Back đóng tấm trước', async () => {
  await join(); await wait(2000); await greet();
  for (const lan of [1, 2]) {
    sh(`am force-stop ${APP}`); await wait(1000); await goto({ settings: 'ai' }); await join(); await wait(2000);
    const cu = pid(); await goto({ settings: 'ai' }); await click('/^Thêm khóa$/'); if (!(await until(`${sheets} > 0`, 4000))) await click('/^Thêm khóa$/'); await wait(1500); const mo = await run(sheets); shot(`9-widget-${lan}`);
    sh('input keyevent KEYCODE_BACK'); await wait(1200);
    ok(`lần ${lan}: Back đầu tiên đóng tấm, app còn mở`, mo > 0 && (await run(sheets)) < mo && /\.(App|Main)Activity|\.icon\./.test(front()), `${mo} → ${await run(sheets)} tấm, ${front()}`);
    await backs(); const con = pid(); ok(`lần ${lan}: hết tấm thì về màn hình chính, app không tắt`, !front().includes(APP) && con === cu, `${front()} | ${cu} → ${con || 'đã tắt'}`);
    await icon(); ok(`lần ${lan}: bấm icon ngay thì mở lại, không văng`, /\.(App|Main)Activity|\.icon\./.test(front()) && pid() === cu, `${front()} | ${pid()}`);
    await join(); await goto({ settings: 'ai' }); await click('/^Thêm khóa$/'); await wait(1500); const nua = await run(sheets); sh('input keyevent KEYCODE_BACK'); await wait(1200);
    ok(`lần ${lan}: mở lại rồi Back vẫn đóng tấm trước`, nua > 0 && (await run(sheets)) < nua && /\.(App|Main)Activity|\.icon\./.test(front()), `${nua} → ${await run(sheets)}, ${front()}`);
  }
});

await part('Đổi icon app', async () => {
  await join(); await wait(1500); await greet(); const cua = () => sh(`cmd package query-activities --brief -a android.intent.action.MAIN -c android.intent.category.LAUNCHER ${APP}`).split('\n').filter((l) => l.includes(APP + '/')).map((l) => l.trim());
  if (!/MainActivity/.test(cua()[0])) { const l = (await call('open')).local; l.icon = ''; await call('set_local', { local: l }); await wait(800); home(); await wait(9000); await join(); }
  ok('lúc đầu có đúng một cửa vào', cua().length === 1 && /MainActivity/.test(cua()[0]), cua().join(' '));
  for (const [ma, ten] of [['dem', 'dem'], ['giay', 'giay'], ['', 'MainActivity']]) {
    const l = (await call('open')).local; l.icon = ma; await call('set_local', { local: l }); await wait(1000); ok(`chọn "${ma}": app còn mở`, front().includes(APP), front()); home(); for (let i = 0; i < 10 && !(cua().length === 1 && cua()[0].includes(ten)); i++) await wait(1000); await wait(1000);
    ok(`rời app: chỉ còn cửa ${ten}`, cua().length === 1 && cua()[0].includes(ten), cua().join(' ')); shot(`11-icon-${ten}`); const cu = pid(); sh(`monkey -p ${APP} -c android.intent.category.LAUNCHER 1`); const thay = []; for (let i = 0; i < 18; i++) { thay.push(front().includes(APP) ? 'A' : '-'); await wait(500); } ok('bấm icon mới thì app mở và ở yên', thay.slice(-10).every((x) => x === 'A') && !!pid(), `${thay.join('')} | ${front()} | ${cu || 'đã tắt'} → ${pid() || 'không có'}`); if (!thay.slice(-10).every((x) => x === 'A')) ky(); await join();
  }
  const l = (await call('open')).local; l.icon = 'dem'; await call('set_local', { local: l }); await wait(800); const at = await add('Viec sau doi icon'); home(); const late = await came(at, 'Viec sau doi icon'); ok('đổi icon rồi vẫn nhắc', late !== null, `trễ ${late}s`); await wait(2500); ok('tấm nhắc tự hiện', sheet(), front()); shot('11-icon-nhac'); await press('Xong'); await wait(2000);
});

await part('Nhắc sau khi thoát bằng Back', async () => {
  await join(); await wait(1500); const cu = pid(), at = await add('Viec sau Back'); await backs();
  const late = await came(at, 'Viec sau Back'); ok('có thông báo', late !== null, `trễ ${late}s | ${cu} → ${pid()}`);
  await wait(2500); ok('tấm nhắc tự hiện', sheet(), front()); shot('10-nhac-sau-back'); await press('Xong'); await wait(2000);
});

await part('Vuốt khỏi danh sách gần đây rồi mở lại', async () => {
  await join(); await wait(1500); await greet();
  const [w, h] = sh('wm size').match(/(\d+)x(\d+)/).slice(1).map(Number);
  for (const gap of [0, 0, 0, 1, 1, 2, 2, 5]) {
    adb('logcat', '-c'); await icon(); const cu = pid(), task = (sh('dumpsys activity activities').match(/topResumedActivity=.*? t(\d+)/) ?? [])[1];
    home(); await wait(1200); sh(`am stack remove ${task}`); await wait(200 + gap * 1000); const con = pid();
    sh(`monkey -p ${APP} -c android.intent.category.LAUNCHER 1`); const seen = []; for (let i = 0; i < 16; i++) { seen.push(/\.(App|Main)Activity|\.icon\./.test(front()) ? 'A' : '-'); await wait(500); }
    ok(`vuốt bỏ, nghỉ ${gap}s: app mở và ở yên`, seen.slice(-6).every((x) => x === 'A'), `${seen.join('')} | task ${task} | ${cu} → ${con || 'đã tắt'} → ${pid() || 'không có'}`);
    if (seen.slice(-6).every((x) => x === 'A')) { const hong = await alive(); ok(`nghỉ ${gap}s: có nội dung, bấm được`, !hong, hong); shot(`13-vuot-${gap}`); }
    else ky(70);
    const chet = adb('logcat', '-d').split('\n').filter((l) => /Fatal signal|has died|destroyed mutex/.test(l) && /blitz|libc|FORTIFY/.test(l)); if (chet.length) console.log(chet.slice(-6).map((l) => 'LOG ' + l.slice(0, 200)).join('\n'));
  }
});

await part('Vuốt bỏ rồi: widget, lời nhắc, link, cỡ chữ', async () => {
  await join(); await wait(1500); await greet(); await swipe(); await wait(500);
  await goto({ settings: 'ai' }); await wait(2500); ok('mở từ widget tới đúng trang AI', opened() && (await join(false).then(() => says('/Thêm khóa|Thay khóa/', 12000), () => false)), front()); shot('14-widget');
  await click('/^Thêm khóa$/'); await wait(1500); const mo = await run(sheets); sh('input keyevent KEYCODE_BACK'); await wait(1500); ok('Back vẫn đóng tấm trước', mo > 0 && (await run(sheets)) < mo && opened(), `${mo} tấm, ${front()}`);
  await run(`(() => { const a = document.createElement('a'); a.href = 'https://example.com/'; document.body.append(a); a.click(); a.remove(); })()`); await wait(4000); ok('link mở ra ngoài app', !front().includes(APP), front()); shot('14-link'); home(); await icon();
  await join(); const at = await add('Viec sau khi vuot'); await swipe(); const late = await came(at, 'Viec sau khi vuot'); ok('vuốt bỏ, không mở lại: vẫn nhắc', late !== null, `trễ ${late}s | ${pid() || 'đã tắt'}`);
  await wait(3000); ok('tấm nhắc tự hiện', sheet(), front()); shot('14-nhac'); ok('bấm Xong trên tấm', await press('Xong')); await wait(3000); ok('thông báo mất', !note('Viec sau khi vuot'));
  await icon(); await join(false); ok('mở lại: việc đã xong', /done_at"?:"?\d|"done/.test((await stored('Viec sau khi vuot')).join('')), (await stored('Viec sau khi vuot')).join('').slice(0, 300));
  sh('settings put system font_scale 1.3'); await wait(5000); let hong = await alive(); ok('đổi cỡ chữ lúc app đang mở: trang vẫn hiện', !hong, hong); shot('14-co-chu'); sh('settings put system font_scale 1.0'); await wait(5000); hong = await alive(); ok('đổi lại cỡ chữ: trang vẫn hiện', !hong, hong);
});

await part('Back trên màn dựng lại', async () => {
  await join(); await wait(1500); await greet();
  for (const cach of ['widget', 'icon', 'widget', 'icon']) {
    const cu = pid(); await swipe(); await wait(300); const con = pid(); if (cach === 'icon') sh(`monkey -p ${APP} -c android.intent.category.LAUNCHER 1`); await goto({ settings: 'ai' }); await join(false); await wait(1500); ok(`mở bằng ${cach}: một lệnh mở là tới đúng trang AI`, await says('/Thêm khóa|Thay khóa/', 12000), front());
    for (let i = 0; i < 3 && !(await run(`${sheets} > 0`)); i++) { await click('/^Thêm khóa$/'); await until(`${sheets} > 0`, 5000); } await wait(1200); const mo = await run(sheets); if (!mo) shot(`17-chua-mo-${cach}`); sh('input keyevent KEYCODE_BACK'); await wait(1500);
    ok(`mở bằng ${cach}: Back đóng tấm trước`, mo > 0 && (await run(sheets)) < mo && opened(), `${mo} tấm | ${front()} | ${cu} → ${con || 'đã tắt'} → ${pid()}`);
    await backs(); ok(`mở bằng ${cach}: hết tấm thì về màn hình chính, app không tắt`, !front().includes(APP) && !!pid(), front()); await icon();
  }
});

await part('Vuốt và mở lại mười lần: bộ nhớ', async () => {
  await icon(); await join(false); await greet(); await wait(5000); const dau = ram(), so = [];
  for (let i = 0; i < 10; i++) { await swipe(); await wait(400); await icon(); so.push(ram()); }
  await wait(15000); const hong = await alive(), cuoi = ram(), trang = (await pages()).length; shot('15-muoi-lan');
  ok('vẫn mở và dùng được', !hong, hong); ok('chỉ còn một khung sống', trang === 1, `${trang} khung`); ok('bộ nhớ không phình', cuoi < Math.max(...so.slice(0, 3), dau) * 1.6, `${dau} → ${cuoi} MB | ${so.join(' ')}`);
  await swipe(); await wait(8000); const p = pid(), a = cpu(); await wait(40000); const b = cpu(); ok('vuốt bỏ rồi để yên: gần như không ăn CPU', !p || pid() !== p || b - a < 2, `${(b - a).toFixed(2)} giây CPU trong 40 giây | ${p || 'đã tắt'} → ${pid() || 'đã tắt'}`);
});
await part('Quét mã QR trong app', async () => {
  ok('APK xin quyền camera', /android\.permission\.CAMERA/.test(sh(`dumpsys package ${APP}`))); sh(`pm revoke ${APP} android.permission.CAMERA`); await wait(1500);
  await join(); await wait(1500); await greet(); const mo = async () => { await goto({ settings: 'may' }); await wait(1500); await click('/^(Thêm máy|Nối thêm một máy)$/'); await wait(1500); await click('/^Nối với PC$/'); await wait(800); shot('21-ghep'); return click('/^Quét mã QR$/'); };
  const hinh = () => run(`(() => { const v = document.querySelector('video'); return v ? v.videoWidth : -1; })()`), khung = () => run(`!!document.querySelector('video')`);
  if (!(await mo())) { shot('21-khong-thay'); return ok('thấy nút Quét mã QR', false, await run('document.body.innerText.slice(0, 500)')); }
  await wait(3000); shot('21-hoi-quyen'); ok('Android hỏi quyền camera', /permissioncontroller/.test(sh('dumpsys activity activities | grep -m3 -i resumed')) || nodes().some((n) => /camera/i.test(n.say))); ok('hộp hỏi quyền không đóng khung quét', await khung());
  ok('bấm cho phép', (await press('While using the app')) || (await press('Only this time'))); await wait(5000); shot('21-dang-quet'); ok('camera lên hình', (await hinh()) > 0, String(await hinh()));
  sh('input keyevent KEYCODE_BACK'); await wait(1500); ok('Back đóng khung quét, app còn mở', !(await khung()) && front().includes(APP), front());
  ok('mở lại khung quét', await click('/^Quét mã QR$/')); await wait(4000); ok('lần sau không hỏi nữa, có hình', (await hinh()) > 0); home(); await wait(2500); await join(); await wait(1500); ok('rời app thì trả camera', !(await khung())); shot('21-quay-lai');
  sh(`pm revoke ${APP} android.permission.CAMERA`); await wait(2000); await join(); await wait(1500); await greet(); await mo(); await wait(3000); for (const n of ["Don't allow", 'Don’t allow']) if (nodes().some((x) => x.say === n)) await press(n); await wait(2500); shot('21-tu-choi'); ok('từ chối thì nói rõ và còn đường dán mã', await run(`/chưa được dùng camera/.test(document.body.innerText)`), await run('document.body.innerText.slice(0, 400)'));
});
// Android tự gộp hai lời nhắc thành một nhóm. Bấm vào nhóm là cả nhóm mất và app mở ra: hai lời nhắc phải còn ở đâu đó cho người dùng thấy.
await part('Bấm nhóm thông báo thì không mất lời nhắc', async () => {
  await join(); await wait(1500); await greet(); await call('act', { action: 'clear_samples' }).catch(() => {}); for (const s of (await call('open')).stored.filter((s) => s.kind === 'task')) await call('act', { action: { done: { id: (s.body ?? s).id, on: null } } }).catch(() => {});
  const the = () => run(`(() => { const b = [...document.querySelectorAll('button')].find((b) => /^Báo lại/.test(b.innerText.trim()) && b.getClientRects().length && getComputedStyle(b).visibility === 'visible'); let e = b; while (e && !/đến giờ rồi/.test(e.innerText)) e = e.parentElement; return e ? e.innerText.replace(/\\s+/g, ' ') : ''; })()`);
  for (const [k, kieu] of ['app vừa rời đi', 'app vừa rời đi', 'app đã bị vuốt bỏ', 'app đã bị vuốt bỏ', 'Android đã tắt tiến trình', 'app chết sau khi đã báo'].entries()) {
    const mot = `Nhom ${k} mot`, hai = `Nhom ${k} hai`, at = new Date(Math.ceil((Date.now() + 40000) / 60000) * 60000), luc = { day: `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`, minute: at.getHours() * 60 + at.getMinutes() };
    await join(); await wait(1000); for (const x of [mot, hai]) await call('act', { action: { add: { title: x, plan: { start: luc.day, end: luc.day }, time: luc.minute } } }); await wait(2500);
    home(); await wait(1200); if (/vuốt/.test(kieu)) { await icon(); await swipe(); } sh('am start -a android.settings.SETTINGS'); await wait(1000); if (/tiến trình/.test(kieu)) { await wait(1500); sh(`am kill ${APP}`); }
    const a = await came(+at, mot), b = await came(+at, hai); if (a === null || b === null) { ok(`${kieu}: có đủ hai thông báo`, false, `${a} ${b}`); continue; } await wait(6000); if (/chết/.test(kieu)) { sh(`am crash ${APP}`); await wait(5000); console.log('LOG: sau khi app chết còn thông báo', !!note(mot), !!note(hai)); }
    sh('cmd statusbar expand-notifications'); await wait(1800); shot(`24-khay-${k}`); const n = nodes().filter((x) => x.say.includes(mot) || x.say.includes(hai)), cha = nodes().find((x) => x.say === 'BlitzBlitz'); const cho = cha ?? n[0]; const pidCu = sh(`pidof ${APP}`).trim(); if (cho) sh(`input tap ${(n[0] ?? cho).b[0] + 40} ${((n[0] ?? cho).b[1] + (n[0] ?? cho).b[3]) >> 1}`); await wait(7000); shot(`24-sau-${k}`);
    const f = front(), con = [!!note(mot), !!note(hai)]; await join(false).catch(() => {}); let t = await the().catch(() => '');
    // Tấm hay ngăn kéo đang mở thì thẻ đợi phía sau: đóng nó lại rồi phải thấy thẻ.
    if (!t && opened() && !sheet() && (await run(sheets).catch(() => 0))) { console.log('LOG: bấm thông báo vào app mà thẻ bị một tấm đang mở che'); sh('input keyevent KEYCODE_BACK'); await wait(2000); t = await the().catch(() => ''); ok(`${kieu}: đóng tấm đang mở thì thẻ hiện ra`, !!t, t); }
    const man = nodes().map((x) => x.say).join(' / ');
    const thay = (x) => t.includes(x) || (sheet() && man.includes(x)), du = (con[0] || thay(mot) || /\+1/.test(t + man)) && (con[1] || thay(hai) || /\+1/.test(t + man));
    ok(`${kieu}: bấm nhóm xong vẫn còn đủ hai lời nhắc`, du, JSON.stringify({ gop: !!cha && n.length > 0, f, con, t, pid: `${pidCu} → ${sh(`pidof ${APP}`).trim()}` }));
    // Dấu +1 chỉ là lời hứa. Bấm Xong ở thẻ đầu, rồi việc kia phải hiện ra thật và còn chưa xong.
    if (t) { const dau = t.includes(mot) ? mot : hai, kia = dau === mot ? hai : mot; await click('/^Xong$/'); let u = ''; for (const e = Date.now() + 8000; Date.now() < e; await wait(400)) if ((u = await the().catch(() => '')).includes(kia)) break; ok(`${kieu}: trả lời việc đầu thì việc thứ hai hiện ra`, u.includes(kia) && !u.includes(dau), u); shot(`24-hai-${k}`); }
    sh('cmd statusbar collapse'); for (let i = 0; i < 3; i++) { if (!(await press('Đóng'))) break; await wait(700); } await join(); for (const x of [mot, hai]) { const s = (await call('open')).stored.find((s) => s.kind === 'task' && JSON.stringify(s).includes(x)); if (s) await call('act', { action: { done: { id: (s.body ?? s).id, on: null } } }).catch(() => {}); } await wait(1000);
  }
});

// Thẻ trong app và thông báo của máy là một lời nhắc: trả lời một nơi thì nơi kia mất, và không ai bị hỏi hai lần.
await part('Thẻ nhắc khi có tấm đang mở', async () => {
  await join(); await wait(1500); await greet(); await call('act', { action: 'clear_samples' }).catch(() => {});
  // Những thẻ nhắc đang thấy được, và nút của nó có thật sự nằm trên cùng để bấm không.
  const the = () => run(`(() => [...document.querySelectorAll('button')].filter((b) => /^Báo lại/.test(b.innerText.trim()) && b.getClientRects().length && getComputedStyle(b).visibility === 'visible').map((b) => { const r = b.getBoundingClientRect(), top = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2); let e = b; while (e && !/đến giờ rồi/.test(e.innerText)) e = e.parentElement; return { chu: e ? e.innerText.replace(/\\s+/g, ' ') : '', tren: b === top || b.contains(top) }; }))()`).catch(() => []);
  const thay = async (re, ms = 9000) => { let x = []; for (const e = Date.now() + ms; Date.now() < e; await wait(400)) if ((x = await the()).some((c) => re.test(c.chu) && c.tren)) return x; return null; };
  const xong = async () => { for (const s of (await call('open')).stored.filter((s) => s.kind === 'task')) await call('act', { action: { done: { id: (s.body ?? s).id, on: null } } }).catch(() => {}); await wait(1000); };
  const id = async (ten) => { const s = (await call('open')).stored.find((s) => s.kind === 'task' && JSON.stringify(s).includes(ten)); return s && (s.body ?? s).id; };
  const hen = async (...ten) => { const at = new Date(Math.ceil((Date.now() + 40000) / 60000) * 60000), d = `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`; for (const x of ten) await call('act', { action: { add: { title: x, plan: { start: d, end: d }, time: at.getHours() * 60 + at.getMinutes() } } }); await wait(1500); return at; };
  const roi = async () => { home(); await wait(1200); sh('am start -a android.settings.SETTINGS'); await wait(1000); };
  const toi = async (at, ten) => { const s = await came(+at, ten); ok(`${ten}: có thông báo`, s !== null, `trễ ${s}s`); await wait(5000); };
  const bam = async (re) => { sh('cmd statusbar expand-notifications'); await wait(1800); const n = nodes().find((x) => re.test(x.say)); if (n) sh(`input tap ${n.b[0] + 40} ${(n.b[1] + n.b[3]) >> 1}`); await wait(5000); await join(false).catch(() => {}); return !!n; };
  const dongTam = async () => { for (let i = 0; i < 3 && (await run(sheets)); i++) { sh('input keyevent KEYCODE_BACK'); await wait(1200); } };
  const nganKeo = async (i) => { await tabAt(i); await wait(1500); await dongTam(); await drawer(); await wait(1500); return run(sheets); };
  await xong();
  const hai = async (ten, mo) => { ok(`${ten}: có tấm đang mở`, await mo()); const at = await hen(`${ten} mot`, `${ten} hai`); await roi(); await toi(at, `${ten} mot`); await came(+at, `${ten} hai`); await bam(new RegExp(ten)); const x = await thay(new RegExp(ten)); shot(`26-${ten.replace(/ /g, '-')}`); ok(`${ten}: thẻ hiện trên tấm, bấm được, chỉ một thẻ`, x?.length === 1, JSON.stringify(x ?? (await the())));
    if (x) { const kia = x[0].chu.includes(`${ten} mot`) ? 'hai' : 'mot'; await click('/^Xong$/'); ok(`${ten}: trả lời thẻ đầu thì thẻ hai hiện ra`, !!(await thay(new RegExp(`${ten} ${kia}`))), JSON.stringify(await the())); } await dongTam(); await xong(); };
  await hai('Che board', () => nganKeo(2)); await hai('Che tasks', () => nganKeo(0));
  await call('act', { action: { add: { title: 'Viec dang xem' } } }); await wait(1500); const xem = await id('Viec dang xem');
  await hai('Che trang', async () => { await tabAt(0); await wait(1000); await goto({ task: xem }); return until(`[...document.querySelectorAll('.page')].some((e) => e.getClientRects().length)`, 5000); });
  sh('input keyevent KEYCODE_BACK'); await wait(1500);
  // Không được che nhầm.
  let at = await hen('Khong che'); await tabAt(0); await wait(800); await dongTam(); await roi(); await toi(at, 'Khong che'); await icon(); await join(false); let x = await thay(/Khong che/); ok('màn Tasks không có tấm nào: đúng một thẻ', x?.length === 1, JSON.stringify(x));
  await tabAt(2); await wait(1500); await dongTam(); ok('sang Board: thẻ vẫn hiện', !!(await thay(/Khong che/))); await drawer(); await wait(1500); ok('mở tấm mới sau khi quay lại: thẻ ẩn', (await run(sheets)) > 0 && !(await the()).length, JSON.stringify(await the())); shot('26-tam-moi'); await dongTam(); ok('đóng tấm: thẻ hiện lại', !!(await thay(/Khong che/)));
  await goto('quick_add'); ok('widget thêm việc: thẻ không che thanh Add', !(await the()).length, JSON.stringify(await the())); shot('26-them'); await dongTam(); sh('input keyevent KEYCODE_BACK'); await wait(1000); await icon(); await join(false); await xong();
  await nganKeo(2); at = await hen('Trong app'); await wait(Math.max(0, +at - Date.now()) + 9000); ok('tới giờ lúc đang mở tấm trong app: thẻ đợi', (await run(sheets)) > 0 && !(await the()).length, JSON.stringify(await the())); await dongTam(); ok('đóng tấm: thẻ hiện ra', !!(await thay(/Trong app/))); await xong();
  at = await hen('Bam mot minh'); await tabAt(0); await wait(800); await dongTam(); await roi(); await toi(at, 'Bam mot minh'); ok('bấm được thông báo lẻ', await bam(/Bam mot minh/)); shot('26-le'); x = await the(); ok('trang của chính việc đó: không bị thẻ đè lên', !(await run(`[...document.querySelectorAll('.page')].some((e) => e.getClientRects().length)`)) || !x.length, JSON.stringify(x)); sh('input keyevent KEYCODE_BACK'); await wait(1500); await xong();
  // Đang ở trong app, kéo khay xuống bấm nhóm: trang không bị ẩn lần nào. Thẻ có thể đợi tấm đóng, nhưng không được mất.
  await icon(); await join(false); await nganKeo(2); at = await hen('Khay mot', 'Khay hai'); await wait(Math.max(0, +at - Date.now()) + 9000); const co = !!note('Khay mot') || !!note('Khay hai'); await bam(/Khay (mot|hai)/); console.log('LOG: bấm khay lúc ở trong app: có thông báo', co, '| thẻ ngay lúc đó', JSON.stringify(await the())); await dongTam(); ok('bấm khay lúc ở trong app: đóng tấm thì còn thẻ hoặc còn thông báo', !!(await thay(/Khay/)) || !!note('Khay mot') || !!note('Khay hai'), JSON.stringify(await the())); await xong();
});

await part('Thẻ trong app và thông báo đi cùng nhau', async () => {
  await join(); await wait(1500); await greet(); await call('act', { action: 'clear_samples' }).catch(() => {});
  const the = () => run(`(() => { const b = [...document.querySelectorAll('button')].find((b) => /^Báo lại/.test(b.innerText.trim()) && b.getClientRects().length && getComputedStyle(b).visibility === 'visible'); let e = b; while (e && !/đến giờ rồi/.test(e.innerText)) e = e.parentElement; return e ? e.innerText.replace(/\\s+/g, ' ') : ''; })()`).catch(() => '');
  const hen = async (ten) => { const at = new Date(Math.ceil((Date.now() + 40000) / 60000) * 60000), d = `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`; await join(); await wait(1000); await call('act', { action: { add: { title: ten, plan: { start: d, end: d }, time: at.getHours() * 60 + at.getMinutes() } } }); await wait(2500); await icon(); await swipe(); sh('am start -a android.settings.SETTINGS'); const s = await came(+at, ten); ok(`${ten}: có thông báo`, s !== null, `trễ ${s}s`); await wait(6000); return at; };
  const cho = async (f, ms = 12000) => { for (const e = Date.now() + ms; Date.now() < e; await wait(500)) if (await f()) return true; return false; };
  const khay = async (re) => { sh('cmd statusbar expand-notifications'); await wait(1800); const n = nodes().find((x) => re.test(x.say)); if (n) sh(`input tap ${(n.b[0] + n.b[2]) >> 1} ${(n.b[1] + n.b[3]) >> 1}`); await wait(1500); return !!n; };
  await hen('Tra loi the'); await icon(); await join(false); ok('mở bằng icon: thẻ hiện', await cho(async () => (await the()).includes('Tra loi the')), await the()); shot('25-icon'); await click('/^Xong$/'); ok('trả lời ở thẻ: thông báo mất', await cho(() => !note('Tra loi the')));
  await hen('Tra loi khay'); await icon(); await join(false); ok('mở bằng icon: thẻ hiện, lần hai', await cho(async () => (await the()).includes('Tra loi khay')), await the()); ok('bấm Xong trong khay', await khay(/^(Xong|XONG)$/)); sh('cmd statusbar collapse'); ok('trả lời ở khay: thẻ mất', await cho(async () => !(await the()).includes('Tra loi khay')), await the()); shot('25-khay');
  sh(`am crash ${APP}`); await wait(5000); await join(); await wait(9000); ok('app chết rồi mở lại: việc đã trả lời không hiện nữa', !/Tra loi/.test(await the()) && !note('Tra loi'), await the()); shot('25-mo-lai');
  await hen('Bam le'); ok('bấm được thông báo lẻ', await khay(/Bam le/)); await wait(5000); shot('25-le'); await join(false).catch(() => {}); ok('thông báo lẻ: thấy việc đó', (await the()).includes('Bam le') || (sheet() && nodes().some((x) => x.say.includes('Bam le'))) || (await run('document.body.innerText').catch(() => '')).includes('Bam le'), `${front()} | ${await the()}`);
});

// Khóa giả, nên không lần nào mất tiền: máy chủ từ chối trước khi làm gì.
await part('Gói nghe trên điện thoại', async () => {
  await join(); await wait(1500); await greet(); await goto({ settings: 'ai' }); await wait(1500);
  const goi = () => call('voice_pack', { tongues: ['en'] }).catch((e) => ({ loi: String(e) })); console.log('gói lúc đầu', JSON.stringify(await goi()));
  ok('bấm Tải về', await click('/^Tải về$/')); await wait(2500); shot('23-dang-tai'); let g; for (const e = Date.now() + 240000; Date.now() < e; await wait(3000)) if ((g = await goi()).ready) break; ok('tải xong gói tiếng Anh', g?.ready === true, JSON.stringify(g)); shot('23-xong');
  sh('cmd connectivity airplane-mode enable'); await wait(2500); const im = await run(`(async () => { try { return JSON.stringify(await window.__TAURI__.core.invoke('voice_pack', { tongues: ['en'] })); } catch (e) { return 'lỗi ' + JSON.stringify(e); } })()`); ok('mất mạng: gói vẫn dùng được', /"ready":true/.test(im), im); sh('cmd connectivity airplane-mode disable'); await wait(2500);
  sh(`pm grant ${APP} android.permission.RECORD_AUDIO`); await wait(1000); await join(); await wait(1500); await goto('voice'); await wait(4000); shot('23-dang-nghe'); ok('micro mở bằng gói trên máy', await run(`[...document.querySelectorAll('button')].some((b) => b.getAttribute('aria-label') === 'Nói xong')`)); ok('app không bị tắt vì hết bộ nhớ', !!pid(), `${ram()} MB`);
});
await part('Mép máy: thanh trạng thái và bàn phím', async () => {
  const mep = (n) => run(`parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--safe-${n}')) || 0`);
  // Không chỉ có biến: hàng trên cùng của màn phải nằm hẳn dưới thanh trạng thái.
  const dung = async (ten) => { const cao = await mep('top'), nut = await run(`Math.min(...[...document.querySelectorAll('button')].map((e) => e.getBoundingClientRect()).filter((r) => r.width && r.height && r.right > 0 && r.x < innerWidth && r.y > -5).map((r) => r.y))`); ok(`${ten}: đầu màn hình nằm dưới thanh trạng thái`, cao > 10 && nut >= cao, `mép ${cao}, nút trên cùng ở ${nut}`); shot(`25-${ten.replace(/\W+/g, '-')}`); };
  await join(); await wait(1500); await greet(); await dung('sau man chao');
  for (let i = 0; i < 3; i++) { sh(`am force-stop ${APP}`); await wait(1200); await icon(); await join(false); await until(`!!document.querySelector('nav')`, 15000); await dung(`mo tu tat han ${i + 1}`); }
  for (const [chu, ma] of [['English', 'en'], ['Tiếng Việt', 'vi']]) {
    await goto({ settings: 'chung' }); await wait(1500); await run(`[...document.querySelectorAll('button')].find((e) => e.innerText.trim() === '${chu}')?.scrollIntoView({ block: 'center' })`); await wait(600); await click(`/^${chu}$/`);
    ok(`Cài đặt: đổi sang ${chu}`, await until(`document.documentElement.lang === '${ma}' && !!document.querySelector('nav')`, 12000)); await wait(2500); await dung(`cai dat ${ma}`);
  }
  await tabAt(2); await wait(1500); ok('nút menu ở đầu màn bấm được', (await drawer()) && (await until(ngan, 4000))); shot('25-ngan'); sh('input keyevent KEYCODE_BACK'); await wait(1000);
  const day = await mep('bottom'); await drawer(); await wait(1200); await tapAt(`[...document.querySelectorAll('input')].find((e) => { const r = e.getBoundingClientRect(); return r.width && r.x >= 0; })`); await wait(2500); const go = /mInputShown=true/.test(sh('dumpsys input_method')), luc = await mep('bottom'); shot('25-ban-phim'); sh('input keyevent KEYCODE_BACK'); await wait(2000); const sau = await mep('bottom');
  ok('bàn phím mở thì mép dưới về 0, đóng thì trở lại', go && luc === 0 && sau === day, `bàn phím ${go}, ${day} → ${luc} → ${sau}`);
  await run('location.reload()').catch(() => {}); await wait(4000); await join(false); await dung('trang tai lai');
  const at = await add('Viec xem mep'); await swipe(); const tre = await came(at, 'Viec xem mep'); ok('vuốt bỏ rồi vẫn nhắc', tre !== null, `trễ ${tre}s`); await wait(3000); await press('Đóng'); await wait(1500); await icon(); await join(false); await until(`!!document.querySelector('nav')`, 15000); await dung('mo lai sau khi duoc nhac');
});

await part('Ủng hộ tác giả', async () => {
  await join(); await wait(1500); await greet(); await goto({ settings: 'chung' }); await wait(1500);
  const cuon = (chu) => run(`(() => { const e = [...document.querySelectorAll('button')].find((e) => e.innerText.trim() === '${chu}'); e?.scrollIntoView({ block: 'center' }); return !!e; })()`);
  ok('có nút Xem mã', await cuon('Xem mã')); await wait(700); shot('22-muc');
  await click('/^Xem mã$/'); ok('bảng mã mở, ảnh hiện', await until(`(() => { const i = document.querySelector('img[src$="support/techcombank.png"]'); return !!i && i.naturalWidth > 0 && i.getBoundingClientRect().width >= 200; })()`)); ok('có tên và số', await says('/Techcombank/') && await says('/8383838354/')); await wait(700); shot('22-bang');
  { const dem = () => [...sh('content query --uri content://media/external/images/media --projection _display_name:relative_path:is_pending').matchAll(/_display_name=(.*?), relative_path=(.*?), is_pending=(\d)/g)].filter((m) => /Pictures\/BlitzBlitz/.test(m[2]) && /Techcombank/.test(m[1]) && m[3] === '0').map((m) => m[1]);
    await cuon('Tải ảnh QR'); await wait(500); const o = await run(`[...document.querySelectorAll('button')].filter((e) => /^(Tải ảnh QR|Chép số tài khoản)$/.test(e.innerText.trim())).map((e) => { const r = e.getBoundingClientRect(); return [e.innerText.trim(), r.left >= 0 && r.right <= innerWidth && e.scrollWidth <= e.clientWidth + 1]; })`); ok('hai nút vừa bề ngang màn hình', o.length === 2 && o.every((x) => x[1]), JSON.stringify(o));
    await click('/^Tải ảnh QR$/'); ok('tải ảnh QR: có báo', await says('/Đã lưu BlitzBlitz Techcombank/')); shot('22-tai'); let ten; for (const e = Date.now() + 15000; Date.now() < e && !(ten = dem()[0]); await wait(600)); ok('ảnh QR vào album BlitzBlitz', !!ten, ten);
    if (ten) { execFileSync('adb', ['pull', `/sdcard/Pictures/BlitzBlitz/${ten}`, `${ANH}/22-qr-tai-ve.png`], { stdio: 'ignore' }); ok('ảnh QR tải về giống hệt ảnh gốc', readFileSync(`${ANH}/22-qr-tai-ve.png`).equals(readFileSync('ui/app/assets/support/techcombank.png'))); } await wait(5000); }
  await cuon('Chép số tài khoản'); await wait(500); const bao = []; /* Bấm một lần: chép xong Android hiện khung xem trước đè lên nút, bấm nữa là trúng nút chia sẻ của nó. */ for (const lan of [1]) { await click('/^Chép số tài khoản$/'); for (const h = Date.now() + 5000; Date.now() < h; await wait(150)) { const c = await run(`(document.body.innerText.match(/Đã chép số tài khoản|Chưa chép được[^\\n]*/) ?? [''])[0]`); if (c) { bao.push(c); break; } } await wait(700); if (lan === 1) shot('22-chep-ngay'); await wait(9000); } ok('chép được, có báo', bao[0] === 'Đã chép số tài khoản', JSON.stringify(bao)); shot('22-chep');
  sh('input keyevent KEYCODE_BACK'); await wait(1200); ok('Back đóng bảng mã, app còn mở', opened() && !(await run(`!!document.querySelector('img[src$="support/techcombank.png"]')`)));
  await cuon('Mở trang'); await wait(700); await click('/^Mở trang$/'); await wait(5000); ok('Mở trang ra khỏi app, sang trình duyệt', !opened(), front()); shot('22-trang');
});
// Đọc lại bộ nhớ tạm bằng cách dán thật vào một ô chữ dựng tạm, rồi bỏ ô đó đi.
const nutChep = () => {
  const dan = async () => { await run(`(() => { const t = document.createElement('textarea'); t.id = 'o-dan'; t.style.cssText = 'position:fixed;top:40%;left:10px;width:200px;height:80px;z-index:2147483647'; (document.querySelector('[role="dialog"]') ?? document.body).append(t); t.focus(); return document.activeElement === t; })()`); await wait(900); sh('input keyevent 279'); await wait(900); return run(`(() => { const t = document.getElementById('o-dan'); const v = t.value; t.remove(); return v; })()`); };
  const cuon = (chu) => run(`(() => { const e = [...document.querySelectorAll('button')].find((e) => (e.getAttribute('aria-label') || e.innerText).trim() === '${chu}'); e?.scrollIntoView({ block: 'center' }); return !!e; })()`);
  const cho = (chu) => run(`(() => { const e = [...document.querySelectorAll('button')].find((e) => /${chu}/.test((e.getAttribute('aria-label') || e.innerText).trim())); return e ? Math.round(e.getBoundingClientRect().y) : null; })()`);
  const phim = () => /mInputShown=true/.test(sh('dumpsys input_method'));
  const thu = async (ten, nut, dung, anh) => {
    ok(`${ten}: có nút`, await cuon(nut)); await wait(900); const truoc = await cho(nut); await click(`/^${nut}$/`); await wait(600); shot(anh);
    const sau = await cho(`${nut}|Đã chép`); ok(`${ten}: màn hình không nhảy`, truoc !== null && sau !== null && Math.abs(truoc - sau) < 4, `${truoc} → ${sau}`); ok(`${ten}: không bật bàn phím`, !phim());
    const ra = await dan(); ok(`${ten}: dán ra đúng`, dung(ra), `${ra?.length} chữ, ${ra?.split('\n').length} dòng`); await wait(500); return ra;
  };
  return { cuon, cho, thu };
};
await part('Nút chép trên điện thoại', async () => {
  const { cuon, cho, thu } = nutChep();
  await join(); await wait(1500); await greet(); await call('act', { action: 'clear_samples' }).catch(() => {}); for (let i = 0; i < 3 && await run(`/đến giờ rồi/.test(document.body.innerText)`); i++) { await click('/^(Đóng|Đóng lời nhắc)$/'); await wait(900); } await goto({ settings: 'chung' }); await wait(1500);
  await cuon('Xem mã'); await wait(700); await click('/^Xem mã$/'); await wait(1500);
  await thu('số tài khoản', 'Chép số tài khoản', (v) => v === '8383838354', '24-so');
  for (let i = 0; i < 4 && !(await run(`(() => { const n = document.querySelector('nav[aria-label="Màn chính"]'); const r = n?.getBoundingClientRect(); return !!r && r.height > 0 && !!document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)?.closest('nav'); })()`)); i++) { sh('input keyevent KEYCODE_BACK'); await wait(1200); }
  const muc = await run(`[...document.querySelectorAll('nav[aria-label="Màn chính"] a, nav[aria-label="Màn chính"] button')].map((e) => (e.getAttribute('aria-label') || e.innerText).trim())`); const o = muc.findIndex((m) => /Profile|Hồ sơ/.test(m)); ok('có mục Profile', o >= 0, muc.join(', '));
  await tabAt(o); await wait(1800); shot('24-profile');
  const mo = (await cho('^MYSELF\\.md$')) !== null ? 'MYSELF.md' : 'Đưa file vào'; await cuon(mo); await wait(800); ok('mở được bảng MYSELF.md', (await click(mo === 'MYSELF.md' ? '/^MYSELF\\.md$/' : '/^Đưa file vào$/')) && await until(`[...document.querySelectorAll('button')].some((b) => /Dùng AI khác/.test(b.innerText))`), mo); await cuon('Dùng AI khác'); await wait(700); await click('/^Dùng AI khác$/'); await wait(900);
  await thu('câu lệnh', 'Chép câu lệnh', (v) => /^Mình gửi kèm file/.test(v) && v.includes('\n\nLuật:\n- '), '24-cau-lenh');
  await click('/^Xuất ra$/'); await wait(1200);
  await thu('bản xuất ra', 'Chép', (v) => /^# An/.test(v), '24-xuat');
});
await ghep('Nút chép mã ghép máy', async () => {
  const { thu } = nutChep(); await goto({ settings: 'may' }); await wait(1500); await click('/^(Thêm máy|Nối thêm một máy)$/'); await wait(2500);
  const chu = (await run('document.body.innerText')).replace(/\s+/g, ''); // mã ghép không in ra log
  await thu('mã ghép máy', 'Chép mã', (v) => v?.trim().length > 20 && chu.includes(v.replace(/\s+/g, '')), '24-ma-ghep');
});
const GIA = 'sk-or-v1-' + '0'.repeat(64);
await part('AI và micro qua API, khóa giả', async () => {
  await join(); await wait(1500); await greet(); sh(`pm revoke ${APP} android.permission.RECORD_AUDIO`); await wait(1500); await join(); await wait(1500);
  await until(`document.querySelectorAll('nav[aria-label="Màn chính"] a, nav[aria-label="Màn chính"] button').length > 3`); await goto({ settings: 'ai' }); await wait(1500); if (!(await says('/Nghe bằng gì/', 3000))) { console.log('LOG: lần mở Cài đặt đầu tiên không tới nơi, mở lại'); await goto({ settings: 'ai' }); await wait(1500); } const page = await run('document.body.innerText'); shot('12-ai');
  for (const t of ['API', 'Nghe bằng gì', 'Gói trên máy', 'Qua API', 'Tiếng bạn nói', 'Gói nghe', 'Micro', 'Chưa có khóa']) ok(`trang AI có "${t}"`, page.includes(t));
  for (const t of ['Codex', 'Claude', 'MCP']) ok(`trang AI không có "${t}"`, !page.includes(t));
  let local = (await call('open')).local; ok('nghe qua API tắt sẵn, model miễn phí', local.api.hears === false && /free/.test(local.api.model.id), JSON.stringify(local.api).slice(0, 300));
  await goto('voice'); if ((await call('voice_pack', { tongues: ['en'] })).ready) console.log('LOG: gói nghe đã tải ở phần trước, bỏ qua bước này'); else ok('chưa có gói nghe: micro chỉ đường tới Cài đặt', await says('/tải gói nghe trong Cài đặt/') && await says('/Mở Cài đặt/'), front()); shot('12-micro-chua-goi');
  const hoi = await call('ai_chat', { turns: [{ mine: true, text: 'chào' }], board: null, calls: [] }).then((r) => 'trả lời ' + JSON.stringify(r), (e) => String(e)); ok('chưa có khóa: hỏi Zét thì báo, không văng', !!pid() && /khóa/i.test(hoi), hoi.slice(0, 250));
  await wait(4000); await goto({ settings: 'ai' }); await wait(1000); ok('bấm Thêm khóa', await click('/^Thêm khóa$/')); await wait(1200); ok('ô khóa nhận chữ', await field('Khóa API', GIA)); await wait(300); shot('12-o-khoa');
  await click('/^Lưu khóa$/'); ok('khóa sai: máy chủ từ chối, app nói rõ (TLS chạy)', await says('/không nhận khóa/', 25000)); shot('12-khoa-sai');
  ok('khóa không lộ trong vùng riêng của app', !/sk-or-v1/.test(sh(`run-as ${APP} sh -c 'cat shared_prefs/vault.xml'`)), sh(`run-as ${APP} sh -c 'cat shared_prefs/vault.xml'`).replace(/\s+/g, ' ').slice(0, 160));
  sh(`am force-stop ${APP}`); await wait(1000); await join(); await wait(2000); await goto({ settings: 'ai' });
  ok('tắt hẳn mở lại: vẫn nhớ khóa', await says('/Khóa không đúng/', 20000)); shot('12-mo-lai');
  local = (await call('open')).local; await call('set_local', { local: { ...local, api: { ...local.api, hears: true } } }); sh(`am force-stop ${APP}`); await wait(1000); await join(); await wait(2500);
  const cuMic = pid(); await swipe(); await icon(); await join(false); console.log(`tiến trình trước và sau khi vuốt: ${cuMic} → ${pid()}`); ok('vuốt bỏ rồi mở lại: vẫn nhớ khóa', await goto({ settings: 'ai' }).then(() => says('/Khóa không đúng/', 20000)));
  await goto('voice'); const tu = await allow(/^Don.t allow$/); ok('lần đầu Android hỏi quyền micro', !!tu, tu); ok('từ chối: có câu báo, không văng', await says('/chưa được dùng micro/') && !!pid()); shot('12-tu-choi');
  await wait(4500); await goto('voice'); const cho = await allow(/^(While using the app|Only this time)$/); ok('hỏi lại lần nữa', !!cho, cho); await wait(2000); shot('12-dang-nghe');
  const the = await run(`[...document.querySelectorAll('button')].some((b) => b.getAttribute('aria-label') === 'Nói xong')`); ok('cho phép: thanh Add task đang nghe', the === true, `${the}`);
  const cu = pid(); home(); await wait(2500); await icon(); ok('đang nói mà về màn hình chính rồi quay lại: không văng', pid() === cu && /\.(App|Main)Activity|\.icon\./.test(front()), `${cu} → ${pid()}`); shot('12-quay-lai');
  await backs(); await icon(); await join(); await goto({ settings: 'ai' }); await click('/^Thay khóa$/'); await wait(1200); ok('bấm Xóa khóa', await click('/^Xóa khóa$/')); ok('xóa rồi thì báo Chưa có khóa', await says('/Chưa có khóa/')); 
  sh(`am force-stop ${APP}`); await wait(1000); await join(); await wait(2000); await goto({ settings: 'ai' }); ok('tắt hẳn mở lại: vẫn là Chưa có khóa', await says('/Chưa có khóa/', 15000));
});

// CAP_NHAT = "bản một=apk,bản hai=apk": app đang cài là bản cũ hơn cả hai. Xem .github/workflows/thu-cap-nhat.yml.
if (process.env.CAP_NHAT) await part('tự cập nhật', async () => {
  const { serve, CUA } = await import('./tin.mjs'); const [mot, hai] = process.env.CAP_NHAT.split(',').map((x) => x.split('='));
  const state = { version: mot[0], files: { android: mot[1] }, lech: true }; globalThis.webCu?.stop(); const web = (globalThis.webCu = await serve(state)); adb('reverse', `tcp:${CUA}`, `tcp:${CUA}`);
  const ban = () => (sh(`dumpsys package ${APP}`).match(/versionName=(\S+)/) ?? [])[1], the = `(document.querySelector('section[aria-label="Có bản mới"]')?.innerText ?? '')`, hoi = () => call('update_check').then((v) => String(v), (e) => 'lỗi ' + e.message);
  const till = async (f, ms = 60000) => { for (const e = Date.now() + ms; Date.now() < e; await wait(500)) if (await f()) return true; return false; };
  const man = () => nodes().map((n) => n.say).filter(Boolean).join(' / ').slice(0, 300);
  await join(); await greet(); console.log('đang cài', ban()); let r = await hoi(); ok('tin sai chữ ký: từ chối', /lỗi.*chữ ký/.test(r) && !(await run(the)), r);
  state.lech = false; state.hong = true; r = await hoi(); ok('file hỏng: không nhận', !/sẵn sàng cài/.test(await run(the)), r); state.hong = false;
  await gat(); r = await hoi(); console.log('hỏi lại:', r, '|', (await run(the)).replace(/\n/g, ' / ')); if (!/sẵn sàng cài/.test(await run(the))) console.log('mạng máy ảo tính tiền theo dung lượng nên chưa tải sẵn'); ok('thẻ báo hiện', await until(`${the}.includes('${mot[0]}')`)); shot('16-the');
  await call('act', { action: { add: { title: 'Viec truoc cap nhat' } } });
  await click('/^Cập nhật$/'); ok('lần đầu: mở trang quyền cài ứng dụng', await till(() => /settings/i.test(front())), front()); await wait(1500); shot('16-quyen'); sh('input keyevent KEYCODE_BACK'); await wait(2500);
  ok('không cho quyền: app còn mở, có câu báo', opened() && (await until(`/bật quyền/.test(document.body.innerText)`)), front()); shot('16-khong-cho'); ok('thẻ vẫn còn để bấm lại', await until(`${the}.includes('Cập nhật')`)); await wait(6000);
  await click('/^Cập nhật$/'); await till(() => /settings/i.test(front())); await wait(1500); const nut = nodes().find((n) => /Allow from this source/i.test(n.say)); if (nut) sh(`input tap ${(nut.b[0] + nut.b[2]) >> 1} ${(nut.b[1] + nut.b[3]) >> 1}`); await wait(2000); ok('bật quyền', /allow/.test(sh(`appops get ${APP} REQUEST_INSTALL_PACKAGES`)), sh(`appops get ${APP} REQUEST_INSTALL_PACKAGES`).trim()); if (/settings/i.test(front())) sh('input keyevent KEYCODE_BACK'); await wait(3000);
  // Có máy tắt app ngay lúc bật quyền: mở lại rồi bấm lần nữa.
  // Android tắt app để cài: chờ cài xong đã, mở app giữa lúc đó thì lệnh mở bị bỏ.
  await till(() => ban() === mot[0], 20000);
  if (ban() !== mot[0] && (!pid() || (opened() && !(await until(`/Đang cài/.test(${the})`, 2000).catch(() => false))))) { console.log('phải bấm lại sau khi bật quyền'); await join(); await until(`${the}.includes('Cập nhật')`, 20000); await click('/^Cập nhật$/'); }
  // Từ Android 12, app tự cập nhật chính nó thì Android cài luôn. Máy nào vẫn hỏi thì thử cả nút Hủy rồi mới Cài.
  await till(() => /installer/i.test(front()) || ban() === mot[0], 60000); const hoiDau = /installer/i.test(front()); console.log('Android có hỏi lần đầu không:', hoiDau);
  if (hoiDau) {
    await wait(1500); shot('16-android-hoi'); console.log('hộp hỏi:', man()); ok('bấm Hủy', await press('Cancel')); await wait(3000);
    await join(false); ok('hủy: vẫn bản cũ, app còn mở, thẻ còn nút', ban() !== mot[0] && opened() && (await until(`${the}.includes('Cập nhật')`)), `${ban()} | ${front()}`); shot('16-huy');
    await click('/^Cập nhật$/'); await till(() => /installer/i.test(front()), 40000); await wait(1500); ok('bấm Cài', (await press('Update')) || (await press('Install')));
  }
  ok('lên bản một', await till(() => ban() === mot[0], 90000), ban()); await wait(5000); console.log('sau khi cài:', front(), pid() || 'app đã tắt'); shot('16-xong-mot');
  await join(); ok('mở lại: dữ liệu còn', (await stored('Viec truoc cap nhat')).length > 0); ok('mở lại: không mời bản đang dùng', !(await run(the)));
  // Lần hai không được hỏi nữa, và lời nhắc đặt trước khi cài vẫn phải tới dù không ai mở app.
  state.version = hai[0]; state.files.android = hai[1]; ok('thấy bản hai', (await hoi()) === 'true' && (await until(`${the}.includes('${hai[0]}')`)), await run(the));
  const t = new Date(Math.ceil((Date.now() + 75000) / 60000) * 60000), day = `${t.getFullYear()}-${two(t.getMonth() + 1)}-${two(t.getDate())}`; await call('act', { action: { add: { title: 'Nhac sau cap nhat', plan: { start: day, end: day }, time: t.getHours() * 60 + t.getMinutes() } } }); await wait(2500);
  await click('/^Cập nhật$/'); let hoiLai = false; ok('lên bản hai', await till(async () => { if (/installer/i.test(front())) { hoiLai = true; await press('Update'); } return ban() === hai[0]; }, 90000), ban()); console.log('lần sau Android có hỏi lại không (do Android tự quyết):', hoiLai); await wait(1500); shot('16-xong-hai'); console.log('sau khi cài:', front(), pid() || 'app đã tắt');
  const chuong = sh('dumpsys alarm').split('\n').filter((l) => /ReminderReceiver|blitzblitz\.RING/.test(l)); console.log('chuông đang đặt:', chuong.slice(0, 6).map((l) => l.trim().slice(0, 140)).join(' || ')); ok('chuông theo kiểu mới', chuong.some((l) => /blitzblitz\.RING/.test(l)));
  const late = await came(+t, 'Nhac sau cap nhat'); ok('cập nhật xong, chưa mở app: vẫn nhắc đúng giờ', late !== null, `trễ ${late}s`); await wait(2500); shot('16-nhac'); await press('Xong'); await wait(1500);
  await join(); ok('bản hai: dữ liệu còn', (await stored('Viec truoc cap nhat')).length > 0); console.log('máy chủ:', web.asked.join(' ')); web.stop();
});

console.log('\nlog của app:\n' + adb('logcat', '-d', '-s', 'BlitzRemind:*', 'BlitzWidget:*', 'BlitzKeep:*', 'AndroidRuntime:E').split('\n').slice(-60).join('\n'));
console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0);
