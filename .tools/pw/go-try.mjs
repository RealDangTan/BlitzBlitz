// Phím tắt và lời nhắc mở app: con trỏ phải nằm đúng ô, dù đang ở màn nào. Chạy trên ui/dist-demo, không đụng chuột thật.
import { serve, open, ROOT } from './lib.mjs';
const site = await serve(`${ROOT}/ui/dist-demo`); const b = await open(); let bad = 0;
const ok = (name, yes, more = '') => { if (!yes) bad++; console.log(yes ? 'ĐẠT ' : 'HỎNG', name, yes ? '' : more); };
const p = await b.newPage({ viewport: { width: 1280, height: 700 } });
p.on('console', (m) => m.type() === 'error' && !m.location().url.startsWith('look:') && ok('không lỗi console', false, m.text().slice(0, 300)));
await p.goto(`http://127.0.0.1:${site.port}/?sample`); await p.waitForTimeout(1500);
const say = (event) => p.evaluate((d) => { dispatchEvent(new CustomEvent('blitz', { detail: JSON.stringify(d) })); }, event);
const at = () => p.evaluate(() => { const e = document.activeElement; return `${e.tagName}[${e.getAttribute('aria-label') ?? ''}]`; });
const text = () => p.evaluate(() => document.body.innerText);
const nav = p.locator('nav[aria-label="Màn chính"]').locator('a, button');
const quick = { event: 'go', body: 'quick_add' };
for (const [i, name] of [[0, 'Tasks'], [2, 'Board'], [1, 'Habit'], [3, 'Profile'], [4, 'Cài đặt']]) {
  await nav.nth(i).click(); await p.waitForTimeout(700); await say(quick); await p.waitForTimeout(700);
  ok(`từ ${name}, con trỏ vào ô Add task`, (await at()) === 'INPUT[Add task]', await at());
  await p.keyboard.press('Escape'); await p.waitForTimeout(200);
}
await say(quick); await p.waitForTimeout(500); await say(quick); await p.waitForTimeout(500);
ok('bấm phím tắt hai lần vẫn còn con trỏ', (await at()) === 'INPUT[Add task]', await at());
await p.keyboard.type('Ghi ngay sau phím tắt'); await p.waitForTimeout(4500);
ok('lời mời của Zét không che ô đang gõ', !(await text()).includes('Chọn việc hôm nay?'));
await p.keyboard.press('Enter'); await p.waitForTimeout(500);
ok('gõ rồi Enter thì thành task', (await text()).includes('Ghi ngay sau phím tắt'));
console.log(bad ? `${bad} chỗ hỏng` : 'mọi thứ đạt');
await b.close(); site.close();
