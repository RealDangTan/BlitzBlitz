// Dọn đệm build. Chỉ đụng tới thứ cargo và gradle tự sinh ra; bộ công cụ trong .tools, dữ liệu và dist/ thì để yên.
//
//   node scripts/clean.mjs          dùng khi xong một việc: bỏ đệm của bản chính thức, của các bài thử và mọi bản dựng cũ,
//                                   giữ lại phần bản nháp cần để dựng tiếp cho nhanh
//   node scripts/clean.mjs --all    bỏ hết, kể cả bản demo, ảnh chụp thử và đệm Gradle; lần dựng sau phải làm lại từ đầu.
//                                   Bản nháp phải tắt trước; dữ liệu của nó vẫn còn
//   thêm --dry để chỉ xem sẽ bỏ gì
//
// build.mjs và live.mjs tự gọi các hàm ở đây khi dựng xong.
import fs from 'node:fs';
import net from 'node:net';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const HOUR = 3600e3;
const DEBUG = ['target/debug', 'ui/target/debug', 'ui/target/wasm32-unknown-unknown/debug'];
const UI = ['ui/target/wasm32-unknown-unknown/release', 'ui/target/release'];
const ANDROID = ['target/aarch64-linux-android', ...['build', 'app/build', 'buildSrc/build', '.gradle', 'buildSrc/.gradle', '.kotlin'].map((d) => `shell/gen/android/${d}`)];
// Sau khi `ship` chép file ra dist/ thì những chỗ này không còn ai dùng.
export const DONE = { ui: UI, exe: [...UI, 'target/release'], apk: [...UI, 'target/release', ...ANDROID], dmg: UI, linux: UI };

const at = (p) => path.join(root, p);
const list = (p) => { try { return fs.readdirSync(at(p), { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => `${p}/${e.name}`); } catch { return []; } };
const age = (p) => { try { return Date.now() - fs.statSync(at(p)).mtimeMs; } catch { return Infinity; } };
const size = (p) => fs.readdirSync(at(p), { withFileTypes: true, recursive: true }).reduce((sum, e) => { try { const s = e.isFile() ? fs.lstatSync(path.join(e.parentPath, e.name)) : null; return s ? sum + s.size / s.nlink : sum; } catch { return sum; } }, 0);

let dry = false;
const seen = new Map();
/** Bỏ các thư mục, trả về số byte lấy lại được. Thư mục đang có chương trình giữ thì để lần sau. */
export function drop(paths) {
  let got = 0;
  for (const p of paths) {
    if (!fs.existsSync(at(p))) continue;
    try {
      const bytes = size(p);
      if (!dry) fs.rmSync(at(p), { recursive: true, force: true });
      got += bytes;
      const group = p.split('/').slice(0, p.includes('/debug/') ? -1 : undefined).join('/');
      seen.set(group, (seen.get(group) ?? 0) + bytes);
    } catch (e) { console.log(`chưa bỏ được ${p}: ${e.code}`); }
  }
  return got;
}

const newest = (paths, keep, name, touched) => {
  const groups = Map.groupBy(paths, name);
  return [...groups.values()].flatMap((g) => g.map((p) => [touched(p), p]).sort((a, b) => a[0] - b[0]).slice(keep).filter(([old]) => old > HOUR).map(([, p]) => p));
};
// Mỗi lần đổi feature hay cờ, cargo mở một thư mục mới và không bao giờ bỏ thư mục cũ.
const sessions = (dir) => newest(list(`${dir}/incremental`), 1, (p) => p.replace(/-[^-]+$/, ''), (p) => Math.min(age(p), ...list(p).map(age)));
const units = (dir) => list(`${dir}/build`).filter((p) => /\/(blitz-[^/]+)$/.test(p)).flatMap((pkg) => newest(list(pkg), 2,
  (p) => { try { return fs.readdirSync(at(`${p}/fingerprint`)).find((f) => f.endsWith('.json')) ?? ''; } catch { return ''; } }, (p) => age(`${p}/fingerprint/invoked.timestamp`)));

/** Bỏ bản dựng cũ của chính app, giữ bản mới nhất. Chạy được cả khi bản nháp đang mở. */
export const prune = () => drop(DEBUG.flatMap((d) => [...sessions(d), ...units(d)]));
/** Bản nháp đã tắt: bỏ luôn đệm dựng tiếp, giữ thư viện đã dựng để lần mở sau không phải chờ lâu. */
export const close = () => drop(DEBUG.map((d) => `${d}/incremental`));

const live = () => new Promise((done) => {
  const s = net.connect(4180, '127.0.0.1');
  s.on('connect', () => { s.destroy(); done(true); });
  s.on('error', () => done(false));
});

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  dry = process.argv.includes('--dry');
  const running = await live();
  let got = 0;
  if (process.argv.includes('--all')) {
    if (running) { console.error('Bản nháp đang chạy. Tắt nó rồi dọn hết.'); process.exit(1); }
    got = drop(['target', 'ui/target', 'ui/dist-demo', 'ui/dist-live', 'server/.wrangler', '.tools/show', '.tools/shots', '.tools/npm-cache', '.tools/gradle', '.tools/live/next', '.tools/live/data/cache', ...ANDROID]);
  } else {
    // Có lượt build chính thức vừa ghi trong 10 phút qua thì để yên, kẻo xóa mất phần đang dựng.
    const busy = (p) => Math.min(age(p), ...list(p).map(age), ...list(`${p}/build`).map(age)) < HOUR / 6;
    const spent = [...DONE.apk, 'ui/target/x86_64-pc-windows-msvc', '.tools/show'].filter((p) => fs.existsSync(at(p)));
    for (const p of spent.filter(busy)) console.log(`để yên vì vừa có lượt build: ${p}`);
    got = drop(spent.filter((p) => !busy(p))) + prune() + (running ? 0 : close());
  }
  for (const [where, bytes] of [...seen].sort((a, b) => b[1] - a[1])) if (bytes > 5e6) console.log(`${(bytes / 1048576).toFixed(0).padStart(6)} MB  ${where}`);
  const free = fs.statfsSync(root);
  console.log(`${dry ? 'Sẽ lấy lại' : 'Đã lấy lại'} ${(got / 2 ** 30).toFixed(1)} GB. Ổ đĩa còn trống ${((free.bavail * free.bsize) / 2 ** 30).toFixed(1)} GB.`);
}
