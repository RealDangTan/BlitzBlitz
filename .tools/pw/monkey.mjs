// Bấm ngẫu nhiên khắp app để lùng chỗ sập. node monkey.mjs [giây=40] [hạt giống=1] [tablet]
// Có chữ `tablet` thì chỉ chạy bản tablet: chạm bằng ngón tay, thỉnh thoảng xoay máy hoặc bấm nút Back.
import { serve, open, ROOT } from './lib.mjs';
const [secs = 40, seed = 1] = process.argv.slice(2).map(Number);
const tablet = process.argv[4] === 'tablet';
const site = await serve(`${ROOT}/ui/dist-demo`);
const browser = await open();
const TABS = ['tasks', 'habit', 'board', 'profile', 'settings'];
function random(n) { return () => ((n = (n * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff); }
async function one(tab, phone, n) {
  const r = random(seed * 1000 + n);
  const size = tablet ? { width: 1280, height: 800 } : phone ? { width: 390, height: 844 } : { width: 1280, height: 690 };
  const ctx = await browser.newContext({ viewport: size, hasTouch: phone || tablet, isMobile: phone || tablet, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh' });
  const p = await ctx.newPage();
  p.setDefaultTimeout(3000);
  const falls = [];
  const steps = [];
  // `look:` là ảnh vẽ sẵn của dữ liệu mẫu, app thật không bao giờ có địa chỉ này (xem ui/kit/src/bridge/web/disk.rs).
  p.on('console', (m) => m.type() === 'error' && !m.location().url.startsWith('look:') && falls.push(m.text().split('\n').slice(0, 2).join(' ').slice(0, 420)));
  p.on('dialog', (d) => d.dismiss().catch(() => {}));
  const url = `http://127.0.0.1:${site.port}/?sample${tablet ? '&tablet' : phone ? '&phone' : ''}`;
  const start = async () => {
    await p.goto(url);
    await p.waitForSelector('nav[aria-label="Màn chính"]', { timeout: 15000 });
    await p.locator('nav[aria-label="Màn chính"]').locator('a, button').nth(TABS.indexOf(tab)).click().catch(() => {});
  };
  await start();
  const end = Date.now() + secs * 1000;
  let count = 0;
  const seen = new Map();
  while (Date.now() < end) {
    const spots = await p.evaluate(() => [...document.querySelectorAll('a, button, input, textarea, [data-task], [data-thing], [role=button]')].map((e) => {
      const b = e.getBoundingClientRect();
      return [b.x + b.width / 2, b.y + b.height / 2, (e.getAttribute('aria-label') || e.textContent || e.tagName).trim().slice(0, 40)];
    }).filter(([x, y]) => x > 1 && y > 1 && x < innerWidth - 1 && y < innerHeight - 1)).catch(() => []);
    if (!spots.length) { await start(); continue; }
    const [x, y, name] = spots[Math.floor(r() * spots.length)];
    const turn = tablet ? r() : 1;
    const k = r();
    let did = '';
    try {
      if (turn < 0.06) { did = 'xoay'; const now = p.viewportSize(); await p.setViewportSize({ width: now.height, height: now.width }); }
      else if (turn < 0.12) { did = 'Back'; await p.goBack({ timeout: 800 }); }
      else if (turn < 0.7) { did = `chạm ${name}`; await p.touchscreen.tap(x, y); }
      else if (k < 0.62) { did = `bấm ${name}`; await p.mouse.click(x, y); }
      else if (k < 0.70) { did = `bấm phải ${name}`; await p.mouse.click(x, y, { button: 'right' }); }
      else if (k < 0.76) { did = `bấm đúp ${name}`; await p.mouse.dblclick(x, y); }
      else if (k < 0.86) { const [x2, y2, to] = spots[Math.floor(r() * spots.length)]; did = `kéo ${name} → ${to}`; await p.mouse.move(x, y); await p.mouse.down(); await p.mouse.move(x2, y2, { steps: 4 }); await p.mouse.up(); }
      else if (k < 0.93) { const key = ['Escape', 'Enter', 'Tab', 'ArrowDown', 'ArrowRight', 'Delete', 'Control+k', 'Control+z', 'Space'][Math.floor(r() * 9)]; did = `phím ${key}`; await p.keyboard.press(key); }
      else { did = 'gõ chữ'; await p.keyboard.type('mua sữa mai 9h'); }
    } catch {}
    steps.push(did);
    count++;
    await p.waitForTimeout(25);
    if (falls.length) {
      const why = falls[0];
      if (!seen.has(why)) seen.set(why, steps.slice(-5).join(' | '));
      falls.length = 0; steps.length = 0;
      await start().catch(() => {});
      falls.length = 0;
    }
  }
  await ctx.close();
  return { tab: `${tab}${tablet ? ' (tablet)' : phone ? ' (đt)' : ''}`, count, seen };
}
const jobs = TABS.flatMap((t, i) => (tablet ? [[t, false, i + 10]] : [[t, false, i], [t, true, i + 5]]));
const out = [];
for (let i = 0; i < jobs.length; i += 5) out.push(...await Promise.all(jobs.slice(i, i + 5).map((j) => one(...j))));
await browser.close();
site.close();
let bad = 0;
for (const { tab, count, seen } of out) {
  bad += seen.size;
  console.log(`${seen.size ? 'HỎNG' : 'ĐẠT '} ${tab}: ${count} thao tác, ${seen.size} kiểu lỗi`);
  for (const [why, how] of seen) console.log(`   ${why}\n      sau: ${how}`);
}
console.log(bad ? `${bad} lỗi` : 'sạch');
