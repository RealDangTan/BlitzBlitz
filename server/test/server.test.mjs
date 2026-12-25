import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import { after, before, test } from "node:test";
import { WebSocket } from "ws";
import { start } from "./dev.mjs";

let server;
before(async () => {
  server = await start({ vars: { SHELF_CAP: 1_000_000, MEDIA_CAP: 2_000_000 } });
});
after(() => server?.stop());

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const newKey = () => randomBytes(32).toString("base64url");
const roomOf = (key) => createHash("sha256").update(key).digest("base64url");
const cellKey = (name) => createHash("sha256").update(name).digest("base64url").slice(0, 22);
const stamp = (ms, device = "pc") => `${String(ms).padStart(13, "0")}-00000-${device}`;
const cell = (name, ms, v = "AAAA") => ({ k: cellKey(name), at: stamp(ms), v });

/** Một máy nói thẳng giao thức, giữ lại mọi gói chưa ai đọc. */
class Device {
  static async join(key, id, extra = {}) {
    const d = await Device.open(key);
    d.say({ t: "hello", v: 1, device: id, me: "", born: "", since: 0, ...extra });
    return d;
  }
  static open(key, room = roomOf(key)) {
    const d = new Device();
    d.inbox = [];
    d.waiting = [];
    d.ws = new WebSocket(`ws://127.0.0.1:${server.port}/v1/room/${room}`, { headers: { Authorization: `Bearer ${key}` } });
    d.ws.on("message", (data, binary) => d.take(binary ? { t: "bytes", data } : JSON.parse(data.toString())));
    d.closed = new Promise((done) => d.ws.on("close", (code) => done(code)));
    return new Promise((done, fail) => {
      d.ws.on("open", () => done(d));
      d.ws.on("unexpected-response", (_, res) => fail(Object.assign(new Error("HTTP"), { status: res.statusCode })));
      d.ws.on("error", fail);
    });
  }
  take(m) {
    const i = this.waiting.findIndex((w) => w.ok(m));
    if (i >= 0) this.waiting.splice(i, 1)[0].done(m);
    else this.inbox.push(m);
  }
  /** Gói kế tiếp thuộc loại `t`, hoặc một trong các loại đó. */
  next(t, ok = () => true, ms = 5000) {
    const fits = (m) => [t].flat().includes(m.t) && ok(m);
    const i = this.inbox.findIndex(fits);
    if (i >= 0) return Promise.resolve(this.inbox.splice(i, 1)[0]);
    return new Promise((done, fail) => {
      const timer = setTimeout(() => fail(new Error(`không thấy gói "${t}"`)), ms);
      this.waiting.push({ ok: fits, done: (m) => (clearTimeout(timer), done(m)) });
    });
  }
  say(m) {
    this.ws.send(typeof m === "string" ? m : JSON.stringify(m));
  }
  async push(...cells) {
    this.say({ t: "push", n: 1, cells });
    await this.next("ack");
  }
}

function part(id, n, parts, total, body) {
  const head = Buffer.alloc(40);
  Buffer.from(id, "base64url").copy(head);
  head.writeUInt16BE(n, 32);
  head.writeUInt16BE(parts, 34);
  head.writeUInt32BE(total, 36);
  return Buffer.concat([head, body]);
}

const refused = (promise, status) => assert.rejects(promise, (e) => e.status === status);

test("a room opens only for the key it was made from", async () => {
  const key = newKey();
  await refused(Device.open(newKey(), roomOf(key)), 401);
  await refused(Device.open("ngan", roomOf(key)), 401);
  (await Device.open(key)).ws.close();
  const plain = await fetch(`http://127.0.0.1:${server.port}/v1/room/${roomOf(key)}`);
  assert.equal(plain.status, 426);
});

test("a server told which rooms to serve turns the others away", async () => {
  const [mine, other] = [newKey(), newKey()];
  const shared = server;
  server = await start({ vars: { ROOMS: roomOf(mine) } });
  try {
    await refused(Device.open(other), 403);
    const d = await Device.join(mine, "a");
    await d.next("welcome");
  } finally {
    await server.stop();
    server = shared;
  }
});

