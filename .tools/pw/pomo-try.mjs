// Đồng hồ Pomodoro ghim ra desktop, trong thanh, và chuông hết lượt, trên ui/dist-demo. Đồng hồ của trang được tua nhanh.
// node pomo-try.mjs → ảnh ở .tools/tmp/pomo-*.png, lỗi in ra.
import { serve, open, ROOT } from './lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`);
const browser = await open();
let bad = 0;
const pin = (kind, at, more = {}) => ({ kind, on: true, bar: true, desk: true, at, ...more });
const REST = [{ kind: 'today', on: true, bar: true, desk: false, at: null }, { kind: 'habit', on: true, bar: true, desk: false, at: null }];
// Thay loa bằng máy vẽ sóng âm, để đếm chuông kêu mấy lần và đo nó to, dài bao nhiêu.
const ears = () => {
  window.rings = [];
  window.AudioContext = class extends OfflineAudioContext {
    constructor() {
      super(1, 44100 * 8, 44100); const ring = { peak: 0, rms: 0, long: 0, first: 0 }; window.rings.push(ring);
      queueMicrotask(async () => { const d = (await this.startRendering()).getChannelData(0); let sum = 0, n = 0; for (let i = 0; i < d.length; i++) { const v = Math.abs(d[i]); ring.peak = Math.max(ring.peak, v); if (v > 0.01) { ring.long = i / 44100; ring.first ||= i / 44100; } if (i < 44100 * 3) { sum += v * v; n++; } } ring.rms = Math.sqrt(sum / n); });
    }
    resume() { return Promise.resolve(); } close() { return Promise.resolve(); }
  };
};
async function visit(name, query, local, steps) {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh' });
  const p = await ctx.newPage();
  p.setDefaultTimeout(5000);
  const errors = [];
  p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 600)));
  p.on('pageerror', (e) => errors.push(String(e).slice(0, 600)));
  await p.clock.install({ time: new Date('2026-12-24T09:41:00+07:00') });
  await p.addInitScript(ears);
  await p.addInitScript((l) => { sessionStorage['blitz-local'] ??= JSON.stringify(l); }, local);
  await p.goto(`http://127.0.0.1:${site.port}/?sample&desk&keep${query}`);
  await p.waitForSelector('[data-screen]', { timeout: 15000 }).catch(() => errors.push('trang trống'));
  const wait = (ms) => p.clock.runFor(ms);
  await wait(500);
  const must = (ok, what) => { if (!ok) errors.push(what); };
  const shot = (s) => p.screenshot({ path: `${ROOT}/.tools/tmp/pomo-${name}-${s}.png` });
  const clock = (root) => p.locator(`${root} [aria-live=off], ${root} [role=img] span[aria-hidden]`).first().innerText();
  const saved = () => p.evaluate(() => JSON.parse(sessionStorage['blitz-local']));
  const rings = async () => { await p.waitForTimeout(250); return p.evaluate(() => window.rings); };
  try { await steps(p, { must, shot, wait, clock, saved, rings }); } catch (e) { errors.push(`bước hỏng: ${String(e).slice(0, 500)}`); await shot('hong'); }
  bad += errors.length;
  console.log(errors.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errors)].join('\n   '));
  await ctx.close();
}
const button = (p, root, name) => p.locator(root).getByRole('button', { name, exact: true });
await Promise.all([
  visit('ghim', '', { widgets: [pin('pomo', [900, 300]), ...REST] }, async (p, { must, shot, wait, clock, rings }) => {
    const root = '[data-pin=pomo]';
    must((await clock(root)) === '25:00', `lúc đầu là ${await clock(root)}`); await shot('chua-chay');
    await button(p, root, '45 phút').click(); await wait(100); must((await clock(root)) === '45:00', 'chọn 45 phút mà đồng hồ không đổi');
    for (let i = 0; i < 3; i++) await button(p, root, 'Thêm 5 phút').click();
    await wait(100); must((await clock(root)) === '60:00', `bấm liền ba lần Thêm mà được ${await clock(root)}`);
    const seen = [];
    for (let i = 0; i < 11; i++) { await button(p, root, 'Bớt 5 phút').click(); seen.push(await clock(root)); }
    await wait(100); must((await clock(root)) === '5:00' && (await button(p, root, 'Bớt 5 phút').isDisabled()), `bớt 11 lần từ 60 mà ra ${await clock(root)}: ${seen.join(' ')}`);
    await button(p, root, '15 phút').click(); await wait(900);
    // Chọn việc: có nhóm, có ô tìm, tìm không dấu.
    const name = p.locator(`${root} button[aria-expanded]`);
    await name.click(); await wait(300); await shot('chon-viec');
    const heads = await p.locator(`${root} [aria-label="Chọn task để làm"]`).innerText();
    must(/Trọng tâm|Hôm nay/.test(heads) && /Inbox/.test(heads), `thiếu nhóm: ${heads.slice(0, 200)}`);
    const rows = p.locator(`${root} [aria-label="Chọn task để làm"] button`);
    const pickName = (await rows.nth(2).innerText()).trim(); await rows.nth(2).click(); await wait(200);
    must((await name.innerText()).trim() === pickName, `chọn ${pickName} mà hiện ${await name.innerText()}`);
    await button(p, root, 'Chạy').click(); await wait(400); await shot('dang-chay');
    must(!(await p.locator(`${root} [aria-label="Lượt làm dài bao lâu"]`).count()), 'đang chạy mà còn hiện dãy chọn độ dài');
    // Đổi việc giữa lượt, rồi bỏ gắn, rồi gắn lại. Đồng hồ không chạy lại từ đầu.
    await wait(60_000); const before = await clock(root);
    await name.click(); await wait(200); await button(p, root, 'Không gắn task').click(); await wait(200);
    must((await name.innerText()).trim() === 'Không gắn task', 'bỏ gắn task mà tên còn đó');
    await name.click(); await wait(200);
    const find = p.locator(`${root} input`);
    if (await find.count()) { await find.fill('zzzz'); await wait(100); must((await p.locator(`${root} [aria-label="Chọn task để làm"]`).innerText()).includes('Không thấy'), 'tìm chữ lạ mà không báo'); await shot('tim'); await find.fill(''); await wait(100); }
    await rows.nth(1).click(); await wait(200); const task = (await name.innerText()).trim();
    const left = (s) => s.split(':').reduce((a, b) => a * 60 + +b, 0), gone = left(before) - left(await clock(root)); must(left(before) > 830 && gone >= 0 && gone <= 6, `đổi việc mà đồng hồ nhảy: ${before} → ${await clock(root)}`);
    // Dừng nửa chừng rồi chạy tiếp, vẫn đủ 15 phút.
    await button(p, root, 'Tạm dừng').click(); await wait(200); const held = await clock(root); await wait(120_000); must((await clock(root)) === held, 'đang dừng mà đồng hồ vẫn chạy');
    await button(p, root, 'Chạy').click(); await wait(300);
    must((await rings()).length === 0, 'chưa hết lượt mà đã kêu');
    const [m, s] = (await clock(root)).split(':').map(Number); await wait((m * 60 + s + 2) * 1000);
    const heard = await rings(); must(heard.length === 1, `hết lượt mà kêu ${heard.length} lần`);
    must(heard[0]?.peak > 0.3 && heard[0]?.peak <= 1 && heard[0]?.long > 3, `chuông nhỏ hoặc ngắn quá: ${JSON.stringify(heard[0])}`);
    console.log('     chuông hết lượt làm', JSON.stringify(heard[0]));
    await shot('het-luot'); const ask = p.locator(`${root} [role=group]`).filter({ hasText: 'Việc này xong chưa?' });
    must((await ask.count()) === 1 && (await ask.innerText()).includes(task), 'hết lượt mà không hỏi xong việc chưa');
    await ask.getByRole('button', { name: 'Xong rồi' }).click(); await wait(400); must((await ask.count()) === 0, 'trả lời rồi mà còn hỏi');
    // Hết giờ nghỉ: kêu thêm đúng một lần, kiểu khác, rồi đợi.
    await wait(5 * 60_000 + 3000); const both = await rings(); must(both.length === 2, `hết giờ nghỉ mà tổng cộng kêu ${both.length} lần`); must(both[1] && Math.abs(both[1].long - both[0].long) > 0.3, 'hai tiếng chuông giống hệt nhau');
    must((await clock(root)) === '15:00', `độ dài đã chọn không được nhớ: ${await clock(root)}`); await wait(120_000); must((await rings()).length === 2, 'tự kêu thêm');
  }),
  visit('tuy-chon', '', { widgets: [pin('pomo', [900, 780]), ...REST] }, async (p, { must, shot, wait, saved, rings }) => {
    const root = '[data-pin=pomo]', more = button(p, root, 'Giờ nghỉ và chuông');
    await more.click(); await wait(300); await shot('mo');
    const box = await p.locator(`${root} [data-widget]`).boundingBox(); must(box.y >= 0 && box.y + box.height <= 900, `mở ở sát đáy thì tràn khỏi màn: ${JSON.stringify(box)}`);
    for (const [label, bell, n] of [['Gõ gỗ', 'wood', 1], ['Reo vui', 'cheer', 2], ['Im lặng', 'silent', 2], ['Reo vui', 'cheer', 3]]) {
      await button(p, root, label).click(); await wait(200);
      must((await rings()).length === n, `chọn ${label} mà tổng cộng kêu ${(await rings()).length} lần, đáng ra ${n}`);
      must((await saved()).widgets.find((w) => w.kind === 'pomo').options.bell === bell, `chưa nhớ ${label}`);
    }
    await button(p, root, '10 phút').click(); await wait(300); must((await button(p, root, '10 phút').getAttribute('aria-pressed')) === 'true', 'chưa nhớ giờ nghỉ');
    const name = p.locator(`${root} button[aria-expanded]`); await name.click(); await wait(300); await shot('chon-viec-sat-day');
    const pick = await p.locator(`${root} [data-widget]`).boundingBox(); must(pick.y >= 0 && pick.y + pick.height <= 900, `bảng chọn việc tràn khỏi màn: ${JSON.stringify(pick)}`);
    await p.keyboard.press('Escape'); await wait(200); must((await name.getAttribute('aria-expanded')) === 'false', 'Esc mà bảng chưa đóng');
  }),
  // Đang nép vào mép: cái tai hiện số phút, và chuông vẫn kêu.
  visit('nep', '', { widgets: [pin('pomo', [720, 300], { edge: 'right' }), ...REST] }, async (p, { must, shot, wait, rings }) => {
    await shot('im'); await p.locator('[data-tab=pomo] button').click(); await wait(400);
    await button(p, '[data-pin=pomo]', 'Chạy').click(); await wait(400);
    // Mở bảng chọn việc thì chuột rời đi vẫn chưa cất.
    await p.locator('[data-pin=pomo] button[aria-expanded]').click(); await p.mouse.move(400, 500); await wait(1500); must((await p.locator('[data-pin=pomo][data-out]').count()) === 1, 'đang chọn việc mà bị cất');
    await p.keyboard.press('Escape'); await p.mouse.move(410, 500); await wait(1500); must((await p.locator('[data-pin=pomo][data-out]').count()) === 0, 'đóng bảng rồi mà chưa cất');
    await wait(5 * 60_000); await shot('dang-chay'); const text = (await p.locator('[data-tab=pomo]').innerText()).trim(); must(text === '20', `cái tai ghi ${text}`);
    await wait(20 * 60_000); must((await rings()).length === 1, `đang nép mà kêu ${(await rings()).length} lần`); await shot('nghi');
  }),
  // Không ghim, thanh đóng: vẫn kêu một lần. Cửa sổ của màn phụ và của lớp dưới thì im.
  ...[['khong-ghim', '', 1], ['man-phu', '&second&screens=-1440,0,1440,900', 0], ['lop-duoi', '&low', 0]].map(([name, query, n]) =>
    visit(name, query, { widgets: [{ kind: 'pomo', on: true, bar: true, desk: false, at: null }, ...REST] }, async (p, { must, wait, rings }) => {
      await p.evaluate(() => dispatchEvent(new CustomEvent('blitz', { detail: '{"event":"pomo","body":"work"}' }))); await wait(300);
      must((await rings()).length === n, `kêu ${(await rings()).length} lần, đáng ra ${n}`);
    })),
  visit('thanh', '', { widgets: [{ kind: 'pomo', on: true, bar: true, desk: false, at: null }, ...REST] }, async (p, { must, shot, wait, clock }) => {
    await p.evaluate(() => dispatchEvent(new CustomEvent('blitz', { detail: '{"event":"desk","body":"bar"}' }))); await wait(600);
    const root = '[data-bar-host] [data-clock]'; await shot('mo');
    await button(p, root, '60 phút').click(); await wait(200); must((await clock(root)) === '60:00', `trong thanh: ${await clock(root)}`);
    await p.locator(`${root} button[aria-expanded]`).click(); await wait(300); await shot('chon-viec'); await p.keyboard.press('Escape'); await wait(100);
    await button(p, root, 'Giờ nghỉ và chuông').click(); await wait(300); await shot('tuy-chon');
    await button(p, root, 'Bắt đầu').click(); await wait(400); await shot('dang-chay'); await button(p, root, 'Nghỉ luôn').click(); await wait(500); await shot('nghi');
    must((await p.locator(root).innerText()).includes('Việc này xong chưa?'), 'nghỉ luôn mà không hỏi xong việc chưa');
  }),
]);
await browser.close(); site.close();
process.exit(bad ? 1 : 0);
