// node ma-xac-thuc.mjs <exe>: widget Mã xác thực trên app thật, dữ liệu riêng, chỉ dùng khóa mẫu công khai của RFC 6238.
import fs from 'node:fs'; import { execFileSync } from 'node:child_process'; import { createHmac } from 'node:crypto';
import { start, wait, until, ok, end, part, call, local, turn, text } from './chung.mjs';
import { ROOT } from '../pw/lib.mjs';
const exe = process.argv[2], data = `${ROOT}/.tools/tmp/ma-xac-thuc`, QR = `${ROOT}/.tools/test-gop/qr-mau.png`;
const ps = (s) => execFileSync('powershell.exe', ['-NoProfile', '-STA', '-Command', s], { encoding: 'utf8' }).trim();
const kho = () => (execFileSync('cmdkey', ['/list'], { encoding: 'latin1' }).match(/otp\/[0-9a-f]{16}/g) ?? []).length;
// Tính mã bằng cách riêng, để so với app.
const ma = (at, algo = 'sha1', key = '1234567890', digits = 6) => { const b = Buffer.alloc(8); b.writeBigUInt64BE(BigInt(Math.floor(at / 30000))); const h = createHmac(algo, key).update(b).digest(), o = h.at(-1) & 15; return String((h.readUInt32BE(o) & 0x7fffffff) % 10 ** digits).padStart(digits, '0'); };
const anh = (f) => ps(`Add-Type -A System.Windows.Forms,System.Drawing; $i=[Drawing.Image]::FromFile('${f.replaceAll('/', '\\')}'); [Windows.Forms.Clipboard]::SetImage($i)`);
const phim = (k) => ps(`Add-Type -A System.Windows.Forms; [Windows.Forms.SendKeys]::SendWait('${k}')`);
let a, m, d;
const mo = async (keep) => { a = await start({ exe, data, port: keep ? 9471 : 9470, keep }); m = a.m; d = await a.page('desk-0'); d.setDefaultTimeout(5000); d.on('pageerror', (e) => a.errs.push(String(e).slice(0, 300))); };
const btn = (n, p = d) => p.getByRole('button', { name: n, exact: typeof n === 'string' }).first(), codes = async () => (await local(m)).codes;
const them = async () => { if (!(await btn('Chọn file ảnh').isVisible().catch(() => false))) await btn('Thêm tài khoản').click(); await until(() => btn('Chọn file ảnh').isVisible()); await wait(500); }; // form tự đặt con trỏ sau 60 ms, gõ trước lúc đó thì Enter rơi vào ô dán ảnh
const khoa = async (key, name = '') => { await them(); const o = d.locator('input[maxlength="4000"]'); await o.fill(key); await d.locator('input[maxlength="60"]').fill(name); await o.press('Enter'); await wait(900); };
const dong = async () => { for (const n of ['Xong', 'Đóng']) if (await btn(n).isVisible().catch(() => false)) await btn(n).click(); await wait(400); };
const xoa = async (ten) => { await btn(`Tùy chọn của ${ten}`).click(); await btn('Xóa').click(); await wait(300); };
setTimeout(() => { ok('chạy hết trong 10 phút', false, 'bài thử bị kẹt'); end(); }, 600000);
const k0 = kho();
await part('Thêm, xem, chép', async () => {
  await mo(false); await turn(m, (l) => { const w = l.widgets.find((x) => x.kind === 'codes'); w.on = true; w.desk = true; w.fold = false; });
  ok('lúc trống có lời mời', await until(async () => /xác thực hai lớp/.test(await text(d))), (await text(d)).slice(0, 200)); await wait(600); await a.shot('ma-trong', d);
  await them(); await a.shot('ma-them', d);
  await khoa('khong phai khoa!!'); ok('khóa sai thì nói rõ', await d.getByRole('alert').isVisible(), await d.getByRole('alert').innerText().catch(() => '')); ok('khóa sai thì không thêm gì', !(await codes()).length);
  await khoa('GEZD GNBV GY3T QOJQ', 'Tu tay'); ok('thêm bằng khóa', (await codes()).length === 1, await text(d)); ok('có lời nhắc cất mã khôi phục', /khôi phục/.test(await text(d))); await a.shot('ma-da-them', d); await dong();
  ok('khóa nằm trong kho của Windows', kho() === k0 + 1, [k0, kho()]); ok('dữ liệu app và giao diện không có khóa', !/GEZDGNBV/i.test(JSON.stringify(await call(m, 'open'))));
  await khoa('otpauth://totp/Khac:b?secret=GEZDGNBVGY3TQOJQ&issuer=Khac'); ok('thêm lại khóa cũ thì báo có sẵn', /đã có sẵn/.test(await text(d)) && (await codes()).length === 1, await text(d)); await dong();
  await khoa('otpauth://totp/Dai:c?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Dai&algorithm=SHA1&digits=8'); ok('thêm bằng link, mã 8 số', (await codes()).length === 2, await codes()); await dong(); await wait(400); await a.shot('ma-danh-sach', d);
  ok('mã che sẵn', /•••/.test(await text(d)));
  // Đừng bấm lúc sắp sang mã mới.
  if (30 - (Date.now() / 1000) % 30 < 8) await wait(9000);
  await btn('Hiện và chép mã của Tu tay').click(); await wait(500); const that = ma(Date.now()), thay = (await text(d)).replace(/\s/g, ''); ok('mã đúng', thay.includes(that), [that, (await text(d)).slice(0, 200)]); ok('báo đã chép', /Đã chép/.test(await text(d))); ok('dán ra đúng mã', ps('Get-Clipboard') === that, ps('Get-Clipboard')); await a.shot('ma-hien', d);
  const cam = ps(`Add-Type -A System.Windows.Forms; ([Windows.Forms.Clipboard]::GetDataObject()).GetFormats() -join '|'`); ok('có dấu không lưu lịch sử clipboard', /ExcludeClipboardContentFromMonitorProcessing|CanIncludeInClipboardHistory/.test(cam), cam);
  await btn('Hiện và chép mã của Dai').click(); await wait(500); const t8 = (await text(d)).replace(/\s/g, ''); ok('mã 8 số đúng, mã trước che lại', t8.includes(ma(Date.now(), 'sha1', '12345678901234567890', 8)) && !t8.includes(that), t8.slice(0, 200));
  ok('hết hạn thì tự che', await until(async () => !/\d{4}\s\d{4}/.test(await text(d)), 33000), (await text(d)).slice(0, 200));
});
await part('Ảnh mã QR', async () => {
  await xoa('Tu tay'); ok('xóa thì hỏi lại', /không tạo được mã/.test(await text(d))); await a.shot('ma-hoi-xoa', d); await btn('Giữ lại').click(); ok('Giữ lại thì còn', (await codes()).length === 2);
  await xoa('Tu tay'); await btn('Xóa hẳn').click(); ok('xóa hẳn: mất trong danh sách và trong kho', await until(async () => (await codes()).length === 1 && kho() === k0 + 1), [await codes(), k0, kho()]);
});
const nay = async () => (await text(d)).replace(/\s+/g, ' ').slice(0, 300), co = () => until(async () => (await codes()).some((c) => c.issuer === 'Vi du' && c.name === 'an'), 8000);
const bo = async () => { await dong(); if ((await codes()).some((c) => c.issuer === 'Vi du')) { await xoa('Vi du'); await btn('Xóa hẳn').click(); await until(async () => (await codes()).length === 1); } };
// Đưa thẳng ảnh vào sự kiện dán của trang: thử phần đọc ảnh, không qua bàn phím hay hộp chọn file.
const dan = (f) => d.evaluate((b64) => { const u = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0)), t = new DataTransfer(); t.items.add(new File([u], 'qr.png', { type: 'image/png' })); document.body.dispatchEvent(new ClipboardEvent('paste', { clipboardData: t, bubbles: true, cancelable: true })); }, fs.readFileSync(f).toString('base64'));
await part('Đọc ảnh mã QR', async () => {
  await them(); await dan(`${ROOT}/.tools/test-gop/qr-khac.png`); ok('mã QR khác loại thì nói rõ', await until(async () => /không phải mã xác thực/.test(await text(d)), 8000), await nay()); await a.shot('ma-qr-khac', d);
  await dan(QR); ok('đọc được ảnh mã QR', await co(), await nay()); await a.shot('ma-qr', d); await bo();
});
await part('Đọc ảnh khi có gõ tên', async () => { await them(); await d.getByPlaceholder('Mã QR thường có sẵn tên').fill('Ten go'); await dan(QR); ok('có gõ tên: đọc được ảnh', await until(async () => (await codes()).length === 2, 8000), [await codes(), await nay()]); const x = (await codes()).find((c) => c.issuer !== 'Dai'); await dong(); if (x) { await xoa(x.issuer || x.name); await btn('Xóa hẳn').click(); await until(async () => (await codes()).length === 1); } });
await part('Chọn file ảnh', async () => {
  await them(); const c = d.waitForEvent('filechooser', { timeout: 5000 }); await btn('Chọn file ảnh').click(); const h = await c; console.log('hộp chọn file mở, nhiều file:', h.isMultiple()); await h.setFiles(QR); console.log('file đã đưa vào:', await h.element().evaluate((e) => [e.files.length, e.files[0]?.size])); ok('thêm bằng file ảnh', await co(), await nay()); await a.shot('ma-file', d); await bo();
});
await part('Ctrl V thật', async () => {
  // Bàn phím thật của Windows: cửa sổ widget ngoài desktop phải nhận được Ctrl V.
  anh(QR); await them(); await wait(900); phim('^v'); ok('Ctrl V ảnh mã QR, widget ghim ngoài desktop', await co(), await nay()); await a.shot('ma-dan', d); await bo();
  // Người dùng hay bấm vào ô dán trước: ô không được mở hộp chọn file che mất chỗ dán.
  await them(); let hop = false; const nghe = () => { hop = true; }; d.on('filechooser', nghe); await btn(/Ctrl \+ V/).click(); await wait(900); d.off('filechooser', nghe); ok('bấm ô dán: không mở hộp chọn file, có nhắc Ctrl V', !hop && /Giờ bấm Ctrl/.test(await text(d)), [hop, await nay()]);
  anh(QR); phim('^v'); ok('Ctrl V sau khi bấm ô dán', await co(), await nay()); await a.shot('ma-dan-o', d); await bo();
  // Con trỏ không nằm trong form nữa thì Ctrl V vẫn phải vào form.
  await them(); await d.evaluate(() => document.activeElement?.blur()); anh(QR); phim('^v'); ok('Ctrl V khi con trỏ ở ngoài form', await co(), await nay()); await bo();
});
await part('Widget nằm trong thanh bên', async () => {
  // Người dùng mở form, sang app khác chụp mã, rồi quay lại dán. Bàn phím, chuột và cửa sổ đều là thật.
  await turn(m, (l) => { const w = l.widgets.find((x) => x.kind === 'codes'); w.desk = false; w.bar = true; }); await wait(600);
  const nha = '[...document.querySelectorAll("button")].filter((b) => /^(Chọn file ảnh|Thêm tài khoản)$/.test(b.getAttribute("aria-label") || b.innerText.trim()))', hien = () => d.evaluate(`${nha}.some((b) => { const r = b.getBoundingClientRect(); return r.width && getComputedStyle(b).visibility === 'visible' && r.right > 0 && r.left < innerWidth; })`);
  const chuot = (x, y) => ps(`Add-Type -A System.Windows.Forms,System.Drawing; [Windows.Forms.Cursor]::Position = New-Object Drawing.Point ${x},${y}`), thanh = async () => { if (!(await hien())) { await giu(null); phim('^%w'); await until(hien, 5000); } await wait(500); return hien(); };
  // Playwright làm document.hasFocus() luôn đúng. Hỏi Windows cửa sổ nào đang ở trước rồi trả lời trang theo đó.
  const truoc = () => String(ps(`Add-Type -Name F -Namespace W -MemberDefinition '[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);'; $q = 0; [W.F]::GetWindowThreadProcessId([W.F]::GetForegroundWindow(), [ref]$q) | Out-Null; (Get-Process -Id $q).ProcessName`) ?? '').trim();
  const giu = (co) => d.evaluate((co) => { if (co === null) delete document.hasFocus; else document.hasFocus = () => co; }, co);
  const so = async () => { ps(`Get-Process notepad -ErrorAction SilentlyContinue | Stop-Process; $p = Start-Process notepad -PassThru; Start-Sleep 2; $w = New-Object -ComObject WScript.Shell; $w.SendKeys('%'); $w.AppActivate($p.Id) | Out-Null; exit 0`); await wait(900); const o = truoc(); console.log('LOG: cửa sổ đang ở trước:', o); await giu(/notepad/i.test(o) ? false : null); };
  const vao = async () => { await btn(/^(Chọn file ảnh|Thêm tài khoản)$/).scrollIntoViewIfNeeded(); await wait(400); const b = await btn(/^(Chọn file ảnh|Thêm tài khoản)$/).boundingBox(); const s = await d.evaluate(() => [screenX, screenY, devicePixelRatio]); chuot(Math.round(s[0] + (b.x + 20) * s[2]), Math.round(s[1] + (b.y + 10) * s[2])); await wait(700); };
  try {
    ok('phím tắt mở thanh', await thanh(), await nay()); await them(); await a.shot('ma-thanh-form', d); await vao();
    ok('đang điền form thì thanh không tự đóng', await (async () => { chuot(900, 500); await wait(1500); return hien(); })()); await vao();
    await so(); chuot(900, 500); ok('sang app khác, chuột rời đi: thanh tự đóng', await until(async () => !(await hien()), 6000), await nay());
    anh(QR); ok('mở lại thanh', await thanh()); console.log('LOG: mở lại thanh, cửa sổ ở trước:', truoc()); ok('form còn đó', await btn('Chọn file ảnh').isVisible()); await wait(600); await a.shot('ma-thanh-lai', d); phim('^v'); ok('mở lại thanh rồi Ctrl V: đọc được', await co(), await nay()); await a.shot('ma-thanh-dan', d); await bo();
    await thanh(); await them(); const c = d.waitForEvent('filechooser', { timeout: 5000 }); await btn('Chọn file ảnh').click(); const h = await c; await so(); chuot(900, 500); await wait(1500); console.log('lúc chọn file thanh còn hiện:', await hien()); await h.setFiles(QR); ok('chọn file ảnh: đọc được', await co(), await nay()); await wait(700);
    ok('chọn xong thanh hiện lại với kết quả', await d.evaluate(() => [...document.querySelectorAll('button')].some((b) => /^(Xong|Đóng)$/.test(b.innerText.trim()) && getComputedStyle(b).visibility === 'visible' && b.getBoundingClientRect().right > 0)), await nay()); await a.shot('ma-thanh-file', d); await bo();
    await thanh(); await them(); ps(`Set-Clipboard 'otpauth://totp/Vi%20du:an?secret=GEZDGNBVGY3TQOJQ&issuer=Vi%20du'`); await d.locator('input[maxlength="4000"]').click(); await wait(300); phim('^v'); await wait(500); await d.locator('input[maxlength="4000"]').press('Enter').catch(() => {}); ok('dán link bằng Ctrl V trong ô chữ', await co(), await nay()); await bo();
  } finally { await giu(null).catch(() => {}); ps('Get-Process notepad -ErrorAction SilentlyContinue | Stop-Process; exit 0'); await dong().catch(() => {}); await turn(m, (l) => { const w = l.widgets.find((x) => x.kind === 'codes'); w.desk = true; w.bar = false; }); await until(() => btn('Thêm tài khoản').isVisible()); }
});
await part('Chép sang điện thoại, mở lại app', async () => {
  const ten = (await codes())[0].issuer || (await codes())[0].name; await btn(`Tùy chọn của ${ten}`).click(); await btn('Chép sang điện thoại').click(); await wait(4000);
  // Máy ảo không có Windows Hello: không được hiện mã QR, và phải nói vì sao.
  ok('chưa qua Windows Hello thì không có mã QR', !(await d.locator('[aria-label^="Mã QR của"]').count())); const n = `${await text(d)} ${await text(m)}`; ok('nói rõ vì sao', /Windows Hello/.test(n), n.slice(-400)); await a.shot('ma-hello', d);
  const truoc = await codes(); await a.done('lần đầu'); await mo(true); ok('mở lại app: còn tài khoản', (await codes()).length === truoc.length && truoc.length > 0, await codes());
  if (30 - (Date.now() / 1000) % 30 < 8) await wait(9000); await until(() => btn('Hiện và chép mã của Dai').isVisible()); await btn('Hiện và chép mã của Dai').click(); await wait(500); ok('mở lại app: mã vẫn đúng', (await text(d)).replace(/\s/g, '').includes(ma(Date.now(), 'sha1', '12345678901234567890', 8)));
  await d.emulateMedia({ colorScheme: 'dark' }); await wait(500); await a.shot('ma-toi', d);
  await turn(m, (l) => { l.widgets.find((x) => x.kind === 'codes').fold = true; }); await wait(600); await a.shot('ma-thu-nho', d); await turn(m, (l) => { l.widgets.find((x) => x.kind === 'codes').fold = false; });
  for (const c of await codes()) await call(m, 'otp_remove', { id: c.id }); ok('dọn hết: kho không sót khóa', kho() === k0, [k0, kho()]); await a.done('lần hai');
});
end();
