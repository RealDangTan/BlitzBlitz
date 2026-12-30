// Đợi bản nháp (scripts/live.mjs) dựng xong những file vừa sửa rồi báo kết quả, khỏi tự mở thêm một lượt cargo.
//   node wait-live.mjs [file vừa sửa ...]     không ghi file nào thì tính mọi file nguồn
// Mã thoát: 0 dựng xong, 1 có lỗi biên dịch, 2 chưa xong trong 9 phút.
import fs from 'node:fs'; import path from 'node:path';
import { ROOT } from './lib.mjs';
const LOG = `${ROOT}/.tools/live/log.txt`;
const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => /^(target|dist.*|examples|node_modules)$/.test(e.name) ? [] : e.isDirectory() ? walk(`${d}/${e.name}`) : /\.(rs|svg|toml)$/.test(e.name) ? [`${d}/${e.name}`] : []);
const args = process.argv.slice(2).map((f) => path.resolve(ROOT, f));
const files = args.length ? args : ['ui', 'core/src', 'shell/src', 'store/src', 'files/src', 'sync/src', 'ai/src'].flatMap((d) => walk(`${ROOT}/${d}`));
const edited = Math.max(...files.map((f) => fs.statSync(f).mtimeMs));
const clock = (t) => { const [h, m, s] = t.split(':').map(Number); const d = new Date(); d.setHours(h, m, s, 999); return d.getTime(); };
function results() {
  let from = 0; const all = []; const text = fs.readFileSync(LOG, 'utf8');
  for (const m of text.matchAll(/^(\d\d:\d\d:\d\d)  (?:xong sau ([\d.]+) giây|(chưa dựng được).*)$/gm)) {
    const end = clock(m[1]); all.push({ end, start: m[2] ? end - m[2] * 1000 - 999 : null, ok: !!m[2], log: text.slice(from, m.index) }); from = m.index + m[0].length;
  }
  return { all, tail: text.slice(from) };
}
const errors = (log) => log.split(/\n(?=error|warning)/).filter((b) => /^error/.test(b)).map((b) => b.split('\n').slice(0, 14).join('\n')).join('\n').slice(0, 6000);
const began = Date.now(); let quiet = Date.now(), size = 0;
for (;;) {
  const { all, tail } = results(); const last = all.at(-1), prev = all.at(-2); const now = fs.statSync(LOG).size;
  if (now !== size) { size = now; quiet = Date.now(); }
  if (last?.ok && last.start + 1000 >= edited) { console.log(`ĐÃ DỰNG XONG lúc ${new Date(last.end).toLocaleTimeString('vi-VN')}, có đủ sửa đổi.`); process.exit(0); }
  // Lượt hỏng không ghi giờ bắt đầu: chỉ tin khi nó bắt đầu sau lần sửa cuối, hoặc khi không còn lượt nào nối tiếp.
  if (last && !last.ok && last.end > edited && ((prev && prev.end > edited) || (!tail.trim() && Date.now() - quiet > 12000))) { console.log(`LỖI BIÊN DỊCH lúc ${new Date(last.end).toLocaleTimeString('vi-VN')}:\n${errors(last.log)}`); process.exit(1); }
  if (Date.now() - began > 540000) { console.log('Chưa dựng xong sau 9 phút. Đuôi log:\n' + tail.slice(-800)); process.exit(2); }
  await new Promise((r) => setTimeout(r, 1500));
}
