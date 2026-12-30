// Ghép ảnh bản vẽ | app | khác: node sbs.mjs <tiền tố ảnh trong .tools/shots/same> [out.png]
import fs from 'fs'; import { PNG } from 'pngjs';
const p = process.argv[2], im = ['ban-ve', 'app', 'khac'].map((k) => PNG.sync.read(fs.readFileSync(`${p}.${k}.png`)));
const w = im[0].width, h = im[0].height, o = new PNG({ width: w * 3 + 20, height: h }); o.data.fill(80);
im.forEach((g, i) => PNG.bitblt(g, o, 0, 0, w, h, i * (w + 10), 0)); fs.writeFileSync(process.argv[3] || p + '.png', PNG.sync.write(o)); console.log(process.argv[3] || p + '.png');
