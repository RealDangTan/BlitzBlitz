//! Khung nhìn vào mặt canvas. Tọa độ ở đây tính từ góc trên trái của khung nhìn.

use super::{Xy, sheet};
use blitz_core::Spot;
use kit::geo::{Camera, Rect};

/// Khoảng chừa quanh thứ cần thấy.
const PAD: f64 = 12.0;
/// Mức thu phóng nhỏ nhất và lớn nhất, theo phần trăm.
pub const LEAST: f64 = 10.0;
const MOST: f64 = 200.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Window {
    pub w: f64,
    pub h: f64,
    /// Phần dưới bị khay công cụ che.
    pub foot: f64,
}

/// Dời một trục cho mặt canvas, chạy từ `low` tới `high`, vẫn che kín khoảng `from..to`.
fn hold(pan: f64, low: f64, high: f64, from: f64, to: f64) -> f64 {
    pan.max(to - high).min(from - low)
}

/// Phải dời bao xa để đoạn `a..b` nằm trong `from..to`. Dài quá thì ưu tiên đầu đoạn.
fn nudge(a: f64, b: f64, from: f64, to: f64) -> f64 {
    let back = (to - b).min(0.0);
    back + (from - a - back).max(0.0)
}

impl Window {
    fn tall(&self) -> f64 {
        (self.h - self.foot).max(1.0)
    }

    /// Giữa phần không bị che.
    pub fn middle(&self) -> Spot {
        Spot { x: self.w / 2.0, y: self.tall() / 2.0 }
    }

    /// Mức nhỏ nhất mà mặt canvas còn che kín khung nhìn, để không bao giờ thấy mép.
    pub fn least(&self, size: Xy) -> f64 {
        let all = sheet(size);
        ((self.w / all.w).max(self.tall() / all.h) * 100.0).ceil().clamp(LEAST, 100.0)
    }

    /// Giữ camera trong giới hạn của mặt canvas.
    pub fn held(&self, c: Camera, size: Xy) -> Camera {
        let zoom = c.zoom.clamp(self.least(size), MOST);
        let c = if zoom == c.zoom { c } else { c.zoomed(zoom, self.middle()) };
        let (all, z) = (sheet(size), zoom / 100.0);
        let x = hold(c.pan.x, all.x * z, all.r() * z, 0.0, self.w);
        let y = hold(c.pan.y, all.y * z, all.b() * z, 0.0, self.h - self.foot);
        Camera { zoom, pan: Spot { x, y } }
    }

    /// Thấy trọn khung này, không quá 100% và không dưới `low`. Không vừa thì ưu tiên phần đầu.
    pub fn fit(&self, r: &Rect, low: f64, size: Xy) -> Camera {
        let zoom = (((self.w - 2.0 * PAD) / r.w).min((self.tall() - 2.0 * PAD) / r.h) * 100.0).floor().min(100.0).max(low);
        self.show(self.centered(r, zoom), r, size)
    }

    /// Khung này nằm giữa phần không bị che.
    fn centered(&self, r: &Rect, zoom: f64) -> Camera {
        let (m, z) = (self.middle(), zoom / 100.0);
        Camera { zoom, pan: Spot { x: m.x - r.cx() * z, y: m.y - r.cy() * z } }
    }

    pub fn center(&self, r: &Rect, zoom: f64, size: Xy) -> Camera {
        self.held(self.centered(r, zoom), size)
    }

    /// Dời ít nhất có thể để thấy khung này.
    pub fn show(&self, c: Camera, r: &Rect, size: Xy) -> Camera {
        let z = c.zoom / 100.0;
        let (x, y) = (c.pan.x + r.x * z, c.pan.y + r.y * z);
        let dx = nudge(x, x + r.w * z, PAD, self.w - PAD);
        let dy = nudge(y, y + r.h * z, PAD, self.h - self.foot - PAD);
        self.held(Camera { pan: Spot { x: c.pan.x + dx, y: c.pan.y + dy }, ..c }, size)
    }

