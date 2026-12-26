//! Từ Pet.dc.html của bản vẽ, kiểu A: một khung thân cho mọi loài, mỗi loài chỉ khác phần đeo thêm trong `art/pet.txt`.
//!
//! Con thú nhìn theo con trỏ nếu khung chứa nó đặt hai biến CSS `--gx` và `--gy`, từ -1 tới 1. Nét mặt ở `pet/face.rs`.
//! Màu lạ, hoa văn và chỏm đã vẽ sẵn trong Pet.dc.html, bản nào có ghép đôi thì chép sang.
mod face;

use super::ink::{Coat, INK, art, fill, group, line, oval};
use crate::prelude::*;
use blitz_core::isle::{self, Slot};
use std::sync::atomic::{AtomicU32, Ordering};

const BOOK: &str = include_str!("art/pet.txt");
const BODY: &str = "M60 42C84 42 99 60 99 81C99 101 83 109 60 109C37 109 21 101 21 81C21 60 36 42 60 42Z";
const LOW: &str = "M60 47C84 47 99 65 99 86C99 106 83 114 60 114C37 114 21 106 21 86C21 65 36 47 60 47Z";
const EGG: &str = "M60 24C82 24 95 58 95 79C95 99 80 109 60 109C40 109 25 99 25 79C25 58 38 24 60 24Z";
const EGG_LOW: &str = "M60 29C82 29 95 63 95 84C95 104 80 114 60 114C40 114 25 104 25 84C25 63 38 29 60 29Z";

const BROWN: Coat = ["#bd8a58", "#8f6136", "#dcb387", "#96683d"];
const CREAM: Coat = ["#fff0cd", "#dcc08c", "#ffffff", "#ecce94"];
const PURPLE: Coat = ["#b89fe4", "#8265b6", "#e0d4f6", "#8a6ebf"];
const ORANGE: Coat = ["#ff9c52", "#d86c1e", "#ffc99e", "#dc7429"];
const GREEN: Coat = ["#5fbd8f", "#338b62", "#a6e3c5", "#368f66"];
const SNOW: Coat = ["#f8faff", "#bcc8e2", "#ffffff", "#c6d3eb"];
const GREY: Coat = ["#b7bccf", "#868dab", "#dfe2ee", "#8f96b4"];

/// Phần riêng của một loài, ngoài hình trong `art/pet.txt`.
struct Kind {
    code: &'static str,
    coat: Coat,
    /// Hai mắt: x trái, x phải, y.
    eyes: [f64; 3],
    /// Đỉnh đầu, chỗ đội mũ.
    top: f64,
    /// Màu bàn chân. Trống là không thấy chân.
    foot: &'static str,
}

const fn kind(code: &'static str, coat: Coat) -> Kind {
    Kind { code, coat, eyes: [46.0, 74.0, 73.0], top: 44.0, foot: coat[1] }
}

const KINDS: [Kind; 8] = [
    Kind { top: 15.0, ..kind("rua-reu", BROWN) },
    kind("tho-la", CREAM),
    Kind { eyes: [44.0, 76.0, 72.0], ..kind("cu-den", PURPLE) },
    Kind { foot: "#5f6588", ..kind("cao-tro", ORANGE) },
    // Mắt nằm trên đỉnh đầu, nên mũ đứng cao hơn, không thì che mất mắt.
    Kind { eyes: [34.0, 86.0, 54.0], top: 34.0, ..kind("tac-ke-hoa", GREEN) },
    kind("rai-ca-song", BROWN),
    Kind { foot: "", ..kind("meo-may", SNOW) },
    kind("de-suong", GREY),
];

fn kind_of(sp: &str) -> &'static Kind {
    KINDS.iter().find(|k| k.code == sp).unwrap_or(&KINDS[0])
}

/// Con thú cao mấy phần của con lớn, tính từ chân.
pub fn grown(stage: &str) -> f64 {
    match stage {
        "baby" => 0.7,
        "teen" => 0.85,
        _ => 1.0,
    }
}

/// Đỉnh đầu của loài này trong khung hình, chưa tính tuổi. Dùng để biết bong bóng, tim bay lên từ đâu.
pub fn crown(sp: &str) -> f64 {
    kind_of(sp).top - 4.0
}

/// Mọi thứ quyết định con thú trông thế nào.
#[derive(Clone, Default, PartialEq)]
struct Look {
    sp: String,
    stage: &'static str,
    mood: &'static str,
    form: String,
    wear: Vec<String>,
    mess: String,
    dark: bool,
}

