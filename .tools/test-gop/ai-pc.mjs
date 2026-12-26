// node ai-pc.mjs <exe bản trước> <exe mới>: trang AI trên PC vẫn đủ phần, khóa đã cất từ bản trước vẫn đọc được. Khóa là khóa giả.
process.on('uncaughtException', (e) => { console.log('HỎNG | bước hỏng |', String(e).slice(0, 400)); process.exit(1); });
import { app } from '../pw/real.mjs';
import { ROOT } from '../pw/lib.mjs';
const [cu, moi] = process.argv.slice(2), GIA = 'sk-or-v1-' + '0'.repeat(64), data = `${ROOT}/.tools/tmp/ai-pc`;
const wait = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0;
const ok = (n, y, m = '') => { if (!y) bad++; console.log(y ? 'đạt ' : 'HỎNG', '|', n, '|', m); };
const call = (p, cmd, args = {}) => p.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [cmd, args]);
let a = await app({ exe: cu, data, port: 9381 }), p = await a.page('main'); await wait(2500);
const base = (await call(p, 'open')).local.api.base; console.log('bản cũ, cất khóa giả:', JSON.stringify(await call(p, 'api_key', { base, key: GIA }))); await a.close(); await wait(1500);
a = await app({ exe: moi, data, keep: true, port: 9382 }); p = await a.page('main'); await wait(3000);
const api = (await call(p, 'ai_state')).api; ok('khóa cất từ bản trước vẫn đọc được', api === 'out', JSON.stringify(api));
const door = await call(p, 'door'); ok('cửa MCP vẫn có', !!door, JSON.stringify(door).slice(0, 120));
const nav = p.locator('nav[aria-label="Màn chính"]');
for (let i = 0; i < 6 && !(await nav.isVisible().catch(() => false)); i++) { await p.locator('input').first().fill('An').catch(() => {}); await p.getByRole('button', { name: /^(Tiếp|Bỏ qua|Để sau|Bắt đầu|Vào)/ }).first().click({ timeout: 3000 }).catch(() => {}); await wait(900); }
await nav.locator('a, button').last().click(); await wait(1000); await p.getByText(/^AI/).first().click(); await wait(3000);
const text = await p.evaluate(() => document.body.innerText); await p.screenshot({ path: `${ROOT}/.tools/tmp/ai-pc.png` });
for (const t of ['Codex', 'Claude', 'API', 'Khóa không đúng', 'Nghe bằng gì', 'Gói trên máy', 'Gói nghe', 'MCP']) ok(`trang AI có "${t}"`, text.includes(t));
await call(p, 'api_key', { base, key: '' }); const sau = (await call(p, 'ai_state')).api; ok('xóa khóa được', sau === 'missing', JSON.stringify(sau));
await a.close(); console.log(bad ? `${bad} chỗ hỏng` : 'ĐẠT HẾT'); process.exit(bad ? 1 : 0);
