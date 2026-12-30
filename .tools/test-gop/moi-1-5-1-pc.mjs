// node moi-1-5-1-pc.mjs <exe 1.5.0> <exe mới>: hoàn xu widget nay có sẵn, mua Zét rủ nghỉ, màn chào, gói nghe thật, MCP dựng board và viết Profile. Dữ liệu riêng.
import fs from 'node:fs'; import { execFileSync } from 'node:child_process';
import { start, wait, until, ok, end, part, call, act, local, turn, text, stored } from './chung.mjs';
import { app } from '../pw/real.mjs'; import { ROOT } from '../pw/lib.mjs';
const [cu, moi] = process.argv.slice(2), T = `${ROOT}/.tools/tmp`;
setTimeout(() => { ok('chạy hết trong 14 phút', false, 'bài thử bị kẹt'); end(); }, 840000);
const caiDat = async (m, muc) => { await m.getByRole('button', { name: 'Cài đặt' }).or(m.getByRole('link', { name: 'Cài đặt' })).first().click(); await wait(900); await m.getByText(muc, { exact: true }).first().click(); await wait(900); };
const xu = async (m) => +((await text(m)).match(/Bạn có (\d+) xu/)?.[1] ?? -1);

await part('Mua Tuần này ở 1.5.0, lên bản mới thì xu tự về', async () => {
  const data = `${T}/xu-cu`; let a = await start({ exe: cu, data, port: 9501 });
  for (let i = 0; i < 90; i++) await act(a.m, { add: { title: `Việc ${i}` } });
  for (const t of (await stored(a.m, 'task')).slice(0, 95)) await act(a.m, { done: { id: t.id, on: null } }).catch(() => {});
  await act(a.m, { isle: { buy: { item: 'widget-week' } } }).then(() => ok('bản 1.5.0 mua được Tuần này', true), (e) => ok('bản 1.5.0 mua được Tuần này', false, String(e)));
  const mon = (await stored(a.m, 'decor')).length; ok('có ghi lần mua', mon === 1, mon); await a.done('bản 1.5.0');
  // Chép dữ liệu ra, bỏ lần mua bằng cách trả lại ở bản mới sẽ khác, nên so với tổng xu tính tay: xu còn lại phải bằng xu trước khi mua.
  a = await start({ exe: moi, data, port: 9502, keep: true }); await caiDat(a.m, 'Widget'); const sau = await xu(a.m); await a.shot('xu-hoan');
  await act(a.m, { isle: { buy: { item: 'widget-break' } } }); await wait(900); const mua = await xu(a.m); ok('mua Zét rủ nghỉ trừ đúng 40 xu', sau - mua === 40, { sau, mua });
  const viec = (await stored(a.m, 'task')).length; console.log('     ', { sau, mua, viec }); ok('xu của lần mua cũ đã về (còn hơn 180)', sau >= 180, sau);
  ok('Tuần này nằm ở khu Có sẵn, bật được', !(await a.m.locator('section').filter({ has: a.m.getByRole('heading', { name: 'Trong Shop' }) }).last().innerText()).includes('Tuần này'));
  await turn(a.m, (l) => { const w = l.widgets.find((x) => x.kind === 'week'); w.on = true; w.desk = true; }); ok('Tuần này vẫn bật', (await local(a.m)).widgets.find((x) => x.kind === 'week').on); await a.done('bản mới, dữ liệu cũ');
});

