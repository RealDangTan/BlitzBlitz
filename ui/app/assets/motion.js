// Đường ra và cảnh chuyển của cả app. Ba việc:
//
// 1. Hộp nổi. Leptos gỡ một khối là nó mất ngay, nên chỗ nào cũng chỉ có hiệu ứng lúc mở. Ở đây, khối nào từng mở bằng
//    một hiệu ứng có tên trong OUT thì lúc bị gỡ để lại một bản sao đúng chỗ cũ; bản sao chạy đường ra rồi tự mất.
//    Với phần còn lại của app thì khối đã đóng từ đầu: bản sao không nhận bấm, không nhận con trỏ, không ai tìm ra nó.
// 2. Dòng trong danh sách. Chỗ của dòng mở ra hoặc khép lại, để các dòng dưới trôi theo chứ không nhảy.
// 3. Đổi màn, đổi trang con. `scene` trong kit gọi `blitzScene`; hình dáng của cảnh nằm ở `data-way` trong app.css.
//
// Bật giảm chuyển động, trong máy hay trong Cài đặt, thì cả ba đều đứng yên.

const page = document.documentElement;
const still = matchMedia('(prefers-reduced-motion: reduce)');
const calm = () => still.matches || page.hasAttribute('data-calm');

// ---- 1. Hộp nổi

/** Mở bằng gì thì đóng bằng nấy. Thêm hiệu ứng mở mới trong bz.css thì thêm đường ra của nó vào đây. */
const OUT = {
  'bz-fade': 'bz-fade-out',
  'bz-rise': 'bz-sink',
  'bz-drop': 'bz-lift',
  'bz-up': 'bz-down',
  'bz-page': 'bz-page-out',
  'bz-nav': 'bz-nav-out',
  'bz-slide': 'bz-slide-out',
  'wg-rise': 'bz-sink',
};
const COPY = 'bz-leave';
/** Những dấu mà app dùng để tìm thẻ. Bản sao không được mang, kẻo app tìm trúng nó. */
const MARKS = ['task', 'note', 'sec', 'drop', 'slot', 'scroll', 'pop', 'thing', 'block', 'msg', 'result'].map((name) => `data-${name}`);
/** Một lượt gỡ quá nhiều khối là cả trang đang đổi, không phải một hộp đang đóng. */
const MOST = 12;

const wayOut = (el) => el.style?.display !== 'contents' && OUT[el.style?.animationName.split(',')[0].trim()];
const painted = (el) => !/^(|none|transparent)$/.test(el.style.background);

/**
 * Những thẻ có đường ra trong một khối, kèm tên đường ra. `null` khi khối còn chứa thứ khác, như chữ hay hình không có
 * hiệu ứng: đó là nội dung của trang chứ không phải hộp nổi.
 */
function parts(el) {
  const out = wayOut(el);
  if (out) return [[el, out]];
  if (el.tagName === 'STYLE') return [];
  const found = [];
  for (const kid of el.childNodes) {
    if (kid.nodeType === Node.TEXT_NODE && kid.data.trim()) return null;
    if (kid.nodeType !== Node.ELEMENT_NODE) continue;
    const some = parts(kid);
    if (!some) return null;
    found.push(...some);
  }
  // Khung có nền mà không có hiệu ứng riêng thì mờ đi cùng lúc với thứ bên trong.
  if (found.length) return painted(el) ? [[el, 'bz-fade-out'], ...found] : found;
  return /^(DIV|SPAN|BUTTON)$/.test(el.tagName) && !painted(el) ? found : null;
}

/** Chỗ đang cuộn của từng khung. Thẻ đã gỡ thì không còn đọc được nữa, nên nhớ từ trước. */
const rolled = new WeakMap();
addEventListener('scroll', ({ target }) => {
  if (target.nodeType === Node.ELEMENT_NODE) rolled.set(target, [target.scrollLeft, target.scrollTop]);
}, { capture: true, passive: true });

/** Một khung hình của đoạn phim, vì bản sao của thẻ video không có hình. */
function frameOf(video) {
  const shot = document.createElement('canvas');
  [shot.width, shot.height, shot.style.cssText] = [video.videoWidth, video.videoHeight, video.style.cssText];
  if (shot.width) shot.getContext('2d').drawImage(video, 0, 0);
  return shot;
}

