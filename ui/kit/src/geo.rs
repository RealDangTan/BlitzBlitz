//! Phép tính chung của các màn canvas (Board, Habit): khung chữ nhật và camera. Chỉ có số vào và số ra.

use blitz_core::Spot;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn point(p: Spot) -> Rect {
        Rect { x: p.x, y: p.y, w: 0.0, h: 0.0 }
    }

    pub fn edges(x: f64, y: f64, r: f64, b: f64) -> Rect {
        Rect { x, y, w: r - x, h: b - y }
    }

    /// Khung giữa hai điểm, kéo từ góc nào cũng được.
    pub fn between(p: Spot, q: Spot) -> Rect {
        Rect { x: p.x.min(q.x), y: p.y.min(q.y), w: (q.x - p.x).abs(), h: (q.y - p.y).abs() }
    }

    pub fn r(&self) -> f64 {
        self.x + self.w
    }
    pub fn b(&self) -> f64 {
        self.y + self.h
    }
    pub fn cx(&self) -> f64 {
        self.x + self.w / 2.0
    }
    pub fn cy(&self) -> f64 {
        self.y + self.h / 2.0
    }

    pub fn holds(&self, other: &Rect) -> bool {
        other.x >= self.x && other.y >= self.y && other.r() <= self.r() && other.b() <= self.b()
    }

    pub fn touches(&self, other: &Rect) -> bool {
        other.x < self.r() && other.r() > self.x && other.y < self.b() && other.b() > self.y
    }

    /// Chỗ của nó trên màn hình.
    pub fn seen(&self, v: &Camera) -> Rect {
        let z = v.zoom / 100.0;
        Rect { x: near(v.pan.x + self.x * z), y: near(v.pan.y + self.y * z), w: near(self.w * z), h: near(self.h * z) }
    }
}

/// Khung bao quanh tất cả. `None` khi không có gì.
pub fn bound(all: impl IntoIterator<Item = Rect>) -> Option<Rect> {
    all.into_iter().reduce(|a, b| Rect::edges(a.x.min(b.x), a.y.min(b.y), a.r().max(b.r()), a.b().max(b.b())))
}

/// Mặt vẽ đang được kéo tới đâu và phóng to bao nhiêu phần trăm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub zoom: f64,
    pub pan: Spot,
}

impl Default for Camera {
    fn default() -> Self {
        Camera { zoom: 100.0, pan: Spot { x: 0.0, y: 0.0 } }
    }
}

impl Camera {
    /// Phóng to quanh một điểm đứng yên trên màn hình.
    pub fn zoomed(&self, zoom: f64, at: Spot) -> Camera {
        let k = zoom / self.zoom;
        Camera { zoom, pan: Spot { x: at.x - (at.x - self.pan.x) * k, y: at.y - (at.y - self.pan.y) * k } }
    }

    /// Một điểm trên màn hình ứng với điểm nào trên board.
    pub fn at(&self, p: Spot) -> Spot {
        let z = self.zoom / 100.0;
        Spot { x: near((p.x - self.pan.x) / z), y: near((p.y - self.pan.y) / z) }
    }
}

/// Bánh lăn: phóng to gấp mấy lần khi lăn `by`, là số điểm ảnh trang sẽ cuộn. Một nấc của chuột thường là 100, tức là to hơn
/// một phần tư. Chụm hai ngón trên bàn rê (`pinch`) gửi những bước nhỏ hơn nhiều, nên mỗi bước tính nặng hơn.
pub fn wheel_zoom(by: f64, pinch: bool) -> f64 {
    let step = by * if pinch { 0.012 } else { 0.0032 };
    (-step.clamp(-0.5, 0.5)).exp2()
}

/// Số viết như JavaScript: không có `-0`.
pub fn num(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

/// Làm tròn như trình duyệt: đúng giữa hai số thì lên số lớn hơn, kể cả số âm.
pub fn near(v: f64) -> f64 {
    num((v + 0.5).floor())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_zooms_fast_and_comes_back_to_the_same_place() {
        let one = wheel_zoom(-100.0, false);
        assert!((1.2..1.3).contains(&one));
        assert!((one * wheel_zoom(100.0, false) - 1.0).abs() < 1e-9);
        // Bàn rê gửi bước nhỏ, và một cú lăn thật mạnh cũng không nhảy quá xa.
        assert!((1.02..1.1).contains(&wheel_zoom(-5.0, true)));
        assert!(wheel_zoom(-9000.0, true) < 1.5);
    }
}