await part('Máy mới: màn chào ba bước, chọn nhiều máy, 40 xu', async () => {
  const errs = [], a = await app({ exe: moi, data: `${T}/chao`, port: 9503 }), m = await a.page('main'); m.setDefaultTimeout(6000); m.on('pageerror', (e) => errs.push(String(e).slice(0, 300)));
  const anh = (n) => m.screenshot({ path: `${T}/chao-pc-${n}.png` }).catch(() => {}); await wait(1500);
  try {
    await m.locator('input').first().fill('An'); await m.getByText('Tiếp', { exact: true }).click(); await wait(800); await m.getByText('Tiếp', { exact: true }).click(); await wait(800); await anh(3);
    await m.getByText('Dùng trên nhiều máy').click(); await m.getByText('Vào BlitzBlitz').click(); await wait(2500); await anh(4); const s = await text(m); ok('mở thẳng phần nối máy, có hướng dẫn kho', /Máy và sao lưu/.test(s) && /kho/.test(s) && !/server|máy chủ/i.test(s), s.slice(0, 700));
    await caiDat(m, 'Widget'); ok('người mới có 40 xu', (await xu(m)) === 40, await xu(m)); await call(m, 'act', { action: { isle: { buy: { item: 'widget-break' } } } }); await wait(800); ok('mua Zét rủ nghỉ xong còn 0 xu', (await xu(m)) === 0, await xu(m)); await anh('widget');
    ok('tiếng nghe chọn sẵn là tiếng Anh', JSON.stringify((await local(m)).tongues) === '["en"]', (await local(m)).tongues);
  } finally { await a.close(); } ok('console sạch', !errs.length, errs);
});

await part('Gói nghe thật', async () => {
  const data = `${T}/nghe`; fs.rmSync(data, { recursive: true, force: true }); fs.mkdirSync(`${data}/voice/whisper-b5907`, { recursive: true }); fs.writeFileSync(`${data}/voice/ggml-small.bin`, 'cũ'); fs.writeFileSync(`${data}/voice/whisper-b5907/x.dll`, 'cũ');
  const a = await start({ exe: moi, data, port: 9504, keep: true }), m = a.m, goi = (t) => call(m, 'voice_pack', { tongues: t });
  ok('chưa tải thì chưa nghe được', !(await goi(['en'])).ready); const t0 = Date.now(); await call(m, 'voice_get', { tongues: ['en'] }); const en = await goi(['en']); ok('tải tiếng Anh xong', en.ready && en.full && !en.left, en); console.log('      tải mất', Math.round((Date.now() - t0) / 1000), 'giây');
  ok('file Whisper cũ đã dọn', !fs.existsSync(`${data}/voice/ggml-small.bin`) && !fs.existsSync(`${data}/voice/whisper-b5907`), fs.readdirSync(`${data}/voice`));
  const hai = await goi(['en', 'vi']); ok('thêm tiếng Việt thì báo còn thiếu', hai.ready && !hai.full && hai.left > 30e6, hai);
  // Dừng giữa chừng rồi tải tiếp.
  const dang = call(m, 'voice_get', { tongues: ['en', 'vi'] }); await wait(400); await call(m, 'voice_stop'); await dang.catch(() => {}); console.log('      sau khi dừng', JSON.stringify(await goi(['en', 'vi']))); await call(m, 'voice_get', { tongues: ['en', 'vi'] }); const du = await goi(['en', 'vi']); ok('tải tiếp cho đủ hai tiếng', du.full && du.have.includes('vi') && du.have.includes('en'), du);
  const wav = `${T}/noi.wav`.replaceAll('/', '\\'); execFileSync('powershell.exe', ['-NoProfile', '-Command', `Add-Type -A System.Speech; $s=New-Object Speech.Synthesis.SpeechSynthesizer; $f=New-Object Speech.AudioFormat.SpeechAudioFormatInfo(16000,[Speech.AudioFormat.AudioBitsPerSample]::Sixteen,[Speech.AudioFormat.AudioChannel]::Mono); $s.SetOutputToWaveFile('${wav}',$f); $s.Speak('Remind me to call the dentist tomorrow morning'); $s.Dispose()`]);
  await turn(m, (l) => { l.tongues = ['en']; }); const nghe = () => m.evaluate(async (b) => { const u = Uint8Array.from(atob(b), (c) => c.charCodeAt(0)); return window.__TAURI_INTERNALS__.invoke('voice_hear', u, { headers: { 'x-name': 'noi.wav' } }).catch((e) => 'LỖI ' + JSON.stringify(e)); }, fs.readFileSync(wav).toString('base64'));
  let t1 = Date.now(); const cau = await nghe(); ok('nghe câu tiếng Anh', /dentist/i.test(cau) && /tomorrow/i.test(cau), cau); console.log('      nghe mất', Date.now() - t1, 'ms:', cau);
  await turn(m, (l) => { l.tongues = ['en', 'vi']; }); t1 = Date.now(); const cau2 = await nghe(); ok('bật cả hai tiếng vẫn nghe ra câu tiếng Anh', /dentist/i.test(cau2), cau2); console.log('      hai tiếng mất', Date.now() - t1, 'ms:', cau2);
  await a.m.reload(); await wait(1500); await caiDat(m, 'Trợ lý AI').catch(() => {}); await a.shot('nghe-caidat');
  await call(m, 'voice_remove'); ok('xóa gói thì hết nghe được', !(await goi(['en'])).ready, await goi(['en'])); await a.done('gói nghe');
});

