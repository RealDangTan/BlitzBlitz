// Tạo file icon app cho Windows và Android từ tranh `ui/parts/src/art/icon-*.svg`. Vẽ thêm hay sửa một icon thì chạy lại:
// node scripts/icons.mjs. Cần Edge trên máy và `npm ci` trong .tools/pw.
//
// Mỗi tranh có đúng hai thẻ <g>, mỗi thẻ một dòng: nền rồi tới hình. Khung là 108 × 108 của Android, trong đó chỉ ô 72 × 72 ở
// giữa chắc chắn được thấy; Windows lấy đúng ô đó và bo góc.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { open } from "../.tools/pw/lib.mjs";

const root = new URL("..", import.meta.url);
const art = new URL("ui/parts/src/art/", root);
const looks = new URL("shell/icons/looks/", root);
const res = new URL("shell/gen/android/app/src/main/res/", root);
const manifest = new URL("shell/gen/android/app/src/main/AndroidManifest.xml", root);

// Icon gốc trên Android đã có sẵn: mipmap/ic_launcher.
const PLAIN = "goc";
const codes = readdirSync(art).flatMap((f) => f.match(/^icon-(.+)\.svg$/)?.[1] ?? []);
for (const dir of [looks, new URL("mipmap-xxxhdpi/", res), new URL("mipmap-anydpi-v26/", res)]) mkdirSync(dir, { recursive: true });

const browser = await open();
const page = await browser.newPage();

/** Vẽ một phần của khung 108 ra ảnh vuông cạnh `size`. `corner` là độ bo góc, tính theo khung. */
async function draw(body, size, type, { from = 0, span = 108, corner = 0 } = {}) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="${from} ${from} ${span} ${span}">${body}</svg>`;
  const url = await page.evaluate(
    async ([svg, size, type, corner]) => {
      const image = new Image();
      image.src = `data:image/svg+xml,${encodeURIComponent(svg)}`;
      await image.decode();
      const canvas = Object.assign(document.createElement("canvas"), { width: size, height: size });
      const pen = canvas.getContext("2d");
      if (corner) {
        pen.beginPath();
        pen.roundRect(0, 0, size, size, corner);
        pen.clip();
      }
      pen.drawImage(image, 0, 0);
      return canvas.toDataURL(type, 1);
    },
    [svg, size, type, (corner * size) / span],
  );
  return Buffer.from(url.split(",")[1], "base64");
}

/** File .ico gồm nhiều ảnh PNG, cỡ nhỏ đứng trước. */
function ico(pictures) {
  const head = Buffer.alloc(6 + 16 * pictures.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(pictures.length, 4);
  let at = head.length;
  pictures.forEach(({ size, png }, i) => {
    const row = 6 + 16 * i;
    head[row] = head[row + 1] = size % 256; // 0 nghĩa là 256
    head.writeUInt16LE(1, row + 4);
    head.writeUInt16LE(32, row + 6);
    head.writeUInt32LE(png.length, row + 8);
    head.writeUInt32LE(at, row + 12);
    at += png.length;
  });
  return Buffer.concat([head, ...pictures.map((p) => p.png)]);
}

const seen = { from: 18, span: 72 };
let total = 0;
const save = (file, data) => {
  total += data.length;
  writeFileSync(file, data);
};
for (const code of codes) {
  const [back, fore] = readFileSync(new URL(`icon-${code}.svg`, art), "utf8").trim().split("\n");
  if (!fore?.startsWith("<g>")) throw new Error(`icon-${code}.svg phải có đúng hai dòng <g>`);
  const pictures = [];
  for (const size of [16, 24, 32, 48, 256]) pictures.push({ size, png: await draw(back + fore, size, "image/png", { ...seen, corner: 23 }) });
  save(new URL(`${code}.ico`, looks), ico(pictures));
  if (code === PLAIN) continue;

  const name = `icon_${code.replaceAll("-", "_")}`;
  const mip = (file) => new URL(`mipmap-xxxhdpi/${name}${file}.webp`, res);
  save(mip("_back"), await draw(back, 432, "image/webp"));
  save(mip("_fore"), await draw(fore, 432, "image/webp"));
  // Android 7 chưa biết ghép hai lớp.
  save(mip(""), await draw(back + fore, 192, "image/webp", { ...seen, corner: 36 }));
  writeFileSync(
    new URL(`mipmap-anydpi-v26/${name}.xml`, res),
    `<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
  <background android:drawable="@mipmap/${name}_back" />
  <foreground android:drawable="@mipmap/${name}_fore" />
</adaptive-icon>
`,
  );
}
await browser.close();

// Mỗi icon là một cửa vào app, và mỗi lúc chỉ một cửa được bật, xem Icons.kt.
const door = (code) => {
  const name = code.replaceAll("-", "_");
  return `        <activity-alias
            android:name=".icon.${name}"
            android:enabled="false"
            android:exported="true"
            android:icon="@mipmap/icon_${name}"
            android:label="@string/main_activity_title"
            android:targetActivity=".AppActivity">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity-alias>
`;
};
const [open_, close] = ["<!-- icon app: scripts/icons.mjs viết đoạn này -->\n", "        <!-- hết icon app -->"];
const text = readFileSync(manifest, "utf8");
const [a, b] = [text.indexOf(open_) + open_.length, text.indexOf(close)];
if (a < open_.length || b < a) throw new Error("AndroidManifest.xml thiếu hai dấu của đoạn icon app");
writeFileSync(manifest, text.slice(0, a) + codes.filter((c) => c !== PLAIN).map(door).join("") + text.slice(b));
console.log(`${codes.length} icon, ${Math.round(total / 1024)} KB`);