test("the newest stamp wins in any order and a repeated push changes nothing", async () => {
  const key = newKey();
  const [a, b] = [await Device.join(key, "a"), await Device.join(key, "b")];
  await b.next("cells");
  await a.push(cell("title", 200, "bW9p"));
  assert.deepEqual((await b.next("cells")).cells, [cell("title", 200, "bW9p")]);
  await a.push(cell("title", 200, "bW9p"));
  await a.push(cell("title", 100, "Y3U"));
  await a.push(cell("other", 1));
  assert.deepEqual((await b.next("cells")).cells, [cell("other", 1)], "gói cũ và gói lặp không được đẩy đi");

  const late = await Device.join(key, "c");
  const all = await late.next("cells");
  assert.equal(all.cells.length, 2);
  assert.equal(all.cells.find((c) => c.k === cellKey("title")).v, "bW9p");
});

test("a returning device gets only what it missed, unless the room is a different one", async () => {
  const key = newKey();
  const a = await Device.join(key, "a");
  await a.push(cell("one", 1), cell("two", 2));
  const b = await Device.join(key, "b");
  const { born } = await b.next("welcome");
  const { seq } = await b.next("cells");
  b.ws.close();
  await b.closed;
  await a.push(cell("three", 3));
  const again = await Device.join(key, "b", { born, since: seq });
  assert.deepEqual((await again.next("cells")).cells, [cell("three", 3)]);
  const stranger = await Device.join(key, "c", { born: "phongkhac", since: 999 });
  assert.equal((await stranger.next("cells")).cells.length, 3);
});

test("a big room arrives in pages and nothing is pushed until the last one", async () => {
  const key = newKey();
  const a = await Device.join(key, "a");
  for (let i = 0; i < 3; i++) await a.push(...Array.from({ length: 300 }, (_, n) => cell(`c${i * 300 + n}`, 1)));
  const b = await Device.join(key, "b");
  const first = await b.next("cells");
  assert.deepEqual([first.cells.length, first.more], [400, true]);
  await a.push(cell("late", 5));
  const seen = new Set(first.cells.map((c) => c.k));
  for (let page = first; page.more; ) {
    b.say({ t: "pull", since: page.seq });
    page = await b.next("cells");
    page.cells.forEach((c) => seen.add(c.k));
  }
  assert.equal(seen.size, 901);
});

test("live messages reach the others but are not kept", async () => {
  const key = newKey();
  const [a, b] = [await Device.join(key, "a"), await Device.join(key, "b")];
  await b.next("cells");
  a.say({ t: "live", v: "a2Vv" });
  assert.deepEqual(await b.next("live"), { t: "live", from: "a", v: "a2Vv" });
  const c = await Device.join(key, "c");
  assert.equal((await c.next("cells")).cells.length, 0);
});

test("a removed device is cut off and cannot come back", async () => {
  const key = newKey();
  const [a, b] = [await Device.join(key, "a"), await Device.join(key, "b")];
  await a.next("room", (m) => m.devices.length === 2);
  a.say({ t: "remove", device: "b" });
  assert.equal(await b.closed, 4403);
  const left = await a.next("room", (m) => m.devices.length === 1);
  assert.equal(left.devices[0].id, "a");
  assert.equal(await (await Device.join(key, "b")).closed, 4403);
});

test("others see at once when a device drops off", async () => {
  const key = newKey();
  const [a, b] = [await Device.join(key, "a"), await Device.join(key, "b")];
  const both = await a.next("room", (m) => m.devices.length === 2);
  assert.deepEqual(both.devices.map((d) => d.on), [true, true]);
  b.ws.terminate();
  const alone = await a.next("room", (m) => m.devices.some((d) => !d.on));
  assert.deepEqual(alone.devices.map((d) => [d.id, d.on]), [["a", true], ["b", false]]);
});

