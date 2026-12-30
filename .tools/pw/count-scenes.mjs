export const scenes = ({ D, W, P, T, wait, tab }) => {
  const add = (p) => p.locator('input[aria-label="Add task"]');
  const bar = async (p) => { await p.getByLabel('Add task', { exact: true }).first().click(); await wait(400); };
  const date = async (p) => { await bar(p); await p.getByRole('button', { name: 'Ngày', exact: true }).first().click(); await wait(400); };
  const turn = (p, name) => p.getByRole('group', { name: 'Loại ngày' }).getByRole('button', { name, exact: true });
  const pick = (p) => p.getByRole('group', { name: 'Đếm ngày', exact: true });
  const item = (p, name) => p.getByRole('listitem').filter({ hasText: name }).first();
  const view = async (p, name) => { await p.getByLabel(name, { exact: true }).first().click(); await wait(600); };
  const place = async (p, name) => { await p.getByRole('button', { name }).first().click(); await wait(600); };
  const row = async (p, name) => { await pick(p).locator(`[data-set="${name}"]`).click(); await wait(300); };
  return [
    ['bang', 'sample', W, async (p, shot) => { await shot('1'); }],
    ['danhsach', 'sample', D, async (p, shot) => { await view(p, 'List'); await shot('1'); await item(p, 'Đi Đà Lạt').scrollIntoViewIfNeeded(); await wait(300); await shot('2'); }],
    ['lich', 'sample', D, async (p, shot) => { await view(p, 'Calendar'); await shot('thang'); await p.getByRole('button', { name: 'Ngày', exact: true }).first().click(); await wait(500); await shot('ngay'); }],
    ['homnay', 'sample', D, async (p, shot) => { await place(p, /^Hôm nay/); await shot('1'); }],
    ['them', 'sample', D, async (p, shot, must) => {
      await date(p); await shot('ngay');
      await turn(p, 'Đếm ngày').click(); await wait(400); await shot('dem');
      must(await turn(p, 'Đếm ngày').evaluate((e) => e === document.activeElement), 'con trỏ đi theo nút chuyển');
      await p.keyboard.press('ArrowLeft'); await wait(300); must(await turn(p, 'Ngày').getAttribute('aria-pressed') === 'true', 'mũi tên trái về Ngày');
      await p.keyboard.press('ArrowRight'); await wait(300);
      await pick(p).getByRole('button', { name: 'Tết Nguyên đán' }).click(); await wait(300); await shot('tet');
      must(await add(p).inputValue() === 'Tết Nguyên đán', 'dịp điền tên');
      await pick(p).getByRole('button', { name: 'Valentine' }).click(); await wait(300);
      must(await add(p).inputValue() === 'Valentine', 'dịp khác thay tên do dịp trước điền');
      await add(p).fill('Hẹn hò'); await pick(p).getByRole('button', { name: 'Trung thu' }).click(); await wait(300);
      must(await add(p).inputValue() === 'Hẹn hò', 'tên đã gõ thì giữ');
      for (const x of ['look', 'icon', 'units', 'again', 'ahead']) { await row(p, x); await shot(`trang-${x}`); if (x === 'ahead') { await p.getByRole('radio', { name: 'Trước 1 ngày' }).click(); await wait(300); await shot('nhac'); } await p.keyboard.press('Escape'); await wait(300); }
      must(await pick(p).isVisible(), 'Escape ở trang con chỉ về trang chính');
      await shot('cuoi');
      await add(p).focus(); await p.keyboard.press('Enter'); await wait(700); await shot('xong');
      must(await item(p, 'Hẹn hò').isVisible(), 'Enter thêm đếm ngày');
    }],
    ['thap', 'sample', { width: 1100, height: 560 }, async (p, shot) => { await date(p); await turn(p, 'Đếm ngày').click(); await wait(400); await shot('1'); }],
    ['trong', 'sample', D, async (p, shot, must) => {
      await date(p); await turn(p, 'Đếm ngày').click(); await wait(300);
      await p.getByRole('button', { name: 'Đã bao lâu' }).click(); await wait(200); await shot('len');
      await p.getByRole('textbox', { name: 'Năm' }).fill('2020'); await wait(300); await shot('nam');
      await add(p).focus(); await p.keyboard.press('Enter'); await wait(700); await shot('xong');
      must(await item(p, '6 năm').count() + await item(p, 'Đếm ngày').count() > 0, 'tên trống vẫn thêm được');
      await date(p); await turn(p, 'Đếm ngày').click(); await wait(200); await p.keyboard.press('Escape'); await wait(300); await shot('chip');
      await p.getByRole('button', { name: /^Bỏ|^Xóa/ }).first().click(); await wait(300); await shot('bo');
    }],
    ['bang-chi-tiet', 'sample', D, async (p, shot, must) => {
      await item(p, 'Bên nhau').click(); await wait(600); await shot('1');
      const n = p.locator('aside[aria-label="Chi tiết task"]');
      await n.getByTitle('Chỉnh đếm ngày').click(); await wait(400); await shot('2');
      await turn(p, 'Ngày').click(); await wait(400); await shot('3');
      await turn(p, 'Đếm ngày').click(); await wait(400);
      must(/2 năm/.test(await n.textContent()), 'đổi qua đổi lại vẫn còn 2 năm 5 tháng');
    }],
    ['tim', 'sample', D, async (p, shot) => { await p.getByRole('searchbox').or(p.getByPlaceholder(/Tìm/)).first().fill('Tết'); await wait(700); await shot('1'); }],
    ['bantay', 'sample&tablet', T, async (p, shot) => { await shot('1'); await date(p); await turn(p, 'Đếm ngày').click(); await wait(400); await shot('2'); }],
    ['dt', 'sample&phone', P, async (p, shot) => { await shot('1'); await date(p); await shot('ngay'); await turn(p, 'Đếm ngày').click(); await wait(400); await shot('dem'); }],
  ];
};
