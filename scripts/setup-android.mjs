// Cài một lần bộ công cụ để tạo file APK, tất cả vào .tools/ trong thư mục này (khoảng 6 GB sau khi giải nén).
//   node scripts/setup-android.mjs
//
// Bộ công cụ của Google có điều khoản riêng. Script chỉ tải sau khi chính người dùng gõ đồng ý, và để công cụ của
// Google tự hỏi từng giấy phép.
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import readline from 'node:readline/promises';
import { Readable } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import { fileURLToPath } from 'node:url';

const tools = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../.tools');
const at = (...p) => path.join(tools, ...p);
const JDK = { url: 'https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.13.1%2B2/OpenJDK21U-jdk_x64_windows_hotspot_21.0.13.1_2.zip', sha256: 'bbebea1469996b276683c9299c227b294f85c847039c82633218186a4ad4fbf2' };
const SDK = { url: 'https://dl.google.com/android/repository/commandlinetools-win-13114758_latest.zip' };
const PARTS = ['platform-tools', 'platforms;android-37.0', 'build-tools;36.0.0', 'ndk;29.0.14206865'];

const ask = readline.createInterface({ input: process.stdin, output: process.stdout });
console.log(`
Sắp tải về ${tools}:
  - JDK 21 của Eclipse Temurin (mã nguồn mở), khoảng 196 MB
  - Android SDK và NDK của Google, khoảng 1,5 GB
Điều khoản của Google: https://developer.android.com/studio/terms
`);
const answer = await ask.question('Bạn đã đọc và đồng ý thì gõ: dong y\n> ');
ask.close();
if (!/^(dong y|đồng ý)$/i.test(answer.trim())) {
  console.log('Chưa tải gì cả.');
  process.exit(0);
}

async function get({ url, sha256 }, to) {
  const zip = at('tmp', path.basename(decodeURIComponent(new URL(url).pathname)));
  fs.mkdirSync(at('tmp'), { recursive: true });
  console.log(`Đang tải ${path.basename(zip)}...`);
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`${url} trả về ${answer.status}`);
  await pipeline(Readable.fromWeb(answer.body), fs.createWriteStream(zip));
  if (sha256) {
    const hash = crypto.createHash('sha256').update(fs.readFileSync(zip)).digest('hex');
    if (hash !== sha256) throw new Error(`${path.basename(zip)} tải về không đúng, thử chạy lại nhé.`);
  }
  // Giải nén ra chỗ tạm rồi mới đổi tên, để đứt giữa chừng thì lần sau làm lại được.
  const box = `${to}.dang-giai-nen`;
  fs.rmSync(box, { recursive: true, force: true });
  fs.mkdirSync(box, { recursive: true });
  run('tar', ['-xf', zip, '-C', box]);
  const [only] = fs.readdirSync(box);
  fs.mkdirSync(path.dirname(to), { recursive: true });
  fs.renameSync(path.join(box, only), to);
  fs.rmSync(box, { recursive: true });
  fs.rmSync(zip);
}

function run(cmd, args, env = {}, shell = false) {
  const out = spawnSync(cmd, args, { stdio: 'inherit', shell, env: { ...process.env, ...env } });
  if (out.status !== 0) throw new Error(`${path.basename(cmd)} dừng giữa chừng.`);
}

try {
  if (!fs.existsSync(at('jdk/bin/javac.exe'))) await get(JDK, at('jdk'));
  const manager = at('android/cmdline-tools/latest/bin/sdkmanager.bat');
  if (!fs.existsSync(manager)) await get(SDK, at('android/cmdline-tools/latest'));
  // Google hỏi từng giấy phép, bạn tự trả lời y hoặc N.
  run(`"${manager}"`, [`"--sdk_root=${at('android')}"`, ...PARTS.map((p) => `"${p}"`)], { JAVA_HOME: at('jdk') }, true);
  run(at('cargo/bin/rustup.exe'), ['target', 'add', 'aarch64-linux-android'], { RUSTUP_HOME: at('rustup'), CARGO_HOME: at('cargo'), RUSTUP_TOOLCHAIN: 'stable-x86_64-pc-windows-msvc' });
  console.log('\nXong. Tạo APK bằng: node scripts/build.mjs apk');
} catch (e) {
  console.error(`\n${e.message}\nChạy lại lệnh này để làm tiếp phần còn thiếu.`);
  process.exit(1);
}
