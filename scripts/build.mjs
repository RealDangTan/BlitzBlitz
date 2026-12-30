// Dựng BlitzBlitz. Mọi thứ sinh ra đều nằm trong thư mục này.
//
//   node scripts/build.mjs ui          giao diện vào ui/dist (bản gọn để phát hành)
//   node scripts/build.mjs ui --fast   như trên, dựng nhanh, dùng khi đang sửa
//   node scripts/build.mjs ui --demo   dựng nhanh vào ui/dist-demo, xem trong trình duyệt với ?sample
//   node scripts/build.mjs exe         file chạy và bộ cài cho Windows, chép vào dist/
//   node scripts/build.mjs apk         file cài cho Android, chép vào dist/
//   node scripts/build.mjs dmg         file cài cho macOS, chép vào dist/. Chỉ chạy được trên máy Mac
//   node scripts/build.mjs linux       AppImage và deb, chép vào dist/. Chỉ chạy được trên Linux
//   exe, apk, dmg và linux nhận thêm --skip-ui: dùng lại giao diện đang có trong ui/dist
//
// Dựng xong thì tự bỏ đệm của lượt đó (scripts/clean.mjs), nên lần sau dựng lại từ đầu, khoảng 7 phút.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { DONE, drop, prune } from './clean.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const at = (...p) => path.join(root, ...p);
const [what = '', ...flags] = process.argv.slice(2);
const windows = process.platform === 'win32';

// Bộ công cụ đặt trong .tools để không đụng tới ổ C và tới Rust sẵn có trên máy.
const env = { ...process.env };
if (fs.existsSync(at('.tools/rustup'))) {
  const PATH = Object.keys(env).find((k) => k.toUpperCase() === 'PATH') ?? 'PATH';
  Object.assign(env, {
    RUSTUP_HOME: at('.tools/rustup'), CARGO_HOME: at('.tools/cargo'), RUSTUP_TOOLCHAIN: 'stable-x86_64-pc-windows-msvc',
    TMP: at('.tools/tmp'), TEMP: at('.tools/tmp'), GRADLE_USER_HOME: at('.tools/gradle'),
    [PATH]: [at('.tools/cargo/bin'), at('.tools/bin'), env[PATH]].join(path.delimiter),
  });
  fs.mkdirSync(env.TMP, { recursive: true });
}

function run(cmd, args, options = {}) {
  console.log(`> ${path.basename(cmd)} ${args.join(' ')}`);
  const out = spawnSync(cmd, args, { cwd: root, env, stdio: 'inherit', ...options });
  if (out.error) throw out.error;
  if (out.status !== 0) process.exit(out.status ?? 1);
}
const node = (pkg, ...args) => run(process.execPath, [at('.tools/node/node_modules', pkg), ...args]);
const tauri = (...args) => run(process.execPath, [at('.tools/node/node_modules/@tauri-apps/cli/tauri.js'), ...args], { cwd: at('shell') });
const mb = (file) => `${(fs.statSync(file).size / 1048576).toFixed(1)} MB`;

function ui(fast) {
  if (flags.includes('--skip-ui')) return;
  const demo = flags.includes('--demo');
  fast ||= demo;
  const profile = fast ? 'debug' : 'release';
  run('cargo', ['build', '-p', 'blitz-ui', '--target', 'wasm32-unknown-unknown', ...(fast ? [] : ['--release']), ...(demo ? ['--features', 'demo'] : [])], { cwd: at('ui') });
  const dist = at(demo ? 'ui/dist-demo' : 'ui/dist');
  fs.rmSync(dist, { recursive: true, force: true });
  fs.mkdirSync(dist, { recursive: true });
  run('wasm-bindgen', ['--target', 'web', '--no-typescript', '--out-dir', dist, '--out-name', 'app', at(`ui/target/wasm32-unknown-unknown/${profile}/blitz-ui.wasm`)]);
  const wasm = path.join(dist, 'app_bg.wasm');
  // Chỉ những tính năng mà WebView2 và WebView Android nào cũng hiểu. `--all-features` sinh ra file mà chúng không mở được.
  const known = ['bulk-memory', 'bulk-memory-opt', 'nontrapping-float-to-int', 'sign-ext', 'mutable-globals', 'reference-types', 'multivalue'];
  if (!fast) node('binaryen/bin/wasm-opt', wasm, '-Os', '--mvp-features', ...known.map((f) => `--enable-${f}`), '-o', wasm);
  fs.cpSync(at('ui/app/assets'), dist, { recursive: true });
  console.log(`giao diện: ${mb(wasm)}`);
}

const ship = (from, name) => {
  fs.mkdirSync(at('dist'), { recursive: true });
  fs.copyFileSync(from, at('dist', name));
  console.log(`dist/${name}  ${mb(from)}`);
};
const newest = (dir, ext) => fs.readdirSync(dir, { recursive: true }).map((f) => path.join(dir, String(f))).filter((f) => f.endsWith(ext)).sort((a, b) => fs.statSync(b).mtimeMs - fs.statSync(a).mtimeMs)[0];

if (what === 'ui') ui(flags.includes('--fast'));
else if (what === 'exe') {
  ui(false);
  tauri('build');
  ship(at('target/release/BlitzBlitz.exe'), 'BlitzBlitz.exe');
  ship(newest(at('target/release/bundle/nsis'), '.exe'), 'BlitzBlitz-cai-dat.exe');
} else if (what === 'apk') {
  const sdk = at('.tools/android');
  const java = [env.JAVA_HOME, at('.tools/jdk')].find((d) => d && fs.existsSync(path.join(d, 'bin', windows ? 'javac.exe' : 'javac')));
  const ndk = fs.existsSync(path.join(sdk, 'ndk')) && newest(path.join(sdk, 'ndk'), 'source.properties');
  if (!java || !ndk) {
    console.error('Chưa có bộ công cụ Android. Đọc docs/android.md, phần "Cài một lần".');
    process.exit(1);
  }
  Object.assign(env, { JAVA_HOME: java, ANDROID_HOME: sdk, NDK_HOME: path.dirname(ndk), ANDROID_USER_HOME: at('.tools/android-home') });
  fs.mkdirSync(env.ANDROID_USER_HOME, { recursive: true });
  ui(false);
  tauri('android', 'build', '--apk', '--target', 'aarch64');
  ship(newest(at('shell/gen/android/app/build/outputs/apk'), '.apk'), 'BlitzBlitz.apk');
} else if (what === 'dmg') {
  ui(false);
  // Một file cho cả chip Apple lẫn Intel.
  tauri('build', '--target', 'universal-apple-darwin');
  ship(newest(at('target/universal-apple-darwin/release/bundle/dmg'), '.dmg'), 'BlitzBlitz.dmg');
} else if (what === 'linux') {
  ui(false);
  tauri('build');
  ship(newest(at('target/release/bundle/appimage'), '.AppImage'), 'BlitzBlitz.AppImage');
  ship(newest(at('target/release/bundle/deb'), '.deb'), 'BlitzBlitz.deb');
} else {
  console.error('Dùng: node scripts/build.mjs ui | exe | apk | dmg | linux');
  process.exit(1);
}

// File cần dùng đã nằm trong dist/ hoặc ui/dist, phần còn lại chỉ là đệm.
const got = prune() + drop(DONE[what] ?? []);
console.log(`đã dọn đệm: ${(got / 2 ** 30).toFixed(1)} GB`);
