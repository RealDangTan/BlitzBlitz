// Chỉ có trong bản nháp: tự tải lại, và bảng chỉnh animation. Máy chủ `live.mjs` chèn file này vào trang.
(() => {
  const NAV = 'nav[data-nav]';
  const desk = () => document.documentElement.hasAttribute('data-desk');
  const read = (k, d) => { try { return JSON.parse(localStorage.getItem(k)) ?? d; } catch { return d; } };
  const tabs = () => [...document.querySelectorAll(`${NAV} a, ${NAV} button`)];

  // ---- tải lại mà vẫn ở màn cũ
  let tab = null;
  addEventListener('click', (e) => { const i = tabs().findIndex((t) => t.contains(e.target)); if (i >= 0) tab = i; }, true);
  const back = sessionStorage.getItem('live-tab');
  sessionStorage.removeItem('live-tab');
  if (back !== null) {
    const seek = setInterval(() => { const t = tabs()[+back]; if (t) { clearInterval(seek); t.click(); } }, 50);
    setTimeout(() => clearInterval(seek), 8000);
  }
  let status = () => {};
  new EventSource('/live/events').onmessage = (m) => {
    const { kind, text } = JSON.parse(m.data);
    if (kind === 'reload') { if (tab !== null) sessionStorage.setItem('live-tab', tab); return location.reload(); }
    if (kind === 'css') for (const l of document.querySelectorAll('link[rel="stylesheet"]')) { const u = new URL(l.href); u.searchParams.set('v', Date.now()); l.href = u; }
    status(kind, text);
  };

  // ---- chuyển động
  const EASE = { 'Đều': 'linear', 'Mềm': 'ease', 'Vào nhanh, dừng êm': 'cubic-bezier(.16,1,.3,1)', 'Nảy nhẹ': 'cubic-bezier(.3,1.3,.5,1)', 'Nảy nhiều': 'cubic-bezier(.3,1.8,.5,1)' };
  const edits = read('live-edits', {});
  let rate = 1, picked = null;
  const seen = new Map(), done = new WeakSet();
  const label = (el) => (el.closest?.('[aria-label]')?.getAttribute('aria-label') || el.textContent || el.tagName).trim().replace(/\s+/g, ' ').slice(0, 40);
  const push = (value, k) => typeof value !== 'string' ? value : value
    .replace(/(-?[\d.]+)(px|deg)/g, (_, n, u) => `${+(n * k).toFixed(2)}${u}`)
    .replace(/scale([XY]?)\(([^)]*)\)/g, (_, a, v) => `scale${a}(${v.split(',').map((n) => +(1 + (n - 1) * k).toFixed(3)).join(', ')})`);
  const shape = (frames, e) => frames.map(({ computedOffset, ...f }) => {
    const g = { ...f };
    if (e.ease) g.easing = e.ease;
    if (e.power !== 1) for (const p of ['transform', 'translate', 'rotate']) if (g[p] && g[p] !== 'none') g[p] = push(g[p], e.power);
    return g;
  });
  const apply = (a, one) => {
    const e = edits[one.key];
    if (!e) return;
    a.effect.setKeyframes(shape(one.frames, e));
    a.effect.updateTiming({ duration: e.ms, delay: e.wait, ...(e.ease ? { easing: 'linear' } : {}) });
  };
  function meet(a) {
    const el = a.effect?.target;
    if (!el || el.closest?.('#live')) return;
    if (!done.has(a)) {
      done.add(a);
      const t = a.effect.getTiming(), frames = a.effect.getKeyframes();
      if (typeof t.duration !== 'number' || !t.duration) return;
      const ease = t.easing !== 'linear' ? t.easing : frames[0]?.easing ?? 'linear';
      const name = a.animationName ?? (a.id || `đổi ${a.transitionProperty}`);
      const key = `${name}|${Math.round(t.duration)}|${ease}`;
      const one = { key, name, frames, ms: Math.round(t.duration), wait: Math.round(t.delay), ease, timing: t, el, where: label(el) };
      seen.delete(key); seen.set(key, one);
      if (seen.size > 30) seen.delete(seen.keys().next().value);
      apply(a, one);
      list();
    }
    if (a.playbackRate !== rate) a.playbackRate = rate;
  }
  const loop = () => { for (const a of document.getAnimations()) meet(a); requestAnimationFrame(loop); };

  let list = () => {};
  addEventListener('DOMContentLoaded', () => setTimeout(() => {
    if (desk()) return void loop();
    const host = document.createElement('div');
    host.id = 'live';
    host.style.cssText = 'position:fixed;top:8px;left:50%;transform:translateX(-50%);z-index:2147483647';
    for (const k of ['keydown', 'keyup', 'pointerdown', 'pointerup', 'click', 'wheel', 'input']) host.addEventListener(k, (e) => e.stopPropagation());
    const ui = host.attachShadow({ mode: 'open' });
    ui.innerHTML = `<style>
      *{box-sizing:border-box;font:700 13px/1.35 Nunito,'Segoe UI',sans-serif;color:#23284a}
      button,select{min-height:32px;border:2px solid #d5daee;border-radius:10px;background:#fff;padding:4px 10px;cursor:pointer}
      button[aria-pressed=true]{background:#dfe8ff;border-color:#2560f0}
      #tag{display:block;margin:auto;min-height:26px;padding:2px 12px;opacity:.75}#tag:hover{opacity:1}
      #tag[data-kind=building]{background:#fff1bd;opacity:1}#tag[data-kind=broken]{background:#ffdcd6;opacity:1}
      #box{width:372px;margin-top:6px;padding:12px;background:#fff;border:2px solid #d5daee;border-radius:16px;box-shadow:0 8px 28px #23284a33}
      [hidden]{display:none!important}.row{display:flex;gap:6px;flex-wrap:wrap;align-items:center;margin-bottom:10px}
      #list{max-height:170px;overflow:auto;margin-bottom:10px;display:grid;gap:4px}#list button{text-align:left;width:100%}
      small{display:block;font-weight:600;color:#666c8f}label{display:grid;grid-template-columns:76px 1fr 62px;gap:8px;align-items:center;margin-bottom:8px}
      label select{grid-column:2/4}input{width:100%;accent-color:#2560f0}output{text-align:right}pre{white-space:pre-wrap;max-height:160px;overflow:auto;margin:0 0 10px;font:12px Consolas,monospace}
    </style><button id="tag" aria-expanded="false">Bản nháp</button><div id="box" hidden>
      <pre id="why" hidden></pre>
      <div class="row" id="rates">Tốc độ xem</div>
      <small id="hint">Bấm gì đó trong app, chuyển động vừa chạy sẽ hiện ở đây.</small>
      <div id="list"></div>
      <div id="knobs" hidden>
        <label>Dài<input id="ms" type="range" min="40" max="1500" step="10"><output></output></label>
        <label>Đợi trước<input id="wait" type="range" min="0" max="800" step="10"><output></output></label>
        <label>Độ mạnh<input id="power" type="range" min="0" max="3" step="0.1"><output></output></label>
        <label>Kiểu<select id="ease"></select></label>
        <div class="row"><button id="play">Chạy lại</button><button id="undo">Về như cũ</button></div>
      </div>
      <div class="row"><button id="save">Lưu cho Claude</button><button id="clear">Bỏ mọi chỉnh sửa</button></div>
      <small id="note" role="status"></small></div>`;
    document.body.append(host);
    const $ = (id) => ui.getElementById(id);
    const note = (t) => { $('note').textContent = t; };
    const keep = () => localStorage.setItem('live-edits', JSON.stringify(edits));
    const base = (o) => ({ ms: o.ms, wait: o.wait, power: 1, ease: '' });
    // Kéo nút "Bản nháp" để dời bảng khỏi chỗ đang xem.
    let from = null, moved = false;
    const place = ([x, y]) => { host.style.left = `${Math.max(60, Math.min(innerWidth - 60, x))}px`; host.style.top = `${Math.max(0, Math.min(innerHeight - 40, y))}px`; };
    const spot = read('live-spot', null);
    if (spot) place(spot);
    $('tag').onpointerdown = (e) => { const r = host.getBoundingClientRect(); from = [e.clientX, e.clientY, r.left + r.width / 2, r.top]; moved = false; $('tag').setPointerCapture(e.pointerId); };
    $('tag').onpointermove = (e) => {
      if (!from) return;
      const dx = e.clientX - from[0], dy = e.clientY - from[1];
      if (!moved && Math.hypot(dx, dy) < 5) return;
      moved = true;
      const to = [from[2] + dx, from[3] + dy];
      place(to); localStorage.setItem('live-spot', JSON.stringify(to));
    };
    $('tag').onpointerup = $('tag').onpointercancel = () => { from = null; };
    $('tag').onclick = () => {
      if (moved) { moved = false; return; } const show = $('box').hidden; $('box').hidden = !show; $('tag').setAttribute('aria-expanded', show); if (show) list(); };
    status = (kind, text) => {
      $('tag').dataset.kind = kind;
      $('tag').textContent = kind === 'building' ? 'Đang dựng lại...' : kind === 'broken' ? 'Chưa dựng được' : 'Bản nháp';
      $('why').hidden = kind !== 'broken'; $('why').textContent = text ?? '';
    };
    for (const r of [1, 0.5, 0.25, 0.1]) {
      const b = document.createElement('button');
      b.textContent = r === 1 ? 'Thường' : `${r * 100}%`; b.setAttribute('aria-pressed', r === 1);
      b.onclick = () => { rate = r; for (const x of $('rates').children) x.setAttribute('aria-pressed', x === b); };
      $('rates').append(b);
    }
    $('ease').append(new Option('Giữ như cũ', ''), ...Object.entries(EASE).map(([t, v]) => new Option(t, v)));
    const knobs = () => {
      const o = seen.get(picked);
      $('knobs').hidden = !o;
      if (!o) return;
      const e = edits[picked] ?? base(o);
      for (const k of ['ms', 'wait', 'power']) { $(k).value = e[k]; $(k).nextElementSibling.value = k === 'power' ? `x${e[k]}` : `${e[k]} ms`; }
      $('ease').value = e.ease;
    };
    list = () => {
      if ($('box').hidden) return;
      $('hint').hidden = seen.size > 0;
      $('list').replaceChildren(...[...seen.values()].reverse().map((o) => {
        const b = document.createElement('button'), s = document.createElement('small');
        b.textContent = `${edits[o.key] ? '● ' : ''}${o.name}, ${o.ms} ms`; s.textContent = o.where; b.append(s);
        b.setAttribute('aria-pressed', o.key === picked);
        b.onclick = () => { picked = o.key; list(); };
        return b;
      }));
      knobs();
    };
    const play = () => {
      const o = seen.get(picked);
      if (!o) return;
      if (!o.el.isConnected) return note('Món đó không còn trên màn. Làm lại thao tác để xem.');
      const e = edits[picked] ?? base(o);
      const a = o.el.animate(shape(o.frames, e), { ...o.timing, duration: e.ms, delay: e.wait, iterations: Math.min(o.timing.iterations, 3), easing: e.ease ? 'linear' : o.timing.easing });
      done.add(a); note('');
    };
    for (const k of ['ms', 'wait', 'power', 'ease']) $(k).addEventListener(k === 'ease' ? 'change' : 'input', () => {
      const o = seen.get(picked), e = (edits[picked] ??= { ...base(o), name: o.name, where: o.where, was: { ms: o.ms, wait: o.wait, ease: o.ease } });
      e[k] = k === 'ease' ? $(k).value : +$(k).value; keep(); knobs();
    });
    for (const k of ['ms', 'wait', 'power', 'ease']) $(k).addEventListener('change', play);
    $('play').onclick = play;
    $('undo').onclick = () => { delete edits[picked]; keep(); list(); play(); };
    $('clear').onclick = () => { for (const k of Object.keys(edits)) delete edits[k]; keep(); list(); note('Đã về như bản gốc.'); };
    $('save').onclick = () => fetch('/live/animation', { method: 'POST', body: JSON.stringify(edits) })
      .then((r) => note(r.ok ? 'Đã lưu. Nhắn Claude "xem thông số animation" là được.' : 'Chưa lưu được.'), () => note('Chưa lưu được, máy chủ bản nháp đã tắt.'));
    loop();
  }, 0));
})();
