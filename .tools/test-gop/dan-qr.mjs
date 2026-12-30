// node dan-qr.mjs <exe 1.5.0> <exe mới>: dán ảnh mã QR vào widget Mã xác thực bằng bàn phím thật, so bản cũ với bản mới. Chỉ dùng khóa mẫu.
// Bản cũ hỏng ca nào thì chỉ in ra, để biết bài thử có bắt được lỗi người dùng báo không. Bản mới phải đạt mọi ca.
import { execFileSync } from 'node:child_process';
import { start, wait, until, ok, end, part, call, local, turn, text } from './chung.mjs';
import { ROOT } from '../pw/lib.mjs';
const [cu, moi] = process.argv.slice(2), QR = `${ROOT}/.tools/test-gop/qr-mau.png`.replaceAll('/', '\\');
const ps = (s) => execFileSync('powershell.exe', ['-NoProfile', '-STA', '-Command', `Add-Type -A System.Windows.Forms,System.Drawing; ${s}`], { encoding: 'utf8' }).trim();
const phim = (k) => ps(`[Windows.Forms.SendKeys]::SendWait('${k}')`);
const anh = () => ps(`[Windows.Forms.Clipboard]::SetImage([Drawing.Image]::FromFile('${QR}'))`);
const CA = [
  ['ngay sau khi mở form', async () => anh()],
  ['con trỏ ở ngoài form', async (d) => { anh(); await d.evaluate(() => document.activeElement?.blur()); }],
  ['clipboard có cả ảnh lẫn chữ', async () => ps(`$o = New-Object Windows.Forms.DataObject; $o.SetImage([Drawing.Image]::FromFile('${QR}')); $o.SetText('anh chup man hinh'); [Windows.Forms.Clipboard]::SetDataObject($o, $true)`)],
  ['chép file ảnh từ Explorer', async () => ps(`$f = New-Object Collections.Specialized.StringCollection; $f.Add('${QR}') | Out-Null; [Windows.Forms.Clipboard]::SetFileDropList($f)`)],
  // Để cuối: bản cũ mở hộp chọn file thật của Windows, chặn cả bài, nên ca này chỉ chạy với bản mới.
  ['sau khi bấm vào ô dán', async (d) => { anh(); await d.getByRole('button', { name: /Ctrl \+ V/ }).first().click(); await wait(1500); }],
];
setTimeout(() => { ok('chạy hết trong 8 phút', false, 'bài thử bị kẹt'); end(); }, 480000);
for (const [ban, exe, port] of [['1.5.0', cu, 9480], ['mới', moi, 9482]]) await part(`bản ${ban}`, async () => {
  const a = await start({ exe, data: `${ROOT}/.tools/tmp/dan-qr-${port}`, port, keep: false }), m = a.m, d = await a.page('desk-0'); d.setDefaultTimeout(5000);
  await turn(m, (l) => { const w = l.widgets.find((x) => x.kind === 'codes'); w.on = true; w.desk = true; w.fold = false; });
  const nut = (n) => d.getByRole('button', { name: n }).first(), codes = async () => (await local(m)).codes;
  for (const [ten, soan] of exe === moi ? CA : CA.slice(0, -1)) {
    let r = false, chu = '';
    try {
      if (!(await nut(/Ctrl \+ V/).isVisible().catch(() => false))) await nut('Thêm tài khoản').click(); await until(() => nut(/Ctrl \+ V/).isVisible()); await wait(800);
      await soan(d); await wait(300); phim('^v'); r = !!(await until(async () => (await codes()).length > 0, 8000)); chu = (await text(d)).replace(/\s+/g, ' ').slice(0, 200);
    } catch (e) { chu = String(e).slice(0, 200); }
    if (exe === moi) ok(`dán ${ten}`, r, chu); else console.log(`LOG | bản 1.5.0 dán ${ten}: ${r ? 'được' : 'KHÔNG được'} | ${chu}`);
    await a.shot(`dan-qr-${port}-${CA.findIndex((c) => c[0] === ten)}`, d); if (!r) phim('{ESC}'); await wait(400);
    for (const c of await codes()) await call(m, 'otp_remove', { id: c.id }); for (const n of ['Xong', 'Đóng']) if (await d.getByRole('button', { name: n, exact: true }).first().isVisible().catch(() => false)) await d.getByRole('button', { name: n, exact: true }).first().click().catch(() => {}); await wait(400);
  }
  if (exe === moi) await a.done('bản mới'); else await a.close().catch(() => {});
});
end();
