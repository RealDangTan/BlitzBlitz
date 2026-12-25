//! Cỡ chữ và hình trên phần màu của màn chào, tính theo chỗ còn lại.

/// Chỗ đang có, px. Bên cạnh ô nhập trên máy tính, bên trên ô nhập trên điện thoại.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub w: f64,
    pub h: f64,
}

impl Room {
    /// Bản vẽ máy tính rộng 1440, cao 900. Cửa sổ nhỏ hơn thì hình nhỏ theo thay vì bị cắt.
    fn fit(self, most: f64, part_w: f64, part_h: f64) -> f64 {
        most.min(self.w * part_w).min(self.h * part_h).round()
    }

    pub fn desk_zet(self) -> f64 {
        self.fit(440.0, 0.7, 0.6)
    }

    pub fn desk_avatar(self) -> f64 {
        self.fit(560.0, 0.88, 0.74)
    }

    pub fn desk_photo(self) -> f64 {
        self.fit(380.0, 0.6, 0.5)
    }

    /// Ô nhân vật. Phần bên phải rộng hơn phần màu một chút; bốn ô và ba khe phải nằm gọn trong đó.
    pub fn desk_tile(self) -> f64 {
        let side = self.w / 0.45 * 0.55 - 128.0;
        118.0_f64.min((side - 42.0) / 4.0).min(self.h * 0.14).floor()
    }

    pub fn desk_name(self, long: bool) -> f64 {
        self.fit(if long { 46.0 } else { 66.0 }, 0.11, 1.0)
    }

    /// Bàn phím mở thì phần màu thấp đi, và Zét nhỏ theo.
    pub fn zet(self) -> f64 {
        300.0_f64.min(self.w * 0.72).min(self.h * 0.8).round()
    }

    /// Mép trên của hai vòng tròn sáng sau hình.
    pub fn arcs(self, zet_here: bool) -> (f64, f64) {
        if zet_here {
            let first = (self.h * 0.5 - self.zet() * 0.48 - 20.0).max(0.0).round();
            (first, (first + self.zet() * 0.44).round())
        } else {
            ((self.h * 0.26).round(), (self.h * 0.5).round())
        }
    }

    pub fn avatar(self) -> f64 {
        (self.w * 0.86).min(self.h - 64.0).max(60.0).round()
    }

    pub fn photo(self) -> f64 {
        (self.w * 0.6).min(self.h - 100.0).max(60.0).round()
    }

    pub fn tile(self) -> f64 {
        ((self.w - 70.0) / 4.0).floor()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_the_size_of_the_drawing_nothing_shrinks() {
        let desk = Room { w: 648.0, h: 900.0 };
        assert_eq!((desk.desk_zet(), desk.desk_avatar(), desk.desk_photo(), desk.desk_tile()), (440.0, 560.0, 380.0, 118.0));
        assert_eq!((desk.desk_name(false), desk.desk_name(true)), (66.0, 46.0));
    }

    #[test]
    fn in_a_small_window_everything_still_fits_its_half() {
        for (w, h) in [(1280.0, 690.0), (1000.0, 620.0)] {
            let desk = Room { w: w * 0.45, h };
            assert!(desk.desk_avatar() < desk.w && desk.desk_avatar() + 0.09 * h + 60.0 < h, "{desk:?}");
            assert!(desk.desk_tile() * 4.0 + 42.0 <= w * 0.55 - 128.0, "{desk:?}");
        }
    }

    #[test]
    fn on_a_phone_zet_makes_room_for_the_keyboard() {
        let open = Room { w: 412.0, h: 270.0 };
        assert_eq!((open.zet(), open.arcs(true)), (216.0, (11.0, 106.0)));
        let shut = Room { w: 412.0, h: 400.0 };
        assert_eq!((shut.zet(), shut.arcs(false), shut.avatar(), shut.tile()), (297.0, (104.0, 200.0), 336.0, 85.0));
    }
}
