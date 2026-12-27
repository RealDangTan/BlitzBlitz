// node viec-theo-gio.mjs <exe cũ> <exe mới>: Effort đọc từ giờ trên lịch, và việc tạo ở bản cũ được sửa lại một lần khi mở bản mới.
import { ROOT } from '../pw/lib.mjs';
import { start, wait, until, ok, end, part, act, stored, day, tab, text } from './chung.mjs';
const [cu, moi] = process.argv.slice(2), data = `${ROOT}/.tools/tmp/theo-gio`, plan = { start: day(), end: day() };
const viec = async (m, t) => (await stored(m, 'task')).map((s) => ({ effort: '15m', ...s.fields, id: s.id })).find((x) => x.title === t);
const la = async (m, t, e) => { const v = await until(async () => { const x = await viec(m, t); return x?.effort === e && x; }, 4000); ok(`${t}: Effort ${e}`, v, (await viec(m, t))?.effort); };
let a = await start({ exe: cu, data, port: 9481 }), m = a.m;
await part('bản cũ tạo việc', async () => {
  for (const [title, more] of [['Cu ba gio', { time: 540, until: 720 }], ['Cu da chon', { time: 540, until: 720, effort: '15m' }], ['Cu khong gio', {}], ['Cu da xong', { time: 540, until: 720 }], ['Cu ca ngay', { time: 480, until: 960 }]]) await act(m, { add: { title, plan, ...more } });
  const x = await viec(m, 'Cu da xong'); await act(m, { done: { id: x.id, on: null } }); await wait(800); await la(m, 'Cu ba gio', '15m');
});
await a.done('bản cũ'); a = await start({ exe: moi, data, keep: true, port: 9482 }); m = a.m;
await part('mở bằng bản mới', async () => { await wait(2500); await la(m, 'Cu ba gio', 'half'); await la(m, 'Cu ca ngay', 'day'); await la(m, 'Cu da chon', '15m'); await la(m, 'Cu khong gio', '15m'); await la(m, 'Cu da xong', '15m'); });
await part('các mốc độ dài', async () => { for (const [phut, e] of [[15, '15m'], [35, '15m'], [40, '1h'], [150, '1h'], [155, 'half'], [360, 'half'], [365, 'day']]) { const title = `Dai ${phut}`; await act(m, { add: { title, plan, time: 480, until: 480 + phut } }); await la(m, title, e); } });
await part('đổi giờ, bỏ giờ, tự chọn', async () => {
  await act(m, { add: { title: 'Doi gio', plan, time: 540, until: 600 } }); const { id } = await viec(m, 'Doi gio'), sua = (e) => act(m, { edit: { ids: [id], edits: [e] } });
  await la(m, 'Doi gio', '1h'); await sua({ time: [540, 720] }); await la(m, 'Doi gio', 'half'); await sua({ time: [null, null] }); await wait(500); await la(m, 'Doi gio', 'half'); await sua({ effort: '15m' }); await la(m, 'Doi gio', '15m'); await sua({ time: [540, 960] }); await wait(500); await la(m, 'Doi gio', '15m');
});
await part('XP lúc xong, và nút đổi Effort', async () => {
  const tab0 = () => tab(m, 0); await tab0(); const co = async (t) => (await stored(m, 'completion')).map((s) => ({ effort: '15m', ...s.fields, id: s.id })).filter((x) => x.of === t);
  for (const [title, more, nut] of [['Xong ba gio', { time: 540, until: 720 }, false], ['Xong khong gio', {}, true]]) {
    await act(m, { add: { title, plan, ...more } }); await wait(900); const { id } = await viec(m, title); const o = m.getByRole('checkbox', { name: new RegExp(title) }).or(m.getByRole('button', { name: new RegExp(`(Xong|Hoàn thành|Tick).*${title}`) })).first();
    const bam = await o.isVisible().catch(() => false); if (bam) await o.click(); else await act(m, { done: { id, on: null } }); await wait(1300); await a.shot(`gio-${nut ? 'khong' : 'co'}`); console.log('   lần xong:', JSON.stringify(await co(id)).slice(0, 400)); if (bam) ok(`${title}: ${nut ? 'có' : 'không có'} nút Đổi Effort`, /Đổi Effort/.test(await text(m)) === nut); else console.log('   không tìm thấy ô tick trên màn'); await wait(6000);
  }
});
await part('chấm trên Priority Matrix', async () => { const n = m.getByRole('button', { name: /^Priority Matrix/ }).or(m.getByRole('tab', { name: /^Priority Matrix/ })).or(m.getByRole('radio', { name: /^Priority Matrix/ })).first(); await n.click(); await wait(1200); await a.shot('gio-matrix'); });
await a.done('bản mới'); a = await start({ exe: moi, data, keep: true, port: 9483 }); await part('mở lại lần hai', async () => { await wait(1500); await la(a.m, 'Cu ba gio', 'half'); await la(a.m, 'Doi gio', '15m'); await la(a.m, 'Cu da xong', '15m'); }); await a.done('mở lại'); end();
