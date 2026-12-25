import { MAX_CELL, MAX_CELLS, MAX_IDS, MAX_LIVE, MAX_PART, MAX_PARTS, MAX_FILE, VERSION } from "./limits";

/** Một ô: `k` là băm của loại, id và tên ô; `v` là nội dung đã mã hóa. Server chỉ đọc được dấu thời gian `at`. */
export type Cell = { k: string; at: string; v: string };

export type FromDevice =
  | { t: "hello"; v: number; device: string; me: string; born: string; since: number }
  | { t: "pull"; since: number }
  | { t: "push"; n: number; cells: Cell[] }
  | { t: "live"; v: string }
  | { t: "remove"; device: string }
  | { t: "has"; ids: string[] }
  | { t: "get"; id: string; part: number }
  | { t: "del"; ids: string[] };

export interface DeviceRow {
  id: string;
  me: string;
  seen: number;
  on: boolean;
}

export type FromServer =
  | { t: "welcome"; born: string }
  | { t: "cells"; cells: Cell[]; seq: number; more: boolean }
  | { t: "ack"; n: number }
  | { t: "live"; from: string; v: string }
  | { t: "room"; devices: DeviceRow[]; text: number; media: number; cap: number }
  | { t: "has"; lack: string[] }
  | { t: "part"; id: string; part: number }
  | { t: "stored"; id: string }
  | { t: "full"; id: string }
  | { t: "none"; id: string };

/** Mã đóng kết nối. Máy dựa vào đây để biết nên nối lại hay thôi. */
export const Close = { bad: 4400, removed: 4403, replaced: 4408, crowded: 4409, version: 4426, full: 4507 } as const;

const DEVICE = /^[A-Za-z0-9_]{1,64}$/;
const KEY = /^[A-Za-z0-9_-]{22}$/;
const MEDIA = /^[A-Za-z0-9_-]{43}$/;
/** Chỉ nhận chữ ASCII, để thứ tự chữ ở SQLite và ở máy luôn giống nhau. */
const STAMP = /^\d{13}-\d{5,10}-[\x21-\x7e]{1,64}$/;
const SEALED = /^[A-Za-z0-9_-]*$/;

const count = (x: unknown, max: number): x is number => Number.isSafeInteger(x) && (x as number) >= 0 && (x as number) <= max;
const sealed = (x: unknown, max: number): x is string => typeof x === "string" && x.length <= max && SEALED.test(x);
const match = (x: unknown, re: RegExp): x is string => typeof x === "string" && re.test(x);
const list = <T>(x: unknown, max: number, ok: (item: unknown) => item is T): x is T[] =>
  Array.isArray(x) && x.length > 0 && x.length <= max && x.every(ok);
const mediaId = (x: unknown): x is string => match(x, MEDIA);
const cell = (x: unknown): x is Cell => {
  const c = x as Cell | null;
  return typeof c === "object" && c !== null && match(c.k, KEY) && match(c.at, STAMP) && sealed(c.v, MAX_CELL);
};

/** Trả về `null` nếu gói tin sai định dạng ở bất cứ chỗ nào. */
export function read(text: string): FromDevice | null {
  let m: any;
  try {
    m = JSON.parse(text);
  } catch {
    return null;
  }
  if (typeof m !== "object" || m === null) return null;
  const any = Number.MAX_SAFE_INTEGER;
  const ok = (() => {
    switch (m.t) {
      case "hello":
        // Bản sau có thể đổi các ô còn lại, nên khác phiên bản thì không xét tiếp mà để phòng trả lời cho đúng.
        if (count(m.v, any) && m.v !== VERSION) return true;
        return m.v === VERSION && match(m.device, DEVICE) && sealed(m.me, 2_000) && sealed(m.born, 64) && count(m.since, any);
      case "pull":
        return count(m.since, any);
      case "push":
        return count(m.n, any) && list(m.cells, MAX_CELLS, cell);
      case "live":
        return sealed(m.v, MAX_LIVE);
      case "remove":
        return match(m.device, DEVICE);
      case "has":
      case "del":
        return list(m.ids, MAX_IDS, mediaId);
      case "get":
        return mediaId(m.id) && count(m.part, MAX_PARTS - 1);
      default:
        return false;
    }
  })();
  return ok ? (m as FromDevice) : null;
}

/** Một khúc của ảnh, đi trong gói nhị phân: id (32 byte), số khúc, tổng số khúc, cỡ cả file, rồi nội dung đã mã hóa. */
export interface Part {
  id: string;
  part: number;
  parts: number;
  total: number;
  body: Uint8Array;
}

const HEAD = 40;

export function readPart(data: ArrayBuffer): Part | null {
  if (data.byteLength <= HEAD || data.byteLength > HEAD + MAX_PART) return null;
  const head = new DataView(data);
  const p: Part = {
    id: base64url(data.slice(0, 32)),
    part: head.getUint16(32),
    parts: head.getUint16(34),
    total: head.getUint32(36),
    body: new Uint8Array(data, HEAD),
  };
  const ok = p.parts >= 1 && p.parts <= MAX_PARTS && p.part < p.parts && p.total <= MAX_FILE && p.body.length <= p.total;
  return ok ? p : null;
}

export function writePart(p: Part): Uint8Array {
  const out = new Uint8Array(HEAD + p.body.length);
  out.set(Uint8Array.fromBase64(p.id, { alphabet: "base64url" }), 0);
  const head = new DataView(out.buffer);
  head.setUint16(32, p.part);
  head.setUint16(34, p.parts);
  head.setUint32(36, p.total);
  out.set(p.body, HEAD);
  return out;
}

export function base64url(bytes: ArrayBuffer): string {
  return new Uint8Array(bytes).toBase64({ alphabet: "base64url", omitPadding: true });
}
