// Tablet trên ui/dist-demo: nằm ngang là bố cục máy tính, cầm dọc là bố cục điện thoại, xoay thì không mất gì.
// node tablet-try.mjs → ảnh ở .tools/tmp/tab-*.png, lỗi in ra.
import { serve, open, ROOT } from './lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`);
const browser = await open();
let bad = 0;
const LAND = { width: 1280, height: 800 };
const PORT = { width: 800, height: 1280 };
async function visit(name, query, size, steps) {
  const ctx = await browser.newContext({ viewport: size, deviceScaleFactor: 1, hasTouch: true, isMobile: true, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh' });
  const p = await ctx.newPage();
  p.setDefaultTimeout(5000);
  const errors = [];
  p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 600)));
  p.on('pageerror', (e) => errors.push(String(e).slice(0, 600)));
  await p.goto(`http://127.0.0.1:${site.port}/?${query}`);
  await p.waitForFunction(() => document.querySelector('[data-screen]'), null, { timeout: 15000 }).catch(() => errors.push('trang trống'));
  await p.waitForTimeout(600);
  const must = (ok, what) => { if (!ok) errors.push(what); };
  const layout = async (want) => must(await p.evaluate(() => (document.querySelector('[data-screen]')?.hasAttribute('data-phone') ? 'phone' : 'desk')) === want, `không phải bố cục ${want}`);
  const turn = async (to) => { await p.setViewportSize(to); await p.waitForTimeout(700); };
  const shot = (s) => p.screenshot({ path: `${ROOT}/.tools/tmp/tab-${name}-${s}.png` });
  const fits = async (at) => {
    const over = await p.evaluate(() => [document.documentElement.scrollWidth - innerWidth, document.documentElement.scrollHeight - innerHeight]);
    must(over[0] <= 0 && over[1] <= 0, `${at}: tràn trang ${over}`);
  };
  try { await steps(p, { must, layout, turn, shot, fits }); } catch (e) { errors.push(`bước hỏng: ${String(e).slice(0, 500)}`); await shot('hong'); }
  bad += errors.length;
  console.log(errors.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errors)].join('\n   '));
  await ctx.close();
}
const WORD = { profile: /profile/i, tasks: /tasks/i, board: /board/i, habit: /habit/i };
const TABS = ['tasks', 'board', 'habit', 'profile', 'settings'];
const go = async (p, id) => {
  const items = p.locator('nav[aria-label="Màn chính"]').locator('a, button');
  const all = await items.evaluateAll((els) => els.map((e) => `${e.getAttribute('aria-label') ?? ''} ${e.textContent}`));
  const i = WORD[id] ? all.findIndex((t) => WORD[id].test(t)) : all.length - 1;
  if (i < 0) throw new Error(`không thấy mục ${id} trong ${JSON.stringify(all)}`);
  await items.nth(i).tap();
  await p.waitForTimeout(600);
};
const tour = (want) => async (p, { layout, shot, fits }) => { for (const id of TABS) { await go(p, id); await layout(want); await fits(id); await shot(id); } };