/** `<dialog>` nằm ở lớp trên cùng của trình duyệt. Bản sao là một `<div>` ở cùng lớp đó, để không giành con trỏ. */
function onTop(dialog) {
  const box = document.createElement('div');
  for (const { name, value } of dialog.attributes) if (name !== 'open') box.setAttribute(name, value);
  box.append(...dialog.childNodes);
  box.popover = 'manual';
  dialog.replaceWith(box);
  box.showPopover?.();
}

/** Đặt một bản sao của `el` vào đúng chỗ nó vừa bị gỡ. */
function copy(el, { target, previousSibling: before, nextSibling: after }) {
  const twin = el.cloneNode(true);
  const old = [el, ...el.querySelectorAll('*')];
  const now = [twin, ...twin.querySelectorAll('*')];
  now.forEach((b) => {
    for (const mark of MARKS) b.removeAttribute(mark);
    if (b.getAttribute('role') !== 'switch') b.removeAttribute('role');
    b.classList.remove('hit');
    if (b.tagName === 'IFRAME') b.removeAttribute('src');
    if (b.tagName === 'IMG') b.decoding = 'sync';
  });
  twin.classList.add(COPY);
  twin.inert = true;
  twin.setAttribute('aria-hidden', 'true');
  if (after?.parentNode === target) target.insertBefore(twin, after);
  else if (before?.parentNode === target) before.after(twin);
  else target.append(twin);
  // Bảng ở lớp trên cùng thì bản sao cũng phải lên đó, không thì khung chứa nó cắt mất.
  if (twin.popover) twin.showPopover?.();
  twin.querySelectorAll('dialog').forEach(onTop);
  old.forEach((a, i) => {
    if (rolled.has(a)) [now[i].scrollLeft, now[i].scrollTop] = rolled.get(a);
    if (a.tagName === 'VIDEO' && a !== el) now[i].replaceWith(frameOf(a));
  });
  return twin;
}

/** Bản sao đang chiếm chỗ trong trang thì nhấc nó ra, để phần còn lại về chỗ mới ngay ở bên dưới. */
function lift(twin) {
  const look = getComputedStyle(twin);
  if (!/^(static|relative)$/.test(look.position) || /^(inline|contents|none)$/.test(look.display)) return;
  const from = twin.getBoundingClientRect();
  if (!from.width || !from.height) return;
  const zoom = from.width / twin.offsetWidth || 1;
  const { width, height } = look;
  Object.assign(twin.style, { position: 'absolute', inset: '0 auto auto 0', margin: '0', width, height });
  const to = twin.getBoundingClientRect();
  Object.assign(twin.style, { left: `${(from.left - to.left) / zoom}px`, top: `${(from.top - to.top) / zoom}px` });
}

/** Chạy xong thì bỏ bản sao. Không có gì để chạy thì bỏ ngay. */
const dropAfter = (twin, runs) => Promise.allSettled(runs.map((run) => run.finished)).then(() => twin.remove());

function leave(el, where) {
  const twin = copy(el, where);
  const moving = parts(twin) ?? [];
  lift(twin);
  for (const [part, out] of moving) {
    // Ra nhanh hơn vào: người dùng đã quyết rồi, đừng bắt họ đợi.
    const ms = Math.min(180, Math.max(110, (parseFloat(part.style.animationDuration) || 0.2) * 750));
    part.style.setProperty('animation', `${out} ${ms}ms cubic-bezier(.4, 0, 1, 1) forwards`, 'important');
  }
  dropAfter(twin, twin.getAnimations({ subtree: true }));
}

// ---- 2. Dòng trong danh sách

/** Đổi nhiều hơn chừng này dòng trong một lượt là lọc, tìm hay đổi nơi, không phải thêm hay xong một việc. */
const FEW = 3;
const isRow = (el, parent) => el.matches('[data-task],[data-note]') || (parent.tagName === 'SECTION' && el.getAttribute('role') === 'list');
const nameOf = (el) => el.dataset.task ?? el.dataset.note ?? el;

// Đang kéo hay vừa thả thì không co giãn dòng nào: lúc đó app đang đo chỗ theo con trỏ.
let held = null;
let quiet = 0;
addEventListener('pointerdown', (e) => { held = [e.clientX, e.clientY]; }, true);
for (const name of ['pointerup', 'pointercancel']) {
  addEventListener(name, (e) => {
    if (held && Math.hypot(e.clientX - held[0], e.clientY - held[1]) > 6) quiet = performance.now() + 500;
    held = null;
  }, true);
}
const dragging = () => held !== null || performance.now() < quiet;