fn shadow(wide: f64) -> String {
    group(r#"opacity=".13""#, &fill(&oval(60.0, 115.0, wide, 5.0), INK))
}

/// Đung đưa quanh một điểm của khung hình.
fn sway(origin: &str, run: &str, beat: f64, late: f64, times: &str) -> String {
    format!(r#"style="transform-box: view-box; transform-origin: {origin}; animation: {run} {beat}s {late}s {times}""#)
}

/// Lệch theo hướng nhìn, tối đa chừng này px mỗi chiều.
fn gaze(x: f64, y: f64) -> String {
    format!(r#"style="transform: translate(calc(var(--gx, 0) * {x}px), calc(var(--gy, 0) * {y}px)); transition: transform .12s ease-out""#)
}

fn clipped(clip: &str, shape: &str, inside: &str) -> String {
    if inside.is_empty() {
        return String::new();
    }
    format!(r#"<clipPath id="{clip}"><path d="{shape}"></path></clipPath>"#) + &group(&format!(r#"clip-path="url(#{clip})""#), inside)
}

fn egg(k: &Kind, late: f64, clip: &str) -> String {
    let [face, edge, light, _] = k.coat;
    let shell = [
        fill(EGG_LOW, edge),
        fill(EGG, face),
        clipped(clip, EGG, &art(BOOK, &format!("trung-{}", k.code), &k.coat)),
        line("M39 50Q44 39 53 35", light, 5.5),
        art(BOOK, &format!("dinh-{}", k.code), &k.coat),
    ];
    shadow(32.0) + &group(&sway("50% 96%", "pet-egg", 4.0, late, "infinite ease-in-out"), &shell.concat())
}

/// Hai cánh tay giơ lên vẫy.
fn arms(coat: &Coat) -> String {
    let one = group(&sway("76% 68%", "pet-arm", 0.5, 0.0, "infinite ease-in-out"), &art(BOOK, "tay", coat));
    one.clone() + &group(r#"transform="translate(120 0) scale(-1 1)""#, &one)
}

fn body(l: &Look, k: &Kind, late: f64, clip: &str) -> String {
    let part = |name: &str| art(BOOK, name, &k.coat);
    let own = |tail: &str| part(&format!("{}-{tail}", k.code));
    let [face, edge, light, _] = k.coat;
    let f = face::face_of(l.mood);
    let big = match l.stage {
        "baby" => 1.25,
        "teen" => 1.1,
        _ => 1.0,
    };
    let blink_at = format!("50% {}%", ((k.eyes[2] + 14.0) / 1.34).round());
    let grow = format!(r#"transform="translate(60 114) scale({}) translate(-60 -114)""#, grown(l.stage));
    if l.dark {
        let eyes = face::eyes("tron", k.eyes, big, &k.coat);
        let blink = group(&sway(&blink_at, "pet-blink", 2.6, 0.0, "infinite linear"), &eyes);
        return group(&grow, &group(&gaze(4.6, 3.2), &blink));
    }
    let rear = l.mood == "quay-lung";
    // Rùa quay lưng thì chỉ còn thấy cái mai.
    let shell = rear && k.code == "rua-reu";
    let feet = if k.foot.is_empty() { String::new() } else { fill(&oval(43.0, 112.0, 11.5, 6.0), k.foot) + &fill(&oval(77.0, 112.0, 11.5, 6.0), k.foot) };
    let fluff = if l.form == "em" { part("dang-em") } else { String::new() };
    let trunk = [fluff, feet, fill(LOW, edge), fill(BODY, face)].concat();
    let mut all = if shell {
        trunk + &own("back")
    } else {
        let tail = if rear { String::new() } else { group(&sway("72% 84%", "pet-wag", 1.9, late, "infinite ease-in-out"), &part("duoi")) };
        let shape = match l.form.as_str() {
            "u" => part("dang-u"),
            // Đang đội mũ hay đeo mai thì chỉ còn cái băng trán.
            "lanh" if k.code == "rua-reu" || l.wear.iter().any(|w| slot(w) == Some(Slot::Head)) => part("dang-lanh-nhe"),
            "lanh" => part("dang-lanh"),
            _ => String::new(),
        };
        let mask = if rear { String::new() } else { clipped(clip, BODY, &own("mask")) };
        [tail, own("back"), trunk, mask, line("M34 60Q40 51 50 48", light, 5.0), shape].concat()
    };
    if rear {
        if !shell {
            all += &part("mong");
        }
    } else {
        let lips = face::mouth(f.mouth, k.code, &k.coat);
        let lips = if f.mouth == "nhai" { group(&sway("50% 77.6%", "pet-chew", 0.24, 0.0, "infinite ease-in-out"), &lips) } else { lips };
        let cheeks = if l.form == "em" { part("dang-em-ma") } else { String::new() };
        let eyes = face::eyes(f.eyes, k.eyes, big, &k.coat);
        let eyes = if f.eyes == "mo" { group(&sway(&blink_at, "pet-blink", 4.2, late * 2.0, "infinite linear"), &eyes) } else { eyes };
        let glass = l.wear.iter().map(|w| face::glasses(w, k.eyes)).find(|g| !g.is_empty());
        let glass = glass.unwrap_or_else(|| if l.mood == "lam-viec" { face::glasses("lam-viec", k.eyes) } else { String::new() });
        all += &group(&gaze(2.6, 1.8), &(own("face") + &cheeks + &lips));
        all += &group(&gaze(4.6, 3.2), &eyes);
        all += &group(&gaze(2.6, 1.8), &glass);
        all.extend(l.mess.split_whitespace().map(|m| part(&format!("lam-{m}"))));
        if l.mood == "vay" {
            all += &arms(&k.coat);
        }
    }
    for code in &l.wear {
        match slot(code) {
            Some(Slot::Neck) if !rear => all += &part(code),
            // Mũ phi hành trùm cả đầu, nên không đứng trên đỉnh như mũ khác.
            Some(Slot::Head) => {
                let top = if code == "mu-phi-hanh" { 44.0 } else { k.top };
                all += &group(&format!(r#"transform="translate(60 {top})""#), &part(code));
            }
            _ => {}
        }
    }
    let shape = match l.form.as_str() {
        "u" => "translate(60 114) scale(1.13 .97) translate(-60 -114)",
        "lanh" => "translate(60 114) scale(.93 1.04) translate(-60 -114)",
        _ => "",
    };
    let (origin, how) = match f.pose {
        "roll" => ("50% 68%", "infinite ease-in-out"),
        "start" => ("50% 96%", "1 ease-in-out"),
        "hop" => ("50% 96%", "infinite ease"),
        _ => ("50% 96%", "infinite ease-in-out"),
    };
    let late = if matches!(l.mood, "idle" | "happy") { late } else { 0.0 };
    let moving = group(&sway(origin, &format!("pet-{}", f.pose), f.beat, late, how), &group(&format!(r#"transform="{shape}""#), &all));
    shadow(40.0 * grown(l.stage).max(0.8)) + &group(&grow, &moving)
}

/// Riêng một món đồ đeo, không có con thú.
pub(super) fn wear_shape(code: &str) -> String {
    if slot(code) == Some(Slot::Eyes) { face::glasses(code, KINDS[0].eyes) } else { art(BOOK, code, &BROWN) }
}

fn slot(code: &str) -> Option<Slot> {
    isle::wear_of(code).map(|w| w.slot)
}

fn draw(l: &Look, clip: &str) -> String {
    let k = kind_of(&l.sp);
    // Lệch nhịp thở, để các con đứng cạnh nhau không nhún cùng lúc.
    let late = f64::from(k.code.bytes().map(u32::from).sum::<u32>() % 10) / 4.0;
    if l.stage == "egg" { egg(k, late, clip) } else { body(l, k, late, clip) }
}

#[component]
pub fn Pet(
    /// Mã loài, xem `blitz_core::isle::SPECIES`.
    #[prop(into, default = "rua-reu".to_owned().into())]
    sp: Signal<String>,
    #[prop(into, default = "adult".into())] stage: Signal<&'static str>, // ["adult","teen","baby","egg"]
    /// Nét mặt, xem `pet/face.rs`.
    #[prop(into, default = "idle".into())]
    mood: Signal<&'static str>, // ["idle","happy","vui","mung","cuoi","them-an","them-choi","buon-ngu","lam","ngap","ngu","ha-mieng","nhai","no-cang","che","le","lim-dim","suong","doi","liec","quay-lung","ngac-nhien","tron-mat","bi-nhac","giu-nuoc","nhan","phong","lech","nua","nham","lam-viec","mua","lan","vay","chay","bay","hat"]
    /// Dạng lúc lớn: trống, `u`, `lanh`, `em`.
    #[prop(into, optional)]
    form: Signal<String>,
    /// Mã đồ đang đeo.
    #[prop(into, optional)]
    wear: Signal<Vec<String>>,
    /// Đang lấm gì: `vun`, `bun`, `la`, cách nhau bằng dấu cách.
    #[prop(into, optional)]
    mess: Signal<String>,
    /// Chỉ vẽ hai con mắt, cho lúc phòng tối mà nó còn tỉnh.
    #[prop(into, optional)]
    dark: Signal<bool>,
    #[prop(into, optional)] flip: Signal<bool>,
    #[prop(into, default = 160.0.into())] size: Signal<f64>,
) -> impl IntoView {
    // Hai con thú trên cùng một trang phải có hai khung cắt khác tên.
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let clip = format!("pet{}", COUNT.fetch_add(1, Ordering::Relaxed));
    // Vẽ lại thì hoạt ảnh chạy lại từ đầu, nên chỉ vẽ lại khi con thú thật sự đổi khác.
    let look = Memo::new(move |_| Look { sp: sp.get(), stage: stage.get(), mood: mood.get(), form: form.get(), wear: wear.get(), mess: mess.get(), dark: dark.get() });
    let art = Memo::new(move |_| look.with(|l| draw(l, &clip)));
    let say = calc(move || {
        let name = sp.with(|sp| isle::species(sp).map_or("", |s| t!(s.name)));
        match stage.get() {
            "egg" => t!("Trứng {name}", name),
            "baby" => t!("Con non {name}", name),
            _ => name.to_owned(),
        }
    });
    let turned = calc(move || if flip.get() { "; transform: scaleX(-1)" } else { "" });
    view! {
        <div>
            <svg role="img" aria-label=at!(say) width=at!(size) height=at!(size) viewBox="-6 -14 134 134" style=css!("display: block; flex: none; overflow: visible{}", turned) inner_html=move || art.get() />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::super::ink::names;
    use super::*;
    use std::collections::HashSet;

    fn look(sp: &str, stage: &'static str, mood: &'static str) -> Look {
        Look { sp: sp.into(), stage, mood, ..Look::default() }
    }

    fn whole(art: &str) {
        assert_eq!(art.matches("<g ").count(), art.matches("</g>").count());
        assert!(!art.contains('@'), "còn màu chưa thay: {art}");
    }

    #[test]
    fn every_species_has_its_own_picture_at_every_age() {
        let mut seen = HashSet::new();
        for s in isle::SPECIES {
            assert!(KINDS.iter().any(|k| k.code == s.code), "{} chưa có hình", s.code);
            for stage in ["adult", "teen", "baby", "egg"] {
                let one = draw(&look(s.code, stage, "idle"), "a");
                whole(&one);
                assert!(seen.insert(one), "{} {stage}", s.code);
            }
        }
    }

    #[test]
    fn every_form_and_every_wear_changes_the_picture() {
        let plain = look("tho-la", "adult", "idle");
        let mut seen = HashSet::from([draw(&plain, "a")]);
        for form in isle::FORMS.iter().filter(|f| !f.code.is_empty()) {
            assert!(seen.insert(draw(&Look { form: form.code.into(), ..plain.clone() }, "a")), "{}", form.code);
        }
        for w in isle::WEARS {
            let one = draw(&Look { wear: vec![w.code.into()], ..plain.clone() }, "a");
            whole(&one);
            assert!(seen.insert(one), "{} chưa có hình", w.code);
        }
    }

    /// Mọi nét mặt mà nội dung trong `core` gọi tên đều phải vẽ được.
    #[test]
    fn every_mood_the_stories_ask_for_can_be_drawn() {
        let known: HashSet<_> = face::FACES.iter().map(|f| f.name).collect();
        let beats = isle::MOMENTS.iter().map(|m| m.beats).chain(isle::WHIMS.iter().map(|w| w.beats)).chain(isle::TRICKS.iter().map(|t| t.beats)).chain(isle::IDLES.iter().map(|i| i.beats));
        for (mood, _) in beats.flatten().copied().chain(isle::WHIMS.iter().map(|w| (w.mood, 0))) {
            assert!(known.contains(mood), "{mood}");
        }
        let lips: HashSet<_> = names(BOOK).collect();
        for f in &face::FACES {
            whole(&draw(&look("cu-den", "adult", f.name), "a"));
            assert!(f.mouth.is_empty() || f.mouth == "khong" || lips.contains(&*format!("mieng-{}", f.mouth)), "{}", f.mouth);
        }
    }
}