    /// Như [`Window::show`], và chừa bên trái hoặc bên phải khung này một khoảng rộng `side`.
    pub fn show_beside(&self, c: Camera, r: &Rect, side: f64, size: Xy) -> Camera {
        let c = self.show(c, r, size);
        let z = c.zoom / 100.0;
        let left = c.pan.x + r.x * z;
        let right = self.w - left - r.w * z;
        let dx = if left.max(right) >= side { 0.0 } else if right >= left { right - side } else { side - left };
        self.held(Camera { pan: Spot { x: c.pan.x + dx, ..c.pan }, ..c }, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Xy = (3200.0, 2400.0);
    const DESK: Window = Window { w: 1192.0, h: 606.0, foot: 104.0 };
    const PHONE: Window = Window { w: 412.0, h: 760.0, foot: 84.0 };

    fn seen(c: &Camera, r: &Rect) -> Rect {
        let z = c.zoom / 100.0;
        Rect { x: c.pan.x + r.x * z, y: c.pan.y + r.y * z, w: r.w * z, h: r.h * z }
    }

    #[test]
    fn dragging_stops_at_the_edge_of_the_sheet() {
        let far = |x, y| DESK.held(Camera { zoom: 100.0, pan: Spot { x, y } }, SIZE).pan;
        assert_eq!(far(20000.0, 20000.0), Spot { x: 6400.0, y: 4800.0 });
        assert_eq!(far(-20000.0, -20000.0), Spot { x: 1192.0 - 9600.0, y: 502.0 - 7200.0 });
    }

    #[test]
    fn no_zoom_ever_shows_past_the_edge() {
        let wall = Window { w: 3840.0, h: 2100.0, ..DESK };
        for win in [DESK, PHONE, wall] {
            for zoom in [1.0, 10.0, 25.0, 60.0, 200.0] {
                for (x, y) in [(-90000.0, -90000.0), (0.0, 0.0), (90000.0, 90000.0)] {
                    let r = seen(&win.held(Camera { zoom, pan: Spot { x, y } }, SIZE), &sheet(SIZE));
                    assert!(r.x <= 0.0 && r.y <= 0.0 && r.r() >= win.w && r.b() >= win.h - win.foot, "{win:?} {zoom}: {r:?}");
                }
            }
        }
        assert_eq!((DESK.least(SIZE), PHONE.least(SIZE), wall.least(SIZE)), (10.0, 10.0, 24.0));
    }

    #[test]
    fn the_first_look_shows_everything_but_never_too_small_to_read() {
        let r = Rect { x: 900.0, y: 700.0, w: 1300.0, h: 800.0 };
        let v = seen(&DESK.fit(&r, 20.0, SIZE), &r);
        assert!(v.x >= 0.0 && v.r() <= DESK.w && v.y >= 0.0 && v.b() <= DESK.h - DESK.foot, "{v:?}");
        let small = Rect { x: 1500.0, y: 1100.0, w: 200.0, h: 200.0 };
        assert_eq!(DESK.fit(&small, 20.0, SIZE).zoom, 100.0);
        // Điện thoại: dài quá thì thấy phần đầu.
        let long = Rect { x: 1400.0, y: 400.0, w: 400.0, h: 1700.0 };
        let c = PHONE.fit(&long, 90.0, SIZE);
        let v = seen(&c, &long);
        assert_eq!(c.zoom, 90.0);
        assert!((v.y - PAD).abs() < 1.0 && (v.cx() - 206.0).abs() < 1.0, "{v:?}");
    }

    #[test]
    fn showing_moves_as_little_as_possible() {
        let c = Camera { zoom: 100.0, pan: Spot { x: -1000.0, y: -900.0 } };
        let r = Rect { x: 1400.0, y: 1200.0, w: 100.0, h: 100.0 };
        assert_eq!(DESK.show(c, &r, SIZE), c);
        let r = Rect { x: 2300.0, ..r };
        assert_eq!(DESK.show(c, &r, SIZE).pan, Spot { x: -1000.0 - 220.0, y: -900.0 });
    }

    #[test]
    fn there_is_always_room_beside_the_ghost() {
        let c = Camera { zoom: 100.0, pan: Spot { x: -1000.0, y: -900.0 } };
        let win = Window { w: 912.0, ..DESK };
        for x in [1010.0, 1300.0, 1400.0, 1500.0, 1880.0] {
            let r = Rect { x, y: 1200.0, w: 100.0, h: 100.0 };
            let v = seen(&win.show_beside(c, &r, 430.0, SIZE), &r);
            assert!(v.x >= 0.0 && v.r() <= win.w, "{v:?}");
            assert!(v.x.max(win.w - v.r()) >= 380.0, "{v:?}");
        }
    }
}
