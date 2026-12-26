// Máy chủ tĩnh + trình duyệt ẩn, dùng chung cho mọi script chụp màn.
import http from 'http';import fs from 'fs';import path from 'path';
import {chromium} from 'playwright-core';
import {fileURLToPath} from 'url';
export const ROOT=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../..').replaceAll('\\','/');
const TYPES={'.html':'text/html; charset=utf-8','.js':'text/javascript','.css':'text/css','.json':'application/json','.wasm':'application/wasm','.woff2':'font/woff2','.svg':'image/svg+xml','.png':'image/png'};
export function serve(dir,port=0){return new Promise(r=>{const s=http.createServer((q,a)=>{let p=path.join(dir,decodeURIComponent(new URL(q.url,'http://x').pathname));if(!p.startsWith(path.normalize(dir))){a.writeHead(403).end();return}
 if(p.endsWith(path.sep))p+='index.html';fs.readFile(p,(e,b)=>{if(e){a.writeHead(404).end();return}a.writeHead(200,{'content-type':TYPES[path.extname(p)]||'application/octet-stream','cache-control':'no-store'}).end(b)})});s.listen(port,'127.0.0.1',()=>r({port:s.address().port,close:()=>s.close()}))})}
export const open=()=>chromium.launch({channel:'msedge',headless:true,args:process.env.GIAM?['--force-prefers-reduced-motion']:[]});
