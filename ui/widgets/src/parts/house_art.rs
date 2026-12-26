//! Hình trong nhà của thú: món ăn, vật nhỏ, đồ đeo và các phòng. Từ Food.dc.html và PetRoom.dc.html của bản vẽ, phần vẽ
//! thêm thì chỉ có ở đây. Nét vẽ nằm trong `art/*.txt`, cách ghi ở `ink.rs`.
use super::ink::{PLAIN, art};
use super::pet;
use crate::prelude::*;
use blitz_core::isle::{Slot, wear_of};

const FOOD: &str = include_str!("art/food.txt");
const THING: &str = include_str!("art/thing.txt");
const ROOM: &str = include_str!("art/room.txt");

/// Phòng vẽ rộng bấy nhiêu. Widget hẹp thì cắt bớt hai bên.
const ROOM_WIDE: f64 = 530.0;
pub const ROOM_TALL: f64 = 396.0;

/// Một món ăn, để đặt bằng tay vào trang khi mỗi giây phải dời nhiều lần.
pub fn food_svg(code: &str, size: f64) -> String {
    boxed(&art(FOOD, code, &PLAIN), size)
}

/// Như [`food_svg`], cho vật nhỏ.
pub fn thing_svg(code: &str, size: f64) -> String {
    boxed(&art(THING, code, &PLAIN), size)
}

fn boxed(inside: &str, size: f64) -> String {
    format!(r#"<svg aria-hidden="true" width="{size}" height="{size}" viewBox="0 0 64 64" style="display:block;overflow:visible">{inside}</svg>"#)
}

/// Hình của một món ăn, theo mã trong `blitz_core::isle::FOODS`.
#[component]
pub fn FoodArt(#[prop(into)] art: Signal<String>, #[prop(into, default = 58.0.into())] size: Signal<f64>) -> impl IntoView {
    view! {
        <div>
            <div aria-hidden="true" inner_html=move || art.with(|code| food_svg(code, size.get())) />
        </div>
    }
}

/// Vật nhỏ hiện cạnh con thú lúc nó diễn, và đồ bày trong phòng.
#[component]
pub fn ThingArt(#[prop(into)] art: Signal<String>, #[prop(into, default = 64.0.into())] size: Signal<f64>) -> impl IntoView {
    view! {
        <div>
            <div aria-hidden="true" inner_html=move || art.with(|code| thing_svg(code, size.get())) />
        </div>
    }
}

/// Một món đồ đeo để riêng ra, cho tủ đồ. Chưa mở được thì chỉ là một cái bóng.
#[component]
pub fn WearArt(#[prop(into)] art: Signal<String>, #[prop(into, optional)] shade: Signal<bool>) -> impl IntoView {
    let picture = move || {
        let code = art.get();
        // Khung nhìn theo chỗ đeo, vì mỗi loại vẽ quanh một mốc khác nhau.
        let frame = match wear_of(&code).map(|w| w.slot) {
            Some(Slot::Eyes) => "24 48 72 50",
            Some(Slot::Neck) => "16 76 88 62",
            _ if code == "mu-phi-hanh" => "-60 -34 120 116",
            _ => "-44 -46 88 66",
        };
        format!(r#"<svg aria-hidden="true" width="62" height="46" viewBox="{frame}" style="display:block;overflow:visible">{}</svg>"#, pet::wear_shape(&code))
    };
    let look = calc(move || if shade.get() { "filter: brightness(0) opacity(.18)" } else { "" });
    view! {
        <div>
            <div aria-hidden="true" style=at!(look) inner_html=picture />
        </div>
    }
}

fn room_art(room: &str, front: bool, night: bool, tucked: bool) -> String {
    let layer = if front { "front" } else { "back" };
    let name = format!("{room}-{layer}");
    let own = match (night, tucked) {
        (_, true) => art(ROOM, &format!("{name}-tucked"), &PLAIN),
        (true, _) => art(ROOM, &format!("{name}-night"), &PLAIN),
        _ => String::new(),
    };
    if !own.is_empty() {
        return own;
    }
    let day = art(ROOM, &name, &PLAIN);
    // Phòng chưa có bản ban đêm riêng thì chỉ trời ngoài cửa sổ tối đi.
    if night { day.replace("#bfeaff", "#2f2a63").replace("#6fcdf0", "#4a4390") } else { day }
}

/// Một phòng trong nhà: `bep`, `choi`, `tam`, `ngu`, bàn làm việc `ban`, hoặc cửa đóng `cua`. Con thú đứng giữa hai lớp.
#[component]
pub fn PetRoom(
    #[prop(into)] room: Signal<&'static str>, // ["bep","choi","tam","ngu","cua","ban"]
    #[prop(into, default = 530.0.into())] w: Signal<f64>,
    /// Lớp đứng trước con thú: mặt quầy, thành bồn, cái chăn.
    #[prop(into, optional)]
    front: Signal<bool>,
    #[prop(into, optional)] night: Signal<bool>,
    /// Đang đắp chăn.
    #[prop(into, optional)]
    tucked: Signal<bool>,
) -> impl IntoView {
    let frame = move || format!("{} 0 {} {ROOM_TALL}", (ROOM_WIDE - w.get()) / 2.0, w.get());
    let inside = Memo::new(move |_| room_art(room.get(), front.get(), night.get(), tucked.get()));
    view! {
        <div>
            <svg aria-hidden="true" width=at!(w) height=ROOM_TALL.to_string() viewBox=frame style="display: block" inner_html=move || inside.get() />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::super::ink::names;
    use super::*;
    use blitz_core::isle::{FOODS, IDLES, MOMENTS, TRICKS, WHIMS};
    use std::collections::HashSet;

    #[test]
    fn every_food_and_every_little_thing_has_its_own_picture() {
        for f in FOODS {
            assert!(!art(FOOD, f.code, &PLAIN).is_empty(), "{} chưa có hình", f.code);
        }
        let props = MOMENTS.iter().map(|m| m.prop).chain(WHIMS.iter().map(|w| w.prop)).chain(TRICKS.iter().map(|t| t.prop)).chain(IDLES.iter().map(|i| i.prop));
        for code in props.filter(|p| !p.is_empty()) {
            assert!(!art(THING, code, &PLAIN).is_empty(), "{code} chưa có hình");
        }
        for book in [FOOD, THING, ROOM] {
            let all: Vec<_> = names(book).collect();
            assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len());
        }
    }

    #[test]
    fn every_room_has_a_back_and_the_bedroom_changes_at_night() {
        for room in ["bep", "choi", "tam", "ngu", "cua", "ban"] {
            assert!(!room_art(room, false, false, false).is_empty(), "{room}");
        }
        assert_ne!(room_art("ngu", false, true, false), room_art("ngu", false, false, false));
        assert_ne!(room_art("ngu", true, false, true), room_art("ngu", true, false, false));
        assert_ne!(room_art("bep", false, true, false), room_art("bep", false, false, false));
    }
}
