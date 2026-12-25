// Mở `wrangler dev` và tắt trọn cây tiến trình khi xong. Mọi thứ Wrangler ghi ra đều nằm trong `server/.wrangler`.
// Chạy thẳng file này (`npm run dev`) thì có server thật ở cổng 8787, dữ liệu còn nguyên giữa các lần mở.
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, readdirSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

const cache = join(root, ".wrangler");

export async function start({ vars = {}, real } = {}) {
  const state = join(cache, real ? "dev" : `test-${process.pid}-${Date.now()}`);
  const temp = join(cache, "temp");
  mkdirSync(temp, { recursive: true });
  // Windows có thể còn giữ file một lúc sau khi tiến trình tắt, nên dọn dữ liệu của lần chạy trước ở đây.
  for (const name of readdirSync(cache)) if (name.startsWith("test-")) tidy(join(cache, name));
  const port = real?.port ?? (await freePort());
  const child = spawn(
    process.execPath,
    [
      join(root, "node_modules/wrangler/bin/wrangler.js"),
      ...["dev", real ? "src/index.ts" : "test/dev.ts", "--local", "--port", String(port)],
      ...["--ip", real?.host ?? "127.0.0.1"],
      ...["--inspector-port", "0", "--persist-to", state, "--show-interactive-dev-session=false"],
      ...Object.entries(vars).flatMap(([k, v]) => ["--var", `${k}:${v}`]),
    ],
    {
      cwd: root,
      stdio: ["ignore", "pipe", "pipe"],
      env: {
        ...process.env,
        CI: "1",
        WRANGLER_SEND_METRICS: "false",
        WRANGLER_SEND_ERROR_REPORTS: "false",
        CLOUDFLARE_CF_FETCH_ENABLED: "false",
        XDG_CONFIG_HOME: join(cache, "config"),
        WRANGLER_CACHE_DIR: join(cache, "cache"),
        WRANGLER_LOG_PATH: join(cache, "logs"),
        TEMP: temp,
        TMP: temp,
        TMPDIR: temp,
      },
    },
  );
  let log = "";
  child.stdout.on("data", (b) => (log += b));
  child.stderr.on("data", (b) => (log += b));

  const stop = async () => {
    process.off("exit", kill);
    const gone = child.exitCode !== null || new Promise((done) => child.once("exit", done));
    kill();
    await gone;
    if (!real) tidy(state);
  };
  function kill() {
    if (child.exitCode !== null) return;
    if (process.platform === "win32") spawnSync("taskkill", ["/pid", String(child.pid), "/T", "/F"], { stdio: "ignore" });
    else child.kill("SIGTERM");
  }
  process.on("exit", kill);

  for (let i = 0; i < 300; i++) {
    if (child.exitCode !== null) break;
    const up = await fetch(`http://127.0.0.1:${port}/`).then((r) => r.ok, () => false);
    if (up) return { port, stop, child, wakes: () => log.split("PHONG-THUC-DAY").length - 1, log: () => log };
    await new Promise((r) => setTimeout(r, 200));
  }
  await stop();
  throw new Error("wrangler dev không lên:\n" + log);
}

function tidy(dir) {
  try {
    rmSync(dir, { recursive: true, force: true });
  } catch {}
}

function freePort() {
  return new Promise((done, fail) => {
    const s = createServer().once("error", fail);
    s.listen(0, "127.0.0.1", () => {
      const { port } = s.address();
      s.close(() => done(port));
    });
  });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { port, child } = await start({ real: { host: process.env.HOST, port: 8787 } });
  console.log(`Server đang chạy ở localhost:${port}. Bấm Ctrl C để tắt.`);
  for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => process.exit());
  child.once("exit", () => process.exit(1));
}
