// Kiểm bảng dịch tiếng Anh, không cần dựng app.
//   node scripts/lang.mjs          kể câu chưa dịch, câu dịch sai chỗ điền và dòng thừa trong core/src/en.tsv
//   node scripts/lang.mjs --new    in các câu chưa dịch theo dạng của bảng, để dịch rồi dán vào
//
// Câu cần dịch là mọi câu trong t!("…") và vi!("…"), tên icon trong ui/parts/src/icon_book.rs, và mọi chữ hiện ra của
// các mẫu board trong ui/board/src/preset.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SKIP = /[\\/](target|dist[^\\/]*|node_modules|gen|demo|tests|examples)([\\/]|$)/;
const CALL = /(?<![\w:])(?:t|vi)!\(\s*"((?:[^"\\]|\\[\s\S])*)"(?:\s*@\s*"([^"]*)")?/g;

/** Giá trị thật của một chuỗi Rust, xuống dòng viết thành `\n` như trong bảng. */
const plain = (s) => s
  .replace(/\\\r?\n\s*/g, '')
  .replace(/\\(?:u\{([0-9a-fA-F]+)\}|(.))/g, (_, hex, c) => (hex ? String.fromCodePoint(parseInt(hex, 16)) : c === 'n' ? '\n' : c))
  .replace(/\n/g, '\\n');

const said = new Map();
const note = (text, file) => said.set(text, [...(said.get(text) ?? []), path.relative(root, file).replaceAll('\\', '/')]);
for (const crate of ['core', 'store', 'files', 'sync', 'ai', 'shell', 'ui']) {
  for (const f of fs.readdirSync(path.join(root, crate), { recursive: true })) {
    const file = path.join(root, crate, f);
    if (!f.endsWith('.rs') || SKIP.test(file) || file.endsWith(path.join('core', 'src', 'lang.rs'))) continue;
    const code = fs.readFileSync(file, 'utf8');
    for (const [, text, place] of code.matchAll(CALL)) note(plain(text) + (place ? `@${place}` : ''), file);
    const book = f.endsWith('icon_book.rs') && code.match(/const BOOK[\s\S]*?\n\];/);
    if (book) for (const [, list] of book[0].matchAll(/"([^"]*\|[^"]*)"/g)) for (const icon of list.split(';')) note(icon.split('|')[1], file);
  }
}

/** Chữ hiện ra của một mẫu board: tên, câu giới thiệu, và chữ của từng món. Các khóa khác là id, màu, dáng. */
const PRESETS = path.join(root, 'ui/board/src/preset');
const SHOWN = new Set(['name', 'hint', 'guide', 'text', 'ask', 'of', 'heads', 'cells']);
for (const f of fs.readdirSync(PRESETS).filter((f) => f.endsWith('.json'))) {
  const file = path.join(PRESETS, f);
  const walk = (x) => {
    if (typeof x === 'string') { if (x) note(x.replaceAll('\n', '\\n'), file); }
    else if (Array.isArray(x)) x.forEach(walk);
    else if (x) for (const [k, v] of Object.entries(x)) if (SHOWN.has(k) || (typeof v === 'object' && k !== 'links')) walk(v);
  };
  walk(JSON.parse(fs.readFileSync(file, 'utf8')));
}

const table = new Map();
const bad = [];
const lines = fs.readFileSync(path.join(root, 'core/src/en.tsv'), 'utf8').split(/\r?\n/);
for (const [i, row] of lines.entries()) {
  if (!row) continue;
  const [vi, en, more] = row.split('\t');
  if (!en || more !== undefined) bad.push(`dòng ${i + 1}: cần đúng một dấu tab: ${row}`);
  else if (table.has(vi)) bad.push(`dòng ${i + 1}: lặp lại câu: ${vi}`);
  else table.set(vi, en);
}

/** Những giá trị một câu dùng tới. `{}` tính theo thứ tự, nên bản dịch đổi thứ tự thì viết `{0}`, `{1}`. */
const slots = (text) => {
  let turn = 0;
  return new Set([...text.matchAll(/\{([^{}:]*)(?::[^{}]*)?\}/g)].map(([, name]) => name || String(turn++)));
};
for (const [vi, en] of table) {
  if (!said.has(vi)) { bad.push(`thừa, không còn câu nào như vậy: ${vi}`); continue; }
  const [a, b] = [slots(vi), slots(en)];
  if ([...b].some((x) => !a.has(x)) || [...a].some((x) => !b.has(x))) bad.push(`sai chỗ điền: ${vi}  →  ${en}`);
}

const missing = [...said.keys()].filter((vi) => !table.has(vi));
if (process.argv.includes('--new')) {
  for (const vi of missing) console.log(`${vi}\t`);
} else {
  for (const vi of missing) console.log(`chưa dịch: ${vi}   (${said.get(vi)[0]})`);
  for (const b of bad) console.log(b);
  console.log(`${said.size} câu, ${missing.length} chưa dịch, ${bad.length} dòng cần sửa.`);
}
process.exitCode = missing.length || bad.length ? 1 : 0;
