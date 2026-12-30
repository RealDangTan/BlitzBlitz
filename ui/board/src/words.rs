//! Chữ nằm trong hình: chỗ trống thật của từng loại hình, hiện được mấy dòng, và hình phải cao bao nhiêu mới vừa chữ.
//! Lúc xem, lúc gõ và lúc xuất file cùng tính ở đây, nên chữ xuống dòng giống nhau ở cả ba nơi.

use crate::geo::near;
use crate::style::Skin;
use blitz_core::shape;

/// Đáy dày thêm bao nhiêu. Icon chỉ có nét nên không có đáy.
pub fn lip(look: &str, skin: &Skin) -> f64 {
    if shape::icon(look).is_some() { 0.0 } else { skin.lip() }
}

/// Chữ đứng cách mép trên, phải, dưới và trái của khung chừng này.
pub fn pad(look: &str, w: f64, h: f64, skin: &Skin) -> [f64; 4] {
    let [top, right, bottom, left] = shape::inset(look, w, h);
    [top, right, bottom + lip(look, skin), left].map(near)
}

/// Hình hiện trọn được mấy dòng. Chữ dài hơn thì bị cắt ở dòng đó, nhưng hình bé mấy cũng hiện một dòng.
pub fn rows(look: &str, w: f64, h: f64, skin: &Skin) -> f64 {
    let [top, _, bottom, _] = pad(look, w, h, skin);
    // Đầu dòng đầu và cuối dòng cuối luôn có một khoảng không có nét chữ nào, nên thiếu một chút vẫn nằm lọt trong hình.
    ((h - top - bottom) / skin.step() + 0.3).floor().max(1.0)
}

/// Hình phải cao bao nhiêu để chứa trọn chữ, không bao giờ thấp hơn bây giờ. `tall` đo bề cao của chữ khi mỗi dòng rộng
/// chừng đó. Chữ chỉ có một dòng thì hình nào cũng coi là vừa.
pub fn grown(look: &str, w: f64, h: f64, skin: &Skin, tall: impl Fn(f64) -> f64) -> f64 {
    let rim = if shape::icon(look).is_some() { 0.0 } else { 2.0 * skin.rim };
    let fits = |h: f64| {
        let [top, right, bottom, left] = pad(look, w, h, skin);
        let text = tall((w - left - right).max(1.0));
        text < skin.step() * 1.5 || text <= h - top - bottom - rim
    };
    if fits(h) {
        return h;
    }
    // Hình cao lên thì chỗ cho chữ rộng ra theo cách riêng của từng loại, nên cứ thử cho tới khi vừa rồi thu hẹp dần.
    let (mut low, mut high) = (h, h * 2.0);
    for _ in 0..8 {
        if fits(high) {
            break;
        }
        (low, high) = (high, high * 2.0);
    }
    if !fits(high) {
        return h;
    }
    while high - low > 1.0 {
        let mid = (low + high) / 2.0;
        if fits(mid) {
            high = mid;
        } else {
            low = mid;
        }
    }
    high.ceil()
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::model::{BoardItem, ItemKind};

    /// Chữ giả: `long` px nếu viết trên một dòng, mỗi dòng cao 20,4.
    fn text(long: f64) -> impl Fn(f64) -> f64 {
        move |room| (long / room).ceil() * 20.4
    }

    #[test]
    fn a_shape_shows_only_the_lines_that_fit() {
        let skin = Skin::default();
        assert_eq!((rows("round", 150.0, 64.0, &skin), rows("round", 150.0, 20.0, &skin)), (3.0, 1.0));
        // Cùng một khung mà hình thoi có ít chỗ hơn ô vuông.
        assert!(rows("diamond", 200.0, 160.0, &skin) < rows("round", 200.0, 160.0, &skin));
        // Chữ to thì ít dòng hơn.
        assert!(rows("round", 150.0, 64.0, &Skin { size: 34.0, ..Skin::default() }) < 3.0);
    }

    #[test]
    fn a_shape_grows_just_enough_for_its_words() {
        let skin = Skin::default();
        for look in ["round", "rect", "oval", "diamond", "triangle", "star", "cylinder", "to-right", "delay", "icon:server"] {
            let (w, h) = shape::size(look);
            // Chữ ngắn thì hình đứng yên.
            assert_eq!(grown(look, w, h, &skin, text(20.0)), h, "{look}");
            let high = grown(look, w, h, &skin, text(700.0));
            assert!(high > h, "{look}");
            let [top, right, bottom, left] = pad(look, w, high, &skin);
            let lines = (700.0 / (w - left - right)).ceil();
            assert!(lines <= rows(look, w, high, &skin), "{look}: {lines} dòng");
            assert!(lines * 20.4 <= high - top - bottom, "{look}");
            // Thấp hơn chừng mươi điểm là chữ không còn vừa thoải mái.
            assert!(grown(look, w, high - 12.0, &skin, text(700.0)) > high - 12.0, "{look}");
        }
    }

    #[test]
    fn a_shape_never_shrinks_by_itself() {
        assert_eq!(grown("round", 150.0, 400.0, &Skin::default(), text(300.0)), 400.0);
    }

    #[test]
    fn a_flat_shape_has_no_foot_to_avoid() {
        let raw = Skin::read(&BoardItem { kind: ItemKind::Shape, raw: true, ..BoardItem::default() });
        assert_eq!((pad("round", 150.0, 64.0, &raw)[2], pad("round", 150.0, 64.0, &Skin::default())[2]), (0.0, 3.0));
        assert_eq!(lip("icon:server", &Skin::default()), 0.0);
    }
}