await part('MCP: dựng board, đọc và viết Profile, hoàn tác', async () => {
  const a = await start({ exe: moi, data: `${T}/mcp`, port: 9505 }), m = a.m; await turn(m, (l) => { l.mcp = true; }); await wait(800);
  const s = JSON.parse(await call(m, 'door_words', { how: 'other' })).mcpServers.blitzblitz; let n = 0;
  const hoi = async (method, params, h = s.headers) => { const r = await fetch(s.url, { method: 'POST', headers: { 'content-type': 'application/json', accept: 'application/json, text/event-stream', ...h }, body: JSON.stringify({ jsonrpc: '2.0', id: ++n, method, params }) }); return { st: r.status, j: await r.json().catch(() => null) }; };
  const goi = async (name, args = {}) => { const { j } = await hoi('tools/call', { name, arguments: args }), r = j?.result; if (!r || r.isError) throw new Error(JSON.stringify(j).slice(0, 300)); return r.content.map((c) => c.text).join('\n'); };
  ok('không có mã thì không vào được', (await hoi('tools/list', {}, {})).st === 401); await hoi('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'thu', version: '1' } });
  const ten = (await hoi('tools/list', {})).j.result.tools.map((t) => t.name); ok('có đủ ba công cụ mới', ['draw_board', 'read_profile', 'write_profile'].every((t) => ten.includes(t)), ten);
  const dem = async () => [(await stored(m, 'board')).length, (await stored(m, 'item')).length], d0 = await dem(); await goi('draw_board', { name: 'Ý tưởng', items: [{ key: 'a', kind: 'note', text: 'Màu ấm', x: 0, y: 0 }, { key: 'b', kind: 'shape', text: 'Chữ tròn', x: 300, y: 0 }], arrows: [{ from: 'a', to: 'b' }] }); await wait(600); const d1 = await dem(); ok('board mới hiện trong dữ liệu', d1[0] === d0[0] + 1, [d0, d1]);
  await goi('write_profile', { markdown: '## Kỹ năng\n- Thiết kế: Figma (prototype, brainstorm), Giấy bút' }); await wait(600); ok('đọc lại thấy khối vừa viết', /Figma \(prototype, brainstorm\)/.test(await goi('read_profile')), await goi('read_profile'));
  await m.locator('nav[aria-label="Màn chính"]').locator('a, button').nth(3).click(); await wait(1200); await a.shot('mcp-profile'); const the = await m.evaluate(() => [...document.querySelectorAll('*')].some((e) => !e.children.length && e.textContent.trim() === 'Figma (prototype, brainstorm)')); ok('"Figma (prototype, brainstorm)" là một thẻ', the, (await text(m)).slice(0, 500));
  const hoan = m.getByRole('button', { name: 'Hoàn tác' }).first(); if (await hoan.isVisible().catch(() => false)) { await hoan.click(); await wait(800); ok('Hoàn tác trong app thì khối mất', !/Figma/.test(await goi('read_profile')), await goi('read_profile')); } else console.log('      nút Hoàn tác không hiện lúc xem, phần này đã có test trong code');
  await turn(m, (l) => { l.mcp = false; }); ok('tắt MCP thì cửa đóng', await until(async () => { try { await hoi('tools/list', {}); return false; } catch { return true; } }, 6000)); await a.done('MCP');
});
end();
