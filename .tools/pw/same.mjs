// So app với bản vẽ, từng component, từng giá trị của từng prop.
//   node same.mjs <crate> <Tên> [Tên...] [--props '{"kind":"soft","onClear":"fn"}'] [--steps '[["hover","button"],["click","text=Inbox"],["key","Enter"],["wait",300],["type","input","chữ"]]']
//                 [--one] chỉ so đúng một bộ prop, không tự đổi từng prop   [--w 900 --h 700] [--loose] không bắt lỗi điểm ảnh   [--full] in hết chỗ khác
// Tên có thể là cả một màn trên canvas (Inbox, M-Keo-tha...): app nhận `show=<Màn lớn>` với props {set, phone}, rồi bấm lần lượt theo `press` như bản vẽ.
//   node same.mjs tasks Inbox M-Inbox Keo-tha
// Báo "giống" khi cây DOM (thẻ, thuộc tính, style, chữ) trùng nhau và ảnh lệch dưới 0,1%. Ảnh khác nằm ở .tools/shots/same/.
import { serve, open, ROOT } from './lib.mjs'; import fs from 'fs'; import path from 'path'; import { PNG } from 'pngjs'; import pixelmatch from 'pixelmatch';
const argv = process.argv.slice(2), opts = {}, names = [];
for (let i = 0; i < argv.length; i++) { if (argv[i].startsWith('--')) { const k = argv[i].slice(2); opts[k] = /^(one|loose|full)$/.test(k) ? true : argv[++i]; } else names.push(argv[i]); }
const crate = names.shift(), out = `${ROOT}/.tools/shots/same`; fs.mkdirSync(out, { recursive: true });
const un = (s) => s.replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&');
const srcOf = (n) => fs.readFileSync(`${ROOT}/.tools/design/${n}.dc.html`, 'utf8');
const metaOf = (n) => { const s = srcOf(n), m = s.match(/data-props='([^']*)'/) || s.match(/data-props="([^"]*)"/); return m ? JSON.parse(un(m[1])) : {}; };
// Một màn trên canvas chỉ gọi lại màn lớn với một bộ trạng thái: tính bộ đó ngay ở đây.
const screenOf = (n) => { const s = srcOf(n), m = s.match(/<dc-import name="(\w+Screen)"([^>]*)>/); if (!m) return null; const js = s.match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1]; const C = new Function('class DCLogic { props = {}; state = {}; setState() {} } ' + js + '; return Component')(); const v = new C().renderVals(); return { to: m[1], phone: /phone="\{\{ true \}\}"/.test(m[2]), set: v.set ?? {}, press: v.press ?? [] }; };
const site = await serve(ROOT), browser = await open();
const extra = JSON.parse(opts.props || '{}'), steps = JSON.parse(opts.steps || '[]');
const jobs = [];
for (const n of names) {
  const scr = screenOf(n); if (scr) { jobs.push({ n, scr, tag: 'màn', props: { set: scr.set, phone: scr.phone, ...extra }, meta: metaOf(n) }); continue; }
  const meta = metaOf(n), base = {};
  for (const [k, v] of Object.entries(meta)) if (!k.startsWith('$') && v && v.default !== undefined && v.default !== null) base[k] = v.default;
  Object.assign(base, extra); jobs.push({ n, tag: 'mặc định', props: base, meta });
  if (!opts.one) for (const [k, v] of Object.entries(meta)) {
    if (k.startsWith('$') || !v || k in extra) continue;
    if (v.editor === 'boolean') jobs.push({ n, tag: `${k}=${!base[k]}`, props: { ...base, [k]: !base[k] }, meta });
    else if (v.options && k !== 'icon' && v.options.length <= 40) for (const o of v.options) if (o !== base[k]) jobs.push({ n, tag: `${k}=${o}`, props: { ...base, [k]: o }, meta });
  }
}
// Chạy trong trang: chụp cây DOM thành từng dòng để so.
const snap = () => {
  const skip = /^(data-dc-|data-skip$|data-sc-|class$|href$|on[a-z]+$)/, lines = [];
  const walk = (el, d) => {
    let text = ''; const flush = () => { const t = text.replace(/[ \n\t]+/g, ' ').trim(); if (t) lines.push('  '.repeat(d) + JSON.stringify(t)); text = ''; };
    for (const n of el.childNodes) {
      if (n.nodeType === 3) { text += n.data; continue; }
      if (n.nodeType !== 1 || /^(SCRIPT|STYLE|LINK|TEMPLATE)$/i.test(n.tagName) || n.hasAttribute('data-skip')) continue;
      flush();
      const at = [...n.attributes].filter((a) => !skip.test(a.name) && a.name !== 'style').map((a) => [a.name.toLowerCase(), a.value]);
      if (/^(INPUT|TEXTAREA|SELECT)$/.test(n.tagName)) { const i = at.findIndex(([k]) => k === 'value'); if (i >= 0) at.splice(i, 1); at.push(['value', n.value]); if (n.type === 'checkbox') at.push(['checked', String(n.checked)]); }
      const css = n.style.cssText.trim(); if (css) at.push(['style', css]);
      lines.push('  '.repeat(d) + n.tagName.toLowerCase() + at.sort((a, b) => (a[0] < b[0] ? -1 : 1)).map(([k, v]) => ` ${k}="${v}"`).join(''));
      if (n.tagName === 'TEXTAREA') continue;
      walk(n, d + 1);
    }
    flush();
  };
  const scr = document.querySelector('[data-screen]'); if (scr) { walk(scr.parentElement, 0); return lines; }
  const root = document.querySelector('#dc-root') || document.body, wrap = root.firstElementChild; walk(/^_same/.test(wrap?.dataset.scName || '') ? wrap : root, 0); return lines;
};
// Đồ giả chỉ có trên canvas (link sang màn khác, thanh trạng thái, bàn phím, vạch vuốt) và chỗ chừa cho chúng trong app: bỏ qua cả hai bên.
const hideFake = () => {
  const off = (e) => { if (e) { e.setAttribute('data-skip', ''); e.style.visibility = 'hidden'; } }, scr = document.querySelector('[data-screen]'); if (!scr) return;
  const top = (e) => { while (e && e.parentElement !== scr) e = e.parentElement; return e; };
  document.querySelectorAll('[data-links]').forEach((e) => off(e.closest('.sc-host') || e)); document.querySelectorAll('[data-safe-top],[data-fake-keys]').forEach(off);
  if (scr.hasAttribute('data-phone') && !scr.querySelector('[data-safe-top]')) { off(scr.firstElementChild); off(top(scr.querySelector('[data-keys]'))); off([...scr.children].find((e) => e.tagName === 'SPAN' && /112px/.test(e.style.width))); }
};
const findSrc = srcOf('Links').match(/find\(root, q\) \{[\s\S]*?\n\}(?=\nstate = )/)[0];
const pressAll = (page, list) => page.evaluate(async ([src, list]) => { const o = new Function('return { ' + src + ' }')(), root = document.querySelector('[data-screen]'), bad = [], nap = (ms) => new Promise((r) => setTimeout(r, ms)); await nap(160); for (const full of list) { const right = full.startsWith('right:'), q = right ? full.slice(6) : full; let e = null; for (let i = 0; i < 40 && !(e = o.find(root, q)); i++) await nap(60); if (!e) { bad.push('không thấy chỗ bấm: ' + q); break; } if (right) { const b = e.getBoundingClientRect(); e.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: b.left + b.width * 0.6, clientY: b.top + b.height / 2 })); } else e.click(); await nap(80); } return bad; }, [findSrc, list]);
const still = () => { for (const a of document.getAnimations()) { try { if (a.effect.getComputedTiming().endTime === Infinity) { a.pause(); a.currentTime = 0; } else a.finish(); } catch {} } };
const run = async (page, job, side) => {
  const errs = []; const seen = (m) => { if (m.type() === 'error' && !/favicon|fonts\.g|ERR_/.test(m.text())) errs.push(m.text()); }; page.on('console', seen); const bad = (e) => errs.push(e.message); page.on('pageerror', bad);
  const part = /bz-part\.css/.test(srcOf(job.n));
  if (job.scr && side === 'design') { await page.goto(`http://127.0.0.1:${site.port}/.tools/design/${job.n}.dc.html`); await page.waitForFunction(() => document.querySelector('[data-screen]') && !document.querySelector('.sc-dc-streaming') && !document.querySelector('div[title][style*="height: 60px"]'), null, { timeout: 12000 }).catch(() => errs.push('bản vẽ không chạy')); await page.waitForTimeout(500 + job.scr.press.length * 220); }
  else if (side === 'design') {
    const f = `_same${process.pid}-${job.id}.dc.html`, helmet = srcOf(job.n).match(/<helmet>([\s\S]*?)<\/helmet>/)?.[0] ?? '<helmet></helmet>';
    const js = `{${Object.entries(job.props).map(([k, v]) => `${JSON.stringify(k)}: ${v === 'fn' ? '() => {}' : JSON.stringify(v).replace(/</g, '\\u003c')}`).join(', ')}}`;
    fs.writeFileSync(`${ROOT}/.tools/design/${f}`, `<!doctype html><html><head><meta charset="utf-8"><script src="./support.js"></script>${(srcOf(job.n).match(/<head>([\s\S]*?)<\/head>/)?.[1].match(/<link[^>]*>/g) || []).join('')}</head><body><x-dc>${helmet}<dc-import name="${job.n}" ${Object.keys(job.props).map((k) => `${k.replace(/[A-Z]/g, (c) => '-' + c.toLowerCase())}="{{ ${k} }}"`).join(' ')}></dc-import></x-dc><script type="text/x-dc" data-dc-script data-props='{}'>class Component extends DCLogic { renderVals() { return ${js}; } }</script></body></html>`);
    try { await page.goto(`http://127.0.0.1:${site.port}/.tools/design/${f}`); await page.waitForFunction(() => { const r = document.querySelector('#dc-root'); return r && r.querySelector('.sc-host') && r.querySelector('.sc-host').childElementCount > 0 && !document.querySelector('.sc-dc-streaming'); }, null, { timeout: 9000 }).catch(() => {}); } finally { fs.unlinkSync(`${ROOT}/.tools/design/${f}`); }
  } else {
    await page.goto(`http://127.0.0.1:${site.port}/.tools/show/${crate}/index.html?show=${job.scr ? job.scr.to : job.n}${part ? '&part' : ''}&props=${encodeURIComponent(JSON.stringify(job.props))}`); await page.waitForFunction(() => window.ready, null, { timeout: 15000 }).catch(() => errs.push('trang không chạy')); if (job.scr) errs.push(...await pressAll(page, job.scr.press));
  }
  await page.evaluate(() => document.fonts.ready); await page.waitForTimeout(150);
  for (const [k, x, y] of steps) {
    if (k === 'wait') await page.waitForTimeout(x); else if (k === 'key') await page.keyboard.press(x); else if (k === 'type') await page.locator(x).first().fill(y, { timeout: 3000 });
    else await (x.startsWith('label=') ? page.getByLabel(x.slice(6)) : page.locator(x)).first()[k]({ timeout: 3000 }).catch((e) => errs.push(`${k} ${x}: ${e.message.split('\n')[0]}`));
    await page.waitForTimeout(60);
  }
  if (!steps.some(([k]) => k === 'hover')) await page.mouse.move(0, 0);
  await page.evaluate(hideFake); await page.evaluate(still); await page.waitForTimeout(30);
  const lines = await page.evaluate(snap), shot = PNG.sync.read(await page.screenshot()); page.off('console', seen); page.off('pageerror', bad);
  return { lines, shot, errs };
};
const diff = (a, b) => { const o = []; let i = 0, j = 0; while (i < a.length || j < b.length) { if (a[i] === b[j]) { i++; j++; continue; } let hit = 0; for (let s = 1; s < 60 && !hit; s++) for (let x = 0; x <= s; x++) if (a[i + x] !== undefined && a[i + x] === b[j + s - x]) { for (let q = 0; q < x; q++) o.push('- ' + a[i + q]); for (let q = 0; q < s - x; q++) o.push('+ ' + b[j + q]); i += x; j += s - x; hit = 1; break; } if (!hit) { if (i < a.length) o.push('- ' + a[i++]); if (j < b.length) o.push('+ ' + b[j++]); } } return o; };
jobs.forEach((j, i) => (j.id = i)); let good = 0; const bad = [];
const fonts = fs.readFileSync(`${ROOT}/ui/app/assets/fonts.css`, 'utf8').replaceAll('url(fonts/', `url(http://127.0.0.1:${site.port}/ui/app/assets/fonts/`);
const mk = async () => { const p = await browser.newPage({ deviceScaleFactor: 1 }); await p.route(/fonts\.googleapis\.com/, (r) => r.fulfill({ contentType: 'text/css', body: fonts })); await p.route(/fonts\.gstatic\.com/, (r) => r.abort()); return p; };
const lane = async () => {
  const [A, B] = [await mk(), await mk()];
  for (let j; (j = jobs.shift()); ) {
    const vp = { width: +(opts.w || Math.min(j.meta.$preview?.width || 900, 1440)), height: +(opts.h || Math.min(j.meta.$preview?.height || 600, 900)) };
    await Promise.all([A.setViewportSize(vp), B.setViewportSize(vp)]);
    const [d, a] = await Promise.all([run(A, j, 'design'), run(B, j, 'app')]);
    const D = diff(d.lines, a.lines), px = new PNG(vp), n = pixelmatch(d.shot.data, a.shot.data, px.data, vp.width, vp.height, { threshold: 0.12 }), rate = n / (vp.width * vp.height);
    if (!D.length && (rate < 0.001 || opts.loose) && !a.errs.length) { good++; continue; }
    const f = `${j.n}-${j.tag}`.replace(/[^\w=.-]+/g, '_'); fs.writeFileSync(`${out}/${f}.ban-ve.png`, PNG.sync.write(d.shot)); fs.writeFileSync(`${out}/${f}.app.png`, PNG.sync.write(a.shot)); fs.writeFileSync(`${out}/${f}.khac.png`, PNG.sync.write(px));
    bad.push(`✗ ${j.n} [${j.tag}] ảnh lệch ${(rate * 100).toFixed(2)}% · DOM khác ${D.length} dòng (- bản vẽ, + app) · ${out}/${f}.*.png\n${a.errs.map((e) => '    lỗi app: ' + e.slice(0, 300)).join('\n')}${D.slice(0, opts.full ? 400 : 14).map((l) => '\n    ' + l.slice(0, 420)).join('')}`);
  }
};
await Promise.all(Array.from({ length: Math.min(3, jobs.length) }, lane)); await browser.close(); site.close();
console.log(bad.join('\n')); console.log(`giống ${good}, khác ${bad.length}`); process.exit(bad.length ? 1 : 0);