/** Dòng nằm trong một danh sách xếp dọc. Việc trên lịch hay bản đồ thì có chỗ đứng riêng, không co giãn được. */
function stacked(el) {
  const list = getComputedStyle(el.parentNode);
  return /^(static|relative)$/.test(getComputedStyle(el).position)
    && (list.display === 'block' || (list.display === 'flex' && list.flexDirection === 'column'));
}

function fold(el, open) {
  const gap = parseFloat(getComputedStyle(el.parentNode).rowGap) || 0;
  const full = { height: `${el.offsetHeight}px`, marginBottom: '0px', opacity: 1, overflow: 'clip' };
  const shut = { height: '0px', marginBottom: `${-gap}px`, opacity: 0, overflow: 'clip' };
  return el.animate(open ? [shut, full] : [full, shut], {
    duration: 170, easing: 'cubic-bezier(.2, .8, .2, 1)', fill: open ? 'none' : 'forwards', id: open ? 'bz-unfold' : 'bz-fold',
  });
}

function turnRows(gone, come) {
  // Cùng một việc vừa mất ở đây vừa hiện ở kia là dời chỗ.
  for (const name of [...gone.keys()]) if (come.delete(name)) gone.delete(name);
  if (gone.size > FEW || come.size > FEW) return;
  for (const [el, where] of gone.values()) {
    const twin = copy(el, where);
    if (stacked(twin)) dropAfter(twin, [fold(twin, false)]);
    else twin.remove();
  }
  for (const el of come.values()) if (stacked(el)) fold(el, true);
}

// ---- Theo dõi trang

let turning = 0;

new MutationObserver((all) => {
  if (turning || calm()) return;
  const [gone, come] = [new Map(), new Map()];
  let [left, slot] = [MOST, false];
  // Đi từ thay đổi cuối về đầu: khối đứng sau có bản sao trước, thì khối đứng trước mới tìm được chỗ của mình.
  for (const where of all.reverse()) {
    const { target, removedNodes, addedNodes } = where;
    if (target.nodeType !== Node.ELEMENT_NODE || !target.isConnected) continue;
    for (const el of removedNodes) {
      if (el.nodeType !== Node.ELEMENT_NODE || el.isConnected || el.classList.contains(COPY)) continue;
      slot ||= el.hasAttribute('data-slot');
      if (isRow(el, target)) gone.set(nameOf(el), [el, where]);
      else if (left > 0 && parts(el)?.length) {
        left -= 1;
        leave(el, where);
      }
    }
    for (const el of addedNodes) {
      if (el.nodeType !== Node.ELEMENT_NODE || !el.isConnected || el.classList.contains(COPY)) continue;
      slot ||= el.hasAttribute('data-slot');
      if (isRow(el, target)) come.set(nameOf(el), el);
    }
  }
  if (!slot && !dragging()) turnRows(gone, come);
}).observe(page, { childList: true, subtree: true });

// ---- 3. Đổi màn, đổi trang con

let turns = 0;
/** Cảnh đang chạy. */
let running = null;

/**
 * Chụp cảnh đang có, gọi `change` để đổi, rồi cho cảnh mới vào thay. `change` luôn chạy đúng một lần. Gọi lồng nhau thì
 * chỉ có một cảnh, của lần gọi ngoài cùng.
 */
globalThis.blitzScene = (way, change) => {
  if (turning || calm() || document.hidden || !document.startViewTransition) return void change();
  const turn = ++turns;
  let done = false;
  const once = () => {
    if (done) return;
    done = true;
    turning += 1;
    try {
      change();
    } finally {
      turning -= 1;
    }
  };
  // Cửa sổ bị che kín thì trình duyệt có thể không vẽ, tức là không chụp. Việc đổi chỗ không được chờ theo.
  const late = setTimeout(once, 300);
  page.dataset.way = way;
  const scene = document.startViewTransition(async () => {
    clearTimeout(late);
    turning += 1;
    try {
      once();
      // Leptos vẽ ở lượt sau, nên đợi trang mới đứng đủ rồi mới chụp.
      await new Promise((go) => setTimeout(go));
      // Hộp vừa đóng đã nằm trong ảnh của cảnh cũ, đừng để bản sao của nó trôi tiếp trên cảnh mới.
      document.querySelectorAll(`.${COPY}`).forEach((twin) => twin.remove());
    } finally {
      turning -= 1;
    }
  });
  running = scene;
  scene.ready.catch(() => {});
  scene.finished.catch(() => {}).then(() => {
    if (running === scene) running = null;
    if (turn === turns) delete page.dataset.way;
  });
};

