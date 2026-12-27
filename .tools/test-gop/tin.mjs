// Trang Release giả để thử phần tự cập nhật. Khóa ở đây ai cũng biết, chỉ bản dựng riêng cho bài thử mới tin nó.
//   node tin.mjs khoa   in khóa công khai, để thay vào ai/src/update.rs của bản dựng thử
import crypto from 'node:crypto';
import http from 'node:http';
import { readFileSync } from 'node:fs';
const key = crypto.createPrivateKey({ key: Buffer.concat([Buffer.from('302e020100300506032b657004220420', 'hex'), Buffer.alloc(32, 9)]), format: 'der', type: 'pkcs8' });
export const KHOA = crypto.createPublicKey(key).export({ type: 'spki', format: 'der' }).subarray(-32).toString('base64');
export const CUA = 9017;
/** `state.version`, `state.files` = { windows|android: đường dẫn }, `state.hong`: sửa một byte của file, `state.lech`: chữ ký sai. */
export async function serve(state) {
  const names = { windows: 'BlitzBlitz-cai-dat.exe', android: 'BlitzBlitz.apk' }, asked = [];
  const letter = () => {
    const files = Object.fromEntries(Object.entries(state.files).map(([s, f]) => { const b = readFileSync(f); return [s, { name: names[s], bytes: b.length, sha256: crypto.createHash('sha256').update(b).digest('hex') }]; }));
    const signed = JSON.stringify({ version: state.version, notes: [{ vi: 'App tự cập nhật', en: 'The app updates itself' }, { vi: 'Lời nhắc khớp giữa các máy', en: 'Reminders match on every device' }], files });
    const sig = crypto.sign(null, Buffer.from(signed), key).toString('base64');
    return JSON.stringify({ signed: state.lech ? signed.replace('App tự', 'App lạ') : signed, sig });
  };
  const s = http.createServer((q, r) => {
    asked.push(q.url); const name = q.url.split('/').pop();
    if (name === 'ban-moi.json') return r.end(letter());
    const sys = Object.keys(names).find((k) => names[k] === name && state.files[k]); if (!sys) { r.statusCode = 404; return r.end(); }
    const b = Buffer.from(readFileSync(state.files[sys])); if (state.hong) b[b.length >> 1] ^= 255;
    const from = +(q.headers.range?.match(/bytes=(\d+)-/)?.[1] ?? 0); if (from) { r.statusCode = 206; r.setHeader('content-range', `bytes ${from}-${b.length - 1}/${b.length}`); }
    r.setHeader('content-length', b.length - from); r.end(b.subarray(from));
  });
  await new Promise((y) => s.listen(CUA, '0.0.0.0', y)); return { asked, stop: () => { s.closeAllConnections(); s.close(); } };
}
if (process.argv[2] === 'khoa') console.log(KHOA);
