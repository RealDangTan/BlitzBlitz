import { DurableObject } from "cloudflare:workers";
import type { Env } from "./limits";

/** Chứa nội dung ảnh và file, tách khỏi phòng vì mỗi object chỉ được 1 GB. Phòng nhớ ảnh nào nằm ở kệ nào. */
export class Shelf extends DurableObject<Env> {
  private sql = this.ctx.storage.sql;

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    this.sql.exec("CREATE TABLE IF NOT EXISTS parts (id TEXT, part INTEGER, body BLOB, PRIMARY KEY (id, part))");
  }

  /** Cất một khúc, trả về số khúc đang có của ảnh đó. */
  put(id: string, part: number, body: Uint8Array): number {
    this.sql.exec("INSERT OR REPLACE INTO parts (id, part, body) VALUES (?, ?, ?)", id, part, body);
    return this.sql.exec<{ n: number }>("SELECT COUNT(*) AS n FROM parts WHERE id = ?", id).one().n;
  }

  get(id: string, part: number): ArrayBuffer | null {
    const rows = this.sql.exec<{ body: ArrayBuffer }>("SELECT body FROM parts WHERE id = ? AND part = ?", id, part).toArray();
    return rows[0]?.body ?? null;
  }

  drop(id: string): void {
    this.sql.exec("DELETE FROM parts WHERE id = ?", id);
  }
}
