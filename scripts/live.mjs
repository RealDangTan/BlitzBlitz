// Bản nháp: app thật, dữ liệu riêng, giao diện tự tải lại khi sửa code.
//
//   node scripts/live.mjs            dựng nếu cần, mở app nháp, rồi đợi và dựng lại mỗi khi có file đổi
//   node scripts/live.mjs --no-app   chỉ chạy máy chủ; xem ở http://127.0.0.1:4180/?sample (thêm &phone cho bản điện thoại)
//
// Đổi CSS thì thay ngay, không tải lại. Đổi giao diện thì dựng lại rồi tải lại trang. Đổi core hay shell thì mở lại app.
// Thông số chỉnh trong bảng animation được lưu vào .tools/live/animation.json.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { close, prune } from './clean.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const at = (...p) => path.join(root, ...p);
const PORT = 4180;
const SITE = `http://127.0.0.1:${PORT}`;
const out = at('ui/dist-live');
const exe = at('.tools/live/BlitzBlitz-nhap.exe');
const withApp = !process.argv.includes('--no-app');

const env = { ...process.env };
const PATH = Object.keys(env).find((k) => k.toUpperCase() === 'PATH') ?? 'PATH';
Object.assign(env, {
  RUSTUP_HOME: at('.tools/rustup'), CARGO_HOME: at('.tools/cargo'), RUSTUP_TOOLCHAIN: 'stable-x86_64-pc-windows-msvc',
  TMP: at('.tools/tmp'), TEMP: at('.tools/tmp'),
  [PATH]: [at('.tools/cargo/bin'), at('.tools/bin'), env[PATH]].join(path.delimiter),
});
fs.mkdirSync(env.TMP, { recursive: true });
fs.mkdirSync(at('.tools/live'), { recursive: true });

const say = (text) => console.log(`${new Date().toLocaleTimeString('vi-VN')}  ${text}`);
/** Mỗi lượt rustc ăn khoảng 1,5 GB. Máy đang chật bộ nhớ thì dựng ít thứ cùng lúc, còn hơn hỏng giữa chừng. */
const jobsThatFit = () => String(Math.max(1, Math.min(os.availableParallelism(), Math.floor(os.freemem() / 1.5e9))));
const run = (cmd, args, cwd = root, more = {}) => new Promise((done, fail) => {
  const child = spawn(cmd, args, { cwd, env: { ...env, CARGO_BUILD_JOBS: jobsThatFit(), ...more }, stdio: ['ignore', 'inherit', 'pipe'] });
  let log = '';
  child.stderr.on('data', (d) => { log += d; process.stderr.write(d); });
  child.on('error', fail);
  child.on('exit', (code) => (code === 0 ? done() : fail(new Error(log.match(/^error[\s\S]{0,600}/m)?.[0] ?? `${cmd} dừng với mã ${code}`))));
});

// ---- máy chủ
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8', '.wasm': 'application/wasm', '.woff2': 'font/woff2', '.svg': 'image/svg+xml', '.png': 'image/png' };
const ears = new Set();
let now = { kind: 'ready' };
const tell = (kind, text) => {
  now = { kind, text };
  for (const ear of ears) ear.write(`data: ${JSON.stringify(now)}\n\n`);
};
const server = http.createServer((q, a) => {
  // Chỉ nhận đúng địa chỉ này, để trang web khác không gọi nhờ được.
  if (q.headers.host !== `127.0.0.1:${PORT}`) return a.writeHead(403).end();
  const where = decodeURIComponent(new URL(q.url, SITE).pathname);
  if (where === '/live/events') {
    a.writeHead(200, { 'content-type': 'text/event-stream', 'cache-control': 'no-store' });
    a.write(`data: ${JSON.stringify(now.kind === 'reload' || now.kind === 'css' ? { kind: 'ready' } : now)}\n\n`);
    ears.add(a);
    return q.on('close', () => ears.delete(a));
  }
  if (where === '/live/animation' && q.method === 'POST') {
    if (q.headers.origin !== SITE) return a.writeHead(403).end();
    let body = '';
    q.on('data', (d) => { body += d; if (body.length > 1e6) q.destroy(); });
    return q.on('end', () => {
      try {
        fs.writeFileSync(at('.tools/live/animation.json'), JSON.stringify(JSON.parse(body), null, 2));
        say('đã lưu thông số animation');
        a.writeHead(204).end();
      } catch { a.writeHead(400).end(); }
    });
  }
  const file = where === '/live/panel.js' ? at('scripts/live-panel.js') : path.join(out, where === '/' ? 'index.html' : where);
  if (where !== '/live/panel.js' && !file.startsWith(out + path.sep)) return a.writeHead(403).end();
  fs.readFile(file, (e, data) => {
    if (e) return a.writeHead(404).end();
    const html = file.endsWith('index.html');
    a.writeHead(200, { 'content-type': TYPES[path.extname(file)] ?? 'application/octet-stream', 'cache-control': 'no-store' });
    a.end(html ? String(data).replace('</head>', '<script src="/live/panel.js"></script></head>') : data);
  });
});

