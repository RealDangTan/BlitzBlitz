// node the-moi.mjs <exe>: thẻ nhắc Habit mới (nhấn giữ, nhả sớm, nhật ký, xếp hàng với Task) và widget Flashcard với từ lấy trên mạng thật. Dữ liệu riêng.
import { start, wait, until, ok, end, part, call, act, stored, turn, text } from './chung.mjs';
import { ROOT } from '../pw/lib.mjs';
process.env.BLITZ_WORDS = 'net';
const exe = process.argv[2], next = (n = 0) => new Date(Math.ceil((Date.now() + 20000) / 60000) * 60000 + n * 60000), phut = (d) => d.getHours() * 60 + d.getMinutes();
const the = (d) => d.locator('[role=alertdialog]').first(), chu = (d) => the(d).innerText({ timeout: 500 }).catch(() => '');
const den = (d, s, ms) => until(async () => (await chu(d)).includes(s) || (await the(d).getAttribute('aria-label', { timeout: 500 }).catch(() => ''))?.includes(s), ms);
const giu = async (d, ms) => { const b = await the(d).getByRole('button', { name: /nhấn giữ để ghi/ }).boundingBox(); await d.mouse.move(b.x + b.width / 2, b.y + b.height / 2); await d.mouse.down(); await wait(ms); await d.mouse.up(); };
const habit = (id, name, at, more = {}) => ({ save: [{ kind: 'habit', body: { id, created: Date.now() - 864e5, name, daily_goal: 1, cue: { time: [at] }, ...more } }] });
const ghi = async (m, id) => (await call(m, 'open')).stored.filter((s) => JSON.stringify(s).includes(`"${id}"`) && s.kind === 'completion');
await Promise.all([
  part('Thẻ nhắc Habit', async () => {
    const a = await start({ exe, data: `${ROOT}/.tools/tmp/the-moi-a`, port: 9391 }), m = a.m, d = await a.page('desk-0'); d.setDefaultTimeout(5000); d.on('pageerror', (e) => a.errs.push(String(e).slice(0, 300)));
    const t0 = next(), t1 = next(1), t2 = next(2);
    await act(m, habit('h-mot', 'Uong nuoc', phut(t0))); await act(m, habit('h-hai', 'Doc sach', phut(t1), { journal: true }));
    await act(m, habit('h-ba', 'Tap the duc', phut(t2))); await act(m, { add: { title: 'Task cung gio', time: phut(t2) } });
    ok('habit tới giờ thì có thẻ', await den(d, 'Uong nuoc', +t0 - Date.now() + 12000), await chu(d)); await wait(900); await a.shot('the-habit', d);
    const r = await the(d).boundingBox(); ok('thẻ nhỏ, nằm trọn trong màn hình', r.width <= 360 && r.x >= 0 && r.y >= 0, r);
    { const n = await the(d).getByRole('button').count(); await the(d).getByRole('button', { name: 'Báo lại' }).click(); await wait(400); const l = await the(d).getByRole('group', { name: 'Báo lại lúc nào' }).getByRole('button').allInnerTexts(); await a.shot('the-bao-lai', d); ok('bấm Báo lại ra bốn mức', l.length === 4, [n, l]); }
    await giu(d, 250); await wait(600); ok('nhả sớm thì chưa ghi, thẻ còn đó', /Uong nuoc/.test(await the(d).getAttribute('aria-label')) && !(await ghi(m, 'h-mot')).length, await chu(d));
    await giu(d, 1100); await wait(350); await a.shot('the-habit-xong', d);
    ok('giữ đủ thì ghi', await until(async () => (await ghi(m, 'h-mot')).length > 0), await ghi(m, 'h-mot')); ok('ghi đúng một lần', (await ghi(m, 'h-mot')).length === 1, await ghi(m, 'h-mot'));
    ok('ghi xong thẻ tự đóng', await until(async () => !(await the(d).count()), 9000), await chu(d));
    ok('habit có Nhật ký tới giờ', await den(d, 'Doc sach', +t1 - Date.now() + 12000), await chu(d)); await wait(900); await giu(d, 1100);
    const o = the(d).locator('textarea').first(); ok('ghi xong thì hiện ô nhật ký', await until(() => o.isVisible(), 8000), await chu(d));
    if (await o.isVisible().catch(() => false)) { await o.click(); await d.keyboard.type('Đọc được mười trang'); await wait(300); await a.shot('the-nhat-ky', d); await the(d).getByRole('button', { name: /^Lưu/ }).first().click(); ok('nhật ký được lưu', await until(async () => JSON.stringify((await call(m, 'open')).stored).includes('Đọc được mười trang')), ''); }
    const hai = await until(async () => { const s = (await chu(d)) + (await the(d).getAttribute('aria-label', { timeout: 500 }).catch(() => '')); return /Tap the duc|Task cung gio/.test(s) && s; }, +t2 - Date.now() + 12000); ok('Habit và Task cùng giờ: có thẻ đầu', hai, hai); await wait(1200); await a.shot('the-hang', d);
    const xong = async () => { const l = await the(d).getAttribute('aria-label'); if (/Tap the duc/.test(l)) await giu(d, 1100); else await the(d).getByRole('button', { name: 'Xong', exact: true }).click(); return /Tap the duc/.test(l) ? 'Task cung gio' : 'Tap the duc'; };
    const kia = await xong(); ok('trả lời thẻ đầu thì thẻ kia hiện ra', await den(d, kia, 15000), kia); await wait(900); await xong(); ok('hết hàng', await until(async () => !(await the(d).count()), 10000), await chu(d));
    await a.done('thẻ Habit');
  }),
  part('Flashcard lấy từ trên mạng', async () => {
    const data = `${ROOT}/.tools/tmp/the-moi-b`; let a = await start({ exe, data, port: 9392 }), m = a.m, d = await a.page('desk-0'); d.setDefaultTimeout(5000); d.on('pageerror', (e) => a.errs.push(String(e).slice(0, 300)));
    await turn(m, (l) => { const w = l.widgets.find((x) => x.kind === 'flash'); w.on = true; w.desk = true; });
    const s = () => text(d), btn = (n) => d.getByRole('button', { name: n, exact: true }).first();
    ok('lần đầu hỏi học gì', await until(async () => /Bạn muốn học gì/.test(await s())), (await s()).slice(0, 300)); await a.shot('flash-hoi', d);
    await btn('Bắt đầu').click(); const t = Date.now(); ok('có thẻ đầu tiên', await until(async () => /Còn \d+ thẻ/.test(await s()), 60000), `${Math.round((Date.now() - t) / 1000)}s | ${(await s()).slice(0, 200)}`); await wait(600); await a.shot('flash-truoc', d);
    const con = async () => +((await s()).match(/Còn (\d+) thẻ/)?.[1] ?? 0); const n0 = await con();
    await btn('Lật thẻ').click(); await wait(700); await a.shot('flash-sau', d); ok('lật ra thì có Nhớ và Chưa nhớ', (await btn('Nhớ').isVisible()) && (await btn('Chưa nhớ').isVisible()));
    await btn('Nhớ').click(); await wait(900); ok('Nhớ thì bớt một thẻ, thẻ sau ở mặt trước', (await con()) === n0 - 1 && (await btn('Lật thẻ').isVisible()), [n0, await con()]);
    await btn('Lật thẻ').click(); await wait(500); await btn('Chưa nhớ').click(); await wait(900); ok('Chưa nhớ thì chưa bớt thẻ', (await con()) === n0 - 1, await con());
    await until(async () => (await stored(m, 'flashcard')).length >= 15, 60000); const the_ = (await stored(m, 'flashcard')).map((x) => x.fields); ok('cất sẵn từ cho nhiều ngày', the_.length >= 15, the_.length); console.log('   ', the_.slice(0, 14).map((c) => `${c.front} = ${c.back}`).join(' | '));
    ok('thẻ nào cũng có hai mặt', the_.every((c) => c.front && c.back));
    for (let i = 0; i < 30 && (await con()) > 0; i++) { await btn('Lật thẻ').click(); await wait(350); await btn('Nhớ').click(); await wait(500); } ok('hết lượt thì báo học xong, có Học thêm', /Hôm nay học xong rồi/.test(await s()) && (await btn('Học thêm').isVisible()), (await s()).slice(0, 300)); await a.shot('flash-xong', d);
    await btn('Học thêm').click(); ok('Học thêm ra lượt mới', await until(async () => (await con()) > 0), await con());
    await btn('Thêm thẻ').click(); await wait(500); await d.getByPlaceholder('Từ hoặc câu hỏi').fill('thẻ của tôi'); await d.getByPlaceholder('Nghĩa hoặc câu trả lời').fill('mặt sau'); await d.keyboard.press('Enter'); ok('viết thẻ, Enter là lưu', await until(async () => (await stored(m, 'flashcard')).some((x) => x.fields.front === 'thẻ của tôi')), ''); await wait(400); await a.shot('flash-viet', d);
    await btn('Xóa thẻ thẻ của tôi').click(); const mat = !(await until(async () => !(await s()).includes('thẻ của tôi'), 5000)); await a.shot('flash-xoa', d); await d.getByText('Hoàn tác', { exact: true }).first().click().catch(async () => m.getByText('Hoàn tác', { exact: true }).first().click()); ok('xóa thẻ, có Hoàn tác', !mat && (await until(async () => (await s()).includes('thẻ của tôi'))), { mat });
    await btn('Xong').click().catch(() => {}); await wait(500); const p0 = (await stored(m, 'prefs'))[0].fields; for (const [k, ten] of [['ja', 'nhat'], ['zh', 'trung']]) { await act(m, { save: [{ kind: 'prefs', body: { ...p0, tongue: k } }] }); const co = await until(async () => (await stored(m, 'flashcard')).filter((x) => x.fields.tongue === k).length >= 5, 90000); ok(`lấy được từ tiếng ${ten}`, co); await wait(1200); const moi = () => d.evaluate((k) => [...document.querySelectorAll('span[lang]')].filter((e) => e.lang.startsWith(k)).map((e) => [e.innerText, e.getBoundingClientRect().width > e.parentElement.clientWidth + 1]), k); for (let i = 0; i < 12 && !(await moi()).length && (await btn('Lật thẻ').isVisible().catch(() => false)); i++) { await btn('Lật thẻ').click(); await wait(400); await btn('Nhớ').click(); await wait(500); } if (!(await moi()).length && (await btn('Học thêm').isVisible().catch(() => false))) { await btn('Học thêm').click(); await wait(1200); } const tr = await moi(); await a.shot(`flash-${ten}`, d); ok(`tiếng ${ten} vừa mặt thẻ`, tr.length && tr.every(([, x]) => !x), tr); }
    await act(m, { save: [{ kind: 'prefs', body: p0 }] }); await wait(500); await a.done('Flashcard');
    process.env.BLITZ_WORDS = ''; a = await start({ exe, data, port: 9393, keep: true }); d = await a.page('desk-0'); ok('không lấy được từ mới, mở lại vẫn học được', await until(async () => /Còn \d+ thẻ/.test(await text(d)), 15000), (await text(d)).slice(0, 200)); await a.done('Flashcard mở lại');
  }),
]);
end();
