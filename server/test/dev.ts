// Bản chạy khi kiểm thử: giống hệt bản thật, chỉ báo thêm mỗi lần phòng thức dậy để đo việc ngủ.
import { Room as RealRoom } from "../src/room";
import type { Env } from "../src/limits";

export { default, Shelf } from "../src/index";

export class Room extends RealRoom {
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    console.log("PHONG-THUC-DAY");
  }
}