await Promise.all([
  visit('ngang', 'sample&tablet', LAND, tour('desk')),
  visit('doc', 'sample&tablet', PORT, tour('phone')),
  visit('nho', 'sample&tablet', { width: 1024, height: 600 }, tour('desk')),
]);
await Promise.all([
  // Xoay ở từng màn, về lại đúng bố cục.
  visit('xoay', 'sample&tablet', LAND, async (p, t) => {
    for (const id of TABS) {
      await go(p, id);
      await t.turn(PORT); await t.layout('phone'); await t.fits(`${id} dọc`); await t.shot(`${id}-doc`);
      await t.turn(LAND); await t.layout('desk'); await t.fits(`${id} ngang`); await t.shot(`${id}-ngang`);
    }
  }),
  // Đang gõ tên ở màn chào thì xoay.
  visit('chao', 'tablet', LAND, async (p, t) => {
    await t.layout('desk');
    await p.locator('[data-name]').fill('Bống');
    await t.turn(PORT); await t.layout('phone');
    t.must(await p.locator('[data-name]').inputValue() === 'Bống', 'xoay làm mất tên đang gõ');
    await t.shot('doc');
    await t.turn(LAND);
    t.must(await p.locator('[data-name]').inputValue() === 'Bống', 'xoay lại làm mất tên đang gõ');
  }),
  // Bàn phím bật lên thì app thấp hẳn đi nhưng màn hình vẫn thế: bố cục phải đứng yên. Trong app thật, chiều cao lấy từ
  // màn hình khi có `__TAURI__`, nên giả nó sau khi trang đã mở.
  visit('banphim', 'sample&tablet', LAND, async (p, t) => {
    const cdp = await p.context().newCDPSession(p);
    const keys = async (height) => {
      await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1280, height, deviceScaleFactor: 1, mobile: true, screenWidth: 1280, screenHeight: 800 });
      await p.waitForTimeout(700);
    };
    await p.evaluate(() => { window.__TAURI__ = {}; });
    await p.locator('input[aria-label="Add task"]').tap();
    await p.keyboard.type('mua trà');
    await keys(400);
    t.must(await p.evaluate(() => innerHeight === 400 && screen.height === 800), 'chưa giả được bàn phím');
    await t.layout('desk'); await t.fits('bàn phím'); await t.shot('len');
    t.must(await p.locator('input[aria-label="Add task"]').inputValue() === 'mua trà', 'bàn phím lên làm mất chữ');
    await keys(800);
    await t.layout('desk');
  }),
  // Tablet nhỏ mà bàn phím bật lên thì chỗ còn lại rất thấp: dòng tên việc vẫn phải nhìn thấy, dưới thanh trên cùng.
  visit('banphim-nho', 'sample&tablet', { width: 1024, height: 600 }, async (p, t) => {
    const cdp = await p.context().newCDPSession(p);
    await p.evaluate(() => { window.__TAURI__ = {}; });
    const title = p.locator('input[aria-label="Add task"]');
    await title.tap();
    await p.keyboard.type('mua trà');
    await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1024, height: 300, deviceScaleFactor: 1, mobile: true, screenWidth: 1024, screenHeight: 600 });
    await p.waitForTimeout(700);
    await t.layout('desk');
    const box = await title.boundingBox();
    t.must(box.y >= 69 && box.y + box.height <= 300, `bàn phím che mất dòng tên việc (${Math.round(box.y)})`);
  }),
  // Điện thoại xoay ngang vẫn là điện thoại.
  visit('dtngang', 'sample&tablet', { width: 915, height: 412 }, async (p, t) => { await t.layout('phone'); }),
]);
// Nằm ngang mà dùng ngón tay: giữ rồi kéo, chụm hai ngón, và nút Back đóng từng thứ chứ không thoát app.
const mid = async (l) => { const b = await l.boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
const poke = async (p, l) => { await p.touchscreen.tap(...await mid(l)); await p.waitForTimeout(600); };
const fingers = async (p) => {
  const cdp = await p.context().newCDPSession(p);
  return (type, ...pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y], id) => ({ x, y, id })) });
};
const back = async (p, must, what) => {
  await p.goBack().catch(() => {});
  await p.waitForTimeout(500);
  must(p.url().includes('tablet'), `${what}: Back thoát khỏi app`);
};
const seen = (p, text) => p.locator(`text=${text}`).first().isVisible();
await Promise.all([
  visit('tay-tasks', 'sample&tablet', LAND, async (p, { must }) => {
    const touch = await fingers(p);
    const card = (name) => p.locator('[data-task]').filter({ hasText: name }).first();
    const [x, y] = await mid(card('Hỏi giá in sticker'));
    await touch('touchStart', [x, y]);
    await p.waitForTimeout(650);
    for (let i = 1; i <= 12; i++) { await touch('touchMove', [x + 25 * i, y + 6 * i]); await p.waitForTimeout(25); }
    await touch('touchEnd');
    await p.waitForTimeout(700);
    must((await mid(card('Hỏi giá in sticker')))[0] > x + 200, 'giữ rồi kéo mà thẻ không sang cột khác');
    await poke(p, card('Họp quán đầu tiên'));
    must(await seen(p, 'Add tag'), 'bấm thẻ mà không mở chi tiết');
    await back(p, must, 'chi tiết task');
    must(!await seen(p, 'Add tag'), 'Back không đóng chi tiết task');
  }),
  visit('tay-board', 'sample&tablet', LAND, async (p, { must }) => {
    await go(p, 'board');
    const touch = await fingers(p);
    const picked = () => p.locator('[data-screen] button[aria-label="Xóa"], [data-screen] button[aria-label^="Xóa"]').count();
    const none = await picked();
    await poke(p, p.locator('text=Khách ngại').first());
    must(await picked() > none, 'bấm ghi chú mà không chọn được');
    await back(p, must, 'món đang chọn');
    must(await picked() === none, 'Back không bỏ chọn');
    const zoom = async () => parseInt(await p.locator('text=/^\\d+%$/').first().textContent(), 10);
    const was = await zoom();
    await touch('touchStart', [600, 400], [700, 400]);
    for (let i = 1; i <= 8; i++) { await touch('touchMove', [600 - i * 5, 400], [700 + i * 5, 400]); await p.waitForTimeout(20); }
    await touch('touchEnd');
    await p.waitForTimeout(400);
    must(await zoom() > was, 'chụm hai ngón mà không phóng to');
  }),
  visit('tay-habit', 'sample&tablet', LAND, async (p, { must }) => {
    await go(p, 'habit');
    await poke(p, p.locator('button').filter({ hasText: 'Tập gym' }).first());
    must(await seen(p, 'Cất đi'), 'bấm bong bóng mà không mở chi tiết');
    await back(p, must, 'chi tiết habit');
    must(!await seen(p, 'Cất đi'), 'Back không đóng chi tiết habit');
  }),
  visit('tay-profile', 'sample&tablet', LAND, async (p, { must }) => {
    await go(p, 'profile');
    must(await p.locator('input[type="file"][aria-label^="Chép file vào"]').count() === 1, 'thiếu nút chép file');
    const touch = await fingers(p);
    const [x, y] = await mid(p.locator('text=Wireframe đặt bàn').first());
    await touch('touchStart', [x, y - 90]);
    await p.waitForTimeout(750);
    await touch('touchEnd');
    await p.waitForTimeout(400);
    must(await seen(p, 'Ghim dưới tên project'), 'nhấn giữ file mà không ra menu');
    await back(p, must, 'menu file');
    must(!await seen(p, 'Ghim dưới tên project'), 'Back không đóng menu file');
    await poke(p, p.locator('text=Study case: đặt bàn').first());
    must(await seen(p, 'Mở bằng phần mềm gốc') || await seen(p, '3 / 16'), 'bấm file mà không mở');
    await back(p, must, 'file đang mở');
    must(!await seen(p, '3 / 16'), 'Back không đóng file');
  }),
  visit('tay-caidat', 'sample&tablet', LAND, async (p, { must }) => {
    await go(p, 'settings');
    await poke(p, p.locator('button').filter({ hasText: '04:00' }).first());
    const open = await seen(p, '05:00');
    must(open, 'bấm giờ bắt đầu ngày mà không ra danh sách');
    await back(p, must, 'danh sách giờ');
    must(!await seen(p, '05:00'), 'Back không đóng danh sách giờ');
  }),
]);
await browser.close();
site.close();
console.log(bad ? `${bad} lỗi` : 'sạch');