// ---- dựng
const assets = () => fs.cpSync(at('ui/app/assets'), out, { recursive: true });
async function ui() {
  await run('cargo', ['build', '-p', 'blitz-ui', '--target', 'wasm32-unknown-unknown', '--features', 'demo'], at('ui'));
  // Dựng ra chỗ khác rồi mới chép vào, để trang đang mở không gặp file dở.
  const temp = at('.tools/live/next');
  await run('wasm-bindgen', ['--target', 'web', '--no-typescript', '--out-dir', temp, '--out-name', 'app', at('ui/target/wasm32-unknown-unknown/debug/blitz-ui.wasm')]);
  fs.mkdirSync(out, { recursive: true });
  fs.cpSync(temp, out, { recursive: true });
  assets();
}
let app = null;
let ending = false;
async function shell() {
  // Bỏ `custom-protocol` là cách Tauri chuyển sang đọc giao diện từ devUrl.
  await run('cargo', ['build', '-p', 'blitz-shell', '--no-default-features'], root, { TAURI_CONFIG: JSON.stringify({ build: { devUrl: SITE } }) });
  await stop();
  fs.copyFileSync(at('target/debug/BlitzBlitz.exe'), exe);
}
function start() {
  const me = spawn(exe, [], { env: { ...env, BLITZ_DATA: at('.tools/live/data'), BLITZ_PORT: process.env.BLITZ_PORT ?? '', BLITZ_WORDS: process.env.BLITZ_WORDS ?? 'net' }, stdio: 'ignore' });
  app = me;
  me.on('exit', () => {
    if (app !== me) return;
    app = null;
    if (!ending) { say('app nháp đã đóng, dừng luôn'); if (!busy) close(); process.exit(0); }
  });
}
const stop = () => new Promise((done) => {
  const old = app;
  app = null;
  if (!old || old.exitCode !== null) return done();
  old.once('exit', () => done());
  old.kill();
});

// ---- canh file
const todo = new Set();
let timer, busy = false;
async function work() {
  if (busy || !todo.size) return;
  busy = true;
  let undone = [];
  const jobs = new Set(todo);
  todo.clear();
  const from = Date.now();
  try {
    if (jobs.has('ui') || jobs.has('shell')) {
      tell('building');
      if (jobs.has('ui')) await ui();
      if (jobs.has('shell') && withApp) { await shell(); start(); }
      tell('reload');
    } else {
      assets();
      tell(jobs.has('page') ? 'reload' : 'css');
    }
    say(`xong sau ${((Date.now() - from) / 1000).toFixed(1)} giây`);
    if (jobs.has('ui') || jobs.has('shell')) prune();
  } catch (e) {
    // Lượt sau phải làm lại cả phần này. Quên thì giao diện mới sẽ nói chuyện với lõi cũ, và thứ vừa lưu bị rơi mất.
    undone = [...jobs];
    tell('broken', String(e.message));
    say('chưa dựng được, app nháp vẫn giữ bản cũ');
  }
  busy = false;
  const more = todo.size > 0;
  for (const job of undone) todo.add(job);
  if (more) work();
}
function changed(area, file) {
  const f = String(file ?? '').replaceAll('\\', '/');
  if (/~$|\.tmp/.test(f)) return;
  if (area === 'panel') { if (f === 'live-panel.js') todo.add('page'); }
  else if (area === 'ui') {
    if (/^(target|dist)/.test(f)) return;
    if (f.startsWith('app/assets/')) todo.add(f.endsWith('.css') ? 'css' : 'page');
    else if (/\.(rs|toml|svg|html)$/.test(f) && !f.includes('/examples/')) todo.add('ui');
  } else if (/\.(rs|toml)$/.test(f)) {
    if (area === 'core') todo.add('ui');
    todo.add('shell');
  }
  clearTimeout(timer);
  timer = setTimeout(work, [...todo].every((t) => t === 'css' || t === 'page') ? 120 : 1200);
}

process.on('SIGINT', async () => { ending = true; await stop(); if (!busy) close(); process.exit(0); });
server.on('error', (e) => { console.error(e.code === 'EADDRINUSE' ? 'Bản nháp đang chạy sẵn rồi.' : e); process.exit(1); });
server.listen(PORT, '127.0.0.1', async () => {
  try {
    busy = true;
    say('đang dựng bản nháp');
    await ui();
    if (withApp) { await shell(); start(); }
    busy = false;
    for (const [area, dir] of [['ui', 'ui'], ['core', 'core/src'], ['shell', 'shell/src'], ['shell', 'store/src'], ['shell', 'files/src'], ['shell', 'sync/src'], ['shell', 'ai/src'], ['panel', 'scripts']]) {
      fs.watch(at(dir), { recursive: true }, (_, f) => changed(area, f));
    }
    say(`sẵn sàng: ${SITE}/?sample`);
  } catch (e) { console.error(String(e.message)); process.exit(1); }
});
