// node moi-1-2.mjs: Shop năm trang con, Quà lên Level, bảng hình nền và icon app trên điện thoại hẹp và tablet, bản demo. Ảnh ở .tools/tmp/m12-*.png.
import { serve, open, ROOT } from '../pw/lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`), browser = await open(), wait = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0;
const visit = async (name, query, viewport, dark, lang = 'vi-VN') => {
  const c = await browser.newContext({ viewport, hasTouch: true, isMobile: true, locale: lang, timezoneId: 'Asia/Ho_Chi_Minh', colorScheme: dark ? 'dark' : 'light' }), p = await c.newPage(), errs = []; p.setDefaultTimeout(6000);
  p.on('console', (m) => m.type() === 'error' && errs.push(m.text().slice(0, 300))); p.on('pageerror', (e) => errs.push(String(e).slice(0, 300)));
  const must = (y, w) => { if (!y) errs.push(w); }, shot = (s) => p.screenshot({ path: `${ROOT}/.tools/tmp/m12-${name}-${s}.png` }), says = () => p.evaluate(() => document.body.innerText);
  /** Chữ hay nút tràn ngang ra ngoài khung cuộn dọc. */
  const wide = async (w) => { const o = await p.evaluate(() => [...document.querySelectorAll('button, h1, h2, h3, [role="radio"]')].filter((e) => { const r = e.getBoundingClientRect(); if (!r.width || r.bottom < 0 || r.top > innerHeight) return false; for (let x = e.parentElement; x; x = x.parentElement) if (/auto|scroll/.test(getComputedStyle(x).overflowX) && x.scrollWidth > x.clientWidth + 2) return false; return r.right > innerWidth + 2 || r.left < -2; }).map((e) => (e.getAttribute('aria-label') || e.innerText).slice(0, 30)).slice(0, 5)); must(!o.length, `${w} tràn ngang: ${o}`); };
  const nav = (i) => p.locator('nav').filter({ visible: true }).first().locator('a, button').nth(i).tap();
  try {
    await p.goto(`http://127.0.0.1:${site.port}/?${query}`); await p.waitForSelector('[data-screen]', { timeout: 20000, state: 'attached' }); await wait(900); await nav(3); await wait(1000);
    const shop = p.getByRole('button', { name: 'Shop', exact: true }).first(); if (!(await shop.isVisible().catch(() => false))) { await p.touchscreen.tap(26, 27); await wait(700); } await shop.tap(); await wait(1000); must(/Xu đến từ đâu\?|Where do/.test(await says()), 'có mục Xu đến từ đâu?');
    for (const [i, t] of (lang === 'vi-VN' ? ['Tất cả', 'Làm đẹp', 'Widget', 'Đảo', 'Của bạn'] : ['All', 'Looks', 'Widget', 'Island', 'Yours']).entries()) { const nut = p.locator(`[aria-label="${lang === 'vi-VN' ? 'Loại món' : 'Type of goods'}"]`).getByText(t, { exact: true }).first(); await nut.tap(); await wait(600); const cao = await nut.evaluate((e) => { const r = document.createRange(); r.selectNodeContents(e); return new Set([...r.getClientRects()].map((x) => Math.round(x.top))).size; }); must(cao === 1, `tên "${t}" xuống ${cao} dòng`); await shot(`shop-${i}`); await wide(`Shop, ${t}`); }
    
    await p.locator('section[aria-label="Shop"] li').last().scrollIntoViewIfNeeded(); await wait(400); await shot('xu'); await wide('Xu đến từ đâu');
    await nav(4); await wait(900); await shot('cai-dat'); const vao = p.getByText(lang === 'vi-VN' ? /^Chung$/ : /^General$/).first(); if (await vao.isVisible().catch(() => false)) { await vao.tap(); await wait(800); }
    const pick = p.getByRole('button', { name: lang === 'vi-VN' ? 'Chọn' : /^(Choose|Pick|Select)$/, exact: true }); must((await pick.count()) >= 2, `có nút chọn hình nền và icon: ${await pick.count()}`);
    await pick.nth(0).tap(); await wait(900); await shot('hinh-nen'); must((await p.locator('[role="radiogroup"] [role="radio"]').count()) >= 26, 'đủ hình nền'); await wide('bảng hình nền');
    await p.keyboard.press('Escape'); await wait(600); if (await p.getByRole('dialog').first().isVisible().catch(() => false)) { await p.goBack().catch(() => {}); await wait(600); } await pick.nth(1).tap(); await wait(900); await shot('icon-app'); await wide('bảng icon');
  } catch (e) { errs.push(String(e).slice(0, 400)); await shot('hong').catch(() => {}); }
  bad += errs.length; console.log(errs.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errs)].join('\n   ')); await c.close();
};
await Promise.all([visit('360', 'sample&phone', { width: 360, height: 780 }), visit('360-toi', 'sample&phone', { width: 360, height: 740 }, true), visit('tablet', 'sample&tablet', { width: 1280, height: 800 }), visit('en-hep', 'sample&phone&lang=en', { width: 320, height: 700 }, true, 'en-US'), visit('pc-hep', 'sample&tablet', { width: 760, height: 640 }), visit('en', 'sample&phone&lang=en', { width: 360, height: 780 }, false, 'en-US')]);
console.log(bad ? `${bad} hỏng` : 'mọi thứ đạt'); await browser.close(); site.close();
