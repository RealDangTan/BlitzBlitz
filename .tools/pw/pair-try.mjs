// Hai app thật, dữ liệu riêng, ghép với nhau qua server chạy ngay trên máy này. node pair-try.mjs <exe>
import { app } from './real.mjs';
import { ROOT } from './lib.mjs';
import { start } from '../../server/test/dev.mjs';
const exe = process.argv[2];
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let bad = 0;
const ok = (name, yes, more = '') => { if (!yes) bad++; console.log(yes ? 'ĐẠT ' : 'HỎNG', name, yes ? '' : more); };
const until = async (f, ms = 15000) => { for (const end = Date.now() + ms; Date.now() < end; await wait(150)) if (await f()) return true; return false; };
const server = await start();
const open = (n) => app({ exe, data: `${ROOT}/.tools/tmp/pair-${n}`, port: 9400 + n });
const [a, b] = [await open(1), await open(2)];
try {
  const [pa, pb] = [await a.page('main'), await b.page('main')];
  const call = (p, cmd, args = {}) => p.evaluate(([c, x]) => window.__TAURI__.core.invoke(c, x).then((v) => ({ v: v ?? null }), (e) => ({ e: String(e) })), [cmd, args]);
  const text = (p) => p.evaluate(() => document.body.innerText);
  const act = (p, action) => call(p, 'act', { action });
  // Máy A đã dùng một thời gian: qua màn chào, có việc của mình.
  await wait(1500);
  await pa.locator('input').first().fill('An'); await pa.getByText('Tiếp', { exact: true }).click(); await pa.getByText('Tiếp', { exact: true }).click(); await pa.getByText('Vào BlitzBlitz').click();
  await wait(800);
  ok('máy A thêm việc', !(await act(pa, { add: { title: 'Việc có từ trước khi ghép' } })).e);
  const first = await call(pa, 'pair_first', { server: `http://127.0.0.1:${server.port}` });
  ok('máy A tạo phòng', !first.e, first.e);
  const code = await call(pa, 'pair_code');
  ok('có mã ghép và mã QR', code.v?.text && code.v?.svg?.includes('<svg'), JSON.stringify(code).slice(0, 200));
  const join = await call(pb, 'pair_join', { code: code.v.text });
  ok('máy B nhập mã', !join.e, join.e);
  ok('máy B nhận tên và việc cũ, qua luôn màn chào', await until(async () => (await text(pb)).includes('Việc có từ trước khi ghép')), (await text(pb)).slice(0, 200));
  await act(pb, { add: { title: 'Thêm từ máy B' } });
  ok('việc thêm ở B hiện ở A', await until(async () => (await text(pa)).includes('Thêm từ máy B')));
  const list = await call(pa, 'pairing');
  ok('A thấy cả hai máy', list.v?.devices?.length === 2, JSON.stringify(list).slice(0, 300));
  // Mất mạng: server tắt, hai bên vẫn làm được việc.
  await server.stop();
  await wait(500);
  ok('mất server vẫn thêm được việc', !(await act(pa, { add: { title: 'Lúc mất mạng' } })).e && await until(async () => (await text(pa)).includes('Lúc mất mạng'), 3000));
} catch (e) { ok('chạy hết bài', false, String(e).slice(0, 400)); } finally {
  await Promise.all([a.close(), b.close()]);
  await server.stop().catch(() => {});
}
console.log(a.said.join(''), b.said.join(''), bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
process.exit(0);
