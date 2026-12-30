// Biểu tượng app: Zét trên ô vàng nhạt, đúng như trên màn hình điện thoại trong bản vẽ. Sinh lại: node .tools/pw/icon.mjs
import {open,ROOT} from './lib.mjs';import fs from 'fs';
const raw=fs.readFileSync(ROOT+'/.tools/design/Zet.dc.html','utf8');
const d=raw.match(/<path d="(M29\.5[^"]+)" fill="#e0a800"/)[1];
const zet=`<path d="${d}" fill="#e0a800" transform="translate(0 6)"/><path d="${d}" fill="#ffd21f"/><path d="M38 15h22" stroke="#fff3b8" stroke-width="5" stroke-linecap="round" fill="none"/><ellipse cx="42.5" cy="46" rx="4.6" ry="7.8" fill="#23284a"/><ellipse cx="59.5" cy="46" rx="4.6" ry="7.8" fill="#23284a"/><circle cx="44" cy="43" r="1.7" fill="#fff"/><circle cx="61" cy="43" r="1.7" fill="#fff"/>`;
const tile=(r,k)=>`<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 56 56">${r===null?'':`<rect width="56" height="56" rx="${r}" fill="#fff1bd"/>`}<g transform="translate(28 28) scale(${k}) translate(-49 -52)">${zet}</g></svg>`;
const b=await open();const p=await b.newPage({viewport:{width:1024,height:1024}});
const out=ROOT+'/shell/icons';fs.mkdirSync(out,{recursive:true});
for(const [name,svg] of [['app',tile(18,.44)],['android-fg',tile(null,.3)]]){await p.setContent(`<style>body{margin:0;background:transparent}svg{display:block}</style>${svg}`);fs.writeFileSync(`${out}/${name}.svg`,svg);await p.screenshot({path:`${out}/${name}.png`,omitBackground:true})}
await b.close();
