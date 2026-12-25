import { DurableObject } from "cloudflare:workers";
import * as limits from "./limits";
import type { Env } from "./limits";
import { Close, read, readPart, writePart } from "./wire";
import type { Cell, DeviceRow, FromDevice, FromServer, Part } from "./wire";

/** Thứ đi theo từng kết nối, còn nguyên khi object ngủ rồi thức dậy. */
interface Seat {
  device: string;
  /** Đã nhận đủ phần cũ, nên được đẩy ngay các thay đổi mới. */
  live: boolean;
}

type MediaRow = { shelf: number; parts: number; bytes: number; done: number };

/**
 * Dữ liệu chung của các máy: giá trị mới nhất của từng ô, danh sách máy và mục lục ảnh.
 *
 * Không dùng hẹn giờ hay báo thức ở bất cứ đâu, vì chúng giữ object thức và ăn vào mức miễn phí.
 */
export class Room extends DurableObject<Env> {
  private sql = this.ctx.storage.sql;

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    this.sql.exec(`
      CREATE TABLE IF NOT EXISTS cells (seq INTEGER PRIMARY KEY, k TEXT NOT NULL UNIQUE, at TEXT NOT NULL, v TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS devices (id TEXT PRIMARY KEY, me TEXT NOT NULL, seen INTEGER NOT NULL, removed INTEGER NOT NULL DEFAULT 0);
      CREATE TABLE IF NOT EXISTS media (id TEXT PRIMARY KEY, shelf INTEGER NOT NULL, parts INTEGER NOT NULL, bytes INTEGER NOT NULL, done INTEGER NOT NULL DEFAULT 0);
      CREATE TABLE IF NOT EXISTS shelves (n INTEGER PRIMARY KEY, bytes INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS room (born TEXT NOT NULL);
    `);
  }

  async fetch(): Promise<Response> {
    if (this.ctx.getWebSockets().length >= limits.MAX_SOCKETS) return new Response("Quá nhiều kết nối.\n", { status: 429 });
    const pair = new WebSocketPair();
    this.ctx.acceptWebSocket(pair[1]);
    return new Response(null, { status: 101, webSocket: pair[0] });
  }

  async webSocketMessage(ws: WebSocket, data: string | ArrayBuffer): Promise<void> {
    try {
      const seat = ws.deserializeAttachment() as Seat | null;
      if (typeof data !== "string") {
        const part = seat && readPart(data);
        if (part) await this.put(ws, part);
        else ws.close(Close.bad, "gói ảnh sai định dạng");
        return;
      }
      const m = data.length <= limits.MAX_TEXT ? read(data) : null;
      if (m?.t === "hello") this.hello(ws, m);
      else if (m && seat) await this.handle(ws, seat, m);
      else ws.close(Close.bad, "gói tin sai định dạng");
    } catch (e) {
      // Hết chỗ thì máy phải nói cho người dùng; các lỗi khác (hết mức trong ngày) thì máy tự thử lại sau.
      if (String(e).includes("SQLITE_FULL")) ws.close(Close.full, "hết chỗ");
      else ws.close(1011, "lỗi máy chủ");
    }
  }

  async webSocketClose(ws: WebSocket): Promise<void> {
    this.left(ws);
    ws.close();
  }

  async webSocketError(ws: WebSocket): Promise<void> {
    this.left(ws);
  }

  private hello(ws: WebSocket, m: Extract<FromDevice, { t: "hello" }>): void {
    if (m.v !== limits.VERSION) return ws.close(Close.version, "khác phiên bản");
    const known = this.sql.exec<{ removed: number }>("SELECT removed FROM devices WHERE id = ?", m.device).toArray()[0];
    if (known?.removed) return ws.close(Close.removed, "máy đã bị gỡ");
    if (!known) {
      const { n } = this.sql.exec<{ n: number }>("SELECT COUNT(*) AS n FROM devices WHERE removed = 0").one();
      if (n >= limits.MAX_DEVICES) return ws.close(Close.crowded, "đủ máy");
    }
    for (const [old, seat] of this.seats()) {
      if (old !== ws && seat.device === m.device) old.close(Close.replaced, "máy này vừa nối lại");
    }
    this.sql.exec(
      "INSERT INTO devices (id, me, seen) VALUES (?, ?, ?) ON CONFLICT (id) DO UPDATE SET me = excluded.me, seen = excluded.seen",
      m.device,
      m.me,
      Date.now(),
    );
    ws.serializeAttachment({ device: m.device, live: false } satisfies Seat);
    const born = this.born();
    send(ws, { t: "welcome", born });
    // Máy nhớ vị trí của một phòng khác (đổi máy chủ, phòng bị xóa) thì phải nhận lại từ đầu.
    this.page(ws, m.device, m.born === born ? m.since : 0);
    this.tellRoom();
  }

  private async handle(ws: WebSocket, seat: Seat, m: Exclude<FromDevice, { t: "hello" }>): Promise<void> {
    switch (m.t) {
      case "pull":
        return this.page(ws, seat.device, m.since);
      case "push": {
        const won = this.lay(m.cells);
        send(ws, { t: "ack", n: m.n });
        if (won.length > 0) this.tellOthers(ws, { t: "cells", cells: won, seq: this.last(), more: false });
        return;
      }
      case "live":
        return this.tellOthers(ws, { t: "live", from: seat.device, v: m.v });
      case "remove":
        return this.remove(m.device);
      case "has": {
        const lack = this.sql.exec<{ id: string }>(
          "SELECT value AS id FROM json_each(?) WHERE NOT EXISTS (SELECT 1 FROM media WHERE id = value AND done = 1)",
          JSON.stringify(m.ids),
        );
        return send(ws, { t: "has", lack: lack.toArray().map((r) => r.id) });
      }
      case "get":
        return this.get(ws, m.id, m.part);
      case "del": {
        // Mọi máy cùng báo xóa một ảnh, nhưng chỉ lần đầu làm đổi dung lượng.
        let changed = false;
        for (const id of m.ids) changed = (await this.forget(id)) || changed;
        if (changed) this.tellRoom();
        return;
      }
    }
  }

  /** Gửi bù các ô có số lớn hơn `since`. Gửi đủ rồi thì máy đó bắt đầu được đẩy thay đổi mới. */
  private page(ws: WebSocket, device: string, since: number): void {
    const cells: Cell[] = [];
    let seq = since;
    let size = 0;
    let more = false;
    for (const row of this.sql.exec<Cell & { seq: number }>(
      "SELECT seq, k, at, v FROM cells WHERE seq > ? ORDER BY seq LIMIT ?",
      since,
      limits.PAGE_CELLS + 1,
    )) {
      if (cells.length === limits.PAGE_CELLS || size > limits.PAGE_TEXT) {
        more = true;
        break;
      }
      cells.push({ k: row.k, at: row.at, v: row.v });
      size += row.v.length;
      seq = row.seq;
    }
    if (!more) ws.serializeAttachment({ device, live: true } satisfies Seat);
    send(ws, { t: "cells", cells, seq, more });
  }

  /** Giữ giá trị có dấu mới hơn, như `Ledger::lay`. Gửi lại cùng một thay đổi thì không có gì đổi. */
  private lay(cells: Cell[]): Cell[] {
    return this.ctx.storage.transactionSync(() => {
      let seq = this.last();
      return cells.filter((c) => {
        const won = this.sql.exec(
          `INSERT INTO cells (seq, k, at, v) VALUES (?, ?, ?, ?)
           ON CONFLICT (k) DO UPDATE SET seq = excluded.seq, at = excluded.at, v = excluded.v WHERE excluded.at > cells.at
           RETURNING seq`,
          seq + 1,
          c.k,
          c.at,
          c.v,
        );
        if (won.toArray().length === 0) return false;
        seq += 1;
        return true;
      });
    });
  }

  private last(): number {
    return this.sql.exec<{ n: number | null }>("SELECT MAX(seq) AS n FROM cells").one().n ?? 0;
  }

  private born(): string {
    const row = this.sql.exec<{ born: string }>("SELECT born FROM room").toArray()[0];
    if (row) return row.born;
    const born = crypto.randomUUID().replaceAll("-", "");
    this.sql.exec("INSERT INTO room (born) VALUES (?)", born);
    return born;
  }

  private remove(device: string): void {
    this.sql.exec("UPDATE devices SET removed = 1, me = '' WHERE id = ?", device);
    for (const [ws, seat] of this.seats()) {
      if (seat.device === device) ws.close(Close.removed, "máy đã bị gỡ");
    }
    this.tellRoom();
  }

  private left(ws: WebSocket): void {
    const seat = ws.deserializeAttachment() as Seat | null;
    if (!seat) return;
    this.sql.exec("UPDATE devices SET seen = ? WHERE id = ?", Date.now(), seat.device);
    this.tellRoom(ws);
  }

  private async put(ws: WebSocket, p: Part): Promise<void> {
    let row = this.media(p.id);
    if (row?.done) return send(ws, { t: "stored", id: p.id });
    if (row && (row.parts !== p.parts || row.bytes !== p.total)) {
      await this.forget(p.id);
      row = this.media(p.id);
    }
    if (!row) {
      const shelf = this.roomFor(p.total);
      if (shelf === null) return send(ws, { t: "full", id: p.id });
      this.sql.exec("INSERT INTO media (id, shelf, parts, bytes) VALUES (?, ?, ?, ?)", p.id, shelf, p.parts, p.total);
      this.sql.exec("INSERT INTO shelves (n, bytes) VALUES (?, ?) ON CONFLICT (n) DO UPDATE SET bytes = bytes + excluded.bytes", shelf, p.total);
      row = { shelf, parts: p.parts, bytes: p.total, done: 0 };
    }
    const have = await this.shelf(row.shelf).put(p.id, p.part, p.body);
    if (have < row.parts) return send(ws, { t: "part", id: p.id, part: p.part });
    this.sql.exec("UPDATE media SET done = 1 WHERE id = ?", p.id);
    send(ws, { t: "stored", id: p.id });
    this.tellOthers(ws, { t: "stored", id: p.id });
    this.tellRoom();
  }

  private async get(ws: WebSocket, id: string, part: number): Promise<void> {
    const row = this.media(id);
    const body = row?.done && part < row.parts ? await this.shelf(row.shelf).get(id, part) : null;
    if (!row || !body) return send(ws, { t: "none", id });
    ws.send(writePart({ id, part, parts: row.parts, total: row.bytes, body: new Uint8Array(body) }));
  }

  private async forget(id: string): Promise<boolean> {
    const row = this.media(id);
    if (!row) return false;
    this.sql.exec("DELETE FROM media WHERE id = ?", id);
    this.sql.exec("UPDATE shelves SET bytes = bytes - ? WHERE n = ?", row.bytes, row.shelf);
    await this.shelf(row.shelf).drop(id);
    return true;
  }

  private media(id: string): MediaRow | undefined {
    return this.sql.exec<MediaRow>("SELECT shelf, parts, bytes, done FROM media WHERE id = ?", id).toArray()[0];
  }

  /** Kệ đầu tiên còn đủ chỗ, hoặc `null` khi đã chạm mức chung. */
  private roomFor(bytes: number): number | null {
    const shelves = this.sql.exec<{ n: number; bytes: number }>("SELECT n, bytes FROM shelves ORDER BY n").toArray();
    const used = shelves.reduce((sum, s) => sum + s.bytes, 0);
    if (used + bytes > this.cap()) return null;
    const cap = Number(this.env.SHELF_CAP) || limits.SHELF_CAP;
    return shelves.find((s) => s.bytes + bytes <= cap)?.n ?? shelves.length;
  }

  private cap(): number {
    return Number(this.env.MEDIA_CAP) || limits.MEDIA_CAP;
  }

  private shelf(n: number) {
    return this.env.SHELF.get(this.env.SHELF.idFromName(`${this.ctx.id}/${n}`));
  }

  /** Các kết nối đã chào, trừ những cái đang đóng. */
  private seats(): [WebSocket, Seat][] {
    return this.ctx
      .getWebSockets()
      .filter((ws) => ws.readyState === WebSocket.OPEN)
      .map((ws) => [ws, ws.deserializeAttachment()] as [WebSocket, Seat | null])
      .filter((pair): pair is [WebSocket, Seat] => pair[1] !== null);
  }

  private tellOthers(from: WebSocket, m: FromServer): void {
    for (const [ws, seat] of this.seats()) if (ws !== from && seat.live) send(ws, m);
  }

  private tellRoom(gone?: WebSocket): void {
    const seats = this.seats().filter(([ws]) => ws !== gone);
    const on = new Set(seats.map(([, seat]) => seat.device));
    const devices = this.sql
      .exec<{ id: string; me: string; seen: number }>("SELECT id, me, seen FROM devices WHERE removed = 0 ORDER BY id")
      .toArray()
      .map((d): DeviceRow => ({ ...d, on: on.has(d.id) }));
    const media = this.sql.exec<{ n: number }>("SELECT COALESCE(SUM(bytes), 0) AS n FROM shelves").one().n;
    for (const [ws] of seats) send(ws, { t: "room", devices, text: this.sql.databaseSize, media, cap: this.cap() });
  }
}

function send(ws: WebSocket, m: FromServer): void {
  try {
    ws.send(JSON.stringify(m));
  } catch {
    // Kết nối vừa đứt: máy đó sẽ nối lại và nhận bù.
  }
}
