import type { Env } from "./limits";
import { base64url } from "./wire";

export { Room } from "./room";
export { Shelf } from "./shelf";

/** 32 byte viết bằng base64url. */
const WORD = "([A-Za-z0-9_-]{43})";
const ROOM = new RegExp(`^/v1/room/${WORD}$`);
const KEY = new RegExp(`^Bearer ${WORD}$`);

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const path = new URL(request.url).pathname;
    if (path === "/") return say(200, "Máy chủ đồng bộ BlitzBlitz đang chạy.");
    const room = ROOM.exec(path)?.[1];
    if (!room) return say(404, "Không có gì ở đây.");
    if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket") return say(426, "Chỉ nhận WebSocket.");

    // Mã phòng chính là băm của khóa, nên không ai mở được phòng, kể cả phòng mới, nếu không có đúng khóa của nó.
    const key = KEY.exec(request.headers.get("Authorization") ?? "")?.[1];
    if (!key || (await hash(key)) !== room) return say(401, "Sai khóa.");
    const allowed = env.ROOMS?.split(/[\s,]+/).filter(Boolean) ?? [];
    if (allowed.length > 0 && !allowed.includes(room)) return say(403, "Máy chủ này không nhận phòng này.");

    const stub = env.ROOM.get(env.ROOM.idFromName(room));
    return stub.fetch("https://room/", { headers: { Upgrade: "websocket" } });
  },
};

async function hash(text: string): Promise<string> {
  return base64url(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)));
}

function say(status: number, text: string): Response {
  return new Response(text + "\n", { status, headers: { "Content-Type": "text/plain; charset=utf-8" } });
}