// ---- Bấm trong lúc cảnh đang chạy

// Trang đang được chụp thì trình duyệt không tìm ra nút dưới con trỏ, mọi cú bấm rơi vào thẻ html. Nên cú bấm nào tới lúc
// đó thì dừng cảnh ngay, giữ cú bấm lại, đợi trang mới đứng yên rồi mới chuyển nó tới đúng thẻ. Cú gốc luôn bị chặn, để
// không nút nào chạy hai lần. Nhiều cú liền nhau thì chuyển lần lượt, đúng thứ tự đã bấm.

const SEAT = 'a[href],button,input,select,textarea,[tabindex],[contenteditable]';
let queue = Promise.resolve();
let waiting = 0;
/** Cú bấm đang giữ mà người dùng chưa bấm xong. */
let press = null;

const under = (e) => document.elementFromPoint(e.clientX, e.clientY) ?? page;
const send = (to, Kind, type, e) => to.dispatchEvent(new Kind(type, e));

/** Đợi tới khi không còn cảnh nào, kể cả cảnh do cú bấm trước vừa gọi. */
async function settled() {
  do {
    while (running) {
      running.skipTransition();
      await running.finished.catch(() => {});
    }
    await new Promise(requestAnimationFrame);
  } while (running);
}

async function pass(one) {
  await settled();
  const hit = under(one.down);
  const early = one.up;
  send(hit, PointerEvent, 'pointerdown', one.down);
  if (send(hit, MouseEvent, 'mousedown', one.down)) {
    const seat = hit.closest(SEAT);
    if (seat) seat.focus({ preventScroll: true });
    else document.activeElement?.blur();
  }
  // Đã nhấc tay từ trước thì báo lại, kẻo thẻ vừa nhận tưởng còn đang giữ. Chưa nhấc thì sự kiện thật sẽ tự tới.
  if (early) send(hit, PointerEvent, early.type, early);
  await one.over;
  if (!one.click) return;
  // Như trình duyệt: nhấn một chỗ, nhả một chỗ thì `click` về thẻ chung gần nhất.
  const end = under(one.click);
  let to = hit;
  while (to && !to.contains(end)) to = to.parentElement;
  if (to?.isConnected && !to.closest(':disabled')) send(to, MouseEvent, 'click', one.click);
}

addEventListener('pointerdown', (e) => {
  if (!e.isTrusted || !e.isPrimary) return;
  press = null;
  if (!running && !waiting) return;
  running?.skipTransition();
  // Nút phải thì chỉ cần dừng cảnh: menu mở lúc nhả, khi đó trình duyệt đã tìm được đúng thẻ.
  if (e.button !== 0) return;
  e.stopImmediatePropagation();
  const one = { down: e, up: null, click: null };
  one.over = new Promise((go) => {
    one.end = () => {
      if (press === one) press = null;
      go();
    };
  });
  press = one;
  waiting += 1;
  queue = queue.then(() => pass(one)).catch(console.error).finally(() => { waiting -= 1; });
}, true);

addEventListener('mousedown', (e) => {
  if (!e.isTrusted || !press) return;
  e.preventDefault();
  e.stopImmediatePropagation();
}, true);

for (const name of ['pointerup', 'pointercancel']) {
  addEventListener(name, (e) => {
    const one = press;
    if (!e.isTrusted || !one || e.pointerId !== one.down.pointerId) return;
    one.up = e;
    // `click` tới ngay sau khi nhấc tay. Không tới thì đó là một cú kéo hay cuộn.
    if (name === 'pointerup') setTimeout(one.end, 80);
    else one.end();
  }, true);
}

addEventListener('click', (e) => {
  // `detail` bằng 0 là bấm bằng bàn phím.
  if (!e.isTrusted || !press || !e.detail) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  press.click = e;
  press.end();
}, true);