test("malformed messages, a wrong version and too many devices are turned away", async () => {
  const key = newKey();
  const bad = [
    "{",
    { t: "nope" },
    { t: "push", n: 1, cells: [] },
    { t: "push", n: 1, cells: [{ ...cell("x", 1), at: "9" }] },
    { t: "push", n: 1, cells: [{ ...cell("x", 1), v: "có dấu" }] },
    { t: "push", n: 1, cells: Array.from({ length: 501 }, (_, i) => cell(`x${i}`, 1)) },
    { t: "has", ids: ["ngan"] },
  ];
  for (const m of bad) {
    const d = await Device.join(key, "a");
    d.say(m);
    assert.equal(await d.closed, 4400, JSON.stringify(m).slice(0, 60));
  }
  const early = await Device.open(key);
  early.say({ t: "push", n: 1, cells: [cell("x", 1)] });
  assert.equal(await early.closed, 4400, "chưa chào thì chưa được gửi");
  const future = await Device.open(key);
  future.say({ t: "hello", v: 2 });
  assert.equal(await future.closed, 4426);

  for (const id of "bcdefghij") await (await Device.join(key, id)).next("welcome");
  assert.equal(await (await Device.join(key, "k")).closed, 4409);
});

test("media is kept in parts across shelves until the room is full", async () => {
  const key = newKey();
  const [a, b] = [await Device.join(key, "a"), await Device.join(key, "b")];
  const make = (size) => ({ id: randomBytes(32).toString("base64url"), body: randomBytes(size) });
  const send = async (m) => {
    const step = 600_000;
    const parts = Math.ceil(m.body.length / step);
    for (let i = 0; i < parts; i++) {
      a.ws.send(part(m.id, i, parts, m.body.length, m.body.subarray(i * step, (i + 1) * step)));
      const reply = await a.next(["part", "stored", "full"], (r) => r.id === m.id);
      if (reply.t !== "part") return reply.t;
    }
  };
  const [one, two, three] = [make(900_000), make(700_000), make(700_000)];

  a.say({ t: "has", ids: [one.id, two.id] });
  assert.deepEqual((await a.next("has")).lack, [one.id, two.id]);
  assert.equal(await send(one), "stored");
  assert.equal((await b.next("stored")).id, one.id);
  assert.equal(await send(two), "stored", "sang kệ thứ hai");
  assert.equal(await send(three), "full");
  a.say({ t: "has", ids: [one.id, three.id] });
  assert.deepEqual((await a.next("has")).lack, [three.id]);

  const got = [];
  for (let i = 0; i < 2; i++) {
    b.say({ t: "get", id: one.id, part: i });
    got.push((await b.next("bytes")).data.subarray(40));
  }
  assert.ok(Buffer.concat(got).equals(one.body));
  b.say({ t: "get", id: three.id, part: 0 });
  assert.equal((await b.next("none")).id, three.id);

  a.say({ t: "del", ids: [one.id] });
  assert.equal((await b.next("room", (m) => m.media === 700_000)).cap, 2_000_000);
  assert.equal(await send(three), "stored", "xóa rồi thì có chỗ lại");
});

test("the room sleeps while devices stay connected and wakes knowing them", { timeout: 60_000 }, async () => {
  const key = newKey();
  const [a, b] = [await Device.join(key, "a"), await Device.join(key, "b")];
  await b.next("cells");
  await a.push(cell("before", 1));
  await b.next("cells");
  const before = server.wakes();
  let pongs = 0;
  a.ws.on("pong", () => (pongs += 1));
  for (let i = 0; i < 7; i++) {
    a.ws.ping();
    await sleep(2_000);
  }
  assert.equal(pongs, 7);
  assert.equal(server.wakes(), before, "ping không được đánh thức phòng");
  await a.push(cell("after", 2));
  assert.deepEqual((await b.next("cells")).cells, [cell("after", 2)]);
  assert.equal(server.wakes(), before + 1, "phòng phải ngủ rồi mới thức dậy");
});
