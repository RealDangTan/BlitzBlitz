// Ký bản phát hành, để app đang cài trên máy người dùng tự cập nhật được. Chạy sau khi dist/ đã có đủ file của bản mới.
//
//   node scripts/release.mjs --vi "Câu một" --en "Line one" [--vi "Câu hai" --en "Line two"]
//                                 soát file trong dist/ rồi viết dist/ban-moi.json. Mỗi cặp là một dòng "có gì mới" trên thẻ báo
//   node scripts/release.mjs key  tạo khóa ký, chỉ chạy một lần trong đời app
//
// Đưa ban-moi.json lên Release cùng lúc với các file kia. App chỉ tin file này khi chữ ký khớp với `KEY` trong
// ai/src/update.rs, và chỉ cài file đúng băm ghi trong đó. Vì sao làm vậy: docs/adr/0009-tu-cap-nhat-qua-github.md.
//
// Khóa nằm ở .tools/khoa-cap-nhat.pem, git không giữ. Đừng đưa nó lên mạng. Mất nó thì app đã cài không tự cập nhật được nữa.
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const at = (...p) => path.join(root, ...p);
const SECRET = at('.tools/khoa-cap-nhat.pem');
const stop = (why) => { console.error(why); process.exit(1); };

/** 32 byte của khóa công khai, như app giữ. */
const open = (secret) => crypto.createPublicKey(secret).export({ type: 'spki', format: 'der' }).subarray(-32).toString('base64');

if (process.argv[2] === 'key') {
  if (fs.existsSync(SECRET)) stop('Khóa đã có rồi. Đổi khóa thì mọi app đã cài không tự cập nhật được nữa.');
  const { privateKey } = crypto.generateKeyPairSync('ed25519');
  fs.writeFileSync(SECRET, privateKey.export({ type: 'pkcs8', format: 'pem' }), { flag: 'wx', mode: 0o600 });
  console.log(`KEY = ${open(privateKey)}\nDán dòng trên vào ai/src/update.rs, rồi chép ${path.relative(root, SECRET)} ra một chỗ ngoài PC này.`);
  process.exit();
}

const says = { vi: [], en: [] };
for (let i = 2; i < process.argv.length; i += 2) {
  const [flag, text] = [process.argv[i], process.argv[i + 1]?.trim()];
  if (!['--vi', '--en'].includes(flag) || !text) stop('Dùng: node scripts/release.mjs --vi "Câu tiếng Việt" --en "English line" [...]');
  says[flag.slice(2)].push(text);
}
if (!says.vi.length || says.vi.length !== says.en.length) stop('Cần ít nhất một dòng "có gì mới", và câu Việt nào cũng phải có câu Anh đi kèm.');
if (!fs.existsSync(SECRET)) stop('Máy này không có khóa ký (.tools/khoa-cap-nhat.pem). Chép nó từ chỗ đã cất về.');

const version = JSON.parse(fs.readFileSync(at('shell/tauri.conf.json'), 'utf8')).version;
if (!/^\d+\.\d+\.\d+$/.test(version)) stop(`Số bản phải có dạng 1.2.3, đang là ${version}.`);

function ask(cmd, ...args) {
  const out = spawnSync(cmd, args, { encoding: 'utf8', env: { ...process.env, JAVA_TOOL_OPTIONS: '' } });
  if (out.error || out.status !== 0) stop(`${path.basename(cmd)} báo lỗi: ${out.error?.message ?? out.stderr}`);
  return out.stdout;
}
const tool = (name) => at('.tools/android/build-tools/36.0.0', name);
const java = (name) => at('.tools/jdk/bin', process.platform === 'win32' ? `${name}.exe` : name);
const digest = (text, mark) => text.match(mark)?.[1].replaceAll(':', '').toLowerCase();

/** Số bản mà bộ cài tự khai. Windows ghi phần này bằng UTF-16. */
function versionOfExe(bytes) {
  const said = bytes.toString('latin1').match(/F\0i\0l\0e\0V\0e\0r\0s\0i\0o\0n\0[\0]+((?:[\d.]\0)+)/)?.[1];
  return said?.replaceAll('\0', '');
}

/** File cũ còn sót trong dist/ thì app cứ mời cập nhật mãi mà không lên bản. APK ký khóa khác thì Android không cho cài đè. */
const CHECKS = {
  windows: (file) => {
    const its = versionOfExe(fs.readFileSync(file));
    if (its !== version) stop(`${path.basename(file)} là bản ${its}, còn đang phát hành ${version}.`);
  },
  android: (file) => {
    const its = ask(tool('aapt2.exe'), 'dump', 'badging', file).match(/versionName='([^']+)'/)?.[1];
    if (its !== version) stop(`${path.basename(file)} là bản ${its}, còn đang phát hành ${version}.`);
    const signed = digest(ask(java('java'), '-jar', tool('lib/apksigner.jar'), 'verify', '--print-certs', file), /certificate SHA-256 digest: ([0-9a-f]+)/);
    const kept = digest(ask(java('keytool'), '-J-Duser.language=en', '-list', '-v', '-keystore', at('.tools/android-home/debug.keystore'), '-storepass', 'android'), /SHA256: ([0-9A-F:]+)/);
    if (!signed || signed !== kept) stop(`${path.basename(file)} chưa ký bằng khóa trên PC này, xem docs/android.md.`);
  },
};

const files = {};
for (const [system, name] of [['windows', 'BlitzBlitz-cai-dat.exe'], ['android', 'BlitzBlitz.apk']]) {
  const file = at('dist', name);
  if (!fs.existsSync(file)) stop(`Thiếu dist/${name}.`);
  CHECKS[system](file);
  const bytes = fs.readFileSync(file);
  files[system] = { name, bytes: bytes.length, sha256: crypto.createHash('sha256').update(bytes).digest('hex') };
}

const secret = crypto.createPrivateKey(fs.readFileSync(SECRET));
const pinned = fs.readFileSync(at('ai/src/update.rs'), 'utf8').match(/const KEY: &str = "([^"]+)"/)?.[1];
if (open(secret) !== pinned) stop('Khóa trên máy này không khớp với KEY trong ai/src/update.rs, nên app sẽ không nhận bản này.');

const notes = says.vi.map((vi, i) => ({ vi, en: says.en[i] }));
const signed = JSON.stringify({ version, notes, files });
const sig = crypto.sign(null, Buffer.from(signed), secret).toString('base64');
fs.writeFileSync(at('dist/ban-moi.json'), JSON.stringify({ signed, sig }));
console.log(`dist/ban-moi.json cho bản ${version}, ${notes.length} dòng "có gì mới".
Đưa lên cùng lúc: gh release create v${version} dist/BlitzBlitz-cai-dat.exe dist/BlitzBlitz.exe dist/BlitzBlitz.apk dist/ban-moi.json`);
