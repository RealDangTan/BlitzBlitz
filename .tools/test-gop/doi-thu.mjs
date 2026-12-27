// node doi-thu.mjs <số bản>: biến cây mã này thành một bản cũ để thử tự cập nhật: số bản khác, tin khóa thử, hỏi trang Release giả. CHỈ chạy trên máy của GitHub.
import { readFileSync, writeFileSync } from 'node:fs';
import { KHOA, CUA } from './tin.mjs';
if (!process.env.GITHUB_ACTIONS) { console.error('Lệnh này sửa mã nguồn, chỉ chạy trên GitHub.'); process.exit(1); }
const ban = process.argv[2], doi = (f, re, to) => { const s = readFileSync(f, 'utf8'); if (!re.test(s)) throw new Error(`${f}: không thấy ${re}`); writeFileSync(f, s.replace(re, to)); };
doi('Cargo.toml', /^version = "[^"]+"/m, `version = "${ban}"`); doi('shell/tauri.conf.json', /"version": "[^"]+"/, `"version": "${ban}"`);
doi('ai/src/update.rs', /const KEY: &str = "[^"]+"/, `const KEY: &str = "${KHOA}"`); doi('ai/src/update.rs', /const HOME: &str = "[^"]+"/, `const HOME: &str = "http://127.0.0.1:${CUA}/releases"`);
