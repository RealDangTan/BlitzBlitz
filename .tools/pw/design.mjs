// Chụp một màn hoặc component của bản vẽ:  node design.mjs <Tên> [out.png] [--props '{"kind":"soft"}'] [--w 1440 --h 900] [--steps '[["click","text=Inbox"],["hover","label=.."],["wait",300]]'] [--clip]
import {serve,open,ROOT} from './lib.mjs';import fs from 'fs';
const a=process.argv.slice(2);const name=a[0];const opt=k=>{const i=a.indexOf('--'+k);return i<0?undefined:a[i+1]};
const out=a[1]&&!a[1].startsWith('--')?a[1]:`${ROOT}/.tools/shots/design-${name}.png`;
const src=fs.readFileSync(`${ROOT}/.tools/design/${name}.dc.html`,'utf8');
const m=src.match(/data-props='([^']*)'/);const meta=m?JSON.parse(m[1].replace(/&#39;/g,"'").replace(/&quot;/g,'"').replace(/&amp;/g,'&')):{};
const pv=meta.$preview||{};const w=+(opt('w')||pv.width||1440),h=+(opt('h')||pv.height||900);
const s=await serve(`${ROOT}/.tools/design`);const b=await open();const p=await b.newPage({viewport:{width:w,height:h},deviceScaleFactor:1});
p.on('console',m=>{if(m.type()==='error')console.log('[console]',m.text())});p.on('pageerror',e=>console.log('[pageerror]',e.message));
let url=`http://127.0.0.1:${s.port}/${name}.dc.html`;
if(opt('props')){const wrap=`<!doctype html><html><head><meta charset="utf-8"><script src="./support.js"></script><link rel="stylesheet" href="./bz.css"></head><body><x-dc><helmet><link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Baloo+2:wght@700;800&family=Nunito:wght@600;700;800&family=Patrick+Hand&display=swap"><style>body{margin:0}</style></helmet><dc-import name="${name}" ${Object.keys(JSON.parse(opt('props'))).map(k=>`${k}="{{ ${k} }}"`).join(' ')}></dc-import></x-dc><script type="text/x-dc" data-dc-script data-props='{}'>class Component extends DCLogic{renderVals(){return ${opt('props')}}}</script></body></html>`;fs.writeFileSync(`${ROOT}/.tools/design/_t${process.pid}.dc.html`,wrap);url=`http://127.0.0.1:${s.port}/_t${process.pid}.dc.html`}
await p.goto(url);await p.waitForTimeout(+(opt('settle')||1500));await p.evaluate(()=>document.fonts.ready);
for(const [k,x,y] of JSON.parse(opt('steps')||'[]')){if(k==='wait')await p.waitForTimeout(x);else if(k==='type')await p.locator(x).first().fill(y);else if(k==='key')await p.keyboard.press(x);else{const l=x.startsWith('label=')?p.getByLabel(x.slice(6)).first():p.locator(x).first();await l[k]()}await p.waitForTimeout(400)}
await p.screenshot({path:out});if(opt('html'))fs.writeFileSync(opt('html'),await p.evaluate(()=>document.body.innerHTML));
await b.close();s.close();try{fs.unlinkSync(`${ROOT}/.tools/design/_t${process.pid}.dc.html`)}catch{}console.log(out);
