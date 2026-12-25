//! Từ Curio.dc.html của bản vẽ.
use super::ink::{INK, fill, group, line, oval};
use crate::prelude::*;
use blitz_core::isle;

const LEAF: &str = "M48 43C30 34 25 12 38 10Q46 9 48 18Q50 9 58 10C71 12 66 34 48 43Z";
const WING: &str = "M48 42L48 12Q70 12 70 30Z";

/// Hình một món. `tint` đổi từng màu thành màu sẽ vẽ, để món chưa gặp chỉ là một cái bóng.
fn draw(art: &str, tint: impl Fn(&'static str) -> &'static str) -> String {
    let f = |d: &str, c| fill(d, tint(c));
    let l = |d: &str, c, w| line(d, tint(c), w);
    let dot = |x, y, a, b, c| fill(&oval(x, y, a, b), tint(c));
    let turn = |angle: i32, middle: &str, more: &str, inside: &str| group(&format!(r#"transform="{more}rotate({angle} {middle})""#), inside);
    match art {
        "soi-hinh-tim" => [
            f("M48 90C14 70 6 48 13 33C20 17 40 18 48 34C56 18 77 15 84 32C90 50 78 72 48 90Z", "#868dab"),
            f("M48 84C14 64 6 42 13 27C20 11 40 12 48 28C56 12 77 9 84 26C90 44 78 66 48 84Z", "#c3c9dd"),
            l("M22 40Q20 28 31 24", "#f3f5fb", 6.0),
            dot(62.0, 46.0, 4.0, 3.4, "#9aa2c0"),
            dot(50.0, 60.0, 3.0, 2.6, "#9aa2c0"),
            dot(70.0, 34.0, 2.6, 2.2, "#9aa2c0"),
        ]
        .concat(),
        "long-vu-lac" => [
            f("M22 78C10 44 40 12 86 10C92 50 64 84 32 82Z", "#1e9bdb"),
            f("M22 73C10 39 40 7 86 5C92 45 64 79 32 77Z", "#84d6ff"),
            f("M56 62L60 50L70 52Z", "#ffffff"),
            f("M30 46L42 46L34 36Z", "#ffffff"),
            l("M10 90L70 22", "#ffffff", 5.0),
            l("M10 90L28 70", "#1e9bdb", 5.0),
            l("M50 45L52 30M60 34L76 34", "#d8f1ff", 3.0),
        ]
        .concat(),
        "qua-soi-rong" => [
            f("M20 42H76Q78 76 48 92Q18 76 20 42Z", "#a8672b"),
            f("M20 38H76Q78 71 48 87Q18 71 20 38Z", "#d99a55"),
            f("M34 74V58Q34 46 48 46Q62 46 62 58V74Q56 80 48 82Q40 80 34 74Z", "#5a3413"),
            f("M37 66H59V75Q48 81 37 75Z", "#ff8fc0"),
            f("M38 61h9v6h-9Z", "#ffffff"),
            f("M12 42Q10 20 48 18Q86 20 84 42Q48 50 12 42Z", "#6d4520"),
            f("M12 37Q10 16 48 14Q86 16 84 37Q48 45 12 37Z", "#94602f"),
            l("M26 30l8-7M44 34l8-8M62 32l8-7", "#c08a52", 3.5),
            l("M48 14Q48 7 54 4", "#6d4520", 5.0),
        ]
        .concat(),
        "cuc-ao-xanh" => [
            dot(48.0, 53.0, 39.0, 37.0, "#1a49bd"),
            dot(48.0, 47.0, 39.0, 37.0, "#4c8dff"),
            l(&oval(48.0, 47.0, 28.0, 26.0), "#2560f0", 4.0),
            l("M20 36Q26 20 40 17", "#c9dcff", 5.0),
            dot(39.0, 38.0, 4.6, 4.6, "#0d2a78"),
            dot(57.0, 38.0, 4.6, 4.6, "#0d2a78"),
            dot(39.0, 56.0, 4.6, 4.6, "#0d2a78"),
            dot(57.0, 56.0, 4.6, 4.6, "#0d2a78"),
            l("M39 38L57 56Q70 74 60 88Q56 94 66 95", "#ffd21f", 4.0),
        ]
        .concat(),
        "chong-chong-gay" => {
            let wings = [(0, "#ff8a65", "#e0603a"), (90, "#ffd21f", "#e0a800"), (180, "#4cc3ff", "#1e9bdb")];
            let wing = |(angle, face, edge)| turn(angle, "48 40", "translate(0 3) ", &f(WING, edge)) + &turn(angle, "48 40", "", &f(WING, face));
            [
                l("M48 42V92", "#b9783f", 6.0),
                wings.map(wing).concat(),
                f("M46 42L22 40Q10 54 24 66L30 54Z", "#9d63e0"),
                f("M46 40L22 38Q10 52 24 63L30 52Z", "#c794ff"),
                l("M31 40L28 54", "#6d3fb0", 3.0),
                dot(48.0, 41.0, 6.0, 6.0, INK),
                dot(48.0, 39.0, 6.0, 6.0, "#ffffff"),
            ]
            .concat()
        }
        _ => {
            let leaf = |angle| {
                turn(angle, "48 44", "translate(0 3) ", &f(LEAF, "#2fb873")) + &turn(angle, "48 44", "", &(f(LEAF, "#5fdd9d") + &l("M48 38V22", "#c5f5dc", 3.5)))
            };
            l("M48 46Q52 70 44 90", "#1f9e5f", 6.0) + &[45, 135, 225, 315].map(leaf).concat()
        }
    }
}

#[component]
pub fn Curio(
    /// Mã món, xem `blitz_core::isle::CURIOS`.
    #[prop(into, default = "co-bon-la".to_owned().into())]
    art: Signal<String>,
    /// Chưa gặp thì chỉ thấy cái bóng.
    #[prop(into, optional)]
    shade: Signal<bool>,
    #[prop(into, default = 96.0.into())] size: Signal<f64>,
) -> impl IntoView {
    let inside = Memo::new(move |_| art.with(|a| if shade.get() { draw(a, |_| "var(--line-2)") } else { draw(a, |c| c) }));
    let say = calc(move || if shade.get() { t!("Đồ lạ chưa gặp") } else { art.with(|a| isle::curio(a).map_or("", |c| t!(c.name))) });
    view! {
        <div>
            <svg role="img" aria-label=at!(say) width=at!(size) height=at!(size) viewBox="0 0 96 96" style="display: block; flex: none; overflow: visible" inner_html=move || inside.get() />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_curio_has_its_own_picture_and_a_plain_shadow() {
        let all: Vec<String> = isle::CURIOS.iter().map(|c| draw(c.code, |c| c)).collect();
        for (i, one) in all.iter().enumerate() {
            assert!(!all[..i].contains(one), "{i}");
        }
        assert!(isle::CURIOS.iter().all(|c| !draw(c.code, |_| "var(--line-2)").contains('#')));
    }
}
