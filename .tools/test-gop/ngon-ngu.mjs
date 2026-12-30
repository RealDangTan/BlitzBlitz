// node ngon-ngu.mjs <exe cũ, 1.5.0 hay 1.5.1> <exe mới>: người dùng cũ giữ tiếng Việt, máy sạch mở bằng tiếng Anh, đổi ở màn chào, và máy mới
// để tiếng Anh nối vào PC tiếng Việt thì PC không bị đổi. Dữ liệu riêng, server đồng bộ chạy ngay trên máy.
import { wait, until, ok, end, part, call, act, start, text, stored } from './chung.mjs';
import { app } from '../pw/real.mjs'; import { ROOT } from '../pw/lib.mjs'; import { start as server } from '../../server/test/dev.mjs';
const [cu, moi] = process.argv.slice(2), T = `${ROOT}/.tools/tmp`;
setTimeout(() => { ok('chạy hết trong 10 phút', false, 'bài thử bị kẹt'); end(); }, 600000);
const tieng = (p) => p.evaluate(() => document.documentElement.lang), anh = (p, n) => p.screenshot({ path: `${T}/nn-${n}.png` }).catch(() => {});
const la = (p, l, ms = 12000) => until(async () => (await tieng(p)) === l, ms);
const nut = (p, t) => p.getByText(t, { exact: true }).first();
const menu = (p) => p.locator('nav[aria-label="Main screen"], nav[aria-label="Màn chính"]').first();
const mo = async (data, port, keep = false) => { const a = await app({ exe: moi, data: `${T}/${data}`, port, keep }), m = await a.page('main', 20000, false); m.setDefaultTimeout(6000); await until(async () => (await m.locator('input').first().isVisible()) || (await menu(m).isVisible()), 15000); await wait(800); return { a, m }; };
/** Qua màn chào bằng tiếng Anh. `nhieu`: chọn dùng trên nhiều máy. */
const vaoAnh = async (m, nhieu) => { await m.locator('input').first().fill('An'); await nut(m, 'Next').click(); await wait(800); await nut(m, 'Next').click(); await wait(800); await nut(m, nhieu ? 'Several devices' : 'Only this device').click(); await nut(m, 'Enter BlitzBlitz').click(); await wait(2500); };

await part('Cập nhật từ bản cũ, chưa từng đổi ngôn ngữ', async () => {
  const o = { data: `${T}/nn-cu`, port: 9511 }; let a = await start({ exe: cu, ...o }); await act(a.m, { add: { title: 'Việc cũ của An' } }); ok('dữ liệu cũ không có ô ngôn ngữ', !JSON.stringify(await stored(a.m, 'prefs')).includes('"lang"'), await stored(a.m, 'prefs')); await wait(900); await a.close(); await wait(900);
  const b = await mo('nn-cu', 9512, true); await wait(2000); ok('cửa sổ chính vẫn tiếng Việt', (await tieng(b.m)) === 'vi' && (await b.m.locator('nav[aria-label="Màn chính"]').count()) > 0, await tieng(b.m)); await anh(b.m, 'cu');
  const d = await b.a.page('desk-0'); ok('widget vẫn tiếng Việt', (await tieng(d)) === 'vi', await tieng(d)); await b.a.close(); await wait(900);
});

await part('Máy sạch để tiếng Anh', async () => {
  const { a, m } = await mo('nn-anh', 9513); const s = await text(m); await anh(m, 'chao-anh'); ok('màn chào tiếng Anh, có nút Tiếng Việt', (await tieng(m)) === 'en' && /Tiếng Việt/.test(s) && /Next/.test(s) && !/Tiếp/.test(s), s.slice(0, 300));
  await vaoAnh(m, false); const t = JSON.stringify(await stored(m, 'task')) + JSON.stringify(await stored(m, 'habit')) + JSON.stringify(await stored(m, 'board')); ok('việc, habit và board mẫu tiếng Anh', /Check the box on the left/.test(t) && /Drink water/.test(t) && /First board/.test(t) && !/Uống nước|Board đầu tiên/.test(t), t.slice(0, 400)); ok('vào app vẫn tiếng Anh', (await tieng(m)) === 'en'); await anh(m, 'vao-anh');
  await a.close(); await wait(900); const b = await mo('nn-anh', 9514, true); ok('mở lại vẫn tiếng Anh', (await tieng(b.m)) === 'en' && (await menu(b.m).isVisible())); await b.a.close(); await wait(900);
});

await part('Máy sạch để tiếng Anh, dùng nhiều máy', async () => { const { a, m } = await mo('nn-nhieu', 9515); await vaoAnh(m, true); const s = await text(m); await anh(m, 'nhieu'); ok('mở thẳng phần nối máy', /Devices and backup/.test(s), s.slice(0, 400)); await a.close(); await wait(900); });

