//! Từ Pet.dc.html của bản vẽ, kiểu A: một khung thân cho mọi loài, mỗi loài chỉ khác phần đeo thêm.
//!
//! Bản 0.1 chưa có gen, nên mỗi loài một màu, da trơn, đuôi tròn. Màu, hoa văn, chỏm và mười loài còn lại đã vẽ sẵn trong
//! Pet.dc.html, bản nào dùng tới thì chép sang.
use super::ink::{INK, fill, group, line, oval};
use crate::prelude::*;
use blitz_core::isle;
use std::sync::atomic::{AtomicU32, Ordering};

const BODY: &str = "M60 42C84 42 99 60 99 81C99 101 83 109 60 109C37 109 21 101 21 81C21 60 36 42 60 42Z";
const LOW: &str = "M60 47C84 47 99 65 99 86C99 106 83 114 60 114C37 114 21 106 21 86C21 65 36 47 60 47Z";
const EGG: &str = "M60 24C82 24 95 58 95 79C95 99 80 109 60 109C40 109 25 99 25 79C25 58 38 24 60 24Z";
const EGG_LOW: &str = "M60 29C82 29 95 63 95 84C95 104 80 114 60 114C40 114 25 104 25 84C25 63 38 29 60 29Z";

/// Phần riêng của một loài.
struct Kind {
    /// Màu mặt, cạnh dưới và chỗ sáng.
    coat: [&'static str; 3],
    /// Vẽ trước thân.
    back: String,
    /// Miệng, mũi.
    face: String,
    /// Phủ lên vỏ trứng, cắt theo hình quả trứng.
    cap: String,
    /// Vẽ trên cùng của quả trứng.
    tip: String,
    /// Lệch nhịp thở mấy giây, để các con trên đảo không nhún cùng lúc.
    beat: f64,
}

fn flower(x: f64, y: f64, big: f64, small: f64, petal: &str, heart: &str) -> String {
    fill(&oval(x, y, big, big), petal) + &fill(&oval(x, y, small, small), heart)
}

fn turtle() -> Kind {
    let back = [
        fill("M5 92C3 47 27 17 60 17C93 17 117 47 115 92Q115 100 104 100H16Q5 100 5 92Z", "#74502a"),
        fill("M5 86C3 42 27 12 60 12C93 12 117 42 115 86Q115 93 104 93H16Q5 93 5 86Z", "#a5773f"),
        fill("M9 66C13 34 32 10 60 10C88 10 107 34 111 66Q104 78 97 68Q90 58 82 67Q72 78 61 67Q51 57 42 67Q33 78 24 68Q16 59 9 66Z", "#1f9e5f"),
        fill("M10 60C15 30 33 7 60 7C87 7 105 30 110 60Q103 71 96 61Q89 52 81 60Q71 71 61 60Q51 51 42 60Q33 71 24 61Q16 53 10 60Z", "#45cc87"),
        line("M34 27Q42 17 54 15", "#a4efc8", 5.0),
        flower(25.0, 42.0, 5.5, 2.2, "#ff8fc0", "#fff1bd"),
        flower(92.0, 34.0, 5.5, 2.2, "#ffd21f", "#ffffff"),
    ];
    Kind {
        coat: ["#bd8a58", "#8f6136", "#dcb387"],
        back: back.concat(),
        face: line("M55.5 86.5q4.5 4 9 0", INK, 2.6),
        cap: fill("M20 20H100V56Q92 66 84 56Q75 46 66 57Q57 68 48 57Q38 47 20 60Z", "#45cc87"),
        tip: flower(72.0, 42.0, 5.0, 2.0, "#ff8fc0", "#fff1bd"),
        beat: 2.25,
    }
}

fn hare() -> Kind {
    let back = [
        fill("M50 58C24 50 14 20 25-5C46 4 60 30 57 56Z", "#167a49"),
        fill("M49 53C25 45 16 18 25-9C45 0 58 26 56 51Z", "#30b872"),
        line("M28 0Q36 26 50 46M34 17L24 19M40 29L29 33", "#b5f2d2", 3.0),
        fill("M70 58C96 50 106 20 95-5C74 4 60 30 63 56Z", "#167a49"),
        fill("M71 53C95 45 104 18 95-9C75 0 62 26 64 51Z", "#30b872"),
        line("M92 0Q84 26 70 46M86 17L96 19M80 29L91 33", "#b5f2d2", 3.0),
    ];
    let leaf = fill("M60 92C40 88 36 66 60 50C84 66 80 88 60 92Z", "#5fdd9d") + &line("M60 88V62M60 78l-8-6M60 78l8-6", "#2fb873", 3.0);
    Kind {
        coat: ["#fff0cd", "#dcc08c", "#ffffff"],
        back: back.concat(),
        face: fill("M56 82.5h8q-.5 3.5-4 4.8q-3.5-1.3-4-4.8Z", "#f0708f") + &line("M54 90q3 2.8 6 0q3 2.8 6 0", INK, 2.4),
        cap: leaf,
        tip: String::new(),
        beat: 0.5,
    }
}

fn shadow(wide: f64) -> String {
    format!(r#"<path d="{}" fill="{INK}" opacity=".13"></path>"#, oval(60.0, 115.0, wide, 5.0))
}

/// Đung đưa quanh một điểm của khung hình.
fn sway(origin: &str, run: &str, beat: f64) -> String {
    format!(r#"style="transform-box: view-box; transform-origin: {origin}; animation: {run} {beat}s infinite""#)
}

fn egg(k: &Kind, clip: &str) -> String {
    let [face, edge, light] = k.coat;
    let shell = [
        fill(EGG_LOW, edge),
        fill(EGG, face),
        format!(r#"<clipPath id="{clip}"><path d="{EGG}"></path></clipPath>"#),
        group(&format!(r#"clip-path="url(#{clip})""#), &k.cap),
        line("M39 50Q44 39 53 35", light, 5.5),
        k.tip.clone(),
    ];
    shadow(32.0) + &group(&sway("50% 96%", "pet-egg 4s ease-in-out", k.beat), &shell.concat())
}

fn eye_at(x: f64, big: f64) -> String {
    fill(&oval(x, 73.0, 4.7 * big, 7.6 * big), INK) + &fill(&oval(x + 1.7, 73.0 - 3.0 * big, 1.8 * big, 1.8 * big), "#ffffff")
}

fn body(k: &Kind, baby: bool, happy: bool) -> String {
    let [face, edge, light] = k.coat;
    let tail = fill(&oval(103.0, 96.0, 12.0, 12.0), edge) + &fill(&oval(103.0, 92.0, 12.0, 12.0), face) + &line("M98 85q4-3 8-1", light, 3.5);
    // Con non thì mắt to hơn.
    let big = if baby { 1.25 } else { 1.0 };
    let eyes = if happy {
        line("M40 76q6-10 12 0M68 76q6-10 12 0", INK, 4.0)
    } else {
        group(&sway("50% 65%", "pet-blink 4.2s linear", k.beat * 2.0), &(eye_at(46.0, big) + &eye_at(74.0, big)))
    };
    let all = [
        group(&sway("72% 84%", "pet-wag 1.9s ease-in-out", k.beat), &tail),
        k.back.clone(),
        fill(&oval(43.0, 112.0, 11.5, 6.0), edge),
        fill(&oval(77.0, 112.0, 11.5, 6.0), edge),
        fill(LOW, edge),
        fill(BODY, face),
        line("M34 60Q40 51 50 48", light, 5.0),
        k.face.clone(),
        eyes,
    ];
    let run = if happy { "pet-hop .8s ease" } else { "pet-breathe 2.6s ease-in-out" };
    let moving = group(&sway("50% 96%", run, k.beat), &all.concat());
    let grow = if baby { r#"transform="translate(60 114) scale(.7) translate(-60 -114)""# } else { "" };
    shadow(40.0) + &group(grow, &moving)
}

fn draw(sp: &str, stage: &str, happy: bool, clip: &str) -> String {
    let kind = if sp == "tho-la" { hare() } else { turtle() };
    if stage == "egg" { egg(&kind, clip) } else { body(&kind, stage == "baby", happy) }
}

#[component]
pub fn Pet(
    /// Mã loài, xem `blitz_core::isle::SPECIES`.
    #[prop(into, default = "rua-reu".to_owned().into())]
    sp: Signal<String>,
    #[prop(into, default = "adult".into())] stage: Signal<&'static str>, // ["adult","baby","egg"]
    #[prop(into, default = "idle".into())] mood: Signal<&'static str>, // ["idle","happy"]
    #[prop(into, optional)] flip: Signal<bool>,
    #[prop(into, default = 160.0.into())] size: Signal<f64>,
) -> impl IntoView {
    // Hai quả trứng trên cùng một trang phải có hai khung cắt khác tên.
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let clip = format!("pet{}", COUNT.fetch_add(1, Ordering::Relaxed));
    // Vẽ lại thì hoạt ảnh chạy lại từ đầu, nên chỉ vẽ lại khi con thú thật sự đổi khác.
    let art = Memo::new(move |_| sp.with(|sp| draw(sp, stage.get(), mood.get() == "happy", &clip)));
    let say = calc(move || {
        let name = sp.with(|sp| isle::species(sp).map_or("", |s| t!(s.name)));
        match stage.get() {
            "egg" => t!("Trứng {name}", name),
            "baby" => t!("Con non {name}", name),
            _ => name.to_owned(),
        }
    });
    let look = calc(move || if flip.get() { "; transform: scaleX(-1)" } else { "" });
    view! {
        <div>
            <svg role="img" aria-label=at!(say) width=at!(size) height=at!(size) viewBox="-6 -14 134 134" style=css!("display: block; flex: none; overflow: visible{}", look) inner_html=move || art.get() />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_species_has_its_own_picture_at_every_age() {
        let all: Vec<String> = isle::SPECIES
            .iter()
            .flat_map(|s| ["adult", "baby", "egg"].map(|stage| draw(s.code, stage, false, "a")))
            .collect();
        for (i, one) in all.iter().enumerate() {
            assert!(!all[..i].contains(one), "{i}");
            assert_eq!(one.matches("<g ").count(), one.matches("</g>").count(), "{i}");
        }
        assert_ne!(draw("tho-la", "adult", true, "a"), draw("tho-la", "adult", false, "a"));
    }
}
