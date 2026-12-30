// Kéo sang màn hình khác, trên ui/dist-demo. Trình duyệt chỉ có một cửa sổ, nên thử riêng từng bên:
// bên gửi (ẩn khối khi chuột đã sang) và bên nhận (vẽ thứ được gửi tới, hết kéo thì không để lại bóng).
// Kéo thật giữa hai cửa sổ của app thì phải thử trên máy có hai màn hình.
import { serve, open, ROOT } from '../pw/lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`), browser = await open();
let bad = 0;
const pin = (kind, at) => ({ kind, on: true, bar: true, desk: true, at });
const NOTE = { kind: 'note', on: true, bar: true, desk: false, at: null };
async function visit(name, query, widgets, steps) {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh' });
  const p = await ctx.newPage(), errors = [];
  p.setDefaultTimeout(5000);
  p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 500)));
  p.on('pageerror', (e) => errors.push(String(e).slice(0, 500)));
  await p.addInitScript((l) => { sessionStorage['blitz-local'] ??= JSON.stringify(l); }, { widgets });
  await p.goto(`http://127.0.0.1:${site.port}/?sample&desk&keep${query}`);
  await p.waitForSelector('[data-screen]', { timeout: 15000 }).catch(() => errors.push('trang trống'));
  await p.waitForTimeout(500);
  const must = (ok, what) => { if (!ok) errors.push(what); };
  const shot = (s) => p.screenshot({ path: `${ROOT}/.tools/tmp/man-${name}-${s}.png` });
  // Chỉ tính là thấy khi khối có mặt và không bị ẩn.
  const box = (sel) => p.evaluate((q) => { const e = document.querySelector(q); if (!e) return null; const r = e.getBoundingClientRect(), s = getComputedStyle(e); return s.visibility === 'hidden' || s.display === 'none' || !r.width || [e, ...e.querySelectorAll(':scope > div')].some((x) => getComputedStyle(x).visibility === 'hidden') ? null : [r.left, r.top, r.width, r.height].map(Math.round); }, sel);
  const saved = () => p.evaluate(() => JSON.parse(sessionStorage['blitz-local']));
  const drift = async (body) => { await p.evaluate((d) => dispatchEvent(new CustomEvent('blitz', { detail: d })), JSON.stringify({ event: 'drift', body })); await p.waitForTimeout(250); };
  try { await steps(p, { must, shot, box, saved, drift }); } catch (e) { errors.push(`bước hỏng: ${String(e).slice(0, 400)}`); await shot('hong'); }
  bad += errors.length;
  console.log(errors.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errors)].join('\n   '));
  await ctx.close();
}
const near = (b, x, y) => b && Math.abs(b[0] - x) <= 2 && Math.abs(b[1] - y) <= 2;
await Promise.all([
  visit('gui', '&screens=1440,0,1920,1080', [pin('today', [500, 200]), NOTE], async (p, { must, shot, box, saved }) => {
    const cu = await box('[data-pin=today]'), dau = await box('[data-pin=today] header h3');
    await p.mouse.move(dau[0] + 20, dau[1] + 8); await p.mouse.down(); await p.mouse.move(900, 400, { steps: 5 }); await p.waitForTimeout(200);
    must(await box('[data-pin=today]'), 'còn ở màn này mà không thấy khối');
    await p.mouse.move(1700, 500, { steps: 6 }); await p.waitForTimeout(250); await shot('da-sang');
    must(!(await box('[data-pin=today]')), 'chuột đã sang màn kia mà khối còn vẽ ở đây');
    await p.mouse.move(700, 400, { steps: 6 }); await p.waitForTimeout(250); await shot('keo-ve');
    must(await box('[data-pin=today]'), 'kéo về mà khối không hiện lại');
    await p.mouse.up(); await p.waitForTimeout(400);
    const w = (await saved()).widgets.find((x) => x.kind === 'today'), moi = await box('[data-pin=today]');
    must(moi && moi[0] !== cu[0] && w.at[0] < 1440 && !w.edge, `kéo sang rồi về: ${moi}, lưu ${JSON.stringify(w)}`);
    const h = await box('[data-pin=today] header h3');
    await p.mouse.move(h[0] + 20, h[1] + 8); await p.mouse.down(); await p.mouse.move(1000, 400, { steps: 4 }); await p.mouse.move(1446, 500, { steps: 6 }); await p.waitForTimeout(200); await p.mouse.up(); await p.waitForTimeout(400);
    const s = (await saved()).widgets.find((x) => x.kind === 'today');
    must(s.at[0] >= 1440 && !s.edge, `thả ngay sau mép chung: ${JSON.stringify(s)}`); must(!(await box('[data-pin=today]')), 'thả bên kia rồi mà ở đây còn vẽ');
  }),
  visit('gui-mep-ngoai', '&screens=1440,0,1920,1080', [pin('today', [500, 200]), NOTE], async (p, { must, box, saved }) => {
    const h = await box('[data-pin=today] header h3');
    await p.mouse.move(h[0] + 20, h[1] + 8); await p.mouse.down(); await p.mouse.move(1800, 500, { steps: 6 }); await p.mouse.move(3355, 500, { steps: 8 }); await p.waitForTimeout(200); await p.mouse.up(); await p.waitForTimeout(400);
    const s = (await saved()).widgets.find((x) => x.kind === 'today'); must(s.edge === 'right' && s.at[0] >= 1440, `thả ở mép ngoài cùng của màn kia thì nép: ${JSON.stringify(s)}`);
  }),
  visit('nhan', '&second&screens=-1440,0,1440,900', [pin('today', [-900, 200]), NOTE], async (p, { must, shot, box, drift }) => {
    must(!(await box('[data-pin=today]')), 'widget ở màn kia mà đã vẽ ở đây');
    const what = { widget: 'today' };
    await drift({ what, at: [100, 200], tuck: null, tab: false }); await shot('toi'); must(near(await box('[data-pin=today]'), 100, 200), `bóng vẽ ở ${await box('[data-pin=today]')}, đáng ra 100,200`);
    await drift({ what, at: [400, 300], tuck: null, tab: false }); must(near(await box('[data-pin=today]'), 400, 300), `bóng không chạy theo: ${await box('[data-pin=today]')}`);
    await drift({ what, at: [1300, 300], tuck: ['right', [1300, 300]], tab: false }); await shot('sap-nep'); must(await box('[data-tab=today]'), 'sắp nép mà không báo trước');
    await drift(null); await shot('het'); must(!(await box('[data-pin=today]')) && !(await box('[data-tab=today]')), 'hết kéo mà còn bóng');
  }),
  visit('nhan-zet', '&second&screens=-1440,0,1440,900', [NOTE], async (p, { must, shot, drift }) => {
    const nhin = () => p.evaluate(() => document.querySelector('[data-screen]').innerHTML.length), truoc = await nhin();
    await drift({ what: { widget: 'zet' }, at: [500, 600], tuck: null, tab: false }); await shot('toi'); must((await nhin()) > truoc + 200, 'Zét được kéo sang mà không thấy gì');
    await drift(null); await p.waitForTimeout(600); await shot('het'); must(Math.abs((await nhin()) - truoc) < 200, 'hết kéo mà Zét còn ở lại');
  }),
]);
await browser.close(); site.close();
console.log(bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
process.exit(bad ? 1 : 0);
