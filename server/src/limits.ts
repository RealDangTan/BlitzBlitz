import type { Room } from "./room";
import type { Shelf } from "./shelf";

export interface Env {
  ROOM: DurableObjectNamespace<Room>;
  SHELF: DurableObjectNamespace<Shelf>;
  /** Danh sách mã phòng được nhận, cách nhau bằng dấu phẩy. Trống là nhận mọi phòng có đúng khóa. */
  ROOMS?: string;
  /** Chỉ để kiểm thử với mức nhỏ. */
  SHELF_CAP?: string;
  MEDIA_CAP?: string;
}

export const VERSION = 1;

export const MAX_DEVICES = 10;
/** Nhiều hơn số máy một chút, vì máy vừa rớt mạng có thể nối lại trước khi kết nối cũ kịp đóng. */
export const MAX_SOCKETS = 20;

export const MAX_TEXT = 4_000_000;
export const MAX_CELLS = 500;
/** Một ô sau khi mã hóa. Giới hạn hàng của SQLite trong Durable Object là 8 MB. */
export const MAX_CELL = 1_500_000;
export const MAX_LIVE = 64_000;
export const MAX_IDS = 200;

/** Mỗi lần gửi bù, để một phòng lớn không làm đầy bộ nhớ của object (128 MB). */
export const PAGE_CELLS = 400;
export const PAGE_TEXT = 1_000_000;

export const MAX_PART = 600_000;
export const MAX_PARTS = 32;
/** 8 MB của một file, cộng phần đầu và phần đuôi mã hóa của từng khúc. */
export const MAX_FILE = 8_010_000;
/** Gói miễn phí: 1 GB mỗi object, 5 GB cả tài khoản. Chừa lại một phần cho chữ và cho chỉ mục của SQLite. */
export const SHELF_CAP = 900_000_000;
export const MEDIA_CAP = 4_500_000_000;
