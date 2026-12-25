// Tạo tiếng nhắc cho Android từ đúng các nốt của bản máy tính (`short` trong ui/widgets/src/sound.rs).
// Android chỉ phát được file, nên đổi nốt thì chạy lại: node scripts/bells.mjs
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";

const RATE = 22050;
const root = new URL("..", import.meta.url);
const out = new URL("shell/gen/android/app/src/main/res/raw/", root);
const source = readFileSync(new URL("ui/widgets/src/sound.rs", root), "utf8");
const tunes = [...source.matchAll(/^\s*Bell::(\w+) => \((Sine|Triangle), ([\d.]+), &\[(.*)\]\),/gm)];
if (tunes.length !== 3) throw new Error(`Đọc được ${tunes.length} tiếng nhắc trong sound.rs, cần 3`);

mkdirSync(out, { recursive: true });
for (const [, name, shape, loudness, list] of tunes) {
  const loud = Number(loudness);
  const notes = [...list.matchAll(/\(([\d.]+), ([\d.]+), ([\d.]+)\)/g)].map((m) => m.slice(1).map(Number));
  const length = Math.max(...notes.map(([, after, long]) => after + long));
  const wave = new Float64Array(Math.ceil(length * RATE));
  for (const [pitch, after, long] of notes) {
    const from = Math.round(after * RATE);
    for (let i = 0; i < long * RATE && from + i < wave.length; i++) {
      const sine = Math.sin((2 * Math.PI * pitch * i) / RATE);
      const value = shape === "Sine" ? sine : (2 / Math.PI) * Math.asin(sine);
      // Tắt dần theo hàm mũ tới 0.001, như trên trang web.
      wave[from + i] += value * loud * (0.001 / loud) ** (i / (long * RATE));
    }
  }
  const file = Buffer.alloc(44 + wave.length * 2);
  file.write("RIFF", 0);
  file.writeUInt32LE(file.length - 8, 4);
  file.write("WAVEfmt ", 8);
  file.writeUInt32LE(16, 16); // cỡ phần fmt
  file.writeUInt16LE(1, 20); // PCM
  file.writeUInt16LE(1, 22); // một kênh
  file.writeUInt32LE(RATE, 24);
  file.writeUInt32LE(RATE * 2, 28); // byte mỗi giây
  file.writeUInt16LE(2, 32); // byte mỗi mẫu
  file.writeUInt16LE(16, 34); // bit mỗi mẫu
  file.write("data", 36);
  file.writeUInt32LE(wave.length * 2, 40);
  wave.forEach((v, i) => file.writeInt16LE(Math.round(Math.max(-1, Math.min(1, v)) * 32767), 44 + i * 2));
  writeFileSync(new URL(`bell_${name.toLowerCase()}.wav`, out), file);
  console.log(`bell_${name.toLowerCase()}.wav ${(file.length / 1024).toFixed(0)} KB`);
}
