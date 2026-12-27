// node chon-thu-muc.mjs <exe>: hàng chọn thư mục ở Profile và ở Cài đặt. Dấu tích và mũi tên không đè nhau, bấm đâu trúng đó.
import { mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { ROOT } from '../pw/lib.mjs';
import { start, wait, until, ok, end, part, call, tab } from './chung.mjs';
const docs = execFileSync('powershell', ['-NoProfile', '-Command', "[Environment]::GetFolderPath('MyDocuments')"], { encoding: 'utf8' }).trim(), goc = `${docs}/BlitzThu`;
const DAI = 'Thu muc ten rat dai de xem chu co bi cat bang dau ba cham truoc khi cham dau tich';
for (const d of ['Co ca hai/Ben trong', `${DAI}/Con`, 'Chi file', 'Khac']) mkdirSync(`${goc}/${d}`, { recursive: true });
for (const d of ['Co ca hai', DAI, 'Chi file', 'Khac']) writeFileSync(`${goc}/${d}/a.md`, '# a');
const a = await start({ exe: process.argv[2], data: `${ROOT}/.tools/tmp/thu-muc`, port: 9470 }), m = a.m;
/** Chỗ của dấu tích, mũi tên và chữ trong hàng có tên này. */
const hang = (ten) => m.evaluate((ten) => {
  const nut = [...document.querySelectorAll('button[aria-pressed]')].find((b) => b.innerText.split('\n')[0].trim() === ten && b.getClientRects().length); if (!nut) return null;
  const o = nut.parentElement, r = (e) => { const b = e?.getBoundingClientRect(); return b ? { l: b.left, r: b.right, t: b.top, b: b.bottom } : null; }, vao = [...o.querySelectorAll('button')].find((b) => b !== nut);
  const tich = [...o.children].find((e) => e.getAttribute('aria-hidden') === 'true'), g = (e) => { const b = e.getBoundingClientRect(); return document.elementFromPoint((b.left + b.right) / 2, (b.top + b.bottom) / 2); };
  const chu = [...nut.querySelectorAll('span > span')].filter((e) => getComputedStyle(e).display === 'block').map((e) => ({ ...r(e), cat: e.scrollWidth > e.clientWidth }));
  return { chon: nut.getAttribute('aria-pressed'), hang: r(nut), tich: r(tich?.querySelector('svg')), vao: r(vao?.querySelector('svg')), trungVao: vao ? vao.contains(g(vao)) : null, trungTich: tich ? nut.contains(g(tich)) : null, chu };
}, ten);
const xem = async (o, ten, deep) => {
  const h = await hang(ten); if (!h) return ok(`${o}: thấy hàng ${ten.slice(0, 12)}`, false); const n = `${o}, ${ten.slice(0, 12)}`;
  ok(`${n}: đang chọn, có dấu tích`, h.chon === 'true' && !!h.tich); if (!h.tich) return;
  if (deep) { ok(`${n}: dấu tích đứng trước mũi tên, không đè`, h.tich.r <= h.vao.l, `tích ${h.tich.l | 0}-${h.tich.r | 0}, mũi tên ${h.vao.l | 0}-${h.vao.r | 0}`); ok(`${n}: giữa mũi tên là nút vào trong`, h.trungVao); }
  else ok(`${n}: không có mũi tên, dấu tích sát lề`, !h.vao && h.hang.r - h.tich.r < 24, `${h.hang.r - h.tich.r}`);
  ok(`${n}: bấm dấu tích như bấm hàng`, h.trungTich); ok(`${n}: chữ không chạm dấu tích`, h.chu.every((c) => c.r <= h.tich.l + 1), h.chu);
  if (ten === DAI) ok(`${n}: tên dài bị cắt`, h.chu[0].cat);
};
const chon = (ten) => m.locator('button[aria-pressed]', { hasText: ten }).first().click(), vao = (ten) => m.getByRole('button', { name: new RegExp(`^(Vào trong|Open|Go into|Into) .*${ten}`) }).first();
await part('Profile: thêm project từ máy', async () => {
  await tab(m, 3); await wait(800); const nut = m.getByRole('button', { name: /^(Thêm project|Add project)/ }).first(); if (!(await nut.isVisible().catch(() => false))) await m.getByRole('button', { name: 'Main', exact: true }).first().click(); await nut.click(); await wait(1200);
  await m.getByRole('button', { name: 'Documents', exact: true }).first().click(); await wait(1000); await chon('BlitzThu'); await wait(1000);
  const cu = await hang('Khac'); ok('hàng chưa chọn: không có dấu tích', cu && !cu.tich && cu.chon === 'false'); await a.shot('thu-muc-0');
  await chon('Co ca hai'); await wait(900); await xem('Profile', 'Co ca hai', true); await a.shot('thu-muc-1');
  await chon(DAI); await wait(900); await xem('Profile', DAI, true); await a.shot('thu-muc-2'); await chon('Chi file'); await wait(900); await xem('Profile', 'Chi file', false);
  await chon('Co ca hai'); await wait(700); const h = await hang('Co ca hai'); await m.mouse.click((h.vao.l + h.vao.r) / 2, (h.vao.t + h.vao.b) / 2); ok('bấm giữa mũi tên: vào trong thư mục', await until(() => hang('Ben trong'))); await a.shot('thu-muc-3');
});
await part('Cài đặt: chỗ để bản sao lưu', async () => {
  await tab(m, 4).catch(() => {}); if (!/Sao lưu|Backup/.test(await m.evaluate(() => document.body.innerText))) { await m.getByRole('button', { name: /^(Cài đặt|Settings)$/ }).first().click().catch(() => {}); await wait(800); }
  const trang = await m.evaluate(() => [...document.querySelectorAll('button, a')].filter((e) => e.getClientRects().length).map((e) => (e.getAttribute('aria-label') || e.innerText).trim().slice(0, 40))); console.log('các nút:', trang.join(' | ').slice(0, 900));
  const t = m.getByRole('button', { name: /thiết bị|sao lưu|Dữ liệu|Đồng bộ/i }).or(m.getByRole('link', { name: /thiết bị|sao lưu|Dữ liệu|Đồng bộ/i })).first(); await t.click(); await wait(900); await a.shot('thu-muc-cd');
  console.log('các nút sau:', (await m.evaluate(() => [...document.querySelectorAll('button')].filter((e) => e.getClientRects().length).map((e) => (e.getAttribute('aria-label') || e.innerText).trim().slice(0, 40)))).join(' | ').slice(0, 900));
  await m.getByText('Nơi lưu', { exact: true }).first().locator('xpath=following::button[normalize-space()="Đổi"][1]').click(); await wait(500); await m.getByText('Chọn chỗ khác', { exact: true }).first().click(); await wait(900);
  await vao('Documents').click(); await wait(800); await vao('BlitzThu').click(); await wait(800);
  for (const [t, d] of [['Co ca hai', true], [DAI, true], ['Chi file', false]]) { await chon(t); await wait(400); await xem('Cài đặt', t, d); } await a.shot('thu-muc-4');
  await chon('Co ca hai'); await m.setViewportSize({ width: 1000, height: 620 }).catch(() => {}); await wait(700); await xem('Cửa sổ hẹp', 'Co ca hai', true); await chon(DAI); await wait(400); await xem('Cửa sổ hẹp', DAI, true); await a.shot('thu-muc-5');
});
await a.done('app'); rmSync(goc, { recursive: true, force: true }); end();