await part('Máy sạch, bấm Tiếng Việt rồi tắt giữa chừng', async () => {
  const { a, m } = await mo('nn-viet', 9516); await nut(m, 'Tiếng Việt').click(); ok('màn chào đổi sang tiếng Việt', (await la(m, 'vi')) && (await until(async () => /Tiếp/.test(await text(m)) && /English/.test(await text(m)))), (await text(m)).slice(0, 300)); await anh(m, 'chao-viet'); await a.close(); await wait(900);
  const b = await mo('nn-viet', 9517, true); ok('mở lại màn chào vẫn tiếng Việt', (await tieng(b.m)) === 'vi' && /Tiếp/.test(await text(b.m)), (await text(b.m)).slice(0, 300));
  await b.m.locator('input').first().fill('An'); await nut(b.m, 'Tiếp').click(); await wait(800); await nut(b.m, 'Tiếp').click(); await wait(800); await nut(b.m, 'Vào BlitzBlitz').click(); await wait(2500); const t = JSON.stringify(await stored(b.m, 'task')); ok('việc mẫu tiếng Việt', /Bấm ô bên trái/.test(t) && (await tieng(b.m)) === 'vi', t.slice(0, 200)); await b.a.close(); await wait(900);
});

// PC cũ: dữ liệu từ 1.5.0, không có ô ngôn ngữ. Hai cách nối: ngay trong màn chào, và vào app trước rồi mới nối như lựa chọn "Several devices".
for (const [ten, truoc, i] of [['nối ngay trong màn chào', true, 0], ['vào app trước rồi mới nối', false, 1]]) await part(`Máy mới tiếng Anh, ${ten}`, async () => {
  const kho = await server(), noi = `nn-pc-${i}`; const c = await start({ exe: cu, data: `${T}/${noi}`, port: 9520 + i * 4 }); await act(c.m, { add: { title: 'Việc của PC' } }); await wait(900); await c.close(); await wait(900);
  const pc = await mo(noi, 9521 + i * 4, true), may = await mo(`nn-may-${i}`, 9522 + i * 4);
  try {
    await call(pc.m, 'pair_first', { server: `http://127.0.0.1:${kho.port}` }); const { text: code } = await call(pc.m, 'pair_code');
    if (truoc) { await nut(may.m, 'Connect to another device').click(); await wait(900); await may.m.locator('input, textarea').first().fill(code); await may.m.keyboard.press('Enter'); await wait(4000); await anh(may.m, `noi-${i}`); for (let k = 0; k < 4 && !(await menu(may.m).isVisible()); k++) { const o = may.m.locator('input').first(); if (await o.isVisible().catch(() => false)) await o.fill('An'); for (const t of ['Enter BlitzBlitz', 'Vào BlitzBlitz', 'Next', 'Tiếp']) if (await nut(may.m, t).isVisible().catch(() => false)) { await nut(may.m, t).click(); break; } await wait(1500); } }
    else { await vaoAnh(may.m, true); await call(may.m, 'pair_join', { code }); }
    ok('máy mới nhận được việc của PC', await until(async () => JSON.stringify(await stored(may.m, 'task')).includes('Việc của PC'), 20000)); await wait(4000); await anh(pc.m, `pc-${i}`); await anh(may.m, `may-${i}`);
    ok('PC vẫn tiếng Việt', (await tieng(pc.m)) === 'vi', `PC: ${await tieng(pc.m)}`); ok('máy mới thành tiếng Việt', await la(may.m, 'vi', 6000), `máy mới: ${await tieng(may.m)}`);
  } finally { await may.a.close(); await pc.a.close(); await kho.stop(); await wait(900); }
});
await part('PC tiếng Anh, máy mới chọn Tiếng Việt rồi nối', async () => {
  const kho = await server(), pc = await mo('nn-pc-anh', 9530), may = await mo('nn-may-viet', 9531);
  try {
    await vaoAnh(pc.m, false); await call(pc.m, 'pair_first', { server: `http://127.0.0.1:${kho.port}` }); const { text: code } = await call(pc.m, 'pair_code');
    await nut(may.m, 'Tiếng Việt').click(); await la(may.m, 'vi'); await wait(1500); await may.m.locator('input').first().fill('An'); await nut(may.m, 'Tiếp').click(); await wait(800); await nut(may.m, 'Tiếp').click(); await wait(800); await nut(may.m, 'Vào BlitzBlitz').click(); await wait(2500); ok('trước khi nối máy mới là tiếng Việt', (await tieng(may.m)) === 'vi');
    await call(may.m, 'pair_join', { code }); ok('máy mới thành tiếng Anh', await la(may.m, 'en', 20000), await tieng(may.m)); await wait(3000); ok('PC vẫn tiếng Anh', (await tieng(pc.m)) === 'en', await tieng(pc.m));
  } finally { await may.a.close(); await pc.a.close(); await kho.stop(); }
});
end();
