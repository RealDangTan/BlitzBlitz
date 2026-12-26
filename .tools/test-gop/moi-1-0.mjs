// node moi-1-0.mjs: các màn mới của bản 1.0 trên ui/dist-demo. Quà lên Level, thẻ đếm ngày, chọn giờ nhanh, icon thư mục,
// link, ảnh bìa, kệ Thành tích, Đảo nhỏ trên điện thoại. Ảnh ở .tools/tmp/moi-*.png.
import { serve, open, ROOT } from '../pw/lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`), browser = await open();
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const D = { width: 1280, height: 800 }, N = { width: 1000, height: 700 }, P = { width: 390, height: 844 };
let bad = 0;
const has = (p, t) => p.evaluate((t) => document.body.innerText.includes(t), t);
const until = async (f, ms = 5000) => { for (const e = Date.now() + ms; Date.now() < e; await wait(100)) if (await f().catch(() => false)) return true; return false; };
const tab = async (p, i) => { await p.locator('nav[data-nav]').first().locator('a, button').nth(i).click(); await wait(700); };
/** Vào Profile rồi mở Main hay Shop ở dock; trên điện thoại dock nằm trong ngăn kéo. Profile mẫu mở sẵn trong một project. */
const area = async (p, name) => { await tab(p, 3); const item = p.getByRole('button', { name, exact: true }).first(); if (!(await item.isVisible().catch(() => false))) { await p.mouse.click(26, 27); await wait(600); } await item.click(); await wait(800); };
/** Đủ XP để đứng ở Level này: mỗi lượt nửa ngày là một cục to, thêm tới khi app nói đủ. */
const now = Date.now(), day = (n) => new Date(now - n * 864e5).toISOString().slice(0, 10);
const works = (n) => Array.from({ length: n }, (_, i) => ({ kind: 'completion', body: { id: `x${i}`, created: now - (i + 1) * 36e5, what: 'task', of: `t${i}`, title: `Việc ${i}`, at: now - (i + 1) * 36e5, tz: 420, day: day(1 + (i / 12 | 0)), effort: 'half' } }));
// Mỗi trang nạp cả một file wasm lớn, nên chỉ mở vài trang một lúc.
let room = 6; const queue = [];
const visit = async (...a) => { if (room > 0) room--; else await new Promise((go) => queue.push(go)); try { await look(...a); } finally { const next = queue.shift(); if (next) next(); else room++; } };
const look = async (name, size, steps, { query = 'sample', more = [], dark = false, lang = 'vi-VN', local = null } = {}) => {
  const touch = /phone|tablet/.test(query), errs = [];
  const ctx = await browser.newContext({ viewport: size, hasTouch: touch, isMobile: touch, locale: lang, timezoneId: 'Asia/Ho_Chi_Minh', colorScheme: dark ? 'dark' : 'light' });
  const p = await ctx.newPage(); p.setDefaultTimeout(5000);
  p.on('console', (m) => m.type() === 'error' && errs.push(m.text().slice(0, 400))); p.on('pageerror', (e) => errs.push(String(e).slice(0, 400)));
  await p.addInitScript(([m, l]) => { if (l) sessionStorage['blitz-local'] ??= JSON.stringify(l); sessionStorage['blitz-more'] = JSON.stringify(m); window.__calls = []; addEventListener('blitz-call', (e) => window.__calls.push(e.detail)); }, [more, local]);
  const must = (y, what) => { if (!y) errs.push(what); };
  const shot = (s) => p.screenshot({ path: `${ROOT}/.tools/tmp/moi-${name}-${s}.png` });
  const btn = (n, o = {}) => p.getByRole('button', { name: n, ...o }).first();
  const wide = async (what) => { const o = await p.evaluate(() => [...document.querySelectorAll('[data-scroll]')].filter((e) => e.scrollWidth > e.clientWidth + 2 && getComputedStyle(e).overflowX !== 'hidden').map((e) => (e.getAttribute('aria-label') ?? e.tagName) + ' ' + e.scrollWidth + '>' + e.clientWidth)); must(!o.length, `${what} tràn ngang: ${o}`); };
  try { await p.goto(`http://127.0.0.1:${site.port}/?${query}`); await p.waitForSelector('[data-screen]', { timeout: 20000, state: 'attached' }); await wait(800); await steps({ p, must, shot, btn, wide }); }
  catch (e) { errs.push(String(e).split('\n').slice(0, 4).join(' ').slice(0, 500)); await shot('hong').catch(() => {}); }
  bad += errs.length; console.log(errs.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errs)].join('\n      ')); await ctx.close();
};
const allGifts = async (t, en) => {
  const { p, must, shot, wide } = t; await area(p, 'Main'); await shot('main');
  await p.locator('section', { hasText: /Level/ }).getByRole('button', { name: en ? 'See all' : 'Xem tất cả' }).first().click(); await wait(700);
  const page = p.locator(`section[aria-label="${en ? 'Level-up gifts' : 'Quà lên Level'}"]`).first(); must(await until(() => page.isVisible()), 'trang Quà lên Level mở được');
  await shot('qua'); await wide('trang quà');
  const steps = await page.locator('ol > li').count(); must(steps >= 5, `con đường có ${steps} bậc`); must((await page.locator('ol > li').last().innerText()).includes('30'), 'bậc cuối là Level 30');
  await page.locator('ol > li').last().scrollIntoViewIfNeeded(); await wait(400); await shot('qua-cuoi');
};
const link = { kind: 'task', body: { id: 'lk', created: now, title: 'Việc có link', note: 'Xem https://example.com/abc nhé', plan: { start: day(0), end: day(0) } } };
await Promise.all([
  visit('level-rong', D, async (t) => { await allGifts(t); await t.p.keyboard.press('Escape'); await wait(600); t.must(!(await t.p.locator('section[aria-label="Quà lên Level"]').count()), 'Esc về Main'); }, { more: works(120) }),
  visit('level-hep', N, allGifts, { more: works(30) }),
  visit('level-toi', D, allGifts, { more: works(400), dark: true }),
  visit('level-dt', P, allGifts, { query: 'sample&phone', more: works(60) }),
  visit('level-anh', P, (t) => allGifts(t, true).catch(async (e) => { console.log('chữ trên trang:', (await t.p.evaluate(() => document.body.innerText)).slice(0, 700)); throw e; }), { query: 'sample&phone&lang=en', lang: 'en-US', more: works(60) }),
  ...[['kieu-sang', D, 'sample', false], ['kieu-toi', D, 'sample', true], ['kieu-dt', P, 'sample&phone', false]].map(([n, s, q, dark]) => visit(n, s, async ({ p, must, shot, btn }) => {
    await p.getByLabel('Add task', { exact: true }).first().click(); await wait(400); await btn('Ngày', { exact: true }).click(); await wait(400);
    await p.getByRole('group', { name: 'Loại ngày' }).getByRole('button', { name: 'Đếm ngày', exact: true }).click(); await wait(300);
    await p.getByRole('group', { name: 'Đếm ngày', exact: true }).locator('[data-set="look"]').click(); await wait(400);
    const all = p.getByRole('radiogroup', { name: 'Kiểu thẻ' }).getByRole('radio'); must(await all.count() === 18, `có ${await all.count()} kiểu thẻ`); await shot('1'); await all.last().scrollIntoViewIfNeeded(); await wait(300); await shot('2');
    const was = await p.getByRole('radio', { checked: true }).first().innerText(); const shut = all.filter({ hasText: /Level \d+/ }); const k = await shut.count(); if (k) { await shut.last().click(); await wait(300); must(await p.getByRole('radio', { checked: true }).first().innerText() === was, 'kiểu khóa không chọn được'); } console.log(n, 'kiểu còn khóa:', k);
  }, { query: q, dark })),
  ...[['gio', D, 'sample'], ['gio-dt', P, 'sample&phone']].map(([n, s, q]) => visit(n, s, async ({ p, must, shot, btn }) => {
    await p.getByLabel('Add task', { exact: true }).first().click(); await wait(400); await btn('Ngày', { exact: true }).click(); await wait(400); await btn(/^Giờ/).click(); await wait(500); await shot('0');
    const quick = p.getByRole('group', { name: 'Chọn giờ nhanh' }).first(); must(await until(() => quick.isVisible()), 'có nhóm chọn giờ nhanh');
    await quick.getByRole('button', { name: 'Bây giờ' }).click(); const c = await p.evaluate(() => { const d = new Date(); return d.getHours() * 60 + d.getMinutes(); });
    const add = quick.getByRole('button', { name: 'Cộng 15 phút' }); await add.click(); await add.click(); await add.click(); await wait(900); await shot('1');
    const show = (m) => `${String((m / 60 | 0) % 24).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`; const text = await p.evaluate(() => document.body.innerText); must([c + 45, c + 46].some((m) => text.includes(show(m)) || text.includes(show(m).replace(/^0/, ''))), `cộng 3 lần 15 phút ra ${show(c + 45)}`);
  }, { query: q })),
  ...[['dao-dt', P, 'sample&phone'], ['dao-360', { width: 360, height: 740 }, 'sample&phone'], ['dao-412', { width: 412, height: 915 }, 'sample&phone'], ['dao-ngang', { width: 1180, height: 820 }, 'sample&tablet'], ['dao-tab', { width: 820, height: 1180 }, 'sample&tablet']].map(([n, s, q]) => visit(n, s, async ({ p, must, shot, btn }) => {
    await area(p, 'Shop'); await shot('shop'); await btn(/^(Mở đảo|Open the isle)$/).click(); await wait(1500); await shot('dao');
    const house = p.locator('[role=group][aria-label^="Nhà của"]').first(); must(await until(() => house.isVisible()), 'đảo mở ra là vào nhà'); const b = await house.boundingBox(); must(b && b.x >= 0 && b.x + b.width <= s.width + 1, 'nhà nằm trọn trong màn');
    await btn(/^Bếp/).click(); await wait(500); await shot('bep'); await p.evaluate(() => history.back()); await wait(1000); must(!(await house.isVisible().catch(() => false)), 'nút Back đóng được đảo'); must(await btn(/^Mở đảo$/).isVisible(), 'Back xong vẫn ở Shop');
  }, { query: q, more: [{ kind: 'isle', body: { id: 'isle', created: now - 5 * 864e5 } }, { kind: 'pet', body: { id: 'a', sp: 'rua-reu', name: 'Mận', created: now - 5 * 864e5, hatches: now - 5 * 864e5, cost: 0, form: '', wear: [] } }] })),
  visit('dao-anh', { width: 360, height: 740 }, async ({ p, shot, btn, must }) => { await area(p, 'Shop'); await shot('shop'); must(await btn('Open the isle', { exact: true }).isVisible(), 'có nút Open the isle'); }, { query: 'sample&phone&lang=en', lang: 'en-US', more: [{ kind: 'isle', body: { id: 'isle', created: now - 5 * 864e5 } }] }),
  ...[900, 1000, 1280].map((w) => visit(`ten-${w}`, { width: w, height: 700 }, async ({ p, shot, must }) => { await area(p, 'Main'); await shot('0'); const h = await p.locator('h1, h2').filter({ hasText: /^Tên của bạn$/ }).evaluateAll((l) => Math.max(...l.map((e) => e.getBoundingClientRect().height))); must(h > 0 && h < 130, `tên cao ${h}px`); })),
  visit('con-moi', { width: 760, height: 640 }, async ({ p, must, shot, btn }) => {
    const house = p.locator('[role=group][aria-label^="Nhà của Mận"]').first(); must(await until(() => house.isVisible()), 'con mới chưa tên không làm ẩn nhà của Mận'); await shot('nha');
    await btn(/^Ra đảo/).click(); await wait(800); must(await has(p, 'Đặt tên'), 'có biển Đặt tên'); await shot('dao'); await p.getByText('Đặt tên', { exact: true }).first().click(); await wait(600); await shot('dat-ten'); must(await p.locator('[data-pin=isle] input').count() > 0, 'bấm biển thì có ô gõ tên');
  }, { query: 'sample&desk&keep', local: { widgets: [{ kind: 'isle', on: true, bar: true, desk: true, at: [60, 40] }, { kind: 'zet', on: false, bar: false, desk: true }] }, more: [{ kind: 'isle', body: { id: 'isle', created: now - 5 * 864e5 } }, { kind: 'pet', body: { id: 'a', sp: 'rua-reu', name: 'Mận', created: now - 5 * 864e5, hatches: now - 5 * 864e5, cost: 0, form: '', wear: [] } }, { kind: 'pet', body: { id: 'b', sp: 'tho-la', name: '', created: now - 2 * 864e5, hatches: now - 36e5, cost: 0, form: '', wear: [] } }] }),
  visit('thu-muc', D, async ({ p, must, shot }) => {
    await tab(p, 2); await wait(400); await p.locator('nav, aside').getByRole('button').filter({ hasText: /\S/ }).first().waitFor(); const rows = p.locator('[data-folder], [role=treeitem], aside button'); console.log('dock Board:', (await rows.allInnerTexts()).slice(0, 12).join(' · ').replace(/\n/g, ' ')); await shot('0');
    let ok = false; for (let i = 0; i < Math.min(await rows.count(), 12) && !ok; i++) { await rows.nth(i).click({ button: 'right' }).catch(() => {}); await wait(250); ok = await has(p, 'Đổi icon'); if (!ok) await p.keyboard.press('Escape'); } await shot('1'); must(ok, 'chuột phải thư mục Board có Đổi icon');
    if (ok) { await p.getByText('Đổi icon', { exact: true }).first().click(); await wait(500); await shot('2'); }
  }),
  visit('link', D, async ({ p, must, shot }) => {
    const url = p.url(); await p.getByText('Việc có link', { exact: true }).first().click(); await wait(700); await shot('0'); const a = p.locator('a[href*="example.com"]').first(); if (await a.count()) { const pop = p.context().waitForEvent('page', { timeout: 3000 }).catch(() => null); await a.click(); await pop; await wait(500); } else console.log('link: ghi chú không vẽ link ở đây');
    must(p.url().split('#')[0] === url.split('#')[0], 'trang app không bị thay');
  }, { more: [link] }),
  visit('bia', D, async ({ p, must, shot, btn }) => { await area(p, 'Main'); await btn(/ảnh bìa/i).click(); await wait(700); await shot('0'); must(await has(p, 'Mẫu có sẵn'), 'bảng chọn ảnh bìa mở được'); must(await has(p, 'Cầu vồng'), 'có mẫu Cầu vồng'); }, { more: works(10) }),
]);
await browser.close(); site.close(); console.log(bad ? `${bad} lỗi` : 'mọi thứ đạt'); process.exit(bad ? 1 : 0);
