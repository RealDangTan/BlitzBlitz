// Mở app thật với dữ liệu riêng, nối vào bằng cổng gỡ lỗi, rồi tự tắt đúng tiến trình đó.
//   import { app } from './real.mjs'; const a = await app({ exe, keep }); await a.page('main'); ... await a.close();
// Chạy thẳng: node real.mjs [đường dẫn exe]  → mở, chụp mọi cửa sổ, in lỗi console, tắt.
import { spawn } from 'child_process';
import fs from 'fs';
import path from 'path';
import { chromium } from 'playwright-core';
import { ROOT } from './lib.mjs';

const wait = (ms) => new Promise((r) => setTimeout(r, ms));

/** Màn chào đang tiếng Anh thì đổi sang tiếng Việt và đợi trang tải lại. Bản cũ hay máy đã dùng thì không làm gì. */
export async function tiengViet(p) {
  const o = () => p.evaluate(() => ({ lang: document.documentElement.lang, chao: !document.querySelector('nav[aria-label="Main screen"], nav[aria-label="Màn chính"]') && [...document.querySelectorAll('input')].some((e) => e.getClientRects().length) , nut: [...document.querySelectorAll('button')].some((e) => e.innerText.trim() === 'Tiếng Việt'), xong: !!document.querySelector('nav[aria-label="Main screen"], nav[aria-label="Màn chính"]') })).catch(() => ({}));
  let s = {};
  for (const end = Date.now() + 15000; Date.now() < end && !s.chao && !s.xong; await wait(200)) s = await o();
  if (!s.chao || !s.nut) return;
  await p.getByRole('button', { name: 'Tiếng Việt', exact: true }).click();
  for (const end = Date.now() + 15000; Date.now() < end; await wait(200)) { s = await o(); if (s.chao && s.lang === 'vi' && !s.nut) return; }
  throw new Error('màn chào không đổi sang tiếng Việt');
}

export async function app({ exe = `${ROOT}/target/debug/BlitzBlitz.exe`, data = `${ROOT}/.tools/tmp/real-data`, keep = false, port = 9377, args = [] } = {}) {
  if (!keep) fs.rmSync(data, { recursive: true, force: true });
  fs.mkdirSync(data, { recursive: true });
  const said = [];
  const child = spawn(exe, args, { env: { ...process.env, BLITZ_DATA: path.resolve(data), BLITZ_PORT: String(port) }, stdio: ['ignore', 'pipe', 'pipe'] });
  child.stderr.on('data', (d) => said.push(String(d)));
  child.stdout.on('data', (d) => said.push(String(d)));
  let gone = null;
  child.on('exit', (code) => (gone = code ?? 'tắt'));
  let browser;
  for (let i = 0; i < 60 && !browser && gone === null; i++) {
    await wait(500);
    browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`).catch(() => null);
  }
  if (!browser) {
    child.kill();
    throw new Error(`không nối được vào app (thoát: ${gone})\n${said.join('')}`);
  }
  const pages = () => browser.contexts().flatMap((c) => c.pages());
  const label = (p) => p.evaluate(() => window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label ?? null).catch(() => null);
  return {
    child, said, data, pages, label,
    gone: () => gone,
    /** Đợi cửa sổ có nhãn này. Từ 1.5.2 máy sạch mở bằng tiếng Anh, nên bấm "Tiếng Việt" giúp bài thử, trừ khi `viet` là false. */
    async page(name, ms = 20000, viet = true) {
      for (const end = Date.now() + ms; Date.now() < end; await wait(300)) {
        for (const p of pages()) if ((await label(p)) === name) { if (name === 'main' && viet) await tiengViet(p); return p; }
      }
      throw new Error(`không thấy cửa sổ ${name}`);
    },
    async close() {
      await browser.close().catch(() => {});
      if (gone === null) child.kill();
      for (let i = 0; i < 20 && gone === null; i++) await wait(100);
    },
  };
}

if (process.argv[1] && path.basename(process.argv[1]) === 'real.mjs') {
  const a = await app({ exe: process.argv[2] });
  await wait(4000);
  for (const p of a.pages()) {
    const name = (await a.label(p)) ?? 'khac';
    const errors = [];
    p.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
    await p.screenshot({ path: `${ROOT}/.tools/tmp/real-${name}.png` }).catch((e) => console.log(name, e.message));
    const size = await p.evaluate(() => [innerWidth, innerHeight, devicePixelRatio, document.body.innerText.slice(0, 200)]);
    console.log(name, JSON.stringify(size), errors.join('\n'));
  }
  console.log(a.said.join('') || 'app không báo gì');
  await a.close();
  console.log('đã tắt', a.gone());
}
