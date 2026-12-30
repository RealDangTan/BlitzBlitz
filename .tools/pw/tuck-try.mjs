// Widget nép vào mép màn hình, trên ui/dist-demo: kéo tới bốn mép, trượt ra, cất vào, gỡ ra, và mép chung của hai màn hình.
// node tuck-try.mjs → ảnh ở .tools/tmp/tuck-*.png, lỗi in ra.
import { serve, open, ROOT } from './lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`);
const browser = await open();
const SIZE = { width: 1440, height: 900 };
let bad = 0;
const pin = (kind, at, more = {}) => ({ kind, on: true, bar: true, desk: true, at, ...more });
const ALL = [pin('today', [500, 200]), pin('habit', [900, 200]), pin('pomo', [900, 500]), { kind: 'note', on: true, bar: true, desk: false, at: null }];
async function visit(name, query, local, steps, more = {}) {
  const ctx = await browser.newContext({ viewport: SIZE, deviceScaleFactor: 1, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh', ...more });
  const p = await ctx.newPage();
  p.setDefaultTimeout(5000);
  const errors = [];
  p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 600)));
  p.on('pageerror', (e) => errors.push(String(e).slice(0, 600)));
  await p.addInitScript((l) => { sessionStorage['blitz-local'] ??= JSON.stringify(l); }, local);
  await p.goto(`http://127.0.0.1:${site.port}/?sample&desk&keep${query}`);
  await p.waitForSelector('[data-screen]', { timeout: 15000 }).catch(() => errors.push('trang trống'));
  await p.waitForTimeout(500);
  const must = (ok, what) => { if (!ok) errors.push(what); };
  const shot = (s) => p.screenshot({ path: `${ROOT}/.tools/tmp/tuck-${name}-${s}.png` });
  const box = (sel) => p.evaluate((q) => { const e = document.querySelector(q); if (!e) return null; const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height, e.classList.contains('hit')].map((v) => (typeof v === 'number' ? Math.round(v) : v)); }, sel);
  const saved = () => p.evaluate(() => JSON.parse(sessionStorage['blitz-local']));
  const edge = async (kind) => (await saved()).widgets.find((w) => w.kind === kind).edge ?? null;
  // Cầm vào tiêu đề của widget, hay vào cái tai, rồi kéo tới một chỗ. `stop` là chưa thả.
  const grip = { today: '[data-pin=today] header h3', habit: '[data-pin=habit] header h3', pomo: '[data-pin=pomo] [aria-live]' };
  const drag = async (sel, x, y, stop) => {
    const [l, t, w, h] = await box(sel); await p.mouse.move(l + Math.min(30, w / 2), t + h / 2); await p.mouse.down();
    await p.mouse.move((l + x) / 2, (t + y) / 2, { steps: 4 }); await p.mouse.move(x, y, { steps: 6 }); await p.waitForTimeout(220);
    if (!stop) { await p.mouse.up(); await p.waitForTimeout(300); }
  };
  try { await steps(p, { must, shot, box, saved, edge, drag, grip }); } catch (e) { errors.push(`bước hỏng: ${String(e).slice(0, 500)}`); await shot('hong'); }
  bad += errors.length;
  console.log(errors.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errors)].join('\n   '));
  await ctx.close();
}
// Đưa chuột ra chỗ trống: không khối nào trượt ra tới đây.
const mid = async (p) => { await p.mouse.move(960, 60); await p.waitForTimeout(900); };
await Promise.all([
  visit('bon-mep', '', { widgets: ALL }, async (p, { must, shot, box, edge, drag, grip }) => {
    for (const [side, x, y, look] of [['left', 6, 420, [0, 384, 42, 72]], ['right', 1434, 420, [1398, 384, 42, 72]], ['top', 640, 4, [597, 0, 86, 42]], ['bottom', 640, 895, [597, 858, 86, 42]]]) {
      await drag((await edge('today')) ? '[data-tab=today]' : grip.today, x, y, true);
      must(await p.locator('[data-tab=today] [data-over=true]').count() === 1, `${side}: chưa báo trước chỗ nép`);
      if (side === 'left') await shot('bao-truoc');
      await p.mouse.up(); await mid(p);
      must((await edge('today')) === side, `${side}: chưa nép, đang là ${await edge('today')}`);
      const tab = await box('[data-tab=today]'), body = await box('[data-pin=today]');
      must(tab && look.every((v, i) => Math.abs(tab[i] - v) <= 1) && tab[4], `${side}: cái tai nằm ở ${tab}, đáng ra ${look}`);
      must(!body[4], `${side}: khối đã khuất mà còn nhận chuột`);
      // Rê chuột vào thì trượt ra, nằm trọn trong màn, và đè lên đúng chỗ con chuột.
      await p.mouse.move(tab[0] + 20, tab[1] + 20, { steps: 3 }); await p.mouse.move(tab[0] + 21, tab[1] + 21); await p.waitForTimeout(700);
      const out = await box('[data-pin=today]');
      must(out[4] && !(await box('[data-tab=today]'))[4], `${side}: chưa trượt ra`);
      must(out[0] >= 0 && out[1] >= 0 && out[0] + out[2] <= 1440 && out[1] + out[3] <= 900, `${side}: trượt ra khỏi màn ${out}`);
      await shot(`ra-${side}`);
      // Vào trong khối thì ở yên, rời khối thì cất.
      await p.mouse.move(out[0] + out[2] / 2, out[1] + out[3] / 2, { steps: 5 }); await p.waitForTimeout(700);
      must((await box('[data-pin=today]'))[4], `${side}: đang dùng mà bị cất`);
      await mid(p);
      must(!(await box('[data-pin=today]'))[4], `${side}: chuột rời rồi mà chưa cất`);
    }
    // Kéo cái tai ra xa là lấy cả khối ra.
    await drag('[data-tab=today]', 700, 400);
    must((await edge('today')) === null && !(await box('[data-tab=today]')), 'kéo ra xa mà vẫn nép');
    must((await box('[data-pin=today]'))[4], 'kéo ra xa mà không thấy khối');
    await shot('ra-ngoai');
  }),
  visit('cung-mep', '', { widgets: [pin('today', [720, 300], { edge: 'right' }), pin('habit', [720, 320], { edge: 'right' }), pin('pomo', [720, 340], { edge: 'right' }), ALL[3]] }, async (p, { must, shot, box, drag, saved, edge }) => {
    await p.waitForTimeout(300); await shot('ba-tai');
    const tabs = []; for (const k of ['today', 'habit', 'pomo']) tabs.push(await box(`[data-tab=${k}]`));
    tabs.sort((a, b) => a[1] - b[1]);
    must(tabs[0][1] + 72 <= tabs[1][1] && tabs[1][1] + 72 <= tabs[2][1], `ba cái tai đè nhau: ${JSON.stringify(tabs)}`);
    // Kéo khối đang trượt ra dọc theo mép thì vẫn nép, kéo ra xa mới gỡ.
    await p.click('[data-tab=habit]'); await p.waitForTimeout(500);
    const [l, t] = await box('[data-pin=habit] header h3');
    await p.mouse.move(l + 20, t + 10); await p.mouse.down(); await p.mouse.move(l + 25, t + 200, { steps: 6 }); await p.waitForTimeout(200); await shot('doc-mep'); await p.mouse.up(); await mid(p);
    must((await edge('habit')) === 'right', 'kéo dọc theo mép mà bị gỡ ra');
    // Đang gõ thì không cất, gõ xong bấm ra ngoài thì cất.
    await p.click('[data-tab=today]'); await p.waitForTimeout(400); await p.fill('[data-pin=today] input', 'Đang viết dở'); await mid(p); await p.waitForTimeout(500);
    must((await box('[data-pin=today]'))[4], 'đang gõ mà bị cất');
    await p.mouse.click(400, 700); await p.waitForTimeout(500);
    must(!(await box('[data-pin=today]'))[4], 'bấm ra ngoài mà chưa cất');
    // Esc cũng cất.
    await p.click('[data-tab=pomo]'); await p.waitForTimeout(300); await p.keyboard.press('Escape'); await p.waitForTimeout(400);
    must(!(await box('[data-pin=pomo]'))[4], 'bấm Esc mà chưa cất');
    // Nạp lại trang: vẫn nép đúng chỗ. Màn nhỏ đi: vẫn trong tầm với.
    const was = await box('[data-tab=habit]'); await p.reload(); await p.waitForSelector('[data-tab=habit]'); await p.waitForTimeout(400);
    must(String(await box('[data-tab=habit]')) === String(was), 'nạp lại thì cái tai chạy mất');
    await p.setViewportSize({ width: 900, height: 500 }); await p.waitForTimeout(600); await shot('man-nho');
    for (const k of ['today', 'habit', 'pomo']) { const b = await box(`[data-tab=${k}]`); must(b && b[0] === 858 && b[1] >= 0 && b[1] + b[3] <= 500, `màn nhỏ: ${k} ở ${b}`); }
    must((await saved()).widgets.length === 4, 'mất cài đặt');
  }),
  // Bên phải là một màn hình khác, thấp hơn màn này: phần mép giáp nó thì để đi qua, phần trên cùng thì vẫn nép.
  visit('hai-man', '&screens=1440,400,1920,1080', { widgets: ALL }, async (p, { must, shot, box, edge, drag, grip, saved }) => {
    await drag(grip.today, 1437, 600, true);
    must(!(await box('[data-tab=today]')), 'mép chung mà vẫn giữ widget lại'); await shot('mep-chung');
    await p.mouse.move(1437, 200, { steps: 4 }); await p.waitForTimeout(200);
    must(!!(await box('[data-tab=today]')), 'phần mép không giáp ai mà không nép');
    await p.mouse.move(1500, 700, { steps: 4 }); await p.mouse.up(); await p.waitForTimeout(400);
    const w = (await saved()).widgets.find((x) => x.kind === 'today');
    must(!w.edge && w.at[0] >= 1440, `kéo sang màn bên kia mà nằm ở ${JSON.stringify(w)}`);
    must((await box('[data-pin=today]')) === null, 'đã sang màn bên kia mà ở đây còn vẽ');
  }),
  visit('ghi-chu', '', { widgets: ALL }, async (p, { must, shot, box, saved }) => {
    await p.evaluate(() => dispatchEvent(new CustomEvent('blitz', { detail: '{"event":"desk","body":"note"}' }))); await p.waitForTimeout(700);
    await p.keyboard.type('Hỏi quán: có ổ điện ở bàn cửa sổ không?'); await p.mouse.click(1000, 800); await p.waitForTimeout(800);
    const [l, t, w] = await box('[data-note]');
    await p.mouse.move(l + w / 2, t + 12); await p.mouse.down(); await p.mouse.move(900, 600, { steps: 5 }); await p.mouse.move(1435, 450, { steps: 6 }); await p.waitForTimeout(250); await shot('bao-truoc'); await p.mouse.up(); await mid(p);
    const id = Object.keys((await saved()).pins)[0];
    must((await saved()).edges[id] === 'right', 'ghi chú chưa nép'); await shot('tai');
    await p.click(`[data-tab="${id}"]`); await p.waitForTimeout(500);
    await p.click('[data-note] textarea'); await p.waitForTimeout(400); await shot('mo-ra');
    const bar = await box('[data-note] [role=toolbar]'); must(bar && bar[0] >= 0 && bar[1] >= 0 && bar[0] + bar[2] <= 1440, `thanh công cụ của ghi chú tràn ra ngoài: ${bar}`);
    // Đang sửa thì ở yên; cất vào thanh thì không để lại dấu vết nào.
    await mid(p); must((await box('[data-out]')) !== null, 'đang sửa ghi chú mà bị cất');
    await p.click('[data-note] [aria-label="Cất vào thanh widget"]'); await p.waitForTimeout(300);
    const l2 = await saved(); must(!Object.keys(l2.pins).length && !Object.keys(l2.edges).length, 'cất ghi chú mà mép của nó còn nằm trong máy');
  }),
  // Kéo góc dưới phải để đổi cỡ ghi chú: góc trên trái đứng yên, máy nhớ cỡ, gõ dài không tự cao lên, cất vào thanh vẫn nhớ.
  visit('doi-co', '', { widgets: ALL }, async (p, { must, shot, box, saved }) => {
    await p.evaluate(() => dispatchEvent(new CustomEvent('blitz', { detail: '{"event":"desk","body":"note"}' }))); await p.waitForTimeout(700);
    await p.keyboard.type('Hỏi quán: có ổ điện ở bàn cửa sổ không?'); await p.mouse.click(1000, 800); await p.waitForTimeout(800);
    const pull = async (dx, dy) => {
      const [l, t, w, h] = await box('[data-note]'), x = l + w - 14, y = t + h - 14;
      await p.mouse.move(x, y); await p.waitForTimeout(250); await shot('num'); await p.mouse.down();
      await p.mouse.move(x + dx / 2, y + dy / 2, { steps: 4 }); await p.mouse.move(x + dx, y + dy, { steps: 5 }); await p.mouse.up(); await p.waitForTimeout(250);
      return box('[data-note]');
    };
    const [l, t, w, h] = await box('[data-note]'), id = Object.keys((await saved()).pins)[0];
    must(!(await saved()).sizes[id], 'chưa kéo mà đã có cỡ');
    const big = await pull(150, 90); await shot('to');
    must(big[0] === l && big[1] === t && Math.abs(big[2] - w - 150) <= 1 && Math.abs(big[3] - h - 90) <= 1, `kéo to ra: từ ${[l, t, w, h]} thành ${big}`);
    must(String((await saved()).sizes[id]) === String([big[2], big[3]]), `máy nhớ cỡ ${(await saved()).sizes[id]}, thấy ${big}`);
    const small = await pull(-l - 300, -t - 200); await shot('nho');
    must(small[0] === l && small[1] === t && small[2] === 130 && small[3] === 108, `kéo nhỏ hết cỡ: ${small}`);
    await p.click('[data-note] textarea'); await p.keyboard.type(' Thêm nhiều chữ nữa cho dài.'.repeat(6)); await p.waitForTimeout(700); await shot('chu-dai');
    must((await box('[data-note]'))[3] === 108, 'đã kéo cỡ mà gõ dài vẫn tự cao lên');
    await p.click('[data-note] [aria-label="Cất vào thanh widget"]'); await p.waitForTimeout(300);
    must(String((await saved()).sizes[id]) === '130,108', 'cất vào thanh thì quên mất cỡ');
  }),
  visit('it-dong', '', { widgets: [pin('pomo', [720, 300], { edge: 'left' }), ALL[3]] }, async (p, { must, box }) => {
    await p.click('[data-tab=pomo]'); await p.waitForTimeout(60);
    const t = await p.evaluate(() => { const e = document.querySelector('[data-pin=pomo] > div'); return [getComputedStyle(e).transitionDuration, getComputedStyle(e).transform]; });
    must(/^(0s|1e-0)/.test(t[0]) && /none|matrix\(1, 0, 0, 1, 0, 0\)/.test(t[1]), `đã xin ít chuyển động mà vẫn trượt: ${t}`);
    must((await box('[data-pin=pomo]'))[4], 'không mở ra');
  }, { reducedMotion: 'reduce' }),
]);
await browser.close(); site.close();
process.exit(bad ? 1 : 0);
