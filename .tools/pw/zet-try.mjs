// Zét trên desktop và thẻ nhắc, trên ui/dist-demo: bash .tools/demo.sh rồi node .tools/pw/zet-try.mjs
// Ảnh ở .tools/shots/zet-*.png, lỗi in ra.
import fs from 'fs';
import { serve, open, ROOT } from './lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`);
const browser = await open();
fs.mkdirSync(`${ROOT}/.tools/shots`, { recursive: true });
let bad = 0;
async function visit(name, query, size, steps) {
  const phone = query.includes('phone');
  const ctx = await browser.newContext({ viewport: size, deviceScaleFactor: 1, hasTouch: phone, isMobile: phone, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh' });
  const p = await ctx.newPage();
  p.setDefaultTimeout(4000);
  const errors = [];
  p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 600)));
  p.on('pageerror', (e) => errors.push(String(e).slice(0, 600)));
  await p.addInitScript(() => { window.calls = []; addEventListener('blitz-call', (e) => window.calls.push(JSON.parse(e.detail))); });
  await p.goto(`http://127.0.0.1:${site.port}/?${query}`);
  await p.waitForFunction(() => document.querySelector('[data-screen]'), null, { timeout: 15000 }).catch(() => errors.push('trang trống'));
  await p.waitForTimeout(700);
  const must = (ok, what) => { if (!ok) errors.push(what); };
  const shot = (s) => p.screenshot({ path: `${ROOT}/.tools/shots/zet-${name}-${s}.png` });
  // 9:41 hôm nay, đúng giờ của bộ dữ liệu mẫu.
  const remind = (what, id) => p.evaluate(([what, id]) => dispatchEvent(new CustomEvent('blitz', { detail: JSON.stringify({ event: 'remind', body: { at: new Date().setHours(9, 41, 0, 0), what, id } }) })), [what, id]);
  const box = (sel) => p.locator(sel).first().boundingBox();
  // Chân Zét chìm xuống sàn 2 px để trông như đứng thật, nên khung của nó được dư ra chừng ấy.
  const inside = async (sel) => { const b = await box(sel), slack = sel === '.zet' ? 2 : 0; must(b && b.x >= 0 && b.y >= 0 && b.x + b.width <= size.width && b.y + b.height <= size.height + slack, `${sel} ra ngoài màn: ${JSON.stringify(b)}`); };
  const said = (cmd) => p.evaluate((cmd) => window.calls.filter((c) => c[0] === cmd).map((c) => c[1]), cmd);
  try { await steps(p, { must, shot, remind, box, inside, said, wait: (ms) => p.waitForTimeout(ms) }); } catch (e) { errors.push(`bước hỏng: ${String(e).slice(0, 500)}`); await shot('hong'); }
  bad += errors.length;
  console.log(errors.length ? 'HỎNG' : 'ĐẠT ', name, [...new Set(errors)].join('\n   '));
  await ctx.close();
}
const WIDE = { width: 1440, height: 860 };
const card = '[role=alertdialog]';

