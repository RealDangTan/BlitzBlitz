// Mở server thật trên máy này, cho ba máy ảo viết bằng Rust sống qua một ngày, rồi tắt server.
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { start } from "./dev.mjs";

const repo = fileURLToPath(new URL("../..", import.meta.url));
// Dựng trước khi mở server, để server không phải đợi trong lúc biên dịch.
const args = ["test", "-q", "-p", "blitz-sync", "--test", "e2e"];
let code = await cargo([...args, "--no-run"]);
if (code === 0) {
  const server = await start();
  try {
    code = await cargo([...args, "--", "--ignored", "--nocapture"], { BLITZ_SERVER: `127.0.0.1:${server.port}` });
    if (code !== 0) console.error(server.log());
  } finally {
    await server.stop();
  }
}
process.exitCode = code;

function cargo(args, env = {}) {
  return new Promise((done, fail) => {
    const child = spawn("cargo", args, { cwd: repo, stdio: "inherit", env: { ...process.env, ...env } });
    child.once("error", fail).once("exit", (code) => done(code ?? 1));
  });
}