await Promise.all([
  visit('tat', 'sample&desk', WIDE, async (p, t) => {
    t.must(await p.locator('.zet').count() === 0, 'Zét phải tắt sẵn');
    t.must((await t.said('card')).every((c) => !c.open), 'chưa có thẻ mà đã giữ phím');
    await t.remind('task', 't5'); await t.remind('habit', 'h1'); await t.remind('task', 't4');
    await t.wait(1100);
    await t.shot('1-nhay-len');
    t.must(await p.locator(card).count() === 1, 'mỗi lần chỉ một thẻ');
    t.must((await p.locator(card).innerText()).includes('+2'), 'thiếu +2');
    t.must((await t.said('card')).at(-1)?.open === true, 'có thẻ mà chưa giữ phím');
    t.must(await p.locator('.zet').count() === 0, 'thẻ phải đứng một mình'); await t.inside(card);
    await p.getByRole('button', { name: 'Báo lại' }).click();
    await t.wait(300);
    await t.shot('2-bao-lai');
    await p.getByRole('button', { name: '10 phút' }).click();
    await t.wait(400);
    t.must((await p.locator(card).innerText()).includes('Uống nước'), 'thẻ sau phải là habit');
    await t.shot('3-habit');
    await p.locator(card).getByRole('button', { name: 'Báo lại' }).click();
    await p.getByRole('button', { name: '1 tiếng' }).click();
    t.must((await t.said('habit_later')).length === 1, 'habit không được hẹn nhắc lại');
    await t.wait(300);
    // Chuột bấm vào chữ thì mở app ở đúng việc.
    await p.locator(card).getByTitle('Mở trong BlitzBlitz').click();
    t.must(JSON.stringify(await t.said('open_main')).includes('t4'), 'bấm chữ không mở đúng việc');
    await t.wait(200);
    await t.shot('4-nhay-xuong');
    await t.wait(700);
    t.must(await p.locator('.hit').count() === 0, 'còn thứ gì đó ở lại trên desktop');
    t.must((await t.said('card')).at(-1)?.open === false, 'hết thẻ mà chưa trả phím');
    await t.shot('5-sach');
    // Phím ` đóng thẻ, việc giữ nguyên. Phần nền trả phím ngay khi bấm, nên thẻ kế tiếp phải xin lại.
    const shut = () => p.evaluate(() => dispatchEvent(new CustomEvent('blitz', { detail: '{"event":"desk","body":"shut"}' })));
    const asked = async () => (await t.said('card')).filter((c) => c.open).length;
    await t.remind('task', 't5'); await t.remind('habit', 'h1');
    await t.wait(1000);
    const before = await asked();
    await shut();
    await t.wait(400);
    t.must((await p.locator(card).innerText()).includes('Uống nước'), 'phím ` phải đóng đúng một thẻ');
    t.must(await asked() === before + 1, 'thẻ sau chưa xin lại phím `');
    await shut();
    await t.wait(700);
    t.must(await p.locator('.hit').count() === 0, 'phím ` chưa đóng thẻ');
  }),
  visit('bat', 'sample&desk&zet', WIDE, async (p, t) => {
    const at = await t.box('.zet');
    t.must(at && at.y + at.height > WIDE.height - 6, `Zét phải đứng trên sàn: ${JSON.stringify(at)}`);
    const zet = p.locator('.zet');
    const pop = p.locator('[role=dialog][aria-label="Inbox"]');
    await zet.click();
    await t.wait(400);
    await t.inside('[role=dialog]');
    await t.shot('1-inbox');
    await p.keyboard.type('Mua pin đồng hồ'); await p.keyboard.press('Enter');
    await t.wait(400);
    const row = (name) => pop.locator('[data-task]').filter({ hasText: name });
    t.must(await row('Mua pin đồng hồ').count() === 1, 'việc vừa thêm không hiện');
    const made = (await t.said('act')).map((a) => a.action?.add).find(Boolean);
    t.must(made && !made.plan && !made.folder, `việc mới phải ở Inbox và không có ngày: ${JSON.stringify(made)}`);
    await row('Mua pin đồng hồ').getByTitle('Bấm để sửa').click();
    await t.wait(300);
    await t.shot('2-sua');
    const name = pop.getByRole('textbox', { name: 'Tên việc' });
    await name.fill('Mua pin cho đồng hồ treo tường'); await name.press('Enter');
    await t.wait(300);
    t.must(await row('Mua pin cho đồng hồ treo tường').count() === 1, 'đổi tên không ăn');
    await row('Mua pin cho đồng hồ treo tường').getByTitle('Bấm để sửa').click();
    await pop.getByRole('button', { name: 'Ngày mai', exact: true }).click();
    await t.wait(200);
    await pop.getByRole('button', { name: 'Bỏ ngày' }).click();
    await t.wait(200);
    t.must(await pop.getByRole('button', { name: 'Bỏ ngày' }).count() === 0, 'bỏ ngày rồi mà nút còn đó');
    await pop.getByRole('button', { name: 'Hôm nay', exact: true }).click();
    await pop.getByRole('button', { name: 'Xóa việc này' }).click();
    await t.wait(300);
    t.must(await row('Mua pin cho đồng hồ').count() === 0, 'xóa rồi mà còn');
    await p.getByRole('button', { name: 'Hoàn tác' }).click();
    await t.wait(300);
    t.must(await row('Mua pin cho đồng hồ').count() === 1, 'hoàn tác xóa không ăn');
    t.must(await pop.count() === 1, 'bấm Hoàn tác thì Inbox không được đóng');
    await row('Hỏi giá in sticker').getByRole('button').first().click();
    await t.wait(250);
    await t.shot('3-tick');
    await t.wait(1600);
    t.must(await row('Hỏi giá in sticker').count() === 0, 'việc xong phải rời danh sách');
    await p.keyboard.press('Escape');
    await t.wait(200);
    if (await pop.count()) { await p.keyboard.press('Escape'); await t.wait(200); }
    t.must(await pop.count() === 0, 'Esc chưa đóng Inbox');
    await zet.click(); await t.wait(200);
    t.must(await pop.count() === 1, 'bấm Zét chưa mở lại');
    await zet.click(); await t.wait(200);
    t.must(await pop.count() === 0, 'bấm lần nữa chưa đóng');
    await zet.click(); await t.wait(200);
    await p.mouse.click(300, 300); await t.wait(200);
    t.must(await pop.count() === 0, 'bấm ra ngoài chưa đóng');
  }),
  visit('keo', 'sample&desk&zet', WIDE, async (p, t) => {
    const drag = async (to) => {
      const b = await t.box('.zet');
      await p.mouse.move(b.x + b.width / 2, b.y + b.height / 2); await p.mouse.down();
      await p.mouse.move((b.x + to[0]) / 2, (b.y + to[1]) / 2, { steps: 4 }); await p.mouse.move(...to, { steps: 4 }); await p.mouse.up();
      await t.wait(250);
    };
    await drag([60, 40]);
    t.must(await p.locator('[role=dialog]').count() === 0, 'kéo xong bị tính là bấm');
    const b = await t.box('.zet');
    t.must(b.x < 40 && b.y < 40, `kéo lên góc trên không ăn: ${JSON.stringify(b)}`);
    await p.locator('.zet').click(); await t.wait(400);
    await t.inside('[role=dialog]');
    await t.shot('1-goc-tren');
    await p.keyboard.press('Escape');
    await t.remind('task', 't5'); await t.wait(500);
    await t.inside(card);
    await t.shot('2-the-goc-tren');
    await p.locator('.zet').click(); await t.wait(400);
    await t.inside(card); await t.inside('[role=dialog]');
    await t.shot('3-the-va-inbox');
    await p.locator(card).getByRole('button', { name: /^Đóng/ }).click();
    await p.keyboard.press('Escape'); await t.wait(200);
    await drag([720, 400]);
    await t.shot('4-giua');
    // Hệ thống ngắt giữa chừng thì Zét ở lại chỗ đang kéo tới.
    const mid = await t.box('.zet');
    await p.mouse.move(mid.x + mid.width / 2, mid.y + mid.height / 2); await p.mouse.down();
    await p.mouse.move(900, 300, { steps: 5 });
    await p.evaluate(() => dispatchEvent(new PointerEvent('pointercancel')));
    await t.wait(150); await p.mouse.up(); await t.wait(200);
    const cut = await t.box('.zet');
    t.must(cut.x > 700 && cut.y > 150, `bị ngắt giữa chừng thì Zét nhảy đi chỗ khác: ${JSON.stringify(cut)}`);
    // Menu chuột phải.
    await drag([1400, 850]);
    await p.locator('.zet').click({ button: 'right' }); await t.wait(300);
    await t.inside('[role=menu]');
    await t.shot('5-menu');
    await p.getByRole('menuitem', { name: 'Lớn' }).or(p.getByRole('menuitemradio', { name: 'Lớn' })).first().click(); await t.wait(300);
    t.must((await t.box('.zet')).width > 125, 'đổi cỡ không ăn');
    await p.locator('.zet').click({ button: 'right' }); await t.wait(200);
    await p.keyboard.press('Escape'); await t.wait(200);
    t.must(await p.locator('[role=menu]').count() === 0, 'Esc chưa đóng menu');
    await p.locator('.zet').click({ button: 'right' }); await t.wait(200);
    await p.getByText('Tắt Zét').click(); await t.wait(900);
    t.must(await p.locator('.zet').count() === 0, 'tắt rồi mà Zét còn đó');
    await t.shot('6-tat');
    await p.getByRole('button', { name: 'Hoàn tác' }).click(); await t.wait(900);
    t.must(await p.locator('.zet').count() === 1, 'hoàn tác thì Zét phải về');
  }),
  visit('app', 'sample', WIDE, async (p, t) => {
    await t.remind('task', 't5'); await t.remind('habit', 'h1'); await t.wait(500);
    await t.shot('1-tasks');
    t.must((await p.locator(card).boundingBox()).height < 150, 'thẻ còn to');
    const field = p.locator('input:visible, textarea:visible').first();
    await field.click(); await field.pressSequentially('a'); await p.keyboard.press('Backquote'); await t.wait(300);
    t.must((await p.locator(card).innerText()).includes('Uống nước'), 'phím ` chưa đóng thẻ đầu');
    t.must(await field.inputValue() === 'a', 'dấu ` rơi vào ô chữ');
    await p.keyboard.press('Backquote'); await t.wait(300);
    t.must(await p.locator(card).count() === 0, 'phím ` chưa đóng thẻ sau');
    await p.keyboard.press('Backquote');
    t.must(await field.inputValue() === 'a`', 'hết thẻ thì phím ` phải gõ được');
    await field.fill('');
    await p.locator('a[href="#habit"], button').filter({ hasText: 'Habit' }).first().click(); await t.wait(500);
    await t.remind('task', 't4'); await t.wait(500);
    await t.shot('2-man-khac');
    await p.locator(card).getByTitle('Mở trong BlitzBlitz').click(); await t.wait(700);
    t.must(await p.locator(card).count() === 0, 'mở việc rồi mà thẻ còn');
    await t.shot('3-mo-viec');
    await t.remind('habit', 'h1'); await t.wait(400);
    await p.locator(card).getByTitle('Mở trong BlitzBlitz').click(); await t.wait(700);
    await t.shot('4-mo-habit');
  }),
  visit('phone', 'sample&phone', { width: 390, height: 844 }, async (p, t) => {
    await t.remind('task', 't4'); await t.wait(500);
    await t.shot('1-the');
    const small = await p.locator(`${card} button`).evaluateAll((l) => l.map((b) => [b.textContent, b.getBoundingClientRect().height]).filter((b) => b[1] < 44));
    t.must(!small.length, `nút nhỏ hơn 44 px: ${JSON.stringify(small)}`);
    t.must(!(await p.locator(card).innerText()).includes('`'), 'điện thoại không có phím `');
    await p.locator(card).getByRole('button', { name: 'Báo lại' }).tap(); await t.wait(300);
    await t.inside(card);
    await t.shot('2-bao-lai');
    await p.getByRole('button', { name: 'Tối nay' }).tap(); await t.wait(500);
    t.must(await p.locator(card).count() === 0, 'hẹn rồi mà thẻ còn');
    await t.shot('3-xong');
  }),
]);
await browser.close(); site.close();
console.log(bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
process.exit(bad ? 1 : 0);
